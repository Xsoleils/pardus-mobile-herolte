//! Architectural Matte Slate SVG icons (64x64 viewBox, uniform rx=14) and geometric wallpaper.
//! Symbolic icons are strictly reserved for the top status bar and quick settings shade.

const WALLPAPER_PIXEL_DARK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 853" preserveAspectRatio="xMidYMid slice">
  <rect width="480" height="853" fill="#232731"/>
  <!-- Architectural matte slate stepped planes -->
  <polygon points="0,150 480,75 480,853 0,853" fill="#2B303B"/>
  <polygon points="0,335 480,415 480,853 0,853" fill="#262B35"/>
  <polygon points="0,635 480,585 480,853 0,853" fill="#1F232C"/>
  <!-- Subtle structural grid & muted rose architectural hairline -->
  <line x1="0" y1="150" x2="480" y2="75" stroke="#3E4556" stroke-width="1.2"/>
  <line x1="0" y1="335" x2="480" y2="415" stroke="#3E4556" stroke-width="1"/>
  <line x1="0" y1="635" x2="480" y2="585" stroke="#3E4556" stroke-width="1"/>
  <line x1="36" y1="0" x2="36" y2="853" stroke="#323846" stroke-width="1"/>
  <line x1="444" y1="0" x2="444" y2="853" stroke="#323846" stroke-width="1"/>
  <line x1="36" y1="144" x2="210" y2="117" stroke="#C06C7A" stroke-width="2" stroke-linecap="round"/>
</svg>"##;

const ICON_PHONE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <path d="M22.5 18.5c-1.5 0-3 1.2-3.3 2.8-.6 3.8.6 9 5.2 15.1 4.6 6.1 9.8 8.5 13.7 8.9 1.6.2 3.1-1.1 3.5-2.7l.9-3.9c.3-1.2-.4-2.5-1.7-2.9l-4.5-1.3c-1.1-.3-2.3.1-2.9 1l-1.4 1.8c-2.8-1.5-5.5-4.3-7.1-7.4l2-1.3c1-.6 1.5-1.8 1.2-2.9l-1.2-4.6c-.3-1.3-1.4-2.3-2.7-2.4l-1.7-.2z" fill="none" stroke="#9DC08B" stroke-width="2.6" stroke-linejoin="round"/>
</svg>"##;

const ICON_MESSAGES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <path d="M18 22c0-2.8 2.2-5 5-5h18c2.8 0 5 2.2 5 5v14c0 2.8-2.2 5-5 5H28l-7.5 6c-.6.5-1.5.1-1.5-.7V41h-1V22z" fill="none" stroke="#8EA8C3" stroke-width="2.6" stroke-linejoin="round"/>
  <circle cx="26" cy="29" r="2.1" fill="#E5E9F0"/>
  <circle cx="32" cy="29" r="2.1" fill="#C06C7A"/>
  <circle cx="38" cy="29" r="2.1" fill="#E5E9F0"/>
</svg>"##;

const ICON_BROWSER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <circle cx="32" cy="32" r="16" fill="none" stroke="#8EA8C3" stroke-width="2.6"/>
  <polygon points="40,22 35,35 24,42 29,29" fill="none" stroke="#E5E9F0" stroke-width="2.2" stroke-linejoin="round"/>
  <polygon points="40,22 35,35 29,29" fill="#C06C7A"/>
</svg>"##;

const ICON_SETTINGS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <circle cx="32" cy="32" r="7.5" fill="none" stroke="#C06C7A" stroke-width="2.6"/>
  <path d="M32 16v4M32 44v4M16 32h4M44 32h4M20.7 20.7l2.8 2.8M40.5 40.5l2.8 2.8M43.3 20.7l-2.8 2.8M23.5 40.5l-2.8 2.8" stroke="#E5E9F0" stroke-width="2.6" stroke-linecap="round"/>
  <circle cx="32" cy="32" r="12.5" fill="none" stroke="#E5E9F0" stroke-width="2.2"/>
</svg>"##;

