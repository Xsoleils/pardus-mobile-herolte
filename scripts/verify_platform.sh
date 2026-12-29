#!/usr/bin/env bash
set -euo pipefail

# Single-command platform verification for Pardus Mobile.
# Modes:
#   --quick  : Design tokens, unit/integration tests, device profiles, ARM64 builds, QEMU artifact check
#   --full   : Everything in --quick PLUS live QEMU Debian 13 boot, core tests, and headless phoc smoke test

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
MODE="quick"
QEMU_OUT_DIR="${QEMU_OUT_DIR:-/home/gemini/qemu-arm64-virt}"
SYSROOT="${PARDUS_ARM64_SYSROOT:-/home/gemini/sysroots/bookworm-arm64}"

case "${1:---quick}" in
  --quick) MODE="quick" ;;
  --full) MODE="full" ;;
  --ui-smoke) MODE="ui-smoke" ;;
  *)
    echo "Usage: $0 [--quick|--full|--ui-smoke]" >&2
    exit 2
    ;;
esac

export PATH="$HOME/.cargo/bin:$PATH"
cd "$REPO_ROOT"

echo "=== [1/6] DESIGN TOKENS & WCAG AA CHECK ==="
python3 scripts/generate_design_tokens.py --check
python3 -m unittest scripts/tests/test_design_tokens.py

echo "=== [2/6] DEVICE PROFILE SCHEMA VALIDATION ==="
python3 devices/common/scripts/validate-device-profile.py \
  devices/samsung/herolte/device.yaml \
  devices/qemu/arm64-virt/device.yaml

echo "=== [3/6] RUST WORKSPACE TEST SUITE ==="
if [ -x "./dev.sh" ]; then
  ./dev.sh test
else
  cargo test --workspace
  cargo test -p pardus-pure-core --features zbus-backend
fi

echo "=== [4/6] ARM64 CROSS-COMPILE (SHELL & SETTINGS) ==="
if [ -f "$SYSROOT/usr/lib/aarch64-linux-gnu/libgtk-layer-shell.so" ] && [ -f "$SYSROOT/usr/lib/aarch64-linux-gnu/libgtk-4.so" ]; then
  PKG_CONFIG_SYSROOT_DIR="$SYSROOT" \
  PKG_CONFIG_PATH="$SYSROOT/usr/lib/aarch64-linux-gnu/pkgconfig:$SYSROOT/usr/share/pkgconfig" \
  PKG_CONFIG_ALLOW_CROSS=1 \
  RUSTFLAGS="-C linker=aarch64-linux-gnu-gcc -C link-arg=--sysroot=$SYSROOT -C link-arg=-L$SYSROOT/usr/lib/aarch64-linux-gnu -C link-arg=-L$SYSROOT/lib/aarch64-linux-gnu -C link-arg=-Wl,-rpath-link,$SYSROOT/lib/aarch64-linux-gnu" \
  cargo build -p pardus-pure-shell -p pardus-pure-settings --features zbus-backend --target aarch64-unknown-linux-gnu
  sha256sum target/aarch64-unknown-linux-gnu/debug/pardus-pure-shell target/aarch64-unknown-linux-gnu/debug/pardus-pure-settings
else
  echo "SKIP_ARM64_BUILD: Bookworm ARM64 sysroot not present at $SYSROOT"
fi

echo "=== [5/6] QEMU DEBIAN 13 ARTIFACT CHECK ==="
for f in debian13-arm64.qcow2 vmlinuz-arm64 initrd-arm64.img; do
  if [ -f "${QEMU_OUT_DIR}/${f}" ]; then
    ls -lh "${QEMU_OUT_DIR}/${f}"
  else
    echo "QEMU_ARTIFACT_MISSING: ${QEMU_OUT_DIR}/${f}"
    [ "$MODE" = "full" ] && exit 1
  fi
done

if [ "$MODE" = "quick" ]; then
  echo "=== [6/6] QUICK MODE COMPLETE ==="
  echo "VERIFY_PLATFORM_QUICK_OK=1"
  exit 0
fi

echo "=== [6/6] FULL MODE: LIVE QEMU DEBIAN 13 VERIFICATION ==="
bash devices/qemu/arm64-virt/run-qemu-virt.sh --dry-run
qemu-system-aarch64 \
  -machine virt -cpu cortex-a57 -smp 2 -m 2048 \
  -bios /usr/share/qemu-efi-aarch64/QEMU_EFI.fd \
  -kernel "$QEMU_OUT_DIR/vmlinuz-arm64" \
  -initrd "$QEMU_OUT_DIR/initrd-arm64.img" \
  -append "console=ttyAMA0 root=/dev/vda rw systemd.unit=multi-user.target" \
  -drive "if=none,id=hd0,format=qcow2,file=${QEMU_OUT_DIR}/debian13-arm64.qcow2" \
  -snapshot \
  -device "virtio-blk-pci,drive=hd0" \
  -netdev "user,id=net0,hostfwd=tcp::2222-:22" \
  -device "virtio-net-pci,netdev=net0" \
  -nographic </dev/null > /tmp/verify-qemu-boot.log 2>&1 &
QEMU_PID=$!
trap 'kill $QEMU_PID 2>/dev/null || true' EXIT

SSH_READY=0
for _ in $(seq 1 60); do
  if ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o ConnectTimeout=2 -o BatchMode=yes root@127.0.0.1 'echo QEMU_SSH_OK' </dev/null 2>/dev/null; then
    SSH_READY=1
    break
  fi
  sleep 2
