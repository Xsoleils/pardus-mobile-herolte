# Test and Verification Report (`TESTING/TEST_REPORT.md`)

> **Historical Snapshot (`2026-12-25`):** This report preserves the Gate 1 baseline verification from `2026-12-25`. For current test counts (`56` total: `32` Rust, `14` schema/manifest, `10` Bluetooth) and post-`2026-12-27` live S7 results, see `docs/ENGINEERING_STATUS.md` and `docs/DURUM.md`.

- **Repository:** `c:\Users\Admin\Desktop\ios16s7\OpenSource\pardus-mobile-herolte` (WSL2: `/mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte`)
- **Branch:** `research/2204a-readiness` (branched from `main` at `af61c2f`)
- **Gate 1 Verification Timestamp (UTC):** `2026-12-25T15:37:05Z`
- **Overall Gate 1 Status:** **PASS (`17 / 17` canonical checks passed as expected; `0` unexpected failures)**
- **Device Safety Status:** `c:\Users\Admin\Desktop\ios16s7\backups\`, `/dev/sda6` (`RECOVERY`), `/dev/sda14`, `/dev/sda18` (Ubuntu Touch), `EFS`, `CPEFS`, `PARAM`, and `/dev/sda5` (`BOOT`) untouched; no `/dev/sda5` flash performed; live reboot trials (`n=10`) executed strictly under explicit user approval.

---

## 1. Execution Environments

### 1.1 Host / WSL2 Cross-Build & Test Environment
```text
Linux 6.18.58.1-microsoft-standard-WSL2 x86_64 GNU/Linux (Ubuntu)
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo 1.100.1 (3acc79c0c 2026-11-05)
clippy 0.1.100 (20ddd01716 2026-11-25)
rustup targets: x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu
aarch64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0
ShellCheck 0.11.0
Python 3.14.4
PyYAML 6.0.3
QEMU emulator version 10.2.1 (Debian 1:10.2.1+ds-1ubuntu3.4)
UEFI firmware: /usr/share/qemu-efi-aarch64/QEMU_EFI.fd (2,097,152 B)
ARM64 sysroot: /home/gemini/pardus23-mobile-build/rootfs
WSL2 PATH: /root/.cargo/bin:...
```

### 1.2 Physical Device Environment (`samsung/herolte`)
```text
Target transport: root@10.15.19.82 (USB RNDIS rndis0)
Device: Samsung Galaxy S7 Exynos (SM-G930F / herolte)
Kernel: Linux pardus-mobile 3.18.140-g71309f857e27-dirty #1 SMP PREEMPT Sun Dec 13 12:17:09 UTC 2026 aarch64 GNU/Linux
OS: Pardus GNU/Linux 23 (yirmiuc) Mobile (arm64) on /dev/mmcblk0p3
Compositor: phoc 0.28.0 / libwlroots7d 0.12.0 (libhybris hwcomposer, ext-session-lock-v1 absent)
Live /usr/bin/pardus-pure-shell: 857,040 B (pre-M2 Dec 23 build; M2 922,576 B binary built on WSL2, awaiting approved deploy)
```

---

## 2. Automated Checks (WSL2 Host & CI-Equivalent)

All automated checks below were executed on `research/2204a-readiness` after M2, M3, M4, M5A, and M5B implementation and recorded verbatim in `GATE_RESULT.md`.

### 2.1 Summary Table (`Automated`)

| # | Check | Exact Command | Exit Code | Status |
|---:|---|---|---:|---|
| 1 | Rust formatting | `cargo fmt --all -- --check` | `0` | PASS |
| 2 | Offline workspace check | `cargo check --workspace --all-targets --offline` | `0` | PASS |
| 3 | Clippy strict lint | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | PASS (`0` warnings) |
| 4 | Workspace test suite | `cargo test --workspace` | `0` | PASS (`28 / 28` tests) |
| 5 | ARM64 cross-compile | `bash scripts/build-rust-arm64.sh` | `0` | PASS (`4 / 4` release binaries) |
| 6 | ShellCheck | `shellcheck -S warning scripts/*.sh` | `0` | PASS (`0` warnings/errors) |
| 7 | Bash syntax check | `bash -n scripts/*.sh` | `0` | PASS |
| 8 | Python compile + cleanup | `python3 -B -m py_compile scripts/pardus-splash.py devices/common/scripts/validate-device-profile.py devices/common/scripts/render-build-manifest.py scripts/summarize-trials.py` | `0` | PASS (`__pycache__` cleaned; `shell/__pycache__/` intact) |
| 9 | Device profile validation | `python3 -B devices/common/scripts/validate-device-profile.py --all` | `0` | PASS (`2 / 2` valid profiles) |
| 10 | Negative invalid-profile check | `python3 -B devices/common/scripts/validate-device-profile.py /tmp/invalid-profile-gate1-436.yaml` | `1` | PASS (expected non-zero rejection) |
| 11 | Rootfs dry-run (`herolte`) | `DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh` | `0` | PASS |
| 14 | Reboot safety refusal guard | `bash scripts/s7-collect-trials.sh` | `2` | PASS (expected safety refusal) |
| 15 | Trial telemetry summary | `python3 -B scripts/summarize-trials.py --results-dir results` | `0` | PASS (`boot` `n=10`, `shell` `n=15`) |
| 17 | Git branch & status check | `git branch --show-current` & `git status -sb` | `0` | PASS |

### 2.2 Verbatim Outputs (`Automated`)

- **Check 1 (`cargo fmt --all -- --check`) — Exit `0`:** *(empty output — all Rust files formatted cleanly)*
- **Check 2 (`cargo check --workspace --all-targets --offline`) — Exit `0`:**
```text
    Checking pardus-pure-core v0.2.0 (/mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/crates/pardus-pure-core)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.94s
```
- **Check 3 (`cargo clippy --workspace --all-targets -- -D warnings`) — Exit `0`:**
```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.36s
```
- **Check 4 (`cargo test --workspace`) — Exit `0` (`28 passed; 0 failed`):**
  - `pardus-pure-calc` unit tests: `1 passed; 0 failed`
  - `pardus-pure-core` unit tests (`src/lib.rs`): `8 passed; 0 failed` (`apps::tests` 1, `auth::tests` 4, `icons::tests` 1, `system::tests` 1, `theme::tests` 1)
  - `pardus-pure-core` `tests/gate2_regressions.rs`: `7 passed; 0 failed`
  - `pardus-pure-core` `tests/lock_security.rs`: `8 passed; 0 failed`
  - `pardus-pure-core` `tests/redesign_acceptance.rs`: `4 passed; 0 failed`
  - `pardus-pure-files`, `pardus-pure-settings`, `pardus-pure-shell`, doc-tests: `0 passed; 0 failed`
```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.80s
...
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
... (pardus-pure-core unit)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
... (gate2_regressions)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
... (lock_security)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
... (redesign_acceptance)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
```
- **Check 5 (`bash scripts/build-rust-arm64.sh`) — Exit `0`:**
```text
    Finished `release` profile [optimized] target(s) in 1m 07s
-rwxrwxrwx 2 gemini gemini 389K Dec 25 18:37 target/aarch64-unknown-linux-gnu/release/pardus-pure-calc
-rwxrwxrwx 2 gemini gemini 389K Dec 25 18:37 target/aarch64-unknown-linux-gnu/release/pardus-pure-files
-rwxrwxrwx 2 gemini gemini 517K Dec 25 18:37 target/aarch64-unknown-linux-gnu/release/pardus-pure-settings
-rwxrwxrwx 2 gemini gemini 901K Dec 25 18:36 target/aarch64-unknown-linux-gnu/release/pardus-pure-shell
```
*(Exact byte sizes: `pardus-pure-shell` `922,576 B`, `pardus-pure-settings` `529,344 B`, `pardus-pure-files` `398,264 B`, `pardus-pure-calc` `398,264 B`.)*
- **Checks 6, 7, 8 (`shellcheck`, `bash -n`, `python3 -B -m py_compile`) — Exit `0`:** Clean pass; `rm -rf scripts/__pycache__ devices/common/scripts/__pycache__` verified, while pre-existing `shell/__pycache__/` (`74,476 B` + `72,177 B`) was preserved intact.
- **Check 9 (`validate-device-profile.py --all`) — Exit `0`:**
```text
[OK] /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/qemu/arm64-virt/device.yaml
[OK] /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/samsung/herolte/device.yaml
```
- **Check 10 (Negative invalid-profile validation) — Exit `1` (expected):**
```text
[INVALID] /tmp/invalid-profile-gate1-436.yaml: root.boot: missing required key
[INVALID] /tmp/invalid-profile-gate1-436.yaml: root.features: missing required key
[INVALID] /tmp/invalid-profile-gate1-436.yaml: root.firmware: missing required key
[INVALID] /tmp/invalid-profile-gate1-436.yaml: root.services: missing required key
[INVALID] /tmp/invalid-profile-gate1-436.yaml: schema_version: expected exact string '1.0', got '9.9'
[INVALID] /tmp/invalid-profile-gate1-436.yaml: device.arch: unsupported architecture 'x86_64'; expected one of ('arm64',)
[INVALID] /tmp/invalid-profile-gate1-436.yaml: device.support_tier: invalid value 'invalid-tier'; expected one of ('physical-prototype', 'virtual-experimental')
[INVALID] /tmp/invalid-profile-gate1-436.yaml: display.width_px: expected integer > 0, got 0
[INVALID] /tmp/invalid-profile-gate1-436.yaml: display.height_px: expected integer > 0, got -10
[INVALID] /tmp/invalid-profile-gate1-436.yaml: display.scale: expected number >= 1, got 0
[INVALID] /tmp/invalid-profile-gate1-436.yaml: display.outputs: expected at least 1 item(s), got 0
[INVALID] /tmp/invalid-profile-gate1-436.yaml: security.ssh_permit_root_login: insecure or invalid value 'yes'; must be one of ('prohibit-password', 'no')
Validation failed: 1/1 profile(s) invalid.
```
- **Check 11 (`DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh`) — Exit `0`:**
```text
=== [0/6] Validating device profile (samsung/herolte) ===
[OK] /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/samsung/herolte/device.yaml
INFO: UT_VENDOR_IMG not set and /home/gemini/pardus23-mobile-build/rootfs/var/lib/lxc/android/vendor.img not present.
INFO: UT_HALIUM_OVERLAY_DIR not set and /home/gemini/pardus23-mobile-build/rootfs/opt/halium-overlay not present.
--- Profile feature status notices (samsung/herolte) ---
FEATURE [BLOCKED] camera: Intentionally blocked by udev workaround to prevent fimc-is2 VIDIOC_ENUMINPUT infinite kernel loop.
=== DRY_RUN=1: Skipping root check, debootstrap, and chroot mutations ===
Profile: samsung/herolte (support_tier=physical-prototype)
Target rootfs path: /home/gemini/pardus23-mobile-build/rootfs
Detected Rust binaries (4/4): pardus-pure-shell pardus-pure-settings pardus-pure-files pardus-pure-calc
Missing firmware/overlay items: 2
...
=== DRY_RUN COMPLETE: samsung/herolte ===
```
- **Check 14 (`bash scripts/s7-collect-trials.sh` without approval flags) — Exit `2` (expected):**
```text
REFUSED: Autonomous device reboot is blocked by safety policy.
Both explicit controls are required to run reboot trials on 'root@10.15.19.82':
  1. CLI flag: --approve-reboot
  2. Env var : CONFIRM_REBOOT=YES
```
- **Check 15 (`python3 -B scripts/summarize-trials.py --results-dir results`) — Exit `0`:** Summarized `boot_trials.csv` (`COMPLETE (n=10)`) and `shell_resource_trials.csv` (`COMPLETE (n=15)`, `idle`).

---

## 3. Virtual-Device / Static QEMU Checks (`qemu/arm64-virt`)

Virtual-device checks are strictly separated from physical `herolte` device support.

| # | Check | Exact Command | Exit Code | Status |
|---:|---|---|---:|---|
| 9 (part) | Profile schema check (`qemu/arm64-virt`) | `python3 -B devices/common/scripts/validate-device-profile.py devices/qemu/arm64-virt/device.yaml` | `0` | PASS (`[OK]`) |
| 12 | Rootfs dry-run (`qemu/arm64-virt`) | `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` | `0` | PASS (`dry_run: true`, `9` `[UNSUPPORTED]` features listed) |
| 13 | Non-dry-run virtual guard | `DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` | `1` | PASS (cleanly blocked before chroot) |
| 16 | QEMU binary & boot kernel probe | `qemu-system-aarch64 --version` & `ls -la /home/gemini/pardus23-mobile-build/rootfs/boot/` | `0` | PASS (boot skipped — empty `rootfs/boot/`) |

### Verbatim Guard & Tooling Evidence
- **Check 13 (`DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh`) — Exit `1`:**
```text
=== [0/6] Validating device profile (qemu/arm64-virt) ===
[OK] /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/qemu/arm64-virt/device.yaml
ERROR: Device profile 'qemu/arm64-virt' has support_tier='virtual-experimental'. Virtual-profile full rootfs assembly is not implemented; run with DRY_RUN=1 (--dry-run) for static/dry-run validation.
```
- **Check 16 (`qemu-system-aarch64 --version` & `ls -la /home/gemini/pardus23-mobile-build/rootfs/boot/`) — Exit `0`:**
  - `QEMU emulator version 10.2.1 (Debian 1:10.2.1+ds-1ubuntu3.4)` is installed and `/usr/share/qemu-efi-aarch64/QEMU_EFI.fd` exists, **but `/home/gemini/pardus23-mobile-build/rootfs/boot/` is empty** (no standalone ARM64 `virt` kernel/initrd/rootfs artifact is present on the host, and `herolte` boots from `/dev/sda5` with a downstream Halium `3.18.140` Android boot image). Therefore, **live QEMU ARM64 boot was skipped**.

---

## 4. Physical-Device (`herolte`) Checks (`root@10.15.19.82`)

All physical-device measurements were collected on the live Samsung Galaxy S7 (`SM-G930F` / `herolte`) via USB RNDIS (`root@10.15.19.82`) on `2026-12-25`.

### 4.1 Read-Only Live Inspection & `idle` Shell Telemetry
- **Commands Executed:**
  - `S7_SSH_TARGET=root@10.15.19.82 bash scripts/s7-probe-readonly.sh --duration 10 --state idle --append-csv` (5 read-only probe trials `15:05:11Z`–`15:06:05Z` on `PID 3569`, exit `0`).
  - Read-only `sshd -T`, `systemctl --failed`, `wayland-0` globals probe, and `phoc` / `libwlroots7d` sysroot symbol check.
- **Verified Live Facts:**
  - `systemctl --failed`: `0 loaded units listed`.
  - `sshd -T`: `permitrootlogin yes`, `passwordauthentication yes`, `pubkeyauthentication yes`, `usepam yes` (live image predates `f14d32c` SSH hardening in `build-pardus-mobile-rootfs.sh`).
  - Wayland compositor (`phoc 0.28.0` / `libwlroots7d 0.12.0`): `zwlr_layer_shell_v1` and `zwlr_foreign_toplevel_manager_v1` present; **`ext-session-lock-v1` and `wlr-session-lock-v1` absent**.
  - Linux `3.18.140` lacks `/proc/<PID>/smaps_rollup`; PSS was summed cleanly from `/proc/<PID>/smaps` (`pss_source=smaps`).

### 4.2 User-Approved Cold-Boot / Reboot Trials & Post-Boot Idle Series
- **Command Executed (with explicit user approval):**
  - `CONFIRM_REBOOT=YES S7_SSH_TARGET=root@10.15.19.82 bash scripts/s7-collect-trials.sh --approve-reboot --trials 10` (exit `0`, `2026-12-25T15:21:35Z`–`15:32:09Z`).
- **`results/boot_trials.csv` (`COMPLETE (n=10)`):**
  - `kernel_s`: mean `2.744s`, median `2.737s`, stddev `0.033s`, min `2.695s`, max `2.812s`.
  - `userspace_s`: mean `23.544s`, median `24.733s`, stddev `4.054s`, min `12.024s`, max `25.379s`.
  - `graphical_target_s`: mean `23.182s`, median `24.413s`, stddev `4.168s`, min `11.337s`, max `25.031s`.
  - `total_s`: mean `26.288s`, median `27.474s`, stddev `4.056s`, min `14.762s`, max `28.125s`.
  - `failed_units`: `0` across all `10` trials.
  - **Bimodal finding:** Trial 2 completed in `14.762s` (`anomalies=none`), whereas Trials 1 and 3–10 completed in `27.356–28.125s` with `herolte-bluetooth=activating` at sample time (`rows_with_anomalies=9`).
- **`results/shell_resource_trials.csv` (`COMPLETE idle (n=15)` — 5 probe + 10 post-boot):**
  - `vm_rss_kb`: mean `115,738.7 kB`, median `111,656.0 kB`, stddev `15,670.2 kB`, min `111,500.0 kB`, max `172,380.0 kB` (Trial 6 post-boot warmup spike).
  - `pss_kb`: mean `88,142.4 kB`, median `86,561.0 kB`, stddev `8,214.3 kB`, min `80,197.0 kB`, max `117,241.0 kB`.
  - `cpu_pct`: mean `1.40%`, median `0.80%`, stddev `2.21%`, min `0.20%`, max `9.19%`.
  - `soc_temp_c` (`therm_zone0..4`): mean `43.3 °C`, median `45.0 °C`, stddev `3.5 °C`, min `39.0 °C`, max `48.0 °C`.

---

## 5. Manual Checks

1. **Historical Functional Checks (`2026-12-22`, documented in `docs/DURUM.md` & `AUDIT/BASELINE.md`, not re-run in this session):**
   - Audio `880 Hz` speaker-to-mic acoustic loopback (`peak=16080, rms=5816.7` via `pulseaudio 14.2` + `jb2q` `+0x0d0`).
   - Bluetooth `BCM4359` `hci0` scan via `herolte-bt-attach`.
   - `oFono 1.24` `/ril_0` D-Bus inspection (`Powered: true`, `SimManager Present: false`).
   - `K6DS3TR` accelerometer / `TMD4904` proximity-light inspection, `squeekboard` `tr`/`tr+f` layouts, `wlr-randr` rotation/DPMS, `pardus-splash --mode fb0 --allow-live-fb0-mmap` (`0.35s` guarded write), and `grim` UI screenshots (`docs/screenshots/*.png`).
2. **Pending Manual / On-Device Verification After M2:**
   - Deploying the newly cross-compiled M2 `pardus-pure-shell` (`922,576 B`) binary to the physical S7 (with explicit approval) and manually testing real PAM password unlock, wrong-password cooldown UI, and unexpected dismissal resistance on `phoc 0.28.0`.
   - Visual screen-side observation of `pardus-boot-splash.service` during cold boot and `20-splash-shutdown.conf` during real `poweroff`.

---

## 6. Untested / Skipped Items

| Item | Classification | Exact Reason / Boundary |
|---|---|---|
| `pardus-pure-shell` `interaction` telemetry (`shell_resource_trials.csv`) | **Skipped by user choice (`n = 0`)** | User elected to complete `idle` (`n = 15`) and `boot_trials` (`n = 10`) without executing operator-driven `interaction` trials. |
| Live `qemu-system-aarch64` VM boot (`qemu/arm64-virt`) | **Skipped (artifact absent)** | `qemu-system-aarch64 10.2.1` is installed, but `/home/gemini/pardus23-mobile-build/rootfs/boot/` is empty (no `virt` `vmlinuz`/initrd/disk image exists on host). |
| Physical-device M2 PAM lock runtime test | **Pending deployment** | Tested thoroughly in Rust unit/integration suite (`lock_security.rs`, `8/8`), but live S7 still runs pre-M2 `857,040 B` binary (`23 Aralık`) pending approved deployment. |
| Physical SIM call / SMS / mobile data | **Untested** | No physical SIM inserted; `oFono` reported `SimManager Present: false`. |
| Camera (`fimc-is2` / `video*`) | **Blocked** | Intentionally locked to `0600 root:root` via `99-exynos8890-fimc-lock.rules` to prevent `VIDIOC_ENUMINPUT` kernel loop. |
| 3.5mm headset jack (`event7`), earpiece human-ear check, BT A2DP/HFP pairing | **Untested** | Requires physical accessories and manual operator interaction. |
| Physical `gpio_keys` / `sec_touchkey` press, `mem` deep sleep + wake, compass calibration | **Untested** | Node/input mapping read only; physical press and deep-sleep wakeup not tested. |
| Fingerprint (`/dev/vfsspi`), NFC, GPS fix, notification LED | **Untested** | Hardware integration and live verification not performed. |

---

## 7. Reproducibility Notes

1. **WSL2 Git `safe.directory`:** Running `git` as `root` inside WSL2 against `/mnt/c/...` triggers `dubious ownership` (`exit 128`) unless `-c safe.directory=/mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte` (or Windows `git -C`) is used.
2. **Python Bytecode Hygiene:** Running `python3 -B` avoids creating new `__pycache__` artifacts in `scripts/` or `devices/common/scripts/` while preserving pre-existing `shell/__pycache__/`.
3. **Linux `3.18.140` Measurement Compatibility:** `scripts/s7-probe-readonly.sh` and `scripts/s7-collect-trials.sh` run remote commands under `LC_ALL=C`, match `pgrep -f '/usr/bin/pardus-pure-shell'` (avoiding 15-byte `comm` truncation `pardus-pure-she`), sum `/proc/<PID>/smaps` when `smaps_rollup` is absent, and read `therm_zone0..4` rather than `thermal_zone0` (`max77854-fuelgauge`).
4. **Offline Cargo Build:** `cargo check --workspace --all-targets --offline` and `bash scripts/build-rust-arm64.sh` succeed offline using locked dependencies (`Cargo.lock`, `libc = "0.2.192"`) and the `/home/gemini/pardus23-mobile-build/rootfs` sysroot without requiring `libpam0g-dev`.
