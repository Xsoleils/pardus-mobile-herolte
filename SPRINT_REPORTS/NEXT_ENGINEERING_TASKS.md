# Next Engineering Tasks (Prioritized Top 3)

**Date:** 2026-12-25  
**Basis:** Grounded strictly in verified repository findings from `SPRINT_REPORTS/BLUETOOTH_ROOT_CAUSE.md`, `SPRINT_REPORTS/BLUETOOTH_TEST_RESULTS.md`, `crates/pardus-pure-core/src/system.rs`, `docs/DURUM.md`, and `RESEARCH/LIMITATIONS.md`.

---

## Priority 1: Live S7 Deployment & 10-Trial Cold-Boot Verification of Bluetooth Fix + `s7-*.sh` Line-Ending Hygiene

- **Why It Matters Most:**
  The `CRTSCTS` / `uport->hw_stopped` latch and `os.close(fd)` hang diagnosed in `BLUETOOTH_ROOT_CAUSE.md` caused **9 / 10 cold boots** (`results/boot_trials.csv`) to stall `graphical.target` by ~13–14s (`27.356–28.125s` vs `14.762s`) and loop `herolte-bluetooth.service` 9,959 times. While the fix is implemented and verified with 10 mocked unit tests, **it has not yet run on physical BCM4359 hardware**. Additionally, static validation revealed that pre-existing `scripts/s7-collect-trials.sh` and `scripts/s7-probe-readonly.sh` fail `shellcheck` (`exit 1`) and `bash -n` (`exit 2`) under WSL2/Linux because they contain CRLF line endings (and the repo has no `.gitattributes`).
- **Concrete Scope:**
  1. Normalize `scripts/s7-collect-trials.sh` and `scripts/s7-probe-readonly.sh` to LF and add a `.gitattributes` rule (`*.sh text eol=lf`, `*.py text eol=lf`, `*.service text eol=lf`) so `shellcheck -S warning scripts/*.sh` and `bash -n scripts/*.sh` pass cleanly on all scripts regardless of Windows `core.autocrlf=true`.
  2. With explicit user approval, back up existing `/usr/local/bin/herolte-bt-attach` and `/etc/systemd/system/herolte-bluetooth.service` on `root@10.15.19.82`, deploy the fixed files, and execute the 6-point verification procedure including `n = 10` reboot trials (`results/boot_trials.csv`).
  3. Update `docs/DURUM.md`, `docs/DEVICE_SUPPORT.md`, and `device.yaml` (`bluetooth`) based on actual measured cold-boot outcomes (only promoting to `supported` if `10/10` trials and A2DP/scan pass).

---

## Priority 2: Replace Synchronous `nmcli`/`bluetoothctl` Subprocess Polling & Fix Exynos SoC Thermal Zone Read in `crates/pardus-pure-core/src/system.rs`

- **Why It Matters:**
  Live telemetry in `results/shell_resource_trials.csv` (`n = 15` idle samples) recorded `pardus-pure-shell` averaging `1.40%` CPU (median `0.80%`), higher than the historical `Gio.DBusProxy` prototype's `~0.0%` idle CPU. Code inspection confirms two concrete defects in `crates/pardus-pure-core/src/system.rs`:
  1. `pardus-pure-shell/src/main.rs:385` runs `glib::timeout_add_seconds_local(5, ...)` on the **GTK main loop**, calling `collect_status()` (`system.rs:108–125`), which synchronously spawns `Command::new("nmcli")` (`read_wifi_ssid()`, lines 70–87) and `Command::new("bluetoothctl")` (`read_bt_powered()`, lines 100–106) every 5 seconds. `crates/pardus-pure-shell/src/shade.rs:76–77, 347, 353` also runs synchronous `read_wifi_enabled()` and `read_bt_powered()` on the UI thread.
  2. `read_soc_temp_c()` (`system.rs:62–68`) is hardcoded to `/sys/class/thermal/thermal_zone0/temp`, which on Galaxy S7 `3.18.140` is **`max77854-fuelgauge`** (`~31.2 °C`) rather than the Exynos 8890 SoC thermal zones **`thermal_zone1..5`** (`type` = `therm_zone0..4`, measured `39.0–48.0 °C` in `results/shell_resource_trials.csv`).
- **Concrete Scope:**
  1. Replace `nmcli`/`bluetoothctl` subprocess polling with non-blocking D-Bus state queries/signals (`org.freedesktop.NetworkManager` and `org.bluez.Adapter1` via `zbus` or `gio::DBusProxy`) or cached background updates off the GTK main thread.
  2. Update `read_soc_temp_c()` to scan `/sys/class/thermal/thermal_zone*/type` for `therm_zone*` (falling back to `thermal_zone0` on non-Exynos targets such as `qemu/arm64-virt` or test hosts) and report the maximum SoC zone temperature, matching `scripts/s7-probe-readonly.sh`.
  3. Add unit tests for thermal zone parsing/selection in `system.rs` and re-measure `n = 15` idle shell CPU% on live S7 after approved deployment.

---

## Priority 3: Complete Live Deployment & Verification of M2 PAM Lock Screen (`pardus-pure-shell`) and `bluetooth.service` Adapter Coupling

- **Why It Matters:**
  Multiple verified gaps currently exist between the repository codebase and the running Galaxy S7 image (`docs/DURUM.md` §5, `docs/SECURITY.md` §1.3 & §2, `RESEARCH/LIMITATIONS.md` §4):
  1. **M2 PAM Lock Screen Not Deployed on Live S7:** `crates/pardus-pure-core/src/auth.rs` + `crates/pardus-pure-shell/src/lock.rs` (`8/8` `lock_security` tests passing, cross-compiled `922,576 B` `aarch64` binary) fix the unauthenticated swipe-to-unlock vulnerability, **but live S7 still runs the pre-M2 `2026-12-23` binary (`857,040 B`)**.
  2. **SSH Config Drift:** `scripts/build-pardus-mobile-rootfs.sh` writes `PermitRootLogin prohibit-password` + `PasswordAuthentication no` (`99-pardus-mobile.conf`), whereas live `sshd -T` reports `permitrootlogin yes` + `passwordauthentication yes`.
  3. **`bluetooth.service` False-Positive Readiness:** `bluetooth.service` checks `ConditionPathIsDirectory=/sys/class/bluetooth`, which is always true in sysfs even when zero `hci*` adapters exist, so `bluetoothd` runs `active (running)` with no controller if `herolte-bluetooth.service` enters `failed` (`StartLimitBurst=3`).
- **Concrete Scope:**
  1. With explicit user approval, deploy the M2 `pardus-pure-*` `aarch64` binaries (`scripts/build-rust-arm64.sh`) to `/usr/bin/` on `root@10.15.19.82` and verify real PAM unlock, rate-limiting (`0/5/15/30s`), and `/home/pardus/.ssh/authorized_keys` before any optional SSH hardening sync.
  2. Add a targeted drop-in `/etc/systemd/system/bluetooth.service.d/10-herolte-requires-attach.conf` (`Requires=herolte-bluetooth.service` or `BindsTo=herolte-bluetooth.service`) in `scripts/build-pardus-mobile-rootfs.sh` after Priority 1 confirms `herolte-bluetooth.service` stays `active (running)` across 10 boots, so `bluetooth.service` honestly tracks HCI attachment rather than running controller-less.
