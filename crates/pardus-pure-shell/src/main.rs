//! Pardus Pure Shell (Konsept 2) — Native Rust Wayland Smartphone UI.
//!
//! Key architectural guarantees:
//! - Home screen lives on `Layer::Bottom` so newly launched apps NEVER get stuck
//!   behind or fight Z-order with the launcher.
//! - Real Wayland window tracking (`zwlr_foreign_toplevel_manager_v1`) powers
//!   Home minimization, Recents card switching, individual close, and Clear All.
//! - Thin modern Gesture Pill bar replaces the legacy 4-button desktop bar.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use pardus_pure_core::apps::{AppEntry, DOCK_APPS, GRID_APPS};
use pardus_pure_core::system::{
    collect_status, get_brightness_percent, set_brightness_percent, take_screenshot,
    toggle_bluetooth, toggle_osk, toggle_wifi,
};
use pardus_pure_core::theme::SHELL_CSS;
use pardus_pure_core::toplevel::{ToplevelCmd, ToplevelController};

struct ShellState {
    drawer_visible: bool,
    lock_visible: bool,
    night_enabled: bool,
    wifi_on: bool,
    bt_on: bool,
}

fn init_layer(
    win: &gtk::Window,
    layer: Layer,
    edges: &[(Edge, bool)],
    exclusive: i32,
    kb: KeyboardMode,
    ns: &str,
) {
    win.init_layer_shell();
    win.set_namespace(ns);
    win.set_layer(layer);
    for &(edge, anchor) in edges {
        win.set_anchor(edge, anchor);
    }
    if exclusive > 0 {
        win.set_exclusive_zone(exclusive);
    } else if exclusive == -1 {
        win.set_exclusive_zone(-1);
    }
    win.set_keyboard_mode(kb);
}

fn make_app_tile(
    app: AppEntry,
    icon_px: i32,
    show_label: bool,
    home_win: &gtk::Window,
) -> gtk::Button {
    let btn = gtk::Button::new();
    btn.style_context().add_class("squircle-tile");

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 5);
    vbox.set_halign(gtk::Align::Center);

    let icon_wrap = gtk::Box::new(gtk::Orientation::Vertical, 0);
    icon_wrap.style_context().add_class("squircle-icon-bg");
    icon_wrap.set_halign(gtk::Align::Center);

    let img = gtk::Image::from_icon_name(Some(app.icon), gtk::IconSize::Dialog);
    img.set_pixel_size(icon_px);
    icon_wrap.pack_start(&img, false, false, 0);
    vbox.pack_start(&icon_wrap, false, false, 0);

    if show_label {
        let lbl = gtk::Label::new(Some(app.title));
        lbl.style_context().add_class("icon-label");
        vbox.pack_start(&lbl, false, false, 0);
    }

    btn.add(&vbox);
    let hw = home_win.clone();
    btn.connect_clicked(move |_| {
        hw.set_layer(Layer::Bottom);
        app.launch();
    });
    btn
}

