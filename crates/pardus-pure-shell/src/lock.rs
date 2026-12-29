use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use pardus_pure_core::auth::{
    current_username, default_lock_state_path, AuthBackend, AuthOutcome, LinuxPamBackend,
    LockController, SecretBuffer, UnlockDecision,
};
use pardus_pure_core::icons::{lock_emblem_svg, wallpaper_svg};
use pardus_pure_core::system::set_osk_visible_async as set_osk_visible;

use crate::{init_layer, logical_display_size, render_svg_markup, render_svg_rect, ShellState};

const CHEVRON_UP_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <polyline points="6,15 12,9 18,15" fill="none" stroke="#C06C7A" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

pub struct LockUi {
    pub win: gtk::Window,
    pub lbl_hour: gtk::Label,
    pub lbl_min: gtk::Label,
    pub lbl_date: gtk::Label,
    stack: gtk::Stack,
    fixed: gtk::Fixed,
    content_box: gtk::Box,
    entry: gtk::Entry,
    lbl_status: gtk::Label,
    btn_submit: gtk::Button,
    btn_back: gtk::Button,
    current_y: Rc<Cell<i32>>,
    anim_src: Rc<RefCell<Option<glib::SourceId>>>,
    auth_in_flight: Rc<Cell<bool>>,
    lock_epoch: Rc<Cell<u64>>,
    controller: Rc<RefCell<LockController<Arc<LinuxPamBackend>>>>,
}

impl LockUi {
    pub fn show(&self, state: &Rc<RefCell<ShellState>>) {
        if let Some(id) = self.anim_src.borrow_mut().take() {
            id.remove();
        }
        self.lock_epoch.set(self.lock_epoch.get().wrapping_add(1));
        self.current_y.set(0);
        self.fixed.move_(&self.content_box, 0, 0);
        self.controller.borrow_mut().lock();
        self.entry.set_text("");

        let rem = self
            .controller
            .borrow()
            .remaining_cooldown_secs(Instant::now());
        if rem > 0 {
            self.lbl_status
                .set_text(&format!("Çok fazla hatalı deneme. {rem} sn bekleyin."));
            self.lbl_status.style_context().add_class("lock-auth-error");
        } else {
            self.lbl_status
                .set_text("Devam etmek için parolanızı girin");
            self.lbl_status
                .style_context()
                .remove_class("lock-auth-error");
        }

        if !self.auth_in_flight.get() {
            self.btn_submit.set_sensitive(true);
            self.btn_back.set_sensitive(true);
            self.entry.set_sensitive(true);
        }

        self.stack.set_visible_child_name("clock");
        state.borrow_mut().lock_visible = true;
        self.win.set_keyboard_mode(KeyboardMode::Exclusive);
        self.win.show_all();
    }
}

fn set_status_message(lbl: &gtk::Label, msg: &str, is_error: bool) {
    lbl.set_text(msg);
    let ctx = lbl.style_context();
    if is_error {
        ctx.add_class("lock-auth-error");
    } else {
        ctx.remove_class("lock-auth-error");
    }
}

