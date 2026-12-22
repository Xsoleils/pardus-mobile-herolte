//! Pardus Pure Dosyalar — Native Rust + GTK4 touch-first mobile Files app.

use gtk4::gdk;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Label, Orientation,
    ScrolledWindow,
};
use pardus_pure_core::theme::APP_GTK4_CSS;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

fn populate_dir(list: &GtkBox, path_lbl: &Label, current: &Rc<RefCell<PathBuf>>) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    let dir = current.borrow().clone();
    path_lbl.set_text(&dir.display().to_string());

    let mut entries: Vec<(bool, String, PathBuf)> = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for item in rd.flatten() {
            let p = item.path();
            let name = item.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let is_dir = p.is_dir();
            entries.push((is_dir, name, p));
        }
    }
    entries.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });

    if entries.is_empty() {
        let empty = Label::new(Some("Bu klasör boş"));
        empty.add_css_class("pure-card-sub");
        empty.set_margin_top(24);
        list.append(&empty);
        return;
    }

    for (is_dir, name, full_path) in entries {
        let btn = Button::new();
        btn.add_css_class("pure-card");
        let row = GtkBox::new(Orientation::Horizontal, 12);
        let badge = gtk4::Image::from_icon_name(if is_dir {
            "folder-symbolic"
        } else {
            "text-x-generic-symbolic"
        });
        badge.set_pixel_size(22);
        let lbl = Label::new(Some(&name));
        lbl.set_xalign(0.0);
        lbl.set_hexpand(true);
        lbl.add_css_class("pure-card-title");
        row.append(&badge);
        row.append(&lbl);
        btn.set_child(Some(&row));

        if is_dir {
            let list_c = list.clone();
            let lbl_c = path_lbl.clone();
            let cur_c = Rc::clone(current);
            btn.connect_clicked(move |_| {
                *cur_c.borrow_mut() = full_path.clone();
                populate_dir(&list_c, &lbl_c, &cur_c);
            });
        }
        list.append(&btn);
    }
}

fn build_ui(app: &Application) {
    let provider = CssProvider::new();
    provider.load_from_data(APP_GTK4_CSS);
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/pardus".into());
    let current = Rc::new(RefCell::new(PathBuf::from(&home)));

    let root = GtkBox::new(Orientation::Vertical, 0);

    let hdr = GtkBox::new(Orientation::Horizontal, 10);
    hdr.add_css_class("pure-header");
    let btn_up = Button::with_label("←");
    btn_up.add_css_class("pure-tab-btn");
    let title_col = GtkBox::new(Orientation::Vertical, 2);
    title_col.set_hexpand(true);
    let title = Label::new(Some("Dosyalar"));
    title.set_xalign(0.0);
    title.add_css_class("pure-title");
    let path_lbl = Label::new(Some(&home));
    path_lbl.set_xalign(0.0);
    path_lbl.add_css_class("pure-card-sub");
    title_col.append(&title);
    title_col.append(&path_lbl);
    hdr.append(&btn_up);
    hdr.append(&title_col);
    root.append(&hdr);

    let list = GtkBox::new(Orientation::Vertical, 8);
    list.set_margin_top(12);
    list.set_margin_bottom(12);
    list.set_margin_start(14);
    list.set_margin_end(14);
    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&list));
    root.append(&scroll);

    // Quick category bottom tabs
    let tabbar = GtkBox::new(Orientation::Horizontal, 6);
    tabbar.set_homogeneous(true);
    tabbar.add_css_class("pure-tabbar");

    let shortcuts = [
        ("Ev", PathBuf::from(&home)),
        (
            "İndirilenler",
            PathBuf::from(format!("{home}/İndirilenler")),
        ),
        ("Resimler", PathBuf::from(format!("{home}/Resimler"))),
        ("Kök", PathBuf::from("/")),
    ];
    for (name, target) in shortcuts {
        let b = Button::with_label(name);
        b.add_css_class("pure-tab-btn");
        let list_c = list.clone();
        let lbl_c = path_lbl.clone();
        let cur_c = Rc::clone(&current);
        let fallback_home = home.clone();
        b.connect_clicked(move |_| {
            let dest = if target.exists() {
                target.clone()
            } else {
                PathBuf::from(&fallback_home)
            };
            *cur_c.borrow_mut() = dest;
            populate_dir(&list_c, &lbl_c, &cur_c);
        });
        tabbar.append(&b);
    }
    root.append(&tabbar);

    {
        let list_c = list.clone();
        let lbl_c = path_lbl.clone();
        let cur_c = Rc::clone(&current);
        btn_up.connect_clicked(move |_| {
            let parent = cur_c.borrow().parent().map(|p| p.to_path_buf());
            if let Some(p) = parent {
                *cur_c.borrow_mut() = p;
                populate_dir(&list_c, &lbl_c, &cur_c);
            }
        });
    }

    populate_dir(&list, &path_lbl, &current);

    let win = ApplicationWindow::builder()
        .application(app)
        .title("Pardus Dosyalar")
        .decorated(false)
        .default_width(480)
        .default_height(780)
        .child(&root)
        .build();
    win.present();
}

fn main() {
    let app = Application::builder()
        .application_id("tr.org.pardus.PureFiles")
        .build();
    app.connect_activate(build_ui);
    app.run();
}
