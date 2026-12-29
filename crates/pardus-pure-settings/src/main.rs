//! Pardus Pure Ayarlar — Native Rust + GTK4 touch-first mobile Settings app.
//! Bottom tab navigation (Ağ, Ekran, Ses, Sistem) designed for thumb reach.

use gtk4::gdk;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, CssProvider, Entry,
    InputPurpose, Label, Orientation, Scale, ScrolledWindow, Stack, StackTransitionType, Switch,
    Window,
};
use pardus_pure_core::system::{
    collect_status, get_brightness_percent, has_saved_wifi_profile, read_local_clock_status,
    request_radio_health_async, set_audio_mute, set_audio_volume_percent, set_brightness_percent,
    shutdown_system_bus, subscribe_radio_health_changes, toggle_bluetooth_async, toggle_wifi_async,
    RadioHealth,
};
use pardus_pure_core::theme::{APP_GTK4_CSS, RICING_GTK4_CSS};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

struct SettingsNetUi {
    wifi_sub: Label,
    wifi_sw: Switch,
    bt_sub: Label,
    bt_sw: Switch,
    backend_val: Label,
    updated_val: Label,
    suppress_signals: Rc<Cell<bool>>,
    net_gen: Cell<u64>,
    wifi_gen: Cell<u64>,
    bt_gen: Cell<u64>,
}

thread_local! {
    static SETTINGS_NET_TARGET: RefCell<Option<Rc<SettingsNetUi>>> = const { RefCell::new(None) };
}

fn post_to_gtk_main<F: FnOnce() + Send + 'static>(f: F) {
    let mut opt = Some(f);
    gtk4::glib::idle_add(move || {
        if let Some(cb) = opt.take() {
            cb();
        }
        gtk4::glib::ControlFlow::Break
    });
}

fn format_wifi_subtitle(health: &RadioHealth) -> String {
    match &health.wifi_enabled {
        Ok(true) => match health.wifi_ssid.as_deref() {
            Ok(ssid) if !ssid.is_empty() => format!("Açık • Bağlı: {ssid}"),
            _ => "Açık • Bağlı değil".to_string(),
        },
        Ok(false) => "Kapalı".to_string(),
        Err(e) => format!(
            "Durum alınamadı: {}",
            health.last_error_user_message.as_deref().unwrap_or(e)
        ),
    }
}

fn format_bt_subtitle(health: &RadioHealth) -> String {
    match &health.bt_powered {
        Ok(true) => "Açık (BCM4359)".to_string(),
        Ok(false) => "Kapalı".to_string(),
        Err(e) => format!(
            "Durum alınamadı: {}",
            health.last_error_user_message.as_deref().unwrap_or(e)
        ),
    }
}

fn format_backend_status(health: &RadioHealth) -> String {
    if let Some(msg) = health.last_error_user_message.as_deref() {
        format!("Kısıtlı / Hata: {msg}")
    } else if health.wifi_enabled.is_ok() || health.bt_powered.is_ok() {
        #[cfg(feature = "zbus-backend")]
        {
            "Bağlı (D-Bus / zbus)".to_string()
        }
        #[cfg(not(feature = "zbus-backend"))]
        {
            "Bağlı (Yerel / nmcli-bt)".to_string()
        }
    } else {
        "Bilinmiyor".to_string()
    }
}

fn apply_radio_health_to_ui(ui: &SettingsNetUi, health: &RadioHealth) {
    ui.suppress_signals.set(true);
    if let Ok(w) = health.wifi_enabled {
        ui.wifi_sw.set_active(w);
    }
    if let Ok(b) = health.bt_powered {
        ui.bt_sw.set_active(b);
    }
    ui.suppress_signals.set(false);
    ui.wifi_sub.set_text(&format_wifi_subtitle(health));
    ui.bt_sub.set_text(&format_bt_subtitle(health));
    ui.backend_val.set_text(&format_backend_status(health));
    let clock = read_local_clock_status();
    ui.updated_val.set_text(&format!(
        "Son güncelleme: {:02}:{:02}",
        clock.hour, clock.minute
    ));
}

fn trigger_net_refresh(ui: &Rc<SettingsNetUi>) {
    let gen = ui.net_gen.get().wrapping_add(1);
    ui.net_gen.set(gen);
    ui.backend_val.set_text("Yenileniyor...");
    request_radio_health_async(Box::new(move |health| {
        post_to_gtk_main(move || {
            SETTINGS_NET_TARGET.with(|cell| {
                if let Some(target) = cell.borrow().as_ref() {
                    if target.net_gen.get() == gen {
                        apply_radio_health_to_ui(target, &health);
                    }
                }
            });
        });
    }));
}

fn make_async_toggle_card(
    title: &str,
    initial_sub: &str,
    use_ricing: bool,
    suppress_signals: Rc<Cell<bool>>,
    on_toggle: impl Fn(bool) + 'static,
) -> (GtkBox, Label, Switch) {
    let card = GtkBox::new(Orientation::Horizontal, 12);
    card.add_css_class("pure-card");
    if use_ricing {
        card.add_css_class("ricing-card");
    }

    let col = GtkBox::new(Orientation::Vertical, 3);
    col.set_hexpand(true);
    let lbl_t = Label::new(Some(title));
    lbl_t.set_xalign(0.0);
    lbl_t.add_css_class("pure-card-title");
    let lbl_s = Label::new(Some(initial_sub));
    lbl_s.set_xalign(0.0);
    lbl_s.add_css_class("pure-card-sub");
    lbl_s.set_wrap(true);
    col.append(&lbl_t);
    col.append(&lbl_s);

    let sw = Switch::new();
    sw.set_valign(Align::Center);
    sw.set_size_request(48, 32);
    sw.connect_state_set(move |_, state| {
        if !suppress_signals.get() {
            on_toggle(state);
        }
        gtk4::glib::Propagation::Proceed
    });

    card.append(&col);
    card.append(&sw);
    (card, lbl_s, sw)
}

