use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use pardus_pure_core::apps::DOCK_APPS;
use pardus_pure_core::system::{
    get_brightness_percent, has_backlight_control, read_audio_summary, read_battery,
    request_radio_health_async, set_audio_mute, set_audio_volume_percent,
    set_brightness_percent_verified, subscribe_radio_health_changes, take_screenshot,
    toggle_bluetooth_async, toggle_wifi_async, RadioHealth,
};

use crate::{init_layer, logical_display_size, make_rgba_window, ShellState};

const SHADE_OPEN_Y: i32 = 0;
const SHADE_CLOSED_Y: i32 = -480;
const ANIM_DURATION_MS: f64 = 160.0;

pub struct ShadeUi {
    pub win: gtk::Window,
    fixed: gtk::Fixed,
    panel_wrap: gtk::Box,
    current_y: Rc<Cell<i32>>,
    drag_start_y: Rc<Cell<f64>>,
    anim_src: Rc<RefCell<Option<glib::SourceId>>>,
    lbl_hdr_time: gtk::Label,
    lbl_hdr_bat: gtk::Label,
    btn_wifi: gtk::Button,
    btn_bt: gtk::Button,
    btn_night: gtk::Button,
    br_scale: gtk::Scale,
    lbl_br_pct: gtk::Label,
    syncing_br: Rc<Cell<bool>>,
    sync_gen: Rc<Cell<u64>>,
    wifi_gen: Rc<Cell<u64>>,
    bt_gen: Rc<Cell<u64>>,
}

struct ShadeAsyncTarget {
    sync_gen: Rc<Cell<u64>>,
    wifi_gen: Rc<Cell<u64>>,
    bt_gen: Rc<Cell<u64>>,
    btn_wifi: gtk::Button,
    lbl_wifi: gtk::Label,
    btn_bt: gtk::Button,
    br_scale: gtk::Scale,
    lbl_br_pct: gtk::Label,
    syncing_br: Rc<Cell<bool>>,
    vol_scale: gtk::Scale,
    btn_mute: gtk::Button,
    lbl_vol_pct: gtk::Label,
    syncing_vol: Rc<Cell<bool>>,
    is_muted: Rc<Cell<bool>>,
    state: Rc<RefCell<ShellState>>,
}

thread_local! {
    static SHADE_ASYNC_TARGET: RefCell<Option<ShadeAsyncTarget>> = const { RefCell::new(None) };
}

enum ShadeAsyncMsg {
    Sync {
        seq: u64,
        wifi_gen_snap: u64,
        bt_gen_snap: u64,
        health: RadioHealth,
    },
    PushSync {
        health: RadioHealth,
    },
    BrightnessReadback {
        pct: u8,
    },
    AudioSync {
        vol_opt: Option<u8>,
        muted: bool,
    },
    WifiToggle {
        seq: u64,
        next: bool,
        res: Result<(), String>,
    },
    BtToggle {
        seq: u64,
        next: bool,
        res: Result<(), String>,
    },
}

fn format_wifi_tile_label(enabled: bool, ssid: &str) -> String {
    if !enabled {
        "Wi-Fi".to_string()
    } else if ssid.is_empty() {
        "Wi-Fi (Açık)".to_string()
    } else if ssid.chars().count() > 11 {
        let short: String = ssid.chars().take(10).collect();
        format!("{short}…")
    } else {
        ssid.to_string()
    }
}

fn apply_wifi_health_to_shade(t: &ShadeAsyncTarget, health: &RadioHealth) {
    match &health.wifi_enabled {
        Ok(w) => {
            t.state.borrow_mut().wifi_on = *w;
            set_active_class(&t.btn_wifi, *w);
            let ssid = health.wifi_ssid.as_deref().unwrap_or("");
            t.lbl_wifi.set_text(&format_wifi_tile_label(*w, ssid));
            if *w && ssid.is_empty() {
                t.btn_wifi
                    .set_tooltip_text(Some("Wi-Fi açık • Bağlı değil"));
            } else if *w {
                t.btn_wifi.set_tooltip_text(Some(ssid));
            } else {
                t.btn_wifi.set_tooltip_text(Some("Wi-Fi kapalı"));
            }
        }
        Err(err_msg) => {
            t.lbl_wifi.set_text("Wi-Fi");
            t.btn_wifi.set_tooltip_text(Some(err_msg.as_str()));
        }
    }
}

fn apply_bt_health_to_shade(t: &ShadeAsyncTarget, health: &RadioHealth) {
    match &health.bt_powered {
        Ok(b) => {
            t.state.borrow_mut().bt_on = *b;
            set_active_class(&t.btn_bt, *b);
            t.btn_bt.set_tooltip_text(None);
        }
        Err(err_msg) => {
            t.btn_bt.set_tooltip_text(Some(err_msg.as_str()));
        }
    }
}

