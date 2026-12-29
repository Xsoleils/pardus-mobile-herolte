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
use pardus_pure_core::system::{
    ensure_osk_running_async, read_local_clock_status, request_radio_health_async,
    set_osk_visible_async as set_osk_visible, BusServiceAvailability,
};
use pardus_pure_core::theme::{RICING_GTK3_CSS, SHELL_CSS};
use pardus_pure_core::toplevel::{
    HomeLayerPolicy, HomeLayerTarget, ToplevelCmd, ToplevelController,
};

/// Dispatches a `Send` callback onto the GTK main loop via `glib::idle_add`
/// (always queued as an asynchronous source on the default `MainContext`, never
/// executed synchronously on a background worker thread).
pub(crate) fn post_to_gtk_main<F: FnOnce() + Send + 'static>(f: F) {
    let mut slot = Some(f);
    glib::idle_add(move || {
        if let Some(cb) = slot.take() {
            cb();
        }
        glib::ControlFlow::Break
    });
}

type CallbackSlot = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

pub struct ShellState {
    pub drawer_visible: bool,
    pub shade_visible: bool,
    pub recents_visible: bool,
    pub lock_visible: bool,
    pub night_enabled: bool,
    pub wifi_on: bool,
    pub bt_on: bool,
    pub home_layer_policy: HomeLayerPolicy,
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
    let combined_css = format!("{SHELL_CSS}\n{RICING_GTK3_CSS}");
    provider
        .load_from_data(combined_css.as_bytes())
        .expect("Failed to load Pardus Pure CSS");
    if let Some(screen) = gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let toplevels = ToplevelController::start();
    ensure_osk_running_async();

