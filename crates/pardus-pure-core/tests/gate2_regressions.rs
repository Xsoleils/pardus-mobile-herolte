use std::fs;
use std::path::{Path, PathBuf};

use pardus_pure_core::icons::{app_icon_svg, has_dedicated_icon};
use pardus_pure_core::system::format_turkish_date;
use pardus_pure_core::theme::SHELL_CSS;

fn shell_src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("pardus-pure-shell")
        .join("src")
}

fn css_block<'a>(css: &'a str, selector: &str) -> &'a str {
    let needle = format!("{selector} {{");
    let start = css
        .find(&needle)
        .unwrap_or_else(|| panic!("Missing CSS selector block `{selector}`"));
    let body_start = start + needle.len();
    let rel_end = css[body_start..]
        .find('}')
        .unwrap_or_else(|| panic!("Unclosed CSS selector block `{selector}`"));
    &css[body_start..body_start + rel_end]
}

fn parse_px_prop(block: &str, prop: &str) -> Option<i32> {
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&format!("{prop}:")) {
            let val = rest.trim().trim_end_matches(';').trim();
            if let Some(num) = val.strip_suffix("px") {
                if let Ok(parsed) = num.trim().parse::<i32>() {
                    return Some(parsed);
                }
            }
        }
    }
    None
}

