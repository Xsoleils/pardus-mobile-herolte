#!/usr/bin/env bash
# Reproducible Pardus Mobile 23 (yirmiuc, arm64, Debian 12 bookworm base, systemd 252 cgroup v1)
# + Phosh 0.28 + Halium-11 rootfs builder
# Target: Samsung Galaxy S7 Exynos (SM-G930F / herolte, Linux 3.18.140 Halium-11) on /dev/mmcblk0p3
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOTFS_ARG=""
DEVICE_PROFILE="${DEVICE_PROFILE:-samsung/herolte}"
DRY_RUN="${DRY_RUN:-0}"
CLEAN_BUILD="${CLEAN_BUILD:-0}"
PARDUS_MIRROR="${PARDUS_MIRROR:-http://depo.pardus.org.tr/pardus}"
DEBOOTSTRAP_SCRIPT="${DEBOOTSTRAP_SCRIPT:-/usr/share/debootstrap/scripts/bookworm}"
UT_VENDOR_IMG="${UT_VENDOR_IMG:-}"
UT_HALIUM_OVERLAY_DIR="${UT_HALIUM_OVERLAY_DIR:-}"
RUST_BIN_DIR="${RUST_BIN_DIR:-$REPO_ROOT/target/aarch64-unknown-linux-gnu/release}"

usage() {
    cat <<USAGE
Usage: $0 [OPTIONS] [ROOTFS]

Options:
  --profile <vendor/device>  Device profile under devices/ (default: samsung/herolte)
  --dry-run                  Validate profile, check firmware/binaries, render manifest, exit 0
  -h, --help                 Show this help message

Environment variables:
  DEVICE_PROFILE             Device profile ID (default: samsung/herolte)
  DRY_RUN=1                  Same as --dry-run
  RUST_BIN_DIR               Directory with aarch64 release binaries
  UT_VENDOR_IMG              Path to vendor.img (herolte)
  UT_HALIUM_OVERLAY_DIR      Path to /opt/halium-overlay tree (herolte)
USAGE
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --profile)
            if [ "$#" -lt 2 ]; then
                echo "ERROR: --profile requires a <vendor/device> argument." >&2
                exit 2
            fi
            DEVICE_PROFILE="$2"
            shift 2
            ;;
        --profile=*)
            DEVICE_PROFILE="${1#*=}"
            shift
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --)
            shift
            if [ "$#" -gt 0 ] && [ -z "$ROOTFS_ARG" ]; then
                ROOTFS_ARG="$1"
                shift
            fi
            break
            ;;
        -*)
            echo "ERROR: Unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
        *)
            if [ -n "$ROOTFS_ARG" ]; then
                echo "ERROR: Unexpected extra positional argument: $1" >&2
                exit 2
            fi
            ROOTFS_ARG="$1"
            shift
            ;;
    esac
done

ROOTFS="${ROOTFS_ARG:-/home/gemini/pardus23-mobile-build/rootfs}"
PROFILE_PATH="$REPO_ROOT/devices/$DEVICE_PROFILE/device.yaml"
VALIDATOR_SCRIPT="$REPO_ROOT/devices/common/scripts/validate-device-profile.py"
MANIFEST_SCRIPT="$REPO_ROOT/devices/common/scripts/render-build-manifest.py"

echo "=== [0/6] Validating device profile ($DEVICE_PROFILE) ==="
if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required for device-profile validation." >&2
    exit 1
fi
if [ ! -f "$PROFILE_PATH" ]; then
    echo "ERROR: Device profile not found: $PROFILE_PATH" >&2
    exit 1
fi
python3 "$VALIDATOR_SCRIPT" "$PROFILE_PATH"

SUPPORT_TIER="$(python3 -c 'import sys, yaml; d=yaml.safe_load(open(sys.argv[1], encoding="utf-8")); print(d["device"]["support_tier"])' "$PROFILE_PATH")"
OVERLAY_REQUIRED="$(python3 -c 'import sys, yaml; d=yaml.safe_load(open(sys.argv[1], encoding="utf-8")); print("1" if d["firmware"]["overlay_dir_required"] else "0")' "$PROFILE_PATH")"

if [ "$SUPPORT_TIER" != "physical-prototype" ] && [ "$DRY_RUN" != "1" ]; then
    echo "ERROR: Device profile '$DEVICE_PROFILE' has support_tier='$SUPPORT_TIER'. Virtual-profile full rootfs assembly is not implemented; run with DRY_RUN=1 (--dry-run) for static/dry-run validation." >&2
    exit 1
fi

MISSING_FIRMWARE=()
if [ "$DEVICE_PROFILE" = "samsung/herolte" ]; then
    if [ -n "$UT_VENDOR_IMG" ]; then
        if [ ! -f "$UT_VENDOR_IMG" ]; then
            echo "WARNING: UT_VENDOR_IMG=$UT_VENDOR_IMG does not exist." >&2
            MISSING_FIRMWARE+=("herolte-vendor-img (UT_VENDOR_IMG=$UT_VENDOR_IMG missing)")
        fi
    elif [ "$CLEAN_BUILD" = "1" ] || [ ! -f "$ROOTFS/var/lib/lxc/android/vendor.img" ]; then
        echo "INFO: UT_VENDOR_IMG not set and $ROOTFS/var/lib/lxc/android/vendor.img not present."
        MISSING_FIRMWARE+=("herolte-vendor-img (/var/lib/lxc/android/vendor.img; set UT_VENDOR_IMG)")
    fi
fi

if [ "$OVERLAY_REQUIRED" = "1" ]; then
    if [ -n "$UT_HALIUM_OVERLAY_DIR" ]; then
        if [ ! -d "$UT_HALIUM_OVERLAY_DIR" ]; then
            echo "WARNING: UT_HALIUM_OVERLAY_DIR=$UT_HALIUM_OVERLAY_DIR does not exist." >&2
            MISSING_FIRMWARE+=("halium-overlay (UT_HALIUM_OVERLAY_DIR=$UT_HALIUM_OVERLAY_DIR missing)")
        fi
    elif [ "$CLEAN_BUILD" = "1" ] || [ ! -d "$ROOTFS/opt/halium-overlay" ]; then
        echo "INFO: UT_HALIUM_OVERLAY_DIR not set and $ROOTFS/opt/halium-overlay not present."
        MISSING_FIRMWARE+=("halium-overlay (/opt/halium-overlay; set UT_HALIUM_OVERLAY_DIR)")
    fi
fi

echo "--- Profile feature status notices ($DEVICE_PROFILE) ---"
python3 - "$PROFILE_PATH" <<'PYEOF'
import sys
import yaml

with open(sys.argv[1], encoding="utf-8") as fh:
    data = yaml.safe_load(fh)

flagged = [
    (name, info.get("status", ""), info.get("notes", ""))
    for name, info in sorted(data.get("features", {}).items())
    if info.get("status") in ("unsupported", "blocked")
]
if not flagged:
    print("No unsupported or blocked features declared.")
else:
    for name, status, notes in flagged:
        print(f"FEATURE [{status.upper()}] {name}: {notes}")
PYEOF

RUST_BINS=(pardus-pure-shell pardus-pure-settings pardus-pure-files pardus-pure-calc)
PRESENT_RUST_BINS=()
MISSING_RUST_BINS=()
for bin in "${RUST_BINS[@]}"; do
    if [ -f "$RUST_BIN_DIR/$bin" ]; then
        PRESENT_RUST_BINS+=("$bin")
    else
        MISSING_RUST_BINS+=("$bin")
    fi
done
if [ "${#MISSING_RUST_BINS[@]}" -gt 0 ]; then
    echo "WARNING: Cross-compiled aarch64 Rust binaries missing in $RUST_BIN_DIR: ${MISSING_RUST_BINS[*]}. Run 'bash scripts/build-rust-arm64.sh' to build them." >&2
fi

