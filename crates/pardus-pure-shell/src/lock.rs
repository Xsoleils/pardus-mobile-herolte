use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer};

use pardus_pure_core::icons::{lock_emblem_svg, wallpaper_svg};

use crate::{init_layer, logical_display_size, render_svg_markup, render_svg_rect, ShellState};

const CHEVRON_UP_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <polyline points="6,15 12,9 18,15" fill="none" stroke="#F5A623" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub struct LockUi {
    pub win: gtk::Window,
    pub lbl_hour: gtk::Label,
    pub lbl_min: gtk::Label,
    pub lbl_date: gtk::Label,
    fixed: gtk::Fixed,
    content_box: gtk::Box,
    current_y: Rc<Cell<i32>>,
    anim_src: Rc<RefCell<Option<glib::SourceId>>>,
}

impl LockUi {
    pub fn show(&self, state: &Rc<RefCell<ShellState>>) {
        if let Some(id) = self.anim_src.borrow_mut().take() {
            id.remove();
        }
        self.current_y.set(0);
        self.fixed.move_(&self.content_box, 0, 0);
        state.borrow_mut().lock_visible = true;
        self.win.show_all();
    }
}

pub fn build_lock(state: &Rc<RefCell<ShellState>>) -> LockUi {
    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.set_decorated(false);
    init_layer(
        &win,
        Layer::Overlay,
        &[
            (Edge::Top, true),
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        -1,
        KeyboardMode::OnDemand,
        "pardus-pure-lock",
    );

    let (logical_w, logical_h) = logical_display_size();

    let overlay = gtk::Overlay::new();
    overlay.style_context().add_class("lock-bg");

    let wallpaper_img = render_svg_rect(wallpaper_svg(), logical_w, logical_h, 3);
    wallpaper_img.set_halign(gtk::Align::Fill);
    wallpaper_img.set_valign(gtk::Align::Fill);
    overlay.add(&wallpaper_img);

    let root_eb = gtk::EventBox::new();
    root_eb.set_visible_window(true);
    root_eb.add_events(
        gdk::EventMask::TOUCH_MASK
            | gdk::EventMask::POINTER_MOTION_MASK
            | gdk::EventMask::BUTTON_PRESS_MASK
            | gdk::EventMask::BUTTON_RELEASE_MASK,
    );

    let fixed = gtk::Fixed::new();
    fixed.set_hexpand(true);
    fixed.set_vexpand(true);

    let content_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    content_box.set_size_request(logical_w, logical_h);

    // Non-symbolic inline vector lock emblem
    let emblem = render_svg_markup(lock_emblem_svg(), 52, 3);
    emblem.set_halign(gtk::Align::Center);
    emblem.set_margin_top(64);

    let sp1 = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sp1.set_vexpand(true);

    // Iconic two-line stacked Pixel clock
    let clock_stack = gtk::Box::new(gtk::Orientation::Vertical, 0);
    clock_stack.set_halign(gtk::Align::Center);
    let lbl_hour = gtk::Label::new(Some("22"));
    lbl_hour.set_halign(gtk::Align::Center);
    lbl_hour.style_context().add_class("clock-hour");
    let lbl_min = gtk::Label::new(Some("35"));
    lbl_min.set_halign(gtk::Align::Center);
    lbl_min.style_context().add_class("clock-min");
    clock_stack.pack_start(&lbl_hour, false, false, 0);
    clock_stack.pack_start(&lbl_min, false, false, 0);

    let lbl_date = gtk::Label::new(Some("Salı, 22 Aralık"));
    lbl_date.set_halign(gtk::Align::Center);
    lbl_date.set_margin_top(6);
    lbl_date.style_context().add_class("date-sub");

    let sp2 = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sp2.set_vexpand(true);

    // Bottom swipe-up unlock hint
    let hint_box = gtk::Box::new(gtk::Orientation::Vertical, 8);
    hint_box.set_halign(gtk::Align::Center);
    hint_box.set_margin_bottom(52);
    let chevron = render_svg_markup(CHEVRON_UP_SVG, 24, 3);
    chevron.set_halign(gtk::Align::Center);
    let hint_lbl = gtk::Label::new(Some("Yukarı kaydırın"));
    hint_lbl.style_context().add_class("lock-hint");
    hint_lbl.set_halign(gtk::Align::Center);
    let pill = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    pill.style_context().add_class("lock-pill");
    pill.set_size_request(72, 5);
    pill.set_halign(gtk::Align::Center);
    hint_box.pack_start(&chevron, false, false, 0);
    hint_box.pack_start(&hint_lbl, false, false, 0);
    hint_box.pack_start(&pill, false, false, 2);

    content_box.pack_start(&emblem, false, false, 8);
    content_box.pack_start(&sp1, true, true, 0);
    content_box.pack_start(&clock_stack, false, false, 0);
    content_box.pack_start(&lbl_date, false, false, 0);
    content_box.pack_start(&sp2, true, true, 0);
    content_box.pack_end(&hint_box, false, false, 0);

    fixed.put(&content_box, 0, 0);
    root_eb.add(&fixed);
    overlay.add_overlay(&root_eb);
    win.add(&overlay);

    let current_y = Rc::new(Cell::new(0));
    let anim_src: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    // Finger-tracking swipe-up gesture with smooth 150ms cubic-out unlock/snap-back animation
    let drag = gtk::GestureDrag::new(&root_eb);
    {
        let fx = fixed.clone();
        let cb = content_box.clone();
        let cy = Rc::clone(&current_y);
        let anim = Rc::clone(&anim_src);
        drag.connect_drag_update(move |_, dx, dy| {
            if dy < 0.0 && (-dy) >= dx.abs() * 0.6 {
                if let Some(id) = anim.borrow_mut().take() {
                    id.remove();
                }
                let y = dy.clamp(-420.0, 0.0).round() as i32;
                cy.set(y);
                fx.move_(&cb, 0, y);
            }
        });
    }
    {
        let fx = fixed.clone();
        let cb = content_box.clone();
        let lw = win.clone();
        let cy = Rc::clone(&current_y);
        let anim = Rc::clone(&anim_src);
        let st = Rc::clone(state);
        drag.connect_drag_end(move |_, dx, dy| {
            if let Some(id) = anim.borrow_mut().take() {
                id.remove();
            }
            let start_y = cy.get();
            let unlocking = dy < -80.0 && (-dy) > dx.abs() * 1.1;
            let target_y = if unlocking { -logical_h } else { 0 };
            if start_y == target_y {
                if unlocking {
                    lw.hide();
                    st.borrow_mut().lock_visible = false;
                }
                return;
            }
            let start_time = Instant::now();
            let fx_c = fx.clone();
            let cb_c = cb.clone();
            let lw_c = lw.clone();
            let cy_c = Rc::clone(&cy);
            let anim_c = Rc::clone(&anim);
            let st_c = Rc::clone(&st);
            let id = glib::timeout_add_local(Duration::from_millis(16), move || {
                let t = ((start_time.elapsed().as_secs_f64() * 1000.0) / 150.0).clamp(0.0, 1.0);
                let eased = 1.0 - (1.0 - t).powi(3);
                let y = (start_y as f64 + (target_y - start_y) as f64 * eased).round() as i32;
                cy_c.set(y);
                fx_c.move_(&cb_c, 0, y);
                if t >= 1.0 {
                    *anim_c.borrow_mut() = None;
                    if unlocking {
                        lw_c.hide();
                        cy_c.set(0);
                        fx_c.move_(&cb_c, 0, 0);
                        st_c.borrow_mut().lock_visible = false;
                    }
                    return glib::ControlFlow::Break;
                }
                glib::ControlFlow::Continue
            });
            *anim.borrow_mut() = Some(id);
        });
    }
    {
        let fx = fixed.clone();
        let cb = content_box.clone();
        let cy = Rc::clone(&current_y);
        let anim = Rc::clone(&anim_src);
        drag.connect_cancel(move |_, _| {
            if let Some(id) = anim.borrow_mut().take() {
                id.remove();
            }
            cy.set(0);
            fx.move_(&cb, 0, 0);
        });
    }
    unsafe {
        win.set_data("lock-drag-gesture", drag);
    }

    LockUi {
        win,
        lbl_hour,
        lbl_min,
        lbl_date,
        fixed,
        content_box,
        current_y,
        anim_src,
    }
}
