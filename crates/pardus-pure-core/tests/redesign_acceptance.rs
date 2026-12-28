use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use pardus_pure_core::apps::{ALL_APPS, DOCK_APPS, GRID_APPS};
use pardus_pure_core::icons::{app_icon_svg, has_dedicated_icon, lock_emblem_svg, wallpaper_svg};
use pardus_pure_core::theme::{MATTE_TERRACOTTA, OBSIDIAN_BG, PARDUS_GOLD, SHELL_CSS};

fn shell_src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("pardus-pure-shell")
        .join("src")
}

fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    let mut in_raw_string = false;
    let mut raw_hashes = 0usize;

    while i < bytes.len() {
        if in_string {
            out.push(bytes[i] as char);
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 1;
                out.push(bytes[i] as char);
            } else if bytes[i] == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if in_raw_string {
            out.push(bytes[i] as char);
            if bytes[i] == b'"' {
                let mut hashes = 0usize;
                while i + 1 + hashes < bytes.len() && bytes[i + 1 + hashes] == b'#' {
                    hashes += 1;
                }
                if hashes >= raw_hashes {
                    for _ in 0..raw_hashes {
                        i += 1;
                        out.push('#');
                    }
                    in_raw_string = false;
                }
            }
            i += 1;
            continue;
        }

        if bytes[i] == b'r' && i + 1 < bytes.len() {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] == b'#' {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'"' {
                raw_hashes = j - (i + 1);
                in_raw_string = true;
                for &b in &bytes[i..=j] {
                    out.push(b as char);
                }
                i = j + 1;
                continue;
            }
        }

        if bytes[i] == b'"' {
            in_string = true;
            out.push('"');
            i += 1;
            continue;
        }

        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            continue;
        }

        out.push(bytes[i] as char);
        i += 1;
    }

    out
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

fn extract_squircle_rx(svg: &str) -> Option<u32> {
    let marker = r#"<rect x="2" y="2" width="60" height="60" rx=""#;
    let idx = svg.find(marker)?;
    let rest = &svg[idx + marker.len()..];
    let end = rest.find('"')?;
    rest[..end].parse::<u32>().ok()
}