if [ "$DRY_RUN" = "1" ]; then
    echo "=== DRY_RUN=1: Skipping root check, debootstrap, and chroot mutations ==="
    echo "Profile: $DEVICE_PROFILE (support_tier=$SUPPORT_TIER)"
    echo "Target rootfs path: $ROOTFS"
    echo "Detected Rust binaries (${#PRESENT_RUST_BINS[@]}/${#RUST_BINS[@]}): ${PRESENT_RUST_BINS[*]:-none}"
    echo "Missing firmware/overlay items: ${#MISSING_FIRMWARE[@]}"
    MANIFEST_ARGS=(--profile "$PROFILE_PATH" --dry-run --stdout)
    if [ "${#PRESENT_RUST_BINS[@]}" -gt 0 ]; then
        for bin in "${PRESENT_RUST_BINS[@]}"; do
            MANIFEST_ARGS+=(--installed-rust-binary "$bin")
        done
    fi
    if [ "${#MISSING_FIRMWARE[@]}" -gt 0 ]; then
        for fw in "${MISSING_FIRMWARE[@]}"; do
            MANIFEST_ARGS+=(--missing-firmware "$fw")
        done
    fi
    python3 "$MANIFEST_SCRIPT" "${MANIFEST_ARGS[@]}"
    echo "=== DRY_RUN COMPLETE: $DEVICE_PROFILE ==="
    exit 0
fi

if [ "$(id -u)" -ne 0 ]; then
    echo "Run as root (e.g., wsl -u root bash $0)" >&2
    exit 1
fi

echo "=== [1/6] Bootstrapping Pardus 23 (yirmiuc-deb, arm64, systemd 252) into $ROOTFS ==="
if [ "$CLEAN_BUILD" = "1" ] && [ -d "$ROOTFS" ]; then
    rm -rf "$ROOTFS"
fi
mkdir -p "$(dirname "$ROOTFS")"
if [ ! -f "$ROOTFS/etc/debian_version" ]; then
    debootstrap --arch=arm64 --variant=minbase \
        yirmiuc-deb "$ROOTFS" "$PARDUS_MIRROR" "$DEBOOTSTRAP_SCRIPT"
fi

echo "=== [2/6] Configuring Pardus 23 APT sources (yirmiuc + yirmiuc-deb + security) ==="
rm -f "$ROOTFS/etc/apt/sources.list.d/"* 2>/dev/null || true
cat > "$ROOTFS/etc/apt/sources.list" <<'EOF'
deb http://depo.pardus.org.tr/pardus yirmiuc main contrib non-free non-free-firmware
deb http://depo.pardus.org.tr/pardus yirmiuc-deb main contrib non-free non-free-firmware
deb http://depo.pardus.org.tr/guvenlik yirmiuc-deb main contrib non-free non-free-firmware
EOF

echo "=== [3/6] Mounting chroot virtual filesystems ==="
mount --bind /dev "$ROOTFS/dev" || true
mount --bind /dev/pts "$ROOTFS/dev/pts" || true
mount -t proc proc "$ROOTFS/proc" || true
mount -t sysfs sys "$ROOTFS/sys" || true
cp -f /etc/resolv.conf "$ROOTFS/etc/resolv.conf"

cleanup() {
    umount -lf "$ROOTFS/dev/pts" 2>/dev/null || true
    umount -lf "$ROOTFS/dev" 2>/dev/null || true
    umount -lf "$ROOTFS/proc" 2>/dev/null || true
    umount -lf "$ROOTFS/sys" 2>/dev/null || true
}
trap cleanup EXIT

