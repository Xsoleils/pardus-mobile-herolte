# Pre-Edit Baseline & Provenance Matrix (`AUDIT/BASELINE.md`)

- **Repository:** `pardus-mobile-herolte` (`c:\Users\Admin\Desktop\ios16s7\OpenSource\pardus-mobile-herolte`)
- **Branch / Base Commit:** `research/2204a-readiness` at `af61c2f`
- **Baseline Capture Date:** 2026-12-25
- **Purpose:** Strictly separate pre-existing repo measurements, historical device/CI logs, claims in draft TÜBİTAK 2204-A reports, independently reproduced pre-edit commands (WSL2 + live read-only S7 probe), and unverified/pending claims before any Phase 2–10 changes occur.

---

## 1. Provenance Separation Matrix

| Metric / Claim | (a) Existing Repo Measurements (`README.md`, `docs/DURUM.md`) | (b) Existing Device / CI Logs Cited in Commits & Docs | (c) Previously Reported in Draft PDFs / Docs | (d) Independently Reproduced Pre-Edit Baseline (2026-12-25) | (e) Unverified / Pending Status |
|---|---|---|---|---|---|
| **Boot Time (`graphical.target`)** | `README.md:59`: `14.26s`; `docs/DURUM.md:47,54`: `1min 5.332s -> 14.258s` (`2.904s + 2m 5.573s = 2m 8.477s` -> `5.469s + 15.714s = 21.184s`) | `ffe63aa` / `9780af7` / `proje_raporu.pdf` `LOG-BOOT-01`: single post-fix `systemd-analyze` output | `tubitak_2204a_pardus_mobile_rapor.md:21,74`: `65,33 sn -> 14,26 sn (%78,2 iyileşme)` without `n=1` caveat; `proje_raporu.pdf:3,5,8`: explicitly marked `n=1` preliminary finding | Live S7 `systemd-analyze` (`10.15.19.82`, `up 1 min`): `2.838s (kernel) + 24.136s (userspace) = 26.974s`; `graphical.target reached after 23.819s in userspace` | **Pending `n >= 10` cold-boot trials** (requires explicit reboot approval). Single `14.26s` vs `23.82s` proves boot variance. |
| **Shell Memory Footprint (RSS / PSS)** | Not measured in `docs/DURUM.md` or `README.md` | None for `pardus-pure-shell` | `tubitak_2204a_pardus_mobile_rapor.md:21,42,77`: claimed `~27 MB` (Rust `aarch64`) vs `~65 MB` (Python/Phosh); `proje_raporu.pdf:9`: explicitly noted Rust RSS was **not** measured | Live S7 `PID 3569` (`/usr/bin/pardus-pure-shell`): `VmRSS = 111,656 kB` (`~109.0 MiB`), `SHR = 47,256 kB`, `Pss = 86,633 kB` (from `/proc/3569/smaps`; `smaps_rollup` absent on 3.18), `VmSize = 750,908 kB`, `Threads = 6` | **Earlier `~27 MB` claim disproven** by live `VmRSS` / `Pss`. Controlled idle vs. interaction `n >= 10` sampling series **pending**. |
| **`pardus-pure-shell` Binary Size** | `README.md:32,44`: `773 KB` | `ad1d1ee` era build | Not listed separately in `proje_raporu.pdf` | Live S7 `/usr/bin/pardus-pure-shell`: `857,040 B` (`~837 KiB` / `857 KB` SI, Dec 23). Companion apps: `settings` `529,336 B`, `files` `398,264 B`, `calc` `398,264 B` | Local release cross-build (`build-rust-arm64.sh`) size not yet re-generated after `af61c2f` (pending M3/M5C). |
| **Shell Idle CPU Usage** | `docs/DURUM.md:25,58,105`: `%3.2 -> %0.0` (measured on deleted Python `pardus-mobile-shell.py` after `nmcli` -> `Gio.DBusProxy`) | `c4f5fdc`: `top -b -n 2 -d 3` on Python shell | `tubitak_2204a_pardus_mobile_rapor.md:21,76`: `%0,0 – %0,5` attributed to new shell; `proje_raporu.pdf:3,8`: correctly attributed `%3,2 -> %0,0` to Python prototype | Live S7 `top -b -n 2 -d 3 -p 3569` (at `up 1 min`): `0.7% CPU` (and `ps` `4.2%` cumulative since start); `collect_status()` in `system.rs:70-125` still spawns `nmcli`/`bluetoothctl` every 5s | Controlled idle vs. interaction CPU sampling of `pardus-pure-shell` **pending**. |
| **Thermal Profile (SoC & Battery)** | `docs/DURUM.md:25,104`: `therm_zone0..4` `40.0–41.0°C`, `max77854-fuelgauge` `31.5°C`, `battery` `31.6°C`; `README.md:65`: `30–44°C` | `c4f5fdc` live sysfs log | `tubitak_2204a_pardus_mobile_rapor.md:21,75`: claimed `30.0–32.2 °C` SoC (conflated fuelgauge/battery with SoC); `proje_raporu.pdf:8`: corrected to `SoC: 40,0–41,0 °C \| Pil: 31,5–31,6 °C` | Live S7 sysfs: `thermal_zone0` (`max77854-fuelgauge`) `31.2 °C`, `thermal_zone1..5` (`therm_zone0..4`) `39.0–41.0 °C`, `thermal_zone6` (`ac`) `35.7 °C`, `thermal_zone7` (`battery`) `31.3 °C` | `system.rs:63` reads `thermal_zone0` (fuelgauge), not `therm_zone0..4`. Sustained load thermal logging **pending**. |
| **SSH Hardening Config** | `docs/DURUM.md:145`: `PermitRootLogin yes, PasswordAuthentication yes` | `f14d32c` hardened `scripts/build-pardus-mobile-rootfs.sh:174-177` to `prohibit-password` / `no` | `tubitak_2204a_pardus_mobile_rapor.md:50` & `proje_raporu.pdf:7`: cited build script's `PermitRootLogin prohibit-password` & `PasswordAuthentication no` | WSL2 sysroot `99-pardus-mobile.conf` AND live S7 `99-pardus-mobile.conf` + `sshd -T`: `permitrootlogin yes`, `passwordauthentication yes`, `pubkeyauthentication yes`, `usepam yes`. `ssh s7` (`192.168.1.18`) failed host-key verification (`EXIT=255`); `root@10.15.19.82` succeeded (`EXIT=0`) | Build-time script (`prohibit-password`/`no`) and live S7 (`yes`/`yes`) are out of sync. Live SSH config not modified without explicit approval. |
| **Lock Screen Security & Compositor** | `docs/DURUM.md:38`: `Kilit Ekranı & Kilidi Aç` (`lock_only.png`) | `af61c2f` `step7_lock.png` | `proje_raporu.pdf` Ek-7: shows swipe-up lock screen | `crates/pardus-pure-shell/src/lock.rs:169-209`: unauthenticated swipe-up sets `lock_visible = false`; `KeyboardMode::OnDemand` (line 54). Sysroot `phoc 0.28.0` / `libwlroots7d 0.12.0` has `zwlr_layer_shell_v1` & `zwlr_foreign_toplevel_manager_v1`, lacks `ext_session_lock_v1`. `libpam0g-dev` (`pam_appl.h`) absent on host & sysroot; `libpam.so.0` + setgid `/sbin/unix_chkpwd` present | Real PAM auth, zeroization, rate-limiting, `KeyboardMode::Exclusive`, and honest `Layer::Overlay` limitation docs **pending Phase 2**. |
| **Rust Workspace & CI Checks** | `docs/DURUM.md:146`: still lists old Python CI (`ShellCheck, py_compile, ruff`, run `51154863028`) | `ad1d1ee` updated `.github/workflows/ci.yml` to Rust + ShellCheck | `proje_raporu.pdf:6,10` `CI-RUST-01`: `16 birim testi`, `ShellCheck (0 hata)` | WSL2 pre-edit: `cargo fmt` (`0`), `cargo check` (`0`), `cargo clippy -- -D warnings` (`0`), `cargo test` (`0`, `16/16` pass), `aarch64` `cargo check` (`0`), `shellcheck -S warning scripts/*.sh` (`0`), `bash -n` (`0`), `py_compile` (`0`) | Adding PAM tests, profile validator tests, and CI integration **pending Phases 2–5**. |
| **Hardware Subsystems (Audio / BT / RIL / Sensors / OSK)** | `docs/DURUM.md:16-33,107-140`: Audio loopback (`peak=16080, rms=5816.7`), `hci0` scan, `/ril_0` (`SimManager Present: false`), `K6DS3TR`/`TMD4904`, `squeekboard` `tr`/`tr+f`, camera `0600` locked | `c4f5fdc`, `292dadd`, `c54edf0` commits & PNGs | `proje_raporu.pdf:5,8,10`: `TEST-AUD-01`, `TEST-BT-02`, Table 7 marking Audio/BT/RIL/Sensors as `Kısmen` | Live S7 `systemctl`: `pardus-mobile`, `android-mount`, `lxc@android`, `hwcomposer`, `bluetooth`, `ofono`, `ssh`, `usb-tethering` `active`; `herolte-bluetooth` observed `activating` at `up 1 min` | Physical SIM voice/SMS/data, BT A2DP/HFP pairing, 3.5mm jack, `mem` suspend/wake, physical keys, cold-boot splash, camera, GPS/NFC/FP remain **untested/pending**. |

