# Samsung Galaxy S7 (`herolte`) Bluetooth Boot Fix Report

**Date:** 2026-12-25  
**Repository Baseline:** `bf5dd68` (uncommitted sprint changes reviewed via `git diff` and `git status`)  
**Scope Note:** All fixes are **implemented in repository**, verified by **static checks and mocked unit tests**, and **NOT yet deployed or cold-boot tested on physical Galaxy S7 hardware**.

---

## 1. Files Modified & Created

### Code, Unit, Build, and Test Files
1. `devices/samsung/herolte/services/herolte-bt-attach.py` *(new — extracted & fixed Python 3.11+ stdlib UART attach helper)*
2. `devices/samsung/herolte/services/herolte-bluetooth.service` *(new — extracted & hardened systemd service unit)*
3. `devices/samsung/herolte/services/test_herolte_bt_attach.py` *(new — 10-test mocked/black-box `unittest` regression suite)*
4. `scripts/build-pardus-mobile-rootfs.sh` *(modified — replaced inline heredocs with host-side pre-chroot `install`, added `DRY_RUN=1` source file existence check)*
5. `devices/samsung/herolte/services/services-manifest.yaml` *(modified — added `service_sources` mapping repo sources to target paths and permissions)*

### Sprint Reports & Repository Documentation
6. `SPRINT_REPORTS/BLUETOOTH_ROOT_CAUSE.md` *(new)*
7. `SPRINT_REPORTS/BLUETOOTH_FIX_REPORT.md` *(new — this report)*
8. `SPRINT_REPORTS/BLUETOOTH_TEST_RESULTS.md` *(new)*
9. `SPRINT_REPORTS/NEXT_ENGINEERING_TASKS.md` *(new)*
10. `docs/DURUM.md`, `docs/DEVICE_SUPPORT.md`, `docs/TESTING.md`, `README.md` *(updated where justified; `docs/SECURITY.md` intentionally untouched)*

---

## 2. Exact Changes Made & Rationale

### 2.1 `devices/samsung/herolte/services/herolte-bt-attach.py`

Extracted the inline heredoc previously inside `scripts/build-pardus-mobile-rootfs.sh` into a standalone, testable Python module while preserving BCM4359 firmware loading, `bt_addr` (`0xFC01`), 3,000,000 baud (`0xFC18`), `CRTSCTS` hardware flow control, `TIOCSETD(N_HCI)` + `HCIUARTSETPROTO(HCI_UART_H4)`, and `sd_notify("READY=1\nSTATUS=hci0 attached\n")`:

1. **Unlatch `uport->hw_stopped` immediately on TTY open (`lines 278–282`):**
   - After `os.open(TTY_DEV, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)`, calls `set_baud(fd, termios.B115200, crtscts=False)` and `termios.tcflush(fd, termios.TCIOFLUSH)`.
   - *Why necessary:* Per `serial_core.c:1324–1329`, disabling `CRTSCTS` clears any persisted `uport->hw_stopped = 1` latched by a prior failed run before CTS polling begins.

2. **Event-driven `TIOCM_CTS` readiness wait without blind sleep (`lines 98–135, 222–228, 284–289`):**
   - `reset_rfkill()` retains only the `0.4s` low reset pulse (`"0\n"` -> `0.4s` -> `"1\n"`) and removes the blind `0.8s` post-power-on sleep.
   - `wait_for_cts()` polls `fcntl.ioctl(fd, termios.TIOCMGET, ...)` every `20ms` (`CTS_POLL_INTERVAL = 0.02`) up to `3.0s` (`CTS_WAIT_TIMEOUT = 3.0`), requiring **2 consecutive `TIOCM_CTS` readings 20ms apart** before enabling `CRTSCTS` (`set_baud(fd, termios.B115200, crtscts=True)`), then re-verifies `TIOCM_CTS` (`verify_cts()`) and flushes `TCIOFLUSH`.
   - If `TIOCM_CTS` does not stabilize within `3.0s`, raises `TimeoutError` with raw `TIOCMGET=0x...` hex bits, closes safely, and exits `1` without sending `READY=1`.
   - `verify_cts()` also brackets the `0xFC18` -> `set_baud(fd, termios.B3000000, crtscts=True)` 3 Mbps baud switch (`lines 321–325`).
   - *Why necessary:* Eliminates the `0.8s` vs `~0.9–1.1s` BCM4359 `CTS` startup race without guessing or inflating arbitrary `sleep` delays.