echo "=== [4/6] Installing Pardus 23 base, Halium-11 (Droidian bookworm), Phosh & herolte fixes ==="
chroot "$ROOTFS" /usr/bin/env DEBIAN_FRONTEND=noninteractive bash -e <<'CHROOT'
rm -rf /var/lib/apt/lists/*
apt-get update
apt-get install -y -f
apt-get install -y --no-install-recommends perl ca-certificates pardus-archive-keyring
dpkg --configure -a

cat > /etc/apt/sources.list <<'EOF'
deb http://depo.pardus.org.tr/pardus yirmiuc main contrib non-free non-free-firmware
deb http://depo.pardus.org.tr/pardus yirmiuc-deb main contrib non-free non-free-firmware
deb http://depo.pardus.org.tr/guvenlik yirmiuc-deb main contrib non-free non-free-firmware
EOF

cat > /etc/apt/sources.list.d/droidian-halium.list <<'EOF'
deb https://production.repo.droidian.org/ bookworm main
EOF

cat > /etc/apt/preferences.d/99-pardus-halium.pref <<'EOF'
Package: *
Pin: origin production.repo.droidian.org
Pin-Priority: 400

Package: adaptation-hybris* libhybris* *hybris* lxc-android* halium-* droidian-* bluebinder* libgbinder* libgrilio* libmce-glib* libwspcodec* ofono* libwlroots* phoc* phosh* libfeedback* feedbackd* libgmobile* pulseaudio* libpulse* udev-config-hybris* sensorfw* hadess-sensorfw-proxy* timekeeper*
Pin: origin production.repo.droidian.org
Pin-Priority: 900
EOF

apt-get update
apt-get install -y --no-install-recommends \
    systemd systemd-sysv dbus udev kmod iproute2 iputils-ping \
    locales tzdata sudo curl wget gnupg \
    openssh-server network-manager bluez rfkill lxc \
    pulseaudio pulseaudio-utils pulseaudio-module-bluetooth alsa-utils \
    pardus-software pardus-about pardus-power-manager \
    fonts-dejavu-core fonts-noto-core

apt-get install -y --no-install-recommends \
    adaptation-hybris droidian-quirks-api30 timekeeper bluebinder \
    pulseaudio-config-droid pulseaudio-modules-droid-jb2q pulseaudio-modules-droid-hidl \
    ofono ofono-ril-binder-plugin ofono-config-ril-binder ofono-scripts \
    adaptation-hybris-phosh hybris-usb \
    phosh phoc squeekboard wlsunset wlr-randr evtest libinput-tools \
    gnome-calls chatty kgx nautilus \
    python3-gi python3-gi-cairo gir1.2-gtk-3.0 gir1.2-gtklayershell-0.1 libgtk-layer-shell0

# Ensure Pardus 23 Mobile os-release identity
cat > /etc/os-release <<'OSREL'
PRETTY_NAME="Pardus GNU/Linux 23 (yirmiuc) Mobile"
NAME="Pardus GNU/Linux"
VERSION_ID="23"
VERSION="23 (yirmiuc)"
VERSION_CODENAME=yirmiuc
ID=pardus
ID_LIKE=debian
HOME_URL="https://www.pardus.org.tr/"
OSREL

# Turkish locale & timezone
sed -i 's/^# *tr_TR.UTF-8/tr_TR.UTF-8/' /etc/locale.gen
sed -i 's/^# *en_US.UTF-8/en_US.UTF-8/' /etc/locale.gen
locale-gen
update-locale LANG=tr_TR.UTF-8
ln -sf /usr/share/zoneinfo/Europe/Istanbul /etc/localtime
echo "Europe/Istanbul" > /etc/timezone
echo "pardus-mobile" > /etc/hostname

# Non-colliding Android groups (avoid duplicate UID 1000 'system' colliding with 'pardus')
ensure_android_group() {
    local grp="$1"
    local gid="$2"
    if ! getent group "$grp" >/dev/null 2>&1; then
        if ! getent group "$gid" >/dev/null 2>&1; then
            groupadd -g "$gid" "$grp"
        else
            groupadd "$grp"
        fi
    fi
}

ensure_android_group radio 1001
ensure_android_group graphics 1003
ensure_android_group android_input 1004
ensure_android_group camera 1006
ensure_android_group drmrpc 1026
ensure_android_group mediacodec 1046
ensure_android_group cameraserver 1047

# Create user 'pardus' (UID 1000) and force password change on first login
if ! id pardus >/dev/null 2>&1; then
    useradd -m -u 1000 -s /bin/bash -G sudo,video,audio,input,plugdev,netdev,render,android_input,graphics,radio,camera pardus
    echo "pardus:pardus" | chpasswd
    chage -d 0 pardus
    passwd -l root
else
    usermod -aG sudo,video,audio,input,plugdev,netdev,render,android_input,graphics,radio,camera pardus
fi

mkdir -p /home/pardus/.ssh
chmod 0700 /home/pardus/.ssh
if [ -f /home/pardus/.ssh/authorized_keys ]; then
    chmod 0600 /home/pardus/.ssh/authorized_keys
fi
chown -R 1000:1000 /home/pardus

# Self-contained userdata & systemd-delegated Android mount markers (keeps UT sda18 untouched)
touch /.writable_image /.pardus_self_userdata /.pardus_systemd_android_mount
mkdir -p /var/lib/pardus-userdata/android-data \
         /var/lib/pardus-userdata/system-data \
         /var/lib/pardus-userdata/user-data \
         /var/lib/pardus-userdata/cache

# fstab with passno 0 (initramfs runs e2fsck -p before mounting rw)
cat > /etc/fstab <<'EOF'
# Pardus Mobile 23 (yirmiuc) on Samsung Galaxy S7 (herolte)
/dev/mmcblk0p3  /  ext4  defaults,noatime  0  0
EOF

# SSH config (key-only root login, disable password authentication by default)
mkdir -p /etc/ssh/sshd_config.d
cat > /etc/ssh/sshd_config.d/99-pardus-mobile.conf <<'EOF'
PermitRootLogin prohibit-password
PasswordAuthentication no
EOF

# Override phosh user to pardus
mkdir -p /etc/systemd/system/phosh.service.d
cat > /etc/systemd/system/phosh.service.d/99-pardus-user.conf <<'EOF'
[Service]
User=pardus
EOF

# Override Droidian 10-selinux.conf (avoid 0-byte libselinux_stubs.so LD_PRELOAD trap)
mkdir -p /etc/systemd/system/android-mount.service.d
cat > /etc/systemd/system/android-mount.service.d/10-selinux.conf <<'EOF'
[Service]
ExecStartPost=
EOF

# Unblock graphical.target when Android Bluetooth HAL .rc is masked to /dev/null
mkdir -p /etc/systemd/system/bluebinder.service.d
cat > /etc/systemd/system/bluebinder.service.d/10-herolte-boot.conf <<'EOF'
[Unit]
After=android-mount.service lxc@android.service
ConditionFileNotEmpty=/android/vendor/etc/init/android.hardware.bluetooth@1.0-service.rc

[Service]
TimeoutStartSec=10
Restart=on-failure
RestartSec=5s
EOF
chmod 0755 /etc/systemd/system/bluebinder.service.d
chmod 0644 /etc/systemd/system/bluebinder.service.d/10-herolte-boot.conf

# Samsung Galaxy S7 (herolte) BCM4359 Bluetooth UART (/dev/ttySAC1) 3 Mbps attach helper
# (Kernel 3.18.140 has CONFIG_BACKPORT_BT_HCIUART_BCM=y without CONFIG_BACKPORT_BT_HCIVHCI)
mkdir -p /usr/local/bin
cat > /usr/local/bin/herolte-bt-attach <<'BT_EOF'
#!/usr/bin/env python3
"""Attach Samsung Galaxy S7 (herolte) BCM4359 Bluetooth UART (/dev/ttySAC1) at 3 Mbps."""

import fcntl
import os
import select
import signal
import socket
import struct
import sys
import termios
import time

TTY_DEV = "/dev/ttySAC1"
FW_CANDIDATES = (
    "/android/vendor/firmware/bcm4359C0_semco.hcd",
    "/android/vendor/firmware/bcm4359C0_murata.hcd",
)
BDADDR_FILE = "/android/efs/bluetooth/bt_addr"
RFKILL_STATE = "/sys/class/rfkill/rfkill0/state"

TIOCSETD = 0x5423
N_HCI = 15
HCIUARTSETPROTO = 0x400455C8
HCI_UART_H4 = 0


def sd_notify(msg: str) -> None:
    addr = os.environ.get("NOTIFY_SOCKET")
    if not addr:
        return
    if addr.startswith("@"):
        addr = "\0" + addr[1:]
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as sock:
        sock.sendto(msg.encode("utf-8"), addr)


def set_baud(fd: int, baud_const: int) -> None:
    attrs = termios.tcgetattr(fd)
    attrs[0] = 0
    attrs[1] = 0
    attrs[2] = termios.CS8 | termios.CLOCAL | termios.CREAD | termios.CRTSCTS
    attrs[3] = 0
    attrs[4] = baud_const
    attrs[5] = baud_const
    termios.tcsetattr(fd, termios.TCSANOW, attrs)


def read_evt(fd: int, timeout: float = 2.0) -> bytes:
    buf = bytearray()
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        rem = max(0.05, deadline - time.monotonic())
        r, _, _ = select.select([fd], [], [], rem)
        if not r:
            continue
        chunk = os.read(fd, 256)
        if not chunk:
            continue
        buf.extend(chunk)
        if len(buf) >= 3 and buf[0] == 0x04:
            need = 3 + buf[2]
            if len(buf) >= need:
                return bytes(buf[:need])
    raise TimeoutError(f"HCI event timeout, partial={buf.hex()}")


def hci_cmd(fd: int, opcode: int, payload: bytes = b"") -> bytes:
    pkt = struct.pack("<BHB", 0x01, opcode, len(payload)) + payload
    os.write(fd, pkt)
    evt = read_evt(fd)
    if evt[1] != 0x0E or len(evt) < 7 or evt[6] != 0x00:
        raise RuntimeError(f"HCI cmd 0x{opcode:04x} failed: {evt.hex()}")
    return evt


def reset_rfkill() -> None:
    if os.path.exists(RFKILL_STATE):
        with open(RFKILL_STATE, "w", encoding="ascii") as f:
            f.write("0\n")
        time.sleep(0.4)
        with open(RFKILL_STATE, "w", encoding="ascii") as f:
            f.write("1\n")
        time.sleep(0.8)


def main() -> int:
    fw_path = next((p for p in FW_CANDIDATES if os.path.exists(p)), None)
    if not fw_path:
        print("BCM4359 firmware .hcd not found under /android/vendor/firmware", file=sys.stderr)
        return 1

    reset_rfkill()
    fd = os.open(TTY_DEV, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
    try:
        set_baud(fd, termios.B115200)
        termios.tcflush(fd, termios.TCIOFLUSH)

        hci_cmd(fd, 0x0C03)
        hci_cmd(fd, 0xFC2E)
        time.sleep(0.05)

        with open(fw_path, "rb") as f:
            fw = f.read()
        pos = 0
        while pos < len(fw):
            opcode, plen = struct.unpack_from("<HB", fw, pos)
            pos += 3
            payload = fw[pos : pos + plen]
            pos += plen
            hci_cmd(fd, opcode, payload)

        time.sleep(0.25)
        hci_cmd(fd, 0x0C03)

        if os.path.exists(BDADDR_FILE):
            with open(BDADDR_FILE, "r", encoding="ascii") as f:
                addr_s = f.read().strip()
            parts = addr_s.split(":")
            if len(parts) == 6:
                bdaddr = bytes(int(x, 16) for x in reversed(parts))
                hci_cmd(fd, 0xFC01, bdaddr)

        hci_cmd(fd, 0xFC18, struct.pack("<HI", 0, 3000000))
        set_baud(fd, termios.B3000000)
        time.sleep(0.05)
        hci_cmd(fd, 0x0C03)

        fcntl.ioctl(fd, TIOCSETD, struct.pack("i", N_HCI))
        fcntl.ioctl(fd, HCIUARTSETPROTO, HCI_UART_H4)
    except Exception:
        os.close(fd)
        raise

    running = True

    def stop_handler(_sig: int, _frame: object) -> None:
        nonlocal running
        running = False

    signal.signal(signal.SIGTERM, stop_handler)
    signal.signal(signal.SIGINT, stop_handler)
    sd_notify("READY=1\nSTATUS=BCM4359 hci0 attached on /dev/ttySAC1 at 3000000 baud\n")

    while running:
        signal.pause()

    os.close(fd)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
BT_EOF
chmod 0755 /usr/local/bin/herolte-bt-attach

cat > /etc/systemd/system/herolte-bluetooth.service <<'EOF'
[Unit]
Description=Samsung Galaxy S7 (herolte) BCM4359 Bluetooth UART Attach
After=android-mount.service systemd-rfkill.service
Wants=android-mount.service
Before=bluetooth.service
ConditionPathExists=/dev/ttySAC1

[Service]
Type=notify
NotifyAccess=main
ExecStart=/usr/local/bin/herolte-bt-attach
Restart=on-failure
RestartSec=3s
TimeoutStartSec=20

[Install]
WantedBy=bluetooth.target
WantedBy=multi-user.target
EOF
chmod 0644 /etc/systemd/system/herolte-bluetooth.service

# Wait for sensorfwd Hybris sensor manager initialization before starting iio-sensor-proxy
mkdir -p /etc/systemd/system/iio-sensor-proxy.service.d
cat > /etc/systemd/system/iio-sensor-proxy.service.d/20-wait-sensorfwd-hybris.conf <<'EOF'
[Service]
ExecStartPre=/bin/sh -c 'i=0; while [ "$i" -lt 30 ]; do if gdbus call --system --dest com.nokia.SensorService --object-path /SensorManager --method local.SensorManager.pluginAvailable orientationsensor 2>/dev/null | grep -q true; then exit 0; fi; i=$((i+1)); sleep 0.5; done; exit 0'
EOF
chmod 0755 /etc/systemd/system/iio-sensor-proxy.service.d
chmod 0644 /etc/systemd/system/iio-sensor-proxy.service.d/20-wait-sensorfwd-hybris.conf

# Mobile power key handling (short press handled by compositor/shell, long press powers off)
mkdir -p /etc/systemd/logind.conf.d
cat > /etc/systemd/logind.conf.d/10-mobile.conf <<'EOF'
[Login]
HandlePowerKey=ignore
HandlePowerKeyLongPress=poweroff
EOF
chmod 0755 /etc/systemd/logind.conf.d
chmod 0644 /etc/systemd/logind.conf.d/10-mobile.conf

# Turkish Q (tr) and Turkish F (tr+f) Squeekboard OSK layouts + default GSettings sources
mkdir -p /home/pardus/.local/share/squeekboard/keyboards
cat > /home/pardus/.local/share/squeekboard/keyboards/tr.yaml <<'YAML'
---
outlines:
    default:   { width: 29.5, height: 52 }
    altline:   { width: 42,   height: 52 }
    wide:      { width: 58,   height: 52 }
    spaceline: { width: 120,  height: 52 }
    special:   { width: 38,   height: 52 }

views:
    base:
        - "q w e r t y u ı o p ğ ü"
        - "a s d f g h j k l ş i"
        - "Shift_L   z x c v b n m ö ç  BackSpace"
        - "show_numbers preferences space comma period Return"
    upper:
        - "Q W E R T Y U I O P Ğ Ü"
        - "A S D F G H J K L Ş İ"
        - "Shift_L   Z X C V B N M Ö Ç  BackSpace"
        - "show_numbers preferences space comma period Return"
    numbers:
        - "1 2 3 4 5 6 7 8 9 0"
        - "@ # ₺ % & - _ + ( )"
        - "show_symbols   , \" ' colon ; ! ?  BackSpace"
        - "show_letters preferences space comma period Return"
    symbols:
        - "~ ` | · √ π τ ÷ × ¶"
        - "© ® £ € ¥ ^ ° * { }"
        - "show_numbers_from_symbols   \\ / < > = [ ]  BackSpace"
        - "show_letters preferences space comma period Return"

buttons:
    Shift_L:
        action:
            locking:
                lock_view: "upper"
                unlock_view: "base"
        outline: "altline"
        icon: "key-shift"
    BackSpace:
        outline: "altline"
        icon: "edit-clear-symbolic"
        action: erase
    preferences:
        action: show_prefs
        outline: "special"
        icon: "keyboard-mode-symbolic"
    show_numbers:
        action:
            set_view: "numbers"
        outline: "wide"
        label: "123"
    show_numbers_from_symbols:
        action:
            set_view: "numbers"
        outline: "altline"
        label: "123"
    show_letters:
        action:
            set_view: "base"
        outline: "wide"
        label: "ABC"
    show_symbols:
        action:
            set_view: "symbols"
        outline: "altline"
        label: "*/="
    comma:
        outline: "special"
        text: ","
    period:
        outline: "special"
        text: "."
    space:
        outline: "spaceline"
        text: " "
    Return:
        outline: "wide"
        icon: "key-enter"
        keysym: "Return"
    colon:
        text: ":"
    "ı": { text: "ı" }
    "İ": { text: "İ" }
    "ğ": { text: "ğ" }
    "Ğ": { text: "Ğ" }
    "ü": { text: "ü" }
    "Ü": { text: "Ü" }
    "ş": { text: "ş" }
    "Ş": { text: "Ş" }
    "ö": { text: "ö" }
    "Ö": { text: "Ö" }
    "ç": { text: "ç" }
    "Ç": { text: "Ç" }
    "₺": { text: "₺" }