const ICON_FILES: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <path d="M16 22c0-2.2 1.8-4 4-4h8l3.5 4H44c2.2 0 4 1.8 4 4v18c0 2.2-1.8 4-4 4H20c-2.2 0-4-1.8-4-4V22z" fill="none" stroke="#E0B87A" stroke-width="2.6" stroke-linejoin="round"/>
  <line x1="16" y1="28" x2="48" y2="28" stroke="#E5E9F0" stroke-width="2"/>
</svg>"##;

const ICON_CALC: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <rect x="19" y="16" width="26" height="32" rx="4" fill="none" stroke="#E5E9F0" stroke-width="2.4"/>
  <line x1="23" y1="23" x2="41" y2="23" stroke="#8EA8C3" stroke-width="2.8" stroke-linecap="round"/>
  <circle cx="25" cy="31" r="2" fill="#E5E9F0"/>
  <circle cx="32" cy="31" r="2" fill="#E5E9F0"/>
  <circle cx="25" cy="38" r="2" fill="#E5E9F0"/>
  <circle cx="32" cy="38" r="2" fill="#E5E9F0"/>
  <rect x="37" y="29" width="4" height="11" rx="2" fill="#C06C7A"/>
</svg>"##;

const ICON_STORE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <path d="M24 24v-3a8 8 0 0 1 16 0v3" fill="none" stroke="#C06C7A" stroke-width="2.6" stroke-linecap="round"/>
  <rect x="18" y="24" width="28" height="22" rx="4" fill="none" stroke="#E5E9F0" stroke-width="2.5"/>
  <path d="M27 35l3.5 3.5 6.5-7" fill="none" stroke="#9DC08B" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

const ICON_CLOCKS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <circle cx="32" cy="32" r="15.5" fill="none" stroke="#E5E9F0" stroke-width="2.6"/>
  <path d="M32 23v9l6.5 4" fill="none" stroke="#C06C7A" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

const ICON_CALENDAR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <rect x="17" y="19" width="30" height="27" rx="4" fill="none" stroke="#E5E9F0" stroke-width="2.5"/>
  <line x1="17" y1="27" x2="47" y2="27" stroke="#C06C7A" stroke-width="2.5"/>
  <line x1="25" y1="15" x2="25" y2="21" stroke="#E5E9F0" stroke-width="2.5" stroke-linecap="round"/>
  <line x1="39" y1="15" x2="39" y2="21" stroke="#E5E9F0" stroke-width="2.5" stroke-linecap="round"/>
  <circle cx="26" cy="34" r="2" fill="#8EA8C3"/>
  <circle cx="32" cy="34" r="2" fill="#8EA8C3"/>
  <circle cx="38" cy="34" r="2" fill="#C06C7A"/>
</svg>"##;

const ICON_CONTACTS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <circle cx="32" cy="25" r="6.5" fill="none" stroke="#E5E9F0" stroke-width="2.6"/>
  <path d="M19 45c1.5-6.5 6.8-10 13-10s11.5 3.5 13 10" fill="none" stroke="#9DC08B" stroke-width="2.6" stroke-linecap="round"/>
</svg>"##;

const ICON_GALLERY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <rect x="17" y="19" width="30" height="26" rx="4" fill="none" stroke="#E5E9F0" stroke-width="2.5"/>
  <circle cx="25" cy="27" r="2.8" fill="#E0B87A"/>
  <path d="M19 41l8.5-8.5 5.5 5 5-6 7 9.5" fill="none" stroke="#8EA8C3" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

const ICON_CONSOLE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <rect x="16" y="18" width="32" height="28" rx="4" fill="#232731" stroke="#3E4556" stroke-width="1.8"/>
  <path d="M22 27l6 5-6 5" fill="none" stroke="#9DC08B" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>
  <line x1="32" y1="37" x2="42" y2="37" stroke="#C06C7A" stroke-width="2.8" stroke-linecap="round"/>
</svg>"##;

const ICON_ABOUT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <circle cx="32" cy="32" r="15.5" fill="none" stroke="#8EA8C3" stroke-width="2.6"/>
  <circle cx="32" cy="24.5" r="2.2" fill="#C06C7A"/>
  <line x1="32" y1="30" x2="32" y2="41" stroke="#E5E9F0" stroke-width="2.8" stroke-linecap="round"/>