3. **Safe TTY teardown (`safe_close_tty()`, `lines 138–154, 266–274, 339–348`):**
   - Registers `SIGTERM`/`SIGINT` handlers *before* opening `/dev/ttySAC1` (converting pre-attach signals into `SystemExit(128 + signum)` so cleanup always runs).
   - Wraps the entire TTY lifecycle in `try ... except SystemExit / BaseException ... finally: safe_close_tty(fd)`.
   - `safe_close_tty()` clears `CRTSCTS` (`termios.tcsetattr(..., TCSANOW)`), flushes `termios.tcflush(fd, termios.TCIOFLUSH)` (ignoring `OSError`/`termios.error`), and then calls `os.close(fd)`.
   - *Why necessary:* Prevents `os.close(fd)` from blocking for `closing_wait = 3000` (`30s`) inside `tty_port_close_start -> tty_wait_until_sent`, ensuring errors and tracebacks flush to `journald` immediately instead of being silently killed at `TimeoutStartSec=20`.

4. **Non-blocking UART I/O, `.hcd` bounds checks, bounded `HCI_Reset` retry, and stage logging (`lines 61–81, 157–205, 291–335`):**
   - `write_all()` handles `BlockingIOError` (`EAGAIN`), `InterruptedError`, and partial writes with `select.select([], [fd], [], rem)`.
   - `read_evt()` handles `BlockingIOError`/`InterruptedError` and discards stale leading non-`0x04` bytes before framing `3 + buf[2]`.
   - `parse_hcd_commands()` validates `.hcd` length and per-record bounds (`pos + 3 <= fw_len`, `pos + 3 + plen <= fw_len`), raising `ValueError` on empty or truncated firmware.
   - Initial `0x0C03` `HCI_Reset` retries **once** on `TimeoutError` after `tcflush` and `verify_cts` (`lines 291–297`); a second failure aborts cleanly.
   - Structured `stderr` stage logging (`flush=True`) records firmware path, command count, CTS stabilization latency (`ms`), BDADDR status, 3 Mbps switch, `N_HCI`/`H4` attach, and `sd_notify`.

### 2.2 `devices/samsung/herolte/services/herolte-bluetooth.service`

- **Preserved readiness and ordering contract:** Keeps `Type=notify`, `NotifyAccess=main`, `TimeoutStartSec=20`, `After=android-mount.service systemd-rfkill.service`, `Wants=android-mount.service`, `Before=bluetooth.service`, `ConditionPathExists=/dev/ttySAC1`, `Restart=on-failure`, `RestartSec=3s`, and `WantedBy=bluetooth.target multi-user.target`.
- **Added bounded restart limit (`[Unit]`, `lines 7–8`):** `StartLimitIntervalSec=120` and `StartLimitBurst=3`.
  - *Why necessary:* Replaces the infinite `9,959`-timeout retry loop with honest failure (`start-limit-hit` -> `failed`) when hardware fails permanently; `120s` ensures even three full `20s + 3s` (`69s`) cycles hit the burst limit instead of resetting a `60s` window.
- **Explicit journal output (`[Service]`, `lines 17–18`):** `StandardOutput=journal` and `StandardError=journal`.

### 2.3 `scripts/build-pardus-mobile-rootfs.sh` & `devices/samsung/herolte/services/services-manifest.yaml`

- Replaced the 181-line inline heredocs inside the chroot block with a `DEVICE_PROFILE=samsung/herolte`-gated host-side `install` immediately **before** `[4/6]` `chroot "$ROOTFS"` (`lines 237–241`), so both `/usr/local/bin/herolte-bt-attach` (`0755`) and `/etc/systemd/system/herolte-bluetooth.service` (`0644`) are present before `systemctl enable ... herolte-bluetooth ...` (`line 1268`).
- Added source-file existence validation (`lines 111–116`) and `DRY_RUN=1` verification echo (`lines 179–181`) scoped to `samsung/herolte`, leaving `qemu/arm64-virt` untouched.
- Updated `devices/samsung/herolte/services/services-manifest.yaml` (`lines 45–51`) with `service_sources` metadata.

