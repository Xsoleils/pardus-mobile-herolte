# Initial Project Audit (`AUDIT/INITIAL_AUDIT.md`)

- **Repository:** `pardus-mobile-herolte` (`c:\Users\Admin\Desktop\ios16s7\OpenSource\pardus-mobile-herolte`)
- **Audit Branch:** `research/2204a-readiness` (created from `main` at commit `af61c2f`)
- **Audit Date:** 2026-12-25
- **Scope:** Pre-refactoring full inspection of repository architecture, source code, build scripts, CI, sysroot, live Galaxy S7 (`herolte`) read-only state (via USB RNDIS `10.15.19.82`), and existing TÜBİTAK 2204-A draft artifacts.

---

## 1. Repository Architecture

The project is organized as a Cargo workspace (Rust 2021 edition, `resolver = "2"`, workspace version `0.2.0`) paired with a Debian/Pardus ARM64 rootfs builder script, a Python framebuffer/Wayland splash renderer, GitHub Actions CI, and documentation/screenshots.

### 1.1 Cargo Workspace Crates (`Cargo.toml:1-22`)

Release profile uses `lto = "thin"`, `codegen-units = 1`, `strip = true`, `opt-level = "z"`.

| Crate | Type / UI Toolkit | Purpose & Key Modules |
|---|---|---|
| `crates/pardus-pure-core` | Library (toolkit-agnostic Rust + `wayland-client 0.31` + `wayland-protocols-wlr 0.2`) | Shared core library: `apps.rs` (`DOCK_APPS` 4, `GRID_APPS` 12, `ALL_APPS` 20), `icons.rs` (inline SVG squircle icons & `WALLPAPER_PIXEL_DARK`), `system.rs` (sysfs battery/temp, `nmcli`/`bluetoothctl`/`brightnessctl`/`squeekboard`/`grim` wrappers, Turkish date formatting), `theme.rs` (Obsidian `#0B0D12` & Pardus Gold `#F5A623` tokens, `SHELL_CSS` for GTK3, `APP_GTK4_CSS` for GTK4), `toplevel.rs` (`ToplevelController` Wayland client for `zwlr_foreign_toplevel_manager_v1`). Contains 2 integration test suites: `tests/gate2_regressions.rs` (7 tests) and `tests/redesign_acceptance.rs` (4 tests). |
| `crates/pardus-pure-shell` | Binary (**GTK3** `gtk = "0.18"`, `gtk-layer-shell = "0.8"`) | Modular Wayland smartphone shell split into 7 source files: `main.rs` (compositor layer wiring, 5s status polling, top-bar drag, callbacks), `home.rs` (`top_win` status bar on `Layer::Overlay` + `home_win` wallpaper/clock/4x3 grid/4-icon dock/search pill on `Layer::Bottom`/`Layer::Top`), `drawer.rs` (searchable `ALL_APPS` drawer with Turkish case-folding `tr_lower`), `shade.rs` (animated quick-settings shade & brightness slider), `recents.rs` (horizontal `wlr-foreign-toplevel` card switcher), `lock.rs` (`Layer::Overlay` lock UI), and `nav.rs` (48px bottom gesture bar for Home tap/swipe and 320ms Recents hold). |
| `crates/pardus-pure-settings` | Binary (**GTK4** `gtk4 = "0.7"`, `v4_8`) | Touch-first undecorated Settings app (`tr.org.pardus.PureSettings`) with bottom tabs (`Ağ`, `Ekran`, `Ses`, `Sistem`) calling `pardus_pure_core::system` and `pactl`. |
| `crates/pardus-pure-files` | Binary (**GTK4** `gtk4 = "0.7"`, `v4_8`) | Touch-first undecorated file browser (`tr.org.pardus.PureFiles`) with directory navigation and quick shortcuts (`Ev`, `İndirilenler`, `Resimler`, `Kök`). |
| `crates/pardus-pure-calc` | Binary (**GTK4** `gtk4 = "0.7"`, `v4_8`) | Touch-first undecorated calculator (`tr.org.pardus.PureCalc`) with 1 unit test (`tests::calc_evaluates_basic_ops`). |

