# Samsung Galaxy S7 (`herolte`) Bluetooth Validation & Test Results

**Date:** 2026-12-25  
**Repository Baseline:** `bf5dd68` + sprint changes in working tree  
**Host Environment:** Windows 11 + WSL2 Ubuntu (`Linux 6.18.58.1-microsoft-standard-WSL2 x86_64`, Python `3.14.4`, ShellCheck `0.11.0`, Rust `rustc 1.100.1` / `cargo 1.100.1`)  
**Physical Device Status:** **NOT DEPLOYED / NOT TESTED ON LIVE GALAXY S7 HARDWARE** (all live-device checks in this sprint were strictly read-only diagnostics prior to code changes; no files were pushed to `10.15.19.82` and no reboot was performed).

---

## 1. Summary by Verification Category

| Category | Executed? | Result | Scope & Honesty Boundary |
|---|---|---|---|
| **A. Static Checks** | **Yes** | **Partial / Explained** | `py_compile`, `validate-device-profile.py --all`, `DRY_RUN=1` (`samsung/herolte`), `cargo fmt --all -- --check`, `shellcheck`/`bash -n` on build scripts all exited `0`. `systemd-analyze verify` exited `1` only due to DrvFs host permission bits and `/usr/local/bin/herolte-bt-attach` existing in `$ROOTFS` rather than WSL2 host `/`. Pre-existing untouched `scripts/s7-*.sh` failed `shellcheck`/`bash -n` due to CRLF line endings. |
| **B. Automated Mocked / Unit Tests** | **Yes** | **PASS (`10/10` Python + `28/28` Rust)** | `test_herolte_bt_attach.py` mocks `os`/`fcntl`/`termios`/`select`/`socket`/`signal`/sysfs on `x86_64` (no real `/dev/ttySAC1` or BCM4359); `cargo test --workspace --offline` confirms zero regressions across all 5 Rust crates. |
| **C. Virtual Tests (`qemu/arm64-virt`)** | **Dry-run only** | **PASS (`DRY_RUN=1`)** | Verified `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt` exits `0` cleanly without touching `herolte` Bluetooth steps; live QEMU VM boot not executed (host `rootfs/boot/` empty). |
| **D. Physical Galaxy S7 Hardware Tests** | **NO (Not Executed)** | **Pending Approved Deploy & Reboot** | Neither `herolte-bt-attach.py` nor `herolte-bluetooth.service` has been deployed to `/dev/mmcblk0p3` on `root@10.15.19.82`; physical BCM4359 CTS timing, `hci0` attach, and 10-trial cold-boot resolution remain **unverified on real hardware**. |

---

## 2. Detailed Command Results

### 2.1 Automated Mocked & Unit Tests

1. **Bluetooth Helper Unit & Regression Suite (`devices/samsung/herolte/services/test_herolte_bt_attach.py`):**
   - **Command:**
     ```bash
     python3 -B -m unittest discover -s devices/samsung/herolte/services -v
     ```
   - **Exit Code:** `0` (`10` tests passed in `0.027s`)
   - **Real Output:**
     ```text
     test_01_crtscts_off_then_two_consecutive_cts_then_crtscts_on ... ok
     test_02_cts_timeout_fails_honestly_without_sd_notify ... ok
     test_03_safe_close_tty_on_hci_timeout_and_pre_attach_sigterm ... ok
     test_04_safe_close_tty_edge_cases ... ok
     test_05_nonblocking_write_all_and_read_evt ... ok
     test_06_hcd_bounds_validation ... ok
     test_07_initial_hci_reset_single_retry_recovery_and_second_timeout_fail ... ok
     test_08_full_3mbps_bdaddr_attach_and_sd_notify ... ok
     test_09_read_bdaddr_bytes_and_missing_bdaddr_fallback ... ok
     test_10_systemd_unit_rootfs_and_no_forbidden_workarounds ... ok

     ----------------------------------------------------------------------
     Ran 10 tests in 0.027s

     OK
     ```

2. **Rust Workspace Regression Suite (WSL2 `root` with `/root/.cargo/bin`):**
   - **Command:**
     ```bash
     cargo test --workspace --offline
     ```
   - **Exit Code:** `0` (`28 passed; 0 failed` across all test targets)
   - **Real Output Summary:**
     - `pardus-pure-calc` unit tests: `1 passed; 0 failed`
     - `pardus-pure-core` unit tests (`src/lib.rs`): `8 passed; 0 failed`
     - `pardus-pure-core` `tests/gate2_regressions.rs`: `7 passed; 0 failed`
     - `pardus-pure-core` `tests/lock_security.rs`: `8 passed; 0 failed`
     - `pardus-pure-core` `tests/redesign_acceptance.rs`: `4 passed; 0 failed`
     - `pardus-pure-files`, `pardus-pure-settings`, `pardus-pure-shell`, `Doc-tests pardus_pure_core`: `0 passed; 0 failed`