fn make_toggle_card(
    title: &str,
    subtitle: &str,
    active: bool,
    use_ricing: bool,
    status_class: Option<&str>,
    on_toggle: impl Fn(bool) + 'static,
) -> GtkBox {
    let card = GtkBox::new(Orientation::Horizontal, 12);
    card.add_css_class("pure-card");
    if use_ricing {
        card.add_css_class("ricing-card");
    }

    let col = GtkBox::new(Orientation::Vertical, 3);
    col.set_hexpand(true);
    let lbl_t = Label::new(Some(title));
    lbl_t.set_xalign(0.0);
    lbl_t.add_css_class("pure-card-title");
    let lbl_s = Label::new(Some(subtitle));
    lbl_s.set_xalign(0.0);
    lbl_s.add_css_class("pure-card-sub");
    if use_ricing {
        if let Some(cls) = status_class {
            lbl_s.add_css_class(cls);
        }
    }
    col.append(&lbl_t);
    col.append(&lbl_s);

    let sw = Switch::new();
    sw.set_active(active);
    sw.set_valign(Align::Center);
    sw.connect_state_set(move |_, state| {
        on_toggle(state);
        gtk4::glib::Propagation::Proceed
    });

    card.append(&col);
    card.append(&sw);
    card
}

fn make_info_card(
    title: &str,
    value: &str,
    use_ricing: bool,
    status_class: Option<&str>,
) -> GtkBox {
    let card = GtkBox::new(Orientation::Vertical, 4);
    card.add_css_class("pure-card");
    if use_ricing {
        card.add_css_class("ricing-card");
    }
    let lbl_t = Label::new(Some(title));
    lbl_t.set_xalign(0.0);
    lbl_t.add_css_class("pure-card-sub");
    let lbl_v = Label::new(Some(value));
    lbl_v.set_xalign(0.0);
    lbl_v.add_css_class("pure-card-title");
    if use_ricing {
        if let Some(cls) = status_class {
            lbl_v.add_css_class(cls);
        }
    }
    lbl_v.set_wrap(true);
    card.append(&lbl_t);
    card.append(&lbl_v);
    card
}

fn spawn_wifi_connect(
    ssid: String,
    password: Option<String>,
    security_label: String,
    save_profile: bool,
    status_lbl: Label,
    net_ui: Rc<SettingsNetUi>,
) {
    status_lbl.set_text(&format!("{ssid} bağlanılıyor..."));
    let (ctx, crx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res = pardus_pure_core::system::connect_wifi_network_with_options(
            &ssid,
            password.as_deref(),
            &security_label,
            save_profile,
        );
        drop(password);
        let _ = ctx.send(res);
    });
    gtk4::glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
        match crx.try_recv() {
            Ok(Ok(())) => {
                status_lbl.set_text("Bağlandı");
                trigger_net_refresh(&net_ui);
                gtk4::glib::ControlFlow::Break
            }
            Ok(Err(err)) => {
                status_lbl.set_text(&format!("Bağlanılamadı: {err}"));
                gtk4::glib::ControlFlow::Break
            }
            Err(_) => gtk4::glib::ControlFlow::Continue,
        }
    });
}

struct ScanInFlightGuard(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl Drop for ScanInFlightGuard {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::Release);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScanPollAction {
    ApplyResult,
    IgnoreStale,
    KeepWaiting,
    TimedOut,
    Disconnected,
}

fn resolve_scan_poll_action(
    is_ok: bool,
    is_empty: bool,
    current_gen: u64,
    seq: u64,
    ticks: u32,
    max_ticks: u32,
) -> ScanPollAction {
    if is_ok {
        if current_gen == seq {
            ScanPollAction::ApplyResult
        } else {
            ScanPollAction::IgnoreStale
        }
    } else if is_empty {
        if ticks >= max_ticks {
            ScanPollAction::TimedOut
        } else {
            ScanPollAction::KeepWaiting
        }
    } else {
        ScanPollAction::Disconnected
    }
}

const BRIGHTNESS_SLIDER_RANGE: (f64, f64, f64) = (5.0, 100.0, 5.0);

fn format_brightness_card_title(has_backlight: bool) -> &'static str {
    if has_backlight {
        "Ekran Parlaklığı"
    } else {
        "Ekran Parlaklığı (Donanım arka ışık yok)"
    }
}

fn brightness_slider_to_percent(value: f64) -> u8 {
    value as u8
}

fn should_throttle_volume_change(elapsed: Duration) -> bool {
    elapsed < Duration::from_millis(80)
}

fn volume_slider_to_percent(value: f64) -> u8 {
    value.round() as u8
}

fn format_volume_apply_status(res: Result<u8, &str>) -> String {
    match res {
        Ok(actual) => format!("Ses: %{actual} (Doğrulandı)"),
        Err(err) => format!("Ses ayarlanamadı: {err}"),
    }
}

fn format_wifi_dialog_heading(ssid: &str, security_label: &str) -> String {
    format!("{ssid} ({security_label})")
}

fn validate_wifi_password_input(pw: &str) -> Result<(), &'static str> {
    if pw.is_empty() {
        Err("Parola boş olamaz")
    } else {
        Ok(())
    }
}

