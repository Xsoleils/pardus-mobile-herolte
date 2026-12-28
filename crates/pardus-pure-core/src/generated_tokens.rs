// @generated from design-system/design-tokens.json by scripts/generate_design_tokens.py
// Do not edit manually. Run `python3 scripts/generate_design_tokens.py` to regenerate.

pub const SLATE_BG: &str = "#2B303B";
pub const SLATE_ELEVATED: &str = "#323846";
pub const SLATE_SUNKEN: &str = "#232731";
pub const SLATE_BORDER: &str = "#3E4556";
pub const ACCENT_PRIMARY: &str = "#754F56";
pub const ACCENT_ACTIVE: &str = "#9C505D";
pub const MUTED_ROSE: &str = "#8C646B";
pub const MATTE_TERRACOTTA: &str = "#C06C7A";
pub const PASTEL_SAGE: &str = "#9DC08B";
pub const PASTEL_BLUE: &str = "#8EA8C3";
pub const PASTEL_SAND: &str = "#E0B87A";
pub const STATUS_DANGER: &str = "#F28B82";
pub const SLATE_TEXT_PRIMARY: &str = "#E5E9F0";
pub const SLATE_TEXT_SECONDARY: &str = "#A3ACBE";
pub const TEXT_ON_ACCENT: &str = "#FFFFFF";

pub const MIN_TOUCH_TARGET_PX: i32 = 48;
pub const RADIUS_CARD_PX: i32 = 8;
pub const RADIUS_CONTROL_PX: i32 = 6;

