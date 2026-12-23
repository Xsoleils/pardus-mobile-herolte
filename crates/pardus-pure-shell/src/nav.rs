use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer};

use crate::{init_layer, make_rgba_window};

pub struct NavUi {
    pub win: gtk::Window,
}

pub fn build_nav(on_home: Rc<dyn Fn()>, on_recents: Rc<dyn Fn()>) -> NavUi {
    let win = make_rgba_window();
    win.set_size_request(-1, 48);
    init_layer(
        &win,
        Layer::Overlay,
        &[
            (Edge::Bottom, true),
            (Edge::Left, true),
            (Edge::Right, true),
        ],
        48,
        KeyboardMode::None,
        "pardus-pure-gesture",
    );

    let nav_eb = gtk::EventBox::new();
    nav_eb.set_visible_window(true);
    nav_eb.add_events(
        gdk::EventMask::TOUCH_MASK
            | gdk::EventMask::POINTER_MOTION_MASK
            | gdk::EventMask::BUTTON_PRESS_MASK
            | gdk::EventMask::BUTTON_RELEASE_MASK,
    );
    nav_eb.style_context().add_class("gesture-bar");
    nav_eb.set_size_request(-1, 48);

    let pill = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    pill.style_context().add_class("gesture-pill");
    pill.set_size_request(132, 5);
    pill.set_halign(gtk::Align::Center);
    pill.set_valign(gtk::Align::Center);

    nav_eb.add(&pill);
    win.add(&nav_eb);

    let hold_timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
    let hold_armed = Rc::new(Cell::new(false));
    let hold_triggered = Rc::new(Cell::new(false));
    let last_dy = Rc::new(Cell::new(0.0_f64));
    let last_dx = Rc::new(Cell::new(0.0_f64));

    let drag = gtk::GestureDrag::new(&nav_eb);
    {
        let timer_slot = Rc::clone(&hold_timer);
        let armed = Rc::clone(&hold_armed);
        let triggered = Rc::clone(&hold_triggered);
        let dy_cell = Rc::clone(&last_dy);
        let dx_cell = Rc::clone(&last_dx);
        let p = pill.clone();
        drag.connect_drag_begin(move |_, _, _| {
            if let Some(id) = timer_slot.borrow_mut().take() {
                id.remove();
            }
            armed.set(false);
            triggered.set(false);
            dy_cell.set(0.0);
            dx_cell.set(0.0);
            p.style_context().add_class("gesture-pill-active");
        });
    }
    {
        let timer_slot = Rc::clone(&hold_timer);
        let armed = Rc::clone(&hold_armed);
        let triggered = Rc::clone(&hold_triggered);
        let dy_cell = Rc::clone(&last_dy);
        let dx_cell = Rc::clone(&last_dx);
        let p = pill.clone();
        let recents_cb = Rc::clone(&on_recents);
        drag.connect_drag_update(move |_, dx, dy| {
            dx_cell.set(dx);
            dy_cell.set(dy);
            if !armed.get() && !triggered.get() && dy <= -24.0 && (-dy) > dx.abs() * 1.1 {
                armed.set(true);
                let dy_c = Rc::clone(&dy_cell);
                let dx_c = Rc::clone(&dx_cell);
                let trig_c = Rc::clone(&triggered);
                let slot_c = Rc::clone(&timer_slot);
                let p_c = p.clone();
                let cb_c = Rc::clone(&recents_cb);
                let id = glib::timeout_add_local_once(Duration::from_millis(320), move || {
                    *slot_c.borrow_mut() = None;
                    let cur_dy = dy_c.get();
                    let cur_dx = dx_c.get();
                    if cur_dy < -32.0 && (-cur_dy) > cur_dx.abs() * 1.1 {
                        trig_c.set(true);
                        p_c.style_context().remove_class("gesture-pill-active");
                        cb_c();
                    }
                });
                *timer_slot.borrow_mut() = Some(id);
            }
        });
    }
    {
        let timer_slot = Rc::clone(&hold_timer);
        let armed = Rc::clone(&hold_armed);
        let triggered = Rc::clone(&hold_triggered);
        let p = pill.clone();
        let home_cb = Rc::clone(&on_home);
        drag.connect_drag_end(move |_, dx, dy| {
            if let Some(id) = timer_slot.borrow_mut().take() {
                id.remove();
            }
            armed.set(false);
            p.style_context().remove_class("gesture-pill-active");
            if !triggered.get() && dy < -28.0 && (-dy) > dx.abs() * 1.1 {
                home_cb();
            }
        });
    }
    {
        let timer_slot = Rc::clone(&hold_timer);
        let armed = Rc::clone(&hold_armed);
        let p = pill.clone();
        drag.connect_cancel(move |_, _| {
            if let Some(id) = timer_slot.borrow_mut().take() {
                id.remove();
            }
            armed.set(false);
            p.style_context().remove_class("gesture-pill-active");
        });
    }

    unsafe {
        win.set_data("nav-drag-gesture", drag);
    }

    NavUi { win }
}
