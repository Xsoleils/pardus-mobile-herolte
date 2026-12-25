# Changed Files Inventory (`FINAL/CHANGED_FILES.md`)

- **Branch:** `research/2204a-readiness` (branched from `main` at `af61c2f`)
- **Snapshot Source:** `git status -u --short` & `git diff --stat` (`2026-12-25`)
- **Summary Counts:** `10` modified tracked files (`894 insertions(+), 234 deletions(-)`), `39` newly created untracked files across `AUDIT/`, `crates/`, `devices/`, `docs/`, `results/`, `scripts/`, `RESEARCH/`, `TESTING/`, and `FINAL/`, plus `2` preserved pre-existing `.pyc` files under `shell/__pycache__/`.

---

## 1. Modified Tracked Files (`git diff --stat`)

| File | Diff Stat | Milestone | Purpose of Change |
|---|---:|---|---|
| `.github/workflows/ci.yml` | `+57 / -?` (`57` lines changed) | M3 | Added `research/2204a-readiness` trigger, `python3-yaml` install, `bash -n`, `py_compile`, `validate-device-profile.py --all`, negative invalid-profile rejection, `DRY_RUN=1` rootfs checks (`herolte` & `qemu/arm64-virt`), and non-dry-run virtual-profile guard check. |
| `Cargo.lock` | `+1` | M2 | Locked existing `libc = "0.2.192"` dependency linkage from `pardus-pure-core`. |
| `README.md` | `+129 lines diff` | M5A | Rewritten around verified behavior, GTK3 (`pardus-pure-shell`/`pardus-splash.py`) vs GTK4 (apps) boundary, 5-tier status taxonomy, `n=10` boot & `n=15` idle telemetry, SSH build/runtime note, and verification commands. |
| `crates/pardus-pure-core/Cargo.toml` | `+1` | M2 | Added `libc = "0.2"` dependency for `dlopen("libpam.so.0")` and `getpwuid_r`. |
| `crates/pardus-pure-core/src/lib.rs` | `+1` | M2 | Exported `pub mod auth;`. |
| `crates/pardus-pure-core/src/theme.rs` | `+66` | M2 | Added touch-safe (`>= 48px`) GTK3 lock-screen authentication card, entry, status/error, and primary/secondary button CSS rules (`lock-auth-*`, `lock-btn-*`). |
| `crates/pardus-pure-shell/src/lock.rs` | `+397 lines diff` | M2 | Removed unauthenticated swipe-to-dismiss bypass; added `gtk::Stack` (`"clock"`/`"auth"`), `KeyboardMode::Exclusive`, `SecretBuffer`, background-threaded `LinuxPamBackend` auth via `mpsc` + `glib::timeout_add_local`, `LockController` cooldown feedback, `delete-event`/`unmap` guards, and compositor `ext-session-lock-v1` absence documentation. |
| `crates/pardus-pure-shell/src/main.rs` | `+8 lines diff` | M2 | Guarded `lock_ui.win.connect_hide` so `top_win` and `nav_ui.win` are only restored when `!state.borrow().lock_visible`. |
| `docs/DURUM.md` | `251 lines diff` | M5A | Replaced stale Python-shell / `ruff`-CI narrative with verified `Pardus Pure` (Rust + GTK3/GTK4) architecture, `2026-12-25` live probe data, `n=10` boot & `n=15` idle statistics, PAM lock status, and SSH/firmware reality. |
| `scripts/build-pardus-mobile-rootfs.sh` | `+217 lines diff` | M3 | Added `--profile` / `DEVICE_PROFILE` (default `samsung/herolte`), `--dry-run` / `DRY_RUN=1`, Step `[0/6]` profile validation, non-dry-run virtual-profile guard, missing-firmware/feature reporting, Rust `aarch64` binary installation at Step `[5/6]` (replacing dead `shell/pardus-mobile-shell.py`), and credential-free `build-manifest.json` generation. |

*(Total tracked diff: `10 files changed, 894 insertions(+), 234 deletions(-)`.)*

---

## 2. Newly Created Files (Untracked, Grouped by Milestone)

### M1 — Audit & Baseline
- `AUDIT/INITIAL_AUDIT.md` — Full repository, sysroot, live S7 read-only probe, defect, risk, and guardrail audit.
- `AUDIT/BASELINE.md` — 5-column provenance separation matrix and pre-edit verification baseline.

### M2 — Lock Screen Security
- `crates/pardus-pure-core/src/auth.rs` — `SecretBuffer`, `AuthOutcome`, `AuthBackend`, `LinuxPamBackend` (`dlopen("libpam.so.0")`), `current_username()`, `LockController`, and 4 unit tests.
- `crates/pardus-pure-core/tests/lock_security.rs` — 8 integration & static security-contract tests (`r2_1`–`r2_8`).

