#!/usr/bin/env python3
"""Black-box and regression test suite for herolte-bt-attach and herolte-bluetooth.service."""

from __future__ import annotations

import ast
import importlib.util
import io
import os
import signal
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

try:
    import termios
except ImportError:  # pragma: no cover - fallback for non-POSIX static tools
    import types

    termios = types.SimpleNamespace(  # type: ignore[assignment]
        B115200=4098,
        B3000000=4109,
        CLOCAL=2048,
        CREAD=128,
        CRTSCTS=2147483648,
        CS8=48,
        TCSANOW=0,
        TCIOFLUSH=2,
        TIOCMGET=21525,
        TIOCM_CTS=32,
        error=OSError,
    )


SERVICES_DIR = Path(__file__).resolve().parent
REPO_ROOT = SERVICES_DIR.parents[3]
BT_ATTACH_PATH = SERVICES_DIR / "herolte-bt-attach.py"
BT_SERVICE_PATH = SERVICES_DIR / "herolte-bluetooth.service"
BUILD_ROOTFS_PATH = REPO_ROOT / "scripts" / "build-pardus-mobile-rootfs.sh"


def load_bt_attach_module():
    spec = importlib.util.spec_from_file_location("herolte_bt_attach", BT_ATTACH_PATH)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"Could not load spec for {BT_ATTACH_PATH}")
    mod = importlib.util.module_from_spec(spec)
    sys.modules["herolte_bt_attach"] = mod
    spec.loader.exec_module(mod)
    return mod


bt = load_bt_attach_module()


def make_hcd_record(opcode: int, payload: bytes = b"") -> bytes:
    return struct.pack("<HB", opcode, len(payload)) + payload


def make_cmd_complete_evt(opcode: int, status: int = 0x00, extra: bytes = b"") -> bytes:
    # HCI Event: 0x04, EventCode=0x0E (Command Complete), plen, num_cmds=1, opcode, status, extra
    body = struct.pack("<BHB", 1, opcode, status) + extra
    return struct.pack("<BBB", 0x04, 0x0E, len(body)) + body


def parse_systemd_unit(text: str) -> dict[str, dict[str, list[str]]]:
    sections: dict[str, dict[str, list[str]]] = {}
    current: str | None = None
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#") or line.startswith(";"):
            continue
        if line.startswith("[") and line.endswith("]"):
            current = line[1:-1]
            sections.setdefault(current, {})
            continue
        if current is None or "=" not in line:
            raise AssertionError(f"Malformed unit line: {raw_line!r}")
        key, val = line.split("=", 1)
        sections[current].setdefault(key.strip(), []).append(val.strip())
    return sections