fn rebuild_recents(
    list_box: &gtk::Box,
    toplevels: &ToplevelController,
    drawer_win: &gtk::Window,
    home_win: &gtk::Window,
    state: &Rc<RefCell<ShellState>>,
) {
    for child in list_box.children() {
        list_box.remove(&child);
    }

    let wins = toplevels.list();
    if wins.is_empty() {
        let empty = gtk::Label::new(Some("Açık uygulama yok"));
        empty.style_context().add_class("date-sub");
        empty.set_margin_top(28);
        list_box.pack_start(&empty, false, false, 0);
        list_box.show_all();
        return;
    }

    for w in wins {
        let card = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        card.style_context().add_class("recent-card");

        let title_str = if w.title.is_empty() {
            w.app_id.clone()
        } else {
            w.title.clone()
        };

        let text_col = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let lbl_t = gtk::Label::new(Some(&title_str));
        lbl_t.set_xalign(0.0);
        lbl_t.style_context().add_class("recent-title");
        lbl_t.set_ellipsize(gtk::pango::EllipsizeMode::End);

        let lbl_s = gtk::Label::new(Some(&w.app_id));
        lbl_s.set_xalign(0.0);
        lbl_s.style_context().add_class("recent-sub");
        lbl_s.set_ellipsize(gtk::pango::EllipsizeMode::End);

        text_col.pack_start(&lbl_t, false, false, 0);
        text_col.pack_start(&lbl_s, false, false, 0);

        let btn_open = gtk::Button::with_label("Aç");
        btn_open.style_context().add_class("gold-pill");
        {
            let tc = toplevels.clone();
            let dw = drawer_win.clone();
            let hw = home_win.clone();
            let st = Rc::clone(state);
            let id = w.id;
            btn_open.connect_clicked(move |_| {
                hw.set_layer(Layer::Bottom);
                tc.send(ToplevelCmd::Activate(id));
                dw.hide();
                st.borrow_mut().drawer_visible = false;
            });
        }

        let btn_close = gtk::Button::with_label("✕");
        btn_close.style_context().add_class("close-pill");
        {
            let tc = toplevels.clone();
            let lb = list_box.clone();
            let dw = drawer_win.clone();
            let hw = home_win.clone();
            let st = Rc::clone(state);
            let id = w.id;
            btn_close.connect_clicked(move |_| {
                tc.send(ToplevelCmd::Close(id));
                let tc2 = tc.clone();
                let lb2 = lb.clone();
                let dw2 = dw.clone();
                let hw2 = hw.clone();
                let st2 = Rc::clone(&st);
                glib::timeout_add_local_once(Duration::from_millis(160), move || {
                    rebuild_recents(&lb2, &tc2, &dw2, &hw2, &st2);
                });
            });
        }

        card.pack_start(&text_col, true, true, 0);
        card.pack_end(&btn_close, false, false, 0);
        card.pack_end(&btn_open, false, false, 0);
        list_box.pack_start(&card, false, false, 0);
    }

    list_box.show_all();
}

