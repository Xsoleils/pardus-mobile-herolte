//! Real Wayland `wlr-foreign-toplevel-management` client for phoc.
//! Tracks open toplevel windows, activates/minimizes/closes them cleanly
//! without PID guessing or "app stays on top" Z-order bugs.

use std::collections::HashMap;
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
}

impl ToplevelController {
    pub fn start() -> Self {
        let windows = Arc::new(Mutex::new(Vec::new()));
        let pending_cmds = Arc::new(Mutex::new(Vec::new()));

        let w_clone = Arc::clone(&windows);
        let c_clone = Arc::clone(&pending_cmds);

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
        }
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
}

impl WaylandState {
    fn sync_shared(&self) {
        let mut list: Vec<ToplevelInfo> = self.handles.values().map(|e| e.info.clone()).collect();
        list.sort_by_key(|i| i.id);
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = list;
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
