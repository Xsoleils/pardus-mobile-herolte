//! Pardus Pure Shell — Native Rust Wayland Smartphone UI.

mod drawer;
mod home;
mod lock;
mod nav;
mod recents;
mod shade;

use std::cell::RefCell;
use std::rc::Rc;

use gtk::gdk;
use gtk::gdk::prelude::GdkPixbufExt;
use gtk::gdk_pixbuf::prelude::PixbufLoaderExt;
use gtk::gdk_pixbuf::PixbufLoader;
use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use pardus_pure_core::icons::app_icon_svg;
use pardus_pure_core::system::{collect_status, ensure_osk_running, set_osk_visible};
use pardus_pure_core::theme::SHELL_CSS;
use pardus_pure_core::toplevel::{ToplevelCmd, ToplevelController};

type CallbackSlot = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

pub struct ShellState {
    pub drawer_visible: bool,
    pub shade_visible: bool,
    pub recents_visible: bool,
    pub lock_visible: bool,
    pub night_enabled: bool,
    pub wifi_on: bool,
    pub bt_on: bool,
}

pub fn logical_display_size() -> (i32, i32) {
    gdk::Display::default()
        .and_then(|d| d.monitor(0))
        .map(|m| {
            let g = m.geometry();
            (g.width().max(320), g.height().max(480))
        })
        .unwrap_or((480, 853))
}