fn prompt_wifi_password_and_connect(
    app: &Application,
    ssid: String,
    security_label: String,
    use_ricing: bool,
    status_lbl: Label,
    net_ui: Rc<SettingsNetUi>,
) {
    let dlg = Window::builder()
        .application(app)
        .title(format!("{ssid} — Parola"))
        .default_width(320)
        .modal(true)
        .build();
    let box_v = GtkBox::new(Orientation::Vertical, 10);
    box_v.set_margin_top(14);
    box_v.set_margin_bottom(14);
    box_v.set_margin_start(14);
    box_v.set_margin_end(14);
    if use_ricing {
        box_v.add_css_class("ricing-surface");
    }

    let title = Label::new(Some(&format_wifi_dialog_heading(&ssid, &security_label)));
    title.set_xalign(0.0);
    title.add_css_class("pure-card-title");

    let pw_entry = Entry::new();
    pw_entry.set_visibility(false);
    pw_entry.set_input_purpose(InputPurpose::Password);
    pw_entry.set_placeholder_text(Some("Wi-Fi parolası"));
    pw_entry.set_size_request(-1, 48);

    let save_chk = CheckButton::with_label("Bu ağı kaydet (otomatik bağlan)");
    save_chk.set_active(true);

    let btn_row = GtkBox::new(Orientation::Horizontal, 8);
    btn_row.set_homogeneous(true);
    let cancel_btn = Button::with_label("İptal");
    cancel_btn.set_size_request(-1, 48);
    let connect_btn = Button::with_label("Bağlan");
    connect_btn.set_size_request(-1, 48);
    if use_ricing {
        cancel_btn.add_css_class("ricing-button");
        connect_btn.add_css_class("ricing-accent");
    }

    {
        let d = dlg.clone();
        let e = pw_entry.clone();
        cancel_btn.connect_clicked(move |_| {
            e.set_text("");
            d.close();
        });
    }
    {
        let d = dlg.clone();
        let e = pw_entry.clone();
        let sc = save_chk.clone();
        let st = status_lbl.clone();
        let nui = Rc::clone(&net_ui);
        let ssid_c = ssid.clone();
        let sec_c = security_label.clone();
        connect_btn.connect_clicked(move |_| {
            let pw = e.text().to_string();
            e.set_text("");
            if let Err(msg) = validate_wifi_password_input(&pw) {
                st.set_text(msg);
                return;
            }
            let save = sc.is_active();
            d.close();
            spawn_wifi_connect(
                ssid_c.clone(),
                Some(pw),
                sec_c.clone(),
                save,
                st.clone(),
                Rc::clone(&nui),
            );
        });
    }

    btn_row.append(&cancel_btn);
    btn_row.append(&connect_btn);
    box_v.append(&title);
    box_v.append(&pw_entry);
    box_v.append(&save_chk);
    box_v.append(&btn_row);
    dlg.set_child(Some(&box_v));
    dlg.present();
}