</svg>"##;

const ICON_WEATHER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <circle cx="38.5" cy="25.5" r="6" fill="none" stroke="#E0B87A" stroke-width="2.4"/>
  <path d="M22 41h19a6.5 6.5 0 0 0 .8-12.9A8.5 8.5 0 0 0 25.5 29a6 6 0 0 0-3.5 12z" fill="#323846" stroke="#E5E9F0" stroke-width="2.5" stroke-linejoin="round"/>
</svg>"##;

const ICON_MYCOMPUTER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <rect x="17" y="19" width="30" height="20" rx="3" fill="none" stroke="#E5E9F0" stroke-width="2.5"/>
  <line x1="32" y1="39" x2="32" y2="45" stroke="#8EA8C3" stroke-width="2.5"/>
  <line x1="24" y1="45" x2="40" y2="45" stroke="#C06C7A" stroke-width="2.6" stroke-linecap="round"/>
</svg>"##;

const ICON_UPDATE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <circle cx="32" cy="32" r="15.5" fill="none" stroke="#9DC08B" stroke-width="2.5"/>
  <path d="M32 39V25M26 31l6-6 6 6" fill="none" stroke="#E5E9F0" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

const ICON_POWER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <path d="M34 17L22 34h10l-2 13 12-17H32z" fill="none" stroke="#E0B87A" stroke-width="2.5" stroke-linejoin="round"/>
</svg>"##;

const ICON_SYSTEM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <line x1="20" y1="24" x2="44" y2="24" stroke="#E5E9F0" stroke-width="2.5" stroke-linecap="round"/>
  <circle cx="28" cy="24" r="3.5" fill="#C06C7A"/>
  <line x1="20" y1="34" x2="44" y2="34" stroke="#E5E9F0" stroke-width="2.5" stroke-linecap="round"/>
  <circle cx="38" cy="34" r="3.5" fill="#8EA8C3"/>
  <line x1="20" y1="44" x2="44" y2="44" stroke="#E5E9F0" stroke-width="2.5" stroke-linecap="round"/>
  <circle cx="25" cy="44" r="3.5" fill="#9DC08B"/>
</svg>"##;

const ICON_PACKAGE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <polygon points="32,16 46,24 46,40 32,48 18,40 18,24" fill="none" stroke="#E5E9F0" stroke-width="2.5" stroke-linejoin="round"/>
  <path d="M18 24l14 8 14-8M32 32v16" fill="none" stroke="#E0B87A" stroke-width="2.2"/>
</svg>"##;

const ICON_NIGHTLIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <path d="M39 20a13 13 0 1 0 5 22 10.5 10.5 0 0 1-5-22z" fill="none" stroke="#E0B87A" stroke-width="2.6" stroke-linejoin="round"/>
</svg>"##;

const ICON_FALLBACK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="2" y="2" width="60" height="60" rx="14" fill="#323846"/>
  <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="13.5" fill="none" stroke="#3E4556" stroke-width="1.5"/>
  <rect x="20" y="20" width="10" height="10" rx="2.5" fill="none" stroke="#E5E9F0" stroke-width="2.2"/>
  <rect x="34" y="20" width="10" height="10" rx="2.5" fill="none" stroke="#C06C7A" stroke-width="2.2"/>
  <rect x="20" y="34" width="10" height="10" rx="2.5" fill="none" stroke="#8EA8C3" stroke-width="2.2"/>
  <rect x="34" y="34" width="10" height="10" rx="2.5" fill="none" stroke="#9DC08B" stroke-width="2.2"/>
</svg>"##;

const LOCK_EMBLEM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <circle cx="32" cy="32" r="28" fill="#323846" stroke="#C06C7A" stroke-width="2"/>
  <path d="M23 29v-5a9 9 0 0 1 18 0v5" fill="none" stroke="#E5E9F0" stroke-width="3" stroke-linecap="round"/>
  <rect x="19" y="29" width="26" height="20" rx="5" fill="#754F56" stroke="#C06C7A" stroke-width="1.5"/>
  <circle cx="32" cy="38" r="2.6" fill="#FFFFFF"/>
  <rect x="30.8" y="39" width="2.4" height="5" rx="1.2" fill="#FFFFFF"/>