class FakeUartHarness:
    """Deterministic fake UART / termios / ioctl / select / sd_notify environment."""

    def __init__(
        self,
        cts_sequence: list[int] | None = None,
        rx_script: dict[int, list[bytes | Exception]] | None = None,
        bdaddr_text: str | None = "AA:BB:CC:DD:EE:FF",
        fw_bytes: bytes | None = None,
        fail_open: bool = False,
        on_cmd: object | None = None,
        on_cts_poll: object | None = None,
    ) -> None:
        self.fd = 42
        self.closed = False
        self.events: list[tuple[object, ...]] = []
        self.attrs = [0, 0, termios.CS8 | termios.CLOCAL | termios.CREAD | termios.CRTSCTS, 0, termios.B115200, termios.B115200]
        self.initial_attrs = list(self.attrs)
        self.cts_sequence = list(cts_sequence if cts_sequence is not None else [termios.TIOCM_CTS, termios.TIOCM_CTS])
        self.cts_index = 0
        self.last_cts = self.cts_sequence[-1] if self.cts_sequence else 0
        self.rx_script = {k: list(v) for k, v in (rx_script or {}).items()}
        self.rx_chunks: list[bytes | Exception] = []
        self.tx_packets: list[bytes] = []
        self.tx_opcodes: list[int] = []
        self.tx_buf = bytearray()
        self.clock = 100.0
        self.bdaddr_text = bdaddr_text
        self.fw_bytes = fw_bytes if fw_bytes is not None else (
            make_hcd_record(0xFC4C, b"\x01\x02") + make_hcd_record(0xFC4E, b"\xaa\xbb\xcc")
        )
        self.rfkill_writes: list[str] = []
        self.notify_messages: list[tuple[str, str]] = []
        self.sig_handlers: dict[int, object] = {}
        self.fail_open = fail_open
        self.on_cmd = on_cmd
        self.on_cts_poll = on_cts_poll
        self.stderr = io.StringIO()

    def monotonic(self) -> float:
        return self.clock

    def sleep(self, dt: float) -> None:
        self.events.append(("sleep", round(dt, 4)))
        self.clock += dt

    def open_tty(self, path: str, flags: int) -> int:
        if self.fail_open:
            raise OSError("open failed")
        self.events.append(("open", path, flags))
        return self.fd

    def close_tty(self, fd: int) -> None:
        self.events.append(("close", fd))
        self.closed = True

    def tcgetattr(self, fd: int) -> list[int]:
        assert fd == self.fd and not self.closed
        return list(self.attrs)

    def tcsetattr(self, fd: int, when: int, attrs: list[int]) -> None:
        assert fd == self.fd and not self.closed
        self.attrs = list(attrs)
        crtscts = bool(attrs[2] & termios.CRTSCTS)
        self.events.append(("tcsetattr", attrs[4], crtscts))

    def tcflush(self, fd: int, queue: int) -> None:
        assert fd == self.fd and not self.closed
        self.events.append(("tcflush", queue))

    def ioctl(self, fd: int, req: int, arg: object = 0) -> bytes | int:
        assert fd == self.fd and not self.closed
        if req == termios.TIOCMGET:
            if self.cts_index < len(self.cts_sequence):
                bits = self.cts_sequence[self.cts_index]
                self.cts_index += 1
            else:
                bits = self.last_cts
            self.events.append(("TIOCMGET", bits))
            if self.on_cts_poll is not None:
                self.on_cts_poll(self, len(self.events), bits)
            return struct.pack("i", bits)
        if req == bt.TIOCSETD:
            ldisc = struct.unpack("i", arg)[0]  # type: ignore[arg-type]
            self.events.append(("TIOCSETD", ldisc))
            return 0
        if req == bt.HCIUARTSETPROTO:
            self.events.append(("HCIUARTSETPROTO", arg))
            return 0
        raise AssertionError(f"Unexpected ioctl: {req:#x}")

    def write(self, fd: int, data: bytes) -> int:
        assert fd == self.fd and not self.closed
        self.tx_buf.extend(data)
        if len(self.tx_buf) >= 4 and self.tx_buf[0] == 0x01:
            plen = self.tx_buf[3]
            if len(self.tx_buf) >= 4 + plen:
                pkt = bytes(self.tx_buf[: 4 + plen])
                del self.tx_buf[: 4 + plen]
                opcode = struct.unpack_from("<H", pkt, 1)[0]
                self.tx_packets.append(pkt)
                self.tx_opcodes.append(opcode)
                self.events.append(("hci_tx", opcode, pkt[4:]))
                if self.on_cmd is not None:
                    self.on_cmd(self, opcode, pkt)
                if opcode in self.rx_script and self.rx_script[opcode]:
                    item = self.rx_script[opcode].pop(0)
                    self.rx_chunks.append(item)
                else:
                    self.rx_chunks.append(make_cmd_complete_evt(opcode))
        return len(data)

    def select(self, rlist: list[int], wlist: list[int], xlist: list[int], timeout: float | None = None):
        if wlist:
            return ([], list(wlist), [])
        if rlist:
            if self.rx_chunks:
                return (list(rlist), [], [])
            self.clock += timeout if timeout is not None else 0.0
            return ([], [], [])
        return ([], [], [])

    def read(self, fd: int, n: int) -> bytes:
        assert fd == self.fd and not self.closed
        if not self.rx_chunks:
            raise BlockingIOError("EAGAIN")
        nxt = self.rx_chunks.pop(0)
        if isinstance(nxt, Exception):
            raise nxt
        return nxt[:n]

    def run_main(self, notify_socket: str | None = "/run/systemd/notify", pause_triggers_sigterm: bool = True) -> int:
        harness = self

        class FakeSocket:
            def __init__(self, family: int, stype: int) -> None:
                self.family = family
                self.stype = stype

            def __enter__(self):
                return self

            def __exit__(self, *_args):
                return False

            def sendto(self, data: bytes, addr: str) -> int:
                harness.notify_messages.append((addr, data.decode("utf-8")))
                harness.events.append(("sd_notify", addr, data.decode("utf-8")))
                return len(data)

        def fake_exists(path: str) -> bool:
            if path == bt.RFKILL_STATE:
                return True
            if path == bt.BDADDR_FILE:
                return harness.bdaddr_text is not None
            if path == bt.FW_CANDIDATES[0]:
                return True
            return False

        def fake_open_file(path: str, mode: str = "r", *args, **kwargs):
            if path == bt.FW_CANDIDATES[0] and "b" in mode:
                return io.BytesIO(harness.fw_bytes)
            if path == bt.RFKILL_STATE and "w" in mode:
                buf = io.StringIO()
                orig_close = buf.close

                def capture_close():
                    harness.rfkill_writes.append(buf.getvalue())
                    harness.events.append(("rfkill", buf.getvalue().strip()))
                    orig_close()

                buf.close = capture_close  # type: ignore[method-assign]
                return buf
            if path == bt.BDADDR_FILE and harness.bdaddr_text is not None:
                return io.StringIO(harness.bdaddr_text + "\n")
            raise FileNotFoundError(path)

        def fake_signal(signum: int, handler: object) -> object:
            harness.sig_handlers[signum] = handler
            return None

        def fake_pause() -> None:
            handler = harness.sig_handlers.get(signal.SIGTERM)
            if pause_triggers_sigterm and callable(handler):
                handler(signal.SIGTERM, None)
            else:
                raise AssertionError("signal.pause called without stop trigger")

        env = {k: v for k, v in os.environ.items() if k != "NOTIFY_SOCKET"}
        if notify_socket is not None:
            env["NOTIFY_SOCKET"] = notify_socket

        with (
            mock.patch.dict(os.environ, env, clear=True),
            mock.patch.object(bt.sys, "stderr", self.stderr),
            mock.patch.object(bt.os.path, "exists", side_effect=fake_exists),
            mock.patch.object(bt.glob, "glob", return_value=[]),
            mock.patch("builtins.open", side_effect=fake_open_file),
            mock.patch.object(bt.os, "open", side_effect=self.open_tty),
            mock.patch.object(bt.os, "close", side_effect=self.close_tty),
            mock.patch.object(bt.os, "write", side_effect=self.write),
            mock.patch.object(bt.os, "read", side_effect=self.read),
            mock.patch.object(bt.termios, "tcgetattr", side_effect=self.tcgetattr),
            mock.patch.object(bt.termios, "tcsetattr", side_effect=self.tcsetattr),
            mock.patch.object(bt.termios, "tcflush", side_effect=self.tcflush),
            mock.patch.object(bt.fcntl, "ioctl", side_effect=self.ioctl),
            mock.patch.object(bt.select, "select", side_effect=self.select),
            mock.patch.object(bt.socket, "socket", side_effect=FakeSocket),
            mock.patch.object(bt.time, "monotonic", side_effect=self.monotonic),
            mock.patch.object(bt.time, "sleep", side_effect=self.sleep),
            mock.patch.object(bt.signal, "signal", side_effect=fake_signal),
            mock.patch.object(bt.signal, "pause", side_effect=fake_pause),
        ):
            return bt.main()