fn assert_valid_colorful_squircle_svg(svg: &str, label: &str, expected_rx: &mut Option<u32>) {
    assert!(!svg.trim().is_empty(), "SVG for {label} must not be empty");
    assert!(
        svg.contains("<svg") && svg.contains("</svg>"),
        "SVG for {label} missing <svg>...</svg> tags"
    );
    assert!(
        svg.contains(r#"viewBox="0 0 64 64""#),
        "SVG for {label} must use viewBox=\"0 0 64 64\""
    );
    assert!(
        !svg.to_ascii_lowercase().contains("-symbolic"),
        "SVG for {label} must not reference -symbolic"
    );
    assert!(
        svg.contains('#'),
        "SVG for {label} must use colorful hex fills"
    );
    let rx = extract_squircle_rx(svg).unwrap_or_else(|| {
        panic!("SVG for {label} missing uniform 60x60 squircle base <rect ... rx=\"...\">")
    });
    assert!(
        (12..=30).contains(&rx),
        "SVG for {label} squircle rx={rx} out of expected range"
    );
    match expected_rx {
        Some(prev) => assert_eq!(
            rx, *prev,
            "SVG for {label} has rx={rx}, expected uniform rx={prev}"
        ),
        None => *expected_rx = Some(rx),
    }
}

#[test]
fn r1_step1_dock_and_grid_are_disjoint_and_complete() {
    assert_eq!(DOCK_APPS.len(), 4, "DOCK_APPS must have exactly 4 apps");
    assert!(
        GRID_APPS.len() >= 12,
        "GRID_APPS must retain at least 12 home apps"
    );

    let dock_execs: HashSet<&str> = DOCK_APPS.iter().map(|a| a.exec).collect();
    let dock_titles: HashSet<&str> = DOCK_APPS.iter().map(|a| a.title).collect();
    let dock_hints: HashSet<&str> = DOCK_APPS.iter().map(|a| a.app_id_hint).collect();

    for app in GRID_APPS {
        assert!(
            !dock_execs.contains(app.exec),
            "GRID_APPS repeats DOCK_APPS exec `{}`",
            app.exec
        );
        assert!(
            !dock_titles.contains(app.title),
            "GRID_APPS repeats DOCK_APPS title `{}`",
            app.title
        );
        assert!(
            !dock_hints.contains(app.app_id_hint),
            "GRID_APPS repeats DOCK_APPS app_id_hint `{}`",
            app.app_id_hint
        );
    }

    let mut all_execs = HashSet::new();
    let mut all_titles = HashSet::new();
    let mut all_hints = HashSet::new();
    for app in ALL_APPS {
        assert!(
            all_execs.insert(app.exec),
            "Duplicate exec `{}` in ALL_APPS",
            app.exec
        );
        assert!(
            all_titles.insert(app.title),
            "Duplicate title `{}` in ALL_APPS",
            app.title
        );
        assert!(
            all_hints.insert(app.app_id_hint),
            "Duplicate app_id_hint `{}` in ALL_APPS",
            app.app_id_hint
        );
    }

    for dock_app in DOCK_APPS {
        assert!(
            ALL_APPS.iter().any(|a| a.exec == dock_app.exec
                && a.title == dock_app.title
                && a.app_id_hint == dock_app.app_id_hint),
            "ALL_APPS missing DOCK_APPS entry `{}`",
            dock_app.title
        );
    }
    for grid_app in GRID_APPS {
        assert!(
            ALL_APPS.iter().any(|a| a.exec == grid_app.exec
                && a.title == grid_app.title
                && a.app_id_hint == grid_app.app_id_hint),
            "ALL_APPS missing GRID_APPS entry `{}`",
            grid_app.title
        );
    }

    let weather = ALL_APPS
        .iter()
        .find(|a| a.title == "Hava")
        .expect("Hava entry missing from ALL_APPS");
    assert_eq!(weather.exec, "gapplication");
    assert_eq!(weather.app_id_hint, "org.gnome.Weather");
    assert_eq!(weather.args, &["launch", "org.gnome.Weather"]);
}

#[test]
fn r1_step2_uniform_colorful_svg_icons_and_wayland_ids() {
    let mut uniform_rx: Option<u32> = None;

    for app in DOCK_APPS
        .iter()
        .chain(GRID_APPS.iter())
        .chain(ALL_APPS.iter())
    {
        assert!(
            has_dedicated_icon(app.app_id_hint) || has_dedicated_icon(app.exec),
            "App `{}` ({} / {}) lacks a dedicated SVG icon",
            app.title,
            app.app_id_hint,
            app.exec
        );
        let key = if has_dedicated_icon(app.app_id_hint) {
            app.app_id_hint
        } else {
            app.exec
        };
        let svg = app_icon_svg(key);
        assert_valid_colorful_squircle_svg(svg, app.title, &mut uniform_rx);
    }

    let fallback = app_icon_svg("unknown.external.app");
    assert!(!has_dedicated_icon("unknown.external.app"));
    assert_valid_colorful_squircle_svg(fallback, "fallback", &mut uniform_rx);

    let wayland_app_ids = [
        "tr.org.pardus.PureSettings",
        "tr.org.pardus.PureFiles",
        "tr.org.pardus.PureCalc",
        "org.gnome.Console",
        "org.gnome.eog",
        "sm.puri.Chatty",
        "org.gnome.Epiphany",
        "org.gnome.Weather",
        "org.gnome.Calls",
        "org.gnome.clocks",
        "org.gnome.Calendar",
        "org.gnome.Contacts",
    ];
    for app_id in wayland_app_ids {
        assert!(
            has_dedicated_icon(app_id),
            "Wayland app_id `{app_id}` must map to a dedicated icon"
        );
        let svg = app_icon_svg(app_id);
        assert_ne!(
            svg, fallback,
            "Wayland app_id `{app_id}` must not fall back to generic icon"
        );
        assert_valid_colorful_squircle_svg(svg, app_id, &mut uniform_rx);
    }

    let lock_svg = lock_emblem_svg();
    assert!(
        lock_svg.contains("<svg") && lock_svg.contains("</svg>"),
        "lock_emblem_svg must return valid SVG"
    );
    assert!(
        !lock_svg.to_ascii_lowercase().contains("-symbolic"),
        "lock_emblem_svg must not reference symbolic icons"
    );
    assert!(
        lock_svg.contains(MATTE_TERRACOTTA) || lock_svg.contains(PARDUS_GOLD),
        "lock_emblem_svg should include brand accent {MATTE_TERRACOTTA} or {PARDUS_GOLD}"
    );

    let wp_svg = wallpaper_svg();
    assert!(
        wp_svg.contains("<svg") && wp_svg.contains("</svg>"),
        "wallpaper_svg must return valid SVG"
    );
    assert!(
        wp_svg.contains(r#"viewBox="0 0 480 853""#),
        "wallpaper_svg must use viewBox=\"0 0 480 853\""
    );
    assert!(
        wp_svg.contains(MATTE_TERRACOTTA) || wp_svg.contains(PARDUS_GOLD),
        "wallpaper_svg must include brand accent {MATTE_TERRACOTTA} or {PARDUS_GOLD}"
    );
    assert!(
        !wp_svg.to_ascii_lowercase().contains("-symbolic"),
        "wallpaper_svg must not reference symbolic icons"
    );
}

#[test]
fn r1_r2_theme_css_and_touch_target_contracts() {
    assert!(SHELL_CSS.contains(PARDUS_GOLD));
    assert!(SHELL_CSS.contains(OBSIDIAN_BG));
    assert!(!SHELL_CSS.contains("border_width"));

    let top_bar = css_block(SHELL_CSS, ".top-bar");
    assert!(
        top_bar.contains("background-color: transparent;"),
        ".top-bar must be transparent over wallpaper"
    );

    let qs_circle = css_block(SHELL_CSS, ".qs-circle");
    assert!(
        qs_circle.contains("border-radius: 999px;"),
        ".qs-circle must be circular"
    );
    assert!(
        parse_px_prop(qs_circle, "min-width").unwrap_or(0) >= 48,
        ".qs-circle min-width must be >= 48px"
    );
    assert!(
        parse_px_prop(qs_circle, "min-height").unwrap_or(0) >= 48,
        ".qs-circle min-height must be >= 48px"
    );

    let qs_active = css_block(SHELL_CSS, ".qs-circle-active");
    assert!(
        qs_active.contains(PARDUS_GOLD),
        ".qs-circle-active must use brand gold {PARDUS_GOLD}"
    );

    let trough = css_block(SHELL_CSS, ".brightness-scale trough");
    assert!(
        parse_px_prop(trough, "min-height").unwrap_or(0) >= 24,
        ".brightness-scale trough must be >= 24px thick"
    );
    let highlight = css_block(SHELL_CSS, ".brightness-scale highlight");
    assert!(
        parse_px_prop(highlight, "min-height").unwrap_or(0) >= 24,
        ".brightness-scale highlight must be >= 24px thick"
    );
    assert!(
        highlight.contains(PARDUS_GOLD),
        ".brightness-scale highlight must use brand gold {PARDUS_GOLD}"
    );

    let gesture_bar = css_block(SHELL_CSS, ".gesture-bar");
    assert!(
        gesture_bar.contains("background-color: transparent;"),
        ".gesture-bar must be transparent over wallpaper"
    );
    let gesture_pill = css_block(SHELL_CSS, ".gesture-pill");
    assert!(
        gesture_pill.contains("border-radius: 999px;"),
        ".gesture-pill must be pill-shaped"
    );
    let pure_dock = css_block(SHELL_CSS, ".pure-dock");
    assert!(
        pure_dock.contains("background-color: transparent;") && pure_dock.contains("border: none;"),
        ".pure-dock must be borderless and transparent in Pixel layout"
    );
    let br_scale = css_block(SHELL_CSS, ".brightness-scale");
    assert!(
        parse_px_prop(br_scale, "min-height").unwrap_or(0) >= 48,
        ".brightness-scale container min-height must be >= 48px"
    );

    for selector in [
        ".squircle-tile",
        ".search-pill-box",
        ".gold-pill",
        ".close-pill",
        ".quick-tile",
    ] {
        let block = css_block(SHELL_CSS, selector);
        assert!(
            parse_px_prop(block, "min-height").unwrap_or(0) >= 48,
            "{selector} min-height must be >= 48px"
        );
    }
    for selector in [".squircle-tile", ".close-pill"] {
        let block = css_block(SHELL_CSS, selector);
        assert!(
            parse_px_prop(block, "min-width").unwrap_or(0) >= 48,
            "{selector} min-width must be >= 48px"
        );
    }
}

#[test]
fn r1_r2_shell_module_split_and_symbolic_restrictions() {
    let dir = shell_src_dir();
    let expected_modules = ["home", "drawer", "shade", "recents", "lock", "nav"];

    let main_src = fs::read_to_string(dir.join("main.rs"))
        .expect("Failed to read crates/pardus-pure-shell/src/main.rs");
    for module in expected_modules {
        let mod_path = dir.join(format!("{module}.rs"));
        assert!(
            mod_path.is_file(),
            "Expected split module file `{}` to exist",
            mod_path.display()
        );
        let decl = format!("mod {module};");
        assert!(main_src.contains(&decl), "main.rs must declare `{decl}`");
    }

    for file in [
        "main.rs",
        "home.rs",
        "drawer.rs",
        "shade.rs",
        "recents.rs",
        "lock.rs",
        "nav.rs",
    ] {
        let raw = fs::read_to_string(dir.join(file))
            .unwrap_or_else(|e| panic!("Failed to read {file}: {e}"));
        let code = strip_comments(&raw);

        assert!(
            !code.contains("Kilidi Aç"),
            "{file} must not contain removed \"Kilidi Aç\" button text"
        );
        assert!(
            !code.contains("border_width"),
            "{file} must not use border_width black-frame styling"
        );

        match file {
            "home.rs" => {
                // Only status bar icons in top_win may be symbolic.
                for line in code.lines() {
                    if line.contains("-symbolic") {
                        assert!(
                            line.contains("network-wireless-symbolic")
                                || line.contains("battery-full-symbolic"),
                            "home.rs contains unexpected symbolic icon outside top_win: {line}"
                        );
                    }
                }
            }
            "shade.rs" => {
                // Quick settings and brightness slider are permitted to use symbolic icons.
                assert!(
                    code.contains("-symbolic"),
                    "shade.rs should use symbolic icons for quick settings"
                );
            }
            _ => {
                assert!(
                    !code.contains("-symbolic"),
                    "{file} must not reference *-symbolic icons"
                );
            }
        }
    }
}
