//! Authentication abstractions, Linux-PAM dynamic loader, secret zeroization,
//! and bounded rate-limiting state machine for the lock screen.

use std::ffi::{CStr, CString};
use std::fmt;
use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{compiler_fence, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use libc::{c_char, c_int, c_void};

const DEFAULT_PAM_SERVICE: &str = "login";
const DEFAULT_PAM_LIBRARY: &str = "libpam.so.0";
const PAM_SERVICE_ENV: &str = "PARDUS_LOCK_PAM_SERVICE";
const MAX_PAM_MESSAGES: c_int = 16;

// Linux-PAM (`LIBPAM_1.0`) ABI constants from `<security/_pam_types.h>`.
const PAM_SUCCESS: c_int = 0;
const PAM_PERM_DENIED: c_int = 6;
const PAM_AUTH_ERR: c_int = 7;
const PAM_CRED_INSUFFICIENT: c_int = 8;
const PAM_AUTHINFO_UNAVAIL: c_int = 9;
const PAM_USER_UNKNOWN: c_int = 10;
const PAM_MAXTRIES: c_int = 11;
const PAM_NEW_AUTHTOK_REQD: c_int = 12;
const PAM_ACCT_EXPIRED: c_int = 13;
const PAM_CONV_ERR: c_int = 19;

const PAM_DISALLOW_NULL_AUTHTOK: c_int = 0x0001;

const PAM_PROMPT_ECHO_OFF: c_int = 1;
const PAM_PROMPT_ECHO_ON: c_int = 2;
const PAM_ERROR_MSG: c_int = 3;
const PAM_TEXT_INFO: c_int = 4;

/// Heap-backed byte buffer for sensitive credentials (e.g., user passwords).
///
/// All allocated capacity bytes are overwritten with zeroes via volatile writes
/// and a compiler fence on [`SecretBuffer::clear`] and [`Drop`].
pub struct SecretBuffer {
    buf: Vec<u8>,
}

impl SecretBuffer {
    /// Creates a new `SecretBuffer` taking ownership of `bytes`.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { buf: bytes }
    }

    /// Creates a `SecretBuffer` by copying a byte slice.
    pub fn from_slice(bytes: &[u8]) -> Self {
        Self {
            buf: bytes.to_vec(),
        }
    }

    /// Creates a `SecretBuffer` taking ownership of a `String`'s backing buffer.
    pub fn from_string(s: String) -> Self {
        Self {
            buf: s.into_bytes(),
        }
    }

    /// Returns the active secret bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    /// Returns the number of secret bytes currently stored.
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    /// Returns `true` if no secret bytes are stored.
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// Overwrites every byte across the entire allocated capacity with zero and clears length.
    pub fn clear(&mut self) {
        let cap = self.buf.capacity();
        if cap > 0 {
            let ptr = self.buf.as_mut_ptr();
            for offset in 0..cap {
                // SAFETY: `offset < self.buf.capacity()`, so `ptr.add(offset)` points
                // inside the live heap allocation owned by `self.buf`.
                unsafe {
                    ptr::write_volatile(ptr.add(offset), 0u8);
                }
            }
            compiler_fence(Ordering::SeqCst);
        }
        self.buf.clear();
    }
}

impl From<Vec<u8>> for SecretBuffer {
    fn from(value: Vec<u8>) -> Self {
        Self::new(value)
    }
}

impl From<String> for SecretBuffer {
    fn from(value: String) -> Self {
        Self::from_string(value)
    }
}

impl Drop for SecretBuffer {
    fn drop(&mut self) {
        self.clear();
    }
}

impl fmt::Debug for SecretBuffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretBuffer([REDACTED])")
    }
}

struct SecretClearGuard<'a> {
    secret: &'a mut SecretBuffer,
}

impl Drop for SecretClearGuard<'_> {
    fn drop(&mut self) {
        self.secret.clear();
    }
}

/// Outcome returned by an [`AuthBackend`] verification attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthOutcome {
    Authenticated,
    InvalidCredentials,
    EmptyCredentials,
    PamUnavailable(String),
    ServiceError(String),
}

/// Pluggable authentication backend interface.
pub trait AuthBackend: Send + Sync {
    /// Verifies `username` and `secret`, always zeroizing `secret` before returning.
    fn authenticate(&self, username: &str, secret: &mut SecretBuffer) -> AuthOutcome;

    /// Human-readable description of the backend.
    fn backend_description(&self) -> &'static str;
}

impl<T: AuthBackend + ?Sized> AuthBackend for std::sync::Arc<T> {
    fn authenticate(&self, username: &str, secret: &mut SecretBuffer) -> AuthOutcome {
        (**self).authenticate(username, secret)
    }

    fn backend_description(&self) -> &'static str {
        (**self).backend_description()
    }
}

/// Resolves the effective user's account name via `geteuid()` + `getpwuid_r()`,
/// falling back to `$USER` / `$LOGNAME` if passwd lookup fails.
pub fn current_username() -> Option<String> {
    // SAFETY: `geteuid` is always safe to call.
    let uid = unsafe { libc::geteuid() };
    // SAFETY: `sysconf(_SC_GETPW_R_SIZE_MAX)` is safe to query.
    let suggested = unsafe { libc::sysconf(libc::_SC_GETPW_R_SIZE_MAX) };
    let mut buf_len = if suggested > 0 {
        (suggested as usize).clamp(1024, 16384)
    } else {
        1024
    };

    loop {
        let mut buf = vec![0u8; buf_len];
        // SAFETY: `libc::passwd` is a plain C struct of integers and pointers.
        let mut pwd: libc::passwd = unsafe { std::mem::zeroed() };
        let mut result: *mut libc::passwd = ptr::null_mut();
        // SAFETY: `buf` is valid for `buf_len` bytes and `pwd`/`result` are valid out-pointers.
        let rc = unsafe {
            libc::getpwuid_r(
                uid,
                &mut pwd,
                buf.as_mut_ptr() as *mut c_char,
                buf.len(),
                &mut result,
            )
        };
        if rc == 0 {
            if !result.is_null() && !pwd.pw_name.is_null() {
                // SAFETY: `pwd.pw_name` points to a NUL-terminated string inside `buf`.
                let name = unsafe { CStr::from_ptr(pwd.pw_name) }
                    .to_string_lossy()
                    .trim()
                    .to_string();
                if !name.is_empty() {
                    return Some(name);
                }
            }
            break;
        } else if rc == libc::ERANGE && buf_len < 65536 {
            buf_len *= 2;
        } else {
            break;
        }
    }

    for var in ["USER", "LOGNAME"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }

    None
}