YAML

sed -e 's/q w e r t y u ı o p ğ ü/f g ğ ı o d r n h p q w/' \
    -e 's/a s d f g h j k l ş i/u i e a ü t k m l y ş/' \
    -e 's/z x c v b n m ö ç/j ö v c ç z s b x/' \
    -e 's/Q W E R T Y U I O P Ğ Ü/F G Ğ I O D R N H P Q W/' \
    -e 's/A S D F G H J K L Ş İ/U İ E A Ü T K M L Y Ş/' \
    -e 's/Z X C V B N M Ö Ç/J Ö V C Ç Z S B X/' \
    /home/pardus/.local/share/squeekboard/keyboards/tr.yaml \
    > /home/pardus/.local/share/squeekboard/keyboards/tr+f.yaml

sed -e 's/default:   { width: 29.5, height: 52 }/default:   { width: 54,  height: 36 }/' \
    -e 's/altline:   { width: 42,   height: 52 }/altline:   { width: 78,  height: 36 }/' \
    -e 's/wide:      { width: 58,   height: 52 }/wide:      { width: 100, height: 36 }/' \
    -e 's/spaceline: { width: 120,  height: 52 }/spaceline: { width: 220, height: 36 }/' \
    -e 's/special:   { width: 38,   height: 52 }/special:   { width: 64,  height: 36 }/' \
    /home/pardus/.local/share/squeekboard/keyboards/tr.yaml \
    > /home/pardus/.local/share/squeekboard/keyboards/tr_wide.yaml

sed -e 's/default:   { width: 29.5, height: 52 }/default:   { width: 54,  height: 36 }/' \
    -e 's/altline:   { width: 42,   height: 52 }/altline:   { width: 78,  height: 36 }/' \
    -e 's/wide:      { width: 58,   height: 52 }/wide:      { width: 100, height: 36 }/' \
    -e 's/spaceline: { width: 120,  height: 52 }/spaceline: { width: 220, height: 36 }/' \
    -e 's/special:   { width: 38,   height: 52 }/special:   { width: 64,  height: 36 }/' \
    /home/pardus/.local/share/squeekboard/keyboards/tr+f.yaml \
    > /home/pardus/.local/share/squeekboard/keyboards/tr+f_wide.yaml
chown -R 1000:1000 /home/pardus/.local

cat > /usr/share/glib-2.0/schemas/99-pardus-mobile.gschema.override <<'EOF'
[org.gnome.desktop.input-sources]
sources=[('xkb', 'tr'), ('xkb', 'tr+f')]
EOF
glib-compile-schemas /usr/share/glib-2.0/schemas

# Early framebuffer AyYildiz boot splash (guarded against post-hwcomposer sysmmu panic)
cat > /etc/systemd/system/pardus-boot-splash.service <<'EOF'
[Unit]
Description=Pardus Mobile Early Framebuffer Splash (AyYildiz)
DefaultDependencies=no
After=local-fs.target
Before=android-service@hwcomposer.service pardus-mobile.service display-manager.service
ConditionPathExists=/dev/fb0

[Service]
Type=oneshot
TimeoutStartSec=5
ExecStart=/usr/local/bin/pardus-splash --mode fb0

[Install]
WantedBy=sysinit.target
EOF
chmod 0644 /etc/systemd/system/pardus-boot-splash.service

# Phoc compositor output scaling for herolte (1440x2560 @ scale 3)
mkdir -p /etc/phosh
cat > /etc/phosh/phoc.ini <<'EOF'
#[core]
#xwayland=false

#[output:DSI-1]
#scale = 2

[output:HWCOMPOSER-1]
scale = 3

[output:Virtual-1]
# For the x86 VM using QXL to get a phone like geometry
modeline = 87.25  720 776 848 976  1440 1443 1453 1493 -hsync +vsync
mode = 720x1440
scale = 2

[output:X11-1]
mode = 360x720
#rotate = 90
#scale = 1

[output:WL-1]
mode = 360x720
#rotate = 90
#scale = 1

[output:HEADLESS-1]
mode = 720x1440
#rotate = 90
scale = 2