</svg>"##;

fn turkish_lowercase(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            'İ' => out.push('i'),
            'I' => out.push('ı'),
            _ => out.extend(ch.to_lowercase()),
        }
    }
    out
}

fn match_icon_svg(key: &str) -> Option<&'static str> {
    let k = turkish_lowercase(key.trim());
    if k.is_empty() {
        return None;
    }
    if k.contains("calls") || k == "telefon" {
        Some(ICON_PHONE)
    } else if k.contains("chatty") || k == "mesajlar" {
        Some(ICON_MESSAGES)
    } else if k.contains("epiphany") || k == "tarayıcı" || k == "tarayici" {
        Some(ICON_BROWSER)
    } else if k.contains("puresettings") || k.contains("pure-settings") || k == "ayarlar" {
        Some(ICON_SETTINGS)
    } else if k.contains("purefiles") || k.contains("pure-files") || k == "dosyalar" {
        Some(ICON_FILES)
    } else if k.contains("purecalc") || k.contains("pure-calc") || k == "hesap" {
        Some(ICON_CALC)
    } else if k.contains("software") || k == "mağaza" || k == "magaza" {
        Some(ICON_STORE)
    } else if k.contains("clocks") || k == "saatler" {
        Some(ICON_CLOCKS)
    } else if k.contains("calendar") || k == "takvim" {
        Some(ICON_CALENDAR)
    } else if k.contains("contacts") || k == "kişiler" || k == "kisiler" {
        Some(ICON_CONTACTS)
    } else if k.contains("eog") || k == "galeri" {
        Some(ICON_GALLERY)
    } else if k.contains("console") || k == "kgx" || k == "konsol" {
        Some(ICON_CONSOLE)
    } else if k.contains("pardus-about") || k.contains("pardus.about") || k == "hakkında" {
        Some(ICON_ABOUT)
    } else if k.contains("weather") || k == "hava" {
        Some(ICON_WEATHER)
    } else if k.contains("mycomputer") || k == "bilgisayarım" {
        Some(ICON_MYCOMPUTER)
    } else if k.contains("pardus-update") || k.contains("pardus.update") || k == "güncelle" {
        Some(ICON_UPDATE)
    } else if k.contains("power-manager") || k == "güç" {
        Some(ICON_POWER)
    } else if k.contains("control-center") || k.contains("gnome.settings") || k == "sistem" {
        Some(ICON_SYSTEM)
    } else if k.contains("package-installer") || k == "paket kur" {
        Some(ICON_PACKAGE)
    } else if k.contains("night-light") || k == "gece ışığı" {
        Some(ICON_NIGHTLIGHT)
    } else {
        None
    }
}

pub fn app_icon_svg(key: &str) -> &'static str {
    match_icon_svg(key).unwrap_or(ICON_FALLBACK)
}

pub fn has_dedicated_icon(key: &str) -> bool {
    match_icon_svg(key).is_some()
}

pub fn lock_emblem_svg() -> &'static str {
    LOCK_EMBLEM
}

pub fn wallpaper_svg() -> &'static str {
    WALLPAPER_PIXEL_DARK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_valid_svgs_and_cover_core_apps() {
        for key in [
            "org.gnome.Calls",
            "sm.puri.Chatty",
            "org.gnome.Epiphany",
            "tr.org.pardus.PureSettings",
            "tr.org.pardus.PureFiles",
            "tr.org.pardus.PureCalc",
            "org.gnome.Weather",
            "kgx",
        ] {
            assert!(has_dedicated_icon(key), "missing icon for {key}");
            let svg = app_icon_svg(key);
            assert!(svg.contains("<svg") && svg.contains("viewBox=\"0 0 64 64\""));
        }
        assert!(!has_dedicated_icon("unknown.external.app"));
        assert!(app_icon_svg("unknown.external.app").contains("<svg"));
        assert!(lock_emblem_svg().contains("<svg"));
        assert!(wallpaper_svg().contains("viewBox=\"0 0 480 853\""));
    }
}