pub const RICING_GTK3_CSS: &str = r#"/* GENERATED FROM design-system/design-tokens.json — DO NOT EDIT BY HAND */
.ricing-surface {
    background-color: #2B303B;
    color: #E5E9F0;
    font-family: "Cantarell", "Inter", "Noto Sans", sans-serif;
    font-size: 15px;
}
.ricing-panel {
    background-color: #232731;
    border: 1px solid #3E4556;
    border-radius: 8px;
}
.ricing-card {
    background-color: #323846;
    border: 1px solid #3E4556;
    border-radius: 8px;
    padding: 12px 16px;
}
.ricing-title {
    color: #E5E9F0;
    font-size: 20px;
    font-weight: 700;
}
.ricing-heading {
    color: #E5E9F0;
    font-size: 16px;
    font-weight: 600;
}
.ricing-muted {
    color: #A3ACBE;
    font-size: 12px;
}
.ricing-button {
    background-image: none;
    background-color: #323846;
    color: #E5E9F0;
    border: 1px solid #3E4556;
    border-radius: 6px;
    min-height: 48px;
    min-width: 48px;
    padding: 8px 14px;
    font-weight: 600;
}
.ricing-button:active {
    background-color: #9C505D;
    color: #FFFFFF;
    border-color: #C06C7A;
}
.ricing-accent {
    background-image: none;
    background-color: #754F56;
    color: #FFFFFF;
    border: 1px solid #C06C7A;
    border-radius: 6px;
    min-height: 48px;
    min-width: 48px;
    padding: 8px 14px;
    font-weight: 600;
}
.ricing-accent:active,
.ricing-accent.active {
    background-color: #9C505D;
    color: #FFFFFF;
}
.ricing-status-ok { color: #9DC08B; }
.ricing-status-info { color: #8EA8C3; }
.ricing-status-warn { color: #E0B87A; }
.ricing-status-danger { color: #F28B82; }
/* GTK3-specific ricing rules (pardus-pure-shell) */
.home-wallpaper {
    background-color: #232731;
}
.home-clock-hour {
    color: #E5E9F0;
    font-size: 46px;
    font-weight: 700;
    text-shadow: none;
}
.home-clock-min {
    color: #C06C7A;
    font-size: 46px;
    font-weight: 700;
    text-shadow: none;
}
.home-date-sub {
    color: #A3ACBE;
    font-size: 15px;
    font-weight: 500;
    text-shadow: none;
}
.icon-label {
    color: #E5E9F0;
    font-size: 12px;
    font-weight: 500;
    text-shadow: none;
}
.ricing-dock {
    background-color: #232731;
    border: 1px solid #3E4556;
    border-radius: 8px;
    padding: 8px 10px;
}
.ricing-search-pill {
    background-image: none;
    background-color: #323846;
    border: 1px solid #3E4556;
    border-radius: 6px;
    min-height: 48px;
    padding: 6px 16px;
}
.home-search-placeholder {
    color: #A3ACBE;
}
.ricing-search-pill:active {
    border-color: #C06C7A;
    background-color: #232731;
}
/* Full-shell Matte Slate & Rose overrides (lock, drawer, shade, recents, nav) */
.squircle-tile:active {
    background-color: rgba(192, 108, 122, 0.22);
}
.gesture-pill-active {
    background-color: #C06C7A;
}
.clock-hour {
    color: #E5E9F0;
}
.clock-min {
    color: #C06C7A;
}
.date-sub {
    color: #A3ACBE;
}
.lock-bg {
    background-color: #232731;
}
.lock-hint {
    color: #A3ACBE;
    text-shadow: none;
}
.lock-pill {
    background-color: #C06C7A;
}
.lock-auth-card {
    background-color: #323846;
    border: 1px solid #3E4556;
    border-radius: 8px;
}
.lock-auth-title {
    color: #E5E9F0;
}
.lock-auth-user {
    color: #C06C7A;
}
.lock-auth-entry {
    background-color: #232731;
    border: 1px solid #3E4556;
    border-radius: 6px;
    color: #E5E9F0;
    caret-color: #C06C7A;
    min-height: 48px;
}
.lock-auth-entry:focus {
    border-color: #C06C7A;
}
.lock-auth-status {
    color: #A3ACBE;
}
.lock-auth-error {
    color: #F28B82;
}
.lock-btn-primary {
    background-color: #754F56;
    color: #FFFFFF;
    border: 1px solid #C06C7A;
    border-radius: 6px;
    min-height: 48px;
}
.lock-btn-primary:active {
    background-color: #9C505D;
}
.lock-btn-secondary {
    background-color: #232731;
    color: #E5E9F0;
    border: 1px solid #3E4556;
    border-radius: 6px;
    min-height: 48px;
}
.drawer-bg {
    background-color: rgba(35, 39, 49, 0.97);
}
.recents-bg {
    background-color: rgba(35, 39, 49, 0.96);
}
.shade-scrim {
    background-color: rgba(25, 28, 36, 0.72);
}
.shade-panel {
    background-color: #2B303B;
    border-bottom: 1px solid #3E4556;
    border-radius: 0px 0px 14px 14px;
}
.shade-hdr-time {
    color: #E5E9F0;
}
.shade-hdr-date, .shade-notif-text, .recent-sub {
    color: #A3ACBE;
}
.shade-bat-pill, .shade-notif-card {
    background-color: #323846;
    border: 1px solid #3E4556;
    border-radius: 8px;
}
.qs-circle {
    background-color: #323846;
    color: #E5E9F0;
    border: 1px solid #3E4556;
}
.qs-circle-active {
    background-color: #754F56;
    color: #FFFFFF;
    border-color: #C06C7A;
}
.brightness-scale trough {
    background-color: #232731;
}
.brightness-scale highlight {
    background-color: #C06C7A;
}
.brightness-scale slider {
    background-color: #754F56;
    border: 2px solid #E5E9F0;
}
.quick-strip {
    background-color: #232731;
    border: 1px solid #3E4556;
    border-radius: 8px;
}
.quick-tile {
    background-color: #323846;
    color: #E5E9F0;
    border: 1px solid #3E4556;
    border-radius: 6px;
    min-height: 48px;
}
.quick-tile-active {
    background-color: #754F56;
    color: #FFFFFF;
    border-color: #C06C7A;
}
.recent-card {
    background-color: #323846;
    border: 1px solid #3E4556;
    border-radius: 8px;
}
.recent-card-active {
    border-color: #C06C7A;
}
.recent-pill-active {
    background-color: #754F56;
    color: #FFFFFF;
    border: 1px solid #C06C7A;
}
.gold-pill {
    background-color: #754F56;
    color: #FFFFFF;
    border: 1px solid #C06C7A;
    border-radius: 6px;
    min-height: 48px;
}
.close-pill {
    background-color: #232731;
    color: #F28B82;
    border: 1px solid #F28B82;
    border-radius: 6px;
    min-height: 48px;
    min-width: 48px;
}
"#;

pub const RICING_GTK4_CSS: &str = r#"/* GENERATED FROM design-system/design-tokens.json — DO NOT EDIT BY HAND */
.ricing-surface {
    background-color: #2B303B;
    color: #E5E9F0;
    font-family: "Cantarell", "Inter", "Noto Sans", sans-serif;
    font-size: 15px;
}
.ricing-panel {
    background-color: #232731;
    border: 1px solid #3E4556;
    border-radius: 8px;
}
.ricing-card {
    background-color: #323846;
    border: 1px solid #3E4556;
    border-radius: 8px;
    padding: 12px 16px;
}
.ricing-title {
    color: #E5E9F0;
    font-size: 20px;
    font-weight: 700;
}
.ricing-heading {
    color: #E5E9F0;
    font-size: 16px;
    font-weight: 600;
}
.ricing-muted {
    color: #A3ACBE;
    font-size: 12px;
}
.ricing-button {
    background-image: none;
    background-color: #323846;
    color: #E5E9F0;
    border: 1px solid #3E4556;
    border-radius: 6px;
    min-height: 48px;
    min-width: 48px;
    padding: 8px 14px;
    font-weight: 600;
}
.ricing-button:active {
    background-color: #9C505D;
    color: #FFFFFF;
    border-color: #C06C7A;
}
.ricing-accent {
    background-image: none;
    background-color: #754F56;
    color: #FFFFFF;
    border: 1px solid #C06C7A;
    border-radius: 6px;
    min-height: 48px;
    min-width: 48px;
    padding: 8px 14px;
    font-weight: 600;
}
.ricing-accent:active,
.ricing-accent.active {
    background-color: #9C505D;
    color: #FFFFFF;
}
.ricing-status-ok { color: #9DC08B; }
.ricing-status-info { color: #8EA8C3; }
.ricing-status-warn { color: #E0B87A; }
.ricing-status-danger { color: #F28B82; }
/* GTK4-specific ricing rules (pardus-pure-settings & companion apps) */
.ricing-surface switch {
    min-height: 28px;
    min-width: 52px;
    background-color: #232731;
    border: 1px solid #3E4556;
    border-radius: 999px;
}
.ricing-surface switch:checked {
    background-color: #754F56;
    border-color: #C06C7A;
}
.ricing-surface scale trough {
    min-height: 10px;
    border-radius: 999px;
    background-color: #232731;
}
.ricing-surface scale trough highlight {
    background-color: #C06C7A;
    border-radius: 999px;
}
"#;
