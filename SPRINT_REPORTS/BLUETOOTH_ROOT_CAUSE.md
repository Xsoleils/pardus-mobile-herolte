# Samsung Galaxy S7 (`herolte`) Bluetooth Boot Readiness Root-Cause Analysis

**Date:** 2026-12-25  
**Repository Baseline:** `bf5dd68` (`main`, synced with `research/2204a-readiness`)  
**Target Hardware:** Samsung Galaxy S7 (`SM-G930F` / `herolte`, Exynos 8890, `arm64`, Halium 11, Linux `3.18.140-g71309f857e27-dirty`, Pardus GNU/Linux 23 `yirmiuc` Mobile)  
**Scope Note:** Diagnosis verified against repository sources, `refs/universal8890` kernel/device-tree sources, `results/boot_trials.csv`, and strictly read-only live probes on `root@10.15.19.82`.

---

## 1. Observed Problem

1. **Bimodal Cold-Boot Delay & Service Anomaly (`results/boot_trials.csv`):**
   Across `n = 10` controlled reboot trials (`2026-12-25T15:21:35Z`–`15:31:06Z` via `scripts/s7-collect-trials.sh --approve-reboot --trials 10`), boot times split into two distinct modes:
   - **Trials 1 and 3–10 (9 / 10 boots):** `total_s` ranged from `27.356s` to `28.125s` (`graphical_target_s = 24.245s–25.031s`), `failed_units = 0`, and `anomalies = herolte-bluetooth=activating` at post-boot sampling (`SETTLE_S=5` seconds after `graphical.target`).
   - **Trial 2 (1 / 10 boots):** `total_s = 14.762s` (`kernel_s = 2.737s`, `userspace_s = 12.024s`, `graphical_target_s = 11.337s`), `failed_units = 0`, `anomalies = none`.

2. **Live Device Infinite Retry Loop (`root@10.15.19.82`):**
   Read-only inspection of the live Galaxy S7 confirmed that `herolte-bluetooth.service` was stuck in `Active: activating (start)` with `NRestarts=261+` on the current boot (observed rising past `264+`) and **`9,959` consecutive `Failed with result 'timeout'` entries** in the persistent journal, while `journalctl -u herolte-bluetooth.service` contained **zero stdout/stderr error lines** from Python. Meanwhile, `bluetooth.service` showed `active (running)` with `/sys/class/bluetooth` completely empty (`0` `hci*` adapters).

---

## 2. Actual Source Files Involved

### Repository Files
- `scripts/build-pardus-mobile-rootfs.sh` *(pre-fix lines 366–560, 1157–1380, 1431; post-extraction lines 87–88, 111–116, 237–241, 382–398, 1204–1218, 1268)* — inline `herolte-bt-attach`, `herolte-bluetooth.service`, `bluebinder.service.d/10-herolte-boot.conf`, `mount-android.sh`, `android-mount.service`, and `systemctl enable`.
- `devices/samsung/herolte/device.yaml` *(lines 72–75, 132–152)* — declares `bluetooth: partial`, `bcm4359C0_semco.hcd` / `bcm4359C0_murata.hcd`, and enabled units (`herolte-bluetooth`, `bluetooth`).
- `devices/samsung/herolte/kernel/kernel-requirements.yaml` *(lines 10–21)* — documents `CONFIG_BACKPORT_BT_HCIVHCI` absence (`/dev/vhci` missing).
- `devices/samsung/herolte/services/services-manifest.yaml` — lists `herolte-bluetooth.service`, `bluebinder.service.d/10-herolte-boot.conf`, and `mount-android.sh`.
- `results/boot_trials.csv` *(lines 1–11)* — empirical `n = 10` boot telemetry demonstrating the `9/10` `activating` bimodal split.
- `crates/pardus-pure-core/src/system.rs` *(lines 100–106, 229–234)*, `crates/pardus-pure-shell/src/shade.rs` *(lines 77, 343–357)*, `crates/pardus-pure-settings/src/main.rs` *(lines 109–118)* — shell/settings `bluetoothctl show` and `bluetoothctl power on/off` integration.

