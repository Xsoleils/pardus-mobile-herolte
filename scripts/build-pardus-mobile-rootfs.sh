#!/usr/bin/env bash
# Reproducible Pardus Mobile 23 (yirmiuc, arm64, Debian 12 bookworm base, systemd 252 cgroup v1)
# + Phosh 0.28 + Halium-11 rootfs builder
# Target: Samsung Galaxy S7 Exynos (SM-G930F / herolte, Linux 3.18.140 Halium-11) on /dev/mmcblk0p3
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOTFS="${1:-/home/gemini/pardus23-mobile-build/rootfs}"
CLEAN_BUILD="${CLEAN_BUILD:-0}"
PARDUS_MIRROR="${PARDUS_MIRROR:-http://depo.pardus.org.tr/pardus}"
DEBOOTSTRAP_SCRIPT="${DEBOOTSTRAP_SCRIPT:-/usr/share/debootstrap/scripts/bookworm}"
UT_VENDOR_IMG="${UT_VENDOR_IMG:-}"
UT_HALIUM_OVERLAY_DIR="${UT_HALIUM_OVERLAY_DIR:-}"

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

# Pardus Mobile Shell session & shutdown Wayland splash
cat > /usr/local/bin/pardus-mobile-launch <<'EOF'
#!/bin/sh
/usr/local/bin/pardus-splash --mode wayland --duration 1.3 --message "Pardus Mobile 23 Başlatılıyor..." >/dev/null 2>&1 &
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

# Exynos 8890 / herolte udev rules (0600 root:root on video* prevents fimc-is2 panic)
mkdir -p /etc/udev/rules.d
cat > /etc/udev/rules.d/70-exynos8890.rules <<'EOF'
# Exynos 8890 (herolte) device permissions without colliding UID 1000 'system'
KERNEL=="mali0", GROUP="video", MODE="0660"
KERNEL=="ion", GROUP="video", MODE="0660"
KERNEL=="ump", GROUP="video", MODE="0660"
KERNEL=="fimg2d", GROUP="video", MODE="0660"
KERNEL=="binder", GROUP="video", MODE="0660"
KERNEL=="hwbinder", GROUP="video", MODE="0660"
KERNEL=="vndbinder", GROUP="video", MODE="0660"
KERNEL=="ashmem", GROUP="video", MODE="0660"

# Prevent unprivileged v4l2/pipewire probing on Exynos fimc-is2 video nodes (kernel panic guard)
SUBSYSTEM=="video4linux", KERNEL=="video*", OWNER="root", GROUP="root", MODE="0600"
SUBSYSTEM=="video4linux", KERNEL=="v4l-subdev*", OWNER="root", GROUP="root", MODE="0600"

# Touchscreen & input access for libinput / phoc (pardus belongs to 'input')
SUBSYSTEM=="input", KERNEL=="event*", ENV{ID_INPUT_TOUCHSCREEN}=="1", GROUP="input", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="input", KERNEL=="event*", ATTRS{name}=="*sec_touchscreen*|*sec_ts*", GROUP="input", MODE="0660", TAG+="uaccess"
EOF

cat > /etc/udev/rules.d/99-exynos8890-fimc-lock.rules <<'EOF'
# Block broken Exynos 8890 fimc-is2 VIDIOC_ENUMINPUT infinite loop from user apps
SUBSYSTEM=="video4linux", KERNEL=="video[0-9]*|v4l-subdev[0-9]*", TAG-="uaccess", OWNER="root", GROUP="root", MODE="0600"
EOF

# usb-tethering systemd drop-in & Samsung S7 RNDIS helper (accounts for 12s usb_notify delay)
mkdir -p /etc/systemd/system/usb-tethering.service.d
cat > /etc/systemd/system/usb-tethering.service.d/10-herolte-delay.conf <<'EOF'
[Unit]
After=systemd-udev-settle.service local-fs.target

[Service]
Restart=on-failure
RestartSec=3s
EOF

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
mkdir -p /usr/sbin /var/lib/lxc/android/rootfs /android
cat > /usr/sbin/mount-android.sh <<'MOUNT_EOF'
#!/usr/bin/env bash
set -euo pipefail

