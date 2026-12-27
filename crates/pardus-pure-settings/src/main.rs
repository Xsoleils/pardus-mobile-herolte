//! Pardus Pure Ayarlar — Native Rust + GTK4 touch-first mobile Settings app.
//! Bottom tab navigation (Ağ, Ekran, Ses, Sistem) designed for thumb reach.

use gtk4::gdk;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Label, Orientation,
    Scale, ScrolledWindow, Stack, StackTransitionType, Switch,
};
use pardus_pure_core::system::{
    collect_status, get_brightness_percent, set_brightness_percent, toggle_bluetooth, toggle_wifi,
};
use pardus_pure_core::theme::{APP_GTK4_CSS, RICING_PROTOTYPE_CSS};
use std::process::{Command, Stdio};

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

fn build_ui(app: &Application) {
    let provider = CssProvider::new();
    let use_ricing = std::env::var("PARDUS_PURE_THEME")
        .map(|v| v.eq_ignore_ascii_case("ricing"))
        .unwrap_or(false);
    if use_ricing {
        provider.load_from_data(&format!("{APP_GTK4_CSS}\n{RICING_PROTOTYPE_CSS}"));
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
    let wifi_connected = !status.wifi_ssid.is_empty();
    let wifi_sub = if wifi_connected {
        format!("Bağlı: {}", status.wifi_ssid)
    } else {
        "Bağlı değil".to_string()
    };
    net_page.append(&make_toggle_card(
        "Wi-Fi",
        &wifi_sub,
        wifi_connected,
        use_ricing,
        Some(if wifi_connected {
            "ricing-status-ok"
        } else {
            "ricing-status-warn"
        }),
        toggle_wifi,
    ));
    net_page.append(&make_toggle_card(
        "Bluetooth",
        if status.bt_powered {
            "Açık (BCM4359)"
        } else {
            "Kapalı"
        },
        status.bt_powered,
        use_ricing,
        Some(if status.bt_powered {
            "ricing-status-ok"
        } else {
            "ricing-status-warn"
        }),
        toggle_bluetooth,
    ));
    net_page.append(&make_info_card(
        "USB Ağ (RNDIS)",
        "10.15.19.82 / 24",
        use_ricing,
        Some("ricing-status-info"),
    ));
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
    let br_lbl = Label::new(Some("Ekran Parlaklığı"));
    br_lbl.set_xalign(0.0);
    br_lbl.add_css_class("pure-card-title");
    let br_scale = Scale::with_range(Orientation::Horizontal, 5.0, 100.0, 5.0);
    br_scale.set_value(f64::from(get_brightness_percent()));
    br_scale.set_draw_value(false);
    br_scale.connect_value_changed(|s| set_brightness_percent(s.value() as u8));
    br_card.append(&br_lbl);
    br_card.append(&br_scale);
    disp_page.append(&br_card);
    disp_page.append(&make_info_card(
        "Ekran & GPU",
        "1440×2560 AMOLED • ARM Mali-T880 (60 Hz)",
        use_ricing,
        Some("ricing-status-info"),
    ));
    disp_page.append(&make_info_card(
        "Tema",
        if use_ricing {
            "Pardus Ricing Prototype — Matte Slate & Rose (#8C646B)"
        } else {
            "Pardus Pure — Obsidyen & Altın (#F5A623)"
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
    let vol_card = GtkBox::new(Orientation::Vertical, 8);
    vol_card.add_css_class("pure-card");
    if use_ricing {
        vol_card.add_css_class("ricing-card");
    }
    let vol_lbl = Label::new(Some("Medya Sesi"));
    vol_lbl.set_xalign(0.0);
    vol_lbl.add_css_class("pure-card-title");
    let vol_scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 5.0);
    vol_scale.set_value(70.0);
    vol_scale.set_draw_value(false);
    vol_scale.connect_value_changed(|s| {
        let _ = Command::new("pactl")
            .args([
                "set-sink-volume",
                "@DEFAULT_SINK@",
                &format!("{}%", s.value() as u8),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    });
    vol_card.append(&vol_lbl);
    vol_card.append(&vol_scale);
    audio_page.append(&vol_card);
    audio_page.append(&make_toggle_card(
        "Sessiz Mod",
        "Tüm ses çıkışlarını sustur",
        false,
        use_ricing,
        Some("ricing-status-info"),
        |mute| {
            let arg = if mute { "1" } else { "0" };
            let _ = Command::new("pactl")
                .args(["set-sink-mute", "@DEFAULT_SINK@", arg])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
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
        "Pardus GNU/Linux 23 (yirmiuc) Mobile — Pure Rust",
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
    sys_page.append(&make_info_card(
        "Pil & Sıcaklık",
        &format!(
            "%{} {} • SoC {:.1}°C",
            status.battery_pct,
            if status.battery_charging {
                "(Şarj Oluyor)"
            } else {
                "(Pil)"
            },
            status.soc_temp_c
        ),
        use_ricing,
        Some("ricing-status-info"),
    ));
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
    app.run();
}

#[cfg(test)]
mod tests {
    use super::resolve_application_id;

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
}