### Kernel & Device-Tree Files (`refs/universal8890` + Live `/proc/config.gz`)
- `arch/arm64/boot/dts/exynos8890.dtsi` *(lines 654–666)* — `serial_1: uart@14C20000` (`/dev/ttySAC1`, GIC SPI 432 -> Linux IRQ `464`, 256-byte FIFO).
- `arch/arm64/boot/dts/exynos8890-herolte_common.dtsi` *(lines 317–320, 3026–3034)* — `uart@14C20000` `pinctrl` (`btdefault`/`btsleep`) and `bcm4359_bluetooth` node (`BT_EN`, `BT_WAKE`, `BT_HOST_WAKE` IRQ `614`).
- `drivers/bluetooth/bcm4359.c` *(lines 82–117, 252, 323–365)* — registers `rfkill0` (`name = "bcm4359 Bluetooth"`) and hooks `s3c2410_serial_wake_peer[1] = bcm_bt_lpm_exit_lpm_locked`.
- `drivers/tty/serial/serial_core.c` *(lines 104–108, 193–209, 1324–1345)* — `__uart_start()`, `uart_port_startup()`, `uart_set_termios()`, and compiled-out `#if defined(CONFIG_BT_BCM4359)` guards.
- `drivers/tty/serial/samsung.c` — Exynos UART driver (`S3C2410_UMCOM_AFC` hardware Auto Flow Control, `port.flags = UPF_BOOT_AUTOCONF` without `UPF_HARD_FLOW`, and no `uart_handle_cts_change()` calls).

---

## 3. Complete Traced Bluetooth Startup Sequence

1. **Kernel / RFKILL / UART (`3.18.140`):**
   - `/proc/config.gz` sets `# CONFIG_BT is not set`, `CONFIG_BCM4359=y`, `CONFIG_BACKPORT_BT_HCIUART=y`, `CONFIG_BACKPORT_BT_HCIUART_H4=y`, `CONFIG_BACKPORT_BT_HCIUART_BCM=y`, and `CONFIG_BACKPORT_BT_BCM4359=y` (`# CONFIG_BCM4339 is not set`; **`CONFIG_BT_BCM4359` and `CONFIG_BACKPORT_BT_HCIVHCI` are NOT defined**).
   - Because `/dev/vhci` does not exist, `bluebinder` cannot bridge Android HIDL Bluetooth to BlueZ; UART `/dev/ttySAC1` (`uart@14C20000`, IRQ `464`) with `bcm4359` `rfkill0` is used directly.

2. **Android Partition Mount & `bluebinder` Masking (`android-mount.service`):**
   - `android-mount.service` (`Type=oneshot`, `Before=lxc@android.service multi-user.target`) runs `/usr/sbin/mount-android.sh`, mounting `/android/vendor` (providing `bcm4359C0_semco.hcd` [`59,462 B`, 305 HCI cmds] and `bcm4359C0_murata.hcd` [`59,439 B`, 304 HCI cmds]) and `/android/efs` (providing `/android/efs/bluetooth/bt_addr`), then bind-mounts `/dev/null` over `/android/vendor/etc/init/android.hardware.bluetooth@1.0-service.rc`.
   - `/etc/systemd/system/bluebinder.service.d/10-herolte-boot.conf` enforces `ConditionFileNotEmpty=/android/vendor/etc/init/android.hardware.bluetooth@1.0-service.rc`, so `bluebinder.service` is cleanly skipped (`inactive (dead)`).

3. **`herolte-bluetooth.service` Startup & Target Ordering:**
   - Configured with `After=android-mount.service systemd-rfkill.service`, `Wants=android-mount.service`, `Before=bluetooth.service`, `ConditionPathExists=/dev/ttySAC1`, `Type=notify`, `NotifyAccess=main`, `ExecStart=/usr/local/bin/herolte-bt-attach`, `Restart=on-failure`, `RestartSec=3s`, `TimeoutStartSec=20`, and `WantedBy=bluetooth.target multi-user.target`.
   - Because `DefaultDependencies=yes` (implicit `Before=multi-user.target`), `herolte-bluetooth.service` gates both `bluetooth.service` and `graphical.target`.

