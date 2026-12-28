#!/usr/bin/env bash
set -euo pipefail

# Reproducible Debian 13 (trixie) ARM64 persistent disk builder for qemu/arm64-virt.
# Strictly isolated from physical Samsung Galaxy S7 (herolte) hardware and Halium.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../../.." && pwd)"
OUT_DIR="${OUT_DIR:-/home/gemini/qemu-arm64-virt}"
SUITE="${DEBIAN_SUITE:-trixie}"
MIRROR="${DEBIAN_MIRROR:-http://ftp.tr.debian.org/debian}"
DISK_SIZE_MB="${DISK_SIZE_MB:-2048}"
DRY_RUN="${DRY_RUN:-0}"

if [ "${1:-}" = "--dry-run" ]; then
  DRY_RUN=1
fi

check_tool() {
  local tool="$1"
  if command -v "$tool" >/dev/null 2>&1; then
    echo "TOOL_OK: $tool -> $(command -v "$tool")"
  else
    echo "TOOL_MISSING: $tool" >&2
    return 1
  fi
}

echo "=== Pardus Mobile QEMU ARM64 (Debian ${SUITE}) Builder ==="
echo "REPO_ROOT=${REPO_ROOT}"
echo "OUT_DIR=${OUT_DIR}"
echo "DRY_RUN=${DRY_RUN}"

check_tool qemu-system-aarch64
check_tool qemu-img
check_tool mmdebstrap
check_tool mke2fs

if [ ! -f /usr/share/qemu-efi-aarch64/QEMU_EFI.fd ]; then
  echo "ERROR: /usr/share/qemu-efi-aarch64/QEMU_EFI.fd not found" >&2
  exit 1
fi
echo "EFI_OK: /usr/share/qemu-efi-aarch64/QEMU_EFI.fd"

if [ "$DRY_RUN" = "1" ]; then
  echo "DRY_RUN_OK: would assemble ${SUITE} arm64 rootfs -> ${OUT_DIR}/debian13-arm64.qcow2 (${DISK_SIZE_MB}M)"
  exit 0
fi

if [ "$(id -u)" -ne 0 ]; then
  echo "ERROR: non-dry-run image assembly must run as root (e.g. wsl -u root or sudo) so mke2fs -d preserves rootfs permissions/device nodes." >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
ROOTFS_DIR="/tmp/pardus-qemu-${SUITE}-rootfs"
RAW_IMG="${OUT_DIR}/debian13-arm64.raw"
QCOW2_IMG="${OUT_DIR}/debian13-arm64.qcow2"
QCOW2_TMP="${OUT_DIR}/debian13-arm64.qcow2.tmp"

cleanup_on_err() {
  rm -rf "$ROOTFS_DIR" "$RAW_IMG" "$QCOW2_TMP"
}
trap cleanup_on_err ERR

rm -rf "$ROOTFS_DIR" "$RAW_IMG" "$QCOW2_TMP"
mmdebstrap --mode=root --arch=arm64 --variant=minbase \
  --aptopt='Acquire::http::Timeout "15"' \
  --include=systemd,systemd-sysv,udev,dbus,openssh-server,network-manager,linux-image-arm64,initramfs-tools,ca-certificates \
  "$SUITE" "$ROOTFS_DIR" "$MIRROR"

truncate -s "${DISK_SIZE_MB}M" "$RAW_IMG"
/sbin/mke2fs -t ext4 -L pardus-virt-root -d "$ROOTFS_DIR" "$RAW_IMG"
qemu-img convert -f raw -O qcow2 "$RAW_IMG" "$QCOW2_TMP"
mv -f "$QCOW2_TMP" "$QCOW2_IMG"
rm -f "$RAW_IMG"

# Extract kernel & initrd for deterministic -kernel/-initrd virt boot
cp -L "$ROOTFS_DIR"/boot/vmlinuz* "$OUT_DIR/vmlinuz-arm64"
cp -L "$ROOTFS_DIR"/boot/initrd.img* "$OUT_DIR/initrd-arm64.img"
rm -rf "$ROOTFS_DIR"

echo "QEMU_IMAGE_READY: $QCOW2_IMG"
ls -lh "$OUT_DIR"