fn main() {
    gtk::init().expect("GTK3 initialization failed");

    let provider = gtk::CssProvider::new();
    provider
        .load_from_data(SHELL_CSS.as_bytes())
        .expect("Failed to load Pardus Pure CSS");
    if let Some(screen) = gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let toplevels = ToplevelController::start();
    let state = Rc::new(RefCell::new(ShellState {
        drawer_visible: false,
        lock_visible: false,
        night_enabled: false,
        wifi_on: true,
        bt_on: true,
    }));

    // 1. Night Light click-through overlay (Layer::Overlay, empty input region)
    let night_win = gtk::Window::new(gtk::WindowType::Toplevel);
    night_win.set_decorated(false);
    night_win.set_app_paintable(true);
    if let Some(visual) =
        gtk::prelude::GtkWindowExt::screen(&night_win).and_then(|s| s.rgba_visual())
    {
        night_win.set_visual(Some(&visual));
    }
    init_layer(
        &night_win,
        Layer::Overlay,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        -1,
        KeyboardMode::None,
        "pardus-pure-night",
    );
    let night_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    night_box.style_context().add_class("night-overlay");
    night_win.add(&night_box);
    night_win.connect_realize(|w| {
        if let Some(gw) = w.window() {
            let empty = gtk::cairo::Region::create();
            gw.input_shape_combine_region(&empty, 0, 0);
        }
    });

    // 2. Top Status Bar (Layer::Overlay, exclusive=28)
    let top_win = gtk::Window::new(gtk::WindowType::Toplevel);
    top_win.set_decorated(false);
    top_win.set_size_request(-1, 28);
    init_layer(
        &top_win,
        Layer::Overlay,
        &[(Edge::Top, true), (Edge::Left, true), (Edge::Right, true)],
        28,
        KeyboardMode::None,
        "pardus-pure-topbar",
    );
    let top_eb = gtk::EventBox::new();
    let top_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    top_box.style_context().add_class("top-bar");
    let lbl_top_time = gtk::Label::new(Some("22:35"));
    let lbl_top_net = gtk::Label::new(Some(""));
    let lbl_top_bat = gtk::Label::new(Some("100%"));
    let wifi_ic =
        gtk::Image::from_icon_name(Some("network-wireless-symbolic"), gtk::IconSize::Menu);
    let bat_ic = gtk::Image::from_icon_name(Some("battery-full-symbolic"), gtk::IconSize::Menu);
    top_box.pack_start(&lbl_top_time, false, false, 0);
    top_box.pack_end(&lbl_top_bat, false, false, 0);
    top_box.pack_end(&bat_ic, false, false, 2);
    top_box.pack_end(&lbl_top_net, false, false, 6);
    top_box.pack_end(&wifi_ic, false, false, 0);
    top_eb.add(&top_box);
    top_win.add(&top_eb);

    // 3. Home Screen on Layer::Bottom (Fixes app-stays-on-top bug permanently!)
    let home_win = gtk::Window::new(gtk::WindowType::Toplevel);
    home_win.set_decorated(false);
    init_layer(
        &home_win,
        Layer::Bottom,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        0,
        KeyboardMode::OnDemand,
        "pardus-pure-home",
    );

    let home_root = gtk::Box::new(gtk::Orientation::Vertical, 10);
    home_root.style_context().add_class("pure-obsidian");
    home_root.set_border_width(16);

    // Left-aligned Pardus Pure hero clock (white hour + #F5A623 gold minutes)
    let clock_row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    clock_row.set_margin_top(12);
    let lbl_hour = gtk::Label::new(Some("22:"));
    lbl_hour.style_context().add_class("clock-hour");
    let lbl_min = gtk::Label::new(Some("35"));
    lbl_min.style_context().add_class("clock-min");
    clock_row.pack_start(&lbl_hour, false, false, 0);
    clock_row.pack_start(&lbl_min, false, false, 0);

    let lbl_date = gtk::Label::new(Some("Salı, 22 Aralık"));
    lbl_date.set_xalign(0.0);
    lbl_date.style_context().add_class("date-sub");

    home_root.pack_start(&clock_row, false, false, 0);
    home_root.pack_start(&lbl_date, false, false, 4);

    // App Grid (4 columns, squircle dark tiles)
    let grid_scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    grid_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    grid_scroll.set_vexpand(true);

    let flow = gtk::FlowBox::new();
    flow.set_valign(gtk::Align::Start);
    flow.set_min_children_per_line(4);
    flow.set_max_children_per_line(4);
    flow.set_homogeneous(true);
    flow.set_row_spacing(12);
    flow.set_column_spacing(8);
    flow.set_selection_mode(gtk::SelectionMode::None);

    let mut app_tiles: Vec<(String, gtk::Button)> = Vec::new();
    for &app in GRID_APPS {
        let btn = make_app_tile(app, 32, true, &home_win);
        flow.add(&btn);
        app_tiles.push((app.title.to_lowercase(), btn));
    }
    grid_scroll.add(&flow);
    home_root.pack_start(&grid_scroll, true, true, 6);

    // Thumb-reachable Search Pill above Dock
    let search_entry = gtk::Entry::new();
    search_entry.set_placeholder_text(Some("Ara..."));
    search_entry.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );
    search_entry.style_context().add_class("search-pill");
    {
        let tiles = app_tiles.clone();
        search_entry.connect_changed(move |entry| {
            let q = entry.text().trim().to_lowercase();
            for (title, btn) in &tiles {
                if let Some(parent) = btn.parent() {
                    if q.is_empty() || title.contains(&q) {
                        parent.show();
                    } else {
                        parent.hide();
                    }
                }
            }
        });
    }
    home_root.pack_start(&search_entry, false, false, 4);

    // Bottom Dock (4 core apps)
    let dock = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    dock.set_homogeneous(true);
    dock.style_context().add_class("pure-dock");
    for &app in DOCK_APPS {
        let btn = make_app_tile(app, 30, false, &home_win);
        dock.pack_start(&btn, true, true, 0);
    }
    home_root.pack_end(&dock, false, false, 2);
    home_win.add(&home_root);

    // 4. Multitasking & Quick Control Drawer (Layer::Overlay)
    let drawer_win = gtk::Window::new(gtk::WindowType::Toplevel);
    drawer_win.set_decorated(false);
    init_layer(
        &drawer_win,
        Layer::Overlay,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        0,
        KeyboardMode::OnDemand,
        "pardus-pure-drawer",
    );
    let drawer_root = gtk::Box::new(gtk::Orientation::Vertical, 14);
    drawer_root.style_context().add_class("drawer-bg");
    drawer_root.set_border_width(16);

    // Top Quick Toggles Strip
    let quick_strip = gtk::Box::new(gtk::Orientation::Vertical, 10);
    quick_strip.style_context().add_class("quick-strip");

    let q_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    q_row.set_homogeneous(true);

    let btn_wifi = gtk::Button::with_label("Wi-Fi");
    btn_wifi.style_context().add_class("quick-tile");
    btn_wifi.style_context().add_class("quick-tile-active");
    {
        let st = Rc::clone(&state);
        btn_wifi.connect_clicked(move |b| {
            let mut s = st.borrow_mut();
            s.wifi_on = !s.wifi_on;
            toggle_wifi(s.wifi_on);
            if s.wifi_on {
                b.style_context().add_class("quick-tile-active");
            } else {
                b.style_context().remove_class("quick-tile-active");
            }
        });
    }

    let btn_bt = gtk::Button::with_label("BT");
    btn_bt.style_context().add_class("quick-tile");
    btn_bt.style_context().add_class("quick-tile-active");
    {
        let st = Rc::clone(&state);
        btn_bt.connect_clicked(move |b| {
            let mut s = st.borrow_mut();
            s.bt_on = !s.bt_on;
            toggle_bluetooth(s.bt_on);
            if s.bt_on {
                b.style_context().add_class("quick-tile-active");
            } else {
                b.style_context().remove_class("quick-tile-active");
            }
        });
    }

    let btn_night = gtk::Button::with_label("Gece");
    btn_night.style_context().add_class("quick-tile");
    {
        let st = Rc::clone(&state);
        let nw = night_win.clone();
        btn_night.connect_clicked(move |b| {
            let mut s = st.borrow_mut();
            s.night_enabled = !s.night_enabled;
            if s.night_enabled {
                nw.show_all();
                b.style_context().add_class("quick-tile-active");
            } else {
                nw.hide();
                b.style_context().remove_class("quick-tile-active");
            }
        });
    }

    let btn_shot = gtk::Button::with_label("Ekran G.");
    btn_shot.style_context().add_class("quick-tile");
    {
        let dw = drawer_win.clone();
        let st = Rc::clone(&state);
        btn_shot.connect_clicked(move |_| {
            dw.hide();
            st.borrow_mut().drawer_visible = false;
            glib::timeout_add_local_once(Duration::from_millis(250), move || {
                take_screenshot();
            });
        });
    }

    q_row.pack_start(&btn_wifi, true, true, 0);
    q_row.pack_start(&btn_bt, true, true, 0);
    q_row.pack_start(&btn_night, true, true, 0);
    q_row.pack_start(&btn_shot, true, true, 0);

    let br_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let lbl_br = gtk::Label::new(Some("Parlaklık"));
    lbl_br.style_context().add_class("recent-sub");
    let br_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 5.0, 100.0, 5.0);
    br_scale.set_draw_value(false);
    br_scale.set_value(f64::from(get_brightness_percent()));
    br_scale.connect_value_changed(|s| {
        set_brightness_percent(s.value() as u8);
    });
    br_row.pack_start(&lbl_br, false, false, 0);
    br_row.pack_start(&br_scale, true, true, 0);

    quick_strip.pack_start(&q_row, false, false, 0);
    quick_strip.pack_start(&br_row, false, false, 0);
    drawer_root.pack_start(&quick_strip, false, false, 0);

    // Recents Header + Live Wayland Window List
    let rec_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let lbl_rec = gtk::Label::new(Some("Açık Uygulamalar"));
    lbl_rec.set_xalign(0.0);
    lbl_rec.style_context().add_class("recent-title");
    rec_hdr.pack_start(&lbl_rec, true, true, 0);
    drawer_root.pack_start(&rec_hdr, false, false, 0);

    let recents_scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    recents_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    recents_scroll.set_vexpand(true);
    let recents_list = gtk::Box::new(gtk::Orientation::Vertical, 10);
    recents_scroll.add(&recents_list);
    drawer_root.pack_start(&recents_scroll, true, true, 0);

    // Bottom Actions: Lock + Temizle (Close All)
    let bot_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    bot_row.set_halign(gtk::Align::Center);
    let btn_clear_all = gtk::Button::with_label("Temizle");
    btn_clear_all.style_context().add_class("gold-pill");
    {
        let tc = toplevels.clone();
        let rl = recents_list.clone();
        let dw = drawer_win.clone();
        let hw = home_win.clone();
        let st = Rc::clone(&state);
        btn_clear_all.connect_clicked(move |_| {
            tc.send(ToplevelCmd::CloseAll);
            let tc2 = tc.clone();
            let rl2 = rl.clone();
            let dw2 = dw.clone();
            let hw2 = hw.clone();
            let st2 = Rc::clone(&st);
            glib::timeout_add_local_once(Duration::from_millis(200), move || {
                rebuild_recents(&rl2, &tc2, &dw2, &hw2, &st2);
            });
        });
    }
    let btn_lock = gtk::Button::with_label("Kilitle");
    btn_lock.style_context().add_class("quick-tile");
    bot_row.pack_start(&btn_lock, false, false, 0);
    bot_row.pack_start(&btn_clear_all, false, false, 0);
    drawer_root.pack_end(&bot_row, false, false, 4);
    drawer_win.add(&drawer_root);

    // 5. Lockscreen (Layer::Overlay)
    let lock_win = gtk::Window::new(gtk::WindowType::Toplevel);
    lock_win.set_decorated(false);
    init_layer(
        &lock_win,
        Layer::Overlay,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        -1,
        KeyboardMode::OnDemand,
        "pardus-pure-lock",
    );
    let lock_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
    lock_box.style_context().add_class("pure-obsidian");
    lock_box.set_border_width(28);
    let sp1 = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sp1.set_vexpand(true);
    let lock_time_row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    lock_time_row.set_halign(gtk::Align::Center);
    let lbl_lock_h = gtk::Label::new(Some("22:"));
    lbl_lock_h.style_context().add_class("clock-hour");
    let lbl_lock_m = gtk::Label::new(Some("35"));
    lbl_lock_m.style_context().add_class("clock-min");
    lock_time_row.pack_start(&lbl_lock_h, false, false, 0);
    lock_time_row.pack_start(&lbl_lock_m, false, false, 0);
    let lbl_lock_date = gtk::Label::new(Some("Salı, 22 Aralık"));
    lbl_lock_date.style_context().add_class("date-sub");
    let sp2 = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sp2.set_vexpand(true);
    let btn_unlock = gtk::Button::with_label("Kilidi Aç");
    btn_unlock.style_context().add_class("gold-pill");
    btn_unlock.set_halign(gtk::Align::Center);
    {
        let lw = lock_win.clone();
        let st = Rc::clone(&state);
        btn_unlock.connect_clicked(move |_| {
            lw.hide();
            st.borrow_mut().lock_visible = false;
        });
    }
    lock_box.pack_start(&sp1, true, true, 0);
    lock_box.pack_start(&lock_time_row, false, false, 0);
    lock_box.pack_start(&lbl_lock_date, false, false, 0);
    lock_box.pack_start(&sp2, true, true, 0);
    lock_box.pack_end(&btn_unlock, false, false, 28);
    lock_win.add(&lock_box);

    // Wire Lock button in Drawer
    {
        let dw = drawer_win.clone();
        let lw = lock_win.clone();
        let st = Rc::clone(&state);
        btn_lock.connect_clicked(move |_| {
            dw.hide();
            lw.show_all();
            let mut s = st.borrow_mut();
            s.drawer_visible = false;
            s.lock_visible = true;
        });
    }

    // Wire Top Bar tap -> Toggle Drawer
    {
        let dw = drawer_win.clone();
        let hw = home_win.clone();
        let rl = recents_list.clone();
        let tc = toplevels.clone();
        let st = Rc::clone(&state);
        top_eb.connect_button_press_event(move |_, _| {
            let open = {
                let mut s = st.borrow_mut();
                s.drawer_visible = !s.drawer_visible;
                s.drawer_visible
            };
            if open {
                rebuild_recents(&rl, &tc, &dw, &hw, &st);
                dw.show_all();
            } else {
                dw.hide();
            }
            glib::Propagation::Stop
        });
    }

    // 6. Modern Bottom Gesture Pill Bar (Layer::Overlay, exclusive=34)
    let nav_win = gtk::Window::new(gtk::WindowType::Toplevel);
    nav_win.set_decorated(false);
    nav_win.set_size_request(-1, 34);
    init_layer(
        &nav_win,
        Layer::Overlay,
        &[
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        34,
        KeyboardMode::None,
        "pardus-pure-gesture",
    );
    let nav_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    nav_box.style_context().add_class("gesture-bar");

    // Subtle left Recents trigger
    let btn_recents = gtk::Button::new();
    btn_recents.style_context().add_class("gesture-side-btn");
    btn_recents.add(&gtk::Image::from_icon_name(
        Some("view-paged-symbolic"),
        gtk::IconSize::Menu,
    ));
    {
        let dw = drawer_win.clone();
        let hw = home_win.clone();
        let rl = recents_list.clone();
        let tc = toplevels.clone();
        let st = Rc::clone(&state);
        btn_recents.connect_clicked(move |_| {
            let open = {
                let mut s = st.borrow_mut();
                s.drawer_visible = !s.drawer_visible;
                s.drawer_visible
            };
            if open {
                rebuild_recents(&rl, &tc, &dw, &hw, &st);
                dw.show_all();
            } else {
                dw.hide();
            }
        });
    }

    // Center Gesture Pill -> Home (raises Home cleanly to Layer::Top above any running app)
    let pill_wrap = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    pill_wrap.set_halign(gtk::Align::Center);
    pill_wrap.set_valign(gtk::Align::Center);
    let btn_pill = gtk::Button::new();
    btn_pill.style_context().add_class("gesture-pill-btn");
    {
        let dw = drawer_win.clone();
        let hw = home_win.clone();
        let st = Rc::clone(&state);
        btn_pill.connect_clicked(move |_| {
            dw.hide();
            st.borrow_mut().drawer_visible = false;
            hw.set_layer(Layer::Top);
            hw.show_all();
        });
    }
    pill_wrap.pack_start(&btn_pill, false, false, 0);

    // Subtle right OSK toggle
    let btn_osk = gtk::Button::new();
    btn_osk.style_context().add_class("gesture-side-btn");
    btn_osk.add(&gtk::Image::from_icon_name(
        Some("input-keyboard-symbolic"),
        gtk::IconSize::Menu,
    ));
    btn_osk.connect_clicked(|_| {
        toggle_osk();
    });

    nav_box.pack_start(&btn_recents, false, false, 0);
    nav_box.pack_start(&pill_wrap, true, true, 0);
    nav_box.pack_end(&btn_osk, false, false, 0);
    nav_win.add(&nav_box);

    // Periodic status refresh (every 5s to keep idle CPU ~0%)
    let update_ui = {
        let lbl_top_time = lbl_top_time.clone();
        let lbl_top_net = lbl_top_net.clone();
        let lbl_top_bat = lbl_top_bat.clone();
        let lbl_hour = lbl_hour.clone();
        let lbl_min = lbl_min.clone();
        let lbl_date = lbl_date.clone();
        let lbl_lock_h = lbl_lock_h.clone();
        let lbl_lock_m = lbl_lock_m.clone();
        let lbl_lock_date = lbl_lock_date.clone();
        move || {
            let st = collect_status();
            let full_t = format!("{}:{}", st.hour, st.minute);
            lbl_top_time.set_text(&full_t);
            lbl_top_net.set_text(&st.wifi_ssid);
            lbl_top_bat.set_text(&format!("{}%", st.battery_pct));

            let h_colon = format!("{}:", st.hour);
            lbl_hour.set_text(&h_colon);
            lbl_min.set_text(&st.minute);
            lbl_date.set_text(&st.date_tr);

            lbl_lock_h.set_text(&h_colon);
            lbl_lock_m.set_text(&st.minute);
            lbl_lock_date.set_text(&st.date_tr);
            glib::ControlFlow::Continue
        }
    };
    update_ui();
    glib::timeout_add_seconds_local(5, update_ui);

    home_win.show_all();
    top_win.show_all();
    nav_win.show_all();

    gtk::main();
}
