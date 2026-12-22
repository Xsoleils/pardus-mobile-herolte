#!/usr/bin/env python3
"""
Pardus Mobile Shell — Clean Modern Wayland Smartphone UI for Pardus 23 (yirmiuc)
Full-bleed adaptive wallpaper, borderless icons, frosted glass dock, click-through
Wayland Night Light overlay, rotation support, and D-Bus status updates.
"""
import logging
import os
import signal
import subprocess
import time

import cairo
import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gdk, GdkPixbuf, Gio, GLib, Gtk, GtkLayerShell

os.environ.setdefault("GDK_BACKEND", "wayland")

logging.basicConfig(level=logging.INFO, format="pardus-shell: %(levelname)s: %(message)s")
LOG = logging.getLogger("pardus-shell")

TURKISH_DAYS = ["Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi", "Pazar"]
TURKISH_MONTHS = [
    "",
    "Ocak",
    "Şubat",
    "Mart",
    "Nisan",
    "Mayıs",
    "Haziran",
    "Temmuz",
    "Ağustos",
    "Eylül",
    "Ekim",
    "Kasım",
    "Aralık",
]

WALLPAPER_PATH = "/usr/share/backgrounds/pardus23-0_sky-island-dark.svg"
if not os.path.exists(WALLPAPER_PATH):
    WALLPAPER_PATH = "/usr/share/backgrounds/pardus23-0_default-dark.svg"

BACKLIGHT_DIR = "/sys/class/backlight/panel"

DOCK_APPS = [
    ("Telefon", "org.gnome.Calls.desktop", "call-start"),
    ("Mesajlar", "sm.puri.Chatty.desktop", "chat"),
    ("Tarayıcı", "org.gnome.Epiphany.desktop", "web-browser"),
    ("Mağaza", "tr.org.pardus.software.desktop", "system-software-install"),
]

GRID_APPS = [
    ("Mağaza", "tr.org.pardus.software.desktop", "system-software-install"),
    ("Hakkında", "tr.org.pardus.about.desktop", "help-about"),
    ("Tarayıcı", "org.gnome.Epiphany.desktop", "org.gnome.Epiphany"),
    ("Dosyalar", "org.gnome.Nautilus.desktop", "org.gnome.Nautilus"),
    ("Konsol", "org.gnome.Console.desktop", "org.gnome.Console"),
    ("Ayarlar", "org.gnome.Settings.desktop", "org.gnome.Settings"),
    ("Saatler", "org.gnome.clocks.desktop", "org.gnome.clocks"),
    ("Hesap", "org.gnome.Calculator.desktop", "org.gnome.Calculator"),
    ("Takvim", "org.gnome.Calendar.desktop", "org.gnome.Calendar"),
    ("Kişiler", "org.gnome.Contacts.desktop", "org.gnome.Contacts"),
    ("Hava", "org.gnome.Weather.desktop", "org.gnome.Weather"),
    ("Galeri", "org.gnome.eog.desktop", "org.gnome.eog"),
    ("Güncelle", "tr.org.pardus.update.desktop", "system-software-update"),
    ("Sistem", "tr.org.pardus.mycomputer.desktop", "computer"),
    ("Gece Işığı", "tr.org.pardus.night-light.desktop", "weather-clear-night"),
    ("Telefon", "org.gnome.Calls.desktop", "org.gnome.Calls"),
]

CSS = b"""
window {
    background-color: transparent;
    color: #FFFFFF;
    font-family: "Cantarell", "DejaVu Sans", sans-serif;
}
.top-bar {
    background-color: rgba(0, 0, 0, 0.35);
    padding: 4px 14px;
    font-size: 13px;
    font-weight: 600;
    color: #FFFFFF;
}
.nav-bar {
    background-color: rgba(0, 0, 0, 0.45);
    padding: 2px 18px;
}
.nav-btn {
    background: transparent;
    border: none;
    box-shadow: none;
    color: rgba(255, 255, 255, 0.86);
    padding: 6px 18px;
}
.nav-btn:active {
    color: #FFFFFF;
    background-color: rgba(255, 255, 255, 0.10);
    border-radius: 16px;
}
.clock-hero {
    font-size: 46px;
    font-weight: 300;
    color: #FFFFFF;
    text-shadow: 0 2px 10px rgba(0, 0, 0, 0.55);
}
.date-hero {
    font-size: 14px;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.88);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.55);
}
.search-pill {
    border-radius: 999px;
    background-color: rgba(255, 255, 255, 0.16);
    border: none;
    box-shadow: none;
    color: #FFFFFF;
    padding: 8px 14px;
    font-size: 13px;
}
.icon-tile {
    background: transparent;
    border: none;
    box-shadow: none;
    padding: 4px 2px;
    color: #FFFFFF;
}
.icon-tile:active {
    background-color: rgba(255, 255, 255, 0.14);
    border-radius: 16px;
}
.icon-label {
    font-size: 11px;
    font-weight: 500;
    color: #FFFFFF;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.85);
}
.glass-dock {
    background-color: rgba(255, 255, 255, 0.14);
    border-radius: 26px;
    padding: 8px 10px;
}
.sheet-bg {
    background-color: rgba(14, 17, 23, 0.96);
}
.quick-card {
    background-color: rgba(24, 28, 36, 0.96);
    border-radius: 22px;
    padding: 16px;
}
.quick-btn {
    background-color: rgba(255, 255, 255, 0.10);
    border: none;
    border-radius: 14px;
    padding: 10px 6px;
    color: #FFFFFF;
    font-size: 12px;
}
.quick-btn-active {
    background-color: rgba(255, 160, 64, 0.38);
    border: 1px solid rgba(255, 180, 96, 0.75);
    border-radius: 14px;
    padding: 10px 6px;
    color: #FFFFFF;
    font-size: 12px;
    font-weight: 600;
}
.recent-row {
    background-color: rgba(255, 255, 255, 0.08);
    border-radius: 16px;
    padding: 12px;
}
.unlock-pill {
    background-color: rgba(255, 255, 255, 0.22);
    color: #FFFFFF;
    border-radius: 999px;
    font-size: 14px;
    font-weight: 600;
    padding: 12px 32px;
    border: none;
}
"""