fn dispatch_shade_async(msg: ShadeAsyncMsg) {
    crate::post_to_gtk_main(move || {
        SHADE_ASYNC_TARGET.with(|cell| {
            let borrow = cell.borrow();
            let Some(t) = borrow.as_ref() else {
                return;
            };
            match msg {
                ShadeAsyncMsg::Sync {
                    seq,
                    wifi_gen_snap,
                    bt_gen_snap,
                    health,
                } => {
                    if t.sync_gen.get() == seq {
                        if t.wifi_gen.get() == wifi_gen_snap {
                            apply_wifi_health_to_shade(t, &health);
                        }
                        if t.bt_gen.get() == bt_gen_snap {
                            apply_bt_health_to_shade(t, &health);
                        }
                    }
                }
                ShadeAsyncMsg::PushSync { health } => {
                    apply_wifi_health_to_shade(t, &health);
                    apply_bt_health_to_shade(t, &health);
                }
                ShadeAsyncMsg::BrightnessReadback { pct } => {
                    t.syncing_br.set(true);
                    t.br_scale.set_value(f64::from(pct));
                    t.lbl_br_pct.set_text(&format!("{pct}%"));
                    t.syncing_br.set(false);
                }
                ShadeAsyncMsg::AudioSync { vol_opt, muted } => {
                    t.is_muted.set(muted);
                    set_active_class(&t.btn_mute, muted);
                    match vol_opt {
                        Some(v) => {
                            t.vol_scale.set_sensitive(true);
                            t.btn_mute.set_sensitive(true);
                            t.syncing_vol.set(true);
                            t.vol_scale.set_value(f64::from(v));
                            t.lbl_vol_pct
                                .set_text(&format_shade_volume_label(Some((v, muted))));
                            t.syncing_vol.set(false);
                        }
                        None => {
                            t.vol_scale.set_sensitive(false);
                            t.btn_mute.set_sensitive(false);
                            t.lbl_vol_pct.set_text(&format_shade_volume_label(None));
                        }
                    }
                }
                ShadeAsyncMsg::WifiToggle { seq, next, res } => {
                    if let Some(final_on) =
                        resolve_toggle_outcome(t.wifi_gen.get(), seq, next, res.is_ok())
                    {
                        if let Err(err_msg) = res {
                            t.state.borrow_mut().wifi_on = final_on;
                            set_active_class(&t.btn_wifi, final_on);
                            t.lbl_wifi.set_text(&format_wifi_tile_label(final_on, ""));
                            t.btn_wifi.set_tooltip_text(Some(err_msg.as_str()));
                        } else {
                            t.lbl_wifi.set_text(&format_wifi_tile_label(final_on, ""));
                            t.btn_wifi.set_tooltip_text(Some(if final_on {
                                "Wi-Fi açık • Bağlı değil"
                            } else {
                                "Wi-Fi kapalı"
                            }));
                        }
                    }
                }
                ShadeAsyncMsg::BtToggle { seq, next, res } => {
                    if let Some(final_on) =
                        resolve_toggle_outcome(t.bt_gen.get(), seq, next, res.is_ok())
                    {
                        if let Err(err_msg) = res {
                            t.state.borrow_mut().bt_on = final_on;
                            set_active_class(&t.btn_bt, final_on);
                            t.btn_bt.set_tooltip_text(Some(err_msg.as_str()));
                        } else {
                            t.btn_bt.set_tooltip_text(None);
                        }
                    }
                }
            }
        });
    });
}

fn make_qs_tile_with_label(
    icon_name: &str,
    label_text: &str,
) -> (gtk::Box, gtk::Button, gtk::Label) {
    let col = gtk::Box::new(gtk::Orientation::Vertical, 6);
    col.set_halign(gtk::Align::Center);

    let btn = gtk::Button::new();
    btn.style_context().add_class("qs-circle");
    btn.set_halign(gtk::Align::Center);
    btn.set_size_request(64, 64);

    let img = gtk::Image::from_icon_name(Some(icon_name), gtk::IconSize::LargeToolbar);
    img.set_pixel_size(24);
    btn.add(&img);

    let lbl = gtk::Label::new(Some(label_text));
    lbl.style_context().add_class("qs-label");
    lbl.set_halign(gtk::Align::Center);

    col.pack_start(&btn, false, false, 0);
    col.pack_start(&lbl, false, false, 0);
    (col, btn, lbl)
}