4. **`herolte-bt-attach` Initialization Sequence (Original Inline Script):**
   - Located firmware `.hcd`, ran `reset_rfkill()` (`"0\n"` -> `sleep(0.4)` -> `"1\n"` -> `sleep(0.8)`), opened `/dev/ttySAC1` (`O_RDWR | O_NOCTTY | O_NONBLOCK`), called `set_baud(fd, B115200)` (enabling `CRTSCTS`), flushed `TCIOFLUSH`, sent `0x0C03` (`HCI_Reset`), `0xFC2E` (`BCM_Download_Minidriver`), `.hcd` records, `0x0C03`, optional `0xFC01` (`bt_addr`), `0xFC18` (3,000,000 baud), `set_baud(fd, B3000000)`, `0x0C03`, attached `TIOCSETD(N_HCI)` + `HCIUARTSETPROTO(HCI_UART_H4)`, and sent `sd_notify("READY=1\n...")` before sleeping in `signal.pause()`.

5. **`bluetooth.service` & `pardus-pure-core`:**
   - `/lib/systemd/system/bluetooth.service` (`Type=dbus`, `BusName=org.bluez`, `After=... herolte-bluetooth.service`, `ConditionPathIsDirectory=/sys/class/bluetooth`) starts `bluetoothd` once `herolte-bluetooth.service` finishes (or fails/times out).
   - `crates/pardus-pure-core/src/system.rs` (`read_bt_powered()`, `toggle_bluetooth()`) invokes `bluetoothctl show` and `bluetoothctl power on/off`, which require `bluetoothd` to have `hci0` registered.

---

## 4. Verified Root Causes

### 4.1 Primary Root Cause: `CRTSCTS` / `uport->hw_stopped = 1` Permanent Latch in `serial_core.c` + `samsung.c`

1. **BCM4359 `CTS` Assertion Timing Race (`0.8s` sleep vs `~0.9–1.1s` hardware ready):**
   Live 250 ms polling of `/proc/tty/driver/s3c2410_serial` during `rfkill0/state = 1` (`uptime 6468.31 -> 6469.51`) demonstrated that at `+0.7s` after `rfkill0/state = 1` (immediately around the original `0.8s` sleep), UART line `1` still reported `RTS|DTR|DSR|CD` (**`CTS` deasserted**). BCM4359 asserted `CTS` (`RTS|CTS|DTR|DSR|CD`) shortly afterward at **`+0.9–1.1s`**.

2. **Kernel `CONFIG_BT_BCM4359` Guard Mismatch in `drivers/tty/serial/serial_core.c`:**
   The running kernel defines `CONFIG_BCM4359=y` and `CONFIG_BACKPORT_BT_BCM4359=y`, **not** `CONFIG_BT_BCM4359`. As a result, Samsung's BCM4359 CTS workarounds in `serial_core.c` are compiled out:
   - **`uart_set_termios()` (`serial_core.c:1331–1345`):** When `CRTSCTS` transitions `0 -> 1` and `!(get_mctrl() & TIOCM_CTS)`, the `#if defined(CONFIG_BT_BCM4359)` guard is skipped, so `uport->hw_stopped = 1;` (`line 1341`, outside `#endif`) and `stop_tx(uport)` execute unconditionally.
   - **`uart_port_startup()` (`serial_core.c:193–209`):** On subsequent restart attempts, `tty->termios` already retains `CRTSCTS` from the previous open. When `uart_port_startup()` runs while `CTS` is still low (or even when `CTS` is not handled properly in the compiled-out `#if ... #endif` block at `lines 196–204`), the `if` branch becomes empty and skips `else uport->hw_stopped = 0;` (`line 207`), leaving `uport->hw_stopped = 1` latched across opens.