class PardusMobileShell:
    def __init__(self):
        self.running_apps = {}
        self.home_visible = True
        self.recents_visible = False
        self.quick_visible = False
        self.lock_visible = False
        self.night_active = False
        self._updating_brightness = False
        self._nm_props = None
        self._sys_bus = None
        self._screen_size = (480, 853)

        provider = Gtk.CssProvider()
        provider.load_from_data(CSS)
        screen = Gdk.Screen.get_default()
        Gtk.StyleContext.add_provider_for_screen(
            screen, provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        self._screen_size = self._get_monitor_size()
        self.build_bg_window()
        self.build_top_bar()
        self.build_nav_bar()
        self.build_home_window()
        self.build_recents_window()
        self.build_quick_window()
        self.build_lock_window()
        self.build_night_light_window()

        if screen is not None:
            screen.connect("size-changed", self._on_screen_resized)
        display = Gdk.Display.get_default()
        if display is not None:
            display.connect("monitor-added", self._on_screen_resized)
            display.connect("monitor-removed", self._on_screen_resized)

        self.bg_win.show_all()
        self.home_win.show_all()
        self.top_win.show_all()
        self.nav_win.show_all()
        self.flow.grab_focus()

        GLib.timeout_add_seconds(5, self.update_status)
        GLib.timeout_add_seconds(3, lambda: self._reap_zombies() and False)
        GLib.timeout_add_seconds(10, self._reap_zombies)
        self.update_status()
        self._register_dbus()

    def _reap_zombies(self):
        for info in list(self.running_apps.values()):
            proc = info.get("proc")
            if proc is not None and proc.poll() is None:
                continue
        while True:
            try:
                pid, _ = os.waitpid(-1, os.WNOHANG)
                if pid <= 0:
                    break
            except ChildProcessError:
                break
        return True

    def _register_dbus(self):
        xml = """
        <node>
          <interface name="tr.org.pardus.MobileShell">
            <method name="ToggleNightLight">
              <arg type="b" name="active" direction="out"/>
            </method>
            <method name="SetNightLight">
              <arg type="b" name="enabled" direction="in"/>
              <arg type="b" name="active" direction="out"/>
            </method>
            <method name="ToggleQuick"/>
            <method name="GetState">
              <arg type="a{sv}" name="state" direction="out"/>
            </method>
          </interface>
        </node>
        """
        try:
            node = Gio.DBusNodeInfo.new_for_xml(xml)
            iface = node.interfaces[0]

            def on_bus_acquired(conn, _name):
                conn.register_object(
                    "/tr/org/pardus/MobileShell",
                    iface,
                    self._on_dbus_method,
                    None,
                    None,
                )

            Gio.bus_own_name(
                Gio.BusType.SESSION,
                "tr.org.pardus.MobileShell",
                Gio.BusNameOwnerFlags.REPLACE,
                on_bus_acquired,
                None,
                None,
            )
        except GLib.Error as exc:
            LOG.warning("D-Bus registration failed: %s", exc)

    def _on_dbus_method(self, _conn, _sender, _path, _iface, method, params, invocation):
        if method == "ToggleNightLight":
            self.toggle_night_light()
            invocation.return_value(GLib.Variant("(b)", (self.night_active,)))
        elif method == "SetNightLight":
            enabled = bool(params.unpack()[0])
            if enabled != self.night_active:
                self.toggle_night_light()
            invocation.return_value(GLib.Variant("(b)", (self.night_active,)))
        elif method == "ToggleQuick":
            self.toggle_quick()
            invocation.return_value(None)
        elif method == "GetState":
            state = {
                "night_light": GLib.Variant("b", self.night_active),
                "quick_visible": GLib.Variant("b", self.quick_visible),
                "home_visible": GLib.Variant("b", self.home_visible),
                "lock_visible": GLib.Variant("b", self.lock_visible),
                "screen_width": GLib.Variant("i", self._screen_size[0]),
                "screen_height": GLib.Variant("i", self._screen_size[1]),
                "brightness_pct": GLib.Variant("i", self._read_brightness_pct()),
            }
            invocation.return_value(GLib.Variant("(a{sv})", (state,)))
        else:
            invocation.return_dbus_error(
                "org.freedesktop.DBus.Error.UnknownMethod", f"Unknown method {method}"
            )

    def _init_layer(
        self,
        win,
        layer,
        anchors,
        exclusive=0,
        keyboard=GtkLayerShell.KeyboardMode.NONE,
        ns="pardus-shell",
    ):
        GtkLayerShell.init_for_window(win)
        GtkLayerShell.set_namespace(win, ns)
        GtkLayerShell.set_layer(win, layer)
        for edge, val in anchors.items():
            GtkLayerShell.set_anchor(win, edge, val)
        if exclusive > 0:
            GtkLayerShell.set_exclusive_zone(win, exclusive)
        elif exclusive == -1:
            GtkLayerShell.set_exclusive_zone(win, -1)
        GtkLayerShell.set_keyboard_mode(win, keyboard)

    def _get_monitor_size(self):
        try:
            display = Gdk.Display.get_default()
            if display is not None:
                mon = display.get_primary_monitor() or display.get_monitor(0)
                if mon is not None:
                    geo = mon.get_geometry()
                    if geo.width > 0 and geo.height > 0:
                        return geo.width, geo.height
        except (GLib.Error, AttributeError) as exc:
            LOG.debug("Monitor geometry lookup failed: %s", exc)
        return 480, 853

    def _make_wallpaper(self, w, h):
        w = max(100, int(w))
        h = max(100, int(h))
        try:
            pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(WALLPAPER_PATH, -1, h, True)
            if pb.get_width() >= w:
                x = (pb.get_width() - w) // 2
                pb = pb.new_subpixbuf(x, 0, w, h)
            else:
                pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(WALLPAPER_PATH, w, -1, True)
                if pb.get_height() >= h:
                    y = (pb.get_height() - h) // 2
                    pb = pb.new_subpixbuf(0, y, w, h)
                else:
                    pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(WALLPAPER_PATH, w, h, False)
            return Gtk.Image.new_from_pixbuf(pb)
        except (GLib.Error, OSError, ValueError) as exc:
            LOG.warning("Wallpaper load failed: %s", exc)
            return Gtk.Box()

    def _set_slot_wallpaper(self, slot, w, h):
        for child in slot.get_children():
            slot.remove(child)
        img = self._make_wallpaper(w, h)
        slot.pack_start(img, True, True, 0)
        slot.show_all()

    def _on_screen_resized(self, *_args):
        w, h = self._get_monitor_size()
        if (w, h) == self._screen_size:
            return
        self._screen_size = (w, h)
        self._set_slot_wallpaper(self.bg_slot, w, h)
        self._set_slot_wallpaper(self.home_bg_slot, w, max(100, h - 70))
        self._set_slot_wallpaper(self.lock_bg_slot, w, h)
        cols = 6 if w > h else 4
        self.flow.set_max_children_per_line(cols)
        self.flow.set_min_children_per_line(cols)

    def build_bg_window(self):
        self.bg_win = Gtk.Window()
        self.bg_win.set_decorated(False)
        self._init_layer(
            self.bg_win,
            GtkLayerShell.Layer.BACKGROUND,
            {
                GtkLayerShell.Edge.TOP: True,
                GtkLayerShell.Edge.BOTTOM: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            exclusive=-1,
            ns="pardus-bg",
        )
        self.bg_slot = Gtk.Box()
        self._set_slot_wallpaper(self.bg_slot, *self._screen_size)
        self.bg_win.add(self.bg_slot)

    def build_top_bar(self):
        self.top_win = Gtk.Window()
        self.top_win.set_decorated(False)
        self.top_win.set_size_request(-1, 28)
        self._init_layer(
            self.top_win,
            GtkLayerShell.Layer.OVERLAY,
            {
                GtkLayerShell.Edge.TOP: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            exclusive=28,
            ns="pardus-topbar",
        )

        eb = Gtk.EventBox()
        eb.connect("button-press-event", lambda _w, _e: self.toggle_quick())
        box = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        box.get_style_context().add_class("top-bar")

        self.lbl_clock_top = Gtk.Label(label="23:30")
        self.lbl_net = Gtk.Label(label="")
        self.lbl_bat = Gtk.Label(label="99%")

        wifi_icon = Gtk.Image.new_from_icon_name("network-wireless-symbolic", Gtk.IconSize.MENU)
        bat_icon = Gtk.Image.new_from_icon_name("battery-full-symbolic", Gtk.IconSize.MENU)

        box.pack_start(self.lbl_clock_top, False, False, 0)
        box.pack_end(self.lbl_bat, False, False, 0)
        box.pack_end(bat_icon, False, False, 2)
        box.pack_end(self.lbl_net, False, False, 6)
        box.pack_end(wifi_icon, False, False, 0)
        eb.add(box)
        self.top_win.add(eb)

    def build_nav_bar(self):
        self.nav_win = Gtk.Window()
        self.nav_win.set_decorated(False)
        self.nav_win.set_size_request(-1, 42)
        self._init_layer(
            self.nav_win,
            GtkLayerShell.Layer.OVERLAY,
            {
                GtkLayerShell.Edge.BOTTOM: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            exclusive=42,
            ns="pardus-navbar",
        )

        box = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=6)
        box.set_homogeneous(True)
        box.get_style_context().add_class("nav-bar")

        for icon_name, cb in [
            ("go-previous-symbolic", self.on_back),
            ("go-home-symbolic", self.on_home),
            ("view-app-grid-symbolic", self.on_recents),
            ("input-keyboard-symbolic", self.on_osk),
        ]:
            btn = Gtk.Button()
            btn.get_style_context().add_class("nav-btn")
            btn.add(Gtk.Image.new_from_icon_name(icon_name, Gtk.IconSize.MENU))
            btn.connect("clicked", lambda _b, fn=cb: fn())
            box.pack_start(btn, True, True, 0)
        self.nav_win.add(box)

    def build_home_window(self):
        self.home_win = Gtk.Window()
        self.home_win.set_decorated(False)
        self._init_layer(
            self.home_win,
            GtkLayerShell.Layer.TOP,
            {
                GtkLayerShell.Edge.TOP: True,
                GtkLayerShell.Edge.BOTTOM: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            exclusive=0,
            keyboard=GtkLayerShell.KeyboardMode.ON_DEMAND,
            ns="pardus-home",
        )

        overlay = Gtk.Overlay()
        w, h = self._screen_size
        self.home_bg_slot = Gtk.Box()
        self._set_slot_wallpaper(self.home_bg_slot, w, max(100, h - 70))
        overlay.add(self.home_bg_slot)

        root = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        root.set_margin_top(14)
        root.set_margin_bottom(10)
        root.set_margin_start(14)
        root.set_margin_end(14)

        hdr = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
        self.lbl_home_time = Gtk.Label(label="23:30")
        self.lbl_home_time.get_style_context().add_class("clock-hero")
        self.lbl_home_date = Gtk.Label(label="Pazartesi, 21 Aralık")
        self.lbl_home_date.get_style_context().add_class("date-hero")
        hdr.pack_start(self.lbl_home_time, False, False, 0)
        hdr.pack_start(self.lbl_home_date, False, False, 0)
        root.pack_start(hdr, False, False, 6)

        self.search_entry = Gtk.Entry()
        self.search_entry.set_placeholder_text("Uygulama ara...")
        self.search_entry.set_icon_from_icon_name(
            Gtk.EntryIconPosition.PRIMARY, "system-search-symbolic"
        )
        self.search_entry.get_style_context().add_class("search-pill")
        self.search_entry.connect("changed", self.on_search_changed)
        root.pack_start(self.search_entry, False, False, 4)

        scroll = Gtk.ScrolledWindow()
        scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        scroll.set_vexpand(True)
        cols = 6 if w > h else 4
        self.flow = Gtk.FlowBox()
        self.flow.set_valign(Gtk.Align.START)
        self.flow.set_max_children_per_line(cols)
        self.flow.set_min_children_per_line(cols)
        self.flow.set_homogeneous(True)
        self.flow.set_row_spacing(12)
        self.flow.set_column_spacing(8)
        self.flow.set_selection_mode(Gtk.SelectionMode.NONE)

        self.app_cards = []
        for title, did, fallback_icon in GRID_APPS:
            btn = self._make_app_button(title, fallback_icon, did, icon_size=46)
            self.flow.add(btn)
            self.app_cards.append((title.lower(), btn))

        scroll.add(self.flow)
        root.pack_start(scroll, True, True, 0)

        dock = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        dock.set_homogeneous(True)
        dock.get_style_context().add_class("glass-dock")
        for title, did, fallback_icon in DOCK_APPS:
            btn = self._make_app_button(title, fallback_icon, did, icon_size=44, show_label=False)
            dock.pack_start(btn, True, True, 0)
        root.pack_end(dock, False, False, 2)

        overlay.add_overlay(root)
        self.home_win.add(overlay)

    def _make_app_button(self, title, icon_name, desktop_id, icon_size=46, show_label=True):
        btn = Gtk.Button()
        btn.get_style_context().add_class("icon-tile")
        vbox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=4)
        img = None
        try:
            app_info = Gio.DesktopAppInfo.new(desktop_id)
            gicon = app_info.get_icon() if app_info else None
            if gicon:
                img = Gtk.Image.new_from_gicon(gicon, Gtk.IconSize.DIALOG)
        except (GLib.Error, TypeError, ValueError) as exc:
            LOG.debug("Icon lookup failed for %s: %s", desktop_id, exc)
        if img is None:
            img = Gtk.Image.new_from_icon_name(icon_name, Gtk.IconSize.DIALOG)
        img.set_pixel_size(icon_size)
        vbox.pack_start(img, False, False, 0)
        if show_label:
            lbl = Gtk.Label(label=title)
            lbl.get_style_context().add_class("icon-label")
            lbl.set_ellipsize(3)
            lbl.set_max_width_chars(10)
            vbox.pack_start(lbl, False, False, 0)
        btn.add(vbox)
        btn.connect(
            "clicked", lambda _b, d=desktop_id, t=title, i=icon_name: self.launch_app(d, t, i)
        )
        return btn

    def build_recents_window(self):
        self.recents_win = Gtk.Window()
        self.recents_win.set_decorated(False)
        self._init_layer(
            self.recents_win,
            GtkLayerShell.Layer.TOP,
            {
                GtkLayerShell.Edge.TOP: True,
                GtkLayerShell.Edge.BOTTOM: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            exclusive=0,
            ns="pardus-recents",
        )

        outer = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        outer.get_style_context().add_class("sheet-bg")
        outer.set_border_width(18)

        hdr = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        lbl = Gtk.Label(label="Açık Uygulamalar")
        lbl.set_xalign(0)
        lbl.get_style_context().add_class("date-hero")
        btn_clear = Gtk.Button(label="Tümünü Kapat")
        btn_clear.get_style_context().add_class("quick-btn")
        btn_clear.connect("clicked", lambda _b: self.close_all_apps())
        hdr.pack_start(lbl, True, True, 0)
        hdr.pack_end(btn_clear, False, False, 0)
        outer.pack_start(hdr, False, False, 0)

        self.recents_list = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        scroll = Gtk.ScrolledWindow()
        scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        scroll.add(self.recents_list)
        outer.pack_start(scroll, True, True, 0)
        self.recents_win.add(outer)

    def _read_brightness_pct(self):
        try:
            with open(os.path.join(BACKLIGHT_DIR, "brightness"), encoding="utf-8") as f:
                cur = int(f.read().strip())
            with open(os.path.join(BACKLIGHT_DIR, "max_brightness"), encoding="utf-8") as f:
                mx = int(f.read().strip())
            if mx > 0:
                return max(10, min(100, round(cur * 100 / mx)))
        except (OSError, ValueError) as exc:
            LOG.debug("Backlight read failed: %s", exc)
        return 60

    def _on_brightness_changed(self, scale):
        if self._updating_brightness:
            return
        try:
            subprocess.Popen(
                ["brightnessctl", "set", f"{int(scale.get_value())}%"],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
        except OSError as exc:
            LOG.warning("brightnessctl launch failed: %s", exc)

    def build_quick_window(self):
        self.quick_win = Gtk.Window()
        self.quick_win.set_decorated(False)
        self._init_layer(
            self.quick_win,
            GtkLayerShell.Layer.OVERLAY,
            {
                GtkLayerShell.Edge.TOP: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            ns="pardus-quick",
        )
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.TOP, 34)
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.LEFT, 12)
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.RIGHT, 12)

        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        panel.get_style_context().add_class("quick-card")

        hbox_br = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        hbox_br.pack_start(Gtk.Label(label="Parlaklık"), False, False, 0)
        self.brightness_adj = Gtk.Adjustment(
            value=self._read_brightness_pct(), lower=10, upper=100, step_increment=5
        )
        self.brightness_scale = Gtk.Scale(
            orientation=Gtk.Orientation.HORIZONTAL, adjustment=self.brightness_adj
        )
        self.brightness_scale.set_draw_value(False)
        self.brightness_scale.connect("value-changed", self._on_brightness_changed)
        hbox_br.pack_start(self.brightness_scale, True, True, 0)
        panel.pack_start(hbox_br, False, False, 0)

        row1 = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        row1.set_homogeneous(True)
        for txt, cmd in [
            ("Kilitle", self.show_lock),
            ("Ekran G.", self.take_screenshot),
        ]:
            b = Gtk.Button(label=txt)
            b.get_style_context().add_class("quick-btn")
            b.connect("clicked", lambda _w, fn=cmd: fn())
            row1.pack_start(b, True, True, 0)

        self.btn_night = Gtk.Button(label="Gece Işığı")
        self.btn_night.get_style_context().add_class("quick-btn")
        self.btn_night.connect("clicked", lambda _w: self.toggle_night_light())
        row1.pack_start(self.btn_night, True, True, 0)
        panel.pack_start(row1, False, False, 0)

        row2 = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        row2.set_homogeneous(True)
        self.btn_rotate = Gtk.Button(label="Döndür")
        self.btn_rotate.get_style_context().add_class("quick-btn")
        self.btn_rotate.connect("clicked", lambda _w: self.toggle_rotation())
        row2.pack_start(self.btn_rotate, True, True, 0)

        for txt, cmd in [
            ("Yeniden Başlat", lambda: subprocess.Popen(["systemctl", "reboot"])),
            ("Kapat", lambda: subprocess.Popen(["systemctl", "poweroff"])),
        ]:
            b = Gtk.Button(label=txt)
            b.get_style_context().add_class("quick-btn")
            b.connect("clicked", lambda _w, fn=cmd: fn())
            row2.pack_start(b, True, True, 0)
        panel.pack_start(row2, False, False, 0)
        self.quick_win.add(panel)

    def build_lock_window(self):
        self.lock_win = Gtk.Window()
        self.lock_win.set_decorated(False)
        self._init_layer(
            self.lock_win,
            GtkLayerShell.Layer.OVERLAY,
            {
                GtkLayerShell.Edge.TOP: True,
                GtkLayerShell.Edge.BOTTOM: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            exclusive=-1,
            keyboard=GtkLayerShell.KeyboardMode.ON_DEMAND,
            ns="pardus-lock",
        )

        overlay = Gtk.Overlay()
        self.lock_bg_slot = Gtk.Box()
        self._set_slot_wallpaper(self.lock_bg_slot, *self._screen_size)
        overlay.add(self.lock_bg_slot)

        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        box.set_border_width(24)

        sp1 = Gtk.Box()
        sp1.set_vexpand(True)
        box.pack_start(sp1, True, True, 0)

        self.lbl_lock_time = Gtk.Label(label="23:30")
        self.lbl_lock_time.get_style_context().add_class("clock-hero")
        self.lbl_lock_date = Gtk.Label(label="Pazartesi, 21 Aralık")
        self.lbl_lock_date.get_style_context().add_class("date-hero")
        box.pack_start(self.lbl_lock_time, False, False, 0)
        box.pack_start(self.lbl_lock_date, False, False, 0)

        sp2 = Gtk.Box()
        sp2.set_vexpand(True)
        box.pack_start(sp2, True, True, 0)

        btn_unlock = Gtk.Button(label="Kilidi Aç")
        btn_unlock.get_style_context().add_class("unlock-pill")
        btn_unlock.set_halign(Gtk.Align.CENTER)
        btn_unlock.connect("clicked", lambda _b: self.hide_lock())
        box.pack_end(btn_unlock, False, False, 32)

        overlay.add_overlay(box)
        self.lock_win.add(overlay)

    def _clear_input_region(self, win, *_args):
        empty = cairo.Region()
        win.input_shape_combine_region(empty)
        gdk_win = win.get_window()
        if gdk_win is not None:
            gdk_win.input_shape_combine_region(empty, 0, 0)

    def _draw_night_tint(self, _win, cr):
        cr.set_operator(cairo.OPERATOR_SOURCE)
        cr.set_source_rgba(1.0, 0.50, 0.08, 0.24)
        cr.paint()
        return False

    def build_night_light_window(self):
        self.night_win = Gtk.Window()
        self.night_win.set_decorated(False)
        self.night_win.set_app_paintable(True)
        self.night_win.set_accept_focus(False)
        screen = self.night_win.get_screen()
        if screen is not None:
            rgba = screen.get_rgba_visual()
            if rgba is not None:
                self.night_win.set_visual(rgba)
        self._init_layer(
            self.night_win,
            GtkLayerShell.Layer.OVERLAY,
            {
                GtkLayerShell.Edge.TOP: True,
                GtkLayerShell.Edge.BOTTOM: True,
                GtkLayerShell.Edge.LEFT: True,
                GtkLayerShell.Edge.RIGHT: True,
            },
            exclusive=-1,
            keyboard=GtkLayerShell.KeyboardMode.NONE,
            ns="pardus-night-light",
        )
        self.night_win.connect("draw", self._draw_night_tint)
        self.night_win.connect("realize", self._clear_input_region)
        self.night_win.connect("size-allocate", self._clear_input_region)

    def toggle_night_light(self):
        self.night_active = not self.night_active
        ctx = self.btn_night.get_style_context()
        if self.night_active:
            self.night_win.show_all()
            self._clear_input_region(self.night_win)
            ctx.remove_class("quick-btn")
            ctx.add_class("quick-btn-active")
            self.btn_night.set_label("Gece Işığı: Açık")
        else:
            self.night_win.hide()
            ctx.remove_class("quick-btn-active")
            ctx.add_class("quick-btn")
            self.btn_night.set_label("Gece Işığı")

    def toggle_rotation(self):
        self.quick_win.hide()
        self.quick_visible = False
        try:
            out = subprocess.check_output(["wlr-randr"], timeout=2).decode(errors="replace")
            output_name = "HWCOMPOSER-2"
            transform = "normal"
            for line in out.splitlines():
                if line and not line.startswith(" "):
                    output_name = line.split()[0]
                elif "Transform:" in line:
                    transform = line.split(":", 1)[1].strip()
            new_t = "normal" if transform != "normal" else "90"
            subprocess.run(
                ["wlr-randr", "--output", output_name, "--transform", new_t],
                check=False,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=2,
            )
            self.btn_rotate.set_label("Döndür (Yatay)" if new_t != "normal" else "Döndür")
        except (OSError, subprocess.SubprocessError) as exc:
            LOG.warning("Output rotation failed: %s", exc)

    def _app_match_pattern(self, desktop_id, cmd):
        special = {
            "org.gnome.Weather.desktop": "org.gnome.Weather",
            "org.gnome.Nautilus.desktop": "nautilus",
            "org.gnome.Console.desktop": "kgx",
            "org.gnome.clocks.desktop": "gnome-clocks",
            "org.gnome.Calculator.desktop": "gnome-calculator",
            "org.gnome.Calendar.desktop": "gnome-calendar",
            "org.gnome.Contacts.desktop": "gnome-contacts",
            "org.gnome.Settings.desktop": "gnome-control-center",
            "org.gnome.eog.desktop": "eog",
            "org.gnome.Epiphany.desktop": "epiphany",
            "org.gnome.Calls.desktop": "gnome-calls",
            "sm.puri.Chatty.desktop": "chatty",
            "tr.org.pardus.software.desktop": "pardus-software",
            "tr.org.pardus.about.desktop": "pardus-about",
            "tr.org.pardus.update.desktop": "pardus-update",
            "tr.org.pardus.mycomputer.desktop": "pardus-mycomputer",
            "tr.org.pardus.night-light.desktop": "pardus-night-light",
        }
        if desktop_id in special:
            return special[desktop_id]
        if cmd:
            return os.path.basename(cmd[0])
        return desktop_id.replace(".desktop", "")

    def _is_app_alive(self, info):
        proc = info.get("proc")
        if proc is not None and proc.poll() is None:
            return True
        pat = info.get("pattern")
        if pat:
            try:
                res = subprocess.run(
                    ["pgrep", "-u", str(os.getuid()), "-f", pat],
                    check=False,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
                return res.returncode == 0
            except OSError as exc:
                LOG.debug("pgrep check failed for %s: %s", pat, exc)
        return False

    def _kill_app_info(self, info):
        proc = info.get("proc")
        if proc is not None and proc.poll() is None:
            try:
                os.killpg(os.getpgid(proc.pid), signal.SIGTERM)
            except OSError:
                try:
                    proc.terminate()
                except OSError as exc:
                    LOG.debug("SIGTERM failed: %s", exc)
        pat = info.get("pattern")
        if pat:
            subprocess.run(
                ["pkill", "-TERM", "-u", str(os.getuid()), "-f", pat],
                check=False,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )

        def _force_kill():
            if proc is not None and proc.poll() is None:
                try:
                    os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
                except OSError as exc:
                    LOG.debug("SIGKILL failed: %s", exc)
            if pat:
                subprocess.run(
                    ["pkill", "-KILL", "-u", str(os.getuid()), "-f", pat],
                    check=False,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
            return False

        GLib.timeout_add(350, _force_kill)

    def launch_app(self, desktop_id, title, icon_name):
        if desktop_id == "tr.org.pardus.night-light.desktop":
            self.toggle_night_light()
            self.quick_win.hide()
            self.quick_visible = False
            return

        dead = [k for k, v in self.running_apps.items() if not self._is_app_alive(v)]
        for k in dead:
            del self.running_apps[k]
        app_env = os.environ.copy()
        app_env.pop("LD_PRELOAD", None)
        cmd = None
        try:
            app_info = Gio.DesktopAppInfo.new(desktop_id)
            if app_info:
                raw = app_info.get_commandline() or ""
                parts = [
                    p
                    for p in GLib.shell_parse_argv(raw)[1]
                    if p not in ("%U", "%u", "%F", "%f", "%i", "%c", "%k")
                ]
                if parts:
                    cmd = parts
        except (GLib.Error, TypeError, ValueError) as exc:
            LOG.debug("Desktop entry parse failed for %s: %s", desktop_id, exc)
        pat = self._app_match_pattern(desktop_id, cmd)
        launch_cmd = cmd if cmd else ["gtk-launch", desktop_id]
        proc = subprocess.Popen(
            launch_cmd,
            env=app_env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            start_new_session=True,
        )
        if desktop_id not in self.running_apps:
            self.running_apps[desktop_id] = {
                "name": title,
                "proc": proc,
                "icon": icon_name,
                "pattern": pat,
                "ts": time.time(),
            }
        self.home_win.hide()
        self.recents_win.hide()
        self.quick_win.hide()
        self.home_visible = False
        self.recents_visible = False
        self.quick_visible = False

    def on_home(self):
        self.recents_win.hide()
        self.quick_win.hide()
        self.recents_visible = False
        self.quick_visible = False
        self.home_win.show_all()
        self.home_visible = True

    def on_back(self):
        if self.quick_visible:
            self.quick_win.hide()
            self.quick_visible = False
        elif self.recents_visible:
            self.recents_win.hide()
            self.recents_visible = False
        elif not self.home_visible:
            self.on_home()

    def on_recents(self):
        self.quick_win.hide()
        self.quick_visible = False
        if self.recents_visible:
            self.recents_win.hide()
            self.recents_visible = False
            return
        self.refresh_recents()
        self.home_win.hide()
        self.home_visible = False
        self.recents_win.show_all()
        self.recents_visible = True

    def refresh_recents(self):
        for c in self.recents_list.get_children():
            self.recents_list.remove(c)
        dead = [k for k, v in self.running_apps.items() if not self._is_app_alive(v)]
        for k in dead:
            del self.running_apps[k]
        if not self.running_apps:
            empty = Gtk.Label(label="Açık uygulama yok")
            empty.get_style_context().add_class("date-hero")
            self.recents_list.pack_start(empty, False, False, 20)
            return
        for did, info in list(self.running_apps.items()):
            card = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=12)
            card.get_style_context().add_class("recent-row")
            img = Gtk.Image.new_from_icon_name(info["icon"], Gtk.IconSize.DIALOG)
            img.set_pixel_size(34)
            lbl = Gtk.Label(label=info["name"])
            lbl.set_xalign(0)
            btn_open = Gtk.Button(label="Aç")
            btn_open.get_style_context().add_class("quick-btn")
            btn_open.connect(
                "clicked",
                lambda _b, d=did, t=info["name"], i=info["icon"]: self.launch_app(d, t, i),
            )
            btn_close = Gtk.Button(label="✕")
            btn_close.get_style_context().add_class("quick-btn")
            btn_close.connect("clicked", lambda _b, d=did: self.close_app(d))
            card.pack_start(img, False, False, 0)
            card.pack_start(lbl, True, True, 0)
            card.pack_end(btn_close, False, False, 0)
            card.pack_end(btn_open, False, False, 0)
            self.recents_list.pack_start(card, False, False, 0)

    def close_app(self, did):
        info = self.running_apps.pop(did, None)
        if info:
            self._kill_app_info(info)
        self.refresh_recents()
        self.recents_win.show_all()

    def close_all_apps(self):
        for did in list(self.running_apps.keys()):
            info = self.running_apps.pop(did)
            self._kill_app_info(info)
        self.refresh_recents()
        self.recents_win.show_all()

    def on_osk(self):
        app_env = os.environ.copy()
        app_env.pop("LD_PRELOAD", None)
        res = subprocess.run(
            ["pgrep", "-u", str(os.getuid()), "-x", "squeekboard"],
            check=False,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if res.returncode != 0:
            subprocess.Popen(
                ["squeekboard"],
                env=app_env,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                start_new_session=True,
            )
            GLib.timeout_add(
                400,
                lambda: subprocess.Popen(
                    [
                        "gdbus",
                        "call",
                        "--session",
                        "--dest",
                        "sm.puri.OSK0",
                        "--object-path",
                        "/sm/puri/OSK0",
                        "--method",
                        "sm.puri.OSK0.SetVisible",
                        "true",
                    ],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
                and False,
            )
            return
        try:
            out = subprocess.check_output(
                [
                    "gdbus",
                    "call",
                    "--session",
                    "--dest",
                    "sm.puri.OSK0",
                    "--object-path",
                    "/sm/puri/OSK0",
                    "--method",
                    "org.freedesktop.DBus.Properties.Get",
                    "sm.puri.OSK0",
                    "Visible",
                ],
                timeout=1,
            ).decode()
            vis = "true" if "false" in out.lower() else "false"
        except (OSError, subprocess.SubprocessError) as exc:
            LOG.debug("OSK visibility query failed: %s", exc)
            vis = "true"
        subprocess.Popen(
            [
                "gdbus",
                "call",
                "--session",
                "--dest",
                "sm.puri.OSK0",
                "--object-path",
                "/sm/puri/OSK0",
                "--method",
                "sm.puri.OSK0.SetVisible",
                vis,
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )

    def toggle_quick(self):
        if self.quick_visible:
            self.quick_win.hide()
            self.quick_visible = False
        else:
            self._updating_brightness = True
            try:
                self.brightness_adj.set_value(self._read_brightness_pct())
            finally:
                self._updating_brightness = False
            self.quick_win.show_all()
            self.quick_visible = True

    def show_lock(self):
        self.quick_win.hide()
        self.quick_visible = False
        self.lock_win.show_all()
        self.lock_visible = True

    def hide_lock(self):
        self.lock_win.hide()
        self.lock_visible = False
        self.on_home()

    def take_screenshot(self):
        self.quick_win.hide()
        self.quick_visible = False
        out = os.path.expanduser(f"~/pardus_ekran_{int(time.time())}.png")
        GLib.timeout_add(300, lambda: subprocess.Popen(["grim", out]) and False)

    def on_search_changed(self, entry):
        q = entry.get_text().strip().lower()
        for title, btn in self.app_cards:
            parent = btn.get_parent()
            if not q or q in title:
                parent.show()
            else:
                parent.hide()

    def _get_wifi_ssid(self):
        try:
            if self._sys_bus is None:
                self._sys_bus = Gio.bus_get_sync(Gio.BusType.SYSTEM, None)
            if self._nm_props is None:
                self._nm_props = Gio.DBusProxy.new_sync(
                    self._sys_bus,
                    Gio.DBusProxyFlags.NONE,
                    None,
                    "org.freedesktop.NetworkManager",
                    "/org/freedesktop/NetworkManager",
                    "org.freedesktop.DBus.Properties",
                    None,
                )
            conns = self._nm_props.call_sync(
                "Get",
                GLib.Variant("(ss)", ("org.freedesktop.NetworkManager", "ActiveConnections")),
                Gio.DBusCallFlags.NONE,
                1000,
                None,
            ).unpack()[0]
            for path in conns:
                p = Gio.DBusProxy.new_sync(
                    self._sys_bus,
                    Gio.DBusProxyFlags.NONE,
                    None,
                    "org.freedesktop.NetworkManager",
                    path,
                    "org.freedesktop.DBus.Properties",
                    None,
                )
                ctype = p.call_sync(
                    "Get",
                    GLib.Variant("(ss)", ("org.freedesktop.NetworkManager.Connection.Active", "Type")),
                    Gio.DBusCallFlags.NONE,
                    1000,
                    None,
                ).unpack()[0]
                if ctype == "802-11-wireless":
                    return p.call_sync(
                        "Get",
                        GLib.Variant(
                            "(ss)", ("org.freedesktop.NetworkManager.Connection.Active", "Id")
                        ),
                        Gio.DBusCallFlags.NONE,
                        1000,
                        None,
                    ).unpack()[0]
        except (GLib.Error, IndexError, ValueError) as exc:
            LOG.debug("Wi-Fi D-Bus query failed: %s", exc)
        return ""

    def update_status(self):
        lt = time.localtime()
        tstr = f"{lt.tm_hour:02d}:{lt.tm_min:02d}"
        dstr = f"{TURKISH_DAYS[lt.tm_wday]}, {lt.tm_mday} {TURKISH_MONTHS[lt.tm_mon]}"
        self.lbl_clock_top.set_text(tstr)
        self.lbl_home_time.set_text(tstr)
        self.lbl_home_date.set_text(dstr)
        self.lbl_lock_time.set_text(tstr)
        self.lbl_lock_date.set_text(dstr)

        bat = "--"
        try:
            with open("/sys/class/power_supply/battery/capacity", encoding="utf-8") as f:
                bat = f.read().strip()
        except OSError as exc:
            LOG.debug("Battery sysfs read failed: %s", exc)
        self.lbl_bat.set_text(f"{bat}%")
        self.lbl_net.set_text(self._get_wifi_ssid())
        return True


def main():
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    PardusMobileShell()
    Gtk.main()


if __name__ == "__main__":
    main()
