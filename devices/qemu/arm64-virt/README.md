# QEMU ARM64 Virt (`qemu/arm64-virt`) — Virtual-Experimental Profile

> **Important Scope Separation:** This profile has `support_tier: virtual-experimental`. It is **strictly separate** from physical Samsung Galaxy S7 (`samsung/herolte`) hardware support and **does not** claim physical device compatibility or full virtual rootfs assembly.

## Current Verification Status
- **Static schema validation:** Supported via `python3 devices/common/scripts/validate-device-profile.py devices/qemu/arm64-virt/device.yaml`.
- **Dry-run build script check:** Supported via `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh`.
- **Non-dry-run build guard:** Running `scripts/build-pardus-mobile-rootfs.sh` with `DEVICE_PROFILE=qemu/arm64-virt` without `DRY_RUN=1` intentionally **fails cleanly** with an explicit error so `herolte`-specific Halium/chroot mutations are never executed against a virtual profile.
- **Live QEMU boot (`qemu-system-aarch64`):** **Not run / skipped.** Although `qemu-system-aarch64` and `/usr/share/qemu-efi-aarch64/QEMU_EFI.fd` may exist on the host, the local sysroot `rootfs/boot/` directory is empty and no standalone mainline arm64 `virt` kernel (`vmlinuz`), `initrd`, or bootable `virt` disk image exists on the host. Live QEMU boot requires supplying a separate arm64 `virt` kernel/initrd/rootfs artifact.