### 2.4 Confirmation Against Forbidden Workarounds

Inspected `herolte-bt-attach.py`, `herolte-bluetooth.service`, `scripts/build-pardus-mobile-rootfs.sh`, and `test_herolte_bt_attach.py` (`test_10_systemd_unit_rootfs_and_no_forbidden_workarounds`):
- **NO** `Type=notify` -> `Type=simple` masking (`Type=notify` preserved).
- **NO** blind `TimeoutStartSec` inflation (`TimeoutStartSec=20` preserved).
- **NO** arbitrary `sleep` additions (only the `0.4s` RFKILL low reset pulse, `0.05s` post-`0xFC2E`/post-`B3000000` HCI timing guards, and `0.25s` post-firmware settling from the original protocol remain; the blind `0.8s` post-power-on sleep was *removed*).
- **NO** disabling Bluetooth or removing `CRTSCTS`, `B3000000`, or `bluebinder` masking.

---

## 3. Potential Regressions & Mitigations

| Potential Regression | Impact | Mitigation in Fix / Verification |
|---|---|---|
| BCM4359 takes `> 3.0s` to assert `TIOCM_CTS` on a cold battery boot | `wait_for_cts()` raises `TimeoutError`; service exits `1` instead of waiting longer | `RestartSec=3s` retries up to `StartLimitBurst=3` within `120s` (covering ~12s+ total wall time) and logs exact `TIOCMGET=0x...` bits to `journald`; tune `CTS_WAIT_TIMEOUT` only if live `journald` logs prove >3.0s cold-boot CTS delay. |
| Permanent hardware fault now enters `failed` state after 3 attempts | `systemctl --failed` increments to `1` instead of reporting `0` with infinite `activating` loop | **Intended behavior:** honest failure reporting replaces silent `9,959`-timeout masking while preserving `graphical.target` completion. |
| `herolte-bt-attach` uses Python 3.11+ typing syntax (`int \| None`) | Would fail on Python `< 3.10` | `from __future__ import annotations` is enabled at line 4, and Pardus 23 (`yirmiuc`, Debian 12 base) ships Python `3.11` (`test_herolte_bt_attach.py` verified under Python `3.14.4`). |
| Rootfs build script ordering | `systemctl enable herolte-bluetooth` inside chroot could fail if unit is copied after chroot | `install` executes at lines 237–241 *before* `chroot "$ROOTFS"` at line 244, verified by `test_10` and `DRY_RUN=1`. |

---

## 4. Rollback Instructions

### 4.1 Repository Rollback (Before Commit)
To revert all repository changes to `bf5dd68`:
```bash
git checkout -- scripts/build-pardus-mobile-rootfs.sh devices/samsung/herolte/services/services-manifest.yaml
rm -f devices/samsung/herolte/services/herolte-bt-attach.py \
      devices/samsung/herolte/services/herolte-bluetooth.service \
      devices/samsung/herolte/services/test_herolte_bt_attach.py
```
*(And remove `SPRINT_REPORTS/` or revert `docs/` edits with `git checkout -- docs/ README.md` if rolling back documentation.)*

### 4.2 Live Device Rollback (After Any Future Approved Deployment)
Before deploying the updated files to `/usr/local/bin/herolte-bt-attach` and `/etc/systemd/system/herolte-bluetooth.service` on `root@10.15.19.82`, back up the existing live files first:
```bash
ssh root@10.15.19.82 'cp -a /usr/local/bin/herolte-bt-attach /root/herolte-bt-attach.bak && cp -a /etc/systemd/system/herolte-bluetooth.service /root/herolte-bluetooth.service.bak'
```
If the new helper causes any regression on live hardware, restore the backups and reload systemd:
```bash
ssh root@10.15.19.82 'cp -a /root/herolte-bt-attach.bak /usr/local/bin/herolte-bt-attach && cp -a /root/herolte-bluetooth.service.bak /etc/systemd/system/herolte-bluetooth.service && systemctl daemon-reload && systemctl restart herolte-bluetooth.service'
```
*(Neither `/dev/sda5` `BOOT`, `/dev/sda6` `RECOVERY`, `PARAM`, nor `backups/` is touched by this userspace service change.)*
