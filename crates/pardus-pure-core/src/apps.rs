use crate::system::spawn_clean;

#[derive(Debug, Clone, Copy)]
pub struct AppEntry {
    pub title: &'static str,
    pub exec: &'static str,
    pub args: &'static [&'static str],
    pub icon: &'static str,
    pub app_id_hint: &'static str,
}

impl AppEntry {
    pub fn launch(&self) {
        spawn_clean(self.exec, self.args);
    }
}

pub const DOCK_APPS: &[AppEntry] = &[
    AppEntry {
        title: "Telefon",
        exec: "gnome-calls",
        args: &[],
        icon: "call-start-symbolic",
        app_id_hint: "org.gnome.Calls",
    },
    AppEntry {
        title: "Mesajlar",
        exec: "chatty",
        args: &[],
        icon: "mail-message-new-symbolic",
        app_id_hint: "sm.puri.Chatty",
    },
    AppEntry {
        title: "Tarayıcı",
        exec: "epiphany",
        args: &[],
        icon: "web-browser-symbolic",
        app_id_hint: "org.gnome.Epiphany",
    },
    AppEntry {
        title: "Ayarlar",
        exec: "pardus-pure-settings",
        args: &[],
        icon: "emblem-system-symbolic",
        app_id_hint: "tr.org.pardus.PureSettings",
    },
];

pub const GRID_APPS: &[AppEntry] = &[
    AppEntry {
        title: "Dosyalar",
        exec: "pardus-pure-files",
        args: &[],
        icon: "folder-symbolic",
        app_id_hint: "tr.org.pardus.PureFiles",
    },
    AppEntry {
        title: "Hesap",
        exec: "pardus-pure-calc",
        args: &[],
        icon: "accessories-calculator-symbolic",
        app_id_hint: "tr.org.pardus.PureCalc",
    },
    AppEntry {
        title: "Mağaza",
        exec: "pardus-software",
        args: &[],
        icon: "system-software-install-symbolic",
        app_id_hint: "pardus-software",
    },
    AppEntry {
        title: "Saatler",
        exec: "gnome-clocks",
        args: &[],
        icon: "alarm-symbolic",
        app_id_hint: "org.gnome.clocks",
    },
    AppEntry {
        title: "Takvim",
        exec: "gnome-calendar",
        args: &[],
        icon: "x-office-calendar-symbolic",
        app_id_hint: "org.gnome.Calendar",
    },
    AppEntry {
        title: "Kişiler",
        exec: "gnome-contacts",
        args: &[],
        icon: "contact-new-symbolic",
        app_id_hint: "org.gnome.Contacts",
    },
    AppEntry {
        title: "Galeri",
        exec: "eog",
        args: &[],
        icon: "image-x-generic-symbolic",
        app_id_hint: "org.gnome.eog",
    },
    AppEntry {
        title: "Konsol",
        exec: "kgx",
        args: &[],
        icon: "utilities-terminal-symbolic",
        app_id_hint: "org.gnome.Console",
    },
    AppEntry {
        title: "Hakkında",
        exec: "pardus-about",
        args: &[],
        icon: "dialog-information-symbolic",
        app_id_hint: "pardus-about",
    },
    AppEntry {
        title: "Hava",
        exec: "gapplication",
        args: &["launch", "org.gnome.Weather"],
        icon: "weather-clear-symbolic",
        app_id_hint: "org.gnome.Weather",
    },
    AppEntry {
        title: "Bilgisayarım",
        exec: "pardus-mycomputer",
        args: &[],
        icon: "computer-symbolic",
        app_id_hint: "tr.org.pardus.mycomputer",
    },
    AppEntry {
        title: "Güncelle",
        exec: "pardus-update",
        args: &[],
        icon: "software-update-available-symbolic",
        app_id_hint: "tr.org.pardus.update",
    },
];

pub const ALL_APPS: &[AppEntry] = &[
    DOCK_APPS[0],
    DOCK_APPS[1],
    DOCK_APPS[2],
    DOCK_APPS[3],
    GRID_APPS[0],
    GRID_APPS[1],
    GRID_APPS[2],
    GRID_APPS[3],
    GRID_APPS[4],
    GRID_APPS[5],
    GRID_APPS[6],
    GRID_APPS[7],
    GRID_APPS[8],
    GRID_APPS[9],
    GRID_APPS[10],
    GRID_APPS[11],
    AppEntry {
        title: "Güç",
        exec: "pardus-power-manager",
        args: &[],
        icon: "battery-full-symbolic",
        app_id_hint: "tr.org.pardus.power-manager",
    },
    AppEntry {
        title: "Sistem",
        exec: "gnome-control-center",
        args: &[],
        icon: "preferences-system-symbolic",
        app_id_hint: "org.gnome.Settings",
    },
    AppEntry {
        title: "Paket Kur",
        exec: "pardus-package-installer",
        args: &[],
        icon: "system-software-install-symbolic",
        app_id_hint: "tr.org.pardus.package-installer",
    },
    AppEntry {
        title: "Gece Işığı",
        exec: "pardus-night-light",
        args: &[],
        icon: "night-light-symbolic",
        app_id_hint: "tr.org.pardus.night-light",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::has_dedicated_icon;
    use std::collections::HashSet;

    #[test]
    fn grid_and_dock_are_populated() {
        assert_eq!(DOCK_APPS.len(), 4);
        assert!(GRID_APPS.len() >= 12);

        let dock_execs: HashSet<&str> = DOCK_APPS.iter().map(|a| a.exec).collect();
        let dock_titles: HashSet<&str> = DOCK_APPS.iter().map(|a| a.title).collect();
        for app in GRID_APPS {
            assert!(
                !dock_execs.contains(app.exec),
                "GRID_APPS must not repeat dock exec {}",
                app.exec
            );
            assert!(
                !dock_titles.contains(app.title),
                "GRID_APPS must not repeat dock title {}",
                app.title
            );
        }

        assert!(ALL_APPS.iter().any(|a| a.exec == "pardus-pure-settings"));
        assert!(ALL_APPS.iter().any(|a| a.exec == "pardus-pure-files"));
        assert!(ALL_APPS.iter().any(|a| a.exec == "pardus-pure-calc"));

        let all_hints: HashSet<&str> = ALL_APPS.iter().map(|a| a.app_id_hint).collect();
        assert_eq!(all_hints.len(), ALL_APPS.len());

        for app in ALL_APPS {
            assert!(
                has_dedicated_icon(app.app_id_hint) || has_dedicated_icon(app.exec),
                "Missing dedicated SVG icon for {}",
                app.title
            );
        }
    }
}
