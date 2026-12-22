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
        title: "Ayarlar",
        exec: "pardus-pure-settings",
        args: &[],
        icon: "preferences-system-symbolic",
        app_id_hint: "tr.org.pardus.PureSettings",
    },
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
        title: "Tarayıcı",
        exec: "epiphany",
        args: &[],
        icon: "web-browser-symbolic",
        app_id_hint: "org.gnome.Epiphany",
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
        title: "Telefon",
        exec: "gnome-calls",
        args: &[],
        icon: "call-start-symbolic",
        app_id_hint: "org.gnome.Calls",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_dock_are_populated() {
        assert_eq!(DOCK_APPS.len(), 4);
        assert!(GRID_APPS.len() >= 12);
        assert!(GRID_APPS.iter().any(|a| a.exec == "pardus-pure-settings"));
        assert!(GRID_APPS.iter().any(|a| a.exec == "pardus-pure-files"));
        assert!(GRID_APPS.iter().any(|a| a.exec == "pardus-pure-calc"));
    }
}
