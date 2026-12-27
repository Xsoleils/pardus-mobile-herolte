use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pardus_pure_core::auth::{
    AuthBackend, AuthOutcome, LinuxPamBackend, LockController, SecretBuffer, UnlockDecision,
};

fn shell_src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("pardus-pure-shell")
        .join("src")
}

struct MockAuthBackend {
    expected_user: &'static str,
    expected_secret: &'static [u8],
    forced_outcome: Option<AuthOutcome>,
    queued_outcomes: Mutex<VecDeque<AuthOutcome>>,
    calls: Arc<AtomicUsize>,
}

impl MockAuthBackend {
    fn matching(expected_user: &'static str, expected_secret: &'static [u8]) -> Self {
        Self {
            expected_user,
            expected_secret,
            forced_outcome: None,
            queued_outcomes: Mutex::new(VecDeque::new()),
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn always(outcome: AuthOutcome) -> Self {
        Self {
            expected_user: "pardus",
            expected_secret: b"unused",
            forced_outcome: Some(outcome),
            queued_outcomes: Mutex::new(VecDeque::new()),
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn with_queue(outcomes: impl IntoIterator<Item = AuthOutcome>) -> Self {
        Self {
            expected_user: "pardus",
            expected_secret: b"unused",
            forced_outcome: None,
            queued_outcomes: Mutex::new(outcomes.into_iter().collect()),
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl AuthBackend for MockAuthBackend {
    fn authenticate(&self, username: &str, secret: &mut SecretBuffer) -> AuthOutcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let outcome = if let Some(forced) = &self.forced_outcome {
            forced.clone()
        } else if let Some(queued) = self.queued_outcomes.lock().unwrap().pop_front() {
            queued
        } else if username.trim().is_empty() || secret.is_empty() {
            AuthOutcome::EmptyCredentials
        } else if username == self.expected_user && secret.as_bytes() == self.expected_secret {
            AuthOutcome::Authenticated
        } else {
            AuthOutcome::InvalidCredentials
        };
        secret.clear();
        outcome
    }

    fn backend_description(&self) -> &'static str {
        "mock-auth-backend"
    }
}

fn assert_buffer_wiped(secret: &SecretBuffer, ptr: *const u8, original_len: usize) {
    assert!(secret.is_empty(), "SecretBuffer must be empty after wipe");
    assert_eq!(secret.len(), 0, "SecretBuffer len must be 0 after wipe");
    assert!(
        secret.as_bytes().is_empty(),
        "SecretBuffer slice must be empty after wipe"
    );
    if original_len > 0 {
        // SAFETY: `secret` is still alive and owns the heap buffer originally backing `ptr`
        // (Vec::clear preserves capacity and never deallocates).
        let bytes = unsafe { std::slice::from_raw_parts(ptr, original_len) };
        assert!(
            bytes.iter().all(|&b| b == 0),
            "SecretBuffer backing bytes were not zeroized: {bytes:?}"
        );
    }
}

#[test]
fn r2_1_correct_credentials_unlock_and_reset_counters() {
    let t0 = Instant::now();
    let mut ctrl = LockController::new(MockAuthBackend::matching("pardus", b"correct-pin-42"));
    assert!(ctrl.is_locked(), "LockController::new must start locked");

    // Accumulate failures first to verify a subsequent valid login resets both counters and cooldown.
    for _ in 0..4 {
        let mut bad = SecretBuffer::from_slice(b"wrong");
        let dec = ctrl.submit("pardus", &mut bad, t0);
        assert!(matches!(
            dec,
            UnlockDecision::Denied {
                outcome: AuthOutcome::InvalidCredentials,
                ..
            }
        ));
    }
    assert_eq!(ctrl.failed_attempts(), 4);
    assert_eq!(ctrl.remaining_cooldown_secs(t0), 5);

    let after_cooldown = t0 + Duration::from_secs(5);
    let mut good = SecretBuffer::from_string("correct-pin-42".to_string());
    let ptr = good.as_bytes().as_ptr();
    let orig_len = good.len();

    let decision = ctrl.submit("pardus", &mut good, after_cooldown);
    assert_eq!(decision, UnlockDecision::Unlocked);
    assert!(!ctrl.is_locked());
    assert_eq!(ctrl.failed_attempts(), 0);
    assert_eq!(ctrl.remaining_cooldown_secs(after_cooldown), 0);
    assert_eq!(ctrl.backend().call_count(), 5);
    assert_buffer_wiped(&good, ptr, orig_len);
}

#[test]
fn r2_2_incorrect_credentials_stay_locked_and_increment_failures() {
    let t0 = Instant::now();
    let mut ctrl = LockController::new(MockAuthBackend::matching("pardus", b"correct-pin-42"));

    for expected_attempts in 1..=3 {
        let mut bad = SecretBuffer::from_slice(b"bad-password");
        let ptr = bad.as_bytes().as_ptr();
        let orig_len = bad.len();

        let decision = ctrl.submit("pardus", &mut bad, t0);
        assert_eq!(
            decision,
            UnlockDecision::Denied {
                outcome: AuthOutcome::InvalidCredentials,
                cooldown_secs: 0,
            }
        );
        assert!(ctrl.is_locked());
        assert_eq!(ctrl.failed_attempts(), expected_attempts);
        assert_buffer_wiped(&bad, ptr, orig_len);
    }
    assert_eq!(ctrl.backend().call_count(), 3);
}

#[test]
fn r2_3_empty_credentials_rejected_without_penalty_or_pam_dlopen() {
    let t0 = Instant::now();
    let mut ctrl = LockController::new(MockAuthBackend::matching("pardus", b"secret"));

    for (user, secret_bytes) in [
        ("pardus", b"".as_slice()),
        ("", b"secret".as_slice()),
        ("   ", b"secret".as_slice()),
        ("", b"".as_slice()),
    ] {
        let mut secret = SecretBuffer::from_slice(secret_bytes);
        let ptr = secret.as_bytes().as_ptr();
        let orig_len = secret.len();

        let decision = ctrl.submit(user, &mut secret, t0);
        assert_eq!(
            decision,
            UnlockDecision::Denied {
                outcome: AuthOutcome::EmptyCredentials,
                cooldown_secs: 0,
            }
        );
        assert!(ctrl.is_locked());
        assert_eq!(ctrl.failed_attempts(), 0);
        assert_eq!(ctrl.remaining_cooldown_secs(t0), 0);
        assert_eq!(ctrl.backend().call_count(), 0);
        assert_buffer_wiped(&secret, ptr, orig_len);
    }

    // LinuxPamBackend must reject empty secret/username as EmptyCredentials BEFORE touching libpam.so.0.
    let pam =
        LinuxPamBackend::with_service("login").with_library("libpam_nonexistent_for_test.so.0");
    for (user, secret_bytes) in [
        ("pardus", b"".as_slice()),
        ("", b"secret".as_slice()),
        ("  \t ", b"secret".as_slice()),
    ] {
        let mut secret = SecretBuffer::from_slice(secret_bytes);
        let ptr = secret.as_bytes().as_ptr();
        let orig_len = secret.len();
        let outcome = pam.authenticate(user, &mut secret);
        assert_eq!(
            outcome,
            AuthOutcome::EmptyCredentials,
            "Empty credentials for user `{user}` must return EmptyCredentials before dlopen"
        );
        assert_buffer_wiped(&secret, ptr, orig_len);
    }
}

#[test]
fn r2_4_pam_unavailable_fails_closed_with_diagnostic() {
    let t0 = Instant::now();
    let pam =
        LinuxPamBackend::with_service("login").with_library("libpam_nonexistent_for_test.so.0");

    let mut direct_secret = SecretBuffer::from_slice(b"some-password");
    let direct_ptr = direct_secret.as_bytes().as_ptr();
    let direct_len = direct_secret.len();
    let direct_outcome = pam.authenticate("pardus", &mut direct_secret);
    assert_buffer_wiped(&direct_secret, direct_ptr, direct_len);
    match &direct_outcome {
        AuthOutcome::PamUnavailable(msg) => {
            assert!(
                !msg.trim().is_empty(),
                "PamUnavailable must carry diagnostic detail"
            );
        }
        other => panic!("Expected AuthOutcome::PamUnavailable, got {other:?}"),
    }

    let mut ctrl = LockController::new(pam);
    let mut ctrl_secret = SecretBuffer::from_slice(b"some-password");
    let ctrl_ptr = ctrl_secret.as_bytes().as_ptr();
    let ctrl_len = ctrl_secret.len();
    let decision = ctrl.submit("pardus", &mut ctrl_secret, t0);
    assert_buffer_wiped(&ctrl_secret, ctrl_ptr, ctrl_len);

    assert!(ctrl.is_locked(), "PAM unavailability must fail closed");
    assert_eq!(ctrl.failed_attempts(), 0);
    match decision {
        UnlockDecision::Denied {
            outcome: AuthOutcome::PamUnavailable(msg),
            cooldown_secs: 0,
        } => assert!(!msg.trim().is_empty()),
        other => panic!("Expected Denied(PamUnavailable), got {other:?}"),
    }
}

#[test]
fn r2_5_auth_service_failure_fails_closed_with_diagnostic() {
    let t0 = Instant::now();
    let diagnostic = "Authentication service unavailable (pam_acct_mgmt failed)";
    let mut ctrl = LockController::new(MockAuthBackend::always(AuthOutcome::ServiceError(
        diagnostic.to_string(),
    )));

    let mut secret = SecretBuffer::from_slice(b"valid-looking-password");
    let ptr = secret.as_bytes().as_ptr();
    let orig_len = secret.len();

    let decision = ctrl.submit("pardus", &mut secret, t0);
    assert_buffer_wiped(&secret, ptr, orig_len);
    assert!(ctrl.is_locked(), "ServiceError must fail closed");
    assert_eq!(ctrl.failed_attempts(), 0);

    match decision {
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(msg),
            cooldown_secs: 0,
        } => assert_eq!(msg, diagnostic),
        other => panic!("Expected Denied(ServiceError), got {other:?}"),
    }
}

#[test]
fn r2_6_repeated_failures_bounded_backoff_and_recovery_without_permanent_dos() {
    // Verify static mapping directly as well as stateful transitions.
    let expected_table = [
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 0),
        (4, 5),
        (5, 5),
        (6, 15),
        (7, 15),
        (8, 30),
        (9, 30),
        (25, 30),
    ];
    for (attempts, expected_cd) in expected_table {
        assert_eq!(
            LockController::<MockAuthBackend>::cooldown_for_attempts(attempts),
            expected_cd,
            "Unexpected cooldown for {attempts} attempts"
        );
    }

    let mut now = Instant::now();
    let mut ctrl = LockController::new(MockAuthBackend::matching("pardus", b"real-password"));

    let progression = [
        (1u32, 0u64),
        (2, 0),
        (3, 0),
        (4, 5),
        (5, 5),
        (6, 15),
        (7, 15),
        (8, 30),
        (9, 30),
    ];

    for (expected_attempt, expected_cd) in progression {
        let mut wrong = SecretBuffer::from_slice(b"wrong-password");
        let dec = ctrl.submit("pardus", &mut wrong, now);
        assert!(wrong.is_empty());
        assert_eq!(
            dec,
            UnlockDecision::Denied {
                outcome: AuthOutcome::InvalidCredentials,
                cooldown_secs: expected_cd,
            }
        );
        assert_eq!(ctrl.failed_attempts(), expected_attempt);
        assert!(ctrl.is_locked());

        if expected_cd > 0 {
            let calls_before = ctrl.backend().call_count();
            // Even valid credentials must be rate-limited during active cooldown without calling backend.
            let mut valid_too_early = SecretBuffer::from_slice(b"real-password");
            let early_dec =
                ctrl.submit("pardus", &mut valid_too_early, now + Duration::from_secs(1));
            assert!(valid_too_early.is_empty());
            assert_eq!(
                early_dec,
                UnlockDecision::RateLimited {
                    remaining_secs: expected_cd - 1,
                }
            );
            assert_eq!(
                ctrl.backend().call_count(),
                calls_before,
                "Backend must NOT be called during active cooldown"
            );

            // Re-locking during active cooldown must NOT reset or shorten cooldown.
            ctrl.lock();
            assert_eq!(
                ctrl.remaining_cooldown_secs(now + Duration::from_secs(1)),
                expected_cd - 1
            );

            // Advance past cooldown_until before the next attempt.
            now += Duration::from_secs(expected_cd);
            assert_eq!(ctrl.remaining_cooldown_secs(now), 0);
        }
    }

    // No permanent lockout: valid credentials unlock once now >= cooldown_until.
    let mut valid_after_cap = SecretBuffer::from_slice(b"real-password");
    let final_dec = ctrl.submit("pardus", &mut valid_after_cap, now);
    assert!(valid_after_cap.is_empty());
    assert_eq!(final_dec, UnlockDecision::Unlocked);
    assert!(!ctrl.is_locked());
    assert_eq!(ctrl.failed_attempts(), 0);
    assert_eq!(ctrl.remaining_cooldown_secs(now), 0);
}

#[test]
fn r2_7_lock_unlock_transitions_and_secret_buffer_zeroization_and_redaction() {
    // 1. SecretBuffer Drop, clear, and Debug redaction guarantees.
    assert!(
        std::mem::needs_drop::<SecretBuffer>(),
        "SecretBuffer must implement Drop for zeroization"
    );
    let raw_secret = "TopSecret!Pardus#2026";
    let mut secret = SecretBuffer::from_string(raw_secret.to_string());
    let dbg_str = format!("{secret:?}");
    let alt_dbg_str = format!("{secret:#?}");
    assert_eq!(dbg_str, "SecretBuffer([REDACTED])");
    assert_eq!(alt_dbg_str, "SecretBuffer([REDACTED])");
    assert!(!dbg_str.contains(raw_secret));
    assert!(!alt_dbg_str.contains(raw_secret));

    let ptr = secret.as_bytes().as_ptr();
    let orig_len = secret.len();
    secret.clear();
    assert_buffer_wiped(&secret, ptr, orig_len);

    // 2. Lock/unlock transitions + precheck_submit + submit zeroization across outcomes.
    let mut t = Instant::now();
    let backend = MockAuthBackend::with_queue([
        AuthOutcome::Authenticated,
        AuthOutcome::InvalidCredentials,
        AuthOutcome::InvalidCredentials,
        AuthOutcome::InvalidCredentials,
        AuthOutcome::InvalidCredentials,
        AuthOutcome::ServiceError("temporary dbus error".into()),
        AuthOutcome::Authenticated,
    ]);
    let mut ctrl = LockController::new_unlocked(backend);
    assert!(!ctrl.is_locked());

    ctrl.lock();
    assert!(ctrl.is_locked());

    // Unlock #1
    let mut s1 = SecretBuffer::from_slice(b"pw1");
    let p1 = s1.as_bytes().as_ptr();
    let l1 = s1.len();
    assert_eq!(ctrl.submit("pardus", &mut s1, t), UnlockDecision::Unlocked);
    assert_buffer_wiped(&s1, p1, l1);
    assert!(!ctrl.is_locked());

    // Re-lock and fail 4 times -> 5s cooldown active.
    ctrl.lock();
    assert!(ctrl.is_locked());
    for _ in 0..4 {
        let mut bad = SecretBuffer::from_slice(b"wrong");
        let _ = ctrl.submit("pardus", &mut bad, t);
        assert!(bad.is_empty());
    }
    assert_eq!(ctrl.remaining_cooldown_secs(t), 5);

    // Calling lock() again preserves active cooldown & failed_attempts.
    ctrl.lock();
    assert_eq!(ctrl.failed_attempts(), 4);
    assert_eq!(ctrl.remaining_cooldown_secs(t), 5);

    // precheck_submit reports RateLimited before backend invocation.
    let probe = SecretBuffer::from_slice(b"pw2");
    assert_eq!(
        ctrl.precheck_submit("pardus", &probe, t),
        Some(UnlockDecision::RateLimited { remaining_secs: 5 })
    );
    drop(probe);

    // submit during cooldown still wipes caller's SecretBuffer.
    let mut s_cd = SecretBuffer::from_slice(b"pw-during-cooldown");
    let p_cd = s_cd.as_bytes().as_ptr();
    let l_cd = s_cd.len();
    assert_eq!(
        ctrl.submit("pardus", &mut s_cd, t),
        UnlockDecision::RateLimited { remaining_secs: 5 }
    );
    assert_buffer_wiped(&s_cd, p_cd, l_cd);

    // Advance past cooldown; ServiceError keeps locked and wipes SecretBuffer.
    t += Duration::from_secs(5);
    let mut s_err = SecretBuffer::from_slice(b"pw-service-err");
    let p_err = s_err.as_bytes().as_ptr();
    let l_err = s_err.len();
    assert!(matches!(
        ctrl.submit("pardus", &mut s_err, t),
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(_),
            cooldown_secs: 0,
        }
    ));
    assert_buffer_wiped(&s_err, p_err, l_err);
    assert!(ctrl.is_locked());

    // Final valid attempt unlocks cleanly and wipes SecretBuffer.
    let mut s_ok = SecretBuffer::from_slice(b"pw-final-ok");
    let p_ok = s_ok.as_bytes().as_ptr();
    let l_ok = s_ok.len();
    assert_eq!(
        ctrl.submit("pardus", &mut s_ok, t),
        UnlockDecision::Unlocked
    );
    assert_buffer_wiped(&s_ok, p_ok, l_ok);
    assert!(!ctrl.is_locked());
    assert_eq!(ctrl.failed_attempts(), 0);
}

#[test]
fn r2_8_shell_lock_ui_has_no_unauthenticated_bypass_and_documents_compositor_limits() {
    let lock_src = fs::read_to_string(shell_src_dir().join("lock.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/lock.rs");
    let main_src = fs::read_to_string(shell_src_dir().join("main.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/main.rs");

    // 1. No unauthenticated swipe-to-dismiss in gesture drag handlers.
    let drag_start = lock_src
        .find("let drag = gtk::GestureDrag::new")
        .expect("lock.rs missing GestureDrag setup");
    let drag_end_guard = lock_src[drag_start..]
        .find("win.set_data(\"lock-drag-gesture\"")
        .expect("lock.rs missing lock-drag-gesture registration");
    let drag_block = &lock_src[drag_start..drag_start + drag_end_guard];
    assert!(
        !drag_block.contains(".hide(") && !drag_block.contains("lock_visible = false"),
        "lock.rs gesture drag handler must NEVER hide lock_win or clear lock_visible"
    );
    assert!(
        drag_block.contains("set_visible_child_name(\"auth\")"),
        "Swipe-up on lock screen must transition to the PAM auth page"
    );

    // Verify `lock_visible = false` and `win_p.hide()` only appear inside the Unlocked decision arm.
    let unlocked_arm = lock_src
        .find("UnlockDecision::Unlocked =>")
        .expect("lock.rs missing UnlockDecision::Unlocked handler");
    let denied_arm = lock_src[unlocked_arm..]
        .find("UnlockDecision::Denied")
        .expect("lock.rs missing UnlockDecision::Denied handler");
    assert_eq!(
        lock_src.matches("lock_visible = false").count(),
        1,
        "lock_visible = false must appear exclusively in the Unlocked branch"
    );
    assert!(
        lock_src[unlocked_arm..unlocked_arm + denied_arm].contains("lock_visible = false")
            && lock_src[unlocked_arm..unlocked_arm + denied_arm].contains(".hide()"),
        "Only UnlockDecision::Unlocked may clear lock_visible and hide lock_win"
    );

    // 2. KeyboardMode::Exclusive is used on lock init and show/unmap.
    assert!(
        lock_src.contains("KeyboardMode::Exclusive"),
        "lock.rs must configure KeyboardMode::Exclusive while locked"
    );
    let init_start = lock_src
        .find("init_layer(")
        .expect("lock.rs missing init_layer");
    let init_end = lock_src[init_start..]
        .find(");")
        .expect("lock.rs unclosed init_layer");
    assert!(
        lock_src[init_start..init_start + init_end].contains("KeyboardMode::Exclusive"),
        "build_lock init_layer must use KeyboardMode::Exclusive"
    );

    // 3. Unexpected dismissal guards: connect_delete_event & connect_unmap exist in lock.rs.
    let del_start = lock_src
        .find("win.connect_delete_event")
        .expect("lock.rs missing win.connect_delete_event guard");
    assert!(
        lock_src[del_start..].contains("glib::Propagation::Stop"),
        "lock.rs connect_delete_event must return Propagation::Stop while locked"
    );
    let unmap_start = lock_src
        .find("win.connect_unmap")
        .expect("lock.rs missing win.connect_unmap guard");
    assert!(
        lock_src[unmap_start..].contains("lock_visible")
            && lock_src[unmap_start..].contains("show_all()"),
        "lock.rs connect_unmap must re-map lock_win if unmapped while locked"
    );

    // 4. main.rs connect_hide checks lock_visible before restoring top_win / nav_ui.win.
    let hide_start = main_src
        .find("lock_ui.win.connect_hide")
        .expect("main.rs missing lock_ui.win.connect_hide guard");
    let hide_end = main_src[hide_start..]
        .find("});")
        .expect("main.rs unclosed connect_hide");
    let hide_block = &main_src[hide_start..hide_start + hide_end];
    assert!(
        hide_block.contains("lock_visible")
            && hide_block.contains("return;")
            && hide_block.contains("tw.show_all()")
            && hide_block.contains("nw.show_all()"),
        "main.rs connect_hide must guard against restoring top_win/nav_win while lock_visible is true"
    );

    // 5. Honest compositor protocol documentation check: Layer::Overlay must not be mislabeled as ext-session-lock-v1.
    assert!(
        lock_src.contains("ext-session-lock-v1")
            && (lock_src.contains("does NOT") || lock_src.contains("NOT compositor-enforced")),
        "lock.rs must honestly document that phoc/wlroots lacks ext-session-lock-v1"
    );
}

#[test]
fn r2_9_persisted_lockout_survives_controller_restart_and_recovers_corrupt_file() {
    use std::os::unix::fs::PermissionsExt;

    let state_dir = std::env::temp_dir().join(format!(
        "pardus_pure_lock_persist_dir_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&state_dir);
    let state_path = state_dir.join("lock_state");

    let now = Instant::now();
    {
        let mut ctrl = LockController::new_with_persistence(
            MockAuthBackend::matching("pardus", b"real-pass"),
            state_path.clone(),
        );
        for _ in 0..4 {
            let mut bad = SecretBuffer::from_slice(b"wrong");
            let _ = ctrl.submit("pardus", &mut bad, now);
        }
        assert_eq!(ctrl.failed_attempts(), 4);
        assert!(ctrl.remaining_cooldown_secs(now) > 0);
        let dir_mode = std::fs::metadata(&state_dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700, "newly created lock state dir must be 0700");
        let mode = std::fs::metadata(&state_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o600,
            "persisted lock state file must have 0600 permissions"
        );
    }

    // Simulate shell restart: new controller must restore failed_attempts and active cooldown.
    let mut restarted = LockController::new_with_persistence(
        MockAuthBackend::matching("pardus", b"real-pass"),
        state_path.clone(),
    );
    assert_eq!(restarted.failed_attempts(), 4);
    assert!(restarted.remaining_cooldown_secs(Instant::now()) > 0);

    // After cooldown expires, valid login must unlock and reset persisted counter to 0.
    let after_cd = Instant::now() + Duration::from_secs(35);
    let mut good = SecretBuffer::from_slice(b"real-pass");
    assert_eq!(
        restarted.submit("pardus", &mut good, after_cd),
        UnlockDecision::Unlocked
    );
    let after_reset = LockController::new_with_persistence(
        MockAuthBackend::matching("pardus", b"real-pass"),
        state_path.clone(),
    );
    assert_eq!(after_reset.failed_attempts(), 0);

    // Corrupt existing persisted state must fail closed (never silently reset lockout).
    std::fs::write(&state_path, "not-valid-data!!!\n").unwrap();
    let mut corrupt_ctrl = LockController::new_with_persistence(
        MockAuthBackend::matching("pardus", b"real-pass"),
        state_path.clone(),
    );
    let mut good_on_corrupt = SecretBuffer::from_slice(b"real-pass");
    let corrupt_dec = corrupt_ctrl.submit("pardus", &mut good_on_corrupt, Instant::now());
    assert!(
        corrupt_ctrl.is_locked(),
        "corrupt persisted state must fail closed"
    );
    assert_eq!(corrupt_ctrl.backend().call_count(), 0);
    assert!(matches!(
        corrupt_dec,
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(_),
            cooldown_secs: 0
        }
    ));
    // Direct apply_outcome(Authenticated) must ALSO fail closed when persistence_error is present.
    let direct_dec = corrupt_ctrl.apply_outcome(AuthOutcome::Authenticated, Instant::now());
    assert!(corrupt_ctrl.is_locked());
    assert!(matches!(
        direct_dec,
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(_),
            cooldown_secs: 0
        }
    ));
    let _ = std::fs::remove_dir_all(&state_dir);
}

#[test]
fn r2_10_persisted_lockout_concurrency_unsafe_parent_and_rename_failure_cleanup() {
    use std::os::unix::fs::PermissionsExt;

    let base_dir =
        std::env::temp_dir().join(format!("pardus_pure_lock_sec_r2_10_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base_dir);

    // 1. Concurrent saves produce unique temp files, leave no stray tmp files, and keep 0600.
    let conc_dir = base_dir.join("concurrent");
    let conc_path = conc_dir.join("lock_state");
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let p = conc_path.clone();
            std::thread::spawn(move || {
                let mut ctrl = LockController::new_with_persistence(
                    MockAuthBackend::matching("pardus", b"pw"),
                    p,
                );
                let mut bad = SecretBuffer::from_slice(b"bad");
                let _ = ctrl.submit("pardus", &mut bad, Instant::now());
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let final_mode = std::fs::metadata(&conc_path).unwrap().permissions().mode() & 0o777;
    assert_eq!(final_mode, 0o600);
    let stray: Vec<_> = std::fs::read_dir(&conc_dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
        .collect();
    assert!(stray.is_empty(), "stray temp files remained: {stray:?}");

    // 2. Existing unsafe-permission (0755) parent dir is rejected fail-closed without chmod'ing it.
    let unsafe_dir = base_dir.join("shared_0755");
    std::fs::create_dir_all(&unsafe_dir).unwrap();
    std::fs::set_permissions(&unsafe_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let unsafe_state = unsafe_dir.join("lock_state");
    let mut ctrl_unsafe = LockController::new_with_persistence(
        MockAuthBackend::matching("pardus", b"pw"),
        unsafe_state.clone(),
    );
    let mut bad = SecretBuffer::from_slice(b"bad");
    let _ = ctrl_unsafe.submit("pardus", &mut bad, Instant::now());
    assert!(
        !unsafe_state.exists(),
        "save must fail closed when existing parent dir has 0755 permissions"
    );
    let unchanged_mode = std::fs::metadata(&unsafe_dir).unwrap().permissions().mode() & 0o777;
    assert_eq!(unchanged_mode, 0o755, "must not blindly chmod existing dir");

    // 3. Rename failure (target path is an existing directory) cleans up temp file safely.
    let rename_dir = base_dir.join("rename_fail");
    std::fs::create_dir_all(&rename_dir).unwrap();
    std::fs::set_permissions(&rename_dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    let target_is_dir = rename_dir.join("lock_state");
    std::fs::create_dir(&target_is_dir).unwrap();
    let mut ctrl_rename = LockController::new_with_persistence(
        MockAuthBackend::matching("pardus", b"pw"),
        target_is_dir.clone(),
    );
    let mut bad2 = SecretBuffer::from_slice(b"bad");
    let _ = ctrl_rename.submit("pardus", &mut bad2, Instant::now());
    assert!(
        target_is_dir.is_dir(),
        "existing destination preserved on rename error"
    );
    let stray_rename: Vec<_> = std::fs::read_dir(&rename_dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
        .collect();
    assert!(
        stray_rename.is_empty(),
        "temp file must be cleaned up on rename failure: {stray_rename:?}"
    );

    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn r2_11_legacy_migration_failure_blocks_auth_fail_closed_and_preserves_legacy() {
    use std::os::unix::fs::PermissionsExt;

    let base =
        std::env::temp_dir().join(format!("pardus_pure_lock_sec_r2_11_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    // Case 1: Unsafe 0644 legacy file -> migration fails, LockController fails closed even with valid password.
    let legacy_0644 = base.join("legacy_0644");
    std::fs::write(&legacy_0644, "5:9999999999\n").unwrap();
    std::fs::set_permissions(&legacy_0644, std::fs::Permissions::from_mode(0o644)).unwrap();
    let new_state_1 = base.join("priv_1/lock_state");
    let mut ctrl1 = LockController::new_with_persistence_and_legacy(
        MockAuthBackend::matching("pardus", b"real-pass"),
        new_state_1.clone(),
        Some(&legacy_0644),
    );
    let mut good = SecretBuffer::from_slice(b"real-pass");
    let dec1 = ctrl1.submit("pardus", &mut good, Instant::now());
    assert!(ctrl1.is_locked(), "must stay locked on migration failure");
    assert_eq!(
        ctrl1.backend().call_count(),
        0,
        "backend must not be invoked"
    );
    assert!(matches!(
        dec1,
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(_),
            cooldown_secs: 0
        }
    ));
    assert!(legacy_0644.exists(), "legacy file must be preserved");
    assert!(!new_state_1.exists(), "new state must not be created");

    // Case 2: Valid 0600 legacy file, but destination parent dir is unsafe 0755 -> fails closed & preserves legacy.
    let legacy_ok = base.join("legacy_ok");
    std::fs::write(&legacy_ok, "4:9999999999\n").unwrap();
    std::fs::set_permissions(&legacy_ok, std::fs::Permissions::from_mode(0o600)).unwrap();
    let unsafe_dest_dir = base.join("unsafe_dest");
    std::fs::create_dir_all(&unsafe_dest_dir).unwrap();
    std::fs::set_permissions(&unsafe_dest_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let new_state_2 = unsafe_dest_dir.join("lock_state");
    let mut ctrl2 = LockController::new_with_persistence_and_legacy(
        MockAuthBackend::matching("pardus", b"real-pass"),
        new_state_2.clone(),
        Some(&legacy_ok),
    );
    let mut good2 = SecretBuffer::from_slice(b"real-pass");
    let dec2 = ctrl2.submit("pardus", &mut good2, Instant::now());
    assert!(ctrl2.is_locked());
    assert_eq!(ctrl2.backend().call_count(), 0);
    assert!(matches!(
        dec2,
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(_),
            cooldown_secs: 0
        }
    ));
    assert!(
        legacy_ok.exists(),
        "active legacy lockout must be preserved"
    );
    assert!(!new_state_2.exists());

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
#[cfg(unix)]
fn r2_12_auth_success_fails_closed_when_reset_persistence_fails() {
    use std::os::unix::fs::PermissionsExt;

    let base = std::env::temp_dir().join(format!(
        "pardus-pure-reset-persist-fail-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&base);
    let priv_dir = base.join("priv");
    std::fs::create_dir_all(&priv_dir).unwrap();
    std::fs::set_permissions(&priv_dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    let state_path = priv_dir.join("lock_state");

    let mut ctrl = LockController::new_with_persistence_and_legacy(
        MockAuthBackend::matching("pardus", b"real-pass"),
        state_path.clone(),
        None,
    );

    // 1. One failed login persists failed_attempts = 1 cleanly.
    let mut wrong = SecretBuffer::from_slice(b"wrong-pass");
    let dec_wrong = ctrl.submit("pardus", &mut wrong, Instant::now());
    assert!(matches!(
        dec_wrong,
        UnlockDecision::Denied {
            outcome: AuthOutcome::InvalidCredentials,
            cooldown_secs: 0
        }
    ));
    assert_eq!(ctrl.failed_attempts(), 1);
    assert!(state_path.exists());

    // 2. Tamper parent directory permissions to 0755 so reset persistence fails.
    std::fs::set_permissions(&priv_dir, std::fs::Permissions::from_mode(0o755)).unwrap();

    // 3. Valid password must NOT unlock when reset persistence fails (fail-closed).
    let mut good = SecretBuffer::from_slice(b"real-pass");
    let dec_good = ctrl.submit("pardus", &mut good, Instant::now());
    assert!(
        ctrl.is_locked(),
        "must remain locked when reset persistence fails"
    );
    assert_eq!(
        ctrl.failed_attempts(),
        1,
        "failed_attempts must not silently clear on persistence failure"
    );
    assert!(matches!(
        dec_good,
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(_),
            cooldown_secs: 0
        }
    ));

    // 4. Subsequent attempts stay fail-closed without calling backend again.
    let calls_before = ctrl.backend().call_count();
    let mut good_again = SecretBuffer::from_slice(b"real-pass");
    let dec_again = ctrl.submit("pardus", &mut good_again, Instant::now());
    assert!(ctrl.is_locked());
    assert_eq!(ctrl.backend().call_count(), calls_before);
    assert!(matches!(
        dec_again,
        UnlockDecision::Denied {
            outcome: AuthOutcome::ServiceError(_),
            cooldown_secs: 0
        }
    ));

    let _ = std::fs::set_permissions(&priv_dir, std::fs::Permissions::from_mode(0o700));
    let _ = std::fs::remove_dir_all(&base);
}
