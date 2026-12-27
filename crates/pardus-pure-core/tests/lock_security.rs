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
    let state_path = std::env::temp_dir().join("pardus_pure_lock_persist_test_state");
    let tmp_path = state_path.with_extension("tmp");
    let _ = std::fs::remove_file(&state_path);
    // Pre-create a world-readable .tmp file to verify chmod 0600 is enforced even when .tmp exists.
    std::fs::write(&tmp_path, "stale").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }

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
        use std::os::unix::fs::PermissionsExt;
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

    // Corrupt file must never panic or cause permanent DoS.
    std::fs::write(&state_path, "not-valid-data!!!\n").unwrap();
    let recovered = LockController::new_with_persistence(
        MockAuthBackend::matching("pardus", b"real-pass"),
        state_path.clone(),
    );
    assert_eq!(recovered.failed_attempts(), 0);
    assert_eq!(recovered.remaining_cooldown_secs(Instant::now()), 0);
    let _ = std::fs::remove_file(&state_path);
}