fn build_ui(app: &Application) {
    let provider = CssProvider::new();
    let use_ricing = !std::env::var("PARDUS_PURE_THEME")
        .map(|v| v.eq_ignore_ascii_case("classic"))
        .unwrap_or(false);
    if use_ricing {
        provider.load_from_data(&format!("{APP_GTK4_CSS}\n{RICING_GTK4_CSS}"));
    } else {
        provider.load_from_data(APP_GTK4_CSS);
    }
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let status = collect_status();
    let root = GtkBox::new(Orientation::Vertical, 0);
    if use_ricing {
        root.add_css_class("ricing-surface");
    }

    // Header
    let hdr = GtkBox::new(Orientation::Horizontal, 8);
    hdr.add_css_class("pure-header");
    if use_ricing {
        hdr.add_css_class("ricing-panel");
    }
    let title = Label::new(Some("Ayarlar"));
    title.add_css_class("pure-title");
    title.set_xalign(0.0);
    hdr.append(&title);
    root.append(&hdr);

    // Pages stack
    let stack = Stack::new();
    stack.set_transition_type(StackTransitionType::SlideLeftRight);
    stack.set_vexpand(true);

    // Page 1: Ağ (Network)
    let net_page = GtkBox::new(Orientation::Vertical, 12);
    net_page.set_margin_top(14);
    net_page.set_margin_bottom(14);
    net_page.set_margin_start(14);
    net_page.set_margin_end(14);

    let suppress_signals = Rc::new(Cell::new(false));
    let (wifi_card, wifi_sub, wifi_sw) = make_async_toggle_card(
        "Wi-Fi",
        "Durum yükleniyor...",
        use_ricing,
        Rc::clone(&suppress_signals),
        move |state| {
            SETTINGS_NET_TARGET.with(|cell| {
                if let Some(ui) = cell.borrow().as_ref() {
                    let gen = ui.wifi_gen.get().wrapping_add(1);
                    ui.wifi_gen.set(gen);
                    ui.wifi_sub.set_text(if state {
                        "Açılıyor..."
                    } else {
                        "Kapatılıyor..."
                    });
                    toggle_wifi_async(
                        state,
                        Box::new(move |res| {
                            post_to_gtk_main(move || {
                                SETTINGS_NET_TARGET.with(|c| {
                                    if let Some(target) = c.borrow().as_ref() {
                                        if target.wifi_gen.get() == gen {
                                            if let Err(e) = res {
                                                target.wifi_sub.set_text(&format!("Hata: {e}"));
                                            }
                                            trigger_net_refresh(target);
                                        }
                                    }
                                });
                            });
                        }),
                    );
                }
            });
        },
    );
    net_page.append(&wifi_card);

    let (bt_card, bt_sub, bt_sw) = make_async_toggle_card(
        "Bluetooth",
        "Durum yükleniyor...",
        use_ricing,
        Rc::clone(&suppress_signals),
        move |state| {
            SETTINGS_NET_TARGET.with(|cell| {
                if let Some(ui) = cell.borrow().as_ref() {
                    let gen = ui.bt_gen.get().wrapping_add(1);
                    ui.bt_gen.set(gen);
                    ui.bt_sub.set_text(if state {
                        "Açılıyor..."
                    } else {
                        "Kapatılıyor..."
                    });
                    toggle_bluetooth_async(
                        state,
                        Box::new(move |res| {
                            post_to_gtk_main(move || {
                                SETTINGS_NET_TARGET.with(|c| {
                                    if let Some(target) = c.borrow().as_ref() {
                                        if target.bt_gen.get() == gen {
                                            if let Err(e) = res {
                                                target.bt_sub.set_text(&format!("Hata: {e}"));
                                            }
                                            trigger_net_refresh(target);
                                        }
                                    }
                                });
                            });
                        }),
                    );
                }
            });
        },
    );
    net_page.append(&bt_card);

    // Backend status & manual refresh card
    let backend_card = GtkBox::new(Orientation::Horizontal, 12);
    backend_card.add_css_class("pure-card");
    if use_ricing {
        backend_card.add_css_class("ricing-card");
    }
    let backend_col = GtkBox::new(Orientation::Vertical, 3);
    backend_col.set_hexpand(true);
    let backend_title = Label::new(Some("Sistem Bağlantısı"));
    backend_title.set_xalign(0.0);
    backend_title.add_css_class("pure-card-sub");
    let backend_val = Label::new(Some("Bağlanıyor..."));
    backend_val.set_xalign(0.0);
    backend_val.add_css_class("pure-card-title");
    backend_val.set_wrap(true);
    let updated_val = Label::new(Some("Son güncelleme: --:--"));
    updated_val.set_xalign(0.0);
    updated_val.add_css_class("pure-card-sub");
    backend_col.append(&backend_title);
    backend_col.append(&backend_val);
    backend_col.append(&updated_val);

    let refresh_btn = Button::with_label("Yenile");
    if use_ricing {
        refresh_btn.add_css_class("ricing-accent");
    }
    refresh_btn.set_valign(Align::Center);
    refresh_btn.set_size_request(72, 48);
    refresh_btn.connect_clicked(|_| {
        SETTINGS_NET_TARGET.with(|cell| {
            if let Some(ui) = cell.borrow().as_ref() {
                trigger_net_refresh(ui);
            }
        });
    });
    backend_card.append(&backend_col);
    backend_card.append(&refresh_btn);
    net_page.append(&backend_card);

    let net_ui = Rc::new(SettingsNetUi {
        wifi_sub,
        wifi_sw,
        bt_sub,
        bt_sw,
        backend_val,
        updated_val,
        suppress_signals,
        net_gen: Cell::new(0),
        wifi_gen: Cell::new(0),
        bt_gen: Cell::new(0),
    });
    SETTINGS_NET_TARGET.with(|cell| {
        *cell.borrow_mut() = Some(Rc::clone(&net_ui));
    });
    trigger_net_refresh(&net_ui);
    subscribe_radio_health_changes(move |health| {
        post_to_gtk_main(move || {
            SETTINGS_NET_TARGET.with(|cell| {
                if let Some(ui) = cell.borrow().as_ref() {
                    apply_radio_health_to_ui(ui, &health);
                }
            });
        });
    });
    let (net_label, net_val) = pardus_pure_core::system::read_primary_network_info();
    net_page.append(&make_info_card(
        &net_label,
        &net_val,
        use_ricing,
        Some("ricing-status-info"),
    ));

    // Wi-Fi scan & connect card (non-blocking background thread)
    let wifi_scan_card = GtkBox::new(Orientation::Vertical, 8);
    wifi_scan_card.add_css_class("pure-card");
    if use_ricing {
        wifi_scan_card.add_css_class("ricing-card");
    }
    let scan_hdr = GtkBox::new(Orientation::Horizontal, 8);
    let scan_title = Label::new(Some("Yakındaki Wi-Fi Ağları"));
    scan_title.set_xalign(0.0);
    scan_title.set_hexpand(true);
    scan_title.add_css_class("pure-card-title");
    let scan_btn = Button::with_label("Tara");
    scan_btn.set_size_request(72, 48);
    if use_ricing {
        scan_btn.add_css_class("ricing-accent");
    }
    scan_hdr.append(&scan_title);
    scan_hdr.append(&scan_btn);
    let scan_status = Label::new(Some("Taramak için dokunun"));
    scan_status.set_xalign(0.0);
    scan_status.set_wrap(true);
    scan_status.add_css_class("pure-card-sub");
    let scan_list = GtkBox::new(Orientation::Vertical, 6);
    wifi_scan_card.append(&scan_hdr);
    wifi_scan_card.append(&scan_status);
    wifi_scan_card.append(&scan_list);

    {
        let st_lbl = scan_status.clone();
        let list_box = scan_list.clone();
        let btn_c = scan_btn.clone();
        let net_ui_c = Rc::clone(&net_ui);
        let app_scan_outer = app.clone();
        let scan_in_flight = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let scan_gen = std::rc::Rc::new(std::cell::Cell::new(0u64));
        scan_btn.connect_clicked(move |_| {
            if scan_in_flight
                .compare_exchange(
                    false,
                    true,
                    std::sync::atomic::Ordering::AcqRel,
                    std::sync::atomic::Ordering::Acquire,
                )
                .is_err()
            {
                st_lbl.set_text("Tarama hâlâ devam ediyor...");
                return;
            }
            let seq = scan_gen.get().wrapping_add(1);
            scan_gen.set(seq);
            btn_c.set_sensitive(false);
            st_lbl.set_text("Taranıyor...");
            let (tx, rx) = std::sync::mpsc::channel();
            let flag_c = std::sync::Arc::clone(&scan_in_flight);
            std::thread::spawn(move || {
                let _guard = ScanInFlightGuard(flag_c);
                let _ = tx.send(pardus_pure_core::system::scan_wifi_networks());
            });
            let st_lbl2 = st_lbl.clone();
            let list_box2 = list_box.clone();
            let btn2 = btn_c.clone();
            let net_ui2 = Rc::clone(&net_ui_c);
            let app_for_scan = app_scan_outer.clone();
            let gen_c = std::rc::Rc::clone(&scan_gen);
            let ticks = std::rc::Rc::new(std::cell::Cell::new(0u32));
            gtk4::glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
                let cur_ticks = ticks.get().saturating_add(1);
                ticks.set(cur_ticks);
                let recv = rx.try_recv();
                let is_empty = matches!(recv, Err(std::sync::mpsc::TryRecvError::Empty));
                match resolve_scan_poll_action(
                    recv.is_ok(),
                    is_empty,
                    gen_c.get(),
                    seq,
                    cur_ticks,
                    300,
                ) {
                    ScanPollAction::KeepWaiting => gtk4::glib::ControlFlow::Continue,
                    ScanPollAction::IgnoreStale => gtk4::glib::ControlFlow::Break,
                    ScanPollAction::TimedOut => {
                        btn2.set_sensitive(true);
                        st_lbl2.set_text("Tarama zaman aşımına uğradı");
                        gtk4::glib::ControlFlow::Break
                    }
                    ScanPollAction::Disconnected => {
                        btn2.set_sensitive(true);
                        st_lbl2.set_text("Tarama beklenmedik şekilde sonlandı");
                        gtk4::glib::ControlFlow::Break
                    }
                    ScanPollAction::ApplyResult => {
                        let res = recv.expect("ApplyResult implies Ok");
                        btn2.set_sensitive(true);
                        while let Some(child) = list_box2.first_child() {
                            list_box2.remove(&child);
                        }
                        match res {
                            Ok(nets) if nets.is_empty() => {
                                st_lbl2.set_text("Ağ bulunamadı veya Wi-Fi donanımı yok");
                            }
                            Ok(nets) => {
                                st_lbl2.set_text(&format!("{} ağ bulundu", nets.len()));
                                for net in nets.into_iter().take(6) {
                                    let row = GtkBox::new(Orientation::Horizontal, 8);
                                    let lbl = Label::new(Some(&format!(
                                        "{} ({}% • {})",
                                        net.ssid, net.signal, net.security_label
                                    )));
                                    lbl.set_xalign(0.0);
                                    lbl.set_hexpand(true);
                                    lbl.add_css_class("pure-card-sub");
                                    let cbtn = Button::with_label(if net.active {
                                        "Bağlı"
                                    } else {
                                        "Bağlan"
                                    });
                                    cbtn.set_size_request(76, 48);
                                    cbtn.set_sensitive(!net.active);
                                    if use_ricing {
                                        cbtn.add_css_class(if net.active {
                                            "ricing-accent"
                                        } else {
                                            "ricing-button"
                                        });
                                    }
                                    if !net.active {
                                        let ssid_c = net.ssid.clone();
                                        let sec_c = net.security_label.clone();
                                        let secured = net.secured;
                                        let st3 = st_lbl2.clone();
                                        let nui3 = Rc::clone(&net_ui2);
                                        let app_c = app_for_scan.clone();
                                        cbtn.connect_clicked(move |_| {
                                            let saved = has_saved_wifi_profile(&ssid_c);
                                            if secured && !saved {
                                                prompt_wifi_password_and_connect(
                                                    &app_c,
                                                    ssid_c.clone(),
                                                    sec_c.clone(),
                                                    use_ricing,
                                                    st3.clone(),
                                                    Rc::clone(&nui3),
                                                );
                                            } else {
                                                spawn_wifi_connect(
                                                    ssid_c.clone(),
                                                    None,
                                                    sec_c.clone(),
                                                    true,
                                                    st3.clone(),
                                                    Rc::clone(&nui3),
                                                );
                                            }
                                        });
                                    }
                                    row.append(&lbl);
                                    row.append(&cbtn);
                                    list_box2.append(&row);
                                }
                            }
                            Err(err) => st_lbl2.set_text(&format!("Tarama yapılamadı: {err}")),
                        }
                        gtk4::glib::ControlFlow::Break
                    }
                }
            });
        });
    }
    net_page.append(&wifi_scan_card);
    let net_scroll = ScrolledWindow::new();
    net_scroll.set_child(Some(&net_page));
    stack.add_named(&net_scroll, Some("ag"));

    // Page 2: Ekran (Display)
    let disp_page = GtkBox::new(Orientation::Vertical, 12);
    disp_page.set_margin_top(14);
    disp_page.set_margin_bottom(14);
    disp_page.set_margin_start(14);
    disp_page.set_margin_end(14);

    let br_card = GtkBox::new(Orientation::Vertical, 8);
    br_card.add_css_class("pure-card");
    if use_ricing {
        br_card.add_css_class("ricing-card");
    }
    let has_backlight = pardus_pure_core::system::has_backlight_control();
    let br_lbl = Label::new(Some(format_brightness_card_title(has_backlight)));
    br_lbl.set_xalign(0.0);
    br_lbl.add_css_class("pure-card-title");
    let br_scale = Scale::with_range(
        Orientation::Horizontal,
        BRIGHTNESS_SLIDER_RANGE.0,
        BRIGHTNESS_SLIDER_RANGE.1,
        BRIGHTNESS_SLIDER_RANGE.2,
    );
    br_scale.set_value(f64::from(get_brightness_percent()));
    br_scale.set_sensitive(has_backlight);
    br_scale.set_draw_value(false);
    br_scale
        .connect_value_changed(|s| set_brightness_percent(brightness_slider_to_percent(s.value())));
    br_card.append(&br_lbl);
    br_card.append(&br_scale);
    disp_page.append(&br_card);
    disp_page.append(&make_info_card(
        "Ekran & Görüntü",
        &pardus_pure_core::system::read_display_summary(),
        use_ricing,
        Some("ricing-status-info"),
    ));
    disp_page.append(&make_info_card(
        "Tema",
        if use_ricing {
            "Pardus Matte Slate & Rose (design-tokens.json)"
        } else {
            "Pardus Pure — Obsidyen & Altın"
        },
        use_ricing,
        Some("ricing-status-info"),
    ));
    let disp_scroll = ScrolledWindow::new();
    disp_scroll.set_child(Some(&disp_page));
    stack.add_named(&disp_scroll, Some("ekran"));

    // Page 3: Ses (Audio)
    let audio_page = GtkBox::new(Orientation::Vertical, 12);
    audio_page.set_margin_top(14);
    audio_page.set_margin_bottom(14);
    audio_page.set_margin_start(14);
    audio_page.set_margin_end(14);
    let (audio_sink_label, audio_vol_opt, audio_muted) =
        pardus_pure_core::system::read_audio_summary();
    let sinks_card = GtkBox::new(Orientation::Vertical, 8);
    sinks_card.add_css_class("pure-card");
    if use_ricing {
        sinks_card.add_css_class("ricing-card");
    }
    let sink_title = Label::new(Some("Ses Çıkışı"));
    sink_title.set_xalign(0.0);
    sink_title.add_css_class("pure-card-title");
    let sink_status_lbl = Label::new(Some(&audio_sink_label));
    sink_status_lbl.set_xalign(0.0);
    sink_status_lbl.add_css_class("pure-card-sub");
    if use_ricing {
        sink_status_lbl.add_css_class(if audio_vol_opt.is_some() {
            "ricing-status-ok"
        } else {
            "ricing-status-warn"
        });
    }
    sinks_card.append(&sink_title);
    sinks_card.append(&sink_status_lbl);

    let real_sinks = pardus_pure_core::system::list_audio_sinks();
    if !real_sinks.is_empty() {
        let sink_btn_row = GtkBox::new(Orientation::Horizontal, 8);
        for sk in real_sinks {
            let btn = Button::with_label(&sk.name);
            btn.set_size_request(-1, 48);
            if use_ricing {
                btn.add_css_class(if sk.is_default {
                    "ricing-accent"
                } else {
                    "ricing-button"
                });
            }
            let name_clone = sk.name.clone();
            let lbl_clone = sink_status_lbl.clone();
            btn.connect_clicked(move |_| {
                match pardus_pure_core::system::set_default_audio_sink(&name_clone) {
                    Ok(actual) => lbl_clone.set_text(&format!("{actual} (Doğrulandı)")),
                    Err(err) => lbl_clone.set_text(&format!("Değiştirilemedi: {err}")),
                }
            });
            sink_btn_row.append(&btn);
        }
        sinks_card.append(&sink_btn_row);
    }
    audio_page.append(&sinks_card);
    let vol_card = GtkBox::new(Orientation::Vertical, 8);
    vol_card.add_css_class("pure-card");
    if use_ricing {
        vol_card.add_css_class("ricing-card");
    }
    let vol_lbl = Label::new(Some("Medya Sesi"));
    vol_lbl.set_xalign(0.0);
    vol_lbl.add_css_class("pure-card-title");
    let vol_scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 5.0);
    vol_scale.set_value(f64::from(audio_vol_opt.unwrap_or(0)));
    vol_scale.set_sensitive(audio_vol_opt.is_some());
    vol_scale.set_draw_value(false);
    let last_vol_write = Rc::new(RefCell::new(Instant::now() - Duration::from_millis(100)));
    {
        let lw = Rc::clone(&last_vol_write);
        let lbl_c = sink_status_lbl.clone();
        vol_scale.connect_value_changed(move |s| {
            let now = Instant::now();
            if should_throttle_volume_change(now.duration_since(*lw.borrow())) {
                return;
            }
            *lw.borrow_mut() = now;
            let target = volume_slider_to_percent(s.value());
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(set_audio_volume_percent(target));
            });
            let lbl2 = lbl_c.clone();
            gtk4::glib::timeout_add_local(Duration::from_millis(30), move || match rx.try_recv() {
                Ok(Ok(actual)) => {
                    lbl2.set_text(&format_volume_apply_status(Ok(actual)));
                    gtk4::glib::ControlFlow::Break
                }
                Ok(Err(err)) => {
                    lbl2.set_text(&format_volume_apply_status(Err(&err)));
                    gtk4::glib::ControlFlow::Break
                }
                Err(_) => gtk4::glib::ControlFlow::Continue,
            });
        });
    }
    vol_card.append(&vol_lbl);
    vol_card.append(&vol_scale);
    audio_page.append(&vol_card);
    let mute_lbl_c = sink_status_lbl.clone();
    audio_page.append(&make_toggle_card(
        "Sessiz Mod",
        "Tüm ses çıkışlarını sustur",
        audio_muted,
        use_ricing,
        Some("ricing-status-info"),
        move |mute| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(set_audio_mute(mute));
            });
            let lbl2 = mute_lbl_c.clone();
            gtk4::glib::timeout_add_local(Duration::from_millis(30), move || match rx.try_recv() {
                Ok(Ok(actual)) => {
                    lbl2.set_text(if actual {
                        "Sessiz mod açık (Doğrulandı)"
                    } else {
                        "Sessiz mod kapalı (Doğrulandı)"
                    });
                    gtk4::glib::ControlFlow::Break
                }
                Ok(Err(err)) => {
                    lbl2.set_text(&format!("Sessiz mod hatası: {err}"));
                    gtk4::glib::ControlFlow::Break
                }
                Err(_) => gtk4::glib::ControlFlow::Continue,
            });
        },
    ));
    let audio_scroll = ScrolledWindow::new();
    audio_scroll.set_child(Some(&audio_page));
    stack.add_named(&audio_scroll, Some("ses"));

    // Page 4: Sistem (System)
    let sys_page = GtkBox::new(Orientation::Vertical, 12);
    sys_page.set_margin_top(14);
    sys_page.set_margin_bottom(14);
    sys_page.set_margin_start(14);
    sys_page.set_margin_end(14);
    sys_page.append(&make_info_card(
        "İşletim Sistemi",
        &pardus_pure_core::system::read_os_pretty_name(),
        use_ricing,
        Some("ricing-status-info"),
    ));
    sys_page.append(&make_info_card(
        "Cihaz",
        &pardus_pure_core::system::read_device_label(),
        use_ricing,
        Some("ricing-status-info"),
    ));
    sys_page.append(&make_info_card(
        "Çekirdek",
        &pardus_pure_core::system::read_kernel_release(),
        use_ricing,
        Some("ricing-status-info"),
    ));
    sys_page.append(&make_info_card(
        "Bluetooth Adaptörü",
        if status.bt_powered {
            "Etkin (hci0)"
        } else if std::path::Path::new("/sys/class/bluetooth/hci0").exists() {
            "Kapalı (hci0 mevcut)"
        } else {
            "Adaptör algılanmadı"
        },
        use_ricing,
        Some(if status.bt_powered {
            "ricing-status-ok"
        } else {
            "ricing-status-warn"
        }),
    ));
    let format_bat_text = || {
        let bat = pardus_pure_core::system::read_battery_telemetry();
        if !bat.has_battery {
            match bat.external_power_online {
                Some(true) => "Pil bulunamadı • Harici Güç: Bağlı".to_string(),
                _ => "Pil bulunamadı / Desteklenmiyor".to_string(),
            }
        } else {
            let pct = bat
                .capacity_pct
                .map(|p| format!("%{p}"))
                .unwrap_or_else(|| "Bilinmiyor".to_string());
            let st = bat.status.unwrap_or_else(|| "Bilinmiyor".to_string());
            let volt = bat
                .voltage_v
                .map(|v| format!(" • {v:.2} V"))
                .unwrap_or_default();
            let ext = match bat.external_power_online {
                Some(true) => " • AC/USB: Bağlı",
                Some(false) => " • AC/USB: Yok",
                None => "",
            };
            format!("{pct} ({st}){volt}{ext}")
        }
    };
    let bat_card = GtkBox::new(Orientation::Vertical, 4);
    bat_card.add_css_class("pure-card");
    if use_ricing {
        bat_card.add_css_class("ricing-card");
    }
    let bat_title = Label::new(Some("Pil & Güç"));
    bat_title.set_xalign(0.0);
    bat_title.add_css_class("pure-card-title");
    let bat_val = Label::new(Some(&format_bat_text()));
    bat_val.set_xalign(0.0);
    bat_val.set_wrap(true);
    bat_val.add_css_class("pure-card-sub");
    if use_ricing {
        bat_val.add_css_class("ricing-status-info");
    }
    bat_card.append(&bat_title);
    bat_card.append(&bat_val);
    sys_page.append(&bat_card);

    let therm_card = GtkBox::new(Orientation::Vertical, 4);
    therm_card.add_css_class("pure-card");
    if use_ricing {
        therm_card.add_css_class("ricing-card");
    }
    let therm_title = Label::new(Some("Termal Sensörler"));
    therm_title.set_xalign(0.0);
    therm_title.add_css_class("pure-card-title");
    let therm_val = Label::new(Some(&pardus_pure_core::system::read_thermal_summary()));
    therm_val.set_xalign(0.0);
    therm_val.set_wrap(true);
    therm_val.add_css_class("pure-card-sub");
    if use_ricing {
        therm_val.add_css_class("ricing-status-info");
    }
    therm_card.append(&therm_title);
    therm_card.append(&therm_val);
    sys_page.append(&therm_card);

    {
        let bat_lbl = bat_val.clone();
        let therm_lbl = therm_val.clone();
        gtk4::glib::timeout_add_seconds_local(5, move || {
            bat_lbl.set_text(&format_bat_text());
            therm_lbl.set_text(&pardus_pure_core::system::read_thermal_summary());
            gtk4::glib::ControlFlow::Continue
        });
    }
    let sys_scroll = ScrolledWindow::new();
    sys_scroll.set_child(Some(&sys_page));
    stack.add_named(&sys_scroll, Some("sistem"));

    root.append(&stack);

    // Bottom Tab Bar (Thumb-friendly)
    let tabbar = GtkBox::new(Orientation::Horizontal, 6);
    tabbar.set_homogeneous(true);
    tabbar.add_css_class("pure-tabbar");
    if use_ricing {
        tabbar.add_css_class("ricing-panel");
    }

    let tabs = [
        ("ag", "Ağ"),
        ("ekran", "Ekran"),
        ("ses", "Ses"),
        ("sistem", "Sistem"),
    ];
    let mut tab_btns: Vec<(&str, Button)> = Vec::new();
    for (id, label) in tabs {
        let b = Button::with_label(label);
        b.add_css_class("pure-tab-btn");
        if id == "ag" {
            b.add_css_class("active");
            if use_ricing {
                b.add_css_class("ricing-accent");
            }
        }
        tabbar.append(&b);
        tab_btns.push((id, b));
    }

    let all_btns: Vec<Button> = tab_btns.iter().map(|(_, b)| b.clone()).collect();
    for (id, btn) in tab_btns {
        let st = stack.clone();
        let others = all_btns.clone();
        let target = id.to_string();
        btn.connect_clicked(move |clicked| {
            st.set_visible_child_name(&target);
            for ob in &others {
                ob.remove_css_class("active");
                if use_ricing {
                    ob.remove_css_class("ricing-accent");
                }
            }
            clicked.add_css_class("active");
            if use_ricing {
                clicked.add_css_class("ricing-accent");
            }
        });
    }

    root.append(&tabbar);

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Pardus Ayarlar")
        .decorated(false)
        .default_width(480)
        .default_height(780)
        .child(&root)
        .build();
    if use_ricing {
        win.add_css_class("ricing-surface");
    }
    win.present();
}