3. **`drivers/tty/serial/samsung.c` Never Clears `uport->hw_stopped`:**
   Exynos UART uses hardware Auto Flow Control (`S3C2410_UMCOM_AFC`), yet `samsung.c` **never sets `UPF_HARD_FLOW`** (`port.flags = UPF_BOOT_AUTOCONF`) and **never calls `uart_handle_cts_change()`**. Therefore, once `uport->hw_stopped` becomes `1`, it **never clears back to `0`**, even milliseconds later when BCM4359 asserts `CTS`!

4. **TX Starvation (`tx:0 rx:0`, `IRQ 464: 0`):**
   When `herolte-bt-attach` sends `HCI_Reset` (`01 03 0c 00`), `serial_core.c:__uart_start()` (`lines 104–108`) invokes `wake_peer` (causing `[BT] set_wake_locked value = 1` and `1.000s` later `value = 0` in `dmesg`), then skips `start_tx()` because `uart_tx_stopped(port)` evaluates true (`hw_stopped == 1`). Live probes confirmed `IRQ 464: 0` and `tx:0 rx:0` across all 264 retries.

5. **Why Trial 2 (`14.762s`) & `2026-12-22` Succeeded:**
   In the rare runs (~10%) where BCM4359 asserted `CTS` *before* `set_baud(..., CRTSCTS)` ran, `TIOCM_CTS` was already `1`, `hw_stopped` remained `0`, all 305 firmware commands completed in ~6.0s (`7.23s -> 14.07s`), and `graphical.target` finished in `11.337s`.

### 4.2 Secondary Root Cause (Diagnostic Masking): `os.close(fd)` Hang in `tty_wait_until_sent`

1. After `read_evt(fd, timeout=2.0)` timed out waiting for the `0x0C03` Command Complete event, the original `herolte-bt-attach` entered `except Exception:` and executed `os.close(fd)` **before** `raise`.
2. Because 4 bytes (`01 03 0c 00`) remained trapped in `state->xmit` with `hw_stopped == 1`, `os.close(fd)` blocked inside `tty_release -> uart_close -> tty_port_close_start -> tty_wait_until_sent` for up to `closing_wait = 3000` (`30s`).
3. Systemd's `TimeoutStartSec=20` killed `herolte-bt-attach` before `os.close(fd)` returned and before `raise` ever wrote `TimeoutError` to `stderr`, explaining the **zero Python error logs across `9,959` timeouts**.

### 4.3 Systemd Amplifiers (Explaining `activating` + `27.36–28.13s` Boot Time + `failed_units=0`)