[output:HWCOMPOSER-2]
scale = 3
EOF
chmod 0644 /etc/phosh/phoc.ini

# Pardus Mobile Shell session & shutdown Wayland splash
cat > /usr/local/bin/pardus-mobile-launch <<'EOF'
#!/bin/sh
/usr/local/bin/pardus-splash --mode wayland --duration 1.3 --message "Pardus Mobile 23 Başlatılıyor..." >/dev/null 2>&1 &
if [ -x /usr/bin/pardus-pure-shell ]; then
    exec /usr/bin/pardus-pure-shell
fi
exec /usr/bin/pardus-mobile-shell
EOF
chmod 0755 /usr/local/bin/pardus-mobile-launch

cat > /usr/bin/pardus-mobile-session <<'EOF'
#!/bin/sh
export XDG_CURRENT_DESKTOP=PardusMobile:GNOME
export XDG_SESSION_TYPE=wayland
export QT_QPA_PLATFORM=wayland
export GDK_BACKEND=wayland
export MOZ_ENABLE_WAYLAND=1
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
[ -n "$WLR_BACKENDS" ] || WLR_BACKENDS=hwcomposer,libinput
export WLR_BACKENDS
exec /usr/bin/phoc -X -C /etc/phosh/phoc.ini -E "env LD_PRELOAD=/usr/lib/aarch64-linux-gnu/libgtk-layer-shell.so.0 dbus-run-session -- /usr/local/bin/pardus-mobile-launch"
EOF
chmod 0755 /usr/bin/pardus-mobile-session

cat > /etc/systemd/system/pardus-mobile.service <<'EOF'
[Unit]
Description=Pardus Mobile Shell (Native Wayland Smartphone UI)
Conflicts=getty@tty1.service
After=systemd-user-sessions.service lxc@android.service android-service@hwcomposer.service dbus.socket
Requires=android-service@hwcomposer.service
Wants=dbus.socket
Before=graphical.target
ConditionPathExists=/dev/tty0

[Service]
Environment=LANG=tr_TR.UTF-8
Environment=WLR_BACKENDS=hwcomposer,libinput
Environment=EGL_PLATFORM=hwcomposer
Environment=WLR_HWC_SKIP_VERSION_CHECK=1
ExecStart=/usr/bin/pardus-mobile-session
TimeoutStartSec=30
User=pardus
PAMName=login
WorkingDirectory=~
Restart=always
RestartSec=3s
TTYPath=/dev/tty7
TTYReset=yes
TTYVHangup=yes
TTYVTDisallocate=yes
StandardInput=tty-fail
StandardOutput=journal
StandardError=journal
UtmpIdentifier=tty7
UtmpMode=user

[Install]
WantedBy=graphical.target
EOF
chmod 0644 /etc/systemd/system/pardus-mobile.service

mkdir -p /etc/systemd/system/pardus-mobile.service.d
cat > /etc/systemd/system/pardus-mobile.service.d/20-splash-shutdown.conf <<'EOF'
[Service]
TimeoutStopSec=5
ExecStop=/usr/local/bin/pardus-splash --shutdown-guard --mode wayland --duration 1.5 --message "Sistem kapatılıyor..."
EOF
chmod 0755 /etc/systemd/system/pardus-mobile.service.d
chmod 0644 /etc/systemd/system/pardus-mobile.service.d/20-splash-shutdown.conf

# Deterministic hwcomposer HAL service name for herolte vendor.img
mkdir -p /etc/systemd/system/android-service@hwcomposer.service.d
cat > /etc/systemd/system/android-service@hwcomposer.service.d/10-herolte-name.conf <<'EOF'
[Service]
Environment=ANDROID_SERVICE=vendor.hwcomposer-2-1
EOF

# Persistent journald logging onto mmcblk0p3
mkdir -p /etc/systemd/journald.conf.d
cat > /etc/systemd/journald.conf.d/99-persistent.conf <<'EOF'
[Journal]
Storage=persistent
SyncIntervalSec=5s
EOF

# Keep NetworkManager from stripping static RNDIS IP (10.15.19.82/24)
mkdir -p /etc/NetworkManager/conf.d
cat > /etc/NetworkManager/conf.d/99-unmanaged-usb.conf <<'EOF'
[keyfile]
unmanaged-devices=interface-name:rndis0;interface-name:usb0
EOF

# Exynos 8890 / herolte udev rules (0600 root:root on video*/v4l-subdev* prevents fimc-is2 panic)
mkdir -p /etc/udev/rules.d
cat > /etc/udev/rules.d/70-exynos8890.rules <<'EOF'
# Exynos8890 / Galaxy S7 (herolte) udev rules for Pardus Mobile 23
# Adapted from UT 70-exynos8890.rules (no duplicate UID 1000 user 'system';
# mali0/ion/ump/fimg2d/binders/ashmem 0666; video*/v4l-subdev* strictly 0600 root:root)

ACTION=="add", KERNEL=="mali0", OWNER="root", GROUP="root", MODE="0666"
ACTION=="add", KERNEL=="ion", OWNER="root", GROUP="root", MODE="0666"
ACTION=="add", KERNEL=="ump", OWNER="root", GROUP="graphics", MODE="0666"
ACTION=="add", KERNEL=="exynos-mem", OWNER="root", GROUP="graphics", MODE="0660"
ACTION=="add", KERNEL=="video0", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video1", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video2", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video3", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video20", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="media0", OWNER="root", GROUP="camera", MODE="0660"
ACTION=="add", KERNEL=="media1", OWNER="root", GROUP="graphics", MODE="0660"
ACTION=="add", KERNEL=="v4l-subdev0", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev1", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev2", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev3", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev4", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev5", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev6", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev7", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev8", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev9", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev10", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev11", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev12", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev13", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev14", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev15", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev16", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev17", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev18", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev19", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev20", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev21", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="v4l-subdev32", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video23", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video26", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video24", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video27", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video29", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video30", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video31", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video50", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video51", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="m2m1shot_scaler0", OWNER="root", GROUP="graphics", MODE="0660"
ACTION=="add", KERNEL=="m2m1shot_scaler1", OWNER="root", GROUP="cameraserver", MODE="0660"
ACTION=="add", KERNEL=="video55", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="fimg2d", OWNER="root", GROUP="graphics", MODE="0666"
ACTION=="add", KERNEL=="i2c-2", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="HPD", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="video6", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video7", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video8", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video9", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video101", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video102", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video103", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video104", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video105", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video106", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video109", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video110", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video111", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video112", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video120", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video121", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video122", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video130", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video131", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video132", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video140", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video141", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video142", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video150", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video151", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video152", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video160", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video161", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video170", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video171", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video172", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video173", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video174", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video180", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video210", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video211", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video212", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video213", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video214", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video215", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video216", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video217", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video218", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video219", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video220", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video221", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video222", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video223", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video224", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video225", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video227", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="video231", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="media2", OWNER="root", GROUP="video", MODE="0660"
ACTION=="add", KERNEL=="m2m1shot_jpeg", OWNER="root", GROUP="video", MODE="0660"
ACTION=="add", KERNEL=="video12", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="seiren", OWNER="root", GROUP="audio", MODE="0660"
ACTION=="add", KERNEL=="umts_dm0", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="umts_router", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="umts_boot0", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="umts_ipc0", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="umts_ipc1", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="umts_rfs0", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="block/platform/155a0000.ufs/by-name/RADIO", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="block/platform/155a0000.ufs/by-name/CP_DEBUG", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="umts*", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="umts_csd", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="smd4", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="ssp_sensorhub", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="batch_io", OWNER="root", GROUP="root", MODE="0600"
ACTION=="add", KERNEL=="iio:device*", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="bbd_sensor", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="bbd_control", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="bbd_packet", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="bbd_reliable", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="bbd_sio", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="bbd_patch", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="ttyBCM*", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="ovr*", OWNER="root", GROUP="root", MODE="0664"
ACTION=="add", KERNEL=="tvr*", OWNER="root", GROUP="root", MODE="0664"
ACTION=="add", KERNEL=="power_on_alarm", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="rtc0", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="ttySAC0", OWNER="root", GROUP="radio", MODE="0660"
ACTION=="add", KERNEL=="mobicore", OWNER="root", GROUP="root", MODE="0700"
ACTION=="add", KERNEL=="mobicore-user", OWNER="root", GROUP="root", MODE="0666"
ACTION=="add", KERNEL=="s5p-smem", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="vfsspi", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="esfp0", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="goodix_fp", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="qbt2000_fd", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="qbt2000_ipc", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="qbtspi", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="ttyGS*", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="block/platform/155a0000.ufs/by-name/PERSISTENT", OWNER="root", GROUP="root", MODE="0660"
ACTION=="add", KERNEL=="block/platform/155a0000.ufs/by-name/STEADY", OWNER="root", GROUP="root", MODE="0660"