---

## 2. Independently Executed Pre-Edit Commands (2026-12-25)

### 2.1 Environment & Sysroot Inspection (WSL2 `Ubuntu`)

- **Rust toolchain (`/root/.cargo/bin`):**
  - `rustc --version` -> `rustc 1.100.1 (20ddd0171 2026-11-25)`
  - `cargo --version` -> `cargo 1.100.1 (3acc79c0c 2026-11-05)`
  - `cargo clippy --version` -> `clippy 0.1.100 (20ddd01716 2026-11-25)`
  - `rustup target list --installed` -> `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-gnu`
- **Cross & Analysis Tools:**
  - `aarch64-linux-gnu-gcc --version | head -n 1` -> `aarch64-linux-gnu-gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0`
  - `shellcheck --version | head -n 2` -> `version: 0.11.0`
  - `python3 --version` -> `Python 3.14.4`; `python3 -c "import yaml; print('PyYAML', yaml.__version__)"` -> `PyYAML 6.0.3`
  - `qemu-system-aarch64 --version | head -n 1` -> `QEMU emulator version 10.2.1 (Debian 1:10.2.1+ds-1ubuntu3.4)`; `/usr/share/qemu-efi-aarch64/QEMU_EFI.fd` present (`2,097,152 B`).
- **Host (`amd64`) & Sysroot (`/home/gemini/pardus23-mobile-build/rootfs`) Libraries:**
  - Host: `libgtk-3-dev 3.24.52-0ubuntu1`, `libgtk-4-dev 4.22.4+ds-0ubuntu0.2`, `libgtk-layer-shell-dev 0.10.0-1`, `libpam0g 1.7.0-5ubuntu3.2` (`libpam0g-dev` **not installed**).
  - Sysroot: `libpam0g 1.5.2-6+deb12u2` (`libpam.so.0 -> libpam.so.0.85.1`, `67,512 B`), `/sbin/unix_chkpwd` (`-rwxr-sr-x root:shadow`, `67,680 B`), `/etc/pam.d/{login,common-auth}` present; `/usr/include/security/pam_appl.h` and `libpam0g-dev` **absent**.
  - Sysroot compositor: `phoc 0.28.0-1+droidian0+git20230603161724.e11a13f.bookworm.production`, `libwlroots7d 0.12.0-1hybrismobian10+git20221212185246.91ef62f.bookworm.production`. `strings` detected `zwlr_layer_shell_v1` and `zwlr_foreign_toplevel_manager_v1`; **zero** matches for `session_lock` (`ext_session_lock_v1` / `wlr_session_lock_v1` absent).
  - Sysroot `boot/` directory is empty (no `vmlinuz` / `initrd` for QEMU direct kernel boot).