fn resolve_application_id(test_instance_env: Option<&str>) -> &'static str {
    let is_test = test_instance_env
        .map(|v| {
            let trimmed = v.trim();
            trimmed == "1" || trimmed.eq_ignore_ascii_case("true")
        })
        .unwrap_or(false);
    if is_test {
        "tr.org.pardus.PureSettings.Test"
    } else {
        "tr.org.pardus.PureSettings"
    }
}

fn main() {
    let env_val = std::env::var("PARDUS_PURE_SETTINGS_TEST_INSTANCE").ok();
    let app_id = resolve_application_id(env_val.as_deref());
    let app = Application::builder().application_id(app_id).build();
    app.connect_activate(build_ui);
    app.connect_shutdown(|_| {
        shutdown_system_bus();
    });
    app.run();
}

#[cfg(test)]
mod tests {
    use super::{
        brightness_slider_to_percent, format_backend_status, format_brightness_card_title,
        format_bt_subtitle, format_volume_apply_status, format_wifi_dialog_heading,
        format_wifi_subtitle, resolve_application_id, resolve_scan_poll_action,
        should_throttle_volume_change, validate_wifi_password_input, volume_slider_to_percent,
        RadioHealth, ScanInFlightGuard, ScanPollAction, BRIGHTNESS_SLIDER_RANGE,
    };
    use std::time::Duration;