# fix binders
ACTION=="add", KERNEL=="hwbinder", OWNER="root", GROUP="root", MODE="0666"
ACTION=="add", KERNEL=="vndbinder", OWNER="root", GROUP="root", MODE="0666"

# anbox/waydroid binders
ACTION=="add", KERNEL=="anbox-binder", OWNER="root", GROUP="root", MODE="0666"
ACTION=="add", KERNEL=="anbox-hwbinder", OWNER="root", GROUP="root", MODE="0666"
ACTION=="add", KERNEL=="anbox-vndbinder", OWNER="root", GROUP="root", MODE="0666"

# Halium binders & ashmem (0666 for libhybris/phosh)
ACTION=="add", KERNEL=="binder", OWNER="root", GROUP="root", MODE="0666"
ACTION=="add", KERNEL=="ashmem", OWNER="root", GROUP="root", MODE="0666"

# Input & touchscreen (sec_ts) accessible to input group & logind uaccess
ACTION=="add", SUBSYSTEM=="input", KERNEL=="event[0-9]*", OWNER="root", GROUP="input", MODE="0660", TAG+="uaccess"
ACTION=="add", SUBSYSTEM=="input", KERNEL=="event[0-9]*", ATTRS{name}=="sec_ts", ENV{ID_INPUT}="1", ENV{ID_INPUT_TOUCHSCREEN}="1", GROUP="input", MODE="0660", TAG+="uaccess"
ACTION=="add", KERNEL=="uhid", OWNER="root", GROUP="root", MODE="0660"
EOF
chmod 0644 /etc/udev/rules.d/70-exynos8890.rules

cat > /etc/udev/rules.d/99-exynos8890-fimc-lock.rules <<'EOF'
# Block broken Exynos 8890 fimc-is2 VIDIOC_ENUMINPUT infinite loop from user apps
SUBSYSTEM=="video4linux", KERNEL=="video[0-9]*|v4l-subdev[0-9]*", TAG-="uaccess", OWNER="root", GROUP="root", MODE="0600"
EOF
chmod 0644 /etc/udev/rules.d/99-exynos8890-fimc-lock.rules

# usb-tethering systemd drop-in & Samsung S7 RNDIS helper (accounts for 12s usb_notify delay)
mkdir -p /etc/systemd/system/usb-tethering.service.d
cat > /etc/systemd/system/usb-tethering.service.d/10-herolte-delay.conf <<'EOF'
[Unit]
After=local-fs.target

[Service]
Type=notify
Restart=on-failure
RestartSec=3s
EOF
chmod 0644 /etc/systemd/system/usb-tethering.service.d/10-herolte-delay.conf

cat > /usr/bin/usb-tethering <<'USB_EOF'
#!/usr/bin/env bash
set -euo pipefail

ANDROID_USB="/sys/class/android_usb/android0"

write_sysfs() {
    local path="$1"
    local val="$2"
    if [ -w "$path" ]; then
        printf '%s' "$val" > "$path"
    fi
}

# Wait past S7 usb_notify 12-second booting_delay
while true; do
    uptime_int="$(awk '{print int($1)}' /proc/uptime 2>/dev/null || echo 0)"
    if [ "$uptime_int" -ge 13 ]; then
        break
    fi
    sleep 0.5
done

# Wait up to 25s for android_usb gadget sysfs
waited=0
while [ ! -d "$ANDROID_USB" ] && [ "$waited" -lt 50 ]; do
    sleep 0.5
    waited=$((waited + 1))
done

if [ ! -d "$ANDROID_USB" ]; then
    echo "usb-tethering: $ANDROID_USB not found" >&2
    exit 1
fi

SERIAL="pardus-herolte"
if [ -r /proc/device-tree/serial-number ]; then
    SERIAL="$(tr -d '\0\r\n' < /proc/device-tree/serial-number || echo pardus-herolte)"
fi

write_sysfs "$ANDROID_USB/enable" "0"
write_sysfs "$ANDROID_USB/idVendor" "04E8"
write_sysfs "$ANDROID_USB/idProduct" "6863"
write_sysfs "$ANDROID_USB/bDeviceClass" "224"
write_sysfs "$ANDROID_USB/f_rndis/ethaddr" "1"
write_sysfs "$ANDROID_USB/iManufacturer" "Pardus"
write_sysfs "$ANDROID_USB/iProduct" "Pardus Mobile (herolte)"
write_sysfs "$ANDROID_USB/iSerial" "$SERIAL"
write_sysfs "$ANDROID_USB/functions" "rndis"
write_sysfs "$ANDROID_USB/enable" "1"

# Poll up to 15s for rndis0 or usb0 network interface
USB_IFACE=""
for _ in $(seq 1 30); do
    if [ -d /sys/class/net/rndis0 ]; then
        USB_IFACE="rndis0"
        break
    elif [ -d /sys/class/net/usb0 ]; then
        USB_IFACE="usb0"
        break
    fi
    sleep 0.5
done

if [ -z "$USB_IFACE" ]; then
    echo "usb-tethering: neither rndis0 nor usb0 appeared" >&2
    exit 1
fi

ip link set "$USB_IFACE" up
ip addr replace 10.15.19.82/24 dev "$USB_IFACE"

mkdir -p /run/hybris-usb
touch /run/hybris-usb/dhcpd4.leases

DHCPD_CONF=""
for cand in /etc/hybris-usb/dhcpd4.conf /etc/hybris-usb/dhcpd.conf /etc/dhcp/dhcpd4.conf; do
    if [ -f "$cand" ]; then
        DHCPD_CONF="$cand"
        break
    fi
done

if [ -z "$DHCPD_CONF" ]; then
    DHCPD_CONF="/run/hybris-usb/dhcpd4.conf"
    cat > "$DHCPD_CONF" <<'DHCP_CFG'
default-lease-time 600;
max-lease-time 7200;
subnet 10.15.19.0 netmask 255.255.255.0 {
    range 10.15.19.20 10.15.19.50;
    option routers 10.15.19.82;
}
DHCP_CFG
fi

if command -v systemd-notify >/dev/null 2>&1; then
    systemd-notify --ready --status="USB RNDIS active on $USB_IFACE (10.15.19.82/24)" || true
fi

exec dhcpd -f -4 -cf "$DHCPD_CONF" -lf /run/hybris-usb/dhcpd4.leases "$USB_IFACE"
USB_EOF
chmod 0755 /usr/bin/usb-tethering

# Halium-11 / Linux 3.18 mount-android.sh (avoids 3.18 overlayfs EINVAL & 0-byte libselinux_stubs.so)
mkdir -p /usr/sbin /usr/lib/lxc-android /var/lib/lxc/android/rootfs /android
cat > /usr/sbin/mount-android.sh <<'MOUNT_EOF'
#!/bin/sh
# Pardus Mobile 23 (herolte / SM-G930F) Android container mount script
# Linux 3.18.140 / Halium 11 compatible (no 3.18 EINVAL overlayfs, no 0-byte libselinux_stubs.so)

BIND_MOUNT_PATH="${BIND_MOUNT_PATH:-/var/lib/lxc/android/rootfs}"

find_partition_path() {
    label="$1"
    for candidate in \
        "/dev/disk/by-partlabel/${label}" \
        "/dev/disk/by-name/${label}" \
        "/dev/block/platform/155a0000.ufs/by-name/${label}" \
        "/dev/block/by-name/${label}" \
        "/dev/${label}"; do
        if [ -e "$candidate" ]; then
            echo "$candidate"
            return 0
        fi
    done
    return 1
}

parse_mount_flags() {
    org_options="$1"
    options=""
    OLD_IFS="$IFS"
    IFS=","
    for opt in $org_options; do
        case "$opt" in
            *context*) continue ;;
        esac
        if [ -z "$options" ]; then
            options="$opt"
        else
            options="${options},${opt}"
        fi
    done
    IFS="$OLD_IFS"
    echo "${options:-defaults}"
}

