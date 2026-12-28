use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use pardus_pure_core::apps::{AppEntry, DOCK_APPS, GRID_APPS};
use pardus_pure_core::icons::wallpaper_svg;

use crate::{
    init_layer, logical_display_size, make_rgba_window, render_svg_icon, render_svg_markup,
    render_svg_rect, ShellState,
};

const HOME_SEARCH_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="10.5" cy="10.5" r="6.5" fill="none" stroke="#F5A623" stroke-width="2.4"/>
  <line x1="15.5" y1="15.5" x2="20.5" y2="20.5" stroke="#F4F6FA" stroke-width="2.4" stroke-linecap="round"/>
</svg>"##;

pub struct HomeUi {
    pub home_win: gtk::Window,
    pub top_win: gtk::Window,
    pub top_eb: gtk::EventBox,
    pub lbl_top_time: gtk::Label,
    pub lbl_top_net: gtk::Label,
    pub lbl_top_bat: gtk::Label,
    pub lbl_hour: gtk::Label,
    pub lbl_min: gtk::Label,
    pub lbl_date: gtk::Label,
}

pub fn make_app_tile(
    app: AppEntry,
    icon_px: i32,
    show_label: bool,
    home_win: &gtk::Window,
    on_launched: Option<Rc<dyn Fn()>>,
) -> gtk::Button {
    let btn = gtk::Button::new();
    btn.style_context().add_class("squircle-tile");

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 6);
    vbox.set_halign(gtk::Align::Center);
    vbox.set_valign(gtk::Align::Center);

    let key = if !app.app_id_hint.is_empty() {
        app.app_id_hint
    } else {
        app.exec
    };
    let img = render_svg_icon(key, icon_px, 3);
    img.set_halign(gtk::Align::Center);
    vbox.pack_start(&img, false, false, 0);

    if show_label {
        let lbl = gtk::Label::new(Some(app.title));
        lbl.style_context().add_class("icon-label");
        lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
        lbl.set_max_width_chars(10);
        vbox.pack_start(&lbl, false, false, 0);
    }

    btn.add(&vbox);
    let hw = home_win.clone();
    btn.connect_clicked(move |_| {
        hw.set_layer(Layer::Bottom);
        if let Some(cb) = &on_launched {
            cb();
        }
        app.launch();
    });
    btn
}

