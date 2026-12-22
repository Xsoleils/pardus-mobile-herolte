#!/usr/bin/env python3
"""
Pardus Mobile 23 (herolte) Splash Renderer (AyYildiz)
- Early boot (--mode fb0): writes directly to /dev/fb0 before hwcomposer starts,
  guarded against Exynos 8890 decon_f / 13a10000.sysmmu stale-IOVA panics.
- Wayland (--mode wayland): renders an animated GTK3 + GtkLayerShell overlay
  splash for session startup handoff and shutdown/reboot.
"""
import argparse
import ctypes
import fcntl
import mmap
import os
import subprocess
import sys
import time

THEME_DIR = "/usr/share/plymouth/themes/ayyildiz"
FB_DEV = "/dev/fb0"

FBIOGET_VSCREENINFO = 0x4600
FBIOGET_FSCREENINFO = 0x4602
FBIOPAN_DISPLAY = 0x4606
FBIOBLANK = 0x4611
FB_BLANK_UNBLANK = 0

# Early boot decon_fb_alloc_memory allocates 1440x5120x4 = 29,491,200 bytes.
# Once hwcomposer runs S3CFB_WIN_CONFIG, smem_len shrinks to 14,757,888 and
# yres_virtual shrinks to 2560; calling FBIOPAN_DISPLAY afterwards faults sysmmu.
MIN_BOOT_FB_SMEM_LEN = 29491200


class FbFixScreeninfo(ctypes.Structure):
    _fields_ = [
        ("id", ctypes.c_char * 16),
        ("smem_start", ctypes.c_ulong),
        ("smem_len", ctypes.c_uint32),
        ("type", ctypes.c_uint32),
        ("type_aux", ctypes.c_uint32),
        ("visual", ctypes.c_uint32),
        ("xpanstep", ctypes.c_uint16),
        ("ypanstep", ctypes.c_uint16),
        ("ywrapstep", ctypes.c_uint16),
        ("line_length", ctypes.c_uint32),
        ("mmio_start", ctypes.c_ulong),
        ("mmio_len", ctypes.c_uint32),
        ("accel", ctypes.c_uint32),
        ("capabilities", ctypes.c_uint16),
        ("reserved", ctypes.c_uint16 * 2),
    ]


class FbBitfield(ctypes.Structure):
    _fields_ = [
        ("offset", ctypes.c_uint32),
        ("length", ctypes.c_uint32),
        ("msb_right", ctypes.c_uint32),
    ]


class FbVarScreeninfo(ctypes.Structure):
    _fields_ = [
        ("xres", ctypes.c_uint32),
        ("yres", ctypes.c_uint32),
        ("xres_virtual", ctypes.c_uint32),
        ("yres_virtual", ctypes.c_uint32),
        ("xoffset", ctypes.c_uint32),
        ("yoffset", ctypes.c_uint32),
        ("bits_per_pixel", ctypes.c_uint32),
        ("grayscale", ctypes.c_uint32),
        ("red", FbBitfield),
        ("green", FbBitfield),
        ("blue", FbBitfield),
        ("transp", FbBitfield),
        ("nonstd", ctypes.c_uint32),
        ("activate", ctypes.c_uint32),
        ("height", ctypes.c_uint32),
        ("width", ctypes.c_uint32),
        ("accel_flags", ctypes.c_uint32),
        ("pixclock", ctypes.c_uint32),
        ("left_margin", ctypes.c_uint32),
        ("right_margin", ctypes.c_uint32),
        ("upper_margin", ctypes.c_uint32),
        ("lower_margin", ctypes.c_uint32),
        ("hsync_len", ctypes.c_uint32),
        ("vsync_len", ctypes.c_uint32),
        ("sync", ctypes.c_uint32),
        ("vmode", ctypes.c_uint32),
        ("rotate", ctypes.c_uint32),
        ("colorspace", ctypes.c_uint32),
        ("reserved", ctypes.c_uint32 * 4),
    ]


def _hwcomposer_is_active() -> bool:
    try:
        res = subprocess.run(
            ["systemctl", "is-active", "--quiet", "android-service@hwcomposer.service"],
            check=False,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            timeout=2,
        )
        if res.returncode == 0:
            return True
    except (OSError, subprocess.SubprocessError):
        return False
    try:
        res = subprocess.run(
            ["pgrep", "-f", "composer@2.1-service"],
            check=False,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            timeout=2,
        )
        if res.returncode == 0:
            return True
    except (OSError, subprocess.SubprocessError):
        return False
    return False