bind_overlay_entry() {
    src="$1"
    dst="$2"
    if [ -e "$src" ] && [ -e "$dst" ]; then
        if ! mountpoint -q -- "$dst"; then
            mount -o bind "$src" "$dst"
        fi
    fi
}

# 1. Mount android-rootfs.img (ro) -> /android
if ! mountpoint -q -- /android; then
    for image in /var/lib/lxc/android/android-rootfs.img /userdata/android-rootfs.img; do
        if [ -f "$image" ]; then
            echo "mounting android-rootfs from $image -> /android"
            mount -o ro "$image" /android || exit 1
            break
        fi
    done
fi

if ! mountpoint -q -- /android; then
    echo "E: /android failed to mount" >&2
    exit 1
fi

# 2. Mount vendor.img (ro) -> /android/vendor
if ! mountpoint -q -- /android/vendor; then
    for image in /var/lib/lxc/android/vendor.img /userdata/vendor.img; do
        if [ -e "$image" ]; then
            echo "mounting vendor from $image -> /android/vendor"
            mount -o ro "$image" /android/vendor || exit 1
            break
        fi
    done
fi

if ! mountpoint -q -- /android/vendor; then
    echo "E: /android/vendor failed to mount" >&2
    exit 1
fi

# 3. Mount tmpfs -> /android/mnt
if ! mountpoint -q -- /android/mnt; then
    mount -t tmpfs -o mode=0755,nosuid,nodev tmpfs /android/mnt || exit 1
fi

# 4. Mount ONLY /vendor/etc/fstab.samsungexynos8890 partitions (never fstab.*.sd, never USERDATA/sda18)
fstab="/android/vendor/etc/fstab.samsungexynos8890"
if [ -f "$fstab" ]; then
    echo "checking fstab $fstab for additional mount points"
    while IFS= read -r line || [ -n "$line" ]; do
        case "$line" in
            "#endhalium"*) break ;;
            ""|\#*) continue ;;
        esac
        set -- $line
        src="$1"
        mnt="$2"
        fstype="$3"
        opts="$4"
        [ -z "$src" ] || [ -z "$mnt" ] || [ -z "$fstype" ] || [ -z "$opts" ] && continue

        case "$mnt" in
            /system|/data|/|auto|/vendor|none|/misc) continue ;;
        esac
        case "$fstype" in
            emmc|swap|mtd) continue ;;
        esac

        label="${src##*/}"
        [ -z "$label" ] && continue
        [ "$label" = "USERDATA" ] || [ "$label" = "USERDATA_SD" ] && continue

        part_path=$(find_partition_path "$label") || continue
        target="/android${mnt}"
        [ -d "$target" ] || mkdir -p "$target" 2>/dev/null || continue
        if ! mountpoint -q -- "$target"; then
            mflags=$(parse_mount_flags "$opts")
            echo "mounting $part_path as $target ($fstype, $mflags)"
            mount -t "$fstype" -o "$mflags" "$part_path" "$target" || \
                echo "W: failed to mount $part_path on $target" >&2
        fi
    done < "$fstab"
else
    echo "W: $fstab not found" >&2
fi

# 5. Bind Pardus self-contained android-data -> /android/data
if ! mountpoint -q -- /android/data; then
    if [ -d /var/lib/pardus-userdata/android-data ]; then
        mount -o bind /var/lib/pardus-userdata/android-data /android/data || exit 1
    elif [ -d /userdata/android-data ]; then
        mount -o bind /userdata/android-data /android/data || exit 1
    fi
fi

# 6. Merge utaudio.rc into /android/vendor/etc/init via tmpfs before binding individual rc files/masks
OVERLAY="/opt/halium-overlay"
if [ -d /android/vendor/etc/init ] && [ -f "${OVERLAY}/vendor/etc/init/utaudio.rc" ]; then
    if ! mountpoint -q -- /android/vendor/etc/init; then
        mkdir -p /run/halium-vendor-init
        if ! mountpoint -q -- /run/halium-vendor-init; then
            mount -t tmpfs -o mode=0755 tmpfs /run/halium-vendor-init || exit 1
        fi
        cp -a /android/vendor/etc/init/. /run/halium-vendor-init/
        cp -a "${OVERLAY}/vendor/etc/init/utaudio.rc" /run/halium-vendor-init/utaudio.rc
        chmod 0644 /run/halium-vendor-init/utaudio.rc
        mount -o bind /run/halium-vendor-init /android/vendor/etc/init || exit 1
    fi
fi

# 7. Apply /opt/halium-overlay binds onto /android
if [ -d "$OVERLAY" ]; then
    bind_overlay_entry "${OVERLAY}/vendor/etc/wifi" /android/vendor/etc/wifi
    bind_overlay_entry "${OVERLAY}/vendor/bin/vndservicemanager" /android/vendor/bin/vndservicemanager
    bind_overlay_entry "${OVERLAY}/vendor/lib64/sensors.sensorhub.so" /android/vendor/lib64/sensors.sensorhub.so
    bind_overlay_entry "${OVERLAY}/system/etc/init/hw/init.rc" /android/system/etc/init/hw/init.rc
    bind_overlay_entry "${OVERLAY}/system/etc/init/init.disabled.rc" /android/system/etc/init/init.disabled.rc
    bind_overlay_entry "${OVERLAY}/system/etc/vintf/manifest.xml" /android/system/etc/vintf/manifest.xml
    bind_overlay_entry "${OVERLAY}/vendor/etc/init/hw/init.samsungexynos8890.rc" /android/vendor/etc/init/hw/init.samsungexynos8890.rc
    bind_overlay_entry "${OVERLAY}/vendor/etc/init/android.hardware.biometrics.fingerprint@2.1-service.samsung.rc" /android/vendor/etc/init/android.hardware.biometrics.fingerprint@2.1-service.samsung.rc
    bind_overlay_entry "${OVERLAY}/vendor/etc/init/vendor.samsung.hardware.gnss@1.0-service.rc" /android/vendor/etc/init/vendor.samsung.hardware.gnss@1.0-service.rc
fi

# 8. Audio HIDL compat wrapper (guarded)
if [ -e /android/system/lib64/hw/audio.hidl_compat.default.so ] && [ -e /android/vendor/lib64/hw/audio.primary.default.so ]; then
    if ! mountpoint -q -- /android/vendor/lib64/hw/audio.primary.default.so; then
        mount -o bind /android/system/lib64/hw/audio.hidl_compat.default.so /android/vendor/lib64/hw/audio.primary.default.so || true
    fi
fi
if [ -e /android/system/lib/hw/audio.hidl_compat.default.so ] && [ -e /android/vendor/lib/hw/audio.primary.default.so ]; then
    if ! mountpoint -q -- /android/vendor/lib/hw/audio.primary.default.so; then
        mount -o bind /android/system/lib/hw/audio.hidl_compat.default.so /android/vendor/lib/hw/audio.primary.default.so || true
    fi
fi

# 9. Mask conflicting Android .rc services via /dev/null
for rc in \
    /android/vendor/etc/init/hw/init.samsungexynos8890.usb.rc \
    /android/vendor/etc/init/android.hardware.wifi@1.0-service.rc \
    /android/vendor/etc/init/android.hardware.wifi.supplicant-service.rc \
    /android/vendor/etc/init/hostapd.android.rc \
    /android/vendor/etc/init/android.hardware.bluetooth@1.0-service.rc \
    /android/vendor/etc/init/vendor.lineage.livedisplay@2.1-service.universal8890.rc; do
    if [ -e "$rc" ] && ! mountpoint -q -- "$rc"; then
        mount -o bind /dev/null "$rc" || true
    fi
done

# 10. Hide secondary battery sysfs nodes if present
for ps in /sys/class/power_supply/max77854-fuelgauge /sys/class/power_supply/p9220-charger; do
    if [ -d "$ps" ] && ! mountpoint -q -- "$ps"; then
        mount -t tmpfs -o ro,size=4k tmpfs "$ps" || true
    fi
done

# 11. Expose unified /android tree to LXC rootfs via --rbind
if [ -n "$BIND_MOUNT_PATH" ] && ! mountpoint -q -- "$BIND_MOUNT_PATH"; then
    mkdir -p "$BIND_MOUNT_PATH"
    mount --rbind /android "$BIND_MOUNT_PATH" || exit 1