---

### 2.2 Static Checks

3. **Python Bytecode Compile (`-B` hygiene):**
   - **Command:**
     ```bash
     find scripts devices -name '*.py' -print0 | xargs -0 python3 -B -m py_compile
     ```
   - **Exit Code:** `0` *(no output)*

4. **Systemd Unit Verification:**
   - **Command:**
     ```bash
     systemd-analyze verify devices/samsung/herolte/services/herolte-bluetooth.service
     ```
   - **Exit Code:** `1`
   - **Real Output:**
     ```text
     Configuration file /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/samsung/herolte/services/herolte-bluetooth.service is marked executable. Please remove executable permission bits. Proceeding anyway.
     Configuration file /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/samsung/herolte/services/herolte-bluetooth.service is marked world-writable. Please remove world writability permission bits. Proceeding anyway.
     herolte-bluetooth.service: Command /usr/local/bin/herolte-bt-attach is not executable: No such file or directory
     ```
   - **Diagnosis of Non-Zero Exit:** Zero `[Unit]`/`[Service]`/`[Install]` directive errors. Exit `1` is caused solely by (a) WSL2 `/mnt/c` DrvFs exposing Windows files as `0777` (during rootfs build `install -m 0644` sets `0644` and `install -m 0755` sets `0755`) and (b) `/usr/local/bin/herolte-bt-attach` residing inside target `$ROOTFS` rather than the WSL2 build host's `/usr/local/bin/`.

5. **ShellCheck & `bash -n` Syntax Validation:**
   - **Commands & Exit Codes (per script):**
     | Script | `shellcheck -S warning` Exit | `bash -n` Exit | Notes |
     |---|---:|---:|---|
     | `scripts/build-pardus-mobile-rootfs.sh` *(modified)* | **`0`** | **`0`** | Clean pass with zero warnings/errors. |
     | `scripts/build-rust-arm64.sh` *(untouched)* | **`0`** | **`0`** | Clean pass. |
     | `scripts/s7-collect-trials.sh` *(untouched, pre-existing)* | **`1`** | **`2`** | Fails due to pre-existing CRLF line terminators (`SC1017`/`SC1044`/`SC1072`; `bash -n` error at line 24: `syntax error near unexpected token $'{\r'`). |
     | `scripts/s7-probe-readonly.sh` *(untouched, pre-existing)* | **`1`** | **`2`** | Fails due to pre-existing CRLF line terminators (`SC1017`/`SC1044`/`SC1072`; `bash -n` error at line 20: `syntax error near unexpected token $'{\r'`). |
   - **Note:** Because `scripts/s7-*.sh` were outside owned files in this sprint, they were left untouched; if executed from Windows/WSL2 before normalizing line endings, pipe via `tr -d '\r' | bash -s` (or fix line endings in the next sprint).

6. **Device Profile Schema Validation:**
   - **Command:**
     ```bash
     python3 -B devices/common/scripts/validate-device-profile.py --all
     ```
   - **Exit Code:** `0`
   - **Real Output:**
     ```text
     [OK] /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/qemu/arm64-virt/device.yaml
     [OK] /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/samsung/herolte/device.yaml
     ```

7. **Rootfs `DRY_RUN=1` (`samsung/herolte`):**
   - **Command:**
     ```bash
     DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh
     ```
   - **Exit Code:** `0`
   - **Key Output:**
     ```text
     Verified herolte Bluetooth service files: /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/samsung/herolte/services/herolte-bt-attach.py, /mnt/c/Users/Admin/Desktop/ios16s7/OpenSource/pardus-mobile-herolte/devices/samsung/herolte/services/herolte-bluetooth.service
     === DRY_RUN COMPLETE: samsung/herolte ===
     ```

8. **Rust Formatting Check:**
   - **Command:**
     ```bash
     cargo fmt --all -- --check
     ```
   - **Exit Code:** `0` *(no output)*

9. **`git diff` & `git status` Review:**
   - Confirmed only `scripts/build-pardus-mobile-rootfs.sh` (`2 files changed, 26 insertions(+), 181 deletions(-)` across code files), `devices/samsung/herolte/services/services-manifest.yaml`, and the new service/test/report/doc files are modified/untracked. Zero touches to `backups/`, Rust crates, or `s7-*.sh`.

