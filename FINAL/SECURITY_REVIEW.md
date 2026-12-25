# Security Review (`FINAL/SECURITY_REVIEW.md`)

- **Scope:** Lock screen authentication & compositor isolation (`M2`), build-time vs. live S7 SSH configuration (`R3`), credential-free build manifests (`M3`), and Halium 11 / Linux `3.18.140` platform security boundaries.
- **Verification Basis:** Source audit of `crates/pardus-pure-core/src/auth.rs`, `crates/pardus-pure-shell/src/{lock.rs,main.rs}`, `crates/pardus-pure-core/tests/lock_security.rs` (`8/8` pass), `scripts/build-pardus-mobile-rootfs.sh`, `devices/common/scripts/{validate-device-profile.py,render-build-manifest.py}`, ARM64 sysroot inspection, and live Galaxy S7 (`root@10.15.19.82`) `sshd -T` and `wayland-0` probes.

---

## 1. Lock Screen Authentication & Zeroization Architecture (M2)

### 1.1 Resolved Vulnerability
Prior to M2 (`AUDIT/INITIAL_AUDIT.md`), `crates/pardus-pure-shell/src/lock.rs` dismissed the lock screen unconditionally inside `GestureDrag::connect_drag_end` whenever `dy < -80.0 && (-dy) > dx.abs() * 1.1`, setting `lock_visible = false` with zero authentication, `KeyboardMode::OnDemand`, and no `delete-event` or `unmap` guards.

### 1.2 Runtime `dlopen` PAM Integration (`crates/pardus-pure-core/src/auth.rs`)
- **Zero Build-Time Header Dependency:** Neither the WSL2 `amd64` host nor the `/home/gemini/pardus23-mobile-build/rootfs` `arm64` sysroot installs `libpam0g-dev` (`/usr/include/security/pam_appl.h` or `libpam.so`). `LinuxPamBackend` loads `libpam.so.0` dynamically via `libc::dlopen(c"libpam.so.0", libc::RTLD_NOW)` and resolves `LIBPAM_1.0` ABI symbols (`pam_start`, `pam_authenticate`, `pam_acct_mgmt`, `pam_end`, `pam_strerror`).
- **Unprivileged Account Verification:** On the target Pardus 23 sysroot, `/sbin/unix_chkpwd` is setgid-`shadow` (`-rwxr-sr-x`, `2755`), permitting `User=pardus` (`UID 1000`) to verify its own password via `pam_unix.so` under service `"login"` (overridable via `PARDUS_LOCK_PAM_SERVICE`). `current_username()` resolves the active account safely via `libc::geteuid()` + `libc::getpwuid_r()` with `$USER` / `$LOGNAME` fallback.
- **Empty & Null-Password Hardening:** Empty usernames or empty `SecretBuffer` instances return `AuthOutcome::EmptyCredentials` **before** `dlopen` or `pam_start`, preventing `pam_unix.so nullok` acceptance. Additionally, `pam_authenticate` passes `PAM_DISALLOW_NULL_AUTHTOK` (`0x0001`).
- **Hardened `pam_conversation`:**
  - Enforces `0 < num_msg <= 16` (`MAX_PAM_MESSAGES`) and non-null `msg`/`resp`/`appdata_ptr`.
  - Supplies the secret only on `PAM_PROMPT_ECHO_OFF` (`libc::calloc` ownership transferred to `libpam`).
  - On `PAM_PROMPT_ECHO_ON`, supplies the username only when prompted with `"login"` / `"user"` and returns `PAM_CONV_ERR` for unexpected echo-on prompts (never leaks secret bytes).
  - On error, `cleanup_pam_responses` overwrites every allocated C response buffer via `ptr::write_volatile` + `compiler_fence(Ordering::SeqCst)` before `libc::free`.
- **RAII Handle Cleanup:** `PamHandleGuard` guarantees `pam_end(pamh, last_rc)` and `PamLibrary::drop` guarantees `libc::dlclose`.

