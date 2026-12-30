#!/usr/bin/env bash
set -euo pipefail

# Debian 13 (trixie) ARM64 rootfs + qcow2 builder for Pardus Mobile
# Note: default live mirror is not bit-for-bit reproducible; set DEBIAN_MIRROR
# to a pinned snapshot.debian.org URL for reproducible package selection.
DEBIAN_SUITE="${DEBIAN_SUITE:-trixie}"
DEBIAN_ARCH="${DEBIAN_ARCH:-arm64}"
DEBIAN_MIRROR="${DEBIAN_MIRROR:-http://deb.debian.org/debian}"
REPO_ROOT="${REPO_ROOT:-$(git -C "$(dirname "$0")/.." rev-parse --show-toplevel 2>/dev/null || pwd)}"
OUT_DIR="${OUT_DIR:-$REPO_ROOT/out/debian13-arm64-rootfs}"
IMG_SIZE_MB="${IMG_SIZE_MB:-2048}"
SSH_PUBKEY_FILE="${SSH_PUBKEY_FILE:-$HOME/.ssh/id_ed25519.pub}"

for cmd in mmdebstrap qemu-img mke2fs dpkg-query ssh-keygen unshare python3; do
  command -v "$cmd" >/dev/null 2>&1 || { echo "MISSING_DEP: $cmd" >&2; exit 1; }
done

test -r "$SSH_PUBKEY_FILE" || { echo "INVALID_SSH_PUBKEY_FILE: $SSH_PUBKEY_FILE" >&2; exit 1; }
ssh-keygen -lf "$SSH_PUBKEY_FILE" >/dev/null 2>&1 || { echo "INVALID_SSH_PUBKEY_FORMAT: $SSH_PUBKEY_FILE" >&2; exit 1; }

SHELL_BIN="${SHELL_BIN:-$REPO_ROOT/target/aarch64-unknown-linux-gnu/debug/pardus-pure-shell}"
SETTINGS_BIN="${SETTINGS_BIN:-$REPO_ROOT/target/aarch64-unknown-linux-gnu/debug/pardus-pure-settings}"
test -x "$SHELL_BIN" || { echo "MISSING_BIN: $SHELL_BIN" >&2; exit 1; }
test -x "$SETTINGS_BIN" || { echo "MISSING_BIN: $SETTINGS_BIN" >&2; exit 1; }

OUT_DIR="${OUT_DIR%/}"
if [ -e "$OUT_DIR" ] || [ -L "$OUT_DIR" ]; then
  echo "OUTPUT_DIR_EXISTS_REFUSING_OVERWRITE: $OUT_DIR" >&2
  exit 1
fi

PARENT_DIR="$(dirname "$OUT_DIR")"
mkdir -p "$PARENT_DIR"

STAGE_DIR=""
PUBLISH_TMP=""
RAW_TMP=""
cleanup() {
  if [ -n "$STAGE_DIR" ] && [ -d "$STAGE_DIR" ]; then rm -rf "$STAGE_DIR"; fi
  if [ -n "$RAW_TMP" ] && [ -f "$RAW_TMP" ]; then rm -f "$RAW_TMP"; fi
  if [ -n "$PUBLISH_TMP" ] && [ -d "$PUBLISH_TMP" ]; then rm -rf "$PUBLISH_TMP"; fi
}
trap cleanup EXIT

PUBLISH_TMP="$(mktemp -d "$PARENT_DIR/.$(basename "$OUT_DIR").staging.XXXXXX")"
chmod 755 "$PUBLISH_TMP"
RAW_TMP="$(mktemp "$PARENT_DIR/.$(basename "$OUT_DIR").raw.XXXXXX")"

ROOTFS_TAR="$PUBLISH_TMP/debian13-arm64-rootfs.tar"
MANIFEST="$PUBLISH_TMP/package-manifest.txt"
QCOW2_IMG="$PUBLISH_TMP/debian13-arm64.qcow2"