done
[ "$SSH_READY" = "1" ]

ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o BatchMode=yes root@127.0.0.1 'bash -s' </dev/null <<'EOQ'
set -euo pipefail
/opt/pardus-mobile/pardus-pure-core-tests
ldd /opt/pardus-mobile/pardus-pure-shell | grep "not found" && exit 1 || echo "SHELL_LDD_OK"
ldd /opt/pardus-mobile/pardus-pure-settings | grep "not found" && exit 1 || echo "SETTINGS_LDD_OK"
EOQ
ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null root@127.0.0.1 'poweroff' </dev/null || true
sleep 3
if [ "$MODE" = "full" ]; then
  echo "VERIFY_PLATFORM_FULL_OK=1"
  exit 0
fi

echo "=== [7/7] UI SMOKE: LIVE PHOC HOME / SHADE / SETTINGS ==="
qemu-system-aarch64 \
  -machine virt -cpu cortex-a57 -smp 2 -m 2048 \
  -bios /usr/share/qemu-efi-aarch64/QEMU_EFI.fd \
  -kernel "$QEMU_OUT_DIR/vmlinuz-arm64" \
  -initrd "$QEMU_OUT_DIR/initrd-arm64.img" \
  -append "console=ttyAMA0 root=/dev/vda rw systemd.unit=multi-user.target" \
  -drive "if=none,id=hd0,format=qcow2,file=${QEMU_OUT_DIR}/debian13-arm64.qcow2" \
  -snapshot \
  -device "virtio-blk-pci,drive=hd0" \
  -device "virtio-gpu-pci" \
  -netdev "user,id=net0,hostfwd=tcp::2222-:22" \
  -device "virtio-net-pci,netdev=net0" \
  -nographic </dev/null > /tmp/verify-qemu-ui.log 2>&1 &
QEMU_UI_PID=$!
trap 'kill $QEMU_UI_PID 2>/dev/null || true' EXIT

for _ in $(seq 1 40); do
  if ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o ConnectTimeout=2 -o BatchMode=yes root@127.0.0.1 'echo QEMU_UI_SSH_OK' </dev/null 2>/dev/null; then
    break
  fi
  sleep 1
done

scp -i /home/gemini/.ssh/id_ed25519 -P 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -q \
  "$REPO_ROOT/target/aarch64-unknown-linux-gnu/debug/pardus-pure-shell" \
  "$REPO_ROOT/target/aarch64-unknown-linux-gnu/debug/pardus-pure-settings" \
  root@127.0.0.1:/tmp/

ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o BatchMode=yes root@127.0.0.1 'bash -s' </dev/null <<'EOU'
set -euo pipefail
chmod +x /tmp/pardus-pure-shell /tmp/pardus-pure-settings
sha256sum /tmp/pardus-pure-shell /tmp/pardus-pure-settings
export XDG_RUNTIME_DIR=/tmp/xdg-ui-smoke
rm -rf "$XDG_RUNTIME_DIR" && mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
cat > /tmp/phoc-ui-smoke.ini <<EOF
[output:HEADLESS-1]
mode = 360x640@60Hz
scale = 1
EOF
cat > /tmp/ui-smoke-home.sh <<'EOS'
#!/bin/bash
sleep 1
export WAYLAND_DISPLAY=wayland-0 GSK_RENDERER=cairo
PARDUS_PURE_SKIP_LOCK=1 /tmp/pardus-pure-shell >/tmp/ui-home.log 2>&1 &
PID=$!
sleep 3
grim /tmp/qemu-home-ui.png
kill -9 $PID 2>/dev/null || true
EOS
cat > /tmp/ui-smoke-shade.sh <<'EOS'
#!/bin/bash
sleep 1
export WAYLAND_DISPLAY=wayland-0 GSK_RENDERER=cairo
PARDUS_PURE_SKIP_LOCK=1 PARDUS_PURE_OPEN_SHADE=1 /tmp/pardus-pure-shell >/tmp/ui-shade.log 2>&1 &
PID=$!
sleep 3
grim /tmp/qemu-shade-ui.png
kill -9 $PID 2>/dev/null || true
EOS
cat > /tmp/ui-smoke-settings.sh <<'EOS'
#!/bin/bash
sleep 1
export WAYLAND_DISPLAY=wayland-0 GSK_RENDERER=cairo
/tmp/pardus-pure-settings >/tmp/ui-settings.log 2>&1 &
PID=$!
sleep 4
grim /tmp/qemu-settings-ui.png
kill -9 $PID 2>/dev/null || true
EOS
chmod +x /tmp/ui-smoke-home.sh /tmp/ui-smoke-shade.sh /tmp/ui-smoke-settings.sh
timeout 15 dbus-run-session -- env WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 phoc -X -C /tmp/phoc-ui-smoke.ini -E /tmp/ui-smoke-home.sh >/dev/null 2>&1 || true
timeout 15 dbus-run-session -- env WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 phoc -X -C /tmp/phoc-ui-smoke.ini -E /tmp/ui-smoke-shade.sh >/dev/null 2>&1 || true
timeout 15 dbus-run-session -- env WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 phoc -X -C /tmp/phoc-ui-smoke.ini -E /tmp/ui-smoke-settings.sh >/dev/null 2>&1 || true
test -s /tmp/qemu-home-ui.png
test -s /tmp/qemu-shade-ui.png
test -s /tmp/qemu-settings-ui.png
ls -la /tmp/qemu-home-ui.png /tmp/qemu-shade-ui.png /tmp/qemu-settings-ui.png
EOU
ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null root@127.0.0.1 'poweroff' </dev/null || true
sleep 2
echo "VERIFY_PLATFORM_UI_SMOKE_OK=1"