### 1.3 Volatile Memory Zeroization (`SecretBuffer`)
- `SecretBuffer` (`auth.rs:40-119`) wipes **all allocated capacity** (`0..self.buf.capacity()`, not just `len()`) via `std::ptr::write_volatile(..., 0u8)` followed by `std::sync::atomic::compiler_fence(Ordering::SeqCst)` on both `clear()` and `Drop`.
- `fmt::Debug` prints `"SecretBuffer([REDACTED])"`.
- `SecretClearGuard` wraps `secret` inside `LinuxPamBackend::authenticate` so every return path (including early exits and errors) zeroizes the buffer.
- In `lock.rs:296-297`, `entry_c.set_text("")` clears the GTK entry widget immediately upon extracting bytes into `SecretBuffer` before spawning the worker thread. *(Caveat: GTK3's internal `GtkEntryBuffer` C string management prior to `set_text("")` is controlled by GTK3, not Rust's allocator.)*

### 1.4 Bounded Rate-Limiting & Fail-Closed State Machine (`LockController`)
- `LockController<B: AuthBackend>` (`auth.rs:635-760`) uses injectable `Instant` timestamps for deterministic testing:
  - Attempts `1–3`: `0s` cooldown.
  - Attempts `4–5`: `5s` cooldown.
  - Attempts `6–7`: `15s` cooldown.
  - Attempts `>= 8`: `30s` cap (prevents brute force without permanent self-DoS).
- **Bypass Prevention:**
  - Active cooldowns short-circuit in `precheck_submit` (`UnlockDecision::RateLimited`) without invoking `AuthBackend::authenticate`.
  - `EmptyCredentials` does not increment `failed_attempts` (prevents accidental tap-Enter lockouts).
  - `LockController::lock()` sets `is_locked = true` **without** resetting `failed_attempts` or `cooldown_until`.
  - `AuthOutcome::PamUnavailable` and `AuthOutcome::ServiceError` remain strictly **fail-closed** (`is_locked == true`) and display explicit localized error diagnostics.

### 1.5 Shell UI Guards (`crates/pardus-pure-shell/src/{lock.rs,main.rs}`)
- **Layer & Focus:** `Layer::Overlay` anchored to all four edges with `KeyboardMode::Exclusive` (upgraded from `OnDemand`).
- **Two-Page `gtk::Stack` (`"clock"` / `"auth"`):** Swiping up (`dy < -80.0 && (-dy) > dx.abs() * 1.1`) transitions to `"auth"`, focuses `entry`, and calls `set_osk_visible(true)`. It **never** calls `win.hide()` or sets `lock_visible = false`.
- **Non-Blocking Background Thread:** `LinuxPamBackend::authenticate` runs inside `std::thread::spawn`, communicating via `std::sync::mpsc` + `glib::timeout_add_local(25ms)` with `auth_in_flight` and `lock_epoch` guards so PAM `pam_faildelay` never freezes the GTK3 UI or applies stale results after re-lock.
- **Unexpected Dismissal Protection:**
  - `win.connect_delete_event` returns `glib::Propagation::Stop` whenever `state.borrow().lock_visible` is `true`.
  - `win.connect_unmap` re-applies `KeyboardMode::Exclusive` and `w.show_all()` if `lock_visible` is `true`.
  - `main.rs` guards `lock_ui.win.connect_hide` so `top_win` and `nav_ui.win` are only restored when `!state.borrow().lock_visible`.
- **Automated Verification:** `crates/pardus-pure-core/tests/lock_security.rs` (`8/8` pass) + `auth::tests` (`4/4` pass) verify every rule above, including static assertions banning unauthenticated bypasses in `lock.rs`.

---

## 2. Compositor & Live-Deployment Security Caveats (Honest Boundaries)

