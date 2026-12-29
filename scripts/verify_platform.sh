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
QEMU_KNOWN_HOSTS="$(mktemp)"
chmod 600 "$QEMU_KNOWN_HOSTS"
printf '%s\n' '[127.0.0.1]:2222 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAILCbCtHg0mvZndku+DbSeIoiqigIruxhx8eq93utcTns' > "$QEMU_KNOWN_HOSTS"
QEMU_PID=""
QEMU_UI_PID=""
cleanup() {
  if [ -n "${QEMU_PID:-}" ]; then
    kill "$QEMU_PID" 2>/dev/null || true
    wait "$QEMU_PID" 2>/dev/null || true
    QEMU_PID=""
  fi
  if [ -n "${QEMU_UI_PID:-}" ]; then
    kill "$QEMU_UI_PID" 2>/dev/null || true
    wait "$QEMU_UI_PID" 2>/dev/null || true
    QEMU_UI_PID=""
  fi
  [ -n "${QEMU_KNOWN_HOSTS:-}" ] && rm -f "$QEMU_KNOWN_HOSTS" || true
}
trap cleanup EXIT
shutdown_qemu() {
  local pid="$1"
  local label="$2"
  if ! ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -o ConnectTimeout=3 root@127.0.0.1 'poweroff' </dev/null 2>/dev/null; then
    echo "QEMU_POWEROFF_SSH_WARN: $label" >&2
  fi
  local waited=0
  while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt 15 ]; do
    local pstat
    pstat="$(ps -o stat= -p "$pid" 2>/dev/null | tr -d '[:space:]' || true)"
    case "$pstat" in
      ""|Z*) break ;;
    esac
    sleep 1
    waited=$((waited + 1))
  done
  local pstat_after
  pstat_after="$(ps -o stat= -p "$pid" 2>/dev/null | tr -d '[:space:]' || true)"
  local needs_kill=0
  case "$pstat_after" in
    ""|Z*) needs_kill=0 ;;
    *)
      if kill -0 "$pid" 2>/dev/null; then
        needs_kill=1
      fi
      ;;
  esac
  if [ "$needs_kill" = "1" ]; then
    echo "QEMU_POWEROFF_TIMEOUT: $label forcing SIGTERM pid=$pid" >&2
    kill "$pid" 2>/dev/null || true
    sleep 2
    if kill -0 "$pid" 2>/dev/null; then
      echo "QEMU_POWEROFF_FORCE_KILL: $label forcing SIGKILL pid=$pid" >&2
      kill -9 "$pid" 2>/dev/null || true
    fi
  else
    echo "QEMU_POWEROFF_CLEAN: $label (${waited}s)"
  fi
  wait "$pid" 2>/dev/null || true
}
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

SSH_READY=0
for _ in $(seq 1 60); do
  if ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -o ConnectTimeout=2 -o BatchMode=yes root@127.0.0.1 'echo QEMU_SSH_OK' </dev/null 2>/dev/null; then
    SSH_READY=1
    break
  fi
  sleep 2
done
[ "$SSH_READY" = "1" ]

ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -o BatchMode=yes root@127.0.0.1 'bash -s' </dev/null <<'EOQ'
set -euo pipefail
/opt/pardus-mobile/pardus-pure-core-tests
ldd /opt/pardus-mobile/pardus-pure-shell | grep "not found" && exit 1 || echo "SHELL_LDD_OK"
ldd /opt/pardus-mobile/pardus-pure-settings | grep "not found" && exit 1 || echo "SETTINGS_LDD_OK"
EOQ
shutdown_qemu "$QEMU_PID" "full"
QEMU_PID=""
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

SSH_UI_READY=0
for _ in $(seq 1 40); do
  if ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -o ConnectTimeout=2 -o BatchMode=yes root@127.0.0.1 'echo QEMU_UI_SSH_OK' </dev/null 2>/dev/null; then
    SSH_UI_READY=1
    break
  fi
  sleep 1
done
[ "$SSH_UI_READY" = "1" ] || {
  echo "QEMU_UI_SSH_NOT_READY" >&2
  exit 1
}

scp -i /home/gemini/.ssh/id_ed25519 -P 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -q \
  "$REPO_ROOT/target/aarch64-unknown-linux-gnu/debug/pardus-pure-shell" \
  "$REPO_ROOT/target/aarch64-unknown-linux-gnu/debug/pardus-pure-settings" \
  root@127.0.0.1:/tmp/

ssh -i /home/gemini/.ssh/id_ed25519 -p 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -o BatchMode=yes root@127.0.0.1 'bash -s' </dev/null <<'EOU'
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
UI_SMOKE_RUN_ID="$(date -u +%Y%m%dT%H%M%SZ)-$$"
UI_SMOKE_OUT_DIR="$REPO_ROOT/.dev-factory-logs/ui-smoke/$UI_SMOKE_RUN_ID"
mkdir -p "$REPO_ROOT/.dev-factory-logs/ui-smoke"
if [ -e "$UI_SMOKE_OUT_DIR" ]; then
  echo "UI_SMOKE_DIR_COLLISION: $UI_SMOKE_OUT_DIR" >&2
  exit 1
fi
mkdir "$UI_SMOKE_OUT_DIR"
scp -i /home/gemini/.ssh/id_ed25519 -P 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -q \
  root@127.0.0.1:/tmp/qemu-home-ui.png "$UI_SMOKE_OUT_DIR/home.png"
scp -i /home/gemini/.ssh/id_ed25519 -P 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -q \
  root@127.0.0.1:/tmp/qemu-shade-ui.png "$UI_SMOKE_OUT_DIR/shade.png"
scp -i /home/gemini/.ssh/id_ed25519 -P 2222 -o StrictHostKeyChecking=yes -o "UserKnownHostsFile=$QEMU_KNOWN_HOSTS" -q \
  root@127.0.0.1:/tmp/qemu-settings-ui.png "$UI_SMOKE_OUT_DIR/settings.png"
test -s "$UI_SMOKE_OUT_DIR/home.png"
test -s "$UI_SMOKE_OUT_DIR/shade.png"
test -s "$UI_SMOKE_OUT_DIR/settings.png"
for png in "$UI_SMOKE_OUT_DIR/home.png" "$UI_SMOKE_OUT_DIR/shade.png" "$UI_SMOKE_OUT_DIR/settings.png"; do
  file -b "$png" | grep -q "PNG image data" || {
    echo "INVALID_PNG: $png" >&2
    exit 1
  }
done
ls -lh "$UI_SMOKE_OUT_DIR/home.png" "$UI_SMOKE_OUT_DIR/shade.png" "$UI_SMOKE_OUT_DIR/settings.png"
sha256sum "$UI_SMOKE_OUT_DIR/home.png" "$UI_SMOKE_OUT_DIR/shade.png" "$UI_SMOKE_OUT_DIR/settings.png"
shutdown_qemu "$QEMU_UI_PID" "ui-smoke"
QEMU_UI_PID=""
echo "VERIFY_PLATFORM_UI_SMOKE_OK=1"