### 2.2 Pre-Edit Verification Suite (WSL2)

| Check | Exact Command | Exit Code | Result |
|---|---|---:|---|
| Git branch & status | `git checkout -b research/2204a-readiness` & `git status -u` | `0` | Clean switch from `main` (`af61c2f`); untracked `shell/__pycache__/` preserved |
| Rust format | `cargo fmt --all -- --check` | `0` | Pass |
| Rust workspace check | `cargo check --workspace --all-targets` | `0` | Pass |
| Rust ARM64 cross-check | `PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_SYSROOT_DIR=/home/gemini/pardus23-mobile-build/rootfs ... cargo check --workspace --target aarch64-unknown-linux-gnu` | `0` | Pass |
| Rust clippy | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | Pass (0 warnings) |
| Rust tests | `cargo test --workspace` | `0` | Pass (`16/16`: `pardus-pure-calc` 1, `pardus-pure-core` unit 4, `gate2_regressions` 7, `redesign_acceptance` 4) |
| ShellCheck | `shellcheck -S warning scripts/*.sh` | `0` | Pass |
| Bash syntax | `bash -n scripts/build-pardus-mobile-rootfs.sh scripts/build-rust-arm64.sh` | `0` | Pass |
| Python syntax | `python3 -m py_compile scripts/pardus-splash.py` | `0` | Pass |