1. **`ext-session-lock-v1` Absence on `phoc 0.28.0` / `libwlroots7d 0.12.0`:**
   - Verified via `strings` on sysroot binaries and live `wayland-0` global inspection: `phoc 0.28.0` supports `zwlr_layer_shell_v1` and `zwlr_foreign_toplevel_manager_v1`, and **does NOT support `ext-session-lock-v1` (`wlroots >= 0.16`) or `wlr-session-lock-v1`**.
   - Consequently, `Layer::Overlay` + `KeyboardMode::Exclusive` + PAM provides **shell/application-layer lock UI protection**, NOT compositor-enforced session isolation. If `pardus-pure-shell` crashes, underlying application windows could be momentarily visible during the `systemd` `RestartSec=3s` window until the compositor is upgraded to `wlroots >= 0.16`.
2. **Pending Binary Deployment on Live Galaxy S7:**
   - On `2026-12-25`, the live S7 (`/usr/bin/pardus-pure-shell`, `857,040 B`, Dec 23) still executes the **pre-M2** shell build. The hardened M2 ARM64 binary (`922,576 B` / `901K`) has been cross-compiled and verified on WSL2 (`scripts/build-rust-arm64.sh`), awaiting explicit user approval to deploy and test interactively on the physical device.

---

## 3. SSH Configuration Honesty (Build-Time vs. Runtime)

| Source / Environment | `PermitRootLogin` | `PasswordAuthentication` | Notes |
|---|---|---|---|
| `scripts/build-pardus-mobile-rootfs.sh` (commit `f14d32c+`) | `prohibit-password` | `no` | Also locks root password (`passwd -l root`) and expires initial `pardus` password (`chage -d 0 pardus`). |
| `devices/*/*/device.yaml` + `validate-device-profile.py` | `prohibit-password` (or `no`) | `false` | Validator explicitly rejects `ssh_permit_root_login: "yes"` (Gate 1 Check #10, exit `1`). |
| Local WSL2 Sysroot (`/home/gemini/pardus23-mobile-build/rootfs`, Dec 21) | `yes` | `yes` | Pre-`f14d32c` rootfs image. |
| **Live Galaxy S7 (`sshd -T` at `10.15.19.82`, `2026-12-25`)** | `yes` | `yes` | `pubkeyauthentication yes`, `usepam yes`. Live device runs pre-`f14d32c` config. |

- **Decision:** Live S7 SSH settings were **not** modified autonomously so remote USB RNDIS (`10.15.19.82`) / Wi-Fi access cannot be accidentally locked out without explicit user approval and verified key login (`/home/pardus/.ssh/authorized_keys`).

---

## 4. Platform, Halium 11 & Build-Manifest Security

| Area | Evidence | Risk Classification & Mitigation |
|---|---|---|
| **Permissive Halium Device Nodes (`0666`)** | `scripts/build-pardus-mobile-rootfs.sh` (`70-exynos8890.rules`: `mali0`, `ion`, `ump`, `fimg2d`, `mobicore-user`, `binder`, `hwbinder`, `vndbinder`, `anbox-*`, `ashmem`) | **Inherited Halium Prototype Constraint:** Required by current `libhybris`/`phoc` setup; widens local attack surface in multi-user settings. Documented transparently in `docs/SECURITY.md`. |
| **Unconfined Android LXC** | `/var/lib/lxc/android/config` (`lxc.apparmor.profile = unconfined`) | **Platform Constraint:** Linux `3.18.140` Halium container runs unconfined. |
| **Camera Lock Workaround (`0600`)** | `99-exynos8890-fimc-lock.rules` (`video*`, `v4l-subdev*` -> `0600 root:root`) | **Temporary Workaround (`blocked`):** Prevents `fimc-is2` `VIDIOC_ENUMINPUT` infinite kernel loop by denying unprivileged camera access. |
| **Credential-Free Build Manifests** | `devices/common/scripts/render-build-manifest.py` | **Verified Control:** Outputs only profile ID, schema version, arch, support tier, git commit, timestamp, binary names, missing firmware names, and unsupported feature notes — zero passwords, keys, or personal data. |
