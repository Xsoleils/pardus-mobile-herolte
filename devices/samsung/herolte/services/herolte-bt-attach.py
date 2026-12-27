#!/usr/bin/env python3
"""Attach Samsung Galaxy S7 (herolte) BCM4359 Bluetooth UART (/dev/ttySAC1) at 3 Mbps."""

from __future__ import annotations

import fcntl
import glob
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
FW_GLOB = "/android/vendor/firmware/bcm4359*.hcd"
BDADDR_FILE = "/android/efs/bluetooth/bt_addr"
RFKILL_STATE = "/sys/class/rfkill/rfkill0/state"

TIOCSETD = 0x5423
N_HCI = 15
HCIUARTSETPROTO = 0x400455C8
HCI_UART_H4 = 0

CTS_WAIT_TIMEOUT = 3.0
CTS_POLL_INTERVAL = 0.02
HCI_TIMEOUT = 2.0
TARGET_BAUD = 3000000


def log(msg: str) -> None:
    print(f"herolte-bt-attach: {msg}", file=sys.stderr, flush=True)


def sd_notify(msg: str) -> None:
    addr = os.environ.get("NOTIFY_SOCKET")
    if not addr:
        return
    if addr.startswith("@"):
        addr = "\0" + addr[1:]
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as sock:
        sock.sendto(msg.encode("utf-8"), addr)


def find_firmware() -> str | None:
    for path in FW_CANDIDATES:
        if os.path.exists(path):
            return path
    for path in sorted(glob.glob(FW_GLOB)):
        if os.path.exists(path):
            return path
    return None


def parse_hcd_commands(fw: bytes) -> list[tuple[int, bytes]]:
    if not fw:
        raise ValueError("Empty BCM4359 .hcd firmware image")
    cmds: list[tuple[int, bytes]] = []
    pos = 0
    fw_len = len(fw)
    while pos < fw_len:
        if pos + 3 > fw_len:
            raise ValueError(
                f"Truncated .hcd firmware header at offset {pos}/{fw_len}"
            )
        opcode, plen = struct.unpack_from("<HB", fw, pos)
        if pos + 3 + plen > fw_len:
            raise ValueError(
                f"Truncated .hcd firmware payload for opcode 0x{opcode:04x} "
                f"at offset {pos + 3}: need {plen} bytes, only {fw_len - (pos + 3)} remaining"
            )
        pos += 3
        cmds.append((opcode, fw[pos : pos + plen]))
        pos += plen
    return cmds


def set_baud(fd: int, baud_const: int, crtscts: bool = True) -> None:
    attrs = termios.tcgetattr(fd)
    attrs[0] = 0
    attrs[1] = 0
    cflag = termios.CS8 | termios.CLOCAL | termios.CREAD
    if crtscts:
        cflag |= termios.CRTSCTS
    attrs[2] = cflag
    attrs[3] = 0
    attrs[4] = baud_const
    attrs[5] = baud_const
    termios.tcsetattr(fd, termios.TCSANOW, attrs)


def get_modem_bits(fd: int) -> int:
    raw = fcntl.ioctl(fd, termios.TIOCMGET, struct.pack("i", 0))
    return struct.unpack("i", raw)[0]


def wait_for_cts(
    fd: int,
    timeout: float = CTS_WAIT_TIMEOUT,
    interval: float = CTS_POLL_INTERVAL,
) -> float:
    start = time.monotonic()
    deadline = start + timeout
    consecutive = 0
    last_bits = 0
    while True:
        last_bits = get_modem_bits(fd)
        if last_bits & termios.TIOCM_CTS:
            consecutive += 1
            if consecutive >= 2:
                return max(0.0, time.monotonic() - start)
        else:
            consecutive = 0
        now = time.monotonic()
        if now >= deadline:
            raise TimeoutError(
                f"TIOCM_CTS did not stabilize within {timeout:.2f}s "
                f"(TIOCMGET=0x{last_bits:04x})"
            )
        time.sleep(min(interval, deadline - now))


def verify_cts(fd: int, stage: str) -> int:
    bits = get_modem_bits(fd)
    if not (bits & termios.TIOCM_CTS):
        raise RuntimeError(
            f"TIOCM_CTS dropped during {stage} (TIOCMGET=0x{bits:04x})"
        )
    return bits


def safe_close_tty(fd: int | None, orig_termios: list[object] | None = None) -> None:
    if fd is None or fd < 0:
        return
    try:
        attrs = termios.tcgetattr(fd)
        attrs[2] &= ~termios.CRTSCTS
        termios.tcsetattr(fd, termios.TCSANOW, attrs)
    except (OSError, termios.error):
        pass
    try:
        termios.tcflush(fd, termios.TCIOFLUSH)
    except (OSError, termios.error):
        pass
    if orig_termios is not None:
        try:
            termios.tcsetattr(fd, termios.TCSANOW, orig_termios)
        except (OSError, termios.error):
            pass
    try:
        os.close(fd)
    except OSError:
        pass


def write_all(fd: int, pkt: bytes, timeout: float = HCI_TIMEOUT) -> None:
    total = len(pkt)
    written = 0
    deadline = time.monotonic() + timeout
    while written < total:
        try:
            n = os.write(fd, pkt[written:])
            if n <= 0:
                raise OSError(f"UART write returned {n} bytes")
            written += n
            continue
        except (BlockingIOError, InterruptedError):
            pass
        rem = deadline - time.monotonic()
        if rem <= 0:
            raise TimeoutError(f"UART write timeout after {written}/{total} bytes")
        _, w, _ = select.select([], [fd], [], rem)
        if not w:
            raise TimeoutError(f"UART write timeout after {written}/{total} bytes")


