#!/usr/bin/env bash
set -euo pipefail

OUT_DIR="${OUT_DIR:-/home/gemini/qemu-arm64-virt}"
QCOW2_IMG="${OUT_DIR}/debian13-arm64.qcow2"
KERNEL="${OUT_DIR}/vmlinuz-arm64"
INITRD="${OUT_DIR}/initrd-arm64.img"
EFI_FW="/usr/share/qemu-efi-aarch64/QEMU_EFI.fd"
DRY_RUN="${DRY_RUN:-0}"

if [ "${1:-}" = "--dry-run" ]; then
  DRY_RUN=1
fi

CMD=(
  qemu-system-aarch64
  -machine virt
  -cpu cortex-a57
  -smp 2
  -m 2048
  -bios "$EFI_FW"
  -kernel "$KERNEL"
  -initrd "$INITRD"
  -append "console=ttyAMA0 root=/dev/vda rw"
  -drive "if=none,id=hd0,format=qcow2,file=${QCOW2_IMG}"
  -device "virtio-blk-pci,drive=hd0"
  -netdev "user,id=net0,hostfwd=tcp::2222-:22"
  -device "virtio-net-pci,netdev=net0"
  -nographic
)

if [ "$DRY_RUN" = "1" ]; then
  printf 'DRY_RUN_CMD:'
  printf ' %q' "${CMD[@]}"
  printf '\n'
  exit 0
fi

for f in "$EFI_FW" "$QCOW2_IMG" "$KERNEL" "$INITRD"; do
  if [ ! -f "$f" ]; then
    echo "ERROR: missing required QEMU boot artifact: $f" >&2
    exit 1
  fi
done

exec "${CMD[@]}"
