#!/usr/bin/env python3
"""
Pardus Mobile Shell — Clean Modern Wayland Smartphone UI for Pardus 23 (yirmiuc)
Full-bleed wallpaper, borderless icons, frosted glass dock, clean top & nav bars.
"""
import os
import signal
import subprocess
import time
import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gtk, Gdk, GLib, GtkLayerShell, GdkPixbuf, Gio

os.environ.setdefault("GDK_BACKEND", "wayland")

TURKISH_DAYS = ["Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi", "Pazar"]
TURKISH_MONTHS = ["", "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran",
                  "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"]

WALLPAPER_PATH = "/usr/share/backgrounds/pardus23-0_sky-island-dark.svg"
if not os.path.exists(WALLPAPER_PATH):
    WALLPAPER_PATH = "/usr/share/backgrounds/pardus23-0_default-dark.svg"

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

        provider = Gtk.CssProvider()
        provider.load_from_data(CSS)
        Gtk.StyleContext.add_provider_for_screen(
            Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        self.build_bg_window()
        self.build_top_bar()
        self.build_nav_bar()
        self.build_home_window()
        self.build_recents_window()
        self.build_quick_window()
        self.build_lock_window()

        self.bg_win.show_all()
        self.home_win.show_all()
        self.top_win.show_all()
        self.nav_win.show_all()
        self.flow.grab_focus()

        GLib.timeout_add_seconds(2, self.update_status)
        self.update_status()

    def _init_layer(self, win, layer, anchors, exclusive=0, keyboard=GtkLayerShell.KeyboardMode.NONE, ns="pardus-shell"):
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

    def _make_wallpaper(self, w=480, h=854):
        try:
            pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(WALLPAPER_PATH, -1, h, True)
            if pb.get_width() > w:
                x = (pb.get_width() - w) // 2
                pb = pb.new_subpixbuf(x, 0, w, h)
            else:
                pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(WALLPAPER_PATH, w, h, False)
            return Gtk.Image.new_from_pixbuf(pb)
        except Exception:
            return Gtk.Box()

    def build_bg_window(self):
        self.bg_win = Gtk.Window()
        self.bg_win.set_decorated(False)
        self._init_layer(self.bg_win, GtkLayerShell.Layer.BACKGROUND, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=-1, ns="pardus-bg")
        self.bg_win.add(self._make_wallpaper(480, 854))

    def build_top_bar(self):
        self.top_win = Gtk.Window()
        self.top_win.set_decorated(False)
        self.top_win.set_size_request(-1, 28)
        self._init_layer(self.top_win, GtkLayerShell.Layer.OVERLAY, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=28, ns="pardus-topbar")

        eb = Gtk.EventBox()
        eb.connect("button-press-event", lambda w, e: self.toggle_quick())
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
        self._init_layer(self.nav_win, GtkLayerShell.Layer.OVERLAY, {
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=42, ns="pardus-navbar")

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
            btn.connect("clicked", lambda b, fn=cb: fn())
            box.pack_start(btn, True, True, 0)
        self.nav_win.add(box)

    def build_home_window(self):
        self.home_win = Gtk.Window()
        self.home_win.set_decorated(False)
        self._init_layer(self.home_win, GtkLayerShell.Layer.TOP, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=0, keyboard=GtkLayerShell.KeyboardMode.ON_DEMAND, ns="pardus-home")

        overlay = Gtk.Overlay()
        overlay.add(self._make_wallpaper(480, 784))

        root = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        root.set_margin_top(14)
        root.set_margin_bottom(10)
        root.set_margin_start(14)
        root.set_margin_end(14)

        # Minimalist Hero Clock + Date
        hdr = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
        self.lbl_home_time = Gtk.Label(label="23:30")
        self.lbl_home_time.get_style_context().add_class("clock-hero")
        self.lbl_home_date = Gtk.Label(label="Pazartesi, 21 Aralık")
        self.lbl_home_date.get_style_context().add_class("date-hero")
        hdr.pack_start(self.lbl_home_time, False, False, 0)
        hdr.pack_start(self.lbl_home_date, False, False, 0)
        root.pack_start(hdr, False, False, 6)

        # Subtle Search Pill
        self.search_entry = Gtk.Entry()
        self.search_entry.set_placeholder_text("Uygulama ara...")
        self.search_entry.set_icon_from_icon_name(Gtk.EntryIconPosition.PRIMARY, "system-search-symbolic")
        self.search_entry.get_style_context().add_class("search-pill")
        self.search_entry.connect("changed", self.on_search_changed)
        root.pack_start(self.search_entry, False, False, 4)

        # Borderless 4x4 App Grid floating directly on wallpaper
        scroll = Gtk.ScrolledWindow()
        scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        scroll.set_vexpand(True)
        self.flow = Gtk.FlowBox()
        self.flow.set_valign(Gtk.Align.START)
        self.flow.set_max_children_per_line(4)
        self.flow.set_min_children_per_line(4)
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

        # Frosted Glass Bottom Dock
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
        except Exception:
            pass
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
        btn.connect("clicked", lambda b, d=desktop_id, t=title, i=icon_name: self.launch_app(d, t, i))
        return btn

    def build_recents_window(self):
        self.recents_win = Gtk.Window()
        self.recents_win.set_decorated(False)
        self._init_layer(self.recents_win, GtkLayerShell.Layer.TOP, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=0, ns="pardus-recents")

        outer = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        outer.get_style_context().add_class("sheet-bg")
        outer.set_border_width(18)

        hdr = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        lbl = Gtk.Label(label="Açık Uygulamalar")
        lbl.set_xalign(0)
        lbl.get_style_context().add_class("date-hero")
        btn_clear = Gtk.Button(label="Tümünü Kapat")
        btn_clear.get_style_context().add_class("quick-btn")
        btn_clear.connect("clicked", lambda b: self.close_all_apps())
        hdr.pack_start(lbl, True, True, 0)
        hdr.pack_end(btn_clear, False, False, 0)
        outer.pack_start(hdr, False, False, 0)

        self.recents_list = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        scroll = Gtk.ScrolledWindow()
        scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        scroll.add(self.recents_list)
        outer.pack_start(scroll, True, True, 0)
        self.recents_win.add(outer)

    def build_quick_window(self):
        self.quick_win = Gtk.Window()
        self.quick_win.set_decorated(False)
        self._init_layer(self.quick_win, GtkLayerShell.Layer.OVERLAY, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, ns="pardus-quick")
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.TOP, 34)
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.LEFT, 12)
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.RIGHT, 12)

        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        panel.get_style_context().add_class("quick-card")

        hbox_br = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        hbox_br.pack_start(Gtk.Label(label="Parlaklık"), False, False, 0)
        adj = Gtk.Adjustment(value=60, lower=10, upper=100, step_increment=5)
        scale = Gtk.Scale(orientation=Gtk.Orientation.HORIZONTAL, adjustment=adj)
        scale.set_draw_value(False)
        scale.connect("value-changed", lambda s: subprocess.Popen(["brightnessctl", "set", f"{int(s.get_value())}%"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        hbox_br.pack_start(scale, True, True, 0)
        panel.pack_start(hbox_br, False, False, 0)

        row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        row.set_homogeneous(True)
        for txt, cmd in [
            ("Kilitle", self.show_lock),
            ("Ekran G.", self.take_screenshot),
            ("Yeniden Başlat", lambda: subprocess.Popen(["systemctl", "reboot"])),
            ("Kapat", lambda: subprocess.Popen(["systemctl", "poweroff"])),
        ]:
            b = Gtk.Button(label=txt)
            b.get_style_context().add_class("quick-btn")
            b.connect("clicked", lambda w, fn=cmd: fn())
            row.pack_start(b, True, True, 0)
        panel.pack_start(row, False, False, 0)
        self.quick_win.add(panel)

    def build_lock_window(self):
        self.lock_win = Gtk.Window()
        self.lock_win.set_decorated(False)
        self._init_layer(self.lock_win, GtkLayerShell.Layer.OVERLAY, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=-1, keyboard=GtkLayerShell.KeyboardMode.ON_DEMAND, ns="pardus-lock")

        overlay = Gtk.Overlay()
        overlay.add(self._make_wallpaper(480, 854))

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
        btn_unlock.connect("clicked", lambda b: self.hide_lock())
        box.pack_end(btn_unlock, False, False, 32)

        overlay.add_overlay(box)
        self.lock_win.add(overlay)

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
                res = subprocess.run(["pgrep", "-u", str(os.getuid()), "-f", pat],
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                return res.returncode == 0
            except Exception:
                pass
        return False

    def _kill_app_info(self, info):
        proc = info.get("proc")
        if proc is not None and proc.poll() is None:
            try:
                os.killpg(os.getpgid(proc.pid), signal.SIGTERM)
            except Exception:
                try:
                    proc.terminate()
                except Exception:
                    pass
        pat = info.get("pattern")
        if pat:
            subprocess.run(["pkill", "-TERM", "-u", str(os.getuid()), "-f", pat],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        def _force_kill():
            if proc is not None and proc.poll() is None:
                try:
                    os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
                except Exception:
                    pass
            if pat:
                subprocess.run(["pkill", "-KILL", "-u", str(os.getuid()), "-f", pat],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            return False
        GLib.timeout_add(350, _force_kill)

    def launch_app(self, desktop_id, title, icon_name):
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
                parts = [p for p in GLib.shell_parse_argv(raw)[1] if p not in ("%U", "%u", "%F", "%f", "%i", "%c", "%k")]
                if parts:
                    cmd = parts
        except Exception:
            pass
        pat = self._app_match_pattern(desktop_id, cmd)
        if desktop_id not in self.running_apps:
            if cmd:
                proc = subprocess.Popen(cmd, env=app_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            else:
                proc = subprocess.Popen(["gtk-launch", desktop_id], env=app_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            self.running_apps[desktop_id] = {"name": title, "proc": proc, "icon": icon_name, "pattern": pat, "ts": time.time()}
        else:
            if cmd:
                subprocess.Popen(cmd, env=app_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            else:
                subprocess.Popen(["gtk-launch", desktop_id], env=app_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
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
            btn_open.connect("clicked", lambda b, d=did, t=info["name"], i=info["icon"]: self.launch_app(d, t, i))
            btn_close = Gtk.Button(label="✕")
            btn_close.get_style_context().add_class("quick-btn")
            btn_close.connect("clicked", lambda b, d=did: self.close_app(d))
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
        res = subprocess.run(["pgrep", "-u", str(os.getuid()), "-x", "squeekboard"],
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if res.returncode != 0:
            subprocess.Popen(["squeekboard"], env=app_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            GLib.timeout_add(400, lambda: subprocess.Popen([
                "gdbus", "call", "--session", "--dest", "sm.puri.OSK0",
                "--object-path", "/sm/puri/OSK0", "--method", "sm.puri.OSK0.SetVisible", "true"
            ], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) and False)
            return
        try:
            out = subprocess.check_output([
                "gdbus", "call", "--session", "--dest", "sm.puri.OSK0",
                "--object-path", "/sm/puri/OSK0", "--method", "org.freedesktop.DBus.Properties.Get",
                "sm.puri.OSK0", "Visible"
            ], timeout=1).decode()
            vis = "true" if "false" in out.lower() else "false"
        except Exception:
            vis = "true"
        subprocess.Popen([
            "gdbus", "call", "--session", "--dest", "sm.puri.OSK0",
            "--object-path", "/sm/puri/OSK0", "--method", "sm.puri.OSK0.SetVisible", vis
        ], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def toggle_quick(self):
        if self.quick_visible:
            self.quick_win.hide()
            self.quick_visible = False
        else:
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
            with open("/sys/class/power_supply/battery/capacity") as f:
                bat = f.read().strip()
        except Exception:
            pass
        self.lbl_bat.set_text(f"{bat}%")

        wifi = ""
        try:
            out = subprocess.check_output(["nmcli", "-t", "-f", "ACTIVE,SSID", "dev", "wifi"], timeout=1).decode()
            for line in out.splitlines():
                if line.startswith("evet:") or line.startswith("yes:"):
                    wifi = line.split(":", 1)[1]
                    break
        except Exception:
            pass
        self.lbl_net.set_text(wifi)
        return True


def main():
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    PardusMobileShell()
    Gtk.main()


if __name__ == "__main__":
    main()