def _draw_png_scaled(ctx, png_path: str, cx: float, cy: float, target_w: float) -> None:
    import cairo

    if not os.path.exists(png_path):
        return
    src = cairo.ImageSurface.create_from_png(png_path)
    sw, sh = src.get_width(), src.get_height()
    if sw <= 0 or sh <= 0:
        return
    scale = target_w / sw
    dw = sw * scale
    dh = sh * scale
    ctx.save()
    ctx.translate(cx - dw / 2.0, cy - dh / 2.0)
    ctx.scale(scale, scale)
    ctx.set_source_surface(src, 0, 0)
    ctx.paint()
    ctx.restore()


def render_fb0_buffer(vinfo: FbVarScreeninfo, finfo: FbFixScreeninfo) -> bytes:
    import cairo

    w = vinfo.xres or 1440
    h = vinfo.yres or 2560
    stride = finfo.line_length or (w * 4)
    surface = cairo.ImageSurface.create_for_data(
        bytearray(stride * h), cairo.FORMAT_ARGB32, w, h, stride
    )
    ctx = cairo.Context(surface)

    # Dark Pardus slate background (#0b0f17)
    ctx.set_source_rgb(0x0B / 255.0, 0x0F / 255.0, 0x17 / 255.0)
    ctx.paint()

    _draw_png_scaled(ctx, os.path.join(THEME_DIR, "logo.png"), w * 0.5, h * 0.40, w * 0.42)
    star_path = os.path.join(THEME_DIR, "star_0_6.png")
    for sx_frac, sy_frac in [(0.26, 0.28), (0.74, 0.30), (0.22, 0.56), (0.78, 0.54)]:
        _draw_png_scaled(ctx, star_path, w * sx_frac, h * sy_frac, w * 0.05)
    _draw_png_scaled(ctx, os.path.join(THEME_DIR, "logo_bottom.png"), w * 0.5, h * 0.84, w * 0.34)

    # Subtle progress bar track & active Pardus cyan/blue segment
    bar_w = w * 0.38
    bar_h = max(8.0, h / 240.0)
    bar_x = (w - bar_w) / 2.0
    bar_y = h * 0.58
    ctx.set_source_rgb(0x1E / 255.0, 0x29 / 255.0, 0x3B / 255.0)
    ctx.rectangle(bar_x, bar_y, bar_w, bar_h)
    ctx.fill()
    ctx.set_source_rgb(0x38 / 255.0, 0xBD / 255.0, 0xF8 / 255.0)
    ctx.rectangle(bar_x, bar_y, bar_w * 0.42, bar_h)
    ctx.fill()

    surface.flush()
    return bytes(surface.get_data())


def run_fb0(allow_live_mmap: bool = False) -> int:
    if not os.path.exists(FB_DEV):
        print(f"pardus-splash: {FB_DEV} not found", file=sys.stderr)
        return 1

    hwc_active = _hwcomposer_is_active()
    fd = os.open(FB_DEV, os.O_RDWR)
    try:
        finfo = FbFixScreeninfo()
        vinfo = FbVarScreeninfo()
        fcntl.ioctl(fd, FBIOGET_FSCREENINFO, finfo)
        fcntl.ioctl(fd, FBIOGET_VSCREENINFO, vinfo)

        clean_boot_fb = (
            not hwc_active
            and finfo.smem_len >= MIN_BOOT_FB_SMEM_LEN
            and vinfo.yres_virtual >= vinfo.yres * 2
        )

        if not clean_boot_fb and not (allow_live_mmap and hwc_active):
            print(
                f"pardus-splash: skipping fb0 write (hwc_active={hwc_active}, "
                f"smem_len={finfo.smem_len}, yvirt={vinfo.yres_virtual}) to protect decon_f/sysmmu"
            )
            return 0

        if vinfo.bits_per_pixel != 32:
            print(f"pardus-splash: unsupported bpp={vinfo.bits_per_pixel}", file=sys.stderr)
            return 1

        frame = render_fb0_buffer(vinfo, finfo)
        map_len = finfo.line_length * vinfo.yres
        mm = mmap.mmap(fd, map_len, mmap.MAP_SHARED, mmap.PROT_READ | mmap.PROT_WRITE)
        try:
            mm[: len(frame)] = frame
            sample = bytes(mm[:map_len:256])
            nonzero = sum(1 for b in sample if b != 0)
        finally:
            mm.close()

        if clean_boot_fb:
            try:
                fcntl.ioctl(fd, FBIOBLANK, FB_BLANK_UNBLANK)
            except OSError:
                pass
            vinfo.xoffset = 0
            vinfo.yoffset = 0
            fcntl.ioctl(fd, FBIOPAN_DISPLAY, vinfo)
            print(
                f"pardus-splash: fb0 boot splash rendered ({vinfo.xres}x{vinfo.yres}, "
                f"smem={hex(finfo.smem_start)}, sample_nonzero={nonzero})"
            )
        else:
            print(
                f"pardus-splash: fb0 mmap write verified without pan ({vinfo.xres}x{vinfo.yres}, "
                f"smem={hex(finfo.smem_start)}, sample_nonzero={nonzero})"
            )
    finally:
        os.close(fd)
    return 0