pub fn build_lock(state: &Rc<RefCell<ShellState>>) -> LockUi {
    // Compositor capability note:
    // Target phoc 0.28.0 / libwlroots7d 0.12.0 supports zwlr_layer_shell_v1 and does NOT
    // implement ext-session-lock-v1 or wlr-session-lock-v1. Layer::Overlay combined with
    // KeyboardMode::Exclusive therefore provides application/shell-layer lock UI protection
    // backed by real Linux-PAM authentication, NOT compositor-enforced ext-session-lock-v1
    // isolation across outputs or VT/compositor recovery.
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
        KeyboardMode::Exclusive,
        "pardus-pure-lock",
    );

    let (logical_w, logical_h) = logical_display_size();

    let overlay = gtk::Overlay::new();
    overlay.style_context().add_class("lock-bg");

    let wallpaper_img = render_svg_rect(wallpaper_svg(), logical_w, logical_h, 3);
    wallpaper_img.set_halign(gtk::Align::Fill);
    wallpaper_img.set_valign(gtk::Align::Fill);
    overlay.add(&wallpaper_img);

    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::SlideUp);
    stack.set_transition_duration(220);
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    // Page 1: Clock & swipe-up-to-authenticate screen (never dismisses without PAM auth)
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

    let emblem = render_svg_markup(lock_emblem_svg(), 52, 3);
    emblem.set_halign(gtk::Align::Center);
    emblem.set_margin_top(64);

    let sp1 = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sp1.set_vexpand(true);

    let clock_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    clock_box.set_halign(gtk::Align::Center);
    let lbl_hour = gtk::Label::new(Some("22"));
    lbl_hour.set_halign(gtk::Align::Center);
    lbl_hour.style_context().add_class("clock-hour");
    let lbl_min = gtk::Label::new(Some("35"));
    lbl_min.set_halign(gtk::Align::Center);
    lbl_min.style_context().add_class("clock-min");
    clock_box.pack_start(&lbl_hour, false, false, 0);
    clock_box.pack_start(&lbl_min, false, false, 0);

    let lbl_date = gtk::Label::new(Some("Salı, 22 Aralık"));
    lbl_date.set_halign(gtk::Align::Center);
    lbl_date.set_margin_top(6);
    lbl_date.style_context().add_class("date-sub");

    let sp2 = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sp2.set_vexpand(true);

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
    content_box.pack_start(&clock_box, false, false, 0);
    content_box.pack_start(&lbl_date, false, false, 0);
    content_box.pack_start(&sp2, true, true, 0);
    content_box.pack_end(&hint_box, false, false, 0);

    fixed.put(&content_box, 0, 0);
    root_eb.add(&fixed);
    stack.add_named(&root_eb, "clock");

    // Page 2: PAM password prompt (pinned in upper screen so OSK never covers buttons)
    let auth_page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    auth_page.set_margin_top(44);
    auth_page.set_margin_start(24);
    auth_page.set_margin_end(24);

    let auth_card = gtk::Box::new(gtk::Orientation::Vertical, 14);
    auth_card.style_context().add_class("lock-auth-card");
    auth_card.set_halign(gtk::Align::Fill);

    let auth_emblem = render_svg_markup(lock_emblem_svg(), 44, 3);
    auth_emblem.set_halign(gtk::Align::Center);

    let lbl_title = gtk::Label::new(Some("Oturum Kilidi"));
    lbl_title.set_halign(gtk::Align::Center);
    lbl_title.style_context().add_class("lock-auth-title");

    let resolved_user = current_username();
    let user_banner = match &resolved_user {
        Some(name) => format!("Kullanıcı: {name}"),
        None => "Kullanıcı: belirlenemedi".to_string(),
    };
    let lbl_user = gtk::Label::new(Some(&user_banner));
    lbl_user.set_halign(gtk::Align::Center);
    lbl_user.style_context().add_class("lock-auth-user");

    let entry = gtk::Entry::new();
    entry.set_visibility(false);
    entry.set_input_purpose(gtk::InputPurpose::Password);
    entry.set_placeholder_text(Some("Parola"));
    entry.set_hexpand(true);
    entry.style_context().add_class("lock-auth-entry");

    let lbl_status = gtk::Label::new(Some("Devam etmek için parolanızı girin"));
    lbl_status.set_halign(gtk::Align::Center);
    lbl_status.set_line_wrap(true);
    lbl_status.set_justify(gtk::Justification::Center);
    lbl_status.style_context().add_class("lock-auth-status");

    let btn_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    btn_row.set_homogeneous(true);
    let btn_back = gtk::Button::with_label("Geri");
    btn_back.style_context().add_class("lock-btn-secondary");
    let btn_submit = gtk::Button::with_label("Giriş");
    btn_submit.style_context().add_class("lock-btn-primary");
    btn_row.pack_start(&btn_back, true, true, 0);
    btn_row.pack_start(&btn_submit, true, true, 0);

    auth_card.pack_start(&auth_emblem, false, false, 0);
    auth_card.pack_start(&lbl_title, false, false, 0);
    auth_card.pack_start(&lbl_user, false, false, 0);
    auth_card.pack_start(&entry, false, false, 4);
    auth_card.pack_start(&lbl_status, false, false, 0);
    auth_card.pack_start(&btn_row, false, false, 4);

    let auth_sp_bottom = gtk::Box::new(gtk::Orientation::Vertical, 0);
    auth_sp_bottom.set_vexpand(true);

    auth_page.pack_start(&auth_card, false, false, 0);
    auth_page.pack_start(&auth_sp_bottom, true, true, 0);
    stack.add_named(&auth_page, "auth");
    stack.set_visible_child_name("clock");

    overlay.add_overlay(&stack);
    win.add(&overlay);

    let backend = Arc::new(LinuxPamBackend::new());
    let controller = Rc::new(RefCell::new(LockController::new_with_persistence(
        Arc::clone(&backend),
        default_lock_state_path(),
    )));
    let current_y = Rc::new(Cell::new(0));
    let anim_src: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
    let auth_in_flight = Rc::new(Cell::new(false));
    let lock_epoch = Rc::new(Cell::new(0u64));

    // Shared PAM submit handler (runs PAM on background thread so UI never blocks)
    let submit_auth: Rc<dyn Fn()> = {
        let win_c = win.clone();
        let entry_c = entry.clone();
        let lbl_c = lbl_status.clone();
        let btn_sub_c = btn_submit.clone();
        let btn_back_c = btn_back.clone();
        let in_flight_c = Rc::clone(&auth_in_flight);
        let epoch_c = Rc::clone(&lock_epoch);
        let ctrl_c = Rc::clone(&controller);
        let backend_c = Arc::clone(&backend);
        let st_c = Rc::clone(state);

        Rc::new(move || {
            if in_flight_c.get() {
                return;
            }

            let mut secret = SecretBuffer::from_string(entry_c.text().to_string());
            let entered_len = secret.len();
            eprintln!(
                "[lock] submit_invoked user_resolved={} entered_len={}",
                current_username().is_some(),
                entered_len
            );
            entry_c.set_text("");

            let Some(username) = current_username() else {
                secret.clear();
                set_status_message(&lbl_c, "Etkin kullanıcı hesabı belirlenemedi.", true);
                return;
            };

            let now = Instant::now();
            if let Some(decision) = ctrl_c.borrow().precheck_submit(&username, &secret, now) {
                secret.clear();
                match decision {
                    UnlockDecision::RateLimited { remaining_secs } => {
                        set_status_message(
                            &lbl_c,
                            &format!("Çok fazla hatalı deneme. {remaining_secs} sn bekleyin."),
                            true,
                        );
                    }
                    UnlockDecision::Denied {
                        outcome: AuthOutcome::EmptyCredentials,
                        ..
                    } => {
                        set_status_message(&lbl_c, "Parola boş bırakılamaz.", true);
                    }
                    _ => {}
                }
                entry_c.grab_focus();
                return;
            }

            in_flight_c.set(true);
            btn_sub_c.set_sensitive(false);
            btn_back_c.set_sensitive(false);
            entry_c.set_sensitive(false);
            set_status_message(&lbl_c, "Doğrulanıyor...", false);

            let epoch = epoch_c.get();
            let (tx, rx) = mpsc::channel::<AuthOutcome>();
            let backend_bg = Arc::clone(&backend_c);
            std::thread::spawn(move || {
                let outcome = backend_bg.authenticate(&username, &mut secret);
                secret.clear();
                let _ = tx.send(outcome);
            });

            let win_p = win_c.clone();
            let entry_p = entry_c.clone();
            let lbl_p = lbl_c.clone();
            let btn_sub_p = btn_sub_c.clone();
            let btn_back_p = btn_back_c.clone();
            let in_flight_p = Rc::clone(&in_flight_c);
            let epoch_p = Rc::clone(&epoch_c);
            let ctrl_p = Rc::clone(&ctrl_c);
            let st_p = Rc::clone(&st_c);

            glib::timeout_add_local(Duration::from_millis(25), move || match rx.try_recv() {
                Ok(outcome) => {
                    in_flight_p.set(false);
                    btn_sub_p.set_sensitive(true);
                    btn_back_p.set_sensitive(true);
                    entry_p.set_sensitive(true);

                    if is_stale_auth_epoch(epoch, epoch_p.get()) {
                        return glib::ControlFlow::Break;
                    }

                    eprintln!("[lock] pam_outcome={outcome:?}");
                    let decision = ctrl_p.borrow_mut().apply_outcome(outcome, Instant::now());
                    let action = resolve_unlock_ui_action(&decision);
                    match decision {
                        UnlockDecision::Unlocked => {
                            eprintln!("[lock] decision=Unlocked hiding_lock_win");
                            entry_p.set_text("");
                            set_status_message(&lbl_p, &action.status_msg, action.is_error);
                            if action.hide_osk {
                                set_osk_visible(false);
                            }
                            st_p.borrow_mut().lock_visible = false;
                            win_p.set_keyboard_mode(KeyboardMode::None);
                            win_p.hide();
                        }
                        UnlockDecision::Denied { .. } | UnlockDecision::RateLimited { .. } => {
                            set_status_message(&lbl_p, &action.status_msg, action.is_error);
                            if action.focus_entry {
                                entry_p.grab_focus();
                            }
                        }
                    }
                    glib::ControlFlow::Break
                }
                Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => {
                    in_flight_p.set(false);
                    btn_sub_p.set_sensitive(true);
                    btn_back_p.set_sensitive(true);
                    entry_p.set_sensitive(true);
                    set_status_message(&lbl_p, "Kimlik doğrulama yanıtı alınamadı.", true);
                    glib::ControlFlow::Break
                }
            });
        })
    };

    {
        let submit = Rc::clone(&submit_auth);
        btn_submit.connect_clicked(move |_| submit());
    }
    {
        let submit = Rc::clone(&submit_auth);
        entry.connect_activate(move |_| submit());
    }
    entry.connect_focus_in_event(|_, _| {
        set_osk_visible(true);
        glib::Propagation::Proceed
    });
    {
        let st_c = stack.clone();
        let entry_c = entry.clone();
        let lbl_c = lbl_status.clone();
        let ctrl_c = Rc::clone(&controller);
        btn_back.connect_clicked(move |_| {
            entry_c.set_text("");
            set_osk_visible(false);
            let rem = ctrl_c.borrow().remaining_cooldown_secs(Instant::now());
            if rem > 0 {
                set_status_message(
                    &lbl_c,
                    &format!("Çok fazla hatalı deneme. {rem} sn bekleyin."),
                    true,
                );
            } else {
                set_status_message(&lbl_c, "Devam etmek için parolanızı girin", false);
            }
            st_c.set_visible_child_name("clock");
        });
    }

    // Swipe-up on clock screen opens the PAM auth page (NEVER dismisses lock_win)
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
        let stack_c = stack.clone();
        let entry_c = entry.clone();
        let cy = Rc::clone(&current_y);
        let anim = Rc::clone(&anim_src);
        drag.connect_drag_end(move |_, dx, dy| {
            if let Some(id) = anim.borrow_mut().take() {
                id.remove();
            }
            let open_auth = dy < -80.0 && (-dy) > dx.abs() * 1.1;
            if open_auth {
                cy.set(0);
                fx.move_(&cb, 0, 0);
                stack_c.set_visible_child_name("auth");
                entry_c.grab_focus();
                set_osk_visible(true);
                return;
            }

            let start_y = cy.get();
            if start_y == 0 {
                return;
            }
            let start_time = Instant::now();
            let fx_c = fx.clone();
            let cb_c = cb.clone();
            let cy_c = Rc::clone(&cy);
            let anim_c = Rc::clone(&anim);
            let id = glib::timeout_add_local(Duration::from_millis(16), move || {
                let t = ((start_time.elapsed().as_secs_f64() * 1000.0) / 150.0).clamp(0.0, 1.0);
                let eased = 1.0 - (1.0 - t).powi(3);
                let y = (start_y as f64 * (1.0 - eased)).round() as i32;
                cy_c.set(y);
                fx_c.move_(&cb_c, 0, y);
                if t >= 1.0 {
                    *anim_c.borrow_mut() = None;
                    cy_c.set(0);
                    fx_c.move_(&cb_c, 0, 0);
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

    // Prevent unexpected window close or unmap while locked
    {
        let st = Rc::clone(state);
        win.connect_delete_event(move |_, _| {
            if st.borrow().lock_visible {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
    }
    {
        let st = Rc::clone(state);
        win.connect_unmap(move |w| {
            if st.borrow().lock_visible {
                w.set_keyboard_mode(KeyboardMode::Exclusive);
                w.show_all();
            }
        });
    }

    LockUi {
        win,
        lbl_hour,
        lbl_min,
        lbl_date,
        stack,
        fixed,
        content_box,
        entry,
        lbl_status,
        btn_submit,
        btn_back,
        current_y,
        anim_src,
        auth_in_flight,
        lock_epoch,
        controller,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockUiAction {
    pub hide_osk: bool,
    pub focus_entry: bool,
    pub is_error: bool,
    pub status_msg: String,
}

pub fn is_stale_auth_epoch(submitted_epoch: u64, current_epoch: u64) -> bool {
    current_epoch != submitted_epoch
}

pub fn resolve_unlock_ui_action(decision: &UnlockDecision) -> LockUiAction {
    match decision {
        UnlockDecision::Unlocked => LockUiAction {
            hide_osk: true,
            focus_entry: false,
            is_error: false,
            status_msg: "Devam etmek için parolanızı girin".to_string(),
        },
        UnlockDecision::Denied {
            outcome,
            cooldown_secs,
        } => {
            let status_msg = match outcome {
                AuthOutcome::InvalidCredentials => {
                    if *cooldown_secs > 0 {
                        format!("Hatalı parola. {cooldown_secs} sn bekleyin.")
                    } else {
                        "Hatalı parola. Tekrar deneyin.".to_string()
                    }
                }
                AuthOutcome::EmptyCredentials => "Parola boş bırakılamaz.".to_string(),
                AuthOutcome::PamUnavailable(err) => {
                    format!("Kimlik doğrulama servisi kullanılamıyor: {err}")
                }
                AuthOutcome::ServiceError(err) => {
                    format!("Kimlik doğrulama hatası: {err}")
                }
                AuthOutcome::Authenticated => String::new(),
            };
            LockUiAction {
                hide_osk: false,
                focus_entry: true,
                is_error: true,
                status_msg,
            }
        }
        UnlockDecision::RateLimited { remaining_secs } => LockUiAction {
            hide_osk: false,
            focus_entry: true,
            is_error: true,
            status_msg: format!("Çok fazla hatalı deneme. {remaining_secs} sn bekleyin."),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{is_stale_auth_epoch, resolve_unlock_ui_action};
    use pardus_pure_core::auth::{AuthOutcome, UnlockDecision};

    #[test]
    fn stale_auth_epoch_rejects_mismatched_generations() {
        assert!(!is_stale_auth_epoch(3, 3));
        assert!(is_stale_auth_epoch(2, 3));
    }

    #[test]
    fn unlock_ui_action_preserves_osk_and_error_state_across_decisions() {
        let unlocked = resolve_unlock_ui_action(&UnlockDecision::Unlocked);
        assert!(unlocked.hide_osk);
        assert!(!unlocked.focus_entry);
        assert!(!unlocked.is_error);

        let empty = resolve_unlock_ui_action(&UnlockDecision::Denied {
            outcome: AuthOutcome::EmptyCredentials,
            cooldown_secs: 0,
        });
        assert!(!empty.hide_osk);
        assert!(empty.focus_entry);
        assert!(empty.is_error);
        assert_eq!(empty.status_msg, "Parola boş bırakılamaz.");

        let invalid = resolve_unlock_ui_action(&UnlockDecision::Denied {
            outcome: AuthOutcome::InvalidCredentials,
            cooldown_secs: 0,
        });
        assert!(!invalid.hide_osk);
        assert!(invalid.focus_entry);
        assert!(invalid.is_error);
        assert_eq!(invalid.status_msg, "Hatalı parola. Tekrar deneyin.");

        let limited = resolve_unlock_ui_action(&UnlockDecision::RateLimited { remaining_secs: 15 });
        assert!(!limited.hide_osk);
        assert!(limited.focus_entry);
        assert!(limited.is_error);
        assert!(limited.status_msg.contains("15 sn"));
    }
}
