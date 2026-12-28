use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer};

use pardus_pure_core::apps::ALL_APPS;
use pardus_pure_core::system::set_osk_visible_async as set_osk_visible;

use crate::home::make_app_tile;
use crate::{init_layer, logical_display_size, make_rgba_window, render_svg_markup, ShellState};

const SEARCH_VECTOR_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="10.5" cy="10.5" r="6.5" fill="none" stroke="#C06C7A" stroke-width="2.4"/>
  <line x1="15.5" y1="15.5" x2="20.5" y2="20.5" stroke="#E5E9F0" stroke-width="2.4" stroke-linecap="round"/>
</svg>"##;

fn tr_lower(s: &str) -> String {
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

pub struct DrawerUi {
    pub win: gtk::Window,
    fixed: gtk::Fixed,
    panel: gtk::Box,
    search_box: gtk::Box,
    search_entry: gtk::Entry,
    scroll: gtk::ScrolledWindow,
    current_y: Rc<Cell<i32>>,
    closed_y: i32,
    anim_src: Rc<RefCell<Option<glib::SourceId>>>,
}

impl DrawerUi {
    fn cancel_anim(&self) {
        if let Some(id) = self.anim_src.borrow_mut().take() {
            id.remove();
        }
    }

    fn animate_to(
        &self,
        target_y: i32,
        duration_ms: f64,
        hide_on_finish: bool,
        state: &Rc<RefCell<ShellState>>,
    ) {
        self.cancel_anim();
        let start_y = self.current_y.get();
        if start_y == target_y {
            if hide_on_finish {
                self.win.hide();
                state.borrow_mut().drawer_visible = false;
            }
            return;
        }

        let start_time = Instant::now();
        let fixed = self.fixed.clone();
        let panel = self.panel.clone();
        let cur_y = Rc::clone(&self.current_y);
        let win = self.win.clone();
        let st = Rc::clone(state);
        let anim_slot = Rc::clone(&self.anim_src);

        let id = glib::timeout_add_local(Duration::from_millis(16), move || {
            let elapsed = start_time.elapsed().as_secs_f64() * 1000.0;
            let t = (elapsed / duration_ms).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            let y = (start_y as f64 + (target_y - start_y) as f64 * eased).round() as i32;
            cur_y.set(y);
            fixed.move_(&panel, 0, y);

            if t >= 1.0 {
                *anim_slot.borrow_mut() = None;
                if hide_on_finish {
                    win.hide();
                    cur_y.set(0);
                    fixed.move_(&panel, 0, 0);
                    st.borrow_mut().drawer_visible = false;
                }
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
        *self.anim_src.borrow_mut() = Some(id);
    }

    pub fn open(&self, state: &Rc<RefCell<ShellState>>) {
        self.cancel_anim();
        self.search_entry.set_text("");
        self.search_box
            .style_context()
            .remove_class("search-pill-focused");
        self.scroll.vadjustment().set_value(0.0);
        self.current_y.set(self.closed_y);
        self.fixed.move_(&self.panel, 0, self.closed_y);
        state.borrow_mut().drawer_visible = true;
        self.win.show_all();
        self.win.set_focus(None::<&gtk::Widget>);
        self.animate_to(0, 150.0, false, state);
    }

    pub fn open_for_search(&self, state: &Rc<RefCell<ShellState>>) {
        self.open(state);
        self.search_entry.grab_focus();
        self.search_box
            .style_context()
            .add_class("search-pill-focused");
        set_osk_visible(true);
    }

    pub fn close(&self, state: &Rc<RefCell<ShellState>>) {
        self.cancel_anim();
        self.current_y.set(0);
        self.fixed.move_(&self.panel, 0, 0);
        self.win.hide();
        state.borrow_mut().drawer_visible = false;
        set_osk_visible(false);
    }
}

pub fn build_drawer(home_win: &gtk::Window, state: &Rc<RefCell<ShellState>>) -> DrawerUi {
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
        "pardus-pure-drawer",
    );

    let (logical_w, logical_h) = logical_display_size();
    let panel_h = (logical_h - 76).max(400);
    let closed_y = panel_h.min(260);

    let fixed = gtk::Fixed::new();
    fixed.set_hexpand(true);
    fixed.set_vexpand(true);

    let panel = gtk::Box::new(gtk::Orientation::Vertical, 12);
    panel.style_context().add_class("drawer-bg");
    panel.set_size_request(logical_w, panel_h);
    {
        let last_alloc = Rc::new(Cell::new((logical_w, panel_h)));
        let pn = panel.clone();
        fixed.connect_size_allocate(move |_, alloc| {
            let w = alloc.width();
            let h = alloc.height();
            if w > 0 && h > 0 && last_alloc.get() != (w, h) {
                last_alloc.set((w, h));
                pn.set_size_request(w, h);
            }
        });
    }

    let inner = gtk::Box::new(gtk::Orientation::Vertical, 12);
    inner.set_margin_top(14);
    inner.set_margin_bottom(14);
    inner.set_margin_start(16);
    inner.set_margin_end(16);
    inner.set_vexpand(true);

    // Subtle Pixel drag handle
    let handle = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    handle.style_context().add_class("drawer-handle");
    handle.set_halign(gtk::Align::Center);
    handle.set_size_request(44, 4);
    inner.pack_start(&handle, false, false, 2);

    // Search bar pill (non-symbolic vector icon + GTK Entry)
    let search_box = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    search_box.style_context().add_class("search-pill-box");
    let search_ic = render_svg_markup(SEARCH_VECTOR_SVG, 20, 3);
    let search_entry = gtk::Entry::new();
    search_entry.set_placeholder_text(Some("Uygulamalarda ara"));
    search_entry.style_context().add_class("search-pill-input");
    search_entry.set_hexpand(true);
    search_entry.set_has_frame(false);
    search_box.pack_start(&search_ic, false, false, 0);
    search_box.pack_start(&search_entry, true, true, 0);
    inner.pack_start(&search_box, false, false, 4);

    let tap_search = gtk::GestureMultiPress::new(&search_box);
    tap_search.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let e = search_entry.clone();
        let sb = search_box.clone();
        tap_search.connect_pressed(move |_, _, _, _| {
            e.grab_focus();
            sb.style_context().add_class("search-pill-focused");
            set_osk_visible(true);
        });
    }
    unsafe {
        win.set_data("drawer-search-tap", tap_search);
    }
    {
        let sb = search_box.clone();
        search_entry.connect_focus_in_event(move |_, _| {
            sb.style_context().add_class("search-pill-focused");
            set_osk_visible(true);
            glib::Propagation::Proceed
        });
    }
    {
        let sb = search_box.clone();
        search_entry.connect_focus_out_event(move |_, _| {
            sb.style_context().remove_class("search-pill-focused");
            glib::Propagation::Proceed
        });
    }

    // All Apps Grid
    let scroll = gtk::ScrolledWindow::new(gtk::Adjustment::NONE, gtk::Adjustment::NONE);
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_kinetic_scrolling(true);
    scroll.set_vexpand(true);

    let flow = gtk::FlowBox::new();
    flow.set_valign(gtk::Align::Start);
    flow.set_min_children_per_line(4);
    flow.set_max_children_per_line(4);
    flow.set_homogeneous(true);
    flow.set_row_spacing(14);
    flow.set_column_spacing(8);
    flow.set_selection_mode(gtk::SelectionMode::None);
    flow.set_margin_top(6);

    let current_y = Rc::new(Cell::new(0));
    let anim_src: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    let w_close = win.clone();
    let st_close = Rc::clone(state);
    let anim_launch = Rc::clone(&anim_src);
    let on_launch: Rc<dyn Fn()> = Rc::new(move || {
        if let Some(id) = anim_launch.borrow_mut().take() {
            id.remove();
        }
        w_close.hide();
        st_close.borrow_mut().drawer_visible = false;
        set_osk_visible(false);
    });

    let mut tiles: Vec<(String, String, gtk::Button)> = Vec::new();
    for &app in ALL_APPS {
        let btn = make_app_tile(app, 54, true, home_win, Some(Rc::clone(&on_launch)));
        flow.add(&btn);
        tiles.push((tr_lower(app.title), tr_lower(app.exec), btn));
    }

    search_entry.connect_changed(move |entry| {
        let q = tr_lower(entry.text().trim());
        for (title, exec, btn) in &tiles {
            if let Some(parent) = btn.parent() {
                if q.is_empty() || title.contains(&q) || exec.contains(&q) {
                    parent.show();
                } else {
                    parent.hide();
                }
            }
        }
    });

    scroll.add(&flow);
    inner.pack_start(&scroll, true, true, 0);
    panel.pack_start(&inner, true, true, 0);
    fixed.put(&panel, 0, 0);
    win.add(&fixed);

    // Swipe-down gesture on drawer panel tracks finger & dismisses drawer ONLY when scrolled to top
    let drag = gtk::GestureDrag::new(&panel);
    drag.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let sc = scroll.clone();
        let fx = fixed.clone();
        let pn = panel.clone();
        let cy = Rc::clone(&current_y);
        let anim = Rc::clone(&anim_src);
        drag.connect_drag_update(move |g, dx, dy| {
            if sc.vadjustment().value() <= 1.0 && dy > 8.0 && dy > dx.abs() * 1.25 {
                g.set_state(gtk::EventSequenceState::Claimed);
                if let Some(id) = anim.borrow_mut().take() {
                    id.remove();
                }
                let y = dy.clamp(0.0, 520.0).round() as i32;
                cy.set(y);
                fx.move_(&pn, 0, y);
            }
        });
    }
    {
        let sc = scroll.clone();
        let fx = fixed.clone();
        let pn = panel.clone();
        let cy = Rc::clone(&current_y);
        let anim = Rc::clone(&anim_src);
        let w = win.clone();
        let st = Rc::clone(state);
        drag.connect_drag_end(move |_, dx, dy| {
            if sc.vadjustment().value() <= 1.0 && dy > 60.0 && dy > dx.abs() * 1.15 {
                if let Some(id) = anim.borrow_mut().take() {
                    id.remove();
                }
                let start_y = cy.get();
                let start_time = Instant::now();
                let fx_c = fx.clone();
                let pn_c = pn.clone();
                let cy_c = Rc::clone(&cy);
                let w_c = w.clone();
                let st_c = Rc::clone(&st);
                let anim_c = Rc::clone(&anim);
                set_osk_visible(false);
                let id = glib::timeout_add_local(Duration::from_millis(16), move || {
                    let t = ((start_time.elapsed().as_secs_f64() * 1000.0) / 140.0).clamp(0.0, 1.0);
                    let eased = 1.0 - (1.0 - t).powi(3);
                    let y = (start_y as f64 + (closed_y - start_y) as f64 * eased).round() as i32;
                    cy_c.set(y);
                    fx_c.move_(&pn_c, 0, y);
                    if t >= 1.0 {
                        *anim_c.borrow_mut() = None;
                        w_c.hide();
                        cy_c.set(0);
                        fx_c.move_(&pn_c, 0, 0);
                        st_c.borrow_mut().drawer_visible = false;
                        return glib::ControlFlow::Break;
                    }
                    glib::ControlFlow::Continue
                });
                *anim.borrow_mut() = Some(id);
            } else if cy.get() > 0 {
                cy.set(0);
                fx.move_(&pn, 0, 0);
            }
        });
    }
    {
        let fx = fixed.clone();
        let pn = panel.clone();
        let cy = Rc::clone(&current_y);
        drag.connect_cancel(move |_, _| {
            cy.set(0);
            fx.move_(&pn, 0, 0);
        });
    }
    unsafe {
        win.set_data("drawer-drag-gesture", drag);
    }

    DrawerUi {
        win,
        fixed,
        panel,
        search_box,
        search_entry,
        scroll,
        current_y,
        closed_y,
        anim_src,
    }
}