fn make_qs_tile(icon_name: &str, label_text: &str) -> (gtk::Box, gtk::Button) {
    let (col, btn, _lbl) = make_qs_tile_with_label(icon_name, label_text);
    (col, btn)
}

fn set_active_class(btn: &gtk::Button, active: bool) {
    if active {
        btn.style_context().add_class("qs-circle-active");
    } else {
        btn.style_context().remove_class("qs-circle-active");
    }
}

impl ShadeUi {
    fn cancel_anim(&self) {
        if let Some(id) = self.anim_src.borrow_mut().take() {
            id.remove();
        }
    }

    pub fn sync_state(&self, state: &Rc<RefCell<ShellState>>) {
        let has_bl = has_backlight_control();
        let br = if has_bl { get_brightness_percent() } else { 0 };
        let (bat_pct, charging) = read_battery();
        let (cached_wifi, cached_bt, night) = {
            let s = state.borrow();
            (s.wifi_on, s.bt_on, s.night_enabled)
        };

        set_active_class(&self.btn_wifi, cached_wifi);
        set_active_class(&self.btn_bt, cached_bt);
        set_active_class(&self.btn_night, night);

        let seq = self.sync_gen.get().wrapping_add(1);
        self.sync_gen.set(seq);
        let wifi_gen_snap = self.wifi_gen.get();
        let bt_gen_snap = self.bt_gen.get();
        request_radio_health_async(move |health| {
            dispatch_shade_async(ShadeAsyncMsg::Sync {
                seq,
                wifi_gen_snap,
                bt_gen_snap,
                health,
            });
        });
        std::thread::spawn(move || {
            let (_sink, vol_opt, muted) = read_audio_summary();
            dispatch_shade_async(ShadeAsyncMsg::AudioSync { vol_opt, muted });
        });

        let now = glib::DateTime::now_local();
        if let Ok(dt) = now {
            if let Ok(t) = dt.format("%H:%M") {
                self.lbl_hdr_time.set_text(&t);
            }
        }
        let bat_txt = if charging {
            format!("⚡ {bat_pct}%")
        } else {
            format!("{bat_pct}%")
        };
        self.lbl_hdr_bat.set_text(&bat_txt);

        self.syncing_br.set(true);
        self.br_scale.set_sensitive(has_bl);
        if has_bl {
            self.br_scale.set_value(f64::from(br));
        } else {
            self.br_scale.set_value(5.0);
        }
        self.lbl_br_pct
            .set_text(&format_shade_brightness_label(has_bl, br));
        self.syncing_br.set(false);
    }