### 1.2 Scripts, Build System, CI, and Documentation

- `scripts/build-pardus-mobile-rootfs.sh` (1,296 lines): Debootstraps Pardus 23 (`yirmiuc-deb`, `arm64`), configures Pardus + Droidian `bookworm` APT sources with `99-pardus-halium.pref` pinning, installs Halium 11 / Phosh / `phoc` / `pulseaudio 14.2` (`jb2q`) / `ofono 1.24`, creates `pardus` (UID 1000), writes SSH config, systemd units/drop-ins, `herolte-bt-attach`, `squeekboard` Turkish Q/F layouts, `70-exynos8890.rules`, `99-exynos8890-fimc-lock.rules`, `usb-tethering`, `mount-android.sh`, and LXC config.
- `scripts/build-rust-arm64.sh` (15 lines): Cross-compiles the Cargo workspace for `aarch64-unknown-linux-gnu` using `aarch64-linux-gnu-gcc` and sysroot `/home/gemini/pardus23-mobile-build/rootfs` via `PKG_CONFIG_ALLOW_CROSS=1`.
- `scripts/pardus-splash.py` (372 lines): Dual-mode splash renderer (`--mode fb0` via Cairo + `/dev/fb0` `mmap` guarded by `MIN_BOOT_FB_SMEM_LEN = 29491200` and `_hwcomposer_is_active()`, and `--mode wayland` using **GTK3** `Gtk 3.0` + `GtkLayerShell 0.1`).
- `.github/workflows/ci.yml` (44 lines): Two jobs on `ubuntu-latest` (`main` push/PR) — `rust` (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) and `shell` (`ludeeus/action-shellcheck@master` over `./scripts` at `severity: warning`).
- `README.md`, `docs/DURUM.md`, `docs/KURTARMA.md`, and `docs/screenshots/*.png` (24 PNGs across legacy Python shell, `ad1d1ee`, and `af61c2f`).
- **Untracked workspace residue:** `shell/__pycache__/pardus-mobile-shell.cpython-311.pyc` (74,476 B) and `pardus-mobile-shell.cpython-314.pyc` (72,177 B) remain on disk from before `shell/pardus-mobile-shell.py` (1,251 lines) was removed in commit `ad1d1ee`. Left untouched per Git preservation rules.

---

## 2. Confirmed Functionality vs. Unverified / Historical Claims

### 2.1 Independently Verified in Current Workspace & Sysroot (2026-12-25)