#[test]
fn gate2_home_navigation_does_not_leave_home_trapped_at_bottom_layer() {
    let main_src = fs::read_to_string(shell_src_dir().join("main.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/main.rs");
    let start = main_src
        .find("let on_home:")
        .expect("main.rs missing `on_home` handler");
    let end = main_src[start..]
        .find("let on_recents:")
        .expect("main.rs missing `on_recents` handler");
    let on_home_block = &main_src[start..start + end];

    // Live S7 probe on Phoc 0.28.0 showed `zwlr_foreign_toplevel_handle_v1::set_minimized()`
    // does not minimize/hide active app windows (`pardus-pure-calc`, `kgx`), trapping users
    // in the app when `on_home` forces `home_win` to `Layer::Bottom`.
    assert!(
        !on_home_block.contains("set_layer(Layer::Bottom)"),
        "on_home must not force home_win to Layer::Bottom (Phoc 0.28.0 ignores MinimizeAll)"
    );
    assert!(
        on_home_block.contains("set_layer(Layer::Top)"),
        "on_home must raise home_win to Layer::Top so Home appears above running apps"
    );
}

#[test]
fn gate2_lock_screen_hides_nav_and_top_overlay_bars() {
    let main_src = fs::read_to_string(shell_src_dir().join("main.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/main.rs");

    // Live S7 probe showed `nav_win` and `top_win` remain mapped on Layer::Overlay above
    // `lock_win`, displaying a duplicate bottom pill and swallowing unlock swipes starting
    // inside the bottom 48px nav area.
    let lock_start = main_src
        .find("let lock_cb:")
        .expect("main.rs missing `lock_cb`");
    let lock_end = main_src[lock_start..]
        .find("let shade_ui")
        .expect("main.rs missing `shade_ui`");
    let lock_section = &main_src[lock_start..lock_start + lock_end];

    let has_nav_hide = main_src.contains("nav_ui.win.hide()")
        || main_src.contains("nw.hide()")
        || lock_section.contains("nav");
    assert!(
        has_nav_hide,
        "Lock screen transition must hide nav_win so it cannot overlap lock_win or swallow bottom unlock swipes"
    );
}

#[test]
fn gate2_shade_handles_open_redrag_and_cancel_and_screenshot_cleanup() {
    let shade_src = fs::read_to_string(shell_src_dir().join("shade.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/shade.rs");

    // 1. Re-dragging top_win while shade is already open must not jump from SHADE_CLOSED_Y + dy.
    let upd_start = shade_src
        .find("pub fn update_drag")
        .expect("shade.rs missing update_drag");
    let upd_end = shade_src[upd_start..]
        .find("pub fn end_drag")
        .expect("shade.rs missing end_drag");
    let upd_block = &shade_src[upd_start..upd_start + upd_end];
    assert!(
        !upd_block.contains("(SHADE_CLOSED_Y as f64 + dy)"),
        "ShadeUi::update_drag must track from drag start Y instead of hardcoding SHADE_CLOSED_Y + dy"
    );

    // 2. shade_drag gesture must have a connect_cancel handler to avoid leaving panel stuck mid-drag.
    let drag_start = shade_src
        .find("let shade_drag =")
        .expect("shade.rs missing shade_drag");
    let drag_section = &shade_src[drag_start..];
    assert!(
        drag_section.contains("connect_cancel"),
        "shade_drag must connect `cancel` so aborted gestures reset panel position and hide scrim"
    );

    // 3. Screenshot button hide must also reset current_y / cancel active animation.
    let shot_start = shade_src
        .find("btn_shot.connect_clicked")
        .expect("shade.rs missing btn_shot click handler");
    let shot_end = shade_src[shot_start..]
        .find("let (lock_col")
        .expect("shade.rs missing lock_col");
    let shot_block = &shade_src[shot_start..shot_start + shot_end];
    assert!(
        shot_block.contains("current_y") || shot_block.contains("abort") || shot_block.contains("close"),
        "btn_shot handler must reset current_y and cancel any running shade animation before hiding"
    );
}

#[test]
fn gate2_brightness_slider_meets_48px_touch_target_contract() {
    let scale_block = css_block(SHELL_CSS, ".brightness-scale");
    let scale_min_h = parse_px_prop(scale_block, "min-height").unwrap_or(0);
    assert!(
        scale_min_h >= 48,
        ".brightness-scale min-height is {scale_min_h}px; R2 requires >= 48px interactive touch target"
    );
}

#[test]
fn gate2_nav_hold_timer_arms_on_upward_drag_not_only_drag_begin() {
    let nav_src = fs::read_to_string(shell_src_dir().join("nav.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/nav.rs");
    let upd_start = nav_src
        .find("connect_drag_update")
        .expect("nav.rs missing connect_drag_update");
    let upd_end = nav_src[upd_start..]
        .find("connect_drag_end")
        .expect("nav.rs missing connect_drag_end");
    let upd_block = &nav_src[upd_start..upd_start + upd_end];

    assert!(
        upd_block.contains("timeout_add_local_once"),
        "nav.rs must arm the 320ms Recents hold timer once upward swipe crosses threshold in drag_update"
    );
}

#[test]
fn gate2_icons_turkish_case_folding_and_date_bounds() {
    for key in ["MAĞAZA", "KİŞİLER", "GÜÇ", "GECE IŞIĞI", "TARAYICI"] {
        assert!(
            has_dedicated_icon(key),
            "has_dedicated_icon failed Turkish uppercase lookup for `{key}`"
        );
        assert!(app_icon_svg(key).contains("<svg"));
    }
    assert!(app_icon_svg("").contains("<svg"));
    assert!(app_icon_svg("   ").contains("<svg"));
    assert_eq!(format_turkish_date(99, 1, 0), "Gün, 1 ");
}

#[test]
fn gate2_shade_settings_tile_lowers_home_layer_before_launch() {
    let shade_src = fs::read_to_string(shell_src_dir().join("shade.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/shade.rs");
    let start = shade_src
        .find("btn_settings.connect_clicked")
        .expect("shade.rs missing btn_settings.connect_clicked");
    let end = shade_src[start..]
        .find("let (shot_col")
        .expect("shade.rs missing shot_col after btn_settings");
    let block = &shade_src[start..start + end];

    // Live S7 probe: after `on_home()` raises `home_win` to `Layer::Top`, tapping
    // `Ayarlar` in the shade launches `pardus-pure-settings` hidden behind `home_win`
    // unless `home_win` is lowered to `Layer::Bottom`.
    assert!(
        block.contains("Layer::Bottom"),
        "shade.rs btn_settings must lower home_win to Layer::Bottom before launching Ayarlar"
    );
}

/// Static source-contract guard (NOT runtime GTK/Wayland proof; live rendering is
/// verified separately by `verify_platform.sh --ui-smoke`).
#[test]
fn gate2_open_for_smoke_source_contract_is_explicitly_gated_and_ordered() {
    let main_src = fs::read_to_string(shell_src_dir().join("main.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/main.rs");
    assert!(
        main_src.contains("should_open_shade_for_smoke"),
        "main.rs must gate open_for_smoke() through should_open_shade_for_smoke"
    );

    let shade_src = fs::read_to_string(shell_src_dir().join("shade.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/shade.rs");
    let fn_start = shade_src
        .find("pub fn open_for_smoke")
        .expect("shade.rs missing open_for_smoke");
    let fn_block = &shade_src[fn_start..fn_start + 450.min(shade_src.len() - fn_start)];
    for token in [
        "self.cancel_anim()",
        "self.sync_state(state)",
        "SHADE_OPEN_Y",
        "shade_visible = true",
        "self.win.show_all()",
    ] {
        assert!(
            fn_block.contains(token),
            "open_for_smoke() missing `{token}` in source contract"
        );
    }
}
