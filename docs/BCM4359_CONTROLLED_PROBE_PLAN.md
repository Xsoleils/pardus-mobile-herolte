# BCM4359 (`herolte`) — Controlled Warm-Restart Probe Plan

> **Status:** `WAITING_FOR_APPROVAL` (Documentation only; **NO live probe executed**).
> **Scope:** Userspace `/dev/ttySAC1` & `herolte-bt-attach` warm-restart diagnostics only. Kernel, DT, GPIO, pinmux, regulator, LPO, and `.hcd` firmware are **out of scope** and must not be modified.

---

## 1. Verified Cold-Boot vs. Warm-Restart Timeline (Read-Only Evidence)

1. **Cold Boot (`/proc/bluetooth/uart/log`, `/usr/local/bin/herolte-bt-attach` lines 254–340):**
   - `reset_rfkill()` (`herolte-bt-attach:227-234`) toggles `/sys/class/rfkill/rfkill0/state`: `0` (0.4 s) -> `1`.
   - `herolte-bt-attach:290` opens `/dev/ttySAC1` at `115200` baud with `CRTSCTS=False` (`AFC` disabled).
   - 1st `HCI_Reset` (`01 03 0C 00`) at `t=9.637263s` times out; 2nd `01 03 0C 00` at `t=11.639723s` receives `04 0E 04 01 03 0C 00`.
   - `Download_Minidriver` (`01 2E FC 00` -> `04 0E 04 01 2E FC 00`) + `305` `Write_RAM` (`01 4C FC ...`) commands load `bcm4359C0_semco.hcd` (`BCM4359C0 Grace SWB-B90S eLNA [Version: 0183.0443]`).
   - `Update_Baudrate` (`0xFC18`) switches chip & UART1 to `3000000` baud with `CRTSCTS=True` (`wait_for_cts()`), followed by `0x0C03` and `TIOCSETD(N_HCI)` + `HCIUARTSETPROTO(HCI_UART_H4)` (`attach_uart()`, `herolte-bt-attach:247-249`).
2. **Warm Restart (`dmesg`, `/proc/tty/driver/s3c2410_serial`, `journalctl -u herolte-bluetooth`):**
   - `dmesg` `[104354.009179] [BT] Bluetooth Power Off.` -> `[104355.034205] [BT] Bluetooth Power On.`
   - `dmesg` `[104360.635486] Bluetooth: hci0 command 0x0c24 tx timeout` / `0x0c52` / `0x0c14` + `Frame reassembly failed (-84)` (`EILSEQ`).
   - `/proc/tty/driver/s3c2410_serial` reports `1: uart:S3C6400/10 mmio:0x14C20000 irq:464 tx:65168 rx:3074 fe:7 brk:7`.
   - `journalctl -u herolte-bluetooth` shows subsequent `herolte-bt-attach` restarts failing on initial `0x0C03` at `115200` baud (`HCI event timeout, partial=`).

---

## 2. Controlled Probe Design (Requires Separate Explicit Hardware Approval)

### Pre-Probe Baseline & Service Isolation (Mandatory Before Step A)
1. **Explicit Service Stop & Restart Prevention:** Run `sudo systemctl stop herolte-bluetooth bluetooth` (not merely `systemctl status`) and verify `systemctl is-active` is `inactive` or `failed` so `systemd` auto-restart (`Restart=on-failure`) does not race on `/dev/ttySAC1`.
2. **TTY Ownership Check:** Verify `fuser /dev/ttySAC1` / `lsof /dev/ttySAC1` shows **no** process holding `/dev/ttySAC1`.
3. **Baseline Snapshot (over `rndis0` SSH `10.15.19.82`):** Record `systemctl status herolte-bluetooth bluetooth`, `/sys/class/rfkill/rfkill0/state`, `/proc/tty/driver/s3c2410_serial` (`fe`/`brk` counters), `dmesg | tail -n 20`, and confirm `ip addr show rndis0` is up.

### Probe Sequence (Stop-on-Anomaly Rule)
> **Stop-on-Anomaly:** Any timeout, partial RX, or unexpected `TIOCMGET` state **halts** the probe immediately. Do **not** proceed automatically to the next step.

- **Step A (Read-Only Port Check):** Open `/dev/ttySAC1` (`O_RDWR | O_NOCTTY | O_NONBLOCK`), read `TIOCMGET` (`CTS`/`DSR`/`CD`) and `termios` without transmitting.
- **Step B (3 Mbps Check):** Set `B3000000` + `CRTSCTS=True`, send single `01 03 0C 00` (`HCI_Reset`, 2 s timeout), record raw RX bytes.
  - **No Automatic Step C on Timeout:** If Step B times out (`RX=""`), **stop** and record state. A timeout does **not** prove the controller ignored `0x0C03`; the controller may have processed `0x0C03` while the response was lost to baudrate/LPM mismatch.
- **Step C (115200 Independent Check — Only If Step B Was Not Executed or After Explicit Reset):** Close and reopen `/dev/ttySAC1` with `B115200` + `CRTSCTS=False`, flush host buffers (`TCIOFLUSH` — **clears host UART buffers only; does NOT reset controller baudrate**), send single `01 03 0C 00` (2 s timeout), record raw RX bytes.

### Post-Probe Verification, Risk & Rollback
- **Post-Probe Capture:** Re-record `/proc/tty/driver/s3c2410_serial`, `dmesg | tail -n 20`, `systemctl status herolte-bluetooth bluetooth`, and `rndis0` SSH continuity.
- **SSH / Device Access Risk:** None to USB RNDIS (`rndis0`, `10.15.19.82`) — `/dev/ttySAC1` is dedicated to Bluetooth.
- **Bluetooth Risk:** `HCI_Reset` mutates controller state; Bluetooth may remain unavailable until a cold reboot.
- **Rollback:** `safe_close_tty()` (`/usr/local/bin/herolte-bt-attach:134-156`) clears host `CRTSCTS`, calls `TCIOFLUSH`, and restores host `orig_termios`; it does **not** reset controller-side baudrate. Restore services with `sudo systemctl start herolte-bluetooth` only if cold-boot/baseline state is intact; otherwise a cold reboot is required.