#[repr(C)]
struct PamHandle {
    _private: [u8; 0],
}

#[repr(C)]
struct PamMessage {
    msg_style: c_int,
    msg: *const c_char,
}

#[repr(C)]
struct PamResponse {
    resp: *mut c_char,
    resp_retcode: c_int,
}

#[repr(C)]
struct PamConv {
    conv: Option<
        unsafe extern "C" fn(
            num_msg: c_int,
            msg: *const *const PamMessage,
            resp: *mut *mut PamResponse,
            appdata_ptr: *mut c_void,
        ) -> c_int,
    >,
    appdata_ptr: *mut c_void,
}

type PamStartFn = unsafe extern "C" fn(
    service_name: *const c_char,
    user: *const c_char,
    pam_conversation: *const PamConv,
    pamh: *mut *mut PamHandle,
) -> c_int;
type PamAuthenticateFn = unsafe extern "C" fn(pamh: *mut PamHandle, flags: c_int) -> c_int;
type PamAcctMgmtFn = unsafe extern "C" fn(pamh: *mut PamHandle, flags: c_int) -> c_int;
type PamEndFn = unsafe extern "C" fn(pamh: *mut PamHandle, pam_status: c_int) -> c_int;
type PamStrerrorFn = unsafe extern "C" fn(pamh: *mut PamHandle, errnum: c_int) -> *const c_char;

struct PamConvState<'a> {
    username: &'a str,
    secret: &'a SecretBuffer,
}

unsafe fn cleanup_pam_responses(resp_arr: *mut PamResponse, count: usize) {
    if resp_arr.is_null() {
        return;
    }
    for k in 0..count {
        let ptr = (*resp_arr.add(k)).resp;
        if !ptr.is_null() {
            let len = libc::strlen(ptr);
            for offset in 0..len {
                ptr::write_volatile((ptr as *mut u8).add(offset), 0u8);
            }
            compiler_fence(Ordering::SeqCst);
            libc::free(ptr as *mut c_void);
        }
    }
    libc::free(resp_arr as *mut c_void);
}

unsafe extern "C" fn pam_conversation(
    num_msg: c_int,
    msg: *const *const PamMessage,
    resp: *mut *mut PamResponse,
    appdata_ptr: *mut c_void,
) -> c_int {
    if num_msg <= 0
        || num_msg > MAX_PAM_MESSAGES
        || msg.is_null()
        || resp.is_null()
        || appdata_ptr.is_null()
    {
        return PAM_CONV_ERR;
    }

    *resp = ptr::null_mut();

    let count = num_msg as usize;
    let resp_arr = libc::calloc(count, std::mem::size_of::<PamResponse>()) as *mut PamResponse;
    if resp_arr.is_null() {
        return PAM_CONV_ERR;
    }

    let state = &*(appdata_ptr as *const PamConvState<'_>);

    for i in 0..count {
        let msg_ptr = *msg.add(i);
        if msg_ptr.is_null() {
            cleanup_pam_responses(resp_arr, i);
            return PAM_CONV_ERR;
        }
        let m = &*msg_ptr;
        match m.msg_style {
            PAM_PROMPT_ECHO_OFF => {
                let bytes = state.secret.as_bytes();
                let buf = libc::calloc(bytes.len() + 1, 1) as *mut u8;
                if buf.is_null() {
                    cleanup_pam_responses(resp_arr, i);
                    return PAM_CONV_ERR;
                }
                if !bytes.is_empty() {
                    ptr::copy_nonoverlapping(bytes.as_ptr(), buf, bytes.len());
                }
                (*resp_arr.add(i)).resp = buf as *mut c_char;
                (*resp_arr.add(i)).resp_retcode = 0;
            }
            PAM_PROMPT_ECHO_ON => {
                let prompt = if m.msg.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(m.msg).to_string_lossy().to_ascii_lowercase()
                };
                if prompt.contains("login") || prompt.contains("user") {
                    let user_bytes = state.username.as_bytes();
                    let buf = libc::calloc(user_bytes.len() + 1, 1) as *mut u8;
                    if buf.is_null() {
                        cleanup_pam_responses(resp_arr, i);
                        return PAM_CONV_ERR;
                    }
                    if !user_bytes.is_empty() {
                        ptr::copy_nonoverlapping(user_bytes.as_ptr(), buf, user_bytes.len());
                    }
                    (*resp_arr.add(i)).resp = buf as *mut c_char;
                    (*resp_arr.add(i)).resp_retcode = 0;
                } else {
                    cleanup_pam_responses(resp_arr, i);
                    return PAM_CONV_ERR;
                }
            }
            PAM_ERROR_MSG | PAM_TEXT_INFO => {
                (*resp_arr.add(i)).resp = ptr::null_mut();
                (*resp_arr.add(i)).resp_retcode = 0;
            }
            _ => {
                cleanup_pam_responses(resp_arr, i);
                return PAM_CONV_ERR;
            }
        }
    }

    *resp = resp_arr;
    PAM_SUCCESS
}

