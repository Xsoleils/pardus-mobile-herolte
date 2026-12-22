//! Pardus Pure (Konsept 2) — Obsidyen & Pardus Altın (#F5A623) tasarım token'ları.

pub const OBSIDIAN_BG: &str = "#0B0D12";
pub const SURFACE_CARD: &str = "#151922";
pub const SURFACE_ELEVATED: &str = "#1E2430";
pub const PARDUS_GOLD: &str = "#F5A623";
pub const PARDUS_GOLD_DIM: &str = "#C48215";
pub const TEXT_PRIMARY: &str = "#F4F6FA";
pub const TEXT_SECONDARY: &str = "#9BA4B5";
pub const DANGER_RED: &str = "#E5484D";

pub const SHELL_CSS: &str = r#"
window {
    background-color: transparent;
    color: #F4F6FA;
    font-family: "Cantarell", "Noto Sans", "DejaVu Sans", sans-serif;
}
.pure-obsidian {
    background-color: #0B0D12;
    background-image: radial-gradient(circle at 82% 18%, rgba(245, 166, 35, 0.14), rgba(11, 13, 18, 0.0) 48%),
                      radial-gradient(circle at 15% 75%, rgba(36, 59, 85, 0.24), rgba(11, 13, 18, 0.0) 55%);
}
.top-bar {
    background-color: rgba(11, 13, 18, 0.82);
    padding: 4px 16px;
    font-size: 13px;
    font-weight: 600;
    color: #F4F6FA;
}
.gesture-bar {
    background-color: rgba(11, 13, 18, 0.88);
    padding: 4px 20px 8px 20px;
}
.gesture-pill-btn {
    background-image: none;
    background-color: rgba(244, 246, 250, 0.88);
    border: none;
    border-radius: 999px;
    min-height: 5px;
    min-width: 128px;
    padding: 0px;
    margin: 6px 0px;
}
.gesture-pill-btn:active {
    background-color: #F5A623;
}
.gesture-side-btn {
    background: transparent;
    border: none;
    box-shadow: none;
    color: rgba(244, 246, 250, 0.65);
    padding: 4px 14px;
    border-radius: 12px;
}
.gesture-side-btn:active {
    color: #F5A623;
    background-color: rgba(245, 166, 35, 0.14);
}
.clock-hour {
    font-size: 56px;
    font-weight: 700;
    color: #F4F6FA;
}
.clock-min {
    font-size: 56px;
    font-weight: 700;
    color: #F5A623;
}
.date-sub {
    font-size: 15px;
    font-weight: 500;
    color: #9BA4B5;
}
.search-pill {
    border-radius: 999px;
    background-color: #151922;
    border: 1px solid rgba(255, 255, 255, 0.08);
    color: #F4F6FA;
    padding: 10px 16px;
    font-size: 14px;
}
.search-pill:focus {
    border-color: #F5A623;
}
.squircle-tile {
    background: transparent;
    border: none;
    box-shadow: none;
    padding: 4px 2px;
}
.squircle-icon-bg {
    background-color: #151922;
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 18px;
    padding: 10px;
}
.squircle-tile:active .squircle-icon-bg {
    background-color: rgba(245, 166, 35, 0.18);
    border-color: #F5A623;
}
.icon-label {
    font-size: 11px;
    font-weight: 500;
    color: #E2E7F0;
}
.pure-dock {
    background-color: rgba(21, 25, 34, 0.92);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 26px;
    padding: 8px 10px;
}
.drawer-bg {
    background-color: rgba(11, 13, 18, 0.96);
}
.quick-strip {
    background-color: #151922;
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 20px;
    padding: 10px;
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
}
.quick-tile-active {
    background-image: none;
    background-color: #F5A623;
    color: #0B0D12;
}
.recent-card {
    background-color: #151922;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 20px;
    padding: 14px;
}
.recent-title {
    font-size: 15px;
    font-weight: 600;
    color: #F4F6FA;
}
.recent-sub {
    font-size: 12px;
    color: #9BA4B5;
}
.gold-pill {
    background-image: none;
    background-color: #F5A623;
    color: #0B0D12;
    border: none;
    border-radius: 999px;
    font-size: 14px;
    font-weight: 700;
    padding: 10px 26px;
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
