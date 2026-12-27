//! Pardus Pure (Konsept 2) — Obsidyen & Pardus Altın (#F5A623) tasarım token'ları.

pub const OBSIDIAN_BG: &str = "#0B0D12";
pub const SURFACE_CARD: &str = "#151922";
pub const SURFACE_ELEVATED: &str = "#1E2430";
pub const PARDUS_GOLD: &str = "#F5A623";
pub const PARDUS_GOLD_DIM: &str = "#C48215";
pub const TEXT_PRIMARY: &str = "#F4F6FA";
pub const TEXT_SECONDARY: &str = "#9BA4B5";
pub const DANGER_RED: &str = "#E5484D";

// Isolated Linux Ricing Prototype Tokens (Matte Slate & Rose/Terracotta, zero glossy gradients).
pub const SLATE_BG: &str = "#2B303B";
pub const SLATE_ELEVATED: &str = "#323846";
pub const SLATE_SUNKEN: &str = "#232731";
pub const SLATE_BORDER: &str = "#3E4556";
pub const MUTED_ROSE: &str = "#8C646B";
pub const MATTE_TERRACOTTA: &str = "#C06C7A";
pub const PASTEL_SAGE: &str = "#9DC08B";
pub const PASTEL_BLUE: &str = "#8EA8C3";
pub const PASTEL_SAND: &str = "#E0B87A";
pub const SLATE_TEXT_PRIMARY: &str = "#E5E9F0";
pub const SLATE_TEXT_SECONDARY: &str = "#A3ACBE";