1. `WantedBy=multi-user.target` stalls `multi-user.target` and `graphical.target` for the full `TimeoutStartSec=20` (`7.09s -> 27.11s`, adding ~13–14s vs Trial 2's `11.337s`).
2. At `t ≈ 27.11s`, systemd kills `herolte-bt-attach` (`timeout`), unblocking `graphical.target` and `bluetooth.service` (which starts cleanly with zero HCI adapters because `/sys/class/bluetooth` exists in sysfs even when empty).
3. `Restart=on-failure` + `RestartSec=3s` (with no `StartLimitBurst`) restarts `herolte-bluetooth.service` at `t ≈ 30.36s`, erasing the transient `failed` state right before `s7-collect-trials.sh` polls `systemctl` (`SETTLE_S=5` after `graphical.target`). Thus `failed_units` reports `0` and `herolte-bluetooth` appears as `activating` in `9/10` trials.

---

## 5. Supporting Evidence (Read-Only Live Probes & Telemetry)

- **Live `/proc/tty/driver/s3c2410_serial` (`250 ms` trace across `rfkill0/state` `0 -> 1`):**
  - `+0.7s`: `1: uart:S3C6400 mmio:0x14C20000 irq:464 tx:0 rx:0 RTS|DTR|DSR|CD` (`TIOCM_CTS` **absent**).
  - `+0.95–1.1s`: `1: uart:S3C6400 mmio:0x14C20000 irq:464 tx:0 rx:0 RTS|CTS|DTR|DSR|CD` (`TIOCM_CTS` **asserted** after `set_baud` had already latched `hw_stopped = 1`).
- **Live `/proc/interrupts`:** `464: 0` (zero `uart@14C20000` interrupts across 264+ restarts).
- **Live `/proc/<pid>/syscall` & `/proc/<pid>/stack` during hung teardown:**
  - `syscall`: `57` (`__NR_close` on `/dev/ttySAC1`).
  - `stack`: `tty_release -> uart_close -> tty_port_close_start -> tty_wait_until_sent` (`closing_wait = 3000`).
- **Live `dmesg`:** `[BT] set_wake_locked value = 1` followed `1.000s` later by `[BT] set_wake_locked value = 0`, confirming `__uart_start()` fired `wake_peer` while `uart_tx_stopped()` blocked `start_tx()`.
- **Live `/proc/config.gz`:** `# CONFIG_BT is not set`, `CONFIG_BCM4359=y`, `CONFIG_BACKPORT_BT_HCIUART=y`, `CONFIG_BACKPORT_BT_HCIUART_H4=y`, `CONFIG_BACKPORT_BT_HCIUART_BCM=y`, `CONFIG_BACKPORT_BT_BCM4359=y`; `CONFIG_BT_BCM4359` and `CONFIG_BACKPORT_BT_HCIVHCI` absent.
- **`results/boot_trials.csv` (`n = 10`):** Trials 1, 3–10 clustered tightly at `27.356–28.125s` (`herolte-bluetooth=activating`); Trial 2 succeeded at `14.762s` (`anomalies=none`).

---

## 6. Alternative Explanations Investigated

| Candidate Explanation | Verdict | Evidence |
|---|---|---|
| Missing BCM4359 `.hcd` firmware or EFS `bt_addr` | **Ruled out** | `/android/vendor/firmware/bcm4359C0_semco.hcd` (`59,462 B`, 305 cmds), `bcm4359C0_murata.hcd` (`59,439 B`, 304 cmds), and `/android/efs/bluetooth/bt_addr` are present on live S7; Trial 2 & `2026-12-22` succeeded using them. |
| `bluebinder` conflict or missing `/dev/vhci` | **Ruled out** | `10-herolte-boot.conf` skips `bluebinder.service` via `ConditionFileNotEmpty` on `/dev/null`-masked `.rc`; live `bluebinder` is `inactive (dead)`. |
| `bluetooth.service` racing ahead of `herolte-bluetooth` | **Ruled out** | `Before=bluetooth.service` holds (`bluetooth.service` starts at `t ≈ 27.1s` after timeout). However, `ConditionPathIsDirectory=/sys/class/bluetooth` permits `bluetoothd` to run uselessly with 0 adapters. |
| `systemd-rfkill.service` overwriting `rfkill0` soft-block | **Ruled out as blocker** | `/var/lib/systemd/rfkill/platform-bluetooth:bluetooth` is `0` and `rfkill0/soft` is `0` (`Soft blocked: no`, `Hard blocked: no`). `reset_rfkill()` wakes `systemd-rfkill.service`, but `rfkill0/state` stays `1`. |
| `3000000` baud clock or `N_HCI` / `H4` line discipline failure | **Ruled out** | `CONFIG_BACKPORT_BT_HCIUART=y`, `H4=y`, `BCM=y` are built-in (`dmesg`: `HCI UART protocol BCM registered`), and `tx:0 rx:0` occurs on the very first `115200` baud `0x0C03` command before any baud switch. |
| `CRTSCTS` / `hw_stopped` race + `os.close()` hang in `tty_wait_until_sent` | **Confirmed Root Cause** | Directly verified by `/proc/tty/driver/s3c2410_serial`, `/proc/interrupts` (`464: 0`), `/proc/<pid>/{syscall,stack}`, `serial_core.c` + `samsung.c`, and `/proc/config.gz`. |
| `WantedBy=multi-user.target` + unbounded `Restart=on-failure` | **Confirmed Amplifier** | Explains the +13–14s `graphical.target` delay, `failed_units=0` masking, `activating` status at `SETTLE_S=5`, and 9,959 silent restarts. |
