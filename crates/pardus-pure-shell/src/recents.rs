use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use pardus_pure_core::icons::has_dedicated_icon;
use pardus_pure_core::toplevel::{ToplevelCmd, ToplevelController};

use crate::{init_layer, logical_display_size, make_rgba_window, render_svg_icon, ShellState};

const CARD_W: i32 = 316;
const CARD_H: i32 = 430;
const SLOT_H: i32 = 490;
const CARD_REST_Y: i32 = 36;

pub struct RecentsUi {
    pub win: gtk::Window,
    outer_fixed: gtk::Fixed,
    panel_box: gtk::Box,
    cards_row: gtk::Box,
    scroll: gtk::ScrolledWindow,
    toplevels: ToplevelController,
    home_win: gtk::Window,
    open_anim_src: Rc<RefCell<Option<glib::SourceId>>>,
}

impl RecentsUi {
    fn cancel_open_anim(&self) {
        if let Some(id) = self.open_anim_src.borrow_mut().take() {
            id.remove();
        }
    }

    pub fn open(&self, state: &Rc<RefCell<ShellState>>) {
        self.cancel_open_anim();
        self.rebuild(state);
        self.scroll.hadjustment().set_value(0.0);
        self.outer_fixed.move_(&self.panel_box, 0, 80);
        state.borrow_mut().recents_visible = true;
        self.win.show_all();

        let start_time = Instant::now();
        let fx = self.outer_fixed.clone();
        let pb = self.panel_box.clone();
        let anim_slot = Rc::clone(&self.open_anim_src);
        let id = glib::timeout_add_local(Duration::from_millis(16), move || {
            let t = ((start_time.elapsed().as_secs_f64() * 1000.0) / 150.0).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            let y = (80.0 * (1.0 - eased)).round() as i32;
            fx.move_(&pb, 0, y);
            if t >= 1.0 {
                *anim_slot.borrow_mut() = None;
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
        *self.open_anim_src.borrow_mut() = Some(id);
    }

    pub fn close(&self, state: &Rc<RefCell<ShellState>>) {
        self.cancel_open_anim();
        self.outer_fixed.move_(&self.panel_box, 0, 0);
        self.win.hide();
        state.borrow_mut().recents_visible = false;
    }

    pub fn rebuild(&self, state: &Rc<RefCell<ShellState>>) {
        rebuild_recents(
            &self.cards_row,
            &self.toplevels,
            &self.win,
            &self.home_win,
            state,
        );
    }
}

fn resolve_icon_key<'a>(app_id: &'a str, title: &'a str) -> &'a str {
    if has_dedicated_icon(app_id) {
        app_id
    } else if has_dedicated_icon(title) {
        title
    } else if !app_id.is_empty() {
        app_id
    } else {
        title
    }
}

fn rebuild_recents(
    cards_row: &gtk::Box,
    toplevels: &ToplevelController,
    recents_win: &gtk::Window,
    home_win: &gtk::Window,
    state: &Rc<RefCell<ShellState>>,
) {
    for child in cards_row.children() {
        cards_row.remove(&child);
    }

    let wins = toplevels.list();
    if wins.is_empty() {
        let empty_wrap = gtk::Box::new(gtk::Orientation::Vertical, 8);
        empty_wrap.set_valign(gtk::Align::Center);
        empty_wrap.set_halign(gtk::Align::Center);
        empty_wrap.set_size_request(360, SLOT_H);

        let empty = gtk::Label::new(Some("Açık uygulama yok"));
        empty.style_context().add_class("date-sub");
        empty.set_halign(gtk::Align::Center);
        empty_wrap.pack_start(&empty, false, false, 0);

        cards_row.pack_start(&empty_wrap, true, true, 0);
        cards_row.show_all();
        return;
    }

    for w in wins {
        let slot = gtk::Fixed::new();
        slot.set_size_request(CARD_W, SLOT_H);

        let card_eb = gtk::EventBox::new();
        card_eb.set_visible_window(true);
        card_eb.add_events(
            gdk::EventMask::TOUCH_MASK
                | gdk::EventMask::POINTER_MOTION_MASK
                | gdk::EventMask::BUTTON_PRESS_MASK
                | gdk::EventMask::BUTTON_RELEASE_MASK,
        );
        card_eb.set_size_request(CARD_W, CARD_H);

        let card_outer = gtk::Box::new(gtk::Orientation::Vertical, 10);
        card_outer.set_size_request(CARD_W, CARD_H);

        let icon_key = resolve_icon_key(&w.app_id, &w.title);
        let title_str = if w.title.is_empty() {
            if w.app_id.is_empty() {
                "Uygulama".to_string()
            } else {
                w.app_id.clone()
            }
        } else {
            w.title.clone()
        };

        // Pixel Overview floating card header: mini circular icon + app title + status pill
        let hdr_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        hdr_row.set_margin_start(4);
        hdr_row.set_margin_end(4);
        let mini_icon = render_svg_icon(icon_key, 32, 3);
        let hdr_title = gtk::Label::new(Some(&title_str));
        hdr_title.set_xalign(0.0);
        hdr_title
            .style_context()
            .add_class("recent-card-header-title");
        hdr_title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        hdr_title.set_max_width_chars(16);

        let status_lbl = gtk::Label::new(Some(if w.activated { "Aktif" } else { "Arka Planda" }));
        status_lbl.style_context().add_class(if w.activated {
            "recent-pill-active"
        } else {
            "recent-pill-bg"
        });
        hdr_row.pack_start(&mini_icon, false, false, 0);
        hdr_row.pack_start(&hdr_title, true, true, 0);
        hdr_row.pack_end(&status_lbl, false, false, 0);

        // Elevated Pixel Overview card body (no fake thumbnails)
        let card = gtk::Box::new(gtk::Orientation::Vertical, 16);
        card.set_vexpand(true);
        card.style_context().add_class("recent-card");
        if w.activated {
            card.style_context().add_class("recent-card-active");
        }

        let center_box = gtk::Box::new(gtk::Orientation::Vertical, 14);
        center_box.set_valign(gtk::Align::Center);
        center_box.set_halign(gtk::Align::Center);
        center_box.set_vexpand(true);

        let icon_img = render_svg_icon(icon_key, 104, 3);
        icon_img.set_halign(gtk::Align::Center);
        center_box.pack_start(&icon_img, false, false, 0);

        let lbl_t = gtk::Label::new(Some(&title_str));
        lbl_t.set_halign(gtk::Align::Center);
        lbl_t.set_justify(gtk::Justification::Center);
        lbl_t.style_context().add_class("recent-title");
        lbl_t.set_ellipsize(gtk::pango::EllipsizeMode::End);
        lbl_t.set_max_width_chars(20);
        center_box.pack_start(&lbl_t, false, false, 0);

        if !w.app_id.is_empty() {
            let lbl_s = gtk::Label::new(Some(&w.app_id));
            lbl_s.set_halign(gtk::Align::Center);
            lbl_s.style_context().add_class("recent-sub");
            lbl_s.set_ellipsize(gtk::pango::EllipsizeMode::End);
            lbl_s.set_max_width_chars(26);
            center_box.pack_start(&lbl_s, false, false, 0);
        }

        card.pack_start(&center_box, true, true, 0);

        let hint = gtk::Label::new(Some("Açmak için dokun • Yukarı kaydırarak kapat"));
        hint.set_halign(gtk::Align::Center);
        hint.style_context().add_class("recent-hint");
        card.pack_end(&hint, false, false, 0);

        card_outer.pack_start(&hdr_row, false, false, 0);
        card_outer.pack_start(&card, true, true, 0);

        card_eb.add(&card_outer);
        slot.put(&card_eb, 0, CARD_REST_Y);

        // Gesture arbitration on card:
        // - Horizontal drag left unclaimed so ScrolledWindow scrolls horizontally
        // - Vertical swipe-up claims sequence, tracks upward movement, animates fly-off & closes on dy < -75
        // - Tap activates window and hides recents
        let drag = gtk::GestureDrag::new(&card_eb);
        drag.set_propagation_phase(gtk::PropagationPhase::Capture);
        {
            let sl = slot.clone();
            let ce = card_eb.clone();
            drag.connect_drag_update(move |g, dx, dy| {
                if dx.abs() > 16.0 && dx.abs() > dy.abs() {
                    return;
                }
                if dy < -18.0 && (-dy) > dx.abs() * 1.25 {
                    g.set_state(gtk::EventSequenceState::Claimed);
                    let y = (CARD_REST_Y as f64 + dy).clamp(-320.0, CARD_REST_Y as f64) as i32;
                    sl.move_(&ce, 0, y);
                }
            });
        }
        {
            let sl = slot.clone();
            let ce = card_eb.clone();
            let tc = toplevels.clone();
            let cr = cards_row.clone();
            let rw = recents_win.clone();
            let hw = home_win.clone();
            let st = Rc::clone(state);
            let id = w.id;
            drag.connect_drag_end(move |_, dx, dy| {
                if dy < -75.0 && (-dy) > dx.abs() * 1.1 {
                    let start_y = (CARD_REST_Y as f64 + dy).clamp(-320.0, CARD_REST_Y as f64);
                    let start_time = Instant::now();
                    let sl_a = sl.clone();
                    let ce_a = ce.clone();
                    let tc_a = tc.clone();
                    let cr_a = cr.clone();
                    let rw_a = rw.clone();
                    let hw_a = hw.clone();
                    let st_a = Rc::clone(&st);
                    glib::timeout_add_local(Duration::from_millis(16), move || {
                        let t =
                            ((start_time.elapsed().as_secs_f64() * 1000.0) / 120.0).clamp(0.0, 1.0);
                        let y = (start_y + (-520.0 - start_y) * t).round() as i32;
                        sl_a.move_(&ce_a, 0, y);
                        if t >= 1.0 {
                            tc_a.send(ToplevelCmd::Close(id));
                            let tc2 = tc_a.clone();
                            let cr2 = cr_a.clone();
                            let rw2 = rw_a.clone();
                            let hw2 = hw_a.clone();
                            let st2 = Rc::clone(&st_a);
                            glib::timeout_add_local_once(Duration::from_millis(120), move || {
                                rebuild_recents(&cr2, &tc2, &rw2, &hw2, &st2);
                            });
                            return glib::ControlFlow::Break;
                        }
                        glib::ControlFlow::Continue
                    });
                } else if dx.abs() < 12.0 && dy.abs() < 12.0 {
                    hw.set_layer(Layer::Bottom);
                    {
                        let mut s = st.borrow_mut();
                        s.home_layer_policy.on_app_focused();
                        s.recents_visible = false;
                    }
                    tc.send(ToplevelCmd::Activate(id));
                    rw.hide();
                } else {
                    sl.move_(&ce, 0, CARD_REST_Y);
                }
            });
        }
        {
            let sl = slot.clone();
            let ce = card_eb.clone();
            drag.connect_cancel(move |_, _| {
                sl.move_(&ce, 0, CARD_REST_Y);
            });
        }
        unsafe {
            card_eb.set_data("recents-card-drag", drag);
        }

        cards_row.pack_start(&slot, false, false, 0);
    }

    cards_row.show_all();
}

pub fn build_recents(
    toplevels: &ToplevelController,
    home_win: &gtk::Window,
    state: &Rc<RefCell<ShellState>>,
) -> RecentsUi {
    let win = make_rgba_window();
    init_layer(
        &win,
        Layer::Top,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        0,
        KeyboardMode::OnDemand,
        "pardus-pure-recents",
    );

    let (logical_w, logical_h) = logical_display_size();
    let panel_h = (logical_h - 76).max(400);

    let backdrop_eb = gtk::EventBox::new();
    backdrop_eb.set_visible_window(true);
    backdrop_eb.style_context().add_class("recents-bg");

    let outer_fixed = gtk::Fixed::new();
    outer_fixed.set_hexpand(true);
    outer_fixed.set_vexpand(true);

    let panel_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
    panel_box.set_size_request(logical_w, panel_h);

    let hdr = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    hdr.set_margin_top(14);
    hdr.set_margin_start(22);
    hdr.set_margin_end(22);
    let lbl_rec = gtk::Label::new(Some("Son Uygulamalar"));
    lbl_rec.set_xalign(0.0);
    lbl_rec.style_context().add_class("recent-title");
    hdr.pack_start(&lbl_rec, true, true, 0);
    panel_box.pack_start(&hdr, false, false, 0);

    let scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
    scroll.set_kinetic_scrolling(true);
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);

    let cards_row = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    cards_row.set_margin_start(28);
    cards_row.set_margin_end(28);
    cards_row.set_valign(gtk::Align::Center);
    scroll.add(&cards_row);
    panel_box.pack_start(&scroll, true, true, 0);

    let btn_clear_all = gtk::Button::with_label("Tümünü temizle");
    btn_clear_all.style_context().add_class("gold-pill");
    btn_clear_all.set_halign(gtk::Align::Center);
    btn_clear_all.set_margin_bottom(14);
    {
        let tc = toplevels.clone();
        let cr = cards_row.clone();
        let rw = win.clone();
        let hw = home_win.clone();
        let st = Rc::clone(state);
        btn_clear_all.connect_clicked(move |_| {
            tc.send(ToplevelCmd::CloseAll);
            let tc2 = tc.clone();
            let cr2 = cr.clone();
            let rw2 = rw.clone();
            let hw2 = hw.clone();
            let st2 = Rc::clone(&st);
            glib::timeout_add_local_once(Duration::from_millis(200), move || {
                rebuild_recents(&cr2, &tc2, &rw2, &hw2, &st2);
            });
        });
    }
    panel_box.pack_end(&btn_clear_all, false, false, 0);
    outer_fixed.put(&panel_box, 0, 0);
    backdrop_eb.add(&outer_fixed);
    win.add(&backdrop_eb);

    // Tapping empty backdrop (outside any card) closes recents
    let backdrop_tap = gtk::GestureMultiPress::new(&backdrop_eb);
    backdrop_tap.set_propagation_phase(gtk::PropagationPhase::Bubble);
    {
        let rw = win.clone();
        let st = Rc::clone(state);
        let cr = cards_row.clone();
        let be = backdrop_eb.clone();
        backdrop_tap.connect_released(move |_, _, x, y| {
            let mut inside_card = false;
            for child in cr.children() {
                if !child.is::<gtk::Fixed>() {
                    continue;
                }
                if let Some((cx, cy)) = child.translate_coordinates(&be, 0, 0) {
                    let alloc = child.allocation();
                    if x >= f64::from(cx)
                        && x <= f64::from(cx + alloc.width())
                        && y >= f64::from(cy + CARD_REST_Y)
                        && y <= f64::from(cy + CARD_REST_Y + CARD_H)
                    {
                        inside_card = true;
                        break;
                    }
                }
            }
            if !inside_card {
                rw.hide();
                st.borrow_mut().recents_visible = false;
            }
        });
    }
    unsafe {
        win.set_data("recents-backdrop-tap", backdrop_tap);
    }

    RecentsUi {
        win,
        outer_fixed,
        panel_box,
        cards_row,
        scroll,
        toplevels: toplevels.clone(),
        home_win: home_win.clone(),
        open_anim_src: Rc::new(RefCell::new(None)),
    }
}