/// Isolated Matte Slate & Rose prototype stylesheet (additive; does not rewrite shell modules).
pub const RICING_PROTOTYPE_CSS: &str = r#"
.ricing-surface {
    background-color: #2B303B;
    color: #E5E9F0;
    font-family: "Cantarell", "Inter", "Noto Sans", sans-serif;
}
.ricing-card {
    background-color: #323846;
    border: 1px solid #3E4556;
    border-radius: 6px;
    padding: 12px 16px;
}
.ricing-panel {
    background-color: #232731;
    border: 1px solid #3E4556;
    border-radius: 6px;
}
.ricing-accent {
    background-color: #8C646B;
    color: #E5E9F0;
    border-radius: 6px;
    min-height: 48px;
    min-width: 48px;
}
.ricing-accent:active,
.ricing-accent.active {
    background-color: #C06C7A;
    color: #E5E9F0;
}
.ricing-surface switch:checked {
    background-color: #8C646B;
}
.ricing-surface scale trough highlight {
    background-color: #C06C7A;
}
.ricing-status-ok { color: #9DC08B; }
.ricing-status-info { color: #8EA8C3; }
.ricing-status-warn { color: #E0B87A; }
"#;

pub const SHELL_CSS: &str = r#"
window {
    background-color: transparent;
    color: #F4F6FA;
    font-family: "Cantarell", "Noto Sans", "DejaVu Sans", sans-serif;
}
.pure-obsidian {
    background-color: #0B0D12;
}
.home-wallpaper {
    background-color: #080C14;
}
.top-bar {
    background-color: transparent;
    padding: 4px 18px;
    font-size: 13px;
    font-weight: 600;
    color: #F4F6FA;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.75);
}
.home-clock-hour {
    font-size: 38px;
    font-weight: 600;
    color: #F4F6FA;
    text-shadow: 0 2px 8px rgba(0, 0, 0, 0.45);
}
.home-clock-min {
    font-size: 38px;
    font-weight: 600;
    color: #F5A623;
    text-shadow: 0 2px 8px rgba(0, 0, 0, 0.45);
}
.home-date-sub {
    font-size: 15px;
    font-weight: 500;
    color: #E2E8F0;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.55);
}
.gesture-bar {
    background-color: transparent;
    padding: 0px;
}
.gesture-pill {
    background-image: none;
    background-color: rgba(255, 255, 255, 0.92);
    border: none;
    border-radius: 999px;
    min-height: 5px;
    min-width: 132px;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.55);
}
.gesture-pill-active {
    background-color: #F5A623;
}
.clock-hour {
    font-size: 74px;
    font-weight: 700;
    color: #F4F6FA;
}
.clock-min {
    font-size: 74px;
    font-weight: 700;
    color: #F5A623;
}
.date-sub {
    font-size: 16px;
    font-weight: 500;
    color: #CBD5E1;
}
.home-search-pill {
    border-radius: 999px;
    background-color: rgba(21, 25, 34, 0.80);
    border: 1px solid rgba(255, 255, 255, 0.14);
    padding: 6px 18px;
    min-height: 48px;
}
.home-search-pill:active {
    border-color: #F5A623;
    background-color: rgba(26, 31, 44, 0.92);
}
.home-search-placeholder {
    font-size: 15px;
    font-weight: 500;
    color: #CBD5E1;
}
.search-pill-box {
    border-radius: 999px;
    background-color: #1A202E;
    border: 1px solid rgba(255, 255, 255, 0.12);
    padding: 4px 18px;
    min-height: 48px;
}
.search-pill-focused {
    border-color: #F5A623;
}
.search-pill-input {
    background: transparent;
    border: none;
    box-shadow: none;
    color: #F4F6FA;
    font-size: 15px;
    padding: 6px 4px;
    min-height: 36px;
}
.drawer-handle {
    background-color: rgba(244, 246, 250, 0.30);
    border-radius: 999px;
    min-width: 44px;
    min-height: 4px;
}
.search-pill {
    border-radius: 999px;
    background-color: #151922;
    border: 1px solid rgba(255, 255, 255, 0.08);
    color: #F4F6FA;
    padding: 12px 18px;
    font-size: 15px;
    min-height: 48px;
}
.search-pill:focus {
    border-color: #F5A623;
}
.squircle-tile {
    background: transparent;
    border: none;
    box-shadow: none;
    border-radius: 22px;
    padding: 6px 4px;
    min-width: 64px;
    min-height: 76px;
}
.squircle-tile:active {
    background-color: rgba(245, 166, 35, 0.18);
}
.icon-label {
    font-size: 12px;
    font-weight: 500;
    color: #F1F5F9;
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.75);
}
.pure-dock {
    background-color: transparent;
    border: none;
    padding: 6px 4px;
}
.drawer-bg {
    background-color: rgba(15, 19, 28, 0.96);
}
.recents-bg {
    background-color: rgba(12, 16, 24, 0.94);
}
.shade-scrim {
    background-color: rgba(5, 7, 12, 0.68);
}
.shade-panel {
    background-color: #111622;
    border-bottom: 1px solid rgba(255, 255, 255, 0.10);
    border-radius: 0px 0px 32px 32px;
    padding: 14px 18px 14px 18px;
}
.shade-hdr-time {
    font-size: 16px;
    font-weight: 700;
    color: #F4F6FA;
}
.shade-hdr-date {
    font-size: 13px;
    font-weight: 500;
    color: #9BA4B5;
}
.shade-bat-pill {
    background-color: #1C2333;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 999px;
    padding: 4px 12px;
    font-size: 12px;
    font-weight: 600;
    color: #E2E8F0;
}
.shade-notif-card {
    background-color: #1A2130;
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 22px;
    padding: 14px 18px;
}
.shade-notif-text {
    font-size: 13px;
    font-weight: 500;
    color: #9BA4B5;
}
.qs-circle {
    background-image: none;
    background-color: #1E2536;
    color: #F4F6FA;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 999px;
    min-width: 64px;
    min-height: 64px;
    padding: 0px;
}
.qs-circle-active {
    background-image: none;
    background-color: #F5A623;
    color: #0B0D12;
    border-color: #F5A623;
}
.qs-label {
    font-size: 12px;
    font-weight: 500;
    color: #E2E8F0;
}
.brightness-scale {
    min-height: 48px;
    padding: 0px;
}
.brightness-scale trough {
    min-height: 36px;
    border-radius: 999px;
    background-color: #222938;
    border: none;
}
.brightness-scale highlight {
    min-height: 36px;
    border-radius: 999px;
    background-color: #F5A623;
}
.brightness-scale slider {
    background-image: none;
    min-width: 36px;
    min-height: 36px;
    border-radius: 999px;
    background-color: #F5A623;
    border: 3px solid #FFF7E6;
    box-shadow: none;
}
.quick-strip {
    background-color: #151922;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 24px;
    padding: 16px;
}
.quick-tile {
    background-image: none;
    background-color: #1E2430;
    border: none;
    border-radius: 14px;
    padding: 10px 8px;
    color: #F4F6FA;
    font-size: 12px;
    font-weight: 600;
    min-height: 48px;
}
.quick-tile-active {
    background-image: none;
    background-color: #F5A623;
    color: #0B0D12;
}
.recent-card {
    background-color: #181F2E;
    border: 1px solid rgba(255, 255, 255, 0.11);
    border-radius: 28px;
    padding: 20px 18px;
}
.recent-card-active {
    border-color: rgba(245, 166, 35, 0.65);
}
.recent-card-header-title {
    font-size: 15px;
    font-weight: 700;
    color: #F4F6FA;
}
.recent-title {
    font-size: 18px;
    font-weight: 700;
    color: #F4F6FA;
}
.recent-sub {
    font-size: 12px;
    color: #9BA4B5;
}
.recent-pill-active {
    background-color: rgba(245, 166, 35, 0.20);
    color: #F5A623;
    border: 1px solid rgba(245, 166, 35, 0.50);
    border-radius: 999px;
    font-size: 11px;
    font-weight: 700;
    padding: 4px 12px;
}
.recent-pill-bg {
    background-color: rgba(255, 255, 255, 0.07);
    color: #CBD5E1;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
    padding: 4px 12px;
}
.recent-hint {
    font-size: 11px;
    color: rgba(155, 164, 181, 0.80);
}
.gold-pill {
    background-image: none;
    background-color: #F5A623;
    color: #0B0D12;
    border: none;
    border-radius: 999px;
    font-size: 14px;
    font-weight: 700;
    padding: 12px 28px;
    min-height: 48px;
}
.close-pill {
    background-image: none;
    background-color: rgba(229, 72, 77, 0.22);
    color: #FF7B80;
    border: 1px solid rgba(229, 72, 77, 0.45);
    border-radius: 999px;
    font-size: 13px;
    font-weight: 700;
    padding: 6px 14px;
    min-height: 48px;
    min-width: 48px;
}
.lock-bg {
    background-color: #080C14;
}
.lock-hint {
    font-size: 13px;
    font-weight: 600;
    color: rgba(244, 246, 250, 0.82);
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.65);
}
.lock-pill {
    background-color: rgba(245, 166, 35, 0.90);
    border-radius: 999px;
    min-width: 72px;
    min-height: 5px;
}
.lock-auth-card {
    background-color: rgba(21, 25, 34, 0.94);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 26px;
    padding: 22px 20px;
}
.lock-auth-title {
    font-size: 20px;
    font-weight: 700;
    color: #F4F6FA;
}
.lock-auth-user {
    font-size: 13px;
    font-weight: 600;
    color: #F5A623;
}
.lock-auth-entry {
    background-image: none;
    background-color: #0E131D;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 14px;
    color: #F4F6FA;
    caret-color: #F5A623;
    font-size: 16px;
    padding: 10px 14px;
    min-height: 48px;
}
.lock-auth-entry:focus {
    border-color: #F5A623;
}
.lock-auth-status {
    font-size: 13px;
    font-weight: 500;
    color: #CBD5E1;
}
.lock-auth-error {
    font-size: 13px;
    font-weight: 600;
    color: #FF7B80;
}
.lock-btn-primary {
    background-image: none;
    background-color: #F5A623;
    color: #0B0D12;
    border: none;
    border-radius: 14px;
    font-size: 15px;
    font-weight: 700;
    padding: 10px 18px;
    min-height: 48px;
}
.lock-btn-primary:disabled {
    background-color: rgba(245, 166, 35, 0.45);
    color: rgba(11, 13, 18, 0.70);
}
.lock-btn-secondary {
    background-image: none;
    background-color: #1E2430;
    color: #F4F6FA;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 14px;
    font-size: 15px;
    font-weight: 600;
    padding: 10px 18px;
    min-height: 48px;
}
.night-overlay {
    background-color: rgba(255, 145, 50, 0.22);
}
"#;