    let state = Rc::new(RefCell::new(ShellState {
        drawer_visible: false,
        shade_visible: false,
        recents_visible: false,
        lock_visible: false,
        night_enabled: false,
        wifi_on: true,
        bt_on: true,
        home_layer_policy: HomeLayerPolicy::new(),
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
    if shade::should_open_shade_for_smoke(std::env::var("PARDUS_PURE_OPEN_SHADE").ok().as_deref()) {
        shade_ui.open_for_smoke(&state);
    }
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
            let snap = tc.list();
            st.borrow_mut().home_layer_policy.on_home_requested(&snap);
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

    // Event-revision-gated reconciliation: zero list cloning or Wayland calls while idle;
    // reconciles immediately when wlr-foreign-toplevel commits Done/Closed or when an overlay closes.
    {
        let hw = home_ui.home_win.clone();
        let tc = toplevels.clone();
        let st = Rc::clone(&state);
        let mut last_rev: u64 = u64::MAX;
        let mut was_overlay_active = false;
        glib::timeout_add_local(std::time::Duration::from_millis(150), move || {
            let s = st.borrow();
            let overlay_active =
                s.lock_visible || s.drawer_visible || s.shade_visible || s.recents_visible;
            drop(s);
            if overlay_active {
                was_overlay_active = true;
                return glib::ControlFlow::Continue;
            }
            let rev = tc.revision();
            if rev != last_rev || was_overlay_active {
                last_rev = rev;
                was_overlay_active = false;
                let snap = tc.list();
                if let Some(target) = st.borrow_mut().home_layer_policy.reconcile(&snap) {
                    match target {
                        HomeLayerTarget::Top => hw.set_layer(Layer::Top),
                        HomeLayerTarget::Bottom => hw.set_layer(Layer::Bottom),
                    }
                }
            }
            glib::ControlFlow::Continue
        });
    }

    struct NetUiTarget {
        lbl_net: gtk::Label,
        net_gen: Rc<std::cell::Cell<u64>>,
    }
    thread_local! {
        static NET_UI_TARGET: RefCell<Option<NetUiTarget>> = const { RefCell::new(None) };
    }

    let net_gen = Rc::new(std::cell::Cell::new(0u64));
    NET_UI_TARGET.with(|cell| {
        *cell.borrow_mut() = Some(NetUiTarget {
            lbl_net: home_ui.lbl_top_net.clone(),
            net_gen: Rc::clone(&net_gen),
        });
    });

    let update_ui = {
        let lbl_top_time = home_ui.lbl_top_time.clone();
        let lbl_top_bat = home_ui.lbl_top_bat.clone();
        let lbl_hour = home_ui.lbl_hour.clone();
        let lbl_min = home_ui.lbl_min.clone();
        let lbl_date = home_ui.lbl_date.clone();
        let lbl_lock_h = lock_ui.lbl_hour.clone();
        let lbl_lock_m = lock_ui.lbl_min.clone();
        let lbl_lock_date = lock_ui.lbl_date.clone();
        let net_gen = Rc::clone(&net_gen);
        move || {
            // Fast local-only update (clock, Turkish date, sysfs battery): zero D-Bus I/O.
            let st = read_local_clock_status();
            let full_t = format!("{}:{}", st.hour, st.minute);
            lbl_top_time.set_text(&full_t);
            lbl_top_bat.set_text(&format!("{}%", st.battery_pct));

            let h_colon = format!("{}:", st.hour);
            lbl_hour.set_text(&h_colon);
            lbl_min.set_text(&st.minute);
            lbl_date.set_text(&st.date_tr);

            lbl_lock_h.set_text(&st.hour);
            lbl_lock_m.set_text(&st.minute);
            lbl_lock_date.set_text(&st.date_tr);

            // Non-blocking D-Bus radio/health refresh dispatched back to GTK main context.
            let seq = net_gen.get().wrapping_add(1);
            net_gen.set(seq);
            request_radio_health_async(move |health| {
                post_to_gtk_main(move || {
                    NET_UI_TARGET.with(|cell| {
                        let borrow = cell.borrow();
                        let Some(target) = borrow.as_ref() else {
                            return;
                        };
                        if target.net_gen.get() != seq {
                            return;
                        }
                        let text = match health.availability {
                            BusServiceAvailability::Available => {
                                health.wifi_ssid.unwrap_or_default()
                            }
                            BusServiceAvailability::Degraded => match health.wifi_ssid {
                                Ok(ssid) if !ssid.is_empty() => format!("⚠ {ssid}"),
                                _ => "⚠ Servis".to_string(),
                            },
                            BusServiceAvailability::Unavailable => "⚠ D-Bus".to_string(),
                        };
                        target.lbl_net.set_text(&text);
                        target
                            .lbl_net
                            .set_tooltip_text(health.last_error_user_message.as_deref());
                    });
                });
            });
            glib::ControlFlow::Continue
        }
    };
    update_ui();
    glib::timeout_add_seconds_local(5, update_ui);

    home_ui.home_win.show_all();
    home_ui.top_win.show_all();
    nav_ui.win.show_all();

    gtk::main();
    pardus_pure_core::system::shutdown_system_bus();
}

#[cfg(test)]
mod tests {
    use super::post_to_gtk_main;
    use gtk::glib;
    use std::sync::mpsc;

    #[test]
    fn post_to_gtk_main_executes_on_main_loop_thread_not_worker_thread() {
        let main_ctx = glib::MainContext::default();
        let _guard = main_ctx
            .acquire()
            .expect("test thread must own default MainContext");
        let main_loop = glib::MainLoop::new(Some(&main_ctx), false);
        let main_thread_id = std::thread::current().id();
        let (tx, rx) = mpsc::channel();
        let ml_quit = main_loop.clone();

        let worker = std::thread::spawn(move || {
            let worker_id = std::thread::current().id();
            post_to_gtk_main(move || {
                let exec_id = std::thread::current().id();
                let _ = tx.send((worker_id, exec_id));
                ml_quit.quit();
            });
        });

        main_loop.run();
        worker.join().unwrap();
        let (worker_id, exec_id) = rx.recv().unwrap();
        assert_ne!(exec_id, worker_id);
        assert_eq!(exec_id, main_thread_id);
    }
}