    #[test]
    fn default_app_id_when_env_unset_or_falsy() {
        assert_eq!(resolve_application_id(None), "tr.org.pardus.PureSettings");
        assert_eq!(
            resolve_application_id(Some("")),
            "tr.org.pardus.PureSettings"
        );
        assert_eq!(
            resolve_application_id(Some("0")),
            "tr.org.pardus.PureSettings"
        );
        assert_eq!(
            resolve_application_id(Some("false")),
            "tr.org.pardus.PureSettings"
        );
        assert_eq!(
            resolve_application_id(Some("no")),
            "tr.org.pardus.PureSettings"
        );
    }

    #[test]
    fn test_instance_app_id_when_env_truthy() {
        assert_eq!(
            resolve_application_id(Some("1")),
            "tr.org.pardus.PureSettings.Test"
        );
        assert_eq!(
            resolve_application_id(Some("true")),
            "tr.org.pardus.PureSettings.Test"
        );
        assert_eq!(
            resolve_application_id(Some(" TRUE ")),
            "tr.org.pardus.PureSettings.Test"
        );
    }

    #[test]
    fn radio_health_formats_connected_disconnected_and_error_states() {
        let connected = RadioHealth {
            wifi_enabled: Ok(true),
            wifi_ssid: Ok("PardusNet".into()),
            bt_powered: Ok(true),
            is_cached: false,
            cache_age_ms: None,
            availability: pardus_pure_core::system::BusServiceAvailability::Available,
            last_error_code: None,
            last_error_user_message: None,
        };
        assert_eq!(format_wifi_subtitle(&connected), "Açık • Bağlı: PardusNet");
        assert_eq!(format_bt_subtitle(&connected), "Açık (BCM4359)");
        #[cfg(feature = "zbus-backend")]
        assert_eq!(format_backend_status(&connected), "Bağlı (D-Bus / zbus)");
        #[cfg(not(feature = "zbus-backend"))]
        assert_eq!(
            format_backend_status(&connected),
            "Bağlı (Yerel / nmcli-bt)"
        );

        let err_health = RadioHealth {
            wifi_enabled: Err("dbus err".into()),
            wifi_ssid: Err("dbus err".into()),
            bt_powered: Err("dbus err".into()),
            is_cached: false,
            cache_age_ms: None,
            availability: pardus_pure_core::system::BusServiceAvailability::Unavailable,
            last_error_code: Some("dbus_unavailable".into()),
            last_error_user_message: Some("D-Bus erişilemiyor".into()),
        };
        assert!(format_wifi_subtitle(&err_health).contains("D-Bus erişilemiyor"));
        assert!(format_bt_subtitle(&err_health).contains("D-Bus erişilemiyor"));
        assert!(format_backend_status(&err_health).contains("Kısıtlı / Hata"));
    }