pub fn build_home(
    state: &Rc<RefCell<ShellState>>,
    on_open_drawer: Rc<dyn Fn()>,
    on_open_search: Rc<dyn Fn()>,
) -> HomeUi {
    // Transparent Top Status Bar (Layer::Overlay, exclusive=28)
    let top_win = make_rgba_window();
    top_win.set_size_request(-1, 28);
    init_layer(
        &top_win,
        Layer::Overlay,
        &[(Edge::Top, true), (Edge::Left, true), (Edge::Right, true)],
        28,
        KeyboardMode::None,
        "pardus-pure-topbar",
    );

    let top_eb = gtk::EventBox::new();
    top_eb.set_visible_window(true);
    top_eb.add_events(
        gtk::gdk::EventMask::TOUCH_MASK
            | gtk::gdk::EventMask::POINTER_MOTION_MASK
            | gtk::gdk::EventMask::BUTTON_PRESS_MASK
            | gtk::gdk::EventMask::BUTTON_RELEASE_MASK,
    );
    let top_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    top_box.style_context().add_class("top-bar");
    let lbl_top_time = gtk::Label::new(Some("22:35"));
    let lbl_top_net = gtk::Label::new(Some(""));
    let lbl_top_bat = gtk::Label::new(Some("100%"));
    let wifi_ic =
        gtk::Image::from_icon_name(Some("network-wireless-symbolic"), gtk::IconSize::Menu);
    let bat_ic = gtk::Image::from_icon_name(Some("battery-full-symbolic"), gtk::IconSize::Menu);
    top_box.pack_start(&lbl_top_time, false, false, 0);
    top_box.pack_end(&lbl_top_bat, false, false, 0);
    top_box.pack_end(&bat_ic, false, false, 2);
    top_box.pack_end(&lbl_top_net, false, false, 6);
    top_box.pack_end(&wifi_ic, false, false, 0);
    top_eb.add(&top_box);
    top_win.add(&top_eb);

    // Home Screen on Layer::Bottom, exclusive_zone = -1 (full-bleed edge-to-edge Pixel vector wallpaper)
    let home_win = gtk::Window::new(gtk::WindowType::Toplevel);
    home_win.set_decorated(false);
    init_layer(
        &home_win,
        Layer::Bottom,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        -1,
        KeyboardMode::OnDemand,
        "pardus-pure-home",
    );

    let (logical_w, logical_h) = logical_display_size();
    let overlay = gtk::Overlay::new();
    overlay.style_context().add_class("home-wallpaper");

    let wallpaper_img = render_svg_rect(wallpaper_svg(), logical_w, logical_h, 3);
    wallpaper_img.set_halign(gtk::Align::Fill);
    wallpaper_img.set_valign(gtk::Align::Fill);
    overlay.add(&wallpaper_img);

    let home_content = gtk::Box::new(gtk::Orientation::Vertical, 10);
    home_content.set_margin_top(38);
    home_content.set_margin_bottom(56);
    home_content.set_margin_start(16);
    home_content.set_margin_end(16);
    home_content.set_vexpand(true);

    // Pixel At-a-Glance widget (Turkish date + sleek compact clock)
    let glance_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    glance_box.set_margin_top(10);
    glance_box.set_margin_start(6);

    let lbl_date = gtk::Label::new(Some("Çarşamba, 23 Aralık"));
    lbl_date.set_xalign(0.0);
    lbl_date.style_context().add_class("home-date-sub");

    let clock_row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let lbl_hour = gtk::Label::new(Some("22:"));
    lbl_hour.style_context().add_class("home-clock-hour");
    let lbl_min = gtk::Label::new(Some("35"));
    lbl_min.style_context().add_class("home-clock-min");
    clock_row.pack_start(&lbl_hour, false, false, 0);
    clock_row.pack_start(&lbl_min, false, false, 0);

    glance_box.pack_start(&lbl_date, false, false, 0);
    glance_box.pack_start(&clock_row, false, false, 0);
    home_content.pack_start(&glance_box, false, false, 0);

    // App Grid (4 columns, strictly disjoint from DOCK_APPS, circular Pixel icons)
    let grid_scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    grid_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    grid_scroll.set_vexpand(true);

    let flow = gtk::FlowBox::new();
    flow.set_valign(gtk::Align::Start);
    flow.set_min_children_per_line(4);
    flow.set_max_children_per_line(4);
    flow.set_homogeneous(true);
    flow.set_row_spacing(14);
    flow.set_column_spacing(8);
    flow.set_selection_mode(gtk::SelectionMode::None);
    flow.set_margin_top(18);

    let on_focus: Rc<dyn Fn()> = {
        let st = Rc::clone(state);
        Rc::new(move || {
            st.borrow_mut().home_layer_policy.on_app_focused();
        })
    };

    for &app in GRID_APPS {
        let btn = make_app_tile(app, 54, true, &home_win, Some(Rc::clone(&on_focus)));
        flow.add(&btn);
    }
    grid_scroll.add(&flow);
    home_content.pack_start(&grid_scroll, true, true, 4);

    // Bottom Dock (4 core apps floating over wallpaper) + Pixel Search Pill
    let dock = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    dock.set_homogeneous(true);
    dock.style_context().add_class("pure-dock");
    dock.style_context().add_class("ricing-dock");
    for &app in DOCK_APPS {
        let btn = make_app_tile(app, 54, false, &home_win, Some(Rc::clone(&on_focus)));
        dock.pack_start(&btn, true, true, 0);
    }

    let search_pill = gtk::Button::new();
    search_pill.style_context().add_class("home-search-pill");
    search_pill.style_context().add_class("ricing-search-pill");
    let sp_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    sp_row.set_valign(gtk::Align::Center);
    let sp_ic = render_svg_markup(HOME_SEARCH_SVG, 20, 3);
    let sp_lbl = gtk::Label::new(Some("Uygulama ara..."));
    sp_lbl.style_context().add_class("home-search-placeholder");
    sp_lbl.set_xalign(0.0);
    sp_row.pack_start(&sp_ic, false, false, 0);
    sp_row.pack_start(&sp_lbl, true, true, 0);
    search_pill.add(&sp_row);
    {
        let cb = Rc::clone(&on_open_search);
        search_pill.connect_clicked(move |_| cb());
    }

    let bottom_stack = gtk::Box::new(gtk::Orientation::Vertical, 10);
    bottom_stack.pack_start(&dock, false, false, 0);
    bottom_stack.pack_start(&search_pill, false, false, 0);
    home_content.pack_end(&bottom_stack, false, false, 0);

    overlay.add_overlay(&home_content);
    home_win.add(&overlay);

    // Swipe-up gesture on home_root opens App Drawer without blocking app tile taps
    let drag = gtk::GestureDrag::new(&overlay);
    drag.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let st = Rc::clone(state);
        drag.connect_drag_update(move |g, dx, dy| {
            if st.borrow().lock_visible {
                return;
            }
            if dy < -18.0 && (-dy) > dx.abs() * 1.25 {
                g.set_state(gtk::EventSequenceState::Claimed);
            }
        });
    }
    {
        let st = Rc::clone(state);
        let cb = Rc::clone(&on_open_drawer);
        drag.connect_drag_end(move |_, dx, dy| {
            if st.borrow().lock_visible {
                return;
            }
            if dy < -60.0 && (-dy) > dx.abs() * 1.15 {
                cb();
            }
        });
    }
    unsafe {
        home_win.set_data("home-drag-gesture", drag);
    }

    HomeUi {
        home_win,
        top_win,
        top_eb,
        lbl_top_time,
        lbl_top_net,
        lbl_top_bat,
        lbl_hour,
        lbl_min,
        lbl_date,
    }
}