echo "=== [1/3] Bootstrapping Debian $DEBIAN_SUITE ($DEBIAN_ARCH) via mmdebstrap ==="
PKGS="systemd,systemd-sysv,udev,dbus,network-manager,phoc,libgtk-4-1,libgtk-layer-shell0,file,binutils,pipewire-pulse,openssh-server,grim,ca-certificates,iproute2"
mmdebstrap --format=tar --variant=minbase --arch="$DEBIAN_ARCH" --include="$PKGS" \
  "$DEBIAN_SUITE" "$ROOTFS_TAR" "$DEBIAN_MIRROR"

echo "=== [2/3] Injecting Pardus Mobile binaries, NM DHCP profile, SSH pubkey & manifest ==="
STAGE_DIR="$(mktemp -d)"
tar --exclude='./dev/*' -xf "$ROOTFS_TAR" -C "$STAGE_DIR"
mkdir -p "$STAGE_DIR/dev" "$STAGE_DIR/opt/pardus-mobile"
install -m 755 "$SHELL_BIN" "$STAGE_DIR/opt/pardus-mobile/"
install -m 755 "$SETTINGS_BIN" "$STAGE_DIR/opt/pardus-mobile/"

install -d -m 755 "$STAGE_DIR/etc/NetworkManager/system-connections"
cat > "$STAGE_DIR/etc/NetworkManager/system-connections/qemu-dhcp.nmconnection" <<'NM'
[connection]
id=qemu-dhcp
type=ethernet
autoconnect=true

[ipv4]
method=auto

[ipv6]
method=disabled
NM
chmod 600 "$STAGE_DIR/etc/NetworkManager/system-connections/qemu-dhcp.nmconnection"

install -d -m 700 "$STAGE_DIR/root/.ssh"
install -m 600 "$SSH_PUBKEY_FILE" "$STAGE_DIR/root/.ssh/authorized_keys"

dpkg-query --admindir="$STAGE_DIR/var/lib/dpkg" -W -f='${Package}\t${Version}\n' > "$MANIFEST"

echo "=== [3/3] Creating ext4 raw image & converting to qcow2 ==="
truncate -s "${IMG_SIZE_MB}M" "$RAW_TMP"
chmod 700 "$STAGE_DIR/root"
unshare -r mke2fs -t ext4 -d "$STAGE_DIR" -F "$RAW_TMP" >/dev/null
qemu-img convert -f raw -O qcow2 -c "$RAW_TMP" "$QCOW2_IMG"
qemu-img info "$QCOW2_IMG" >/dev/null
qemu-img check "$QCOW2_IMG" >/dev/null
rm -f "$RAW_TMP"; RAW_TMP=""

# Kernel-enforced atomic no-replace directory rename on same filesystem (renameat2 RENAME_NOREPLACE)
python3 - "$PUBLISH_TMP" "$OUT_DIR" <<'PY'
import ctypes, os, sys
libc = ctypes.CDLL("libc.so.6", use_errno=True)
AT_FDCWD = -100
RENAME_NOREPLACE = 1
rc = libc.renameat2(AT_FDCWD, os.fsencode(sys.argv[1]), AT_FDCWD, os.fsencode(sys.argv[2]), RENAME_NOREPLACE)
if rc != 0:
    err = ctypes.get_errno()
    sys.stderr.write(f"ATOMIC_PUBLISH_FAILED: errno={err} ({os.strerror(err)})\n")
    sys.exit(1)
PY
PUBLISH_TMP=""

test -f "$OUT_DIR/debian13-arm64.qcow2"
test -f "$OUT_DIR/package-manifest.txt"
test -f "$OUT_DIR/debian13-arm64-rootfs.tar"

ls -lh "$OUT_DIR/debian13-arm64.qcow2" "$OUT_DIR/package-manifest.txt"
wc -l "$OUT_DIR/package-manifest.txt"
sha256sum "$OUT_DIR/debian13-arm64.qcow2"
echo "BUILD_DEBIAN13_ARM64_ROOTFS_V6_OK=1"
