#!/usr/bin/env bash
set -euo pipefail

# Pardus Mobile — QEMU ARM64 (qemu/arm64-virt) Smoke Test Runner
# Runs profile validation + DRY_RUN=1 guard, and if KERNEL_IMAGE + INITRD_IMAGE
# (or DISK_IMAGE) are supplied, boots qemu-system-aarch64 headlessly and asserts
# serial console boot markers.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE_PATH="${REPO_ROOT}/devices/qemu/arm64-virt/device.yaml"
QEMU_BIN="${QEMU_BIN:-qemu-system-aarch64}"
KERNEL_IMAGE="${KERNEL_IMAGE:-}"
INITRD_IMAGE="${INITRD_IMAGE:-}"
DISK_IMAGE="${DISK_IMAGE:-}"
TIMEOUT_SEC="${TIMEOUT_SEC:-30}"
EXPECT_REGEX="${EXPECT_REGEX:-Linux version|Select a language|systemd|login:}"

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

LOG_FILE="$(mktemp)"
trap 'rm -f "${LOG_FILE}"' EXIT

echo "Booting ${QEMU_BIN} (timeout ${TIMEOUT_SEC}s)..."
timeout "${TIMEOUT_SEC}" "${QEMU_BIN}" "${QEMU_ARGS[@]}" >"${LOG_FILE}" 2>&1 || true

if grep -aEq "${EXPECT_REGEX}" "${LOG_FILE}"; then
  echo "PASS: QEMU ARM64 boot marker detected (${EXPECT_REGEX})."
  grep -aEm 5 "${EXPECT_REGEX}" "${LOG_FILE}" | tr -cd '\11\12\15\40-\176'
  echo ""
else
  echo "FAIL: No expected boot marker (${EXPECT_REGEX}) seen in QEMU serial output." >&2
  tail -n 30 "${LOG_FILE}" >&2 || true
  exit 1
fi
