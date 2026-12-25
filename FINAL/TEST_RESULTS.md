# Consolidated Test & Telemetry Results (`FINAL/TEST_RESULTS.md`)

- **Gate 1 Canonical Verification:** **17 / 17 PASS** (`2026-12-25T15:37:05Z`, `GATE_RESULT.md`)
- **Physical Device (`herolte`) Boot Series:** **COMPLETE (`n = 10`)** (`results/boot_trials.csv`)
- **Physical Device (`herolte`) Shell Resource Series:** **COMPLETE `idle` (`n = 15`)**; `interaction` skipped by user choice (`n = 0`) (`results/shell_resource_trials.csv`)
- **Live QEMU ARM64 Boot:** **Skipped** (`rootfs/boot/` contains no `virt` kernel/initrd/disk image)

---

## 1. Gate 1 Verification Summary (`17 / 17 PASS`)

| # | Check | Command | Exit | Outcome |
|---:|---|---|---:|---|
| 1 | Rust format | `cargo fmt --all -- --check` | `0` | Pass (0 diffs) |
| 2 | Offline workspace build check | `cargo check --workspace --all-targets --offline` | `0` | Pass |
| 3 | Strict Clippy lint | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | Pass (0 warnings) |
| 4 | Rust workspace test suite | `cargo test --workspace` | `0` | Pass (`28/28`: `calc` 1, `core` unit 8, `gate2_regressions` 7, `lock_security` 8, `redesign_acceptance` 4) |
| 5 | ARM64 release cross-build | `bash scripts/build-rust-arm64.sh` | `0` | Pass (`4/4` bins: `shell` `922,576 B` / `901K`, `settings` `529,344 B` / `517K`, `files` `398,264 B` / `389K`, `calc` `398,264 B` / `389K`) |
| 6 | ShellCheck | `shellcheck -S warning scripts/*.sh` | `0` | Pass (0 warnings) |
| 7 | Bash syntax | `bash -n scripts/*.sh` | `0` | Pass |
| 8 | Python compile + cleanup | `python3 -B -m py_compile ...` | `0` | Pass (`scripts/__pycache__` & `devices/.../__pycache__` clean; `shell/__pycache__/` intact) |
| 9 | Device profile validation | `python3 -B devices/common/scripts/validate-device-profile.py --all` | `0` | Pass (`samsung/herolte` & `qemu/arm64-virt` `[OK]`) |
| 10 | Negative invalid-profile check | `python3 -B devices/common/scripts/validate-device-profile.py /tmp/invalid-profile-gate1-436.yaml` | `1` | Pass (rejected 12 schema/security violations) |
| 11 | Rootfs dry-run (`herolte`) | `DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh` | `0` | Pass (`4/4` bins, `2` missing firmware notices, `camera [BLOCKED]`, clean JSON manifest) |
| 12 | Rootfs dry-run (`qemu/arm64-virt`) | `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` | `0` | Pass (`9` `[UNSUPPORTED]` features reported, clean JSON manifest) |
| 13 | Non-dry-run virtual guard | `DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` | `1` | Pass (blocked cleanly before chroot) |
| 14 | Reboot safety gate refusal | `bash scripts/s7-collect-trials.sh` | `2` | Pass (refused autonomous reboot without `--approve-reboot` + `CONFIRM_REBOOT=YES`) |
| 15 | CSV statistical summary | `python3 -B scripts/summarize-trials.py --results-dir results` | `0` | Pass (`boot` `n=10`, `shell` `n=15`) |
| 16 | QEMU & boot-kernel probe | `qemu-system-aarch64 --version` & `ls -la .../rootfs/boot/` | `0` | Pass (`QEMU 10.2.1` present; `boot/` empty -> live VM boot skipped) |
| 17 | Git branch & status | `git branch --show-current` & `git status -sb` | `0` | Pass (`research/2204a-readiness`, `shell/__pycache__/` preserved) |

---

## 2. Gate 2 & Post-Edit Regression Verification

- **M2 Lock Security Contracts (`crates/pardus-pure-core/tests/lock_security.rs`, `8/8` pass):**
  - `r2_1_correct_credentials_unlock_and_reset_counters`
  - `r2_2_incorrect_credentials_stay_locked_and_increment_failures`
  - `r2_3_empty_credentials_rejected_without_penalty_or_pam_dlopen`
  - `r2_4_pam_unavailable_fails_closed_with_diagnostic`
  - `r2_5_auth_service_failure_fails_closed_with_diagnostic`
  - `r2_6_repeated_failures_bounded_backoff_and_recovery_without_permanent_dos`
  - `r2_7_lock_unlock_transitions_and_secret_buffer_zeroization_and_redaction`
  - `r2_8_shell_lock_ui_has_no_unauthenticated_bypass_and_documents_compositor_limits`
