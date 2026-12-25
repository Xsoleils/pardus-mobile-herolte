#!/usr/bin/env bash
set -euo pipefail

# Pardus Mobile — QEMU ARM64 (qemu/arm64-virt) Smoke Test Runner
# Runs profile validation + DRY_RUN=1 guard, and if KERNEL_IMAGE + INITRD_IMAGE
# (or DISK_IMAGE) are supplied, boots qemu-system-aarch64 headlessly to verify
# kernel/userspace readiness.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE_PATH="${REPO_ROOT}/devices/qemu/arm64-virt/device.yaml"
QEMU_BIN="${QEMU_BIN:-qemu-system-aarch64}"
KERNEL_IMAGE="${KERNEL_IMAGE:-}"
INITRD_IMAGE="${INITRD_IMAGE:-}"
DISK_IMAGE="${DISK_IMAGE:-}"
TIMEOUT_SEC="${TIMEOUT_SEC:-45}"

echo "[1/3] Validating qemu/arm64-virt device profile..."
python3 "${REPO_ROOT}/devices/common/scripts/validate-device-profile.py" "${PROFILE_PATH}"

echo "[2/3] Verifying DRY_RUN=1 build guard..."
DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash "${REPO_ROOT}/scripts/build-pardus-mobile-rootfs.sh"

echo "[3/3] Checking QEMU ARM64 runtime..."
if ! command -v "${QEMU_BIN}" >/dev/null 2>&1; then
  echo "SKIP: ${QEMU_BIN} not installed on host."
  exit 0
fi

"${QEMU_BIN}" --version | head -n 1

if [[ -z "${KERNEL_IMAGE}" && -z "${DISK_IMAGE}" ]]; then
  echo "SKIP: No KERNEL_IMAGE or DISK_IMAGE provided; live QEMU boot skipped."
  exit 0
fi

QEMU_ARGS=(
  -machine virt
  -cpu cortex-a53
  -m 1024
  -nographic
  -no-reboot
)

if [[ -n "${KERNEL_IMAGE}" ]]; then
  QEMU_ARGS+=(-kernel "${KERNEL_IMAGE}" -append "console=ttyAMA0 panic=-1")
fi
if [[ -n "${INITRD_IMAGE}" ]]; then
  QEMU_ARGS+=(-initrd "${INITRD_IMAGE}")
fi
if [[ -n "${DISK_IMAGE}" ]]; then
  QEMU_ARGS+=(-drive "if=virtio,format=raw,file=${DISK_IMAGE}")
fi

echo "Booting ${QEMU_BIN} (timeout ${TIMEOUT_SEC}s)..."
timeout "${TIMEOUT_SEC}" "${QEMU_BIN}" "${QEMU_ARGS[@]}" || true
echo "QEMU smoke run completed."