    #[test]
    fn wifi_password_validation_rejects_empty_and_accepts_non_empty() {
        assert_eq!(validate_wifi_password_input(""), Err("Parola boş olamaz"));
        assert_eq!(validate_wifi_password_input(" "), Ok(()));
        assert_eq!(validate_wifi_password_input("pardus-test-key"), Ok(()));
    }

    #[test]
    fn wifi_dialog_heading_formats_ssid_and_security_label() {
        assert_eq!(
            format_wifi_dialog_heading("PardusNet", "WPA2"),
            "PardusNet (WPA2)"
        );
        assert_eq!(
            format_wifi_dialog_heading("Guest", "WPA3/SAE"),
            "Guest (WPA3/SAE)"
        );
    }

    #[test]
    fn wifi_password_dialog_clears_entry_on_cancel_and_before_connect() {
        let src = include_str!("main.rs");
        let dialog_start = src
            .find("fn prompt_wifi_password_and_connect(")
            .expect("prompt_wifi_password_and_connect must exist");
        let dialog_body = &src[dialog_start..];
        let cancel_idx = dialog_body
            .find("cancel_btn.connect_clicked")
            .expect("cancel_btn handler must exist");
        let connect_idx = dialog_body
            .find("connect_btn.connect_clicked")
            .expect("connect_btn handler must exist");
        let spawn_idx = dialog_body
            .find("spawn_wifi_connect(")
            .expect("spawn_wifi_connect call must exist");

        assert!(dialog_body[cancel_idx..connect_idx].contains("e.set_text(\"\");"));
        let connect_to_spawn = &dialog_body[connect_idx..spawn_idx];
        assert!(connect_to_spawn.contains("e.set_text(\"\");"));
        assert!(connect_to_spawn.contains("validate_wifi_password_input(&pw)"));
    }