### M3 — Modular Device-Profile Architecture
- `devices/common/schemas/device-profile.schema.json` — Version `1.0` JSON schema defining required device, boot, display, security, feature, firmware, and service fields.
- `devices/common/scripts/validate-device-profile.py` — Python stdlib + `PyYAML` profile validator (positive & negative field/security checks).
- `devices/common/scripts/render-build-manifest.py` — Credential-free JSON build-manifest generator.
- `devices/common/documentation/DEVICE_PROFILES.md` — Profile specification and usage guide.
- `devices/samsung/herolte/device.yaml` — Physical-prototype profile for Samsung Galaxy S7 (`herolte`).
- `devices/samsung/herolte/kernel/kernel-requirements.yaml` — `3.18.140` / Halium 11 kernel config & limitation record.
- `devices/samsung/herolte/kernel/README.md` — `herolte` kernel notes and partition guardrails.
- `devices/samsung/herolte/firmware/firmware-manifest.yaml` — External proprietary blob inventory (`vendor.img`, `halium-overlay`, `android-rootfs.img`).
- `devices/samsung/herolte/firmware/README.md` — Out-of-tree firmware provisioning instructions.
- `devices/samsung/herolte/services/services-manifest.yaml` — Systemd units, drop-ins, and udev rules manifest.
- `devices/qemu/arm64-virt/device.yaml` — Virtual-experimental reference profile (`qemu/arm64-virt`).
- `devices/qemu/arm64-virt/README.md` — Scope and `DRY_RUN=1` validation boundaries for `qemu/arm64-virt`.

### M4 — Real Galaxy S7 Measurement Tooling & Telemetry
- `scripts/s7-probe-readonly.sh` — Read-only SSH probe collecting `VmRSS`, `/proc/<PID>/smaps` `PSS` fallback, `CPU%`, and `therm_zone0..4` SoC temperature (with `--append-csv`).
- `scripts/s7-collect-trials.sh` — Dual-gated (`--approve-reboot` + `CONFIRM_REBOOT=YES`) reboot & shell telemetry collector.
- `scripts/summarize-trials.py` — Zero-fabrication statistical aggregator (`n`, `mean`, `median`, sample `stddev`, `min`, `max`).
- `results/measurement_methodology.md` — Boot-completion criteria, Linux `3.18.140` procfs/thermal methodology, and trial status.
- `results/boot_trials.csv` — `COMPLETE (n=10)` user-approved cold-boot/reboot telemetry rows.
- `results/shell_resource_trials.csv` — `COMPLETE (n=15)` `idle` `pardus-pure-shell` resource telemetry rows (`interaction` skipped `n=0`).

### M5A — Technical Documentation
- `docs/ARCHITECTURE.md` — Layered Halium 11 / `phoc` / GTK3-vs-GTK4 / `devices/` system architecture.
- `docs/BUILDING.md` — Host prerequisites, ARM64 cross-compile, `DRY_RUN=1`, and rootfs assembly guide.
- `docs/DEVICE_SUPPORT.md` — Explicit `samsung/herolte` physical vs `qemu/arm64-virt` virtual support matrix.
- `docs/SECURITY.md` — M2 PAM lock security, `ext-session-lock-v1` absence caveat, SSH build-vs-runtime matrix, and Halium platform risks.
- `docs/TESTING.md` — Separated Automated, Virtual-Device, Physical-Device, Manual, and Untested verification matrix.

### M5B — TÜBİTAK 2204-A Research Deliverables
- `RESEARCH/RESEARCH_QUESTION.md` — Neutral scientific title, `AS-1`–`AS-5` research questions, non-goals, and blind-review compliance.
- `RESEARCH/METHODOLOGY.md` — Hardware isolation, 4-layer architecture, root-cause methodology, M2 PAM design, and telemetry protocol.
- `RESEARCH/RESULTS.md` — Categorized findings (`28/28` tests, `n=10` boot, `n=15` idle shell, refutation of `~27 MB` RSS draft claim, skipped items).
- `RESEARCH/LIMITATIONS.md` — Kernel 3.18 constraints, `fimc-is2` `0600` workaround, `ext-session-lock-v1` gap, SSH/binary drift, and sample limits.
- `RESEARCH/REPORT_CHECKLIST.md` — 2026–2027 TÜBİTAK 2204-A formatting/anonymity checklist and ready-to-paste `Yapay Zeka Araçları Kullanım Beyanı`.

### M5C — Final Verification & Phase 10 Review (Owned by M5C)
- `TESTING/TEST_REPORT.md` — Canonical verification report separating Automated, Virtual-Device, Physical-Device, Manual, and Untested checks.
- `FINAL/EXECUTIVE_SUMMARY.md` — Phases 0–10 summary + explicit numbered answers to all 11 Phase 10 review questions.
- `FINAL/CHANGED_FILES.md` — This complete file inventory.
- `FINAL/TEST_RESULTS.md` — Consolidated Gate 1 (17/17) + live S7 `n=10` / `n=15` telemetry summary.
- `FINAL/SECURITY_REVIEW.md` — Deep technical security review across PAM, lock UI, compositor, SSH, and Halium.
- `FINAL/RESEARCH_EVIDENCE.md` — Claim-to-evidence traceability matrix and refutation log.
- `FINAL/REMAINING_TASKS.md` — Honest checklist of pending manual, deployment, and submission steps.

---

## 3. Preserved Pre-Existing Untracked Residue

| Path | Size | Status |
|---|---:|---|
| `shell/__pycache__/pardus-mobile-shell.cpython-311.pyc` | `74,476 B` | **Preserved untouched** (remnant from pre-`ad1d1ee` Python prototype; verified intact in Gate 1 Check #8/#17) |
| `shell/__pycache__/pardus-mobile-shell.cpython-314.pyc` | `72,177 B` | **Preserved untouched** (remnant from pre-`ad1d1ee` Python prototype; verified intact in Gate 1 Check #8/#17) |