struct PamLibrary {
    handle: *mut c_void,
    pam_start: PamStartFn,
    pam_authenticate: PamAuthenticateFn,
    pam_acct_mgmt: PamAcctMgmtFn,
    pam_end: PamEndFn,
    pam_strerror: PamStrerrorFn,
}

impl PamLibrary {
    fn load(lib_name: &str) -> Result<Self, String> {
        let lib_cstr =
            CString::new(lib_name).map_err(|_| format!("invalid PAM library path `{lib_name}`"))?;
        // SAFETY: `lib_cstr` is a valid NUL-terminated string.
        let handle = unsafe { libc::dlopen(lib_cstr.as_ptr(), libc::RTLD_NOW) };
        if handle.is_null() {
            return Err(last_dlerror().unwrap_or_else(|| format!("failed to dlopen `{lib_name}`")));
        }

        let load_res = (|| -> Result<Self, String> {
            let pam_start: PamStartFn = unsafe { resolve_symbol(handle, c"pam_start")? };
            let pam_authenticate: PamAuthenticateFn =
                unsafe { resolve_symbol(handle, c"pam_authenticate")? };
            let pam_acct_mgmt: PamAcctMgmtFn = unsafe { resolve_symbol(handle, c"pam_acct_mgmt")? };
            let pam_end: PamEndFn = unsafe { resolve_symbol(handle, c"pam_end")? };
            let pam_strerror: PamStrerrorFn = unsafe { resolve_symbol(handle, c"pam_strerror")? };

            Ok(Self {
                handle,
                pam_start,
                pam_authenticate,
                pam_acct_mgmt,
                pam_end,
                pam_strerror,
            })
        })();

        if load_res.is_err() {
            // SAFETY: `handle` is non-null and not wrapped in `Self` yet.
            unsafe {
                libc::dlclose(handle);
            }
        }
        load_res
    }

    fn strerror(&self, pamh: *mut PamHandle, rc: c_int) -> String {
        // SAFETY: `pam_strerror` is a valid resolved `libpam.so.0` symbol.
        let ptr = unsafe { (self.pam_strerror)(pamh, rc) };
        if ptr.is_null() {
            format!("PAM error ({rc})")
        } else {
            // SAFETY: `pam_strerror` returns a static or PAM-owned C string.
            unsafe { CStr::from_ptr(ptr) }
                .to_string_lossy()
                .into_owned()
        }
    }
}

impl Drop for PamLibrary {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: `handle` was returned by `dlopen`.
            unsafe {
                libc::dlclose(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

unsafe fn resolve_symbol<T: Copy>(handle: *mut c_void, sym: &CStr) -> Result<T, String> {
    // Clear any stale dlerror before dlsym.
    let _ = libc::dlerror();
    let ptr = libc::dlsym(handle, sym.as_ptr());
    if ptr.is_null() {
        let name = sym.to_string_lossy();
        return Err(last_dlerror().unwrap_or_else(|| format!("missing PAM symbol `{name}`")));
    }
    if std::mem::size_of::<T>() != std::mem::size_of::<*mut c_void>() {
        return Err("unexpected symbol pointer size".into());
    }
    Ok(std::mem::transmute_copy(&ptr))
}

fn last_dlerror() -> Option<String> {
    // SAFETY: `dlerror` returns a thread-local C string or null.
    let err = unsafe { libc::dlerror() };
    if err.is_null() {
        None
    } else {
        // SAFETY: non-null `dlerror` pointer is NUL-terminated.
        Some(
            unsafe { CStr::from_ptr(err) }
                .to_string_lossy()
                .into_owned(),
        )
    }
}

struct PamHandleGuard<'a> {
    lib: &'a PamLibrary,
    pamh: *mut PamHandle,
    last_rc: c_int,
}

impl Drop for PamHandleGuard<'_> {
    fn drop(&mut self) {
        if !self.pamh.is_null() {
            // SAFETY: `self.pamh` was initialized by `pam_start`.
            unsafe {
                (self.lib.pam_end)(self.pamh, self.last_rc);
            }
            self.pamh = ptr::null_mut();
        }
    }
}

/// Linux-PAM authentication backend using runtime `dlopen("libpam.so.0")`,
/// avoiding any build-time `libpam0g-dev` header or `.so` symlink dependency.
#[derive(Debug, Clone)]
pub struct LinuxPamBackend {
    service_name: String,
    library_name: String,
}

impl LinuxPamBackend {
    /// Creates a `LinuxPamBackend` using `PARDUS_LOCK_PAM_SERVICE` (default `"login"`).
    pub fn new() -> Self {
        let service_name = std::env::var(PAM_SERVICE_ENV)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_PAM_SERVICE.to_string());
        Self {
            service_name,
            library_name: DEFAULT_PAM_LIBRARY.to_string(),
        }
    }

    /// Creates a `LinuxPamBackend` targeting an explicit PAM service name.
    pub fn with_service(service_name: impl Into<String>) -> Self {
        let svc = service_name.into();
        let trimmed = svc.trim();
        Self {
            service_name: if trimmed.is_empty() {
                DEFAULT_PAM_SERVICE.to_string()
            } else {
                trimmed.to_string()
            },
            library_name: DEFAULT_PAM_LIBRARY.to_string(),
        }
    }

    /// Overrides the shared library name loaded via `dlopen` (useful for testing `PamUnavailable`).
    pub fn with_library(mut self, library_name: impl Into<String>) -> Self {
        self.library_name = library_name.into();
        self
    }

    /// Returns the configured PAM service name.
    pub fn service_name(&self) -> &str {
        &self.service_name
    }