- **Core Auth Unit Tests (`crates/pardus-pure-core/src/auth.rs`, `4/4` pass):**
  - `current_username_returns_non_empty_name`
  - `linux_pam_backend_rejects_empty_and_handles_missing_library`
  - `secret_buffer_zeroizes_capacity_and_redacts_debug`
  - `lock_controller_rate_limit_and_fail_closed_transitions`
- **Preserved UI Regression Contracts (`11/11` pass):**
  - `gate2_regressions.rs` (`7/7` pass — including `48px` touch targets, `lock_cb` ordering, hiding `top_win`/`nav_win` on lock, `home_win` layer restoration).
  - `redesign_acceptance.rs` (`4/4` pass — no `"Kilidi Aç"`, `"border_width"`, or disallowed `"-symbolic"` in non-comment code; `>= 48px` lock-screen CSS targets).
- **CI Workflow Parity (`.github/workflows/ci.yml`):** Local Gate 1 reproduces 100% of CI checks on `ubuntu-latest` (`rust` + `scripts-and-profiles` jobs) and adds `aarch64` cross-compilation and live-S7 telemetry verification.

---

## 3. Live Galaxy S7 (`herolte`) Telemetry (`results/*.csv`)

### 3.1 Cold-Boot / Approved `ssh-reboot` Trials (`results/boot_trials.csv`, `COMPLETE (n = 10)`)

Executed `2026-12-25T15:21:35Z`–`15:31:06Z` on `root@10.15.19.82` (`herolte-pardus23-3.18.140-g71309f857e27-dirty`):

| Metric | `n` | Mean | Median | StdDev (`s`) | Min | Max | Notes |
|---|---:|---:|---:|---:|---:|---:|---|
| `kernel_s` | 10 | `2.744` | `2.737` | `0.033` | `2.695` | `2.812` | Highly consistent kernel phase |
| `userspace_s` | 10 | `23.544` | `24.733` | `4.054` | `12.024` | `25.379` | Bimodal userspace phase |
| `graphical_target_s` | 10 | `23.182` | `24.413` | `4.168` | `11.337` | `25.031` | `systemd-analyze` target |
| `total_s` | 10 | `26.288` | `27.474` | `4.056` | `14.762` | `28.125` | Trial 2 `14.762s`; Trials 1, 3–10 `27.356–28.125s` |
| `failed_units` | 10 | `0.00` | `0.00` | `0.00` | `0.00` | `0.00` | Zero failed units in all 10 boots |

- **Observed Anomaly (`rows_with_anomalies = 9`):** Trial 2 (`14.762s`) reported `anomalies=none`, while Trials 1 and 3–10 (`27.356–28.125s`) reported `herolte-bluetooth=activating` at post-boot sample time.

### 3.2 `pardus-pure-shell` Resource Telemetry (`results/shell_resource_trials.csv`, `COMPLETE idle (n = 15)`)

Collected across `5` pre-reboot read-only probes (`15:05:11Z`–`15:06:05Z`, `PID 3569`) and `10` post-reboot `idle` samples (`15:22:39Z`–`15:32:09Z`, `PID 3563–3577`) on `/usr/bin/pardus-pure-shell` (`10s` windows; `interaction` state skipped `n = 0`):

| Metric | `n` | Mean | Median | StdDev (`s`) | Min | Max | Measurement Source |
|---|---:|---:|---:|---:|---:|---:|---|
| `sample_duration_s` | 15 | `10.0` | `10.0` | `0.0` | `10.0` | `10.0` | Controlled `10s` window |
| `vm_rss_kb` | 15 | `115,738.7` | `111,656.0` | `15,670.2` | `111,500.0` | `172,380.0` | `/proc/<PID>/status` (`Trial 6` warmup max) |
| `pss_kb` | 15 | `88,142.4` | `86,561.0` | `8,214.3` | `80,197.0` | `117,241.0` | `/proc/<PID>/smaps` sum (`smaps_rollup` absent on 3.18) |
| `cpu_pct` | 15 | `1.40` | `0.80` | `2.21` | `0.20` | `9.19` | `/proc/<PID>/stat` + `/proc/uptime` (`Trial 6` warmup max) |
| `soc_temp_c` | 15 | `43.3` | `45.0` | `3.5` | `39.0` | `48.0` | Peak across `therm_zone0..4` (`thermal_zone1..5`) |
