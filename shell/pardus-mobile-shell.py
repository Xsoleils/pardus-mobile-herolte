#!/usr/bin/env python3
"""
Pardus Mobile Shell — Native Wayland Smartphone Shell for Pardus 23 (yirmiuc)
Runs on phoc (hwcomposer / Mali-T880) using GTK3 + GtkLayerShell.
Provides: Status Bar, Quick Settings, Home Screen + App Grid, 3-Button Nav Bar, Recents/Tabs, Lockscreen.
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

DOCK_APPS = [
    ("Telefon", "org.gnome.Calls.desktop", "call-start-symbolic"),
    ("Mesajlar", "sm.puri.Chatty.desktop", "chat-symbolic"),
    ("Tarayıcı", "org.gnome.Epiphany.desktop", "web-browser-symbolic"),
    ("Mağaza", "tr.org.pardus.software.desktop", "system-software-install-symbolic"),
]

GRID_APPS = [
    ("Pardus Mağaza", "tr.org.pardus.software.desktop", "system-software-install"),
    ("Pardus Hakkında", "tr.org.pardus.about.desktop", "help-about"),
    ("Tarayıcı", "org.gnome.Epiphany.desktop", "org.gnome.Epiphany"),
    ("Dosyalar", "org.gnome.Nautilus.desktop", "org.gnome.Nautilus"),
    ("Konsol", "org.gnome.Console.desktop", "org.gnome.Console"),
    ("Ayarlar", "gnome-control-center.desktop", "org.gnome.Settings"),
    ("Saatler", "org.gnome.clocks.desktop", "org.gnome.clocks"),
    ("Hesap Makinesi", "org.gnome.Calculator.desktop", "org.gnome.Calculator"),
    ("Takvim", "org.gnome.Calendar.desktop", "org.gnome.Calendar"),
    ("Kişiler", "org.gnome.Contacts.desktop", "org.gnome.Contacts"),
    ("Hava Durumu", "org.gnome.Weather.desktop", "org.gnome.Weather"),
    ("Galeri", "org.gnome.eog.desktop", "org.gnome.eog"),
    ("Güncelleyici", "tr.org.pardus.update.desktop", "system-software-update"),
    ("Bilgisayarım", "tr.org.pardus.mycomputer.desktop", "computer"),
    ("Gece Işığı", "tr.org.pardus.night-light.desktop", "night-light-symbolic"),
    ("Telefon", "org.gnome.Calls.desktop", "org.gnome.Calls"),
]

CSS = b"""
window {
    background-color: transparent;
    color: #F4F6FA;
    font-family: "Cantarell", "DejaVu Sans", sans-serif;
}
.top-bar {
    background-color: rgba(8, 12, 18, 0.88);
    border-bottom: 1px solid rgba(255, 173, 0, 0.25);
    padding: 2px 12px;
    font-size: 13px;
    font-weight: 600;
}
.nav-bar {
    background-color: rgba(8, 12, 18, 0.94);
    border-top: 1px solid rgba(255, 173, 0, 0.25);
    padding: 2px 16px;
}
.nav-btn {
    background: transparent;
    border: none;
    border-radius: 14px;
    color: #E8ECF4;
    font-size: 16px;
    font-weight: 700;
    padding: 6px 18px;
}
.nav-btn:hover, .nav-btn:active {
    background-color: rgba(255, 173, 0, 0.22);
    color: #FFAD00;
}
.home-bg {
    background-color: #070B12;
    background-image: linear-gradient(165deg, #0A1322 0%, #070B12 55%, #161006 100%);
}
.lock-bg {
    background-color: #05080E;
    background-image: linear-gradient(180deg, #0C182B 0%, #05080E 65%, #140E05 100%);
}
.clock-big {
    font-size: 54px;
    font-weight: 700;
    color: #FFFFFF;
}
.clock-date {
    font-size: 15px;
    color: #B8C4D8;
}
.pardus-badge {
    background-color: rgba(255, 173, 0, 0.16);
    border: 1px solid rgba(255, 173, 0, 0.45);
    border-radius: 999px;
    color: #FFAD00;
    padding: 3px 12px;
    font-size: 11px;
    font-weight: 700;
}
.search-entry {
    border-radius: 999px;
    background-color: rgba(255, 255, 255, 0.10);
    border: 1px solid rgba(255, 173, 0, 0.35);
    color: #FFFFFF;
    padding: 8px 16px;
    font-size: 14px;
}
.app-btn {
    background-color: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 18px;
    padding: 8px 4px;
    color: #F4F6FA;
}
.app-btn:hover, .app-btn:active {
    background-color: rgba(255, 173, 0, 0.22);
    border-color: rgba(255, 173, 0, 0.55);
}
.app-label {
    font-size: 11px;
    font-weight: 500;
}
.dock-box {
    background-color: rgba(18, 24, 36, 0.85);
    border: 1px solid rgba(255, 173, 0, 0.28);
    border-radius: 24px;
    padding: 8px 10px;
}
.overlay-panel {
    background-color: rgba(8, 12, 20, 0.96);
    border-radius: 22px;
    border: 1px solid rgba(255, 173, 0, 0.35);
    padding: 16px;
}
.recent-card {
    background-color: rgba(255, 255, 255, 0.07);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 16px;
    padding: 12px;
}
.unlock-btn {
    background-color: #FFAD00;
    color: #090D14;
    border-radius: 999px;
    font-size: 15px;
    font-weight: 700;
    padding: 12px 28px;
    border: none;
}
.danger-btn {
    background-color: rgba(220, 53, 69, 0.22);
    border: 1px solid rgba(220, 53, 69, 0.55);
    color: #FF7B89;
    border-radius: 12px;
    padding: 6px 12px;
    font-weight: 700;
}
"""


def find_desktop_info(desktop_id):
    paths = [
        f"/usr/share/applications/{desktop_id}",
        os.path.expanduser(f"~/.local/share/applications/{desktop_id}"),
    ]
    for p in paths:
        if os.path.isfile(p):
            try:
                kf = GLib.KeyFile()
                kf.load_from_file(p, GLib.KeyFileFlags.NONE)
                name = kf.get_locale_string("Desktop Entry", "Name", None)
                icon = kf.get_string("Desktop Entry", "Icon") if kf.has_key("Desktop Entry", "Icon") else "application-x-executable"
                exec_cmd = kf.get_string("Desktop Entry", "Exec") if kf.has_key("Desktop Entry", "Exec") else ""
                return name, icon, exec_cmd, p
            except Exception:
                pass
    return None, "application-x-executable", "", ""


class PardusMobileShell:
    def __init__(self):
        self.running_apps = {}  # desktop_id -> {"name": str, "proc": Popen, "icon": str, "ts": float}
        self.home_visible = True
        self.recents_visible = False
        self.quick_visible = False
        self.lock_visible = False

        provider = Gtk.CssProvider()
        provider.load_from_data(CSS)
        Gtk.StyleContext.add_provider_for_screen(
            Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        self.build_top_bar()
        self.build_nav_bar()
        self.build_home_window()
        self.build_recents_window()
        self.build_quick_window()
        self.build_lock_window()

        self.top_win.show_all()
        self.nav_win.show_all()
        self.home_win.show_all()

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

    def build_top_bar(self):
        self.top_win = Gtk.Window()
        self.top_win.set_decorated(False)
        self.top_win.set_size_request(-1, 30)
        self._init_layer(self.top_win, GtkLayerShell.Layer.TOP, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=30, ns="pardus-topbar")

        eb = Gtk.EventBox()
        eb.connect("button-press-event", lambda w, e: self.toggle_quick())
        box = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        box.get_style_context().add_class("top-bar")

        self.lbl_net = Gtk.Label(label="Wi-Fi")
        self.lbl_clock_top = Gtk.Label(label="--:--")
        self.lbl_clock_top.set_hexpand(True)
        self.lbl_bat = Gtk.Label(label="32°C  --%")

        box.pack_start(self.lbl_net, False, False, 0)
        box.pack_start(self.lbl_clock_top, True, True, 0)
        box.pack_end(self.lbl_bat, False, False, 0)
        eb.add(box)
        self.top_win.add(eb)

    def build_nav_bar(self):
        self.nav_win = Gtk.Window()
        self.nav_win.set_decorated(False)
        self.nav_win.set_size_request(-1, 46)
        self._init_layer(self.nav_win, GtkLayerShell.Layer.TOP, {
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, exclusive=46, ns="pardus-navbar")

        box = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=6)
        box.set_homogeneous(True)
        box.get_style_context().add_class("nav-bar")

        for label, cb in [
            ("◀", self.on_back),
            ("●", self.on_home),
            ("▢", self.on_recents),
            ("⌨", self.on_osk),
        ]:
            btn = Gtk.Button(label=label)
            btn.get_style_context().add_class("nav-btn")
            btn.connect("clicked", lambda b, fn=cb: fn())
            box.pack_start(btn, True, True, 0)
        self.nav_win.add(box)

    def build_home_window(self):
        self.home_win = Gtk.Window()
        self.home_win.set_decorated(False)
        self.home_win.get_style_context().add_class("home-bg")
        self._init_layer(self.home_win, GtkLayerShell.Layer.OVERLAY, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, keyboard=GtkLayerShell.KeyboardMode.ON_DEMAND, ns="pardus-home")
        GtkLayerShell.set_margin(self.home_win, GtkLayerShell.Edge.TOP, 30)
        GtkLayerShell.set_margin(self.home_win, GtkLayerShell.Edge.BOTTOM, 46)

        root = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        root.set_border_width(14)

        # Header Clock + Pardus Mobile Badge
        hdr = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=4)
        self.lbl_home_time = Gtk.Label(label="23:15")
        self.lbl_home_time.get_style_context().add_class("clock-big")
        self.lbl_home_date = Gtk.Label(label="Pazartesi, 21 Aralık")
        self.lbl_home_date.get_style_context().add_class("clock-date")
        badge = Gtk.Label(label="PARDUS MOBILE 23 • HEROLTE")
        badge.get_style_context().add_class("pardus-badge")
        badge.set_halign(Gtk.Align.CENTER)
        hdr.pack_start(self.lbl_home_time, False, False, 0)
        hdr.pack_start(self.lbl_home_date, False, False, 0)
        hdr.pack_start(badge, False, False, 4)
        root.pack_start(hdr, False, False, 4)

        # Search bar
        self.search_entry = Gtk.Entry()
        self.search_entry.set_placeholder_text("Uygulama ara...")
        self.search_entry.set_icon_from_icon_name(Gtk.EntryIconPosition.PRIMARY, "system-search-symbolic")
        self.search_entry.get_style_context().add_class("search-entry")
        self.search_entry.connect("changed", self.on_search_changed)
        root.pack_start(self.search_entry, False, False, 2)

        # Scrollable 4-column App Grid
        scroll = Gtk.ScrolledWindow()
        scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        scroll.set_vexpand(True)
        self.flow = Gtk.FlowBox()
        self.flow.set_valign(Gtk.Align.START)
        self.flow.set_max_children_per_line(4)
        self.flow.set_min_children_per_line(4)
        self.flow.set_homogeneous(True)
        self.flow.set_row_spacing(10)
        self.flow.set_column_spacing(8)
        self.flow.set_selection_mode(Gtk.SelectionMode.NONE)

        self.app_cards = []
        for title, did, fallback_icon in GRID_APPS:
            dname, icon_name, _, _ = find_desktop_info(did)
            btn = self._make_app_button(title, icon_name or fallback_icon, did)
            self.flow.add(btn)
            self.app_cards.append((title.lower(), btn))

        scroll.add(self.flow)
        root.pack_start(scroll, True, True, 0)

        # Bottom Favorites Dock
        dock = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        dock.set_homogeneous(True)
        dock.get_style_context().add_class("dock-box")
        for title, did, fallback_icon in DOCK_APPS:
            _, icon_name, _, _ = find_desktop_info(did)
            btn = self._make_app_button(title, icon_name or fallback_icon, did, icon_size=36)
            dock.pack_start(btn, True, True, 0)
        root.pack_end(dock, False, False, 0)

        self.home_win.add(root)

    def _make_app_button(self, title, icon_name, desktop_id, icon_size=38):
        btn = Gtk.Button()
        btn.get_style_context().add_class("app-btn")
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
        lbl = Gtk.Label(label=title)
        lbl.get_style_context().add_class("app-label")
        lbl.set_ellipsize(3)  # PANGO_ELLIPSIZE_END
        lbl.set_max_width_chars(11)
        vbox.pack_start(img, False, False, 0)
        vbox.pack_start(lbl, False, False, 0)
        btn.add(vbox)
        btn.connect("clicked", lambda b, d=desktop_id, t=title, i=icon_name: self.launch_app(d, t, i))
        return btn

    def build_recents_window(self):
        self.recents_win = Gtk.Window()
        self.recents_win.set_decorated(False)
        self._init_layer(self.recents_win, GtkLayerShell.Layer.OVERLAY, {
            GtkLayerShell.Edge.TOP: True,
            GtkLayerShell.Edge.BOTTOM: True,
            GtkLayerShell.Edge.LEFT: True,
            GtkLayerShell.Edge.RIGHT: True,
        }, ns="pardus-recents")
        GtkLayerShell.set_margin(self.recents_win, GtkLayerShell.Edge.TOP, 30)
        GtkLayerShell.set_margin(self.recents_win, GtkLayerShell.Edge.BOTTOM, 46)

        outer = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        outer.get_style_context().add_class("home-bg")
        outer.set_border_width(16)

        hdr = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        lbl = Gtk.Label(label="Açık Uygulamalar")
        lbl.set_xalign(0)
        lbl.get_style_context().add_class("clock-date")
        btn_clear = Gtk.Button(label="Tümünü Kapat")
        btn_clear.get_style_context().add_class("danger-btn")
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
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.LEFT, 10)
        GtkLayerShell.set_margin(self.quick_win, GtkLayerShell.Edge.RIGHT, 10)

        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        panel.get_style_context().add_class("overlay-panel")

        title = Gtk.Label(label="Pardus Hızlı Ayarlar")
        title.get_style_context().add_class("pardus-badge")
        panel.pack_start(title, False, False, 0)

        # Brightness scale
        hbox_br = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        hbox_br.pack_start(Gtk.Label(label="☀ Parlaklık"), False, False, 0)
        adj = Gtk.Adjustment(value=60, lower=10, upper=100, step_increment=5)
        scale = Gtk.Scale(orientation=Gtk.Orientation.HORIZONTAL, adjustment=adj)
        scale.set_draw_value(False)
        scale.connect("value-changed", lambda s: subprocess.Popen(["brightnessctl", "set", f"{int(s.get_value())}%"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        hbox_br.pack_start(scale, True, True, 0)
        panel.pack_start(hbox_br, False, False, 0)

        # Action row
        row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        row.set_homogeneous(True)
        for txt, cmd in [
            ("🔒 Kilitle", self.show_lock),
            ("📷 Ekran G.", self.take_screenshot),
            ("🔄 Yeniden Başlat", lambda: subprocess.Popen(["systemctl", "reboot"])),
            ("⏻ Kapat", lambda: subprocess.Popen(["systemctl", "poweroff"])),
        ]:
            b = Gtk.Button(label=txt)
            b.get_style_context().add_class("app-btn")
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

        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=16)
        box.get_style_context().add_class("lock-bg")
        box.set_valign(Gtk.Align.FILL)
        box.set_border_width(24)

        spacer1 = Gtk.Box()
        spacer1.set_vexpand(True)
        box.pack_start(spacer1, True, True, 0)

        self.lbl_lock_time = Gtk.Label(label="23:15")
        self.lbl_lock_time.get_style_context().add_class("clock-big")
        self.lbl_lock_date = Gtk.Label(label="Pazartesi, 21 Aralık")
        self.lbl_lock_date.get_style_context().add_class("clock-date")
        badge = Gtk.Label(label="PARDUS MOBILE 23")
        badge.get_style_context().add_class("pardus-badge")
        badge.set_halign(Gtk.Align.CENTER)

        box.pack_start(self.lbl_lock_time, False, False, 0)
        box.pack_start(self.lbl_lock_date, False, False, 0)
        box.pack_start(badge, False, False, 8)

        spacer2 = Gtk.Box()
        spacer2.set_vexpand(True)
        box.pack_start(spacer2, True, True, 0)

        btn_unlock = Gtk.Button(label="▲  Kilidi Aç")
        btn_unlock.get_style_context().add_class("unlock-btn")
        btn_unlock.set_halign(Gtk.Align.CENTER)
        btn_unlock.connect("clicked", lambda b: self.hide_lock())
        box.pack_end(btn_unlock, False, False, 24)
        self.lock_win.add(box)

    def launch_app(self, desktop_id, title, icon_name):
        # Clean dead processes
        dead = [k for k, v in self.running_apps.items() if v["proc"].poll() is not None]
        for k in dead:
            del self.running_apps[k]

        if desktop_id not in self.running_apps:
            proc = subprocess.Popen(["gtk-launch", desktop_id], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            self.running_apps[desktop_id] = {"name": title, "proc": proc, "icon": icon_name, "ts": time.time()}
        else:
            subprocess.Popen(["gtk-launch", desktop_id], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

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
        dead = [k for k, v in self.running_apps.items() if v["proc"].poll() is not None]
        for k in dead:
            del self.running_apps[k]

        if not self.running_apps:
            empty = Gtk.Label(label="Şu anda açık uygulama yok.")
            empty.get_style_context().add_class("clock-date")
            self.recents_list.pack_start(empty, False, False, 20)
            return

        for did, info in list(self.running_apps.items()):
            card = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=12)
            card.get_style_context().add_class("recent-card")
            img = Gtk.Image.new_from_icon_name(info["icon"], Gtk.IconSize.DIALOG)
            img.set_pixel_size(34)
            lbl = Gtk.Label(label=info["name"])
            lbl.set_xalign(0)
            btn_open = Gtk.Button(label="Aç")
            btn_open.get_style_context().add_class("app-btn")
            btn_open.connect("clicked", lambda b, d=did, t=info["name"], i=info["icon"]: self.launch_app(d, t, i))
            btn_close = Gtk.Button(label="✕")
            btn_close.get_style_context().add_class("danger-btn")
            btn_close.connect("clicked", lambda b, d=did: self.close_app(d))
            card.pack_start(img, False, False, 0)
            card.pack_start(lbl, True, True, 0)
            card.pack_end(btn_close, False, False, 0)
            card.pack_end(btn_open, False, False, 0)
            self.recents_list.pack_start(card, False, False, 0)

    def close_app(self, did):
        info = self.running_apps.pop(did, None)
        if info and info["proc"].poll() is None:
            info["proc"].terminate()
        self.refresh_recents()
        self.recents_win.show_all()

    def close_all_apps(self):
        for did in list(self.running_apps.keys()):
            info = self.running_apps.pop(did)
            if info["proc"].poll() is None:
                info["proc"].terminate()
        self.refresh_recents()
        self.recents_win.show_all()

    def on_osk(self):
        subprocess.Popen(["squeekboard"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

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
        temp = "--"
        try:
            with open("/sys/class/thermal/thermal_zone0/temp") as f:
                temp = str(int(f.read().strip()) // 1000)
        except Exception:
            pass
        self.lbl_bat.set_text(f"{temp}°C  •  {bat}%")

        wifi = "Pardus"
        try:
            out = subprocess.check_output(["nmcli", "-t", "-f", "ACTIVE,SSID", "dev", "wifi"], timeout=1).decode()
            for line in out.splitlines():
                if line.startswith("evet:") or line.startswith("yes:"):
                    wifi = f"Wi-Fi: {line.split(':', 1)[1]}"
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
