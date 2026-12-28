# QEMU ARM64 Virt (`qemu/arm64-virt`) — Virtual-Experimental Profile

> **Important Scope Separation:** This profile has `support_tier: virtual-experimental`. It is **strictly separate** from physical Samsung Galaxy S7 (`samsung/herolte`) hardware support and **does not** claim physical device compatibility.

## Current Verification Status
- **Static schema validation:** Supported via `python3 devices/common/scripts/validate-device-profile.py devices/qemu/arm64-virt/device.yaml`.
- **Dry-run build script check:** Supported via `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh`.
- **Debian 13 (`trixie`) ARM64 persistent qcow2 skeleton (Sprint 1):**
  - `devices/qemu/arm64-virt/build-debian13-virt.sh`: Reproducible persistent `qcow2` disk + `vmlinuz-arm64` / `initrd-arm64.img` builder (`--dry-run` verified on WSL2 host; writes atomically via `.tmp` and cleans partial artifacts on `ERR`).
  - `devices/qemu/arm64-virt/run-qemu-virt.sh`: Reproducible `qemu-system-aarch64 -M virt` launcher (`--dry-run` verified on WSL2 host).
    - **Machine & CPU:** `-machine virt -cpu cortex-a57 -smp 2 -m 2048` (2 GiB RAM, 2 vCPUs).
    - **Firmware & Boot:** `-bios /usr/share/qemu-efi-aarch64/QEMU_EFI.fd` with direct `-kernel vmlinuz-arm64` / `-initrd initrd-arm64.img` and `console=ttyAMA0 root=/dev/vda rw`.
    - **Storage & Network:** `virtio-blk-pci` backed by persistent `debian13-arm64.qcow2` (default `2048M`) and `virtio-net-pci` user-mode networking (`hostfwd=tcp::2222-:22`).
- **Live QEMU boot & platform verification (`qemu-system-aarch64`, Sprint 3):**
  - Booted `debian13-arm64.qcow2` (`Debian GNU/Linux 13 (trixie)`, Linux `6.12.117+deb13-arm64`, `systemd 257.13-1~deb13u1`) to `multi-user.target` and `ttyAMA0` login.
  - Executed `pardus-pure-core` ARM64 unit test suite natively inside the live QEMU VM: **39 passed, 0 failed**.
  - Installed `phoc 0.46.0-1`, `libgtk-3-0t64`, `libgtk-4-1`, `libgtk-layer-shell0`, `librsvg2-common`, `grim`; verified `ldd` (`0 not found`) for both `pardus-pure-shell` and `pardus-pure-settings`.
  - Launched `WLR_BACKENDS=headless phoc` + `pardus-pure-shell` (`26b1b8d6...`) + `GSK_RENDERER=cairo pardus-pure-settings` (`ecdb3276...`) inside QEMU and verified both `grim` screenshots (`qemu-shell-v2.png` with full SVG wallpaper + 16 icons, and `qemu-settings-v2.png` showing `pardus-pure-settings` on top via `HomeLayerPolicy`).
  - Remaining honest platform gap: `pardus-pure-settings` still displays a hardcoded `10.15.19.82 / 24` USB RNDIS label (to be replaced with real interface/device-profile detection).
