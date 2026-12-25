# Samsung Galaxy S7 (`herolte` / `SM-G930F`) Kernel Requirements

## Verified Runtime Baseline
- **Kernel:** `Linux 3.18.140-g71309f857e27-dirty` (`aarch64`, Halium 11, Exynos 8890)
- **Boot Partition:** Shared `/dev/sda5` (`BOOT`) alongside Ubuntu Touch (`/dev/sda18`); Pardus Mobile rootfs lives on microSD `/dev/mmcblk0p3`.
- **Safety Rule:** Never flash `/dev/sda5` (`BOOT`) or `PARAM`, and never touch `/dev/sda6` (`RECOVERY`), `/dev/sda18`, `EFS`, or `CPEFS` without explicit user approval and verified pre-flash/post-flash SHA-256 checksums.

## Known Linux 3.18.140 Constraints & Mitigations
1. **No `/proc/<PID>/smaps_rollup`:** Added in Linux 4.14; RSS/PSS measurement scripts must parse `/proc/<PID>/status` (`VmRSS`) and sum `Pss:` lines from `/proc/<PID>/smaps`.
2. **No `CONFIG_BACKPORT_BT_HCIVHCI`:** `/dev/vhci` is absent so `bluebinder` cannot run; `/usr/local/bin/herolte-bt-attach` + `herolte-bluetooth.service` drive BCM4359 directly over `/dev/ttySAC1` at `3,000,000` baud (`CRTSCTS`, `N_HCI`).
3. **`decon_f` / `13a10000.sysmmu` IOMMU Panic:** Calling `FBIOPAN_DISPLAY` on `/dev/fb0` after `hwcomposer` runs `S3CFB_WIN_CONFIG` triggers an IOMMU panic; `pardus-splash.py` enforces `hwcomposer` + `smem_len >= 29491200` checks.
4. **`fimc-is2` `VIDIOC_ENUMINPUT` Infinite Loop:** Mitigated via `99-exynos8890-fimc-lock.rules` (`0600 root:root`) rather than a kernel driver patch (camera remains intentionally disabled).
5. **No `overlayfs` Support for Android Overlay:** `3.18` returns `EINVAL` on the multi-layer overlay path; `mount-android.sh` uses `tmpfs` + bind mounts instead.
6. **`usb_notify` 12-Second Boot Delay:** `/usr/bin/usb-tethering` waits for uptime `>= 13s` before configuring `rndis0` (`10.15.19.82/24`).