---

### 2.3 Virtual Target Checks (`qemu/arm64-virt`)

10. **Rootfs `DRY_RUN=1` (`qemu/arm64-virt`):**
    - **Command:**
      ```bash
      DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh
      ```
    - **Exit Code:** `0` (`=== DRY_RUN COMPLETE: qemu/arm64-virt ===`; confirms `herolte` Bluetooth installation logic is cleanly skipped for non-`herolte` profiles).
    - **Live QEMU Boot:** **Not executed** (host `/home/gemini/pardus23-mobile-build/rootfs/boot/` contains no `virt` kernel/initrd/disk image).

---

## 3. Physical Galaxy S7 Hardware Tests (Executed 2026-12-25, User-Approved)

With explicit user approval, `herolte-bt-attach.py` and `herolte-bluetooth.service` were deployed to `root@10.15.19.82` (backups saved under `/var/backups/pardus-bt-prev/` on device; no reboot performed):

1. **`CRTSCTS` / `TIOCM_CTS` Driver Behavior Verified:**
   - Live probe confirmed Exynos `samsung.c` reports `TIOCMGET=0x0146` (`CTS=False`) whenever `CRTSCTS` is off, and `TIOCMGET=0x0166` (`CTS=True`) when `CRTSCTS` is on and `rfkill0/state == 1`.
   - After updating `herolte-bt-attach.py` to enable `CRTSCTS` before `wait_for_cts()`, live service execution logged: `TIOCM_CTS stabilized in 41.3 ms`.
2. **Bounded Restart & Clean Failure Verified (`StartLimitBurst=3`):**
   - `herolte-bluetooth.service` no longer loops indefinitely in `activating (start)` or hangs `20s` in `tty_wait_until_sent`; after 3 bounded attempts (`17:19:00`–`17:19:13` device clock), systemd transitioned cleanly to `failed` (`Start request repeated too quickly`).
3. **`HCI_Reset (0x0C03)` Hardware Failure Observed (`rx:0`):**
   - Despite `TIOCM_CTS` stabilizing (`0x0166`) and `irq 464` transmitting `01 03 0C 00` (`/proc/bluetooth/uart/log`, `s3c2410_serial tx:16 rx:0`), BCM4359 returned zero bytes (`HCI event timeout, partial=`) at `115200`, `921600`, and `3000000` baud.
   - `hci0` was **not** registered (`hciconfig -a` empty). Cold-boot `n >= 10` trials were not re-run.
   - **Honest Status:** Restart storm and `tty_port_close` hang are **Fixed & Verified** on S7; BCM4359 `HCI_Reset` RX silence remains **Unresolved / Failing** on live S7 hardware.

---

## 4. 6-Point Manual Verification Procedure for Galaxy S7 (Post-Approval)

Run only after obtaining explicit user approval to deploy to `root@10.15.19.82` (backing up `/usr/local/bin/herolte-bt-attach` and `/etc/systemd/system/herolte-bluetooth.service` first):

1. **Bluetooth Service Startup:**
   After deploying files and running `systemctl daemon-reload && systemctl restart herolte-bluetooth.service`:
   - `systemctl status herolte-bluetooth.service --no-pager` -> verify `Active: active (running)` (not `activating`), `SubState=running`, `NRestarts=0`.
   - `journalctl -u herolte-bluetooth.service -b --no-pager` -> verify `TIOCM_CTS stabilized in ... ms`, `305` firmware commands downloaded, `3000000` baud switch, `N_HCI` attach, and `Sent sd_notify READY=1`.

2. **HCI Device Registration:**
   - `ls -la /sys/class/bluetooth/` and `hciconfig -a` -> verify `hci0` exists (`UP RUNNING`) with MAC matching `/android/efs/bluetooth/bt_addr`.
   - `grep 464 /proc/interrupts` and `grep '^1:' /proc/tty/driver/s3c2410_serial` -> verify non-zero UART interrupt and `tx`/`rx` byte counters.

3. **Bluetooth Adapter Availability:**
   - `rfkill list` -> `bcm4359 Bluetooth`: `Soft blocked: no`, `Hard blocked: no`.
   - `bluetoothctl show` -> verify controller is listed and `Powered: yes` (or toggles cleanly with `bluetoothctl power on`).

4. **BlueZ Readiness & UI Integration:**
   - `systemctl status bluetooth.service --no-pager` -> verify `active (running)` started *after* `herolte-bluetooth.service` with `hci0` bound.
   - Open `pardus-pure-shell` quick settings and `pardus-pure-settings` -> verify the Bluetooth toggle reflects controller state.