ANDROID_ROOT="/android"
LXC_ROOTFS="/var/lib/lxc/android/rootfs"
ANDROID_IMG="/var/lib/lxc/android/android-rootfs.img"
VENDOR_IMG="/var/lib/lxc/android/vendor.img"
OVERLAY_DIR="/opt/halium-overlay"
USERDATA_ANDROID="/var/lib/pardus-userdata/android-data"

mkdir -p "$ANDROID_ROOT" "$LXC_ROOTFS" "$USERDATA_ANDROID"

if ! mountpoint -q "$ANDROID_ROOT"; then
    if [ ! -f "$ANDROID_IMG" ]; then
        echo "mount-android.sh: missing $ANDROID_IMG" >&2
        exit 1
    fi
    mount -o ro,loop "$ANDROID_IMG" "$ANDROID_ROOT"
fi

mkdir -p "$ANDROID_ROOT/vendor" "$ANDROID_ROOT/mnt" "$ANDROID_ROOT/efs" "$ANDROID_ROOT/cpefs" "$ANDROID_ROOT/cache" "$ANDROID_ROOT/data"

if [ -f "$VENDOR_IMG" ] && ! mountpoint -q "$ANDROID_ROOT/vendor"; then
    mount -o ro,loop "$VENDOR_IMG" "$ANDROID_ROOT/vendor"
fi

if ! mountpoint -q "$ANDROID_ROOT/mnt"; then
    mount -t tmpfs -o mode=0755,nosuid,nodev android_mnt "$ANDROID_ROOT/mnt"
fi

# Mount only primary fstab.samsungexynos8890 partitions (never .sd)
FSTAB_FILE="$ANDROID_ROOT/vendor/etc/fstab.samsungexynos8890"
if [ -r "$FSTAB_FILE" ]; then
    while read -r src mnt fstype opts _rest; do
        case "$src" in
            ""|\#*) continue ;;
        esac
        case "$mnt" in
            /efs|/cpefs|/cache)
                target="$ANDROID_ROOT$mnt"
                mkdir -p "$target"
                if [ -b "$src" ] && ! mountpoint -q "$target"; then
                    mount -t "$fstype" -o ro,nosuid,nodev "$src" "$target" || true
                fi
                ;;
        esac
    done < "$FSTAB_FILE"
fi

if ! mountpoint -q "$ANDROID_ROOT/data"; then
    mount -o bind "$USERDATA_ANDROID" "$ANDROID_ROOT/data"
fi

# Apply proven herolte halium-overlay mounts before --rbind
if [ -d "$OVERLAY_DIR" ]; then
    if [ -d "$OVERLAY_DIR/vendor/etc/wifi" ] && [ -d "$ANDROID_ROOT/vendor/etc/wifi" ]; then
        mount -o bind "$OVERLAY_DIR/vendor/etc/wifi" "$ANDROID_ROOT/vendor/etc/wifi"
    fi

    if [ -f "$OVERLAY_DIR/vendor/bin/vndservicemanager" ] && [ -e "$ANDROID_ROOT/vendor/bin/vndservicemanager" ]; then
        mount -o bind "$OVERLAY_DIR/vendor/bin/vndservicemanager" "$ANDROID_ROOT/vendor/bin/vndservicemanager"
    fi

    if [ -f "$OVERLAY_DIR/vendor/lib64/sensors.sensorhub.so" ] && [ -e "$ANDROID_ROOT/vendor/lib64/sensors.sensorhub.so" ]; then
        mount -o bind "$OVERLAY_DIR/vendor/lib64/sensors.sensorhub.so" "$ANDROID_ROOT/vendor/lib64/sensors.sensorhub.so"
    fi

    for rel in \
        system/etc/init/hw/init.rc \
        system/etc/init/init.disabled.rc \
        system/etc/vintf/manifest.xml
    do
        if [ -f "$OVERLAY_DIR/$rel" ] && [ -e "$ANDROID_ROOT/$rel" ]; then
            mount -o bind "$OVERLAY_DIR/$rel" "$ANDROID_ROOT/$rel"
        fi
    done

    # Assemble /run/halium-vendor-init so utaudio.rc can live alongside ro vendor.img init scripts
    if [ -d "$ANDROID_ROOT/vendor/etc/init" ]; then
        mkdir -p /run/halium-vendor-init
        if ! mountpoint -q /run/halium-vendor-init; then
            mount -t tmpfs -o mode=0755 halium_vendor_init /run/halium-vendor-init
        fi
        cp -a "$ANDROID_ROOT/vendor/etc/init/." /run/halium-vendor-init/
        if [ -f "$OVERLAY_DIR/vendor/etc/init/utaudio.rc" ]; then
            cp -a "$OVERLAY_DIR/vendor/etc/init/utaudio.rc" /run/halium-vendor-init/utaudio.rc
        fi
        mount -o bind /run/halium-vendor-init "$ANDROID_ROOT/vendor/etc/init"
    fi

    for rel in \
        vendor/etc/init/hw/init.samsungexynos8890.rc \
        vendor/etc/init/android.hardware.biometrics.fingerprint@2.1-service.samsung.rc \
        vendor/etc/init/vendor.samsung.hardware.gnss@1.0-service.rc
    do
        if [ -f "$OVERLAY_DIR/$rel" ] && [ -e "$ANDROID_ROOT/$rel" ]; then
            mount -o bind "$OVERLAY_DIR/$rel" "$ANDROID_ROOT/$rel"
        fi
    done