    fn animate_to(&self, target_y: i32, hide_on_finish: bool, state: &Rc<RefCell<ShellState>>) {
        self.cancel_anim();
        let start_y = self.current_y.get();
        if start_y == target_y {
            if hide_on_finish {
                self.win.hide();
                state.borrow_mut().shade_visible = false;
            }
            return;
        }

        let start_time = Instant::now();
        let fixed = self.fixed.clone();
        let wrap = self.panel_wrap.clone();
        let cur_y = Rc::clone(&self.current_y);
        let win = self.win.clone();
        let st = Rc::clone(state);
        let anim_slot = Rc::clone(&self.anim_src);

        let id = glib::timeout_add_local(Duration::from_millis(16), move || {
            let elapsed = start_time.elapsed().as_secs_f64() * 1000.0;
            let t = (elapsed / ANIM_DURATION_MS).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            let y = (start_y as f64 + (target_y - start_y) as f64 * eased).round() as i32;
            cur_y.set(y);
            fixed.move_(&wrap, 0, y);

            if t >= 1.0 {
                *anim_slot.borrow_mut() = None;
                if hide_on_finish {
                    win.hide();
                    cur_y.set(SHADE_CLOSED_Y);
                    fixed.move_(&wrap, 0, SHADE_CLOSED_Y);
                    st.borrow_mut().shade_visible = false;
                }
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
        *self.anim_src.borrow_mut() = Some(id);
    }

    pub fn begin_drag(&self, state: &Rc<RefCell<ShellState>>) {
        if state.borrow().lock_visible {
            return;
        }
        self.cancel_anim();
        let was_open = state.borrow().shade_visible;
        self.sync_state(state);
        if was_open {
            let cur = self.current_y.get().clamp(SHADE_CLOSED_Y, SHADE_OPEN_Y);
            self.drag_start_y.set(f64::from(cur));
        } else {
            self.drag_start_y.set(f64::from(SHADE_CLOSED_Y));
            self.current_y.set(SHADE_CLOSED_Y);
            self.fixed.move_(&self.panel_wrap, 0, SHADE_CLOSED_Y);
            state.borrow_mut().shade_visible = true;
            self.win.show_all();
        }
    }

    pub fn update_drag(&self, dy: f64, state: &Rc<RefCell<ShellState>>) {
        if state.borrow().lock_visible {
            self.abort(state);
            return;
        }
        let origin = self.drag_start_y.get();
        let y = (origin + dy)
            .clamp(f64::from(SHADE_CLOSED_Y), f64::from(SHADE_OPEN_Y))
            .round() as i32;
        self.current_y.set(y);
        self.fixed.move_(&self.panel_wrap, 0, y);
    }

    pub fn end_drag(&self, dx: f64, dy: f64, state: &Rc<RefCell<ShellState>>) {
        if state.borrow().lock_visible {
            self.abort(state);
            return;
        }
        let started_open = self.drag_start_y.get() > -200.0;
        if dy.abs() < 8.0 && dx.abs() < 8.0 {
            self.animate_to(SHADE_OPEN_Y, false, state);
        } else if started_open {
            if dy < -45.0 {
                self.animate_to(SHADE_CLOSED_Y, true, state);
            } else {
                self.animate_to(SHADE_OPEN_Y, false, state);
            }
        } else if dy >= 90.0 {
            self.animate_to(SHADE_OPEN_Y, false, state);
        } else {
            self.animate_to(SHADE_CLOSED_Y, true, state);
        }
    }

    pub fn abort(&self, state: &Rc<RefCell<ShellState>>) {
        self.cancel_anim();
        self.drag_start_y.set(f64::from(SHADE_CLOSED_Y));
        self.current_y.set(SHADE_CLOSED_Y);
        self.fixed.move_(&self.panel_wrap, 0, SHADE_CLOSED_Y);
        self.win.hide();
        state.borrow_mut().shade_visible = false;
    }

    pub fn close(&self, state: &Rc<RefCell<ShellState>>) {
        self.abort(state);
    }

    /// Deterministically opens the Quick Settings shade for headless Wayland UI smoke tests.
    pub fn open_for_smoke(&self, state: &Rc<RefCell<ShellState>>) {
        self.cancel_anim();
        self.sync_state(state);
        self.current_y.set(SHADE_OPEN_Y);
        self.drag_start_y.set(f64::from(SHADE_OPEN_Y));
        self.fixed.move_(&self.panel_wrap, 0, SHADE_OPEN_Y);
        state.borrow_mut().shade_visible = true;
        self.win.show_all();
    }
}

/// Pure env-gate predicate for `PARDUS_PURE_OPEN_SHADE`: only `"1"` enables smoke mode.
pub fn should_open_shade_for_smoke(val: Option<&str>) -> bool {
    matches!(val, Some("1"))
}

pub fn format_shade_brightness_label(has_bl: bool, pct: u8) -> String {
    if has_bl {
        format!("{pct}%")
    } else {
        "Kullanılamıyor".to_string()
    }
}

pub fn format_shade_volume_label(vol_opt: Option<(u8, bool)>) -> String {
    match vol_opt {
        Some((_, true)) => "Sessiz".to_string(),
        Some((v, false)) => format!("{v}%"),
        None => "Kullanılamıyor".to_string(),
    }
}

pub fn resolve_toggle_outcome(current_gen: u64, seq: u64, next: bool, ok: bool) -> Option<bool> {
    if current_gen != seq {
        None
    } else if ok {
        Some(next)
    } else {
        Some(!next)
    }
}

pub fn build_shade(
    night_win: &gtk::Window,
    home_win: &gtk::Window,
    lock_cb: Rc<dyn Fn()>,
    state: &Rc<RefCell<ShellState>>,
) -> ShadeUi {
    let win = make_rgba_window();
    init_layer(
        &win,
        Layer::Overlay,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        -1,
        KeyboardMode::None,
        "pardus-pure-shade",
    );
    // Keep top status bar (28px) uncovered so top_eb retains its active Wayland touch grab during swipe-down
    win.set_layer_shell_margin(Edge::Top, 28);

    let scrim = gtk::EventBox::new();
    scrim.style_context().add_class("shade-scrim");
    scrim.set_hexpand(true);
    scrim.set_vexpand(true);

    let fixed = gtk::Fixed::new();
    fixed.set_hexpand(true);
    fixed.set_vexpand(true);

    let (logical_w, _) = logical_display_size();

    let panel_wrap = gtk::Box::new(gtk::Orientation::Vertical, 0);
    panel_wrap.set_size_request(logical_w, -1);

    let panel_box = gtk::Box::new(gtk::Orientation::Vertical, 16);
    panel_box.style_context().add_class("shade-panel");

    let current_y = Rc::new(Cell::new(SHADE_CLOSED_Y));
    let drag_start_y = Rc::new(Cell::new(f64::from(SHADE_CLOSED_Y)));
    let anim_src: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    // Material You Shade Header (clock + date on left, battery pill on right)
    let hdr_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let lbl_hdr_time = gtk::Label::new(Some("22:35"));
    lbl_hdr_time.style_context().add_class("shade-hdr-time");
    let lbl_hdr_date = gtk::Label::new(Some("Hızlı Ayarlar"));
    lbl_hdr_date.style_context().add_class("shade-hdr-date");
    let lbl_hdr_bat = gtk::Label::new(Some("100%"));
    lbl_hdr_bat.style_context().add_class("shade-bat-pill");
    hdr_row.pack_start(&lbl_hdr_time, false, false, 0);
    hdr_row.pack_start(&lbl_hdr_date, false, false, 6);
    hdr_row.pack_end(&lbl_hdr_bat, false, false, 0);

    // Thick #F5A623 capsule brightness slider (48px touch zone, 36px capsule track)
    let br_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let br_ic = gtk::Image::from_icon_name(
        Some("display-brightness-symbolic"),
        gtk::IconSize::LargeToolbar,
    );
    br_ic.set_pixel_size(22);
    let br_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 5.0, 100.0, 1.0);
    br_scale.style_context().add_class("brightness-scale");
    br_scale.set_draw_value(false);
    br_scale.set_hexpand(true);
    let lbl_br_pct = gtk::Label::new(Some("65%"));
    lbl_br_pct.style_context().add_class("qs-label");
    lbl_br_pct.set_width_chars(4);

    let syncing_br = Rc::new(Cell::new(false));
    let last_write = Rc::new(RefCell::new(Instant::now() - Duration::from_millis(120)));

    {
        let syncing = Rc::clone(&syncing_br);
        let lw = Rc::clone(&last_write);
        let pct_lbl = lbl_br_pct.clone();
        br_scale.connect_value_changed(move |s| {
            let v = s.value().round() as u8;
            pct_lbl.set_text(&format!("{v}%"));
            if syncing.get() || !has_backlight_control() {
                return;
            }
            let now = Instant::now();
            if now.duration_since(*lw.borrow()) >= Duration::from_millis(80) {
                *lw.borrow_mut() = now;
                std::thread::spawn(move || {
                    let actual = set_brightness_percent_verified(v);
                    dispatch_shade_async(ShadeAsyncMsg::BrightnessReadback { pct: actual });
                });
            }
        });
    }
    {
        let lw = Rc::clone(&last_write);
        br_scale.connect_button_release_event(move |s, _| {
            if has_backlight_control() {
                *lw.borrow_mut() = Instant::now();
                let v = s.value().round() as u8;
                std::thread::spawn(move || {
                    let actual = set_brightness_percent_verified(v);
                    dispatch_shade_async(ShadeAsyncMsg::BrightnessReadback { pct: actual });
                });
            }
            glib::Propagation::Proceed
        });
    }

    br_row.pack_start(&br_ic, false, false, 0);
    br_row.pack_start(&br_scale, true, true, 0);
    br_row.pack_end(&lbl_br_pct, false, false, 0);

    // Volume slider + Mute button (shared PulseAudio 14.2-compatible adapter)
    let vol_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let btn_mute = gtk::Button::new();
    btn_mute.style_context().add_class("qs-circle");
    btn_mute.set_size_request(48, 48);
    let vol_ic = gtk::Image::from_icon_name(
        Some("audio-volume-high-symbolic"),
        gtk::IconSize::LargeToolbar,
    );
    vol_ic.set_pixel_size(20);
    btn_mute.add(&vol_ic);

    let vol_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    vol_scale.style_context().add_class("brightness-scale");
    vol_scale.set_draw_value(false);
    vol_scale.set_hexpand(true);
    let lbl_vol_pct = gtk::Label::new(Some("..."));
    lbl_vol_pct.style_context().add_class("qs-label");
    lbl_vol_pct.set_width_chars(5);

    let syncing_vol = Rc::new(Cell::new(false));
    let is_muted = Rc::new(Cell::new(false));
    let last_vol_write = Rc::new(RefCell::new(Instant::now() - Duration::from_millis(120)));

    {
        let syncing = Rc::clone(&syncing_vol);
        let lw = Rc::clone(&last_vol_write);
        let pct_lbl = lbl_vol_pct.clone();
        vol_scale.connect_value_changed(move |s| {
            let v = s.value().round() as u8;
            pct_lbl.set_text(&format!("{v}%"));
            if syncing.get() {
                return;
            }
            let now = Instant::now();
            if now.duration_since(*lw.borrow()) >= Duration::from_millis(80) {
                *lw.borrow_mut() = now;
                std::thread::spawn(move || {
                    if let Ok(actual) = set_audio_volume_percent(v) {
                        let (_, _, muted) = read_audio_summary();
                        dispatch_shade_async(ShadeAsyncMsg::AudioSync {
                            vol_opt: Some(actual),
                            muted,
                        });
                    }
                });
            }
        });
    }
    {
        let lw = Rc::clone(&last_vol_write);
        vol_scale.connect_button_release_event(move |s, _| {
            *lw.borrow_mut() = Instant::now();
            let v = s.value().round() as u8;
            std::thread::spawn(move || {
                if let Ok(actual) = set_audio_volume_percent(v) {
                    let (_, _, muted) = read_audio_summary();
                    dispatch_shade_async(ShadeAsyncMsg::AudioSync {
                        vol_opt: Some(actual),
                        muted,
                    });
                }
            });
            glib::Propagation::Proceed
        });
    }
    {
        let muted_c = Rc::clone(&is_muted);
        btn_mute.connect_clicked(move |_| {
            let next_mute = !muted_c.get();
            std::thread::spawn(move || {
                let _ = set_audio_mute(next_mute);
                let (_, vol_opt, actual_mute) = read_audio_summary();
                dispatch_shade_async(ShadeAsyncMsg::AudioSync {
                    vol_opt,
                    muted: actual_mute,
                });
            });
        });
    }

    vol_row.pack_start(&btn_mute, false, false, 0);
    vol_row.pack_start(&vol_scale, true, true, 0);
    vol_row.pack_end(&lbl_vol_pct, false, false, 0);

    // Spacious 3x2 Circular Quick Settings Grid (symbolic icons ONLY here + top_win)
    let q_row1 = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    q_row1.set_homogeneous(true);
    let q_row2 = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    q_row2.set_homogeneous(true);

    let sync_gen = Rc::new(Cell::new(0u64));
    let wifi_gen = Rc::new(Cell::new(0u64));
    let bt_gen = Rc::new(Cell::new(0u64));

    let (wifi_col, btn_wifi, lbl_wifi) =
        make_qs_tile_with_label("network-wireless-symbolic", "Wi-Fi");
    {
        let st = Rc::clone(state);
        let wg = Rc::clone(&wifi_gen);
        btn_wifi.connect_clicked(move |b| {
            let next = {
                let mut s = st.borrow_mut();
                s.wifi_on = !s.wifi_on;
                s.wifi_on
            };
            set_active_class(b, next);
            let seq = wg.get().wrapping_add(1);
            wg.set(seq);
            toggle_wifi_async(next, move |res| {
                dispatch_shade_async(ShadeAsyncMsg::WifiToggle { seq, next, res });
            });
        });
    }

    let (bt_col, btn_bt) = make_qs_tile("bluetooth-active-symbolic", "Bluetooth");
    {
        let st = Rc::clone(state);
        let bg = Rc::clone(&bt_gen);
        btn_bt.connect_clicked(move |b| {
            let next = {
                let mut s = st.borrow_mut();
                s.bt_on = !s.bt_on;
                s.bt_on
            };
            set_active_class(b, next);
            let seq = bg.get().wrapping_add(1);
            bg.set(seq);
            toggle_bluetooth_async(next, move |res| {
                dispatch_shade_async(ShadeAsyncMsg::BtToggle { seq, next, res });
            });
        });
    }

    SHADE_ASYNC_TARGET.with(|cell| {
        *cell.borrow_mut() = Some(ShadeAsyncTarget {
            sync_gen: Rc::clone(&sync_gen),
            wifi_gen: Rc::clone(&wifi_gen),
            bt_gen: Rc::clone(&bt_gen),
            btn_wifi: btn_wifi.clone(),
            lbl_wifi: lbl_wifi.clone(),
            btn_bt: btn_bt.clone(),
            br_scale: br_scale.clone(),
            lbl_br_pct: lbl_br_pct.clone(),
            syncing_br: Rc::clone(&syncing_br),
            vol_scale: vol_scale.clone(),
            btn_mute: btn_mute.clone(),
            lbl_vol_pct: lbl_vol_pct.clone(),
            syncing_vol: Rc::clone(&syncing_vol),
            is_muted: Rc::clone(&is_muted),
            state: Rc::clone(state),
        });
    });
    subscribe_radio_health_changes(|health| {
        dispatch_shade_async(ShadeAsyncMsg::PushSync { health });
    });

    let (night_col, btn_night) = make_qs_tile("night-light-symbolic", "Gece Işığı");
    {
        let st = Rc::clone(state);
        let nw = night_win.clone();
        btn_night.connect_clicked(move |b| {
            let next = {
                let mut s = st.borrow_mut();
                s.night_enabled = !s.night_enabled;
                s.night_enabled
            };
            if next {
                nw.show_all();
            } else {
                nw.hide();
            }
            set_active_class(b, next);
        });
    }

    let (settings_col, btn_settings) = make_qs_tile("emblem-system-symbolic", "Ayarlar");
    {
        let sw = win.clone();
        let hw = home_win.clone();
        let fx = fixed.clone();
        let pw = panel_wrap.clone();
        let cy = Rc::clone(&current_y);
        let dsy = Rc::clone(&drag_start_y);
        let anim = Rc::clone(&anim_src);
        let st = Rc::clone(state);
        btn_settings.connect_clicked(move |_| {
            hw.set_layer(Layer::Bottom);
            if let Some(id) = anim.borrow_mut().take() {
                id.remove();
            }
            cy.set(SHADE_CLOSED_Y);
            dsy.set(f64::from(SHADE_CLOSED_Y));
            fx.move_(&pw, 0, SHADE_CLOSED_Y);
            sw.hide();
            st.borrow_mut().shade_visible = false;
            DOCK_APPS[3].launch();
        });
    }

    let (shot_col, btn_shot) = make_qs_tile("applets-screenshooter-symbolic", "Ekran Görüntüsü");
    {
        let sw = win.clone();
        let fx = fixed.clone();
        let pw = panel_wrap.clone();
        let current_y_shot = Rc::clone(&current_y);
        let dsy = Rc::clone(&drag_start_y);
        let anim = Rc::clone(&anim_src);
        let st = Rc::clone(state);
        btn_shot.connect_clicked(move |_| {
            if let Some(id) = anim.borrow_mut().take() {
                id.remove();
            }
            current_y_shot.set(SHADE_CLOSED_Y);
            dsy.set(f64::from(SHADE_CLOSED_Y));
            fx.move_(&pw, 0, SHADE_CLOSED_Y);
            sw.hide();
            st.borrow_mut().shade_visible = false;
            glib::timeout_add_local_once(Duration::from_millis(250), move || {
                take_screenshot();
            });
        });
    }

    let (lock_col, btn_lock) = make_qs_tile("system-lock-screen-symbolic", "Kilitle");
    {
        let cb = Rc::clone(&lock_cb);
        btn_lock.connect_clicked(move |_| cb());
    }

    q_row1.pack_start(&wifi_col, true, true, 0);
    q_row1.pack_start(&bt_col, true, true, 0);
    q_row1.pack_start(&night_col, true, true, 0);

    q_row2.pack_start(&shot_col, true, true, 0);
    q_row2.pack_start(&settings_col, true, true, 0);
    q_row2.pack_start(&lock_col, true, true, 0);

    // Clean "Bildirim yok" Material card
    let notif_card = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    notif_card.style_context().add_class("shade-notif-card");
    let notif_lbl = gtk::Label::new(Some("Bildirim yok"));
    notif_lbl.style_context().add_class("shade-notif-text");
    notif_lbl.set_halign(gtk::Align::Center);
    notif_lbl.set_hexpand(true);
    notif_card.pack_start(&notif_lbl, true, true, 0);

    // Drag handle at bottom of shade panel
    let handle = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    handle.style_context().add_class("drawer-handle");
    handle.set_halign(gtk::Align::Center);
    handle.set_size_request(44, 4);

    panel_box.pack_start(&hdr_row, false, false, 0);
    panel_box.pack_start(&br_row, false, false, 0);
    panel_box.pack_start(&vol_row, false, false, 0);
    panel_box.pack_start(&q_row1, false, false, 0);
    panel_box.pack_start(&q_row2, false, false, 0);
    panel_box.pack_start(&notif_card, false, false, 2);
    panel_box.pack_start(&handle, false, false, 2);

    panel_wrap.pack_start(&panel_box, false, false, 0);
    fixed.put(&panel_wrap, 0, SHADE_CLOSED_Y);
    scrim.add(&fixed);
    win.add(&scrim);

    // Swipe-up or tap scrim outside panel closes shade cleanly
    let shade_drag = gtk::GestureDrag::new(&scrim);
    shade_drag.set_propagation_phase(gtk::PropagationPhase::Bubble);
    {
        let fx = fixed.clone();
        let pw = panel_wrap.clone();
        let cy = Rc::clone(&current_y);
        shade_drag.connect_drag_update(move |_, dx, dy| {
            if dy < -10.0 && (-dy) > dx.abs() {
                let y = (SHADE_OPEN_Y as f64 + dy).clamp(SHADE_CLOSED_Y as f64, SHADE_OPEN_Y as f64)
                    as i32;
                cy.set(y);
                fx.move_(&pw, 0, y);
            }
        });
    }
    {
        let fx = fixed.clone();
        let pw = panel_wrap.clone();
        let pb = panel_box.clone();
        let w = win.clone();
        let cy = Rc::clone(&current_y);
        let dsy = Rc::clone(&drag_start_y);
        let st = Rc::clone(state);
        let anim = Rc::clone(&anim_src);
        shade_drag.connect_drag_end(move |g, dx, dy| {
            let tap_outside = if let Some((_sx, sy)) = g.start_point() {
                let alloc = pb.allocation();
                let top_edge = cy.get();
                let bottom_edge = top_edge + alloc.height();
                dx.abs() < 12.0
                    && dy.abs() < 12.0
                    && (sy < top_edge as f64 || sy > bottom_edge as f64)
            } else {
                false
            };

            if dy < -45.0 || tap_outside {
                if let Some(id) = anim.borrow_mut().take() {
                    id.remove();
                }
                cy.set(SHADE_CLOSED_Y);
                dsy.set(f64::from(SHADE_CLOSED_Y));
                fx.move_(&pw, 0, SHADE_CLOSED_Y);
                w.hide();
                st.borrow_mut().shade_visible = false;
            } else {
                cy.set(SHADE_OPEN_Y);
                fx.move_(&pw, 0, SHADE_OPEN_Y);
            }
        });
    }
    {
        let fx = fixed.clone();
        let pw = panel_wrap.clone();
        let w = win.clone();
        let cy = Rc::clone(&current_y);
        let dsy = Rc::clone(&drag_start_y);
        let st = Rc::clone(state);
        let anim = Rc::clone(&anim_src);
        shade_drag.connect_cancel(move |_, _| {
            if let Some(id) = anim.borrow_mut().take() {
                id.remove();
            }
            cy.set(SHADE_CLOSED_Y);
            dsy.set(f64::from(SHADE_CLOSED_Y));
            fx.move_(&pw, 0, SHADE_CLOSED_Y);
            w.hide();
            st.borrow_mut().shade_visible = false;
        });
    }
    unsafe {
        win.set_data("shade-drag-gesture", shade_drag);
    }

    let ui = ShadeUi {
        win,
        fixed,
        panel_wrap,
        current_y,
        drag_start_y,
        anim_src,
        lbl_hdr_time,
        lbl_hdr_bat,
        btn_wifi,
        btn_bt,
        btn_night,
        br_scale,
        lbl_br_pct,
        syncing_br,
        sync_gen,
        wifi_gen,
        bt_gen,
    };
    ui.sync_state(state);
    ui
}

#[cfg(test)]
mod tests {
    use super::{
        format_shade_brightness_label, format_shade_volume_label, resolve_toggle_outcome,
        should_open_shade_for_smoke,
    };

    #[test]
    fn open_shade_for_smoke_only_enables_on_exact_1() {
        assert!(should_open_shade_for_smoke(Some("1")));
        assert!(!should_open_shade_for_smoke(Some("0")));
        assert!(!should_open_shade_for_smoke(Some("")));
        assert!(!should_open_shade_for_smoke(Some("true")));
        assert!(!should_open_shade_for_smoke(None));
    }

    #[test]
    fn shade_brightness_label_handles_available_and_unavailable() {
        assert_eq!(format_shade_brightness_label(true, 75), "75%");
        assert_eq!(format_shade_brightness_label(false, 75), "Kullanılamıyor");
    }

    #[test]
    fn shade_volume_label_handles_active_muted_and_unavailable() {
        assert_eq!(format_shade_volume_label(Some((40, false))), "40%");
        assert_eq!(format_shade_volume_label(Some((40, true))), "Sessiz");
        assert_eq!(format_shade_volume_label(None), "Kullanılamıyor");
    }

    #[test]
    fn toggle_outcome_handles_ok_err_rollback_and_stale_seq() {
        assert_eq!(resolve_toggle_outcome(3, 3, true, true), Some(true));
        assert_eq!(resolve_toggle_outcome(3, 3, false, true), Some(false));
        assert_eq!(resolve_toggle_outcome(3, 3, true, false), Some(false));
        assert_eq!(resolve_toggle_outcome(3, 3, false, false), Some(true));
        assert_eq!(resolve_toggle_outcome(4, 3, true, true), None);
        assert_eq!(resolve_toggle_outcome(4, 3, true, false), None);
    }
}