    fn map_pam_failure(lib: &PamLibrary, pamh: *mut PamHandle, rc: c_int) -> AuthOutcome {
        match rc {
            PAM_AUTH_ERR | PAM_USER_UNKNOWN | PAM_MAXTRIES | PAM_CRED_INSUFFICIENT => {
                AuthOutcome::InvalidCredentials
            }
            PAM_AUTHINFO_UNAVAIL | PAM_ACCT_EXPIRED | PAM_NEW_AUTHTOK_REQD | PAM_PERM_DENIED => {
                AuthOutcome::ServiceError(lib.strerror(pamh, rc))
            }
            _ => AuthOutcome::ServiceError(lib.strerror(pamh, rc)),
        }
    }
}

impl Default for LinuxPamBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthBackend for LinuxPamBackend {
    fn authenticate(&self, username: &str, secret: &mut SecretBuffer) -> AuthOutcome {
        let guard = SecretClearGuard { secret };

        let user_trimmed = username.trim();
        if user_trimmed.is_empty() || guard.secret.is_empty() {
            return AuthOutcome::EmptyCredentials;
        }

        let Ok(service_cstr) = CString::new(self.service_name.as_str()) else {
            return AuthOutcome::ServiceError("invalid PAM service name".into());
        };
        let Ok(user_cstr) = CString::new(user_trimmed) else {
            return AuthOutcome::InvalidCredentials;
        };

        let lib = match PamLibrary::load(&self.library_name) {
            Ok(lib) => lib,
            Err(err) => return AuthOutcome::PamUnavailable(err),
        };

        let mut conv_state = PamConvState {
            username: user_trimmed,
            secret: guard.secret,
        };
        let conv = PamConv {
            conv: Some(pam_conversation),
            appdata_ptr: (&mut conv_state as *mut PamConvState<'_>) as *mut c_void,
        };

        let mut pamh: *mut PamHandle = ptr::null_mut();
        // SAFETY: `service_cstr`, `user_cstr`, `&conv`, and `&mut pamh` are valid pointers.
        let start_rc =
            unsafe { (lib.pam_start)(service_cstr.as_ptr(), user_cstr.as_ptr(), &conv, &mut pamh) };
        let mut handle_guard = PamHandleGuard {
            lib: &lib,
            pamh,
            last_rc: start_rc,
        };

        if start_rc != PAM_SUCCESS || handle_guard.pamh.is_null() {
            let msg = lib.strerror(handle_guard.pamh, start_rc);
            return AuthOutcome::ServiceError(msg);
        }

        // SAFETY: `handle_guard.pamh` is an active PAM handle initialized by `pam_start`.
        let auth_rc =
            unsafe { (lib.pam_authenticate)(handle_guard.pamh, PAM_DISALLOW_NULL_AUTHTOK) };
        handle_guard.last_rc = auth_rc;
        if auth_rc != PAM_SUCCESS {
            return Self::map_pam_failure(&lib, handle_guard.pamh, auth_rc);
        }

        // SAFETY: `handle_guard.pamh` passed authentication; verify account status.
        let acct_rc = unsafe { (lib.pam_acct_mgmt)(handle_guard.pamh, 0) };
        handle_guard.last_rc = acct_rc;
        if acct_rc != PAM_SUCCESS {
            return Self::map_pam_failure(&lib, handle_guard.pamh, acct_rc);
        }

        AuthOutcome::Authenticated
    }

    fn backend_description(&self) -> &'static str {
        "Linux-PAM (dlopen libpam.so.0)"
    }
}

/// Decision produced by [`LockController`] on an unlock submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnlockDecision {
    Unlocked,
    Denied {
        outcome: AuthOutcome,
        cooldown_secs: u64,
    },
    RateLimited {
        remaining_secs: u64,
    },
}

/// Returns the default per-user lock state file path for persisting failed attempt counters.
pub fn default_lock_state_path() -> PathBuf {
    if let Ok(state_home) = std::env::var("XDG_STATE_HOME") {
        let trimmed = state_home.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join("pardus-pure/lock_state");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join(".local/state/pardus-pure/lock_state");
        }
    }
    let uid = unsafe { libc::geteuid() };
    PathBuf::from(format!("/tmp/pardus-pure-lock-{uid}/lock_state"))
}

fn ensure_private_parent_dir(parent: &Path) -> Result<(), String> {
    if !parent.exists() {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)
            .map_err(|e| format!("failed to create private dir {parent:?}: {e}"))?;
        // Enforce 0700 on the leaf directory we just created (independent of process umask).
        fs::set_permissions(parent, Permissions::from_mode(0o700))
            .map_err(|e| format!("failed to chmod 0700 newly created dir {parent:?}: {e}"))?;
    }

    let meta = fs::symlink_metadata(parent)
        .map_err(|e| format!("failed to stat parent dir {parent:?}: {e}"))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(format!("parent path {parent:?} is not a real directory"));
    }
    let euid = unsafe { libc::geteuid() };
    if meta.uid() != euid {
        return Err(format!(
            "parent dir {parent:?} owner uid {} != effective uid {euid}",
            meta.uid()
        ));
    }
    let mode = meta.permissions().mode() & 0o777;
    if (mode & 0o077) != 0 {
        return Err(format!(
            "parent dir {parent:?} has unsafe permissions {mode:04o} (expected 0700)"
        ));
    }
    Ok(())
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn load_persisted_lock_state(path: &Path, now: Instant) -> Result<(u32, Option<Instant>), String> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((0, None)),
        Err(e) => {
            return Err(format!(
                "failed to open persisted lock state {path:?} with O_NOFOLLOW: {e}"
            ));
        }
    };
    let meta = file
        .metadata()
        .map_err(|e| format!("failed to fstat persisted lock state {path:?}: {e}"))?;
    if !meta.is_file() {
        return Err(format!(
            "persisted lock state {path:?} is not a regular file"
        ));
    }
    let euid = unsafe { libc::geteuid() };
    if meta.uid() != euid {
        return Err(format!(
            "persisted lock state {path:?} owner uid {} != euid {euid}",
            meta.uid()
        ));
    }
    let mode = meta.permissions().mode() & 0o777;
    if mode != 0o600 {
        return Err(format!(
            "persisted lock state {path:?} mode {mode:04o} != 0600"
        ));
    }
    if meta.len() > MAX_LEGACY_LOCK_STATE_BYTES {
        return Err(format!(
            "persisted lock state {path:?} size {} exceeds {MAX_LEGACY_LOCK_STATE_BYTES} bytes",
            meta.len()
        ));
    }
    let mut raw = String::new();
    file.take(MAX_LEGACY_LOCK_STATE_BYTES + 1)
        .read_to_string(&mut raw)
        .map_err(|e| format!("failed to read persisted lock state {path:?}: {e}"))?;
    if raw.len() as u64 > MAX_LEGACY_LOCK_STATE_BYTES {
        return Err(format!(
            "persisted lock state {path:?} read exceeded {MAX_LEGACY_LOCK_STATE_BYTES} bytes"
        ));
    }
    let mut parts = raw.trim().split(':');
    let attempts = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or_else(|| format!("malformed attempts in persisted lock state {path:?}"))?;
    let until_unix = parts
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| format!("malformed timestamp in persisted lock state {path:?}"))?;
    if parts.next().is_some() {
        return Err(format!(
            "unexpected extra fields in persisted lock state {path:?}"
        ));
    }
    let now_unix = current_unix_secs();
    let max_cap = 30u64;
    let cooldown_until = if until_unix > now_unix {
        let rem = (until_unix - now_unix).min(max_cap);
        Some(now + Duration::from_secs(rem))
    } else {
        None
    };
    Ok((attempts, cooldown_until))
}