fi

# Audio HIDL compat wrapper if present
if [ -e "$ANDROID_ROOT/system/lib64/hw/audio.hidl_compat.default.so" ] && [ -e "$ANDROID_ROOT/vendor/lib64/hw/audio.primary.default.so" ]; then
    mount -o bind "$ANDROID_ROOT/system/lib64/hw/audio.hidl_compat.default.so" "$ANDROID_ROOT/vendor/lib64/hw/audio.primary.default.so"
fi

# Mask conflicting Android USB / Wi-Fi / BT / LiveDisplay .rc services
for rc_rel in \
    vendor/etc/init/hw/init.samsungexynos8890.usb.rc \
    vendor/etc/init/android.hardware.wifi@1.0-service.rc \
    vendor/etc/init/android.hardware.wifi.supplicant-service.rc \
    vendor/etc/init/hostapd.android.rc \
    vendor/etc/init/android.hardware.bluetooth@1.0-service.rc \
    vendor/etc/init/vendor.lineage.livedisplay@2.1-service.universal8890.rc
do
    if [ -e "$ANDROID_ROOT/$rc_rel" ]; then
        mount -o bind /dev/null "$ANDROID_ROOT/$rc_rel"
    fi
done

# Hide secondary fuelgauge/wireless charger sysfs nodes if exposed
for ps in max77854-fuelgauge p9220-charger; do
    if [ -d "/sys/class/power_supply/$ps" ] && ! mountpoint -q "/sys/class/power_supply/$ps"; then
        mount -t tmpfs -o ro,mode=0000 tmpfs "/sys/class/power_supply/$ps" || true
    fi
done

if ! mountpoint -q "$LXC_ROOTFS"; then
    mount --rbind "$ANDROID_ROOT" "$LXC_ROOTFS"
fi
MOUNT_EOF
chmod 0755 /usr/sbin/mount-android.sh

if [ -e /usr/lib/lxc-android/mount-android ] && ! grep -q 'mount-android.sh' /usr/lib/lxc-android/mount-android 2>/dev/null; then
    ln -sf /usr/sbin/mount-android.sh /usr/lib/lxc-android/mount-android
fi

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

echo "=== [5/6] Installing Pardus Shell, Splash & optional vendor.img / halium-overlay ==="
if [ -f "$SCRIPT_DIR/pardus-splash.py" ]; then
    install -d -m 0755 "$ROOTFS/usr/local/bin"
    install -m 0755 -o 0 -g 0 "$SCRIPT_DIR/pardus-splash.py" "$ROOTFS/usr/local/bin/pardus-splash"
fi
if [ -f "$REPO_ROOT/shell/pardus-mobile-shell.py" ]; then
    install -d -m 0755 "$ROOTFS/usr/bin"
    install -m 0755 -o 0 -g 0 "$REPO_ROOT/shell/pardus-mobile-shell.py" "$ROOTFS/usr/bin/pardus-mobile-shell"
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

echo "=== [6/6] Verifying Pardus 23 Mobile rootfs ==="
cat "$ROOTFS/etc/os-release"
chroot "$ROOTFS" dpkg -l systemd libc6 phosh phoc adaptation-hybris droidian-quirks-api30 libhybris pulseaudio pulseaudio-modules-droid-jb2q ofono ofono-ril-binder-plugin pardus-software pardus-about hybris-usb | grep -E '^ii'
echo "=== DONE: $ROOTFS ==="