def read_evt(fd: int, timeout: float = HCI_TIMEOUT) -> bytes:
    buf = bytearray()
    deadline = time.monotonic() + timeout
    while True:
        if buf and buf[0] != 0x04:
            idx = buf.find(b"\x04")
            if idx == -1:
                buf.clear()
            else:
                del buf[:idx]
        if len(buf) >= 3:
            need = 3 + buf[2]
            if len(buf) >= need:
                return bytes(buf[:need])
        rem = deadline - time.monotonic()
        if rem <= 0:
            break
        r, _, _ = select.select([fd], [], [], rem)
        if not r:
            continue
        try:
            chunk = os.read(fd, 256)
        except (BlockingIOError, InterruptedError):
            continue
        if not chunk:
            continue
        buf.extend(chunk)
    raise TimeoutError(f"HCI event timeout, partial={buf.hex()}")


def hci_cmd(
    fd: int,
    opcode: int,
    payload: bytes = b"",
    timeout: float = HCI_TIMEOUT,
) -> bytes:
    pkt = struct.pack("<BHB", 0x01, opcode, len(payload)) + payload
    write_all(fd, pkt, timeout=timeout)
    evt = read_evt(fd, timeout=timeout)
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


def read_bdaddr_bytes(path: str = BDADDR_FILE) -> bytes | None:
    if not os.path.exists(path):
        return None
    with open(path, "r", encoding="ascii") as f:
        addr_s = f.read().strip()
    parts = addr_s.split(":")
    if len(parts) != 6:
        raise ValueError(f"Invalid BDADDR format in {path}: {addr_s!r}")
    return bytes(int(x, 16) for x in reversed(parts))


def attach_uart(fd: int) -> None:
    fcntl.ioctl(fd, TIOCSETD, struct.pack("i", N_HCI))
    fcntl.ioctl(fd, HCIUARTSETPROTO, HCI_UART_H4)


def main() -> int:
    fw_path = find_firmware()
    if not fw_path:
        log("ERROR: BCM4359 firmware .hcd not found under /android/vendor/firmware")
        return 1

    try:
        with open(fw_path, "rb") as f:
            fw = f.read()
        fw_cmds = parse_hcd_commands(fw)
    except (OSError, ValueError) as exc:
        log(f"ERROR: failed to load firmware {fw_path}: {exc}")
        return 1

    log(f"Using firmware {fw_path} ({len(fw)} bytes, {len(fw_cmds)} commands)")

    attached = False
    stop_requested = False

    def signal_handler(signum: int, _frame: object) -> None:
        nonlocal stop_requested
        stop_requested = True
        if not attached:
            raise SystemExit(128 + signum)

    signal.signal(signal.SIGTERM, signal_handler)
    signal.signal(signal.SIGINT, signal_handler)

    fd: int | None = None
    orig_termios: list[object] | None = None
    try:
        reset_rfkill()
        fd = os.open(TTY_DEV, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
        orig_termios = termios.tcgetattr(fd)

        # Keep CRTSCTS disabled during the 115200 baud ROM handshake and firmware
        # download: on Exynos 8890 (samsung.c), enabling AFC/CRTSCTS before BCM4359
        # finishes ROM init stalls UART1 TX until CRTSCTS is cleared.
        set_baud(fd, termios.B115200, crtscts=False)
        termios.tcflush(fd, termios.TCIOFLUSH)

        try:
            hci_cmd(fd, 0x0C03)
        except TimeoutError as exc:
            log(f"WARNING: initial HCI_Reset (0x0C03) timed out ({exc}); flushing and retrying once")
            termios.tcflush(fd, termios.TCIOFLUSH)
            hci_cmd(fd, 0x0C03)

        hci_cmd(fd, 0xFC2E)
        time.sleep(0.05)

        for opcode, payload in fw_cmds:
            hci_cmd(fd, opcode, payload)
        log(f"Downloaded {len(fw_cmds)} firmware commands")

        time.sleep(0.25)
        hci_cmd(fd, 0x0C03)

        try:
            bdaddr = read_bdaddr_bytes(BDADDR_FILE)
        except (OSError, ValueError) as exc:
            log(f"WARNING: could not read BDADDR ({exc}); keeping default")
            bdaddr = None

        if bdaddr is not None:
            hci_cmd(fd, 0xFC01, bdaddr)
            log(f"Programmed BDADDR from {BDADDR_FILE}")
        else:
            log(f"BDADDR file not applied ({BDADDR_FILE}); using controller default")

        hci_cmd(fd, 0xFC18, struct.pack("<HI", 0, TARGET_BAUD))
        set_baud(fd, termios.B3000000, crtscts=True)
        time.sleep(0.05)
        cts_elapsed = wait_for_cts(fd)
        log(
            f"Switched UART to {TARGET_BAUD} baud with CRTSCTS "
            f"(TIOCM_CTS stabilized in {cts_elapsed * 1000.0:.1f} ms)"
        )

        hci_cmd(fd, 0x0C03)
        attach_uart(fd)
        log("Attached N_HCI line discipline (HCI_UART_H4)")

        attached = True
        sd_notify("READY=1\nSTATUS=hci0 attached\n")
        log("Sent sd_notify READY=1 (hci0 attached)")

        while not stop_requested:
            signal.pause()
        return 0
    except SystemExit as exc:
        if not attached:
            log(f"Exiting before attach (code={exc.code})")
            return exc.code if isinstance(exc.code, int) else 1
        return 0
    except BaseException as exc:
        log(f"ERROR: {exc}")
        return 1
    finally:
        safe_close_tty(fd, orig_termios)


if __name__ == "__main__":
    raise SystemExit(main())