const MAX_LEGACY_LOCK_STATE_BYTES: u64 = 256;

fn migrate_legacy_lock_state(legacy_path: &Path, new_path: &Path) -> Result<bool, String> {
    if new_path.exists() {
        return Ok(false);
    }
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(legacy_path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => {
            return Err(format!(
                "refusing legacy migration: failed to open {legacy_path:?} with O_NOFOLLOW: {e}"
            ));
        }
    };
    let meta = file
        .metadata()
        .map_err(|e| format!("failed to fstat legacy lock state {legacy_path:?}: {e}"))?;
    if !meta.is_file() {
        return Err(format!(
            "refusing legacy migration: {legacy_path:?} is not a regular file"
        ));
    }
    let euid = unsafe { libc::geteuid() };
    if meta.uid() != euid {
        return Err(format!(
            "refusing legacy migration: {legacy_path:?} uid {} != euid {euid}",
            meta.uid()
        ));
    }
    let mode = meta.permissions().mode() & 0o777;
    if mode != 0o600 {
        return Err(format!(
            "refusing legacy migration: {legacy_path:?} mode {mode:04o} != 0600"
        ));
    }
    if meta.len() > MAX_LEGACY_LOCK_STATE_BYTES {
        return Err(format!(
            "refusing legacy migration: {legacy_path:?} size {} exceeds {MAX_LEGACY_LOCK_STATE_BYTES} bytes",
            meta.len()
        ));
    }
    let mut raw = String::new();
    file.take(MAX_LEGACY_LOCK_STATE_BYTES + 1)
        .read_to_string(&mut raw)
        .map_err(|e| format!("failed to read legacy lock state {legacy_path:?}: {e}"))?;
    if raw.len() as u64 > MAX_LEGACY_LOCK_STATE_BYTES {
        return Err(format!(
            "refusing legacy migration: {legacy_path:?} read exceeded {MAX_LEGACY_LOCK_STATE_BYTES} bytes"
        ));
    }
    let mut parts = raw.trim().split(':');
    let attempts = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or_else(|| {
            format!("refusing legacy migration: malformed attempts in {legacy_path:?}")
        })?;
    let until_unix = parts
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| {
            format!("refusing legacy migration: malformed timestamp in {legacy_path:?}")
        })?;
    if parts.next().is_some() {
        return Err(format!(
            "refusing legacy migration: unexpected extra fields in {legacy_path:?}"
        ));
    }
    let rem_cd = until_unix.saturating_sub(current_unix_secs()).min(30);
    save_persisted_lock_state(new_path, attempts, rem_cd)?;
    if let Err(err) = fs::remove_file(legacy_path) {
        eprintln!(
            "pardus-pure-auth: migrated to {new_path:?} but failed to remove legacy file {legacy_path:?}: {err}"
        );
    }
    Ok(true)
}

fn save_persisted_lock_state(
    path: &Path,
    failed_attempts: u32,
    cooldown_secs: u64,
) -> Result<(), String> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    save_persisted_lock_state_with_seq(path, failed_attempts, cooldown_secs, &TMP_SEQ)
}

fn save_persisted_lock_state_with_seq(
    path: &Path,
    failed_attempts: u32,
    cooldown_secs: u64,
    seq_counter: &AtomicU64,
) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Err(format!("lock state path {path:?} has no parent directory"));
    };
    ensure_private_parent_dir(parent)?;
    let until_unix = if cooldown_secs > 0 {
        current_unix_secs().saturating_add(cooldown_secs.min(30))
    } else {
        0
    };
    let payload = format!("{failed_attempts}:{until_unix}\n");
    let mut opened = None;
    for _ in 0..8 {
        let seq = seq_counter.fetch_add(1, Ordering::Relaxed);
        let candidate = path.with_extension(format!("tmp.{}.{seq}", std::process::id()));
        match OpenOptions::new()
            .create_new(true)
            .write(true)
            .custom_flags(libc::O_NOFOLLOW)
            .mode(0o600)
            .open(&candidate)
        {
            Ok(file) => {
                opened = Some((candidate, file));
                break;
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(format!("failed to open lock state {candidate:?}: {err}"));
            }
        }
    }
    let Some((tmp_path, mut file)) = opened else {
        return Err(format!(
            "exhausted unique temp file candidates for {path:?}"
        ));
    };
    if let Err(err) = file.set_permissions(Permissions::from_mode(0o600)) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("failed to fchmod 0600 {tmp_path:?}: {err}"));
    }
    if let Err(err) = file
        .write_all(payload.as_bytes())
        .and_then(|()| file.sync_all())
    {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("failed to write lock state {tmp_path:?}: {err}"));
    }
    drop(file);
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("failed to rename {tmp_path:?} -> {path:?}: {err}"));
    }
    if let Err(err) = File::open(parent).and_then(|dir| dir.sync_all()) {
        return Err(format!(
            "rename succeeded ({path:?} may already contain new state) but parent dir fsync failed: {err}"
        ));
    }
    Ok(())
}