5. **Bluetooth Scanning:**
   - `timeout 12 bluetoothctl --timeout 10 scan on` -> verify active LE/BR/EDR discovery returns nearby devices with zero `No default controller available` or HCI command timeouts.

6. **Repeated Cold-Boot Behavior (`n = 10`, ONLY With Explicit Reboot Approval):**
   - Normalize CRLF in `scripts/s7-collect-trials.sh` (or strip `\r` when invoking from WSL2) and run with explicit approval:
     ```bash
     CONFIRM_REBOOT=YES bash -c "tr -d '\r' < scripts/s7-collect-trials.sh | bash -s -- --approve-reboot --trials 10"
     ```
   - Verify `herolte-bluetooth=active` in `10/10` trials (`anomalies=none`), `failed_units=0`, and elimination of the bimodal `27.36–28.13s` timeout tail.


---

## 5. Controlled UART Loopback & Wi-Fi/BT Combo-Chip A/B/C/D Isolation (`2026-12-27`, `root@10.15.19.82`)

- **Device:** Samsung Galaxy S7 (`SM-G930F` / `herolte`, Exynos 8890, Linux `3.18.140-g71309f857e27-dirty`).
- **Pre-Experiment State:** `wlan0_up=1`, `rfkill0=1` (`bcm4359 Bluetooth`), `rfkill1=1` (`phy0`), `rfkill2=1` (`brcmfmac-wifi`). Restored via `trap EXIT` after Stage D.
- **Internal UART1 Loopback & Pinmux Check:**
  - `echo 0 > /sys/class/tty/ttySAC1/device/uart_dbg` -> `TX 01030c00` returned **`LOOPBACK_RX: 01030c00`** (restored to `2` Normal mode).
  - `/sys/kernel/debug/pinctrl/14cc0000.pinctrl/pinmux-pins`: `gpe0-0..3` -> `14c20000.uart` (`uart1-default`).
  - `uart_dbg=1` kernel trace: `Clock rate : 132000000`, `8bits`, `1 stop bit`, `115200 baud`, `error_cnt = 000 000 000 000`.
  - Note: Internal loopback verifies the SoC UART1 internal TX/RX path only; it does **not** prove external PCB trace continuity or BCM4359 internal responsiveness.

| Stage | Wi-Fi / `rfkill` State | `TIOCMGET` / `CTS` | `HCI_Reset` TX / RX | `IRQ 614` (`bt_host_wake`) | GPIOs (`hostwake` / `btwake` / `bten`) | `error_cnt` |
|---|---|---|---|---:|---|---|
| **A (Baseline Wi-Fi ON)** | `wlan0 UP`, `rf1=1, rf2=1` | `0x0166` / `True` | `01030c00` / `''` | `1` | `in lo` / `out hi` / `out hi` | `000 000 000 000` |
| **B (`wlan0 down`)** | `wlan0 DOWN`, `rf1=1, rf2=1` | `0x0166` / `True` | `01030c00` / `''` | `1` | `in lo` / `out hi` / `out hi` | `000 000 000 000` |
| **C (Wi-Fi `rfkill=0`)** | `wlan0 DOWN`, `rf1=0, rf2=0` | `0x0166` / `True` | `01030c00` / `''` | `1` | `in lo` / `out hi` / `out hi` | `000 000 000 000` |
| **D (Wi-Fi Restored)** | `wlan0 UP (DORMANT)`, `rf1=1, rf2=1` | `0x0166` / `True` | `01030c00` / `''` | `1` | `in lo` / `out hi` / `out hi` | `000 000 000 000` |

- **Interpretation & Remaining Unknowns:**
  - Administratively disabling `wlan0` (Stage B) and soft-blocking Wi-Fi via `rfkill1`/`rfkill2` (Stage C) produced **no change** in `HCI_Reset` RX (`''` across all 4 stages) or `IRQ 614` (`1` unchanged).
  - Active Wi-Fi interface/rfkill state alone is therefore **not** the trigger of `HCI_Reset RX:0` (though driver-level `dhdpcie` module unload was intentionally not performed in this single-variable experiment).
  - BCM4359 is **not** concluded to be permanently defective (the same chip registered `hci0` on `2026-12-22` and `2026-12-25` Trial 2).
  - **Next Smallest Experiment:** Inspect kernel `bcm4359.c` `rfkill` / `bten_gpio` power-on sequence and compare `/proc/bluetooth/uart/log` raw frames during a cold boot versus warm `rfkill` toggle.

---

## 6. Root-Cause Resolution (`CRTSCTS=False` ROM Handshake) & `3/3` Live S7 Cold-Boot + Radio Discovery Verification (`2026-12-27`, `64defc5`)