- **Rust workspace build, lint, format, and unit/contract tests:** `cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (`16/16` passing tests) all pass cleanly on WSL2.
- **Script lint & syntax:** `shellcheck -S warning scripts/*.sh`, `bash -n scripts/build-pardus-mobile-rootfs.sh scripts/build-rust-arm64.sh`, and `python3 -m py_compile scripts/pardus-splash.py` all pass cleanly.
- **Compositor & PAM sysroot reality (`/home/gemini/pardus23-mobile-build/rootfs`):**
  - `phoc` (`0.28.0-1+droidian0+git20230603161724.e11a13f.bookworm.production`) and `libwlroots7d` (`0.12.0-1hybrismobian10+git20221212185246.91ef62f.bookworm.production`) expose `zwlr_layer_shell_v1` and `zwlr_foreign_toplevel_manager_v1`, and **lack** `ext_session_lock_v1` / `wlr_session_lock_v1`.
  - `libpam0g:arm64` (`1.5.2-6+deb12u2`) provides `libpam.so.0` and setgid-`shadow` `/sbin/unix_chkpwd` (`-rwxr-sr-x`), with `/etc/pam.d/login` and `/etc/pam.d/common-auth`, while `libpam0g-dev` (`pam_appl.h`, `libpam.so`) is absent in both the ARM64 sysroot and the WSL2 amd64 host.

### 2.2 Independently Verified on Live Galaxy S7 (Read-Only Probe via `10.15.19.82`, 2026-12-25)

- **Kernel & OS:** `Linux pardus-mobile 3.18.140-g71309f857e27-dirty #1 SMP PREEMPT Sun Dec 13 12:17:09 UTC 2026 aarch64 GNU/Linux`, `Pardus GNU/Linux 23 (yirmiuc) Mobile`.
- **Running services:** `systemd --failed` = `0 loaded units listed`. Active units include `pardus-mobile`, `android-mount`, `lxc@android`, `android-service@hwcomposer`, `bluetooth`, `ofono`, `ssh`, `usb-tethering`. (`herolte-bluetooth` was observed in `activating` state at `up 1 min`.)
- **Live `pardus-pure-shell` & companion binaries:** `/usr/bin/pardus-pure-shell` (`857,040 B`, Dec 23), `/usr/bin/pardus-pure-settings` (`529,336 B`), `/usr/bin/pardus-pure-files` (`398,264 B`), `/usr/bin/pardus-pure-calc` (`398,264 B`) are installed on the device, and `/usr/local/bin/pardus-mobile-launch` directly executes `/usr/bin/pardus-pure-shell` (an older `45,516 B` `/usr/bin/pardus-mobile-shell` Python file also remains on the device).
- **Live `pardus-pure-shell` resource snapshot (`PID 3569`):** `VmRSS = 111,656 kB`, `SHR = 47,256 kB`, `Pss = 86,633 kB` (summed from `/proc/3569/smaps` because 3.18 lacks `smaps_rollup`), `VmSize = 750,908 kB`, `Threads = 6`, `0.7% CPU` at probe time.
- **Live `systemd-analyze` on this boot:** `Startup finished in 2.838s (kernel) + 24.136s (userspace) = 26.974s`, `graphical.target reached after 23.819s in userspace`.
- **Live thermal zones:** `thermal_zone0` (`max77854-fuelgauge`) `31.2 °C`, `thermal_zone1..5` (`therm_zone0..4`) `39.0–41.0 °C`, `thermal_zone6` (`ac`) `35.7 °C`, `thermal_zone7` (`battery`) `31.3 °C`.
- **Live `sshd -T`:** `permitrootlogin yes`, `passwordauthentication yes`, `pubkeyauthentication yes`, `usepam yes`.

### 2.3 Historical Device Logs vs. Unverified / Pending Claims

- **Historical logs in `docs/DURUM.md` (not re-run in this audit):** `bluebinder` timeout fix single-trial `graphical.target = 14.258s` (now contrasted with `23.819s` observed on live probe, proving variance across boots), `pardus-splash --mode fb0 --allow-live-fb0-mmap` `0.35s` test, `paplay 880 Hz` / `parec` audio loopback (`peak=16080, rms=5816.7`), `hci0` Bluetooth scan, `ofono` `/ril_0` D-Bus properties, `sensorfwd` / `K6DS3TR` / `TMD4904`, `squeekboard` `tr`/`tr+f`, and `wlr-randr` rotation/DPMS.
- **Pending / Unverified Claims:**
  - `n >= 10` statistically valid cold-boot trials (requires explicit reboot approval).
  - Structured idle vs. interaction `pardus-pure-shell` RSS/PSS/CPU trials over controlled `SAMPLE_DURATION_S` windows.
  - `pardus-boot-splash.service` cold-boot visual execution before `hwcomposer` and `20-splash-shutdown.conf` execution during real `poweroff`/`reboot`.
  - Physical hardware interactions: `gpio_keys` / `sec_touchkey` physical presses, `mem` deep sleep + wake, physical tilt orientation & compass calibration, 3.5mm headset jack (`event7`), earpiece listening, Bluetooth A2DP/HFP pairing, cellular SIM voice/SMS/data, camera (`fimc-is2` locked), fingerprint, NFC, GPS, notification LED.

---

## 3. Known Defects

1. **Unauthenticated Lock Screen Bypass (`crates/pardus-pure-shell/src/lock.rs:169-209`):**
   - `drag.connect_drag_end` checks `let unlocking = dy < -80.0 && (-dy) > dx.abs() * 1.1;` (line 174) and unconditionally hides `lock_win` (`lw.hide()` / `lw_c.hide()`) and sets `state.borrow_mut().lock_visible = false` (lines 178-179, 198-203) without requesting or verifying any PIN, password, or PAM credential.
2. **Lock Screen Focus, Dismissal, and Signal Gaps (`lock.rs:54`, `main.rs:242-265`):**
   - `lock.rs:54` configures `KeyboardMode::OnDemand` instead of `KeyboardMode::Exclusive`.
   - `lock_win` has no `connect_delete_event` handler preventing unexpected window close while locked.
   - `main.rs:259-264` unconditionally calls `tw.show_all()` and `nw.show_all()` inside `lock_ui.win.connect_hide`, without verifying `!state.borrow().lock_visible` or re-showing `lock_win` on unexpected unmap while locked.
3. **Broken Rootfs Builder Shell Integration (`scripts/build-pardus-mobile-rootfs.sh:601, 1265-1268`):**
   - Line 601 writes `/usr/local/bin/pardus-mobile-launch` to execute `/usr/bin/pardus-mobile-shell`, and lines 1265-1268 check `if [ -f "$REPO_ROOT/shell/pardus-mobile-shell.py" ]`, even though `shell/pardus-mobile-shell.py` was deleted in commit `ad1d1ee`.
   - The script never installs `pardus-pure-shell`, `pardus-pure-settings`, `pardus-pure-files`, or `pardus-pure-calc` into `$ROOTFS/usr/bin/`, meaning a fresh build from `scripts/build-pardus-mobile-rootfs.sh` produces a broken session launcher missing the Rust shell and apps.
4. **Stale `docs/DURUM.md` (`docs/DURUM.md:11, 58, 105, 144-146`):**
   - Still references deleted `shell/pardus-mobile-shell.py`, claims CI runs `ShellCheck, py_compile, ruff` (CI was switched to Rust `fmt`/`clippy`/`test` + `ShellCheck` in `ad1d1ee`), and omits `pardus-pure-shell` and the three GTK4 apps.
5. **Shell Status Polling Still Spawns Subprocesses (`crates/pardus-pure-core/src/system.rs:70-125`, `crates/pardus-pure-shell/src/main.rs:360-379`):**
   - `collect_status()` runs every 5 seconds and spawns `nmcli -t -f ACTIVE,SSID dev wifi` and `bluetoothctl show` synchronously on the GTK main loop, contradicting `docs/DURUM.md:105`'s narrative about eliminating periodic `nmcli` subprocesses (which was done in the now-deleted Python prototype).
   - `read_soc_temp_c()` (`system.rs:62-68`) reads `/sys/class/thermal/thermal_zone0/temp`, which on `herolte` is `max77854-fuelgauge` (~31.2 °C), not the Exynos SoC zones (`thermal_zone1..5` `therm_zone0..4`, ~39–41 °C).
6. **Phoc 0.28.0 `set_minimized()` No-Op Workaround (`crates/pardus-pure-core/tests/gate2_regressions.rs:54-64, 188-194`):**
   - Because `phoc 0.28.0` ignores `zwlr_foreign_toplevel_handle_v1::set_minimized()`, `main.rs:321` raises `home_win` to `Layer::Top` on Home press, requiring `home.rs:66`, `recents.rs:280`, and `shade.rs:390` to lower `home_win` back to `Layer::Bottom` when launching/activating apps.
7. **`herolte-bluetooth.service` Observed `activating` on Live Device:**
   - During the live read-only probe at `up 1 min`, `herolte-bluetooth.service` remained in `activating` state while `bluetooth.service` was `active` (requires further read-only journal inspection in Phase 6).

---

## 4. Security Risks

| Risk Area | Exact Evidence / Location | Severity & Analysis |
|---|---|---|
| **Trivial Lock Screen Bypass** | `crates/pardus-pure-shell/src/lock.rs:169-209` | **Critical:** Any user can dismiss the lock screen with an upward swipe (`dy < -80.0`) without authentication. |
| **Compositor Session-Lock Protocol Gap** | `phoc 0.28.0` / `libwlroots7d 0.12.0` (`strings` check) | **High (Architectural Constraint):** Compositor lacks `ext-session-lock-v1` (wlroots >= 0.16) and `wlr-session-lock-v1`. A `Layer::Overlay` GTK window with `KeyboardMode::Exclusive` + real PAM auth provides shell-layer UI protection, **not** compositor-enforced multi-output/VT/client-isolation guarantees (e.g., if `pardus-pure-shell` crashes and systemd restarts it, underlying windows are temporarily exposed). |
| **SSH Build-Time vs. Runtime/Sysroot Discrepancy** | `scripts/build-pardus-mobile-rootfs.sh:174-177` vs. live `sshd -T` & sysroot `99-pardus-mobile.conf` | **High (Operational & Honesty Risk):** Build script hardens SSH (`PermitRootLogin prohibit-password`, `PasswordAuthentication no`, `chage -d 0 pardus`, `passwd -l root`), but both the WSL2 sysroot (Dec 21) and the live S7 (confirmed by `sshd -T`) still run `PermitRootLogin yes` and `PasswordAuthentication yes`. Also, Windows `~/.ssh/known_hosts` triggered a host-key mismatch on `s7` (`192.168.1.18`), while `root@10.15.19.82` succeeded directly. |
| **Permissive Halium Device Nodes (`0666`) & Unconfined LXC** | `scripts/build-pardus-mobile-rootfs.sh:694-696, 740, 826, 839-849, 1214` | **Medium–High (Platform Constraint):** `mali0`, `ion`, `ump`, `fimg2d`, `mobicore-user`, `hwbinder`, `vndbinder`, `anbox-*`, `binder`, and `ashmem` are `0666`, and Android LXC runs with `lxc.apparmor.profile = unconfined`. Acceptable only as a documented single-user prototype limitation; widens local privilege-escalation/IPC surface. |
| **Missing `libpam0g-dev` in Build Environments** | Host amd64 & ARM64 sysroot (`dpkg-query`) | **Implementation Constraint:** `pam_appl.h` and `libpam.so` are absent in both environments; only `libpam.so.0` (`LIBPAM_1.0`) and setgid `unix_chkpwd` exist. Linking against `-lpam` at build time would break cross-builds unless `dlopen("libpam.so.0")` is used. |
| **Camera Udev Lock Workaround** | `scripts/build-pardus-mobile-rootfs.sh:858-861` | **Operational Trade-off:** `99-exynos8890-fimc-lock.rules` locks `video*`/`v4l-subdev*` to `0600 root:root` to prevent `fimc-is2` infinite loops, disabling camera access rather than fixing the kernel driver. |

---

## 5. Documentation & Draft Report Inconsistencies

1. **GTK3 vs. GTK4 Conflation:** `README.md:34` labels companion apps GTK4 but omits that `pardus-pure-shell` (`crates/pardus-pure-shell/Cargo.toml:10`) and `scripts/pardus-splash.py:260` use **GTK3** (`gtk = "0.18"`, `gtk-layer-shell = "0.8"`), while only `pardus-pure-{settings,files,calc}` use **GTK4** (`gtk4 = "0.7"`).
2. **`pardus-pure-shell` Binary Size Claim:** `README.md:32, 44` cites `773 KB`; live S7 `/usr/bin/pardus-pure-shell` is `857,040 B` (`~837 KiB`, `~857 KB` SI).
3. **Boot Time & Thermal Claims:** `README.md:59, 65` presents `graphical.target 14.26s` (a single `n=1` post-reset figure) and `30–44°C` without statistical spread or zone clarification (`max77854-fuelgauge` ~31°C vs `therm_zone0..4` ~40–41°C), whereas the live probe at `up 1 min` measured `23.819s` userspace `graphical.target`.
4. **`docs/DURUM.md` Outdated State:** Describes Python `shell/pardus-mobile-shell.py`, `ruff` CI, and `PermitRootLogin yes` as current repo state even after `f14d32c` (SSH hardening in script), `ad1d1ee` (Rust rewrite), and `af61c2f` (modular shell).
5. **Draft TÜBİTAK 2204-A Artifacts:**
   - `tubitak_2204a_pardus_mobile_rapor.md` contains disproven/unverified claims (`~27 MB` Rust RSS vs `111,656 kB` `VmRSS` / `86,633 kB` `Pss` observed live; `30.0–32.2 °C` SoC temp; and personal GitHub URL `https://github.com/Xsoleils/pardus-mobile-herolte` violating blind review).
   - `proje_raporu.pdf` (10 pages, identical to `pardus_rapor.pdf`) corrected most technical exaggerations (explicitly noting `n=1`, SoC `40.0–41.0 °C`, missing Rust RSS, and missing rootfs integration), **but** includes a **cover page (Page 1)** and **omits the mandatory "Yapay Zeka Araçları Kullanım Beyanı"** required by the 2026–2027 TÜBİTAK 2204-A guide.

---

## 6. Hardware & Halium 11 / Linux 3.18.140 Limitations

- **Kernel `3.18.140` lacks `/proc/<PID>/smaps_rollup`** (verified live: `No such file or directory`; `smaps_rollup` entered Linux 4.14). Memory PSS measurements must parse `/proc/<PID>/smaps`.
- **No `CONFIG_BACKPORT_BT_HCIVHCI`:** `/dev/vhci` is unavailable, preventing `bluebinder`; requires custom `herolte-bt-attach` UART H4 (`3,000,000 baud`, `CRTSCTS`) daemon.
- **`decon_f` / `13a10000.sysmmu` IOMMU Panic:** Calling `FBIOPAN_DISPLAY` on `/dev/fb0` after `hwcomposer` runs `S3CFB_WIN_CONFIG` (shrinking `smem_len` from `29,491,200` to `14,757,888`) causes a kernel panic. Mitigated only by `pardus-splash.py` guards, not a kernel fix.
- **`fimc-is2` `VIDIOC_ENUMINPUT` Infinite Loop:** Blocks V4L2 camera probing without a kernel driver patch; mitigated by `99-exynos8890-fimc-lock.rules` (`0600`).
- **No `hwcomposer` Gamma Control & `wlr-randr` Scale Reset:** `phoc` `hwcomposer` backend rejects `zwlr_gamma_control_manager_v1` (requiring a GTK layer-shell night-light tint overlay), and `wlr-randr --on` resets display scale to `1.0`.
- **Kernel 3.18 `overlayfs` `EINVAL` & `usb_notify` 12s Delay:** Requires `tmpfs` + bind-mount workarounds in `mount-android.sh` and a `>=13s` uptime wait in `/usr/bin/usb-tethering`.
- **Audio HIDL Offset (`+0x0d0`):** Requires pinning `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` instead of `pulseaudio 16.1` / `droid-modern`.
- **Shared `/dev/sda5` (`BOOT`) & Empty `rootfs/boot/`:** Pardus Mobile (`/dev/mmcblk0p3`) shares `/dev/sda5` with Ubuntu Touch (`/dev/sda18`), and the host sysroot has no standalone ARM64 `virt` kernel/initrd in `rootfs/boot/` for live QEMU booting.

---

## 7. Recommended Changes (Mapped to Phases 2–10)

- **Phase 2 (Lock Screen Security):** Add `pardus-pure-core::auth` with `SecretBuffer` (volatile zeroization on clear/drop), `AuthBackend` + `LinuxPamBackend` via `libc::dlopen("libpam.so.0")` (no `libpam0g-dev` build dependency), `LockController` bounded cooldown state machine, `lock.rs` `gtk::Stack` (`"clock"` / `"auth"`) with `KeyboardMode::Exclusive` and no unauthenticated swipe bypass, `delete-event`/`unmap` guards in `main.rs`, and full unit/integration tests (`crates/pardus-pure-core/tests/lock_security.rs`).
- **Phase 3 (SSH & Docs Consistency):** Clearly separate build-time hardened SSH defaults (`build-pardus-mobile-rootfs.sh`), sysroot/live `sshd -T` observations, and GTK3 (`pardus-pure-shell`, `pardus-splash.py`) vs. GTK4 (`pardus-pure-{settings,files,calc}`) in repo documentation without making risky live SSH edits.
- **Phase 4 & 5 (Device Profiles & Rootfs Integration):** Add `devices/common/` schema + Python stdlib/`PyYAML` validator + manifest renderer, `devices/samsung/herolte/`, and `devices/qemu/arm64-virt/`; integrate profile validation, non-dry-run virtual guard, `DRY_RUN=1`, and Rust binary installation (replacing the dead `shell/pardus-mobile-shell.py` check) into `scripts/build-pardus-mobile-rootfs.sh` and `.github/workflows/ci.yml`.
- **Phase 6 (Real S7 Measurements):** Add `scripts/s7-probe-readonly.sh` (using `/proc/<PID>/smaps` fallback on 3.18), `scripts/s7-collect-trials.sh` (gated by `--approve-reboot` + `CONFIRM_REBOOT=YES`), `scripts/summarize-trials.py`, and `results/{measurement_methodology.md,boot_trials.csv,shell_resource_trials.csv}` populated with genuine read-only shell measurements (while keeping `boot_trials.csv` header-only until explicit reboot approval).
- **Phases 7–10 (Verification, Docs, TÜBİTAK 2204-A & Final Review):** Update `README.md` & `docs/*.md`, prepare blind-review-compliant `RESEARCH/*.md` (no cover page, mandatory AI declaration, verified 2026–2027 rules), and record full post-change verification and the 11 Phase-10 review answers in `TESTING/TEST_REPORT.md` and `FINAL/*.md`.

---

## 8. Files & Targets Requiring Special Care

- **Absolute Hardware/Storage Guardrails:**
  - `c:\Users\Admin\Desktop\ios16s7\backups\` (NEVER modify, overwrite, or delete).
  - `/dev/sda6` (`RECOVERY`), `/dev/sda14`, `/dev/sda18` (Ubuntu Touch), `EFS`, `CPEFS`, `PARAM` (NEVER write).
  - `/dev/sda5` (`BOOT`) and `PARAM` flashing, or device reboot/poweroff (NEVER execute without explicit user approval in the current turn).
- **Boot-Critical & Container Scripts (`scripts/build-pardus-mobile-rootfs.sh`):**
  - Embedded `/usr/sbin/mount-android.sh` (lines 982–1188), `/usr/bin/usb-tethering` (lines 877–978), `pardus-boot-splash.service` (lines 541–557), `pardus-mobile.service` (lines 619–654), `99-exynos8890-fimc-lock.rules` (lines 858–862), `70-exynos8890.rules` (lines 689–856), and `/var/lib/lxc/android/{config,mount.sh,pre-start.sh}` (lines 1209–1253). Any syntax or mount-logic regression breaks `herolte` boot or USB RNDIS recovery access.
- **Test Contracts That Must Be Preserved:**
  - `crates/pardus-pure-core/tests/redesign_acceptance.rs`: forbids `"Kilidi Aç"`, `"border_width"`, and non-approved `"-symbolic"` strings in non-comment code of `pardus-pure-shell/src/{main,home,drawer,recents,lock,nav}.rs`, and enforces `>= 48px` min-height on interactive CSS classes.
  - `crates/pardus-pure-core/tests/gate2_regressions.rs`: requires `let lock_cb:` before `let shade_ui` in `main.rs`, hiding `nav_win` on lock, `Layer::Top` in `on_home`, and `Layer::Bottom` in `shade.rs` `btn_settings`.
- **Untracked Disk State:** `shell/__pycache__/` must not be deleted or overwritten by Git operations.