fi

exit 0
MOUNT_EOF
chmod 0755 /usr/sbin/mount-android.sh
ln -sf /usr/sbin/mount-android.sh /usr/lib/lxc-android/mount-android

cat > /etc/systemd/system/android-mount.service <<'EOF'
[Unit]
Description=Mount Android Halium-11 container partitions
After=local-fs.target
Before=lxc@android.service multi-user.target

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/lib/lxc-android/mount-android

[Install]
WantedBy=multi-user.target
EOF
chmod 0644 /etc/systemd/system/android-mount.service

# LXC Android container config & hooks (native aarch64 personality, no /mnt entry, 3.18 /dev/binder)
cat > /var/lib/lxc/android/config <<'EOF'
lxc.uts.name = armhf
lxc.rootfs.path = /var/lib/lxc/android/rootfs
lxc.init.cmd = /init
lxc.autodev = 0
lxc.apparmor.profile = unconfined
lxc.namespace.keep = net user
lxc.hook.pre-start = /var/lib/lxc/android/pre-start.sh
lxc.hook.mount = /var/lib/lxc/android/mount.sh
lxc.mount.entry = /android/data data bind bind,create=dir 0 0
lxc.mount.entry = tmpfs dev tmpfs nosuid,mode=0755 0 0
lxc.mount.entry = proc proc proc nodev,noexec,nosuid 0 0
lxc.mount.entry = sysfs sys sysfs defaults 0 0
EOF

cat > /var/lib/lxc/android/mount.sh <<'LXC_MOUNT_EOF'
#!/bin/sh
set -e
LXC_ROOTFS="${LXC_ROOTFS_MOUNT:-/var/lib/lxc/android/rootfs}"
mkdir -p "$LXC_ROOTFS/dev" "$LXC_ROOTFS/proc"
[ -e "$LXC_ROOTFS/dev/null" ] || mknod -m 666 "$LXC_ROOTFS/dev/null" c 1 3
[ -e "$LXC_ROOTFS/dev/kmsg" ] || mknod -m 622 "$LXC_ROOTFS/dev/kmsg" c 1 11
[ -e "$LXC_ROOTFS/dev/random" ] || mknod -m 666 "$LXC_ROOTFS/dev/random" c 1 8
[ -e "$LXC_ROOTFS/dev/urandom" ] || mknod -m 666 "$LXC_ROOTFS/dev/urandom" c 1 9
chmod 440 "$LXC_ROOTFS/proc/cmdline" 2>/dev/null || true
ln -sfn /dev/socket "$LXC_ROOTFS/socket"
LXC_MOUNT_EOF
chmod 0755 /var/lib/lxc/android/mount.sh

cat > /var/lib/lxc/android/pre-start.sh <<'LXC_PRE_EOF'
#!/bin/sh
set -e
if [ ! -e /android/system/boot/android-ramdisk.img ]; then
    if [ ! -e /dev/binder ] && grep -qw binder /proc/filesystems 2>/dev/null; then
        mkdir -p /dev/binderfs
        mountpoint -q /dev/binderfs || mount -t binder binder /dev/binderfs
    fi
fi

mkdir -p /dev/__properties__ /dev/socket /apex
if ! mountpoint -q /apex; then
    mount -t tmpfs -o mode=0755 tmpfs /apex || true
fi
LXC_PRE_EOF
chmod 0755 /var/lib/lxc/android/pre-start.sh

systemctl disable phosh >/dev/null 2>&1 || true
systemctl enable ssh NetworkManager pardus-mobile pardus-boot-splash usb-tethering android-mount lxc@android herolte-bluetooth bluetooth ofono || true
rm -rf /var/cache/apt/archives/*.deb /tmp/*
CHROOT

echo "=== [5/6] Installing Rust Pardus Pure Binaries, Splash & optional vendor.img / halium-overlay ==="
if [ -f "$SCRIPT_DIR/pardus-splash.py" ]; then
    install -d -m 0755 "$ROOTFS/usr/local/bin"
    install -m 0755 -o 0 -g 0 "$SCRIPT_DIR/pardus-splash.py" "$ROOTFS/usr/local/bin/pardus-splash"
fi

install -d -m 0755 "$ROOTFS/usr/bin"
INSTALLED_RUST_BINS=()
for bin in "${RUST_BINS[@]}"; do
    if [ -f "$RUST_BIN_DIR/$bin" ]; then
        install -m 0755 -o 0 -g 0 "$RUST_BIN_DIR/$bin" "$ROOTFS/usr/bin/$bin"
        INSTALLED_RUST_BINS+=("$bin")
        echo "Installed $bin -> $ROOTFS/usr/bin/$bin"
    else
        echo "WARNING: Rust binary $RUST_BIN_DIR/$bin not found; run 'bash scripts/build-rust-arm64.sh' before booting." >&2
    fi
done
if [ -x "$ROOTFS/usr/bin/pardus-pure-shell" ]; then
    ln -sf pardus-pure-shell "$ROOTFS/usr/bin/pardus-mobile-shell"
    echo "Linked /usr/bin/pardus-mobile-shell -> pardus-pure-shell"
fi

if [ -n "$UT_VENDOR_IMG" ]; then
    if [ -f "$UT_VENDOR_IMG" ]; then
        install -d -m 0755 "$ROOTFS/var/lib/lxc/android"
        install -m 0644 -o 0 -g 0 "$UT_VENDOR_IMG" "$ROOTFS/var/lib/lxc/android/vendor.img"
        echo "Installed vendor.img -> $ROOTFS/var/lib/lxc/android/vendor.img"
    else
        echo "WARNING: UT_VENDOR_IMG=$UT_VENDOR_IMG does not exist; skipping vendor.img copy." >&2
    fi
else
    echo "INFO: UT_VENDOR_IMG not set. Copy herolte vendor.img to $ROOTFS/var/lib/lxc/android/vendor.img before booting."
fi

if [ -n "$UT_HALIUM_OVERLAY_DIR" ]; then
    if [ -d "$UT_HALIUM_OVERLAY_DIR" ]; then
        mkdir -p "$ROOTFS/opt/halium-overlay"
        cp -a "$UT_HALIUM_OVERLAY_DIR/." "$ROOTFS/opt/halium-overlay/"
        echo "Installed halium-overlay -> $ROOTFS/opt/halium-overlay/"
    else
        echo "WARNING: UT_HALIUM_OVERLAY_DIR=$UT_HALIUM_OVERLAY_DIR does not exist; skipping halium-overlay copy." >&2
    fi
else
    echo "INFO: UT_HALIUM_OVERLAY_DIR not set. Copy herolte /opt/halium-overlay tree to $ROOTFS/opt/halium-overlay/ before booting."
fi

MANIFEST_ARGS=(
    --profile "$PROFILE_PATH"
    --output "$ROOTFS/etc/pardus-mobile/build-manifest.json"
)
if [ "${#INSTALLED_RUST_BINS[@]}" -gt 0 ]; then
    for bin in "${INSTALLED_RUST_BINS[@]}"; do
        MANIFEST_ARGS+=(--installed-rust-binary "$bin")
    done
fi
if [ "${#MISSING_FIRMWARE[@]}" -gt 0 ]; then
    for fw in "${MISSING_FIRMWARE[@]}"; do
        MANIFEST_ARGS+=(--missing-firmware "$fw")
    done
fi
python3 "$MANIFEST_SCRIPT" "${MANIFEST_ARGS[@]}"
chmod 0644 "$ROOTFS/etc/pardus-mobile/build-manifest.json"
echo "Wrote build manifest -> $ROOTFS/etc/pardus-mobile/build-manifest.json"

echo "=== [6/6] Verifying Pardus 23 Mobile rootfs ==="
cat "$ROOTFS/etc/os-release"
cat "$ROOTFS/etc/pardus-mobile/build-manifest.json"
chroot "$ROOTFS" dpkg -l systemd libc6 phosh phoc adaptation-hybris droidian-quirks-api30 libhybris pulseaudio pulseaudio-modules-droid-jb2q ofono ofono-ril-binder-plugin pardus-software pardus-about hybris-usb | grep -E '^ii'
echo "=== DONE: $ROOTFS ==="