/// Pure-Rust lock state machine with bounded exponential-step cooldowns
/// (1-3 -> 0s, 4-5 -> 5s, 6-7 -> 15s, >=8 -> 30s cap; never permanent DoS)
/// and optional atomic file persistence across shell restarts.
pub struct LockController<B: AuthBackend> {
    backend: B,
    is_locked: bool,
    failed_attempts: u32,
    cooldown_until: Option<Instant>,
    state_path: Option<PathBuf>,
    persistence_error: Option<String>,
}

impl<B: AuthBackend> LockController<B> {
    /// Creates a new `LockController` starting in the locked (fail-closed) state.
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            is_locked: true,
            failed_attempts: 0,
            cooldown_until: None,
            state_path: None,
            persistence_error: None,
        }
    }

    /// Creates a locked `LockController` backed by atomic `0600` file persistence.
    pub fn new_with_persistence(backend: B, state_path: PathBuf) -> Self {
        let euid = unsafe { libc::geteuid() };
        let fallback_new = PathBuf::from(format!("/tmp/pardus-pure-lock-{euid}/lock_state"));
        let legacy = if state_path == fallback_new {
            Some(PathBuf::from("/tmp/pardus-pure-lock-state"))
        } else {
            None
        };
        Self::new_with_persistence_and_legacy(backend, state_path, legacy.as_deref())
    }

    /// Internal constructor accepting an explicit legacy fallback path so fail-closed
    /// migration errors can be deterministically verified in unit/integration tests.
    pub fn new_with_persistence_and_legacy(
        backend: B,
        state_path: PathBuf,
        legacy_path: Option<&Path>,
    ) -> Self {
        let mut persistence_error = None;
        if let Some(legacy) = legacy_path {
            if let Err(err) = migrate_legacy_lock_state(legacy, &state_path) {
                eprintln!("pardus-pure-auth: {err}");
                persistence_error = Some(err);
            }
        }
        let (failed_attempts, cooldown_until) = if persistence_error.is_none() {
            match load_persisted_lock_state(&state_path, Instant::now()) {
                Ok(loaded) => loaded,
                Err(err) => {
                    eprintln!("pardus-pure-auth: {err}");
                    persistence_error = Some(err);
                    (0, None)
                }
            }
        } else {
            (0, None)
        };
        Self {
            backend,
            is_locked: true,
            failed_attempts,
            cooldown_until,
            state_path: Some(state_path),
            persistence_error,
        }
    }

    /// Creates a new `LockController` starting in the unlocked state.
    pub fn new_unlocked(backend: B) -> Self {
        Self {
            backend,
            is_locked: false,
            failed_attempts: 0,
            cooldown_until: None,
            state_path: None,
            persistence_error: None,
        }
    }

    /// Returns `true` while the session is locked.
    pub fn is_locked(&self) -> bool {
        self.is_locked
    }

    /// Returns the number of consecutive failed credential attempts since last unlock.
    pub fn failed_attempts(&self) -> u32 {
        self.failed_attempts
    }

    /// Returns remaining whole seconds of active cooldown at `now`, or `0` if none.
    pub fn remaining_cooldown_secs(&self, now: Instant) -> u64 {
        match self.cooldown_until {
            Some(until) if until > now => {
                let rem = until.duration_since(now);
                (rem.as_millis().div_ceil(1000)).max(1) as u64
            }
            _ => 0,
        }
    }

    /// Computes the cooldown seconds corresponding to `attempts` failed attempts.
    pub fn cooldown_for_attempts(attempts: u32) -> u64 {
        match attempts {
            0..=3 => 0,
            4..=5 => 5,
            6..=7 => 15,
            _ => 30,
        }
    }

    /// Locks the session while preserving active failure counts and cooldown timers.
    pub fn lock(&mut self) {
        self.is_locked = true;
    }

    /// Returns a reference to the underlying authentication backend.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Validates persistence health, cooldown, and non-empty credentials before dispatching authentication.
    pub fn precheck_submit(
        &self,
        username: &str,
        secret: &SecretBuffer,
        now: Instant,
    ) -> Option<UnlockDecision> {
        if let Some(ref err) = self.persistence_error {
            return Some(UnlockDecision::Denied {
                outcome: AuthOutcome::ServiceError(format!(
                    "lock state persistence error (fail-closed): {err}"
                )),
                cooldown_secs: 0,
            });
        }
        let remaining_secs = self.remaining_cooldown_secs(now);
        if remaining_secs > 0 {
            return Some(UnlockDecision::RateLimited { remaining_secs });
        }
        if username.trim().is_empty() || secret.is_empty() {
            return Some(UnlockDecision::Denied {
                outcome: AuthOutcome::EmptyCredentials,
                cooldown_secs: 0,
            });
        }
        None
    }

    /// Applies an [`AuthOutcome`] produced by the backend and updates lock/cooldown state.
    pub fn apply_outcome(&mut self, outcome: AuthOutcome, now: Instant) -> UnlockDecision {
        if let Some(ref err) = self.persistence_error {
            self.is_locked = true;
            return UnlockDecision::Denied {
                outcome: AuthOutcome::ServiceError(format!(
                    "lock state persistence error (fail-closed): {err}"
                )),
                cooldown_secs: 0,
            };
        }
        match outcome {
            AuthOutcome::Authenticated => {
                if let Some(ref path) = self.state_path {
                    if let Err(err) = save_persisted_lock_state(path, 0, 0) {
                        eprintln!("pardus-pure-auth: {err}");
                        self.is_locked = true;
                        self.persistence_error = Some(err.clone());
                        return UnlockDecision::Denied {
                            outcome: AuthOutcome::ServiceError(format!(
                                "lock state persistence write failed (fail-closed): {err}"
                            )),
                            cooldown_secs: 0,
                        };
                    }
                }
                self.is_locked = false;
                self.failed_attempts = 0;
                self.cooldown_until = None;
                UnlockDecision::Unlocked
            }
            AuthOutcome::EmptyCredentials => {
                self.is_locked = true;
                UnlockDecision::Denied {
                    outcome: AuthOutcome::EmptyCredentials,
                    cooldown_secs: 0,
                }
            }
            AuthOutcome::InvalidCredentials => {
                self.is_locked = true;
                self.failed_attempts = self.failed_attempts.saturating_add(1);
                let cooldown_secs = Self::cooldown_for_attempts(self.failed_attempts);
                self.cooldown_until = if cooldown_secs > 0 {
                    Some(now + Duration::from_secs(cooldown_secs))
                } else {
                    None
                };
                if let Some(ref path) = self.state_path {
                    if let Err(err) =
                        save_persisted_lock_state(path, self.failed_attempts, cooldown_secs)
                    {
                        eprintln!("pardus-pure-auth: {err}");
                        self.persistence_error = Some(err);
                    }
                }
                UnlockDecision::Denied {
                    outcome: AuthOutcome::InvalidCredentials,
                    cooldown_secs,
                }
            }
            AuthOutcome::PamUnavailable(_) | AuthOutcome::ServiceError(_) => {
                self.is_locked = true;
                UnlockDecision::Denied {
                    outcome,
                    cooldown_secs: 0,
                }
            }
        }
    }

    /// Synchronously evaluates rate limits, invokes the backend, zeroizes `secret`,
    /// and updates lock state.
    pub fn submit(
        &mut self,
        username: &str,
        secret: &mut SecretBuffer,
        now: Instant,
    ) -> UnlockDecision {
        let guard = SecretClearGuard { secret };

        if let Some(decision) = self.precheck_submit(username, guard.secret, now) {
            return decision;
        }

        let outcome = self.backend.authenticate(username, guard.secret);
        guard.secret.clear();
        self.apply_outcome(outcome, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
    use std::sync::Arc;

    struct StubBackend {
        outcome: AuthOutcome,
        calls: Arc<AtomicUsize>,
    }

    impl AuthBackend for StubBackend {
        fn authenticate(&self, _username: &str, secret: &mut SecretBuffer) -> AuthOutcome {
            self.calls.fetch_add(1, AtomicOrdering::SeqCst);
            secret.clear();
            self.outcome.clone()
        }

        fn backend_description(&self) -> &'static str {
            "stub"
        }
    }

    #[test]
    fn secret_buffer_zeroizes_capacity_and_redacts_debug() {
        let mut s = SecretBuffer::from_string("s3cr3t-password".to_string());
        assert_eq!(format!("{s:?}"), "SecretBuffer([REDACTED])");
        let cap = s.buf.capacity();
        assert!(cap >= "s3cr3t-password".len());
        let ptr = s.buf.as_ptr();

        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
        // SAFETY: `s` is still alive and owns the `cap`-byte allocation.
        let backing = unsafe { std::slice::from_raw_parts(ptr, cap) };
        assert!(backing.iter().all(|&b| b == 0));
    }

    #[test]
    fn current_username_returns_non_empty_name() {
        let name = current_username().expect("current_username must resolve on Linux");
        assert!(!name.trim().is_empty());
    }

    #[test]
    fn linux_pam_backend_rejects_empty_and_handles_missing_library() {
        let backend =
            LinuxPamBackend::with_service("login").with_library("libpam_nonexistent_test.so.0");
        let mut empty = SecretBuffer::from_slice(b"");
        assert_eq!(
            backend.authenticate("pardus", &mut empty),
            AuthOutcome::EmptyCredentials
        );

        let mut pw = SecretBuffer::from_slice(b"pardus");
        let outcome = backend.authenticate("pardus", &mut pw);
        assert!(pw.is_empty());
        assert!(matches!(outcome, AuthOutcome::PamUnavailable(_)));
    }

    #[test]
    fn lock_controller_rate_limit_and_fail_closed_transitions() {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut ctrl = LockController::new(StubBackend {
            outcome: AuthOutcome::InvalidCredentials,
            calls: Arc::clone(&calls),
        });
        let t0 = Instant::now();

        // Empty secret does not call backend or increment failed_attempts.
        let mut empty = SecretBuffer::from_slice(b"");
        assert_eq!(
            ctrl.submit("pardus", &mut empty, t0),
            UnlockDecision::Denied {
                outcome: AuthOutcome::EmptyCredentials,
                cooldown_secs: 0,
            }
        );
        assert_eq!(ctrl.failed_attempts(), 0);
        assert_eq!(calls.load(AtomicOrdering::SeqCst), 0);

        // Attempts 1..=3: 0s cooldown.
        for expected in 1..=3 {
            let mut bad = SecretBuffer::from_slice(b"wrong");
            let dec = ctrl.submit("pardus", &mut bad, t0);
            assert!(bad.is_empty());
            assert_eq!(
                dec,
                UnlockDecision::Denied {
                    outcome: AuthOutcome::InvalidCredentials,
                    cooldown_secs: 0,
                }
            );
            assert_eq!(ctrl.failed_attempts(), expected);
            assert!(ctrl.is_locked());
        }

        // Attempt 4: 5s cooldown.
        let mut bad4 = SecretBuffer::from_slice(b"wrong");
        assert_eq!(
            ctrl.submit("pardus", &mut bad4, t0),
            UnlockDecision::Denied {
                outcome: AuthOutcome::InvalidCredentials,
                cooldown_secs: 5,
            }
        );

        // During cooldown, backend is not called, even after lock().
        ctrl.lock();
        let before = calls.load(AtomicOrdering::SeqCst);
        let mut attempt_during_cd = SecretBuffer::from_slice(b"wrong");
        assert_eq!(
            ctrl.submit(
                "pardus",
                &mut attempt_during_cd,
                t0 + Duration::from_secs(2)
            ),
            UnlockDecision::RateLimited { remaining_secs: 3 }
        );
        assert!(attempt_during_cd.is_empty());
        assert_eq!(calls.load(AtomicOrdering::SeqCst), before);
    }

    #[test]
    fn pre_existing_tmp_file_collision_retries_without_modifying_existing_file() {
        let dir =
            std::env::temp_dir().join(format!("pardus_pure_tmp_collision_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .unwrap();
        fs::set_permissions(&dir, Permissions::from_mode(0o700)).unwrap();

        let state_path = dir.join("lock_state");
        let first_candidate = state_path.with_extension(format!("tmp.{}.0", std::process::id()));
        fs::write(&first_candidate, "DO_NOT_TOUCH").unwrap();

        let seq = AtomicU64::new(0);
        save_persisted_lock_state_with_seq(&state_path, 5, 15, &seq).unwrap();

        assert_eq!(
            fs::read_to_string(&first_candidate).unwrap(),
            "DO_NOT_TOUCH",
            "pre-existing candidate file must remain completely untouched"
        );
        assert_eq!(
            seq.load(Ordering::Relaxed),
            2,
            "must advance past seq 0 to seq 1"
        );
        let (attempts, cd) = load_persisted_lock_state(&state_path, Instant::now()).unwrap();
        assert_eq!(attempts, 5);
        assert!(cd.is_some());
        let mode = fs::metadata(&state_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);

        let second_candidate = state_path.with_extension(format!("tmp.{}.1", std::process::id()));
        assert!(
            !second_candidate.exists(),
            "succeeded temporary candidate must not remain after rename"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_migration_accepts_strict_0600_and_rejects_unsafe_mode() {
        let base =
            std::env::temp_dir().join(format!("pardus_pure_legacy_mig_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        // 1. Safe 0600 legacy file owned by current UID migrates cleanly and removes legacy file.
        let legacy_ok = base.join("legacy_ok");
        let new_ok = base.join("private_ok/lock_state");
        let until = current_unix_secs() + 20;
        fs::write(&legacy_ok, format!("6:{until}\n")).unwrap();
        fs::set_permissions(&legacy_ok, Permissions::from_mode(0o600)).unwrap();

        assert!(migrate_legacy_lock_state(&legacy_ok, &new_ok).unwrap());
        assert!(
            !legacy_ok.exists(),
            "migrated legacy file should be removed"
        );
        let (attempts, cd) = load_persisted_lock_state(&new_ok, Instant::now()).unwrap();
        assert_eq!(attempts, 6);
        assert!(cd.is_some());

        // 2. Unsafe 0644 legacy file is rejected fail-closed without creating new state.
        let legacy_bad = base.join("legacy_bad");
        let new_bad = base.join("private_bad/lock_state");
        fs::write(&legacy_bad, format!("7:{until}\n")).unwrap();
        fs::set_permissions(&legacy_bad, Permissions::from_mode(0o644)).unwrap();

        assert!(migrate_legacy_lock_state(&legacy_bad, &new_bad).is_err());
        assert!(!new_bad.exists(), "unsafe legacy file must not be migrated");

        // 3. Symlink legacy path is rejected via O_NOFOLLOW.
        let symlink_target = base.join("real_target");
        fs::write(&symlink_target, format!("5:{until}\n")).unwrap();
        fs::set_permissions(&symlink_target, Permissions::from_mode(0o600)).unwrap();
        let legacy_sym = base.join("legacy_sym");
        std::os::unix::fs::symlink(&symlink_target, &legacy_sym).unwrap();
        let new_sym = base.join("private_sym/lock_state");
        assert!(migrate_legacy_lock_state(&legacy_sym, &new_sym).is_err());
        assert!(
            !new_sym.exists(),
            "symlink legacy file must not be migrated"
        );

        // 4. Oversized (>256B) legacy file is rejected fail-closed.
        let legacy_big = base.join("legacy_big");
        let new_big = base.join("private_big/lock_state");
        fs::write(&legacy_big, "9:".to_string() + &"0".repeat(300)).unwrap();
        fs::set_permissions(&legacy_big, Permissions::from_mode(0o600)).unwrap();
        assert!(migrate_legacy_lock_state(&legacy_big, &new_big).is_err());
        assert!(!new_big.exists());

        // 5. Persistence failure (destination parent is unsafe 0755) preserves legacy file.
        let legacy_keep = base.join("legacy_keep");
        fs::write(&legacy_keep, format!("4:{until}\n")).unwrap();
        fs::set_permissions(&legacy_keep, Permissions::from_mode(0o600)).unwrap();
        let unsafe_dest_dir = base.join("unsafe_dest_0755");
        fs::create_dir_all(&unsafe_dest_dir).unwrap();
        fs::set_permissions(&unsafe_dest_dir, Permissions::from_mode(0o755)).unwrap();
        let new_fail = unsafe_dest_dir.join("lock_state");
        assert!(migrate_legacy_lock_state(&legacy_keep, &new_fail).is_err());
        assert!(
            legacy_keep.exists(),
            "legacy lockout must be preserved when persistence fails"
        );

        let _ = fs::remove_dir_all(&base);
    }
}
