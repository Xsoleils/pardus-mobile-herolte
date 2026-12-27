# Pardus Mobile — Engineering Handoff

> **Baseline `HEAD`:** `698a8f9` (`main` == `origin/main`, `research/2204a-readiness` untouched at `f36dc11`)
> **Target Device:** Samsung Galaxy S7 (`SM-G930F` / `herolte`, Exynos 8890, Linux `3.18.140`, Halium 11, Pardus 23 `arm64`)

## 1. Completed Milestones (Verified & Pushed on `main`)
- **Security (`4168018`):** `LockController::apply_outcome()` fails closed if `save_persisted_lock_state()` fails; `O_NOFOLLOW`, `create_new(true)`, `0600` file + `0700` dir checks (`37/37` Rust workspace tests pass).
- **Bluetooth Cold-Boot Bring-Up (`64defc5`, `698a8f9`):** `herolte-bt-attach.py` keeps `CRTSCTS=False` during `115200` baud ROM/firmware handshake and enables `CRTSCTS=True` + `wait_for_cts()` only at `3 Mbps`, restoring `orig_termios` on exit. Verified **3/3** consecutive cold boots on this physical S7 (`herolte`) unit under its current `3.18.140` configuration (`305/305` firmware commands, `hci0 UP RUNNING`, `0` TX/RX errors, live 20s radio scan discovered 2 devices).
- **Opt-In Ricing Theme Wiring (`a0295bd`):** `PARDUS_PURE_THEME=ricing` applies Matte Slate & Rose tokens in `pardus-pure-settings` without altering default `APP_GTK4_CSS` or `SHELL_CSS`.
- **Sprint 3 — `zbus` D-Bus Architecture (3-Part Status, NOT yet integrated into `pardus-pure-core`):**
  - *1. Isolated prototype (`scratch/zbus-proto`, WSL2):* **Implemented** (`zbus 4.4.0`, `blocking` + `async-io`, pure Rust) with `Manager.GetSessionByPID`, BlueZ `ObjectManager` multi-adapter discovery, `BackgroundBusWorker`, `SystemBusError` classification, a manual/test cache-invalidation hook `mark_properties_changed()`, and a separate `zbus::blocking::MessageIterator` + `MatchRule` + `SignalCoalescer` signal listener (`run_signal_subscription_loop`). **6/6** WSL2 unit tests and `clippy -D warnings` pass; `aarch64-unknown-linux-gnu` check passed as a **compile-check only** (not executed on S7).
  - *2. Live S7 signal verification:* **Not run** (`busctl introspect` only verified static D-Bus contracts for `login1.Session.SetBrightness`, `BlueZ Adapter1.Powered`, and `NetworkManager.WirelessEnabled`).
  - *3. `pardus-pure-core` integration:* **Pending** (gated on Sprint 2 physical BT audio tests).

## 2. Active & Blocked Queue
| Sprint / Track | Status | Details & Blocker |
|---|---|---|
| **Sprint 1: `pardus-pure-settings` Ricing UI** | `BLOCKED_WAITING_FOR_USER` | Default UI screenshot verified (`134K`). Ricing test binary (`PARDUS_PURE_SETTINGS_TEST_INSTANCE=1`) compiled, but `pardus-pure-shell` Home (`Layer::Top`) / `PID 4549` occluded it. Needs physical tap or authorized window focus handling without altering compositor behavior. |
| **Sprint 2: Bluetooth A2DP / HFP Audio** | `BLOCKED_WAITING_FOR_USER` | Software stack verified (`bluez 5.66`, `pulseaudio 14.2`, `module-bluez5-discover`, `SBC/LDAC`, `A2DP/HFP` UUIDs). Requires physical BT headset/speaker in pairing mode. |
| **Sprint 3: `system.rs` `zbus` Integration** | `QUEUED` (gated on Sprint 2) | Isolated `zbus-proto` **implemented** (`6/6` on WSL2, `aarch64` compile-check only; `mark_properties_changed()` is a manual/test hook, separate `MessageIterator` listener implemented in prototype). Live S7 signal verification: **not run**. `pardus-pure-core` integration: **pending** Sprint 2 completion. |
| **Track A: Pardus 25.2 (Debian 13) Feasibility** | `IN_PROGRESS` | Inspected `scripts/build-pardus-mobile-rootfs.sh` and created [docs/PARDUS_25_FEASIBILITY.md](docs/PARDUS_25_FEASIBILITY.md); next: isolated `arm64-virt` rootfs compatibility check (Pardus 23 untouched). |
| **Track B: Linux 6.18 LTS / Exynos 8890** | `IN_PROGRESS` | Updated [docs/KERNEL_STRATEGY.md](docs/KERNEL_STRATEGY.md) with 4-stage porting order & risk summary; next: verify Exynos 8890 DT/driver status against 6.18 LTS upstream (read-only). |

## 3. Known Limitations & Risks
- **Warm `rfkill` BT recovery:** After a stopped/failed attach, warm `rfkill 0->1` still yields `RX=""` on `ttySAC1` (distinct from `3/3` cold-boot success).
- **Initial `HCI_Reset` timeout:** On all 3 cold boots, the 1st `HCI_Reset` (~103 ms after `Power On`) timed out and the built-in single retry (`+2.0 s`) succeeded in `2.34–2.35 ms`.
- **Uncommitted local workspace change:** `crates/pardus-pure-settings/src/main.rs` has local `PARDUS_PURE_SETTINGS_TEST_INSTANCE=1` support pending Sprint 1 visual completion and GPT review.

## 4. Next Recommended Unblocked Task
- Continue Track A (`Pardus 25.2` rootfs dry-run/package compatibility verification) and Track B (`Linux 6.18 LTS` Exynos 8890 DT/driver gap matrix) until physical S7 interaction unblocks Sprint 1 & Sprint 2.