    #[test]
    fn volume_debounce_blocks_under_80ms_and_allows_at_or_above_80ms() {
        assert!(should_throttle_volume_change(Duration::from_millis(0)));
        assert!(should_throttle_volume_change(Duration::from_millis(79)));
        assert!(!should_throttle_volume_change(Duration::from_millis(80)));
        assert!(!should_throttle_volume_change(Duration::from_millis(100)));
    }

    #[test]
    fn volume_slider_rounding_matches_existing_u8_conversion() {
        assert_eq!(volume_slider_to_percent(0.0), 0);
        assert_eq!(volume_slider_to_percent(49.4), 49);
        assert_eq!(volume_slider_to_percent(49.5), 50);
        assert_eq!(volume_slider_to_percent(100.0), 100);
    }

    #[test]
    fn volume_apply_status_formats_verified_and_error_messages() {
        assert_eq!(format_volume_apply_status(Ok(55)), "Ses: %55 (Doğrulandı)");
        assert_eq!(
            format_volume_apply_status(Err("pactl yok")),
            "Ses ayarlanamadı: pactl yok"
        );
    }

    #[test]
    fn brightness_card_title_reflects_backlight_availability() {
        assert_eq!(format_brightness_card_title(true), "Ekran Parlaklığı");
        assert_eq!(
            format_brightness_card_title(false),
            "Ekran Parlaklığı (Donanım arka ışık yok)"
        );
    }

    #[test]
    fn brightness_slider_conversion_matches_existing_u8_cast() {
        assert_eq!(brightness_slider_to_percent(5.0), 5);
        assert_eq!(brightness_slider_to_percent(50.9), 50);
        assert_eq!(brightness_slider_to_percent(100.0), 100);
    }

    #[test]
    fn brightness_slider_range_and_sensitivity_contract() {
        assert_eq!(BRIGHTNESS_SLIDER_RANGE, (5.0, 100.0, 5.0));
        let src = include_str!("main.rs");
        assert!(src.contains("format_brightness_card_title(has_backlight)"));
        assert!(src.contains("br_scale.set_sensitive(has_backlight)"));
        assert!(src.contains("brightness_slider_to_percent(s.value())"));
    }

    #[test]
    fn scan_in_flight_guard_clears_flag_on_drop_and_panic() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;

        let flag = Arc::new(AtomicBool::new(true));
        let flag_c = Arc::clone(&flag);
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = ScanInFlightGuard(flag_c);
            panic!("simulated worker panic");
        }));
        assert!(res.is_err());
        assert!(!flag.load(Ordering::Acquire));
    }

    #[test]
    fn scan_poll_action_handles_timeout_stale_and_disconnected() {
        assert_eq!(
            resolve_scan_poll_action(true, false, 2, 2, 10, 300),
            ScanPollAction::ApplyResult
        );
        assert_eq!(
            resolve_scan_poll_action(true, false, 3, 2, 10, 300),
            ScanPollAction::IgnoreStale
        );
        assert_eq!(
            resolve_scan_poll_action(false, true, 2, 2, 299, 300),
            ScanPollAction::KeepWaiting
        );
        assert_eq!(
            resolve_scan_poll_action(false, true, 2, 2, 300, 300),
            ScanPollAction::TimedOut
        );
        assert_eq!(
            resolve_scan_poll_action(false, false, 2, 2, 1, 300),
            ScanPollAction::Disconnected
        );
    }
}