pub fn init_layer(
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

pub fn make_rgba_window() -> gtk::Window {
    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.set_decorated(false);
    win.set_app_paintable(true);
    if let Some(visual) = gtk::prelude::GtkWindowExt::screen(&win).and_then(|s| s.rgba_visual()) {
        win.set_visual(Some(&visual));
    }
    win
}

pub fn render_svg_rect(svg: &str, logical_w: i32, logical_h: i32, scale: i32) -> gtk::Image {
    let s = scale.max(1);
    let pw = (logical_w * s).max(16);
    let ph = (logical_h * s).max(16);
    if let Ok(loader) = PixbufLoader::with_type("svg") {
        loader.set_size(pw, ph);
        if loader.write(svg.as_bytes()).is_ok() && loader.close().is_ok() {
            if let Some(pixbuf) = loader.pixbuf() {
                if let Some(surface) = pixbuf.create_surface::<gdk::Window>(s, None) {
                    return gtk::Image::from_surface(Some(&surface));
                }
                return gtk::Image::from_pixbuf(Some(&pixbuf));
            }
        }
    }
    gtk::Image::new()
}

pub fn render_svg_markup(svg: &str, logical_px: i32, scale: i32) -> gtk::Image {
    render_svg_rect(svg, logical_px, logical_px, scale)
}

pub fn render_svg_icon(key: &str, logical_px: i32, scale: i32) -> gtk::Image {
    render_svg_markup(app_icon_svg(key), logical_px, scale)
}

fn build_night_overlay() -> gtk::Window {
    let night_win = make_rgba_window();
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
    let apply_empty_mask = |w: &gtk::Window| {
        if let Some(gw) = w.window() {
            let empty = gtk::cairo::Region::create();
            gw.input_shape_combine_region(&empty, 0, 0);
        }
    };
    night_win.connect_realize(apply_empty_mask);
    night_win.connect_map(apply_empty_mask);
    night_win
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
    ensure_osk_running();

    let state = Rc::new(RefCell::new(ShellState {
        drawer_visible: false,
        shade_visible: false,
        recents_visible: false,
        lock_visible: false,
        night_enabled: false,
        wifi_on: true,
        bt_on: true,
    }));

    let night_win = build_night_overlay();
    let open_drawer_slot: CallbackSlot = Rc::new(RefCell::new(None));
    let on_open_drawer: Rc<dyn Fn()> = {
        let slot = Rc::clone(&open_drawer_slot);
        Rc::new(move || {
            if let Some(cb) = slot.borrow().as_ref() {
                cb();
            }
        })
    };
    let open_search_slot: CallbackSlot = Rc::new(RefCell::new(None));
    let on_open_search: Rc<dyn Fn()> = {
        let slot = Rc::clone(&open_search_slot);
        Rc::new(move || {
            if let Some(cb) = slot.borrow().as_ref() {
                cb();
            }
        })
    };
    let home_ui = home::build_home(&state, on_open_drawer, on_open_search);
    let drawer_ui = Rc::new(drawer::build_drawer(&home_ui.home_win, &state));
    let recents_ui = Rc::new(recents::build_recents(
        &toplevels,
        &home_ui.home_win,
        &state,
    ));
    let lock_ui = Rc::new(lock::build_lock(&state));
    let nav_win_slot: Rc<RefCell<Option<gtk::Window>>> = Rc::new(RefCell::new(None));

    *open_drawer_slot.borrow_mut() = Some({
        let dw = Rc::clone(&drawer_ui);
        let rw = Rc::clone(&recents_ui);
        let st = Rc::clone(&state);
        Rc::new(move || {
            if st.borrow().lock_visible || st.borrow().shade_visible {
                return;
            }
            rw.close(&st);
            dw.open(&st);
        })
    });
    *open_search_slot.borrow_mut() = Some({
        let dw = Rc::clone(&drawer_ui);
        let rw = Rc::clone(&recents_ui);
        let st = Rc::clone(&state);
        Rc::new(move || {
            if st.borrow().lock_visible || st.borrow().shade_visible {
                return;
            }
            rw.close(&st);
            dw.open_for_search(&st);
        })
    });

    let lock_cb: Rc<dyn Fn()> = {
        let dw = Rc::clone(&drawer_ui);
        let rw = Rc::clone(&recents_ui);
        let lw = Rc::clone(&lock_ui);
        let tw = home_ui.top_win.clone();
        let nws = Rc::clone(&nav_win_slot);
        let st = Rc::clone(&state);
        Rc::new(move || {
            dw.close(&st);
            rw.close(&st);
            set_osk_visible(false);
            tw.hide();
            if let Some(nw) = nws.borrow().as_ref() {
                nw.hide();
            }
            lw.show(&st);
        })
    };

    let shade_ui = Rc::new(shade::build_shade(
        &night_win,
        &home_ui.home_win,
        lock_cb,
        &state,
    ));
    {
        let sw = shade_ui.win.clone();
        let tw = home_ui.top_win.clone();
        let nws = Rc::clone(&nav_win_slot);
        let st = Rc::clone(&state);
        lock_ui.win.connect_show(move |_| {
            sw.hide();
            st.borrow_mut().shade_visible = false;
            tw.hide();
            if let Some(nw) = nws.borrow().as_ref() {
                nw.hide();
            }
        });
    }
    {
        let tw = home_ui.top_win.clone();
        let nws = Rc::clone(&nav_win_slot);
        let st = Rc::clone(&state);
        lock_ui.win.connect_hide(move |w| {
            if st.borrow().lock_visible {
                w.set_keyboard_mode(KeyboardMode::Exclusive);
                w.show_all();
                return;
            }
            tw.show_all();
            if let Some(nw) = nws.borrow().as_ref() {
                nw.show_all();
            }
        });
    }

    // Top bar swipe-down tracks finger in real time to open Notification Shade
    {
        let sh = Rc::clone(&shade_ui);
        let st = Rc::clone(&state);
        let top_drag = gtk::GestureDrag::new(&home_ui.top_eb);
        {
            let sh = Rc::clone(&sh);
            let st = Rc::clone(&st);
            top_drag.connect_drag_begin(move |_, _, _| {
                sh.begin_drag(&st);
            });
        }
        {
            let sh = Rc::clone(&sh);
            let st = Rc::clone(&st);
            top_drag.connect_drag_update(move |_, _, dy| {
                sh.update_drag(dy, &st);
            });
        }
        {
            let sh = Rc::clone(&sh);
            let st = Rc::clone(&st);
            top_drag.connect_drag_end(move |_, dx, dy| {
                sh.end_drag(dx, dy, &st);
            });
        }
        {
            let sh = Rc::clone(&sh);
            let st = Rc::clone(&st);
            top_drag.connect_cancel(move |_, _| {
                sh.abort(&st);
            });
        }
        unsafe {
            home_ui.top_win.set_data("top-shade-drag", top_drag);
        }
    }

    let on_home: Rc<dyn Fn()> = {
        let dw = Rc::clone(&drawer_ui);
        let sh = Rc::clone(&shade_ui);
        let rw = Rc::clone(&recents_ui);
        let hw = home_ui.home_win.clone();
        let tc = toplevels.clone();
        let st = Rc::clone(&state);
        Rc::new(move || {
            if st.borrow().lock_visible {
                return;
            }
            dw.close(&st);
            sh.close(&st);
            rw.close(&st);
            set_osk_visible(false);
            tc.send(ToplevelCmd::MinimizeAll);
            hw.set_layer(Layer::Top);
            hw.show_all();
        })
    };

    let on_recents: Rc<dyn Fn()> = {
        let dw = Rc::clone(&drawer_ui);
        let sh = Rc::clone(&shade_ui);
        let rw = Rc::clone(&recents_ui);
        let st = Rc::clone(&state);
        Rc::new(move || {
            if st.borrow().lock_visible {
                return;
            }
            let was_open = st.borrow().recents_visible;
            dw.close(&st);
            sh.close(&st);
            set_osk_visible(false);
            if was_open {
                rw.close(&st);
            } else {
                rw.open(&st);
            }
        })
    };

    let nav_ui = nav::build_nav(on_home, on_recents);
    *nav_win_slot.borrow_mut() = Some(nav_ui.win.clone());

    let update_ui = {
        let lbl_top_time = home_ui.lbl_top_time.clone();
        let lbl_top_net = home_ui.lbl_top_net.clone();
        let lbl_top_bat = home_ui.lbl_top_bat.clone();
        let lbl_hour = home_ui.lbl_hour.clone();
        let lbl_min = home_ui.lbl_min.clone();
        let lbl_date = home_ui.lbl_date.clone();
        let lbl_lock_h = lock_ui.lbl_hour.clone();
        let lbl_lock_m = lock_ui.lbl_min.clone();
        let lbl_lock_date = lock_ui.lbl_date.clone();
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

            lbl_lock_h.set_text(&st.hour);
            lbl_lock_m.set_text(&st.minute);
            lbl_lock_date.set_text(&st.date_tr);
            glib::ControlFlow::Continue
        }
    };
    update_ui();
    glib::timeout_add_seconds_local(5, update_ui);

    home_ui.home_win.show_all();
    home_ui.top_win.show_all();
    nav_ui.win.show_all();

    gtk::main();
}