- **Root Cause Proven via `/proc/bluetooth/uart/log` + `samsung.c` (L1181–1189):**
  - Enabling `CRTSCTS` (`S3C2410_UMCOM_AFC`) before BCM4359 finished ROM init physically stalled Exynos UART1 TX (`01 03 0C 00` never transmitted until `safe_close_tty` cleared `CRTSCTS`).
  - Commit `64defc5` (`bluetooth: keep CRTSCTS disabled during ROM handshake`) keeps `CRTSCTS=False` throughout the `115200` baud ROM handshake, firmware download, BDADDR programming, and `0xFC18` baud switch command, enabling `CRTSCTS=True` + `wait_for_cts()` only at the `3,000,000` baud transition, and restoring `orig_termios` on every exit path.
- **Controlled Warm-State Elimination (Before Cold Boot):**
  - Deployed `herolte-bt-attach.py` via binary `scp` (`SHA-256: ff8fd1e3052e7b4e613e21818c540e777f07cd42439ea5f3ac3159950ca16285`, backup preserved).
  - Warm-state tests confirmed `CRTSCTS=False` fixed TX (`[TX] 01 03 0C 00` transmitted immediately), while ruling out `bt_wake` wake-up latency (`Alt 3 / H1b`: `bt_wake=1` held `401.2 ms` continuously -> `RX=""`) and `UART open` before `rfkill 0->1` (`Alt 1 / H3`: `RX=""`) as sole explanations of warm-toggle silence.
- **Live S7 Cold-Boot Repeatability (`3/3` PASS, `0` HCI Errors):**

| Metric | Cold Boot #1 | Cold Boot #2 | Cold Boot #3 |
|---|---|---|---|
| `herolte-bluetooth.service` | `active` (`17.124s`) | `active` (`15.602s`) | `active` (`17.578s`) |
| `bluetooth.service` (BlueZ 5.66) | `active` (`A2DP Sink/Source`) | `active` (`15.968s`, `A2DP Sink/Source`) | `active` (`18.080s`, `A2DP Sink/Source`) |
| 1st `HCI_Reset` -> Retry -> `[RX]` | `9.028s` TO -> `11.030s` -> `2.35 ms` | `7.671s` TO -> `9.673s` -> `2.35 ms` | `9.637s` TO -> `11.640s` -> `2.34 ms` |
| Firmware (`bcm4359C0_semco.hcd`) | `305/305` | `305/305` | `305/305` |
| BDADDR (`/android/efs/bluetooth/bt_addr`) | Programmed | Programmed | Programmed |
| 3 Mbps `CRTSCTS` + `TIOCM_CTS` | `20.3 ms` | `20.3 ms` | `20.3 ms` |
| `hci0` & TX/RX Error Counters | `UP RUNNING`, `58/58`, `0` err | `UP RUNNING`, `58/58`, `0` err | `UP RUNNING`, `58/58`, `0` err |
| `bluetoothctl show` | `Powered: yes` | `Powered: yes` | `Powered: yes` |

- **Live Over-the-Air Radio Discovery (`bluetoothctl --timeout 20 scan on`, after Cold Boot #1):**
  - **PASS:** Discovered **2** nearby physical Bluetooth devices with advertised service UUIDs (`0000110a`, `0000110c`, `0000110e`, `00001200`, etc.; MACs and names redacted).
  - `hciconfig hci0` counters increased cleanly from `RX 1121 B / 61 events` -> `RX 2008 B / 76 events` (`+887 B`, `+15` events, **`0` errors**) and `TX 3826 B / 61 cmds` -> `TX 3901 B / 70 cmds` (`+75 B`, `+9` cmds, **`0` errors**).
- **Remaining Known Limitations (Honest Scope):**
  - On all 3 cold boots, the 1st `HCI_Reset` (`~103 ms` after `Power On`) timed out and the built-in single retry (`+2.0 s`) succeeded in `2.34–2.35 ms`; why the 1st command times out immediately after `Power On` is documented as known behavior rather than resolved.
  - Warm `rfkill` recovery after a stopped/failed attach still returns `RX=""` (distinct from cold-boot `3/3` bring-up).
  - BlueZ registers `A2DPSink/sbc` and `A2DPSource/sbc` endpoints, but actual Bluetooth audio pairing and live A2DP/HFP playback have **not** yet been tested.
  - `3/3` cold-boot repeatability applies to this physical Galaxy S7 (`herolte`) unit and current configuration; it does not claim universal coverage across all devices or conditions.
