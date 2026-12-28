//! Real Wayland `wlr-foreign-toplevel-management` client for phoc.
//! Tracks open toplevel windows, activates/minimizes/closes them cleanly
//! without PID guessing or "app stays on top" Z-order bugs.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};

#[derive(Debug, Clone)]
pub struct ToplevelInfo {
    pub id: u32,
    pub title: String,
    pub app_id: String,
    pub activated: bool,
    pub minimized: bool,
}

#[derive(Debug, Clone)]
pub enum ToplevelCmd {
    Activate(u32),
    MinimizeAll,
    Close(u32),
    CloseAll,
}

#[derive(Clone)]
pub struct ToplevelController {
    windows: Arc<Mutex<Vec<ToplevelInfo>>>,
    pending_cmds: Arc<Mutex<Vec<ToplevelCmd>>>,
    revision: Arc<AtomicU64>,
}

impl ToplevelController {
    pub fn start() -> Self {
        let windows = Arc::new(Mutex::new(Vec::new()));
        let pending_cmds = Arc::new(Mutex::new(Vec::new()));
        let revision = Arc::new(AtomicU64::new(0));

        let w_clone = Arc::clone(&windows);
        let c_clone = Arc::clone(&pending_cmds);
        let r_clone = Arc::clone(&revision);

        thread::spawn(move || {
            let Ok(conn) = Connection::connect_to_env() else {
                return;
            };
            let mut event_queue = conn.new_event_queue::<WaylandState>();
            let qh = event_queue.handle();
            let display = conn.display();
            let _registry = display.get_registry(&qh, ());

            let mut state = WaylandState {
                seat: None,
                manager: None,
                next_id: 1,
                handles: HashMap::new(),
                shared: w_clone,
                revision: r_clone,
            };

            let _ = event_queue.roundtrip(&mut state);
            let _ = event_queue.roundtrip(&mut state);

            loop {
                // Drain outbound commands
                let cmds: Vec<ToplevelCmd> = {
                    let mut guard = c_clone.lock().unwrap_or_else(|e| e.into_inner());
                    guard.drain(..).collect()
                };
                if !cmds.is_empty() {
                    for cmd in cmds {
                        match cmd {
                            ToplevelCmd::Activate(id) => {
                                if let (Some(seat), Some(entry)) =
                                    (&state.seat, state.handles.get(&id))
                                {
                                    entry.handle.unset_minimized();
                                    entry.handle.activate(seat);
                                }
                            }
                            ToplevelCmd::MinimizeAll => {
                                for entry in state.handles.values() {
                                    entry.handle.set_minimized();
                                }
                            }
                            ToplevelCmd::Close(id) => {
                                if let Some(entry) = state.handles.get(&id) {
                                    entry.handle.close();
                                }
                            }
                            ToplevelCmd::CloseAll => {
                                for entry in state.handles.values() {
                                    entry.handle.close();
                                }
                            }
                        }
                    }
                    let _ = conn.flush();
                }

                // Non-blocking Wayland event dispatch
                let _ = event_queue.dispatch_pending(&mut state);
                if let Some(guard) = event_queue.prepare_read() {
                    let _ = guard.read();
                    let _ = event_queue.dispatch_pending(&mut state);
                }
                thread::sleep(Duration::from_millis(45));
            }
        });

        Self {
            windows,
            pending_cmds,
            revision,
        }
    }

    /// Monotonic revision bumped whenever `wlr-foreign-toplevel` commits a state change (`Done`/`Closed`).
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }

    pub fn list(&self) -> Vec<ToplevelInfo> {
        self.windows
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn send(&self, cmd: ToplevelCmd) {
        self.pending_cmds
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(cmd);
    }
}

struct HandleEntry {
    handle: ZwlrForeignToplevelHandleV1,
    info: ToplevelInfo,
}

struct WaylandState {
    seat: Option<wl_seat::WlSeat>,
    manager: Option<ZwlrForeignToplevelManagerV1>,
    next_id: u32,
    handles: HashMap<u32, HandleEntry>,
    shared: Arc<Mutex<Vec<ToplevelInfo>>>,
    revision: Arc<AtomicU64>,
}