class TestHerolteBtAttach(unittest.TestCase):
    def test_01_crtscts_off_during_115200_handshake_then_on_at_3mbps(self):
        # Transient CTS glitch at 3 Mbps: high, low, low, high, high -> must wait for 2 consecutive highs.
        cts_seq = [
            termios.TIOCM_CTS,
            0,
            0,
            termios.TIOCM_CTS,
            termios.TIOCM_CTS,
        ]
        h = FakeUartHarness(cts_sequence=cts_seq)
        rc = h.run_main()
        self.assertEqual(rc, 0)
        self.assertEqual(h.attrs, h.initial_attrs)

        # Locate exact sequence indices
        open_idx = h.events.index(("open", bt.TTY_DEV, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK))
        first_off_idx = h.events.index(("tcsetattr", termios.B115200, False))
        first_flush_idx = h.events.index(("tcflush", termios.TCIOFLUSH))
        first_tx_idx = next(i for i, e in enumerate(h.events) if e[0] == "hci_tx")
        baud_3m_idx = h.events.index(("tcsetattr", termios.B3000000, True))
        first_cts_idx = next(i for i, e in enumerate(h.events) if e[0] == "TIOCMGET")

        self.assertLess(open_idx, first_off_idx)
        self.assertLess(first_off_idx, first_flush_idx)
        self.assertLess(first_flush_idx, first_tx_idx)
        self.assertLess(first_tx_idx, baud_3m_idx)
        self.assertLess(baud_3m_idx, first_cts_idx)

        # No CRTSCTS=True and no TIOCMGET CTS prerequisite during 115200 baud ROM/fw handshake
        pre_3m_events = h.events[open_idx:baud_3m_idx]
        self.assertNotIn(("tcsetattr", termios.B115200, True), pre_3m_events)
        self.assertFalse(any(e[0] == "TIOCMGET" for e in pre_3m_events))

        # All 5 wait_for_cts TIOCMGET polls happen after 3 Mbps CRTSCTS=True and before post-3Mbps HCI_Reset
        post_3m_reset_idx = next(
            i for i in range(baud_3m_idx, len(h.events)) if h.events[i][0] == "hci_tx" and h.events[i][1] == 0x0C03
        )
        cts_polls = [e for e in h.events[baud_3m_idx:post_3m_reset_idx] if e[0] == "TIOCMGET"]
        self.assertEqual(
            [e[1] for e in cts_polls],
            [termios.TIOCM_CTS, 0, 0, termios.TIOCM_CTS, termios.TIOCM_CTS],
        )

    def test_02_cts_timeout_at_3mbps_fails_honestly_without_sd_notify(self):
        # DTR|RTS asserted (0x0006), CTS (0x0020) never asserted after switching to 3 Mbps
        h = FakeUartHarness(cts_sequence=[0x0006])
        rc = h.run_main()
        self.assertNotEqual(rc, 0)
        self.assertEqual(h.notify_messages, [])
        self.assertEqual(h.tx_opcodes[-1], 0xFC18)
        self.assertTrue(h.closed)
        self.assertEqual(h.attrs, h.initial_attrs)

        stderr_text = h.stderr.getvalue()
        self.assertIn("TIOCM_CTS did not stabilize", stderr_text)
        self.assertIn("TIOCMGET=0x0006", stderr_text)

        # Verify safe_close_tty ordering at teardown: crtscts=False -> tcflush -> restore orig_termios -> os.close
        close_idx = h.events.index(("close", h.fd))
        self.assertEqual(
            h.events[close_idx - 3 : close_idx + 1],
            [
                ("tcsetattr", termios.B3000000, False),
                ("tcflush", termios.TCIOFLUSH),
                ("tcsetattr", termios.B115200, True),
                ("close", h.fd),
            ],
        )

    def test_03_safe_close_tty_on_hci_timeout_and_pre_attach_sigterm(self):
        # (a) HCI TimeoutError on 0xFC2E (after initial 0x0C03 succeeds)
        h_to = FakeUartHarness(rx_script={0xFC2E: [BlockingIOError("EAGAIN")]})
        rc_to = h_to.run_main()
        self.assertEqual(rc_to, 1)
        self.assertEqual(h_to.notify_messages, [])
        self.assertTrue(h_to.closed)
        self.assertEqual(h_to.attrs, h_to.initial_attrs)
        close_idx = h_to.events.index(("close", h_to.fd))
        self.assertEqual(
            h_to.events[close_idx - 3 : close_idx + 1],
            [
                ("tcsetattr", termios.B115200, False),
                ("tcflush", termios.TCIOFLUSH),
                ("tcsetattr", termios.B115200, True),
                ("close", h_to.fd),
            ],
        )

        # (b) Pre-attach SIGTERM mid-startup (during 0xFC2E before HCIUARTSETPROTO)
        def send_pre_attach_sigterm(harness: FakeUartHarness, opcode: int, _pkt: bytes) -> None:
            if opcode == 0xFC2E:
                handler = harness.sig_handlers[signal.SIGTERM]
                handler(signal.SIGTERM, None)  # type: ignore[operator]

        h_sig = FakeUartHarness(on_cmd=send_pre_attach_sigterm)
        rc_sig = h_sig.run_main()
        self.assertEqual(rc_sig, 128 + signal.SIGTERM)
        self.assertEqual(h_sig.notify_messages, [])
        self.assertTrue(h_sig.closed)
        self.assertEqual(h_sig.attrs, h_sig.initial_attrs)
        self.assertNotIn(("HCIUARTSETPROTO", bt.HCI_UART_H4), h_sig.events)
        sig_close_idx = h_sig.events.index(("close", h_sig.fd))
        self.assertEqual(
            h_sig.events[sig_close_idx - 3 : sig_close_idx + 1],
            [
                ("tcsetattr", termios.B115200, False),
                ("tcflush", termios.TCIOFLUSH),
                ("tcsetattr", termios.B115200, True),
                ("close", h_sig.fd),
            ],
        )

    def test_04_safe_close_tty_edge_cases(self):
        # None / negative fd must be no-op
        bt.safe_close_tty(None)
        bt.safe_close_tty(-1)

        # os.close still runs even if tcgetattr/tcflush/tcsetattr raise
        orig = [0, 0, termios.CS8 | termios.CLOCAL | termios.CREAD, 0, termios.B115200, termios.B115200]
        with (
            mock.patch.object(bt.termios, "tcgetattr", side_effect=termios.error("bad fd")),
            mock.patch.object(bt.termios, "tcflush", side_effect=OSError("bad flush")),
            mock.patch.object(bt.termios, "tcsetattr", side_effect=termios.error("bad setattr")) as m_setattr,
            mock.patch.object(bt.os, "close") as m_close,
        ):
            bt.safe_close_tty(99, orig)
        m_setattr.assert_called_once_with(99, termios.TCSANOW, orig)
        m_close.assert_called_once_with(99)

    def test_05_nonblocking_write_all_and_read_evt(self):
        # write_all: handles BlockingIOError, InterruptedError, and short writes via select
        pkt = b"\x01\x03\x0c\x04ABCD"
        outcomes: list[int | Exception] = [
            BlockingIOError("EAGAIN"),
            3,
            InterruptedError("EINTR"),
            2,
            BlockingIOError("EAGAIN"),
            3,
        ]
        written_slices: list[bytes] = []
        now = [0.0]

        def fake_write(_fd: int, data: bytes) -> int:
            res = outcomes.pop(0)
            if isinstance(res, Exception):
                raise res
            written_slices.append(data[:res])
            return res

        def fake_select(_r, w, _x, _rem):
            now[0] += 0.01
            return ([], w, [])

        with (
            mock.patch.object(bt.os, "write", side_effect=fake_write),
            mock.patch.object(bt.select, "select", side_effect=fake_select),
            mock.patch.object(bt.time, "monotonic", side_effect=lambda: now[0]),
        ):
            bt.write_all(7, pkt, timeout=1.0)
        self.assertEqual(b"".join(written_slices), pkt)

        # write_all: select timeout raises TimeoutError
        with (
            mock.patch.object(bt.os, "write", side_effect=BlockingIOError("EAGAIN")),
            mock.patch.object(bt.select, "select", return_value=([], [], [])),
            mock.patch.object(bt.time, "monotonic", side_effect=[0.0, 0.1]),
        ):
            with self.assertRaises(TimeoutError):
                bt.write_all(7, pkt, timeout=1.0)

        # read_evt: handles BlockingIOError, InterruptedError, discards stale leading non-0x04 bytes
        expected_evt = make_cmd_complete_evt(0x0C03)
        read_chunks: list[bytes | Exception] = [
            BlockingIOError("EAGAIN"),
            b"\x00\xff\x11",
            InterruptedError("EINTR"),
            b"\xaa" + expected_evt[:2],
            expected_evt[2:4],
            expected_evt[4:],
        ]

        def fake_read(_fd: int, _n: int) -> bytes:
            item = read_chunks.pop(0)
            if isinstance(item, Exception):
                raise item
            return item

        with (
            mock.patch.object(bt.os, "read", side_effect=fake_read),
            mock.patch.object(bt.select, "select", return_value=([7], [], [])),
            mock.patch.object(bt.time, "monotonic", return_value=0.0),
        ):
            evt = bt.read_evt(7, timeout=1.0)
        self.assertEqual(evt, expected_evt)

        # read_evt: timeout raises TimeoutError with partial hex
        with (
            mock.patch.object(bt.os, "read", return_value=b"\x04\x0e"),
            mock.patch.object(bt.select, "select", return_value=([7], [], [])),
            mock.patch.object(bt.time, "monotonic", side_effect=[0.0, 0.1, 0.2, 1.5]),
        ):
            with self.assertRaises(TimeoutError) as ctx:
                bt.read_evt(7, timeout=1.0)
        self.assertIn("040e", str(ctx.exception))

    def test_06_hcd_bounds_validation(self):
        # Valid multi-command .hcd
        valid_fw = (
            make_hcd_record(0xFC4C, b"\x01\x02\x03")
            + make_hcd_record(0xFC4E, b"")
            + make_hcd_record(0xFC4F, b"\x99")
        )
        self.assertEqual(
            bt.parse_hcd_commands(valid_fw),
            [(0xFC4C, b"\x01\x02\x03"), (0xFC4E, b""), (0xFC4F, b"\x99")],
        )

        # Table-driven corrupt/truncated .hcd cases must raise ValueError (not struct.error)
        bad_cases = [
            ("empty", b""),
            ("short_header_1b", b"\x4c"),
            ("short_header_2b", b"\x4c\xfc"),
            ("trailing_short_header", make_hcd_record(0xFC4C, b"\x01") + b"\x4e\xfc"),
            ("truncated_payload", struct.pack("<HB", 0xFC4C, 5) + b"\x01\x02"),
            ("second_record_truncated_payload", make_hcd_record(0xFC4C, b"\x01") + struct.pack("<HB", 0xFC4E, 4) + b"\xaa"),
        ]
        for name, raw in bad_cases:
            with self.subTest(case=name):
                with self.assertRaises(ValueError):
                    bt.parse_hcd_commands(raw)

        # main() fails cleanly on corrupt .hcd without touching tty or sd_notify
        h = FakeUartHarness(fw_bytes=struct.pack("<HB", 0xFC4C, 8) + b"\x01")
        rc = h.run_main()
        self.assertEqual(rc, 1)
        self.assertEqual(h.notify_messages, [])
        self.assertFalse(any(e[0] == "open" for e in h.events))

    def test_07_initial_hci_reset_single_retry_recovery_and_second_timeout_fail(self):
        # 1st 0x0C03 times out -> tcflush + verify_cts + retry succeeds -> READY=1
        h_rec = FakeUartHarness(
            cts_sequence=[termios.TIOCM_CTS] * 10,
            rx_script={0x0C03: [BlockingIOError("EAGAIN"), make_cmd_complete_evt(0x0C03)]},
        )
        rc_rec = h_rec.run_main()
        self.assertEqual(rc_rec, 0)
        self.assertIn("WARNING: initial HCI_Reset (0x0C03) timed out", h_rec.stderr.getvalue())
        # Two 0x0C03 sends before 0xFC2E, plus post-fw 0x0C03 and post-3Mbps 0x0C03
        self.assertEqual(h_rec.tx_opcodes[:3], [0x0C03, 0x0C03, 0xFC2E])
        self.assertEqual(len(h_rec.notify_messages), 1)
        self.assertTrue(h_rec.notify_messages[0][1].startswith("READY=1"))

        # Both 1st and 2nd 0x0C03 time out -> fail honestly with safe_close_tty, NO READY=1
        h_fail = FakeUartHarness(
            cts_sequence=[termios.TIOCM_CTS] * 10,
            rx_script={0x0C03: [BlockingIOError("EAGAIN"), BlockingIOError("EAGAIN")]},
        )
        rc_fail = h_fail.run_main()
        self.assertEqual(rc_fail, 1)
        self.assertEqual(h_fail.tx_opcodes, [0x0C03, 0x0C03])
        self.assertEqual(h_fail.notify_messages, [])
        self.assertTrue(h_fail.closed)

    def test_08_full_3mbps_bdaddr_attach_and_sd_notify(self):
        h = FakeUartHarness(
            cts_sequence=[termios.TIOCM_CTS] * 10,
            bdaddr_text="11:22:33:44:55:66",
            fw_bytes=make_hcd_record(0xFC4C, b"\x10\x20") + make_hcd_record(0xFC4E, b"\x30"),
        )
        rc = h.run_main(notify_socket="@/org/freedesktop/systemd1/notify")
        self.assertEqual(rc, 0)

        # rfkill toggled 0 -> 1 with only 0.4s low pulse sleep (no 0.8s post-power-on sleep)
        self.assertEqual(h.rfkill_writes, ["0\n", "1\n"])
        self.assertNotIn(("sleep", 0.8), h.events)

        # Exact HCI opcode sequence
        self.assertEqual(
            h.tx_opcodes,
            [0x0C03, 0xFC2E, 0xFC4C, 0xFC4E, 0x0C03, 0xFC01, 0xFC18, 0x0C03],
        )

        # BDADDR payload is little-endian reversed
        bdaddr_evt = [e for e in h.events if e[0] == "hci_tx" and e[1] == 0xFC01][0]
        self.assertEqual(bdaddr_evt[2], bytes.fromhex("665544332211"))

        # 0xFC18 payload requests 3,000,000 baud, followed by B3000000+CRTSCTS and wait_for_cts
        baud_cmd_evt = [e for e in h.events if e[0] == "hci_tx" and e[1] == 0xFC18][0]
        self.assertEqual(baud_cmd_evt[2], struct.pack("<HI", 0, 3000000))
        fc18_idx = h.events.index(baud_cmd_evt)
        self.assertEqual(h.events[fc18_idx + 1], ("tcsetattr", termios.B3000000, True))
        self.assertEqual(h.events[fc18_idx + 2], ("sleep", 0.05))
        self.assertEqual(h.events[fc18_idx + 3], ("TIOCMGET", termios.TIOCM_CTS))
        self.assertEqual(h.events[fc18_idx + 4], ("sleep", bt.CTS_POLL_INTERVAL))
        self.assertEqual(h.events[fc18_idx + 5], ("TIOCMGET", termios.TIOCM_CTS))

        # Line discipline + H4 proto + abstract sd_notify
        tiocsetd_idx = h.events.index(("TIOCSETD", bt.N_HCI))
        h4_idx = h.events.index(("HCIUARTSETPROTO", bt.HCI_UART_H4))
        notify_idx = next(i for i, e in enumerate(h.events) if e[0] == "sd_notify")
        self.assertLess(tiocsetd_idx, h4_idx)
        self.assertLess(h4_idx, notify_idx)
        self.assertEqual(
            h.notify_messages,
            [("\0/org/freedesktop/systemd1/notify", "READY=1\nSTATUS=hci0 attached\n")],
        )

    def test_09_read_bdaddr_bytes_and_missing_bdaddr_fallback(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "bt_addr"
            p.write_text("00:11:22:33:44:55\n", encoding="ascii")
            self.assertEqual(bt.read_bdaddr_bytes(str(p)), bytes.fromhex("554433221100"))
            p.write_text("bad-addr\n", encoding="ascii")
            with self.assertRaises(ValueError):
                bt.read_bdaddr_bytes(str(p))

        # Missing bt_addr still succeeds without 0xFC01
        h = FakeUartHarness(cts_sequence=[termios.TIOCM_CTS] * 10, bdaddr_text=None)
        self.assertEqual(h.run_main(), 0)
        self.assertNotIn(0xFC01, h.tx_opcodes)

    def test_10_systemd_unit_rootfs_and_no_forbidden_workarounds(self):
        unit_text = BT_SERVICE_PATH.read_text(encoding="utf-8")
        sections = parse_systemd_unit(unit_text)

        self.assertEqual(sections["Unit"]["After"], ["android-mount.service systemd-rfkill.service"])
        self.assertEqual(sections["Unit"]["Wants"], ["android-mount.service"])
        self.assertEqual(sections["Unit"]["Before"], ["bluetooth.service"])
        self.assertEqual(sections["Unit"]["ConditionPathExists"], ["/dev/ttySAC1"])
        self.assertEqual(sections["Unit"]["StartLimitIntervalSec"], ["120"])
        self.assertEqual(sections["Unit"]["StartLimitBurst"], ["3"])

        self.assertEqual(sections["Service"]["Type"], ["notify"])
        self.assertEqual(sections["Service"]["NotifyAccess"], ["main"])
        self.assertEqual(sections["Service"]["ExecStart"], ["/usr/local/bin/herolte-bt-attach"])
        self.assertEqual(sections["Service"]["Restart"], ["on-failure"])
        self.assertEqual(sections["Service"]["RestartSec"], ["3s"])
        self.assertEqual(sections["Service"]["TimeoutStartSec"], ["20"])
        self.assertEqual(sections["Service"]["StandardOutput"], ["journal"])
        self.assertEqual(sections["Service"]["StandardError"], ["journal"])
        self.assertNotIn("Type=simple", unit_text)

        self.assertEqual(sections["Install"]["WantedBy"], ["bluetooth.target", "multi-user.target"])

        # Verify reset_rfkill has only the 0.4s reset pulse and no blind 0.8s post-power-on sleep
        src = BT_ATTACH_PATH.read_text(encoding="utf-8")
        tree = ast.parse(src)
        reset_fn = next(
            node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "reset_rfkill"
        )
        sleep_args = [
            call.args[0].value
            for call in ast.walk(reset_fn)
            if isinstance(call, ast.Call)
            and isinstance(call.func, ast.Attribute)
            and call.func.attr == "sleep"
            and call.args
            and isinstance(call.args[0], ast.Constant)
        ]
        self.assertEqual(sleep_args, [0.4])

        # Verify rootfs script installs extracted service files before chroot and checks them in DRY_RUN
        rootfs_script = BUILD_ROOTFS_PATH.read_text(encoding="utf-8")
        self.assertIn("devices/samsung/herolte/services/herolte-bt-attach.py", rootfs_script)
        self.assertIn("devices/samsung/herolte/services/herolte-bluetooth.service", rootfs_script)
        install_pos = rootfs_script.index('"$ROOTFS/usr/local/bin/herolte-bt-attach"')
        chroot_pos = rootfs_script.index('chroot "$ROOTFS"')
        self.assertLess(install_pos, chroot_pos)


if __name__ == "__main__":
    unittest.main()