### 2.3 Device Reachability & Read-Only Live S7 Probe (2026-12-25)

| Probe Target | Exact Command | Exit Code | Result |
|---|---|---:|---|
| ADB (WSL2) | `adb devices -l` | `0` | Empty list (`List of devices attached`) |
| SSH alias `s7` (Windows) | `ssh -o BatchMode=yes -o ConnectTimeout=3 s7 "uname -a"` | `255` | `Host key verification failed` (stale ECDSA key for `192.168.1.18` in `known_hosts:3`) |
| USB RNDIS `10.15.19.82` (Windows) | `ssh -o BatchMode=yes -o ConnectTimeout=3 root@10.15.19.82 "uname -a"` | `0` | **Reachable:** `Linux pardus-mobile 3.18.140-g71309f857e27-dirty #1 SMP PREEMPT Sun Dec 13 12:17:09 UTC 2026 aarch64 GNU/Linux` |
| Read-only live probe (`10.15.19.82`) | `systemd-analyze`, `systemctl --failed`, `sshd -T`, `ps`, `top -b -n 2 -d 3 -p 3569`, `/proc/3569/{status,smaps}`, `thermal_zone*/temp` | `0` | Recorded in Section 1 column `(d)` above; zero writes/reboots performed |

---

## 3. Summary of Unverified / Pending Claims Entering Phase 2

1. **Authentication & Lock Screen:** PAM verification, credential buffer zeroization, bounded rate-limiting, `KeyboardMode::Exclusive`, and automated security tests are not yet implemented (`lock.rs` currently dismisses on swipe).
2. **Cold-Boot Statistics (`n >= 10`):** Requires explicit user approval before any device reboot; `14.26s` (`n=1` historical) vs `23.82s` (`n=1` live) confirms single-trial measurements are insufficient.
3. **Controlled `pardus-pure-shell` Resource Trials:** Idle vs. interaction RSS/PSS/CPU series over fixed `SAMPLE_DURATION_S` windows are pending Phase 6 scripts.
4. **Build Script Parity & Device Profiles:** `scripts/build-pardus-mobile-rootfs.sh` still references deleted `shell/pardus-mobile-shell.py`, and modular `devices/` profiles + `qemu/arm64-virt` dry-run checks do not yet exist.
5. **TÜBİTAK 2204-A Rule Alignment:** `proje_raporu.pdf` requires removal of the cover page and addition of the mandatory AI tools declaration (`Yapay Zeka Araçları Kullanım Beyanı`) before final submission.
