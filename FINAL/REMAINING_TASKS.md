# Remaining Tasks & Explicit-Approval Checklist (`FINAL/REMAINING_TASKS.md`)

All items below are **strictly unexecuted** because they either require explicit user approval for live-device mutation/Git publishing, depend on external artifacts/hardware, or belong to manual final PDF packaging for TÜBİTAK 2204-A.

---

## 1. Live Galaxy S7 (`herolte`) Actions Requiring Explicit User Approval

- [ ] **Deploy M2 `aarch64` Binaries to Physical Galaxy S7 (`root@10.15.19.82`):**
  - *Current state:* Local `target/aarch64-unknown-linux-gnu/release/pardus-pure-shell` (`922,576 B`) includes the M2 PAM lock screen (`auth.rs` + `lock.rs`), while the live S7 still runs the pre-M2 `857,040 B` (`23 Aralık`) binary.
  - *Action (requires explicit approval):* Copy the 4 cross-compiled release binaries (`pardus-pure-{shell,settings,files,calc}`) to `/usr/bin/` on `/dev/mmcblk0p3`, restart `pardus-mobile.service`, and verify real PAM unlock (`pardus` user), wrong-password backoff (`5s/15s/30s`), `KeyboardMode::Exclusive`, and OSK behavior on the physical device.
- [ ] **Synchronize Live S7 SSH Configuration (Optional, High Care):**
  - *Current state:* `scripts/build-pardus-mobile-rootfs.sh` writes `PermitRootLogin prohibit-password` and `PasswordAuthentication no` into `99-pardus-mobile.conf`, whereas live S7 `sshd -T` still reports `permitrootlogin yes` and `passwordauthentication yes`.
  - *Precondition & approval:* Before applying `prohibit-password` / `PasswordAuthentication no` to the live device, verify key-based SSH login works for both `root` and `pardus` (`/home/pardus/.ssh/authorized_keys`) over `10.15.19.82` and obtain explicit user approval.

---

## 2. Optional Telemetry & Engineering Follow-Ups

- [ ] **Collect `interaction`-State `pardus-pure-shell` Telemetry (Skipped by User Choice, `n = 0`):**
  - Run `S7_SSH_TARGET=root@10.15.19.82 bash scripts/s7-probe-readonly.sh --duration 10 --state interaction --append-csv` (`n >= 10`) while actively interacting with the app drawer, notification shade, and recents switcher to complement the completed `n = 15` `idle` series.
- [ ] **Eliminate `collect_status()` Subprocess Polling & Fix SoC Thermal Zone in `pardus-pure-core/src/system.rs`:**
  - Replace 5-second `nmcli` / `bluetoothctl` subprocess spawns (`system.rs:70-125`) with D-Bus queries (`zbus`/`gio`) to reduce `idle` CPU (`1.40%` mean) toward `0%`.
  - Update `read_soc_temp_c()` (`system.rs:63`) to read `therm_zone0..4` (`thermal_zone1..5`) instead of `thermal_zone0` (`max77854-fuelgauge`).
- [ ] **Investigate `herolte-bluetooth=activating` Boot Timing (`9/10` Trials):**
  - Inspect `herolte-bluetooth.service` / `herolte-bt-attach` journal timings to understand why `9/10` boots take `27.36–28.13s` while Trial 2 finished in `14.762s`.
- [ ] **Live `qemu/arm64-virt` Boot Test (If `virt` Kernel/Initrd Artifact Is Provided):**
  - Currently skipped because `/home/gemini/pardus23-mobile-build/rootfs/boot/` is empty; requires building or supplying a `mainline arm64 virt` `vmlinuz`, `initrd`, and disk image separate from `herolte`.
- [ ] **Remaining Physical Hardware & Manual Checks:**
  - Visual observation of `pardus-boot-splash.service` during cold boot and `20-splash-shutdown.conf` during real `poweroff`.
  - Physical `gpio_keys` / `sec_touchkey` press verification, `mem` deep sleep + power-key wake, 3.5mm headset jack (`event7`), earpiece audio, Bluetooth A2DP/HFP pairing, physical SIM call/SMS/mobile data, and long-term kernel driver fixes for `fimc-is2` (`camera` currently `0600` blocked) or `wlroots >= 0.16` (`ext-session-lock-v1`).

---

## 3. TÜBİTAK 2204-A (2026–2027) Submission Packaging

- [ ] **Compile Final Blind-Review Report PDF & Appendices PDF (from `RESEARCH/*.md` & `FINAL/*.md`):**
  - **No cover page:** Start directly with the anonymous header strip + `ÖZET` (`150–250` words) and required headings (`Amaç`, `Giriş`, `Yöntem`, `Bulgular`, `Sonuç ve Tartışma`, `Öneriler`, `Kaynakça`).
  - **Length & File Limits:** Main report `2–20` pages (target `10–15` pages), PDF size `<= 10 MB`, filename `<= 25` chars (e.g., `pardus_mobil_rapor.pdf` and `pardus_mobil_ekler.pdf`).
  - **Include Mandatory AI Statement:** Paste the completed `Yapay Zeka Araçları Kullanım Beyanı` from `RESEARCH/REPORT_CHECKLIST.md` §3.
  - **Sanitize Screenshots & PDF Metadata:** Verify no personal/identifying Wi-Fi SSID appears in top-bar screenshots (`step1_home.png`–`step7_lock.png`, etc.) before embedding into `pardus_mobil_ekler.pdf`, and strip `Author`/`Creator`/`Producer` PDF metadata (`exiftool`/`qpdf`).

---

## 4. Git & Repository Publishing (Requires Explicit User Approval)

- [ ] **Review, Stage, Commit, and Push `research/2204a-readiness`:**
  - Preserve `shell/__pycache__/` untracked or keep it excluded (`.gitignore` / never commit binary `.pyc` artifacts unless explicitly intended).
  - Do **not** commit credentials, personal SSH host aliases/IPs if sanitizing for blind mirrors, or touch `c:\Users\Admin\Desktop\ios16s7\backups\`.
  - Commit and push `research/2204a-readiness` **only with explicit user approval**.