def _ensure_wayland_env() -> bool:
    if not os.environ.get("XDG_RUNTIME_DIR") and os.path.isdir("/run/user/1000"):
        os.environ["XDG_RUNTIME_DIR"] = "/run/user/1000"
    runtime_dir = os.environ.get("XDG_RUNTIME_DIR", "")
    if not os.environ.get("WAYLAND_DISPLAY"):
        for cand in ("wayland-0", "wayland-1"):
            if runtime_dir and os.path.exists(os.path.join(runtime_dir, cand)):
                os.environ["WAYLAND_DISPLAY"] = cand
                break
    os.environ.setdefault("GDK_BACKEND", "wayland")
    return bool(
        runtime_dir
        and os.environ.get("WAYLAND_DISPLAY")
        and os.path.exists(os.path.join(runtime_dir, os.environ["WAYLAND_DISPLAY"]))
    )


def _preload_layer_shell() -> None:
    try:
        ctypes.CDLL("libgtk-layer-shell.so.0", mode=ctypes.RTLD_GLOBAL)
    except OSError:
        pass


def run_wayland(duration: float, message: str, save_screenshot: str = "") -> int:
    if not _ensure_wayland_env():
        print("pardus-splash: Wayland display socket unavailable", file=sys.stderr)
        return 1

    _preload_layer_shell()
    import gi

    gi.require_version("Gtk", "3.0")
    gi.require_version("Gdk", "3.0")
    gi.require_version("GdkPixbuf", "2.0")
    gi.require_version("GtkLayerShell", "0.1")
    from gi.repository import Gdk, GdkPixbuf, GLib, Gtk, GtkLayerShell

    css = b"""
    window {
        background-color: #0b0f17;
        color: #f8fafc;
        font-family: "Cantarell", "DejaVu Sans", sans-serif;
    }
    .splash-msg {
        font-size: 14px;
        font-weight: 500;
        color: rgba(248, 250, 252, 0.88);
    }
    progressbar trough {
        min-height: 6px;
        border-radius: 999px;
        background-color: rgba(255, 255, 255, 0.14);
    }
    progressbar progress {
        min-height: 6px;
        border-radius: 999px;
        background-color: #38bdf8;
    }
    """
    provider = Gtk.CssProvider()
    provider.load_from_data(css)
    Gtk.StyleContext.add_provider_for_screen(
        Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
    )

    win = Gtk.Window()
    win.set_decorated(False)
    GtkLayerShell.init_for_window(win)
    GtkLayerShell.set_namespace(win, "pardus-splash")
    GtkLayerShell.set_layer(win, GtkLayerShell.Layer.OVERLAY)
    for edge in (
        GtkLayerShell.Edge.TOP,
        GtkLayerShell.Edge.BOTTOM,
        GtkLayerShell.Edge.LEFT,
        GtkLayerShell.Edge.RIGHT,
    ):
        GtkLayerShell.set_anchor(win, edge, True)
    GtkLayerShell.set_exclusive_zone(win, -1)
    GtkLayerShell.set_keyboard_mode(win, GtkLayerShell.KeyboardMode.NONE)

    root = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=18)
    root.set_border_width(32)
    sp_top = Gtk.Box()
    sp_top.set_vexpand(True)
    root.pack_start(sp_top, True, True, 0)

    logo_path = os.path.join(THEME_DIR, "logo.png")
    if os.path.exists(logo_path):
        pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(logo_path, 196, 146, True)
        img_logo = Gtk.Image.new_from_pixbuf(pb)
        root.pack_start(img_logo, False, False, 0)

    star_frames = []
    for i in range(1, 7):
        sp = os.path.join(THEME_DIR, f"star_0_{i}.png")
        if os.path.exists(sp):
            star_frames.append(GdkPixbuf.Pixbuf.new_from_file_at_scale(sp, 26, 26, True))
    img_star = Gtk.Image()
    if star_frames:
        img_star.set_from_pixbuf(star_frames[-1])
        root.pack_start(img_star, False, False, 0)

    pbar = Gtk.ProgressBar()
    pbar.set_fraction(0.25)
    pbar.set_size_request(210, -1)
    pbar.set_halign(Gtk.Align.CENTER)
    root.pack_start(pbar, False, False, 4)

    lbl = Gtk.Label(label=message)
    lbl.get_style_context().add_class("splash-msg")
    root.pack_start(lbl, False, False, 0)

    sp_bot = Gtk.Box()
    sp_bot.set_vexpand(True)
    root.pack_start(sp_bot, True, True, 0)

    bottom_path = os.path.join(THEME_DIR, "logo_bottom.png")
    if os.path.exists(bottom_path):
        pb_bot = GdkPixbuf.Pixbuf.new_from_file_at_scale(bottom_path, 170, 66, True)
        img_bot = Gtk.Image.new_from_pixbuf(pb_bot)
        root.pack_end(img_bot, False, False, 18)

    win.add(root)
    win.show_all()

    start_ts = time.monotonic()
    state = {"idx": 0, "shot_done": False}

    def _tick():
        elapsed = time.monotonic() - start_ts
        frac = min(1.0, max(0.1, elapsed / max(0.2, duration)))
        pbar.set_fraction(frac)
        if star_frames:
            state["idx"] = (state["idx"] + 1) % len(star_frames)
            img_star.set_from_pixbuf(star_frames[state["idx"]])
        if save_screenshot and not state["shot_done"] and elapsed >= min(0.4, duration * 0.4):
            state["shot_done"] = True
            subprocess.Popen(
                ["grim", save_screenshot],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
        if elapsed >= duration:
            Gtk.main_quit()
            return False
        return True

    GLib.timeout_add(90, _tick)
    Gtk.main()
    return 0


def _shutdown_pending() -> bool:
    try:
        out = subprocess.check_output(
            ["systemctl", "list-jobs", "--no-legend"],
            stderr=subprocess.DEVNULL,
            timeout=2,
        ).decode("utf-8", errors="ignore")
        for target in ("poweroff.target", "reboot.target", "halt.target", "shutdown.target"):
            if target in out:
                return True
    except (OSError, subprocess.SubprocessError):
        return False
    return False


def main() -> int:
    parser = argparse.ArgumentParser(description="Pardus Mobile AyYildiz Splash")
    parser.add_argument("--mode", choices=("auto", "fb0", "wayland"), default="auto")
    parser.add_argument("--duration", type=float, default=1.5)
    parser.add_argument("--message", default="Pardus Mobile 23 Başlatılıyor...")
    parser.add_argument("--shutdown-guard", action="store_true")
    parser.add_argument("--allow-live-fb0-mmap", action="store_true")
    parser.add_argument("--screenshot", default="")
    args = parser.parse_args()

    if args.shutdown_guard and not _shutdown_pending():
        return 0

    if args.mode == "fb0":
        return run_fb0(allow_live_mmap=args.allow_live_fb0_mmap)
    if args.mode == "wayland":
        return run_wayland(args.duration, args.message, save_screenshot=args.screenshot)

    if _ensure_wayland_env():
        return run_wayland(args.duration, args.message, save_screenshot=args.screenshot)
    return run_fb0(allow_live_mmap=args.allow_live_fb0_mmap)


if __name__ == "__main__":
    raise SystemExit(main())