pub const APP_GTK4_CSS: &str = r#"
window {
    background-color: #0B0D12;
    color: #F4F6FA;
}
.pure-header {
    background-color: #0B0D12;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    padding: 12px 16px;
}
.pure-title {
    font-size: 22px;
    font-weight: 700;
    color: #F4F6FA;
}
.pure-card,
button.pure-card {
    background-image: none;
    background-color: #151922;
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 18px;
    padding: 14px 16px;
}
.pure-card-title {
    font-size: 15px;
    font-weight: 600;
    color: #F4F6FA;
}
.pure-card-sub {
    font-size: 12px;
    color: #9BA4B5;
}
.pure-tabbar {
    background-color: #12151E;
    border-top: 1px solid rgba(255, 255, 255, 0.07);
    padding: 6px 8px;
}
.pure-tab-btn {
    background: transparent;
    border: none;
    border-radius: 14px;
    padding: 8px 6px;
    color: #9BA4B5;
    font-size: 12px;
    font-weight: 600;
}
.pure-tab-btn.active {
    background-color: rgba(245, 166, 35, 0.16);
    color: #F5A623;
}
.calc-display {
    font-size: 44px;
    font-weight: 700;
    color: #F4F6FA;
    padding: 18px 20px;
}
.calc-expr {
    font-size: 18px;
    color: #9BA4B5;
    padding: 4px 20px;
}
.calc-key {
    background-color: #151922;
    color: #F4F6FA;
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 20px;
    font-size: 24px;
    font-weight: 600;
    min-height: 68px;
}
.calc-key-op {
    background-color: #1E2430;
    color: #F5A623;
}
.calc-key-eq {
    background-color: #F5A623;
    color: #0B0D12;
    font-weight: 800;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_contains_pardus_gold_and_obsidian() {
        assert!(SHELL_CSS.contains(OBSIDIAN_BG));
        assert!(SHELL_CSS.contains(PARDUS_GOLD));
        assert!(APP_GTK4_CSS.contains(PARDUS_GOLD));
    }
}