impl WaylandState {
    fn sync_shared(&self) {
        let mut list: Vec<ToplevelInfo> = self.handles.values().map(|e| e.info.clone()).collect();
        list.sort_by_key(|i| i.id);
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = list;
        self.revision.fetch_add(1, Ordering::Release);
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for WaylandState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            if interface == "wl_seat" && state.seat.is_none() {
                state.seat =
                    Some(registry.bind::<wl_seat::WlSeat, _, _>(name, version.min(5), qh, ()));
            } else if interface == "zwlr_foreign_toplevel_manager_v1" && state.manager.is_none() {
                state.manager = Some(registry.bind::<ZwlrForeignToplevelManagerV1, _, _>(
                    name,
                    version.min(3),
                    qh,
                    (),
                ));
            }
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_seat::WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for WaylandState {
    fn event(
        state: &mut Self,
        _: &ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } = event {
            let id = state.next_id;
            state.next_id += 1;
            state.handles.insert(
                id,
                HandleEntry {
                    handle: toplevel,
                    info: ToplevelInfo {
                        id,
                        title: String::new(),
                        app_id: String::new(),
                        activated: false,
                        minimized: false,
                    },
                },
            );
            state.sync_shared();
        }
    }

    wayland_client::event_created_child!(WaylandState, ZwlrForeignToplevelManagerV1, [
        zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE => (ZwlrForeignToplevelHandleV1, ())
    ]);
}

impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for WaylandState {
    fn event(
        state: &mut Self,
        proxy: &ZwlrForeignToplevelHandleV1,
        event: zwlr_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let target_id = state
            .handles
            .iter()
            .find(|(_, e)| &e.handle == proxy)
            .map(|(id, _)| *id);

        let Some(id) = target_id else {
            return;
        };

        match event {
            zwlr_foreign_toplevel_handle_v1::Event::Title { title } => {
                if let Some(e) = state.handles.get_mut(&id) {
                    e.info.title = title;
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                if let Some(e) = state.handles.get_mut(&id) {
                    e.info.app_id = app_id;
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::State { state: raw } => {
                let mut activated = false;
                let mut minimized = false;
                for &chunk in raw.as_chunks::<4>().0 {
                    let val = u32::from_ne_bytes(chunk);
                    if val == zwlr_foreign_toplevel_handle_v1::State::Activated as u32 {
                        activated = true;
                    } else if val == zwlr_foreign_toplevel_handle_v1::State::Minimized as u32 {
                        minimized = true;
                    }
                }
                if let Some(e) = state.handles.get_mut(&id) {
                    e.info.activated = activated;
                    e.info.minimized = minimized;
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::Done => {
                state.sync_shared();
            }
            zwlr_foreign_toplevel_handle_v1::Event::Closed => {
                state.handles.remove(&id);
                proxy.destroy();
                state.sync_shared();
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeLayerTarget {
    Top,
    Bottom,
}

/// Deterministic window-lifecycle policy that keeps `home_win`'s Wayland layer
/// synchronized with active `wlr-foreign-toplevel` application windows.
///
/// - When any non-minimized toplevel is active (whether launched from dock,
///   drawer, shade, D-Bus activation, or another app), home yields to `Bottom`.
/// - When `on_home_requested()` is invoked (followed by async `MinimizeAll`),
///   currently active IDs are tracked in `suppress_until_minimized` so home does
///   not flicker back to `Bottom` while `phoc` processes `set_minimized`.
/// - As soon as `phoc` marks those windows minimized (or closes them), they are
///   evicted from `suppress_until_minimized`, so re-activating any app immediately
///   lowers home back to `Bottom`.
#[derive(Debug, Default)]
pub struct HomeLayerPolicy {
    current: Option<HomeLayerTarget>,
    suppress_until_minimized: Vec<u32>,
}

impl HomeLayerPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn current(&self) -> Option<HomeLayerTarget> {
        self.current
    }

    /// Called when the user explicitly navigates Home (paired with `ToplevelCmd::MinimizeAll`).
    pub fn on_home_requested(&mut self, windows: &[ToplevelInfo]) -> HomeLayerTarget {
        self.suppress_until_minimized = windows
            .iter()
            .filter(|w| !w.minimized)
            .map(|w| w.id)
            .collect();
        self.current = Some(HomeLayerTarget::Top);
        HomeLayerTarget::Top
    }

    /// Called when the user explicitly launches or activates an application
    /// (e.g. from Dock, Drawer, Recents, or Shade), clearing any in-flight
    /// `on_home_requested` suppression so the app is guaranteed foreground visibility
    /// even on compositors (like `phoc 0.28.0`) that ignore `set_minimized`.
    pub fn on_app_focused(&mut self) -> HomeLayerTarget {
        self.suppress_until_minimized.clear();
        self.current = Some(HomeLayerTarget::Bottom);
        HomeLayerTarget::Bottom
    }

    /// Reconciles the home surface layer with the latest `wlr-foreign-toplevel` snapshot.
    /// Returns `Some(target)` ONLY when a layer transition is needed.
    pub fn reconcile(&mut self, windows: &[ToplevelInfo]) -> Option<HomeLayerTarget> {
        // Evict any suppressed ID that has now been minimized or closed by the compositor.
        // Note: do not require `w.activated` here, because compositors like `phoc 0.28.0`
        // may map new toplevels with `activated: false, minimized: false` while a layer-shell
        // surface is on `Layer::Top`, or leave `activated: false` when ignoring `set_minimized`.
        self.suppress_until_minimized
            .retain(|id| windows.iter().any(|w| w.id == *id && !w.minimized));

        let has_foreground_app = windows
            .iter()
            .any(|w| !w.minimized && !self.suppress_until_minimized.contains(&w.id));

        let desired = if has_foreground_app {
            HomeLayerTarget::Bottom
        } else {
            HomeLayerTarget::Top
        };

        if self.current != Some(desired) {
            self.current = Some(desired);
            Some(desired)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win(id: u32, activated: bool, minimized: bool) -> ToplevelInfo {
        ToplevelInfo {
            id,
            title: format!("App {id}"),
            app_id: format!("app.{id}"),
            activated,
            minimized,
        }
    }

    #[test]
    fn empty_desktop_keeps_home_on_top() {
        let mut policy = HomeLayerPolicy::new();
        assert_eq!(policy.reconcile(&[]), Some(HomeLayerTarget::Top));
        assert_eq!(policy.reconcile(&[]), None);
    }

    #[test]
    fn externally_activated_app_lowers_home_to_bottom() {
        let mut policy = HomeLayerPolicy::new();
        assert_eq!(policy.reconcile(&[]), Some(HomeLayerTarget::Top));

        // App launched via D-Bus/other app/SSH becomes active without dock click.
        let active = vec![win(10, true, false)];
        assert_eq!(policy.reconcile(&active), Some(HomeLayerTarget::Bottom));
        assert_eq!(policy.reconcile(&active), None);
    }

    #[test]
    fn home_request_does_not_flicker_while_minimize_all_is_in_flight() {
        let mut policy = HomeLayerPolicy::new();
        let active = vec![win(10, true, false)];
        assert_eq!(policy.reconcile(&active), Some(HomeLayerTarget::Bottom));

        // User swipes Home -> MinimizeAll sent asynchronously.
        assert_eq!(policy.on_home_requested(&active), HomeLayerTarget::Top);

        // Compositor has not yet processed set_minimized: must NOT flicker to Bottom.
        assert_eq!(policy.reconcile(&active), None);

        // Compositor finishes minimizing window 10 -> stays Top and clears suppression.
        let minimized = vec![win(10, false, true)];
        assert_eq!(policy.reconcile(&minimized), None);

        // Later, user or D-Bus re-activates window 10 -> immediately lowers Home.
        let reactivated = vec![win(10, true, false)];
        assert_eq!(
            policy.reconcile(&reactivated),
            Some(HomeLayerTarget::Bottom)
        );
    }

    #[test]
    fn closing_last_app_returns_home_to_top() {
        let mut policy = HomeLayerPolicy::new();
        let active = vec![win(10, true, false)];
        assert_eq!(policy.reconcile(&active), Some(HomeLayerTarget::Bottom));

        // App closes.
        assert_eq!(policy.reconcile(&[]), Some(HomeLayerTarget::Top));
    }

    #[test]
    fn new_app_opened_while_previous_app_is_minimizing_lowers_home() {
        let mut policy = HomeLayerPolicy::new();
        let app1 = vec![win(10, true, false)];
        assert_eq!(policy.on_home_requested(&app1), HomeLayerTarget::Top);

        // Brand-new app 20 appears and activates while app 10 is still minimizing.
        let both = vec![win(10, false, false), win(20, true, false)];
        assert_eq!(policy.reconcile(&both), Some(HomeLayerTarget::Bottom));
    }

    #[test]
    fn re_focusing_suppressed_app_clears_suppression_even_if_compositor_ignored_minimize() {
        let mut policy = HomeLayerPolicy::new();
        let active = vec![win(10, true, false)];
        assert_eq!(policy.on_home_requested(&active), HomeLayerTarget::Top);

        // Compositor (e.g. phoc 0.28.0) ignored MinimizeAll: window 10 is still activated.
        assert_eq!(policy.reconcile(&active), None);

        // User explicitly selects/launches app 10 again -> suppression clears, Home stays Bottom.
        assert_eq!(policy.on_app_focused(), HomeLayerTarget::Bottom);
        assert_eq!(policy.reconcile(&active), None);
        assert_eq!(policy.current(), Some(HomeLayerTarget::Bottom));
    }

    #[test]
    fn failed_launch_recovers_home_back_to_top_on_next_reconcile() {
        let mut policy = HomeLayerPolicy::new();
        assert_eq!(policy.on_app_focused(), HomeLayerTarget::Bottom);
        // If launch fails and no active non-minimized window exists, reconcile recovers Home to Top.
        assert_eq!(policy.reconcile(&[]), Some(HomeLayerTarget::Top));
        assert_eq!(policy.current(), Some(HomeLayerTarget::Top));
    }

    #[test]
    fn phoc_mapped_unactivated_app_lowers_home_to_bottom() {
        let mut policy = HomeLayerPolicy::new();
        assert_eq!(policy.reconcile(&[]), Some(HomeLayerTarget::Top));

        // Observed on live S7 phoc 0.28.0: newly mapped window has activated=false, minimized=false.
        let mapped = vec![win(1, false, false)];
        assert_eq!(policy.reconcile(&mapped), Some(HomeLayerTarget::Bottom));
        assert_eq!(policy.current(), Some(HomeLayerTarget::Bottom));
    }
}
