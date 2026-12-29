//! D-Bus system/session backend abstraction and worker lifecycle for `pardus-pure-core`.
//!
//! Always provides the trait boundary (`SystemBackend`), error model (`SystemBusError`),
//! signal coalescing (`SignalCoalescer`), and background worker (`BackgroundBusWorker`).
//! The live `zbus` implementation (`ZbusSystemBackend`, `SignalListenerHandle`) is gated
//! behind the `zbus-backend` Cargo feature so default builds remain unchanged.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex as StdMutex};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(feature = "zbus-backend")]
use std::collections::HashMap;
#[cfg(feature = "zbus-backend")]
use std::fs;
#[cfg(feature = "zbus-backend")]
use std::path::Path;
#[cfg(feature = "zbus-backend")]
use std::sync::Mutex;

#[cfg(feature = "zbus-backend")]
use zbus::blocking::{Connection, MessageIterator};
#[cfg(feature = "zbus-backend")]
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
#[cfg(feature = "zbus-backend")]
use zbus::MatchRule;

pub const RADIO_CACHE_TTL: Duration = Duration::from_secs(15);
pub const WORKER_SHUTDOWN_TIMEOUT: Duration = Duration::from_millis(500);
#[cfg(feature = "zbus-backend")]
pub const LISTENER_BACKOFF_INITIAL: Duration = Duration::from_millis(100);
#[cfg(feature = "zbus-backend")]
pub const LISTENER_BACKOFF_MAX: Duration = Duration::from_millis(3200);
#[cfg(feature = "zbus-backend")]
pub const SIGNAL_DEBOUNCE: Duration = Duration::from_millis(100);
pub const BLUEZ_BUS_NAME: &str = "org.bluez";
#[cfg(feature = "zbus-backend")]
pub const BLUEZ_PATH_NS: &str = "/org/bluez";
pub const NM_BUS_NAME: &str = "org.freedesktop.NetworkManager";
#[cfg(feature = "zbus-backend")]
pub const NM_PATH_NS: &str = "/org/freedesktop/NetworkManager";
#[cfg(feature = "zbus-backend")]
pub const DBUS_BUS_NAME: &str = "org.freedesktop.DBus";
#[cfg(feature = "zbus-backend")]
pub const DBUS_OBJECT_PATH: &str = "/org/freedesktop/DBus";

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(feature = "zbus-backend"), allow(dead_code))]
pub enum SystemBusError {
    ServiceUnavailable(String),
    PermissionDenied(String),
    InvalidCall(String),
    MethodFailed(String),
    Timeout(String),
    Disconnected(String),
    Io(String),
    Unknown(String),
}

#[cfg_attr(not(feature = "zbus-backend"), allow(dead_code))]
impl SystemBusError {
    pub fn should_reconnect(&self) -> bool {
        matches!(self, Self::Disconnected(_))
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::ServiceUnavailable(_) => "ServiceUnavailable",
            Self::PermissionDenied(_) => "PermissionDenied",
            Self::InvalidCall(_) => "InvalidCall",
            Self::MethodFailed(_) => "MethodFailed",
            Self::Timeout(_) => "Timeout",
            Self::Disconnected(_) => "Disconnected",
            Self::Io(_) => "Io",
            Self::Unknown(_) => "Unknown",
        }
    }

    pub fn user_message(&self) -> &'static str {
        match self {
            Self::ServiceUnavailable(_) => "Sistem servisi şu anda erişilebilir değil.",
            Self::PermissionDenied(_) => "Sistem işlemi için yetki reddedildi.",
            Self::InvalidCall(_) => "Sistem arayüz çağrısı geçersiz.",
            Self::MethodFailed(_) => "Sistem servisi işlemi reddetti.",
            Self::Timeout(_) => "Sistem servisi yanıt süresi doldu.",
            Self::Disconnected(_) => "Sistem veri yolu bağlantısı kesildi.",
            Self::Io(_) => "Donanım veya sistem dosyası okunamadı.",
            Self::Unknown(_) => "Beklenmeyen sistem veri yolu hatası.",
        }
    }
}

pub fn properties_changed_invalidates_radio(iface: &str) -> bool {
    matches!(
        iface,
        "org.freedesktop.NetworkManager"
            | "org.freedesktop.NetworkManager.Device.Wireless"
            | "org.freedesktop.NetworkManager.Connection.Active"
            | "org.bluez.Adapter1"
    )
}

pub fn name_owner_changed_invalidates_radio(name: &str) -> bool {
    matches!(name, BLUEZ_BUS_NAME | NM_BUS_NAME)
}

/// Rate-limits (throttles) rapid `PropertiesChanged` bursts with a minimum interval
/// so signal storms do not thrash cache or CPU.
#[cfg(feature = "zbus-backend")]
pub struct SignalCoalescer {
    min_interval: Duration,
    last_emit: Option<Instant>,
}

#[cfg(feature = "zbus-backend")]
impl SignalCoalescer {
    pub fn new(min_interval: Duration) -> Self {
        Self {
            min_interval,
            last_emit: None,
        }
    }

    pub fn should_emit(&mut self, now: Instant) -> bool {
        match self.last_emit {
            Some(prev) if now.duration_since(prev) < self.min_interval => false,
            _ => {
                self.last_emit = Some(now);
                true
            }
        }
    }
}

pub trait SystemBackend: Send + Sync {
    fn read_wifi_enabled(&self) -> Result<bool, SystemBusError>;
    fn set_wifi_enabled(&self, enabled: bool) -> Result<(), SystemBusError>;
    fn read_wifi_ssid(&self) -> Result<String, SystemBusError>;
    #[cfg(feature = "zbus-backend")]
    fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError>;
    fn read_bt_powered(&self) -> Result<bool, SystemBusError>;
    fn set_bt_powered(&self, powered: bool) -> Result<(), SystemBusError>;
    #[allow(dead_code)]
    fn resolve_session_path(&self, pid: u32) -> Result<String, SystemBusError>;
    #[allow(dead_code)]
    fn set_brightness_logind(
        &self,
        subsystem: &str,
        name: &str,
        raw: u32,
    ) -> Result<(), SystemBusError>;
    fn get_osk_visible(&self) -> Result<bool, SystemBusError>;
    fn set_osk_visible(&self, visible: bool) -> Result<(), SystemBusError>;
    fn close_connections(&self) {}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioSnapshot {
    pub wifi_enabled: Result<bool, SystemBusError>,
    pub wifi_ssid: Result<String, SystemBusError>,
    pub bt_powered: Result<bool, SystemBusError>,
    pub fetched_at: Instant,
    pub from_cache: bool,
}

pub enum BusRequest {
    RefreshRadio {
        reply: mpsc::Sender<RadioSnapshot>,
    },
    RefreshRadioAsync,
    SetWifi {
        enabled: bool,
        reply: mpsc::Sender<Result<(), SystemBusError>>,
    },
    SetWifiAsync {
        enabled: bool,
        on_complete: Box<dyn FnOnce(Result<(), SystemBusError>) + Send>,
    },
    SetBluetooth {
        powered: bool,
        reply: mpsc::Sender<Result<(), SystemBusError>>,
    },
    SetBluetoothAsync {
        powered: bool,
        on_complete: Box<dyn FnOnce(Result<(), SystemBusError>) + Send>,
    },
    GetOskVisible {
        reply: mpsc::Sender<Result<bool, SystemBusError>>,
    },
    SetOskVisible {
        visible: bool,
        reply: mpsc::Sender<Result<(), SystemBusError>>,
    },
    SetOskVisibleAsync {
        visible: bool,
        on_complete: Box<dyn FnOnce(Result<(), SystemBusError>) + Send>,
    },
    NotifyPropertiesChanged {
        iface: String,
    },
    InvalidateCache,
    Shutdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub enum WorkerShutdownState {
    Running,
    ShuttingDown,
    /// Timeout expired before the worker exited. `JoinHandle` is still retained
    /// inside `BackgroundBusWorker` so a later shutdown call can join once the
    /// worker finishes; if `BackgroundBusWorker` is dropped while in this state,
    /// `JoinHandle` is dropped and the worker thread detaches.
    DetachedAfterTimeout,
    Stopped,
}

#[derive(Debug, Default, Clone, Copy)]
struct WorkerDoneState {
    finished: bool,
    shutting_down: bool,
    detached_after_timeout: bool,
}

#[cfg_attr(not(test), allow(dead_code))]
fn worker_shutdown_state_from(state: &WorkerDoneState) -> WorkerShutdownState {
    if state.finished {
        WorkerShutdownState::Stopped
    } else if state.detached_after_timeout {
        WorkerShutdownState::DetachedAfterTimeout
    } else if state.shutting_down {
        WorkerShutdownState::ShuttingDown
    } else {
        WorkerShutdownState::Running
    }
}

type RefreshCallback = Box<dyn FnOnce(RadioSnapshot) + Send>;
type VoidCallback = Box<dyn FnOnce(Result<(), SystemBusError>) + Send>;

const MAX_PENDING_REFRESH_CBS: usize = 16;

#[derive(Default)]
struct WorkerGateState {
    closed: bool,
    pending_refresh: Vec<RefreshCallback>,
}

fn shutdown_error_snapshot() -> RadioSnapshot {
    let err = SystemBusError::Disconnected("bus worker shut down".into());
    RadioSnapshot {
        wifi_enabled: Err(err.clone()),
        wifi_ssid: Err(err.clone()),
        bt_powered: Err(err),
        fetched_at: Instant::now(),
        from_cache: false,
    }
}

fn complete_cancelled_request(req: BusRequest, gate: &StdMutex<WorkerGateState>) {
    let err = SystemBusError::Disconnected("bus worker shut down".into());
    match req {
        BusRequest::RefreshRadio { reply } => {
            let _ = reply.send(shutdown_error_snapshot());
        }
        BusRequest::RefreshRadioAsync => {
            let mut g = gate.lock().unwrap_or_else(|e| e.into_inner());
            let cbs = std::mem::take(&mut g.pending_refresh);
            drop(g);
            let snap = shutdown_error_snapshot();
            for cb in cbs {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cb(snap.clone())));
            }
        }
        BusRequest::SetWifi { reply, .. }
        | BusRequest::SetBluetooth { reply, .. }
        | BusRequest::SetOskVisible { reply, .. } => {
            let _ = reply.send(Err(err));
        }
        BusRequest::SetWifiAsync { on_complete, .. }
        | BusRequest::SetBluetoothAsync { on_complete, .. }
        | BusRequest::SetOskVisibleAsync { on_complete, .. } => {
            on_complete(Err(err));
        }
        BusRequest::GetOskVisible { reply } => {
            let _ = reply.send(Err(err));
        }
        BusRequest::NotifyPropertiesChanged { .. }
        | BusRequest::InvalidateCache
        | BusRequest::Shutdown => {}
    }
}

const CLOSE_NOT_STARTED: u8 = 0;
const CLOSE_RUNNING: u8 = 1;
const CLOSE_COMPLETED: u8 = 2;

type RadioSubscriber = Box<dyn Fn(RadioSnapshot) + Send + Sync>;
type RadioStateKey = (
    Result<bool, SystemBusError>,
    Result<String, SystemBusError>,
    Result<bool, SystemBusError>,
);

/// Dedicated background worker ensuring the GTK main thread never blocks on D-Bus I/O.
pub struct BackgroundBusWorker {
    tx: mpsc::Sender<BusRequest>,
    dirty: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    done: Arc<(StdMutex<WorkerDoneState>, Condvar)>,
    dispatch_gate: Arc<StdMutex<WorkerGateState>>,
    subscribers: Arc<StdMutex<Vec<RadioSubscriber>>>,
    close_fn: Box<dyn Fn() + Send + Sync>,
    close_state: (StdMutex<u8>, Condvar),
    handle: StdMutex<Option<thread::JoinHandle<()>>>,
}

impl BackgroundBusWorker {
    pub fn spawn<B: SystemBackend + 'static>(backend: B) -> Self {
        let backend = Arc::new(backend);
        let backend_worker = Arc::clone(&backend);
        let (tx, rx) = mpsc::channel::<BusRequest>();
        let dirty = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let done = Arc::new((StdMutex::new(WorkerDoneState::default()), Condvar::new()));
        let dispatch_gate = Arc::new(StdMutex::new(WorkerGateState::default()));
        let subscribers: Arc<StdMutex<Vec<RadioSubscriber>>> = Arc::new(StdMutex::new(Vec::new()));
        let worker_dirty = Arc::clone(&dirty);
        let worker_stop = Arc::clone(&stop);
        let worker_done = Arc::clone(&done);
        let worker_gate = Arc::clone(&dispatch_gate);
        let worker_subs = Arc::clone(&subscribers);

        let handle = thread::spawn(move || {
            let mut cached: Option<RadioSnapshot> = None;
            let mut last_pushed: Option<RadioStateKey> = None;
            let compute_radio = |cached: &mut Option<RadioSnapshot>| -> RadioSnapshot {
                let now = Instant::now();
                let invalidated = worker_dirty.swap(false, Ordering::SeqCst);
                match cached {
                    Some(snap)
                        if !invalidated
                            && now.duration_since(snap.fetched_at) < RADIO_CACHE_TTL =>
                    {
                        let mut hit = snap.clone();
                        hit.from_cache = true;
                        hit
                    }
                    _ => {
                        let snap = RadioSnapshot {
                            wifi_enabled: backend_worker.read_wifi_enabled(),
                            wifi_ssid: backend_worker.read_wifi_ssid(),
                            bt_powered: backend_worker.read_bt_powered(),
                            fetched_at: now,
                            from_cache: false,
                        };
                        *cached = Some(snap.clone());
                        snap
                    }
                }
            };
            while let Ok(req) = rx.recv() {
                if worker_stop.load(Ordering::SeqCst) {
                    complete_cancelled_request(req, &worker_gate);
                    break;
                }
                match req {
                    BusRequest::RefreshRadio { reply } => {
                        let fresh = compute_radio(&mut cached);
                        let _ = reply.send(fresh);
                    }
                    BusRequest::RefreshRadioAsync => {
                        let fresh = compute_radio(&mut cached);
                        let mut g = worker_gate.lock().unwrap_or_else(|e| e.into_inner());
                        let cbs = std::mem::take(&mut g.pending_refresh);
                        drop(g);
                        for cb in cbs {
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                cb(fresh.clone())
                            }));
                        }
                    }
                    BusRequest::SetWifi { enabled, reply } => {
                        cached = None;
                        let _ = reply.send(backend_worker.set_wifi_enabled(enabled));
                    }
                    BusRequest::SetWifiAsync {
                        enabled,
                        on_complete,
                    } => {
                        cached = None;
                        let res = backend_worker.set_wifi_enabled(enabled);
                        on_complete(res);
                    }
                    BusRequest::SetBluetooth { powered, reply } => {
                        cached = None;
                        let _ = reply.send(backend_worker.set_bt_powered(powered));
                    }
                    BusRequest::SetBluetoothAsync {
                        powered,
                        on_complete,
                    } => {
                        cached = None;
                        let res = backend_worker.set_bt_powered(powered);
                        on_complete(res);
                    }
                    BusRequest::GetOskVisible { reply } => {
                        let _ = reply.send(backend_worker.get_osk_visible());
                    }
                    BusRequest::SetOskVisible { visible, reply } => {
                        let _ = reply.send(backend_worker.set_osk_visible(visible));
                    }
                    BusRequest::SetOskVisibleAsync {
                        visible,
                        on_complete,
                    } => {
                        let res = backend_worker.set_osk_visible(visible);
                        on_complete(res);
                    }
                    BusRequest::NotifyPropertiesChanged { iface } => {
                        if properties_changed_invalidates_radio(&iface)
                            || name_owner_changed_invalidates_radio(&iface)
                        {
                            cached = None;
                            worker_dirty.store(true, Ordering::SeqCst);
                            let has_subs =
                                worker_subs.lock().map(|g| !g.is_empty()).unwrap_or(false);
                            if has_subs {
                                let snap = compute_radio(&mut cached);
                                let key = (
                                    snap.wifi_enabled.clone(),
                                    snap.wifi_ssid.clone(),
                                    snap.bt_powered.clone(),
                                );
                                if last_pushed.as_ref() != Some(&key) {
                                    last_pushed = Some(key);
                                    if let Ok(subs) = worker_subs.lock() {
                                        for sub in subs.iter() {
                                            let _ = std::panic::catch_unwind(
                                                std::panic::AssertUnwindSafe(|| sub(snap.clone())),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    BusRequest::InvalidateCache => {
                        cached = None;
                        worker_dirty.store(true, Ordering::SeqCst);
                    }
                    BusRequest::Shutdown => break,
                }
            }
            while let Ok(rem) = rx.try_recv() {
                complete_cancelled_request(rem, &worker_gate);
            }
            let mut g = worker_gate.lock().unwrap_or_else(|e| e.into_inner());
            g.closed = true;
            let leftover = std::mem::take(&mut g.pending_refresh);
            drop(g);
            if !leftover.is_empty() {
                let snap = shutdown_error_snapshot();
                for cb in leftover {
                    let _ =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cb(snap.clone())));
                }
            }
            let (lock, cvar) = &*worker_done;
            if let Ok(mut state) = lock.lock() {
                state.finished = true;
                state.shutting_down = false;
                state.detached_after_timeout = false;
                cvar.notify_all();
            }
        });
        Self {
            tx,
            dirty,
            stop,
            done,
            dispatch_gate,
            subscribers,
            close_fn: Box::new(move || backend.close_connections()),
            close_state: (StdMutex::new(CLOSE_NOT_STARTED), Condvar::new()),
            handle: StdMutex::new(Some(handle)),
        }
    }

    pub fn subscribe_radio_changes<F>(&self, cb: F)
    where
        F: Fn(RadioSnapshot) + Send + Sync + 'static,
    {
        if let Ok(mut guard) = self.subscribers.lock() {
            guard.push(Box::new(cb));
        }
    }

    pub fn sender(&self) -> mpsc::Sender<BusRequest> {
        self.tx.clone()
    }

    #[cfg(feature = "zbus-backend")]
    pub fn dirty_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.dirty)
    }

    pub fn invalidate(&self) {
        self.dirty.store(true, Ordering::SeqCst);
        let _ = self.tx.send(BusRequest::InvalidateCache);
    }

    #[cfg(test)]
    pub fn mark_properties_changed(&self, iface: &str) {
        if properties_changed_invalidates_radio(iface)
            || name_owner_changed_invalidates_radio(iface)
        {
            self.dirty.store(true, Ordering::SeqCst);
            let _ = self.tx.send(BusRequest::NotifyPropertiesChanged {
                iface: iface.to_string(),
            });
        }
    }

    /// Non-blocking radio refresh with coalescing under `dispatch_gate`.
    /// Accepted callbacks are guaranteed to run exactly once; rejected requests
    /// return `Err((err, on_complete))` immediately without losing `on_complete`.
    #[cfg_attr(not(feature = "zbus-backend"), allow(dead_code))]
    pub fn request_refresh_radio(
        &self,
        on_complete: RefreshCallback,
    ) -> Result<(), (SystemBusError, RefreshCallback)> {
        let Ok(mut gate) = self.dispatch_gate.lock() else {
            return Err((
                SystemBusError::Io("dispatch gate mutex poisoned".into()),
                on_complete,
            ));
        };
        if gate.closed || self.stop.load(Ordering::SeqCst) {
            return Err((
                SystemBusError::Disconnected("bus worker has been shut down".into()),
                on_complete,
            ));
        }
        if gate.pending_refresh.len() >= MAX_PENDING_REFRESH_CBS {
            return Err((
                SystemBusError::Timeout("pending radio refresh queue full".into()),
                on_complete,
            ));
        }
        let was_empty = gate.pending_refresh.is_empty();
        gate.pending_refresh.push(on_complete);
        if was_empty && self.tx.send(BusRequest::RefreshRadioAsync).is_err() {
            gate.closed = true;
            let cb = gate.pending_refresh.pop().expect("just pushed");
            return Err((
                SystemBusError::Disconnected("bus worker channel closed".into()),
                cb,
            ));
        }
        Ok(())
    }

    fn enqueue_void_request(
        &self,
        build: impl FnOnce(VoidCallback) -> BusRequest,
        on_complete: VoidCallback,
    ) -> Result<(), (SystemBusError, VoidCallback)> {
        let Ok(mut gate) = self.dispatch_gate.lock() else {
            return Err((
                SystemBusError::Io("dispatch gate mutex poisoned".into()),
                on_complete,
            ));
        };
        if gate.closed || self.stop.load(Ordering::SeqCst) {
            return Err((
                SystemBusError::Disconnected("bus worker has been shut down".into()),
                on_complete,
            ));
        }
        if let Err(mpsc::SendError(req)) = self.tx.send(build(on_complete)) {
            gate.closed = true;
            let recovered: VoidCallback = match req {
                BusRequest::SetWifiAsync { on_complete, .. }
                | BusRequest::SetBluetoothAsync { on_complete, .. }
                | BusRequest::SetOskVisibleAsync { on_complete, .. } => on_complete,
                _ => Box::new(|_| {}),
            };
            return Err((
                SystemBusError::Disconnected("bus worker channel closed".into()),
                recovered,
            ));
        }
        Ok(())
    }

    #[cfg_attr(not(feature = "zbus-backend"), allow(dead_code))]
    pub fn request_set_wifi(
        &self,
        enabled: bool,
        on_complete: VoidCallback,
    ) -> Result<(), (SystemBusError, VoidCallback)> {
        self.enqueue_void_request(
            |cb| BusRequest::SetWifiAsync {
                enabled,
                on_complete: cb,
            },
            on_complete,
        )
    }

    #[cfg_attr(not(feature = "zbus-backend"), allow(dead_code))]
    pub fn request_set_bluetooth(
        &self,
        powered: bool,
        on_complete: VoidCallback,
    ) -> Result<(), (SystemBusError, VoidCallback)> {
        self.enqueue_void_request(
            |cb| BusRequest::SetBluetoothAsync {
                powered,
                on_complete: cb,
            },
            on_complete,
        )
    }

    #[cfg_attr(not(feature = "zbus-backend"), allow(dead_code))]
    pub fn request_set_osk_visible(
        &self,
        visible: bool,
        on_complete: VoidCallback,
    ) -> Result<(), (SystemBusError, VoidCallback)> {
        self.enqueue_void_request(
            |cb| BusRequest::SetOskVisibleAsync {
                visible,
                on_complete: cb,
            },
            on_complete,
        )
    }

    pub fn refresh_radio(&self) -> Result<RadioSnapshot, SystemBusError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(BusRequest::RefreshRadio { reply: reply_tx })
            .map_err(|_| SystemBusError::Disconnected("bus worker channel closed".into()))?;
        reply_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|e| SystemBusError::Timeout(format!("bus worker timeout: {e}")))
    }

    pub fn set_wifi(&self, enabled: bool) -> Result<(), SystemBusError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(BusRequest::SetWifi {
                enabled,
                reply: reply_tx,
            })
            .map_err(|_| SystemBusError::Disconnected("bus worker channel closed".into()))?;
        reply_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|e| SystemBusError::Timeout(format!("bus worker timeout: {e}")))?
    }

    pub fn set_bluetooth(&self, powered: bool) -> Result<(), SystemBusError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(BusRequest::SetBluetooth {
                powered,
                reply: reply_tx,
            })
            .map_err(|_| SystemBusError::Disconnected("bus worker channel closed".into()))?;
        reply_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|e| SystemBusError::Timeout(format!("bus worker timeout: {e}")))?
    }

    pub fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(BusRequest::GetOskVisible { reply: reply_tx })
            .map_err(|_| SystemBusError::Disconnected("bus worker channel closed".into()))?;
        reply_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|e| SystemBusError::Timeout(format!("bus worker timeout: {e}")))?
    }

    pub fn set_osk_visible(&self, visible: bool) -> Result<(), SystemBusError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(BusRequest::SetOskVisible {
                visible,
                reply: reply_tx,
            })
            .map_err(|_| SystemBusError::Disconnected("bus worker channel closed".into()))?;
        reply_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|e| SystemBusError::Timeout(format!("bus worker timeout: {e}")))?
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn shutdown_state(&self) -> WorkerShutdownState {
        self.done
            .0
            .lock()
            .map(|s| worker_shutdown_state_from(&s))
            .unwrap_or(WorkerShutdownState::DetachedAfterTimeout)
    }

    #[cfg(test)]
    fn shutdown_state_observer(&self) -> Arc<(StdMutex<WorkerDoneState>, Condvar)> {
        Arc::clone(&self.done)
    }

    /// Stops the worker cleanly within `timeout`.
    /// Transitions `Running -> ShuttingDown -> Stopped` on clean exit, or
    /// `ShuttingDown -> DetachedAfterTimeout` if `timeout` expires before exit
    /// (retaining `handle` so a later call can observe completion and join cleanly).
    pub fn shutdown_bounded(&self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        let is_self_thread = self
            .handle
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(|h| h.thread().id() == std::thread::current().id())
            .unwrap_or(false);

        let (lock, cvar) = &*self.done;
        {
            let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
            if state.finished {
                drop(state);
                let close_done = self.ensure_close_once_bounded(deadline);
                if close_done && !is_self_thread {
                    let taken = self.handle.lock().unwrap_or_else(|e| e.into_inner()).take();
                    if let Some(h) = taken {
                        let _ = h.join();
                    }
                }
                return close_done;
            }
            if !state.detached_after_timeout {
                state.shutting_down = true;
            }
        }

        let cancelled_refresh = {
            let mut gate = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            gate.closed = true;
            self.stop.store(true, Ordering::SeqCst);
            let drained = std::mem::take(&mut gate.pending_refresh);
            let _ = self.tx.send(BusRequest::Shutdown);
            drained
        };
        if !cancelled_refresh.is_empty() {
            let snap = shutdown_error_snapshot();
            for cb in cancelled_refresh {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cb(snap.clone())));
            }
        }
        let close_done = self.ensure_close_once_bounded(deadline);

        let rem = deadline.saturating_duration_since(Instant::now());
        let finished = {
            let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            if guard.finished {
                true
            } else if is_self_thread || rem.is_zero() {
                let mut g = guard;
                if !g.finished {
                    g.detached_after_timeout = true;
                    g.shutting_down = false;
                }
                g.finished
            } else {
                let (mut g, _) = cvar
                    .wait_timeout_while(guard, rem, |st| !st.finished)
                    .unwrap_or_else(|e| e.into_inner());
                if !g.finished {
                    g.detached_after_timeout = true;
                    g.shutting_down = false;
                }
                g.finished
            }
        };

        if finished {
            if !is_self_thread {
                let taken = self.handle.lock().unwrap_or_else(|e| e.into_inner()).take();
                if let Some(h) = taken {
                    let _ = h.join();
                }
            }
            close_done
        } else {
            false
        }
    }

    fn ensure_close_once_bounded(&self, deadline: Instant) -> bool {
        let (lock, cvar) = &self.close_state;
        let mut st = lock.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            match *st {
                CLOSE_COMPLETED => return true,
                CLOSE_NOT_STARTED => {
                    *st = CLOSE_RUNNING;
                    drop(st);
                    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        (self.close_fn)()
                    }));
                    let mut st_after = lock.lock().unwrap_or_else(|e| e.into_inner());
                    if res.is_ok() {
                        *st_after = CLOSE_COMPLETED;
                    } else {
                        *st_after = CLOSE_NOT_STARTED;
                    }
                    cvar.notify_all();
                    return res.is_ok();
                }
                _ => {
                    let rem = deadline.saturating_duration_since(Instant::now());
                    if rem.is_zero() {
                        return false;
                    }
                    let (next, _) = cvar
                        .wait_timeout(st, rem)
                        .unwrap_or_else(|e| e.into_inner());
                    st = next;
                }
            }
        }
    }

    pub fn shutdown(&self) {
        let _ = self.shutdown_bounded(WORKER_SHUTDOWN_TIMEOUT);
    }
}

impl Drop for BackgroundBusWorker {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(feature = "zbus-backend")]
fn classify_dbus_error_name(name: &str, msg: String) -> SystemBusError {
    match name {
        "org.freedesktop.DBus.Error.AccessDenied" | "org.freedesktop.DBus.Error.AuthFailed" => {
            SystemBusError::PermissionDenied(msg)
        }
        "org.freedesktop.DBus.Error.TimedOut" | "org.freedesktop.DBus.Error.NoReply" => {
            SystemBusError::Timeout(msg)
        }
        "org.freedesktop.DBus.Error.ServiceUnknown"
        | "org.freedesktop.DBus.Error.NameHasNoOwner"
        | "org.freedesktop.DBus.Error.UnknownObject"
        | "org.freedesktop.DBus.Error.UnknownInterface" => SystemBusError::ServiceUnavailable(msg),
        "org.freedesktop.DBus.Error.UnknownMethod"
        | "org.freedesktop.DBus.Error.InvalidArgs"
        | "org.freedesktop.DBus.Error.InvalidSignature"
        | "org.freedesktop.DBus.Error.UnknownProperty"
        | "org.freedesktop.DBus.Error.PropertyReadOnly" => SystemBusError::InvalidCall(msg),
        "org.freedesktop.DBus.Error.Disconnected" | "org.freedesktop.DBus.Error.IOError" => {
            SystemBusError::Disconnected(msg)
        }
        _ => SystemBusError::MethodFailed(msg),
    }
}

#[cfg(feature = "zbus-backend")]
pub fn classify_zbus_error(err: &zbus::Error) -> SystemBusError {
    match err {
        zbus::Error::MethodError(name, detail, _) => {
            let msg = detail.clone().unwrap_or_else(|| name.as_str().to_string());
            classify_dbus_error_name(name.as_str(), msg)
        }
        zbus::Error::FDO(fdo_err) => {
            use zbus::fdo::Error as Fdo;
            let msg = fdo_err.to_string();
            match fdo_err.as_ref() {
                Fdo::AccessDenied(_) | Fdo::AuthFailed(_) => SystemBusError::PermissionDenied(msg),
                Fdo::TimedOut(_) | Fdo::NoReply(_) => SystemBusError::Timeout(msg),
                Fdo::ServiceUnknown(_)
                | Fdo::NameHasNoOwner(_)
                | Fdo::UnknownObject(_)
                | Fdo::UnknownInterface(_) => SystemBusError::ServiceUnavailable(msg),
                Fdo::UnknownMethod(_)
                | Fdo::InvalidArgs(_)
                | Fdo::InvalidSignature(_)
                | Fdo::UnknownProperty(_)
                | Fdo::PropertyReadOnly(_) => SystemBusError::InvalidCall(msg),
                Fdo::Disconnected(_) | Fdo::IOError(_) => SystemBusError::Disconnected(msg),
                _ => SystemBusError::MethodFailed(msg),
            }
        }
        zbus::Error::InputOutput(io_err) => {
            SystemBusError::Disconnected(format!("D-Bus socket I/O error: {io_err}"))
        }
        zbus::Error::Address(msg) | zbus::Error::Handshake(msg) => {
            SystemBusError::Disconnected(msg.clone())
        }
        _ => SystemBusError::Unknown(err.to_string()),
    }
}

#[cfg(feature = "zbus-backend")]
pub type ManagedObjects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

#[cfg(feature = "zbus-backend")]
pub fn extract_bluez_adapters(managed: &ManagedObjects) -> Vec<OwnedObjectPath> {
    let mut adapters: Vec<OwnedObjectPath> = managed
        .iter()
        .filter_map(|(path, ifaces)| {
            if ifaces.contains_key("org.bluez.Adapter1") {
                Some(path.clone())
            } else {
                None
            }
        })
        .collect();
    adapters.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    adapters
}

#[cfg(feature = "zbus-backend")]
pub fn parse_properties_changed_iface(msg: &zbus::Message) -> Option<String> {
    let hdr = msg.header();
    if hdr.interface().map(|i| i.as_str()) != Some("org.freedesktop.DBus.Properties")
        || hdr.member().map(|m| m.as_str()) != Some("PropertiesChanged")
    {
        return None;
    }
    let (iface, _changed, _invalidated): (String, HashMap<String, OwnedValue>, Vec<String>) =
        msg.body().deserialize().ok()?;
    Some(iface)
}

#[cfg(feature = "zbus-backend")]
pub fn parse_name_owner_changed(msg: &zbus::Message) -> Option<(String, String, String)> {
    let hdr = msg.header();
    if hdr.interface().map(|i| i.as_str()) != Some(DBUS_BUS_NAME)
        || hdr.member().map(|m| m.as_str()) != Some("NameOwnerChanged")
    {
        return None;
    }
    msg.body().deserialize().ok()
}

#[cfg(feature = "zbus-backend")]
pub fn build_radio_match_rules() -> Result<Vec<MatchRule<'static>>, SystemBusError> {
    let mut rules = Vec::with_capacity(4);
    for (sender, path_ns) in [(BLUEZ_BUS_NAME, BLUEZ_PATH_NS), (NM_BUS_NAME, NM_PATH_NS)] {
        let rule = MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(sender)
            .and_then(|b| b.interface("org.freedesktop.DBus.Properties"))
            .and_then(|b| b.member("PropertiesChanged"))
            .and_then(|b| b.path_namespace(path_ns))
            .map(|b| b.build())
            .map_err(|e| classify_zbus_error(&e))?;
        rules.push(rule);
    }
    for service in [BLUEZ_BUS_NAME, NM_BUS_NAME] {
        let rule = MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(DBUS_BUS_NAME)
            .and_then(|b| b.interface(DBUS_BUS_NAME))
            .and_then(|b| b.member("NameOwnerChanged"))
            .and_then(|b| b.path(DBUS_OBJECT_PATH))
            .and_then(|b| b.add_arg(service))
            .map(|b| b.build())
            .map_err(|e| classify_zbus_error(&e))?;
        rules.push(rule);
    }
    Ok(rules)
}

#[cfg(feature = "zbus-backend")]
pub fn next_listener_backoff(current: Duration) -> Duration {
    current.saturating_mul(2).min(LISTENER_BACKOFF_MAX)
}

#[cfg(feature = "zbus-backend")]
fn wait_backoff_or_stop(stop_wait: &(StdMutex<bool>, Condvar), delay: Duration) -> bool {
    let (lock, cvar) = stop_wait;
    let Ok(guard) = lock.lock() else {
        return true;
    };
    if *guard {
        return true;
    }
    let (g, _) = cvar
        .wait_timeout_while(guard, delay, |stopped| !*stopped)
        .unwrap_or_else(|e| e.into_inner());
    *g
}

#[cfg(feature = "zbus-backend")]
pub struct SignalListenerHandle {
    stop: Arc<AtomicBool>,
    stop_wait: Arc<(StdMutex<bool>, Condvar)>,
    active_conn: Arc<Mutex<Option<Connection>>>,
    handle: Option<thread::JoinHandle<()>>,
}

#[cfg(feature = "zbus-backend")]
impl SignalListenerHandle {
    pub fn spawn_system(dirty: Arc<AtomicBool>, tx: mpsc::Sender<BusRequest>) -> Self {
        Self::spawn_with_connector(
            || Connection::system().map_err(|e| classify_zbus_error(&e)),
            dirty,
            tx,
        )
    }

    pub fn spawn_with_connector<F>(
        connector: F,
        dirty: Arc<AtomicBool>,
        tx: mpsc::Sender<BusRequest>,
    ) -> Self
    where
        F: Fn() -> Result<Connection, SystemBusError> + Send + 'static,
    {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_wait = Arc::new((StdMutex::new(false), Condvar::new()));
        let active_conn = Arc::new(Mutex::new(None));
        let stop_t = Arc::clone(&stop);
        let wait_t = Arc::clone(&stop_wait);
        let conn_t = Arc::clone(&active_conn);

        let handle = thread::spawn(move || {
            run_signal_subscription_loop_with(&connector, &stop_t, &wait_t, &conn_t, &dirty, &tx);
        });

        Self {
            stop,
            stop_wait,
            active_conn,
            handle: Some(handle),
        }
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let (lock, cvar) = &*self.stop_wait;
        if let Ok(mut stopped) = lock.lock() {
            *stopped = true;
            cvar.notify_all();
        }
        let taken_conn = self.active_conn.lock().ok().and_then(|mut g| g.take());
        if let Some(conn) = taken_conn {
            let _ = conn.close();
        }
        if let Some(h) = self.handle.take() {
            if h.thread().id() != std::thread::current().id() {
                let _ = h.join();
            }
        }
    }
}

#[cfg(feature = "zbus-backend")]
impl Drop for SignalListenerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(feature = "zbus-backend")]
pub fn run_signal_subscription_loop_with<F>(
    connector: &F,
    stop: &AtomicBool,
    stop_wait: &(StdMutex<bool>, Condvar),
    active_conn: &Mutex<Option<Connection>>,
    dirty: &AtomicBool,
    tx: &mpsc::Sender<BusRequest>,
) where
    F: Fn() -> Result<Connection, SystemBusError>,
{
    let mut coalescer = SignalCoalescer::new(SIGNAL_DEBOUNCE);
    let mut backoff = LISTENER_BACKOFF_INITIAL;
    let mut is_reconnect = false;
    let Ok(rules) = build_radio_match_rules() else {
        return;
    };

    while !stop.load(Ordering::SeqCst) {
        let Ok(conn) = connector() else {
            if wait_backoff_or_stop(stop_wait, backoff) {
                return;
            }
            backoff = next_listener_backoff(backoff);
            continue;
        };
        if stop.load(Ordering::SeqCst) {
            let _ = conn.close();
            return;
        }
        if let Ok(mut guard) = active_conn.lock() {
            *guard = Some(conn.clone());
        }

        let Ok(dbus_proxy) = zbus::blocking::fdo::DBusProxy::new(&conn) else {
            if let Ok(mut guard) = active_conn.lock() {
                *guard = None;
            }
            let _ = conn.close();
            if wait_backoff_or_stop(stop_wait, backoff) {
                return;
            }
            backoff = next_listener_backoff(backoff);
            continue;
        };

        let mut added_rules = Vec::with_capacity(rules.len());
        let mut sub_failed = false;
        for rule in &rules {
            if dbus_proxy.add_match_rule(rule.clone()).is_err() {
                sub_failed = true;
                break;
            }
            added_rules.push(rule.clone());
        }
        if sub_failed {
            for r in added_rules {
                let _ = dbus_proxy.remove_match_rule(r);
            }
            if let Ok(mut guard) = active_conn.lock() {
                *guard = None;
            }
            let _ = conn.close();
            if wait_backoff_or_stop(stop_wait, backoff) {
                return;
            }
            backoff = next_listener_backoff(backoff);
            continue;
        }

        // Subscription succeeded: reset reconnect backoff and re-sync if this was a reconnect.
        backoff = LISTENER_BACKOFF_INITIAL;
        if is_reconnect {
            dirty.store(true, Ordering::SeqCst);
            let _ = tx.send(BusRequest::NotifyPropertiesChanged {
                iface: NM_BUS_NAME.to_string(),
            });
        }
        is_reconnect = true;

        let iter = MessageIterator::from(&conn);
        for item in iter {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let Ok(msg) = item else {
                break;
            };
            if let Some(iface) = parse_properties_changed_iface(&msg) {
                if properties_changed_invalidates_radio(&iface) {
                    dirty.store(true, Ordering::SeqCst);
                    if coalescer.should_emit(Instant::now()) {
                        let _ = tx.send(BusRequest::NotifyPropertiesChanged { iface });
                    }
                }
            } else if let Some((name, _old_owner, _new_owner)) = parse_name_owner_changed(&msg) {
                if name_owner_changed_invalidates_radio(&name) {
                    dirty.store(true, Ordering::SeqCst);
                    let _ = tx.send(BusRequest::NotifyPropertiesChanged { iface: name });
                }
            }
        }

        for r in added_rules {
            let _ = dbus_proxy.remove_match_rule(r);
        }
        let taken_conn = active_conn.lock().ok().and_then(|mut g| g.take());
        if let Some(c) = taken_conn {
            let _ = c.close();
        }
        if stop.load(Ordering::SeqCst) {
            return;
        }
        if wait_backoff_or_stop(stop_wait, backoff) {
            return;
        }
        backoff = next_listener_backoff(backoff);
    }
}

#[cfg(feature = "zbus-backend")]
#[derive(Default)]
struct CancelState {
    closed: bool,
    system: Option<Connection>,
    session: Option<Connection>,
}

#[cfg(feature = "zbus-backend")]
pub struct ZbusSystemBackend {
    system_conn: Mutex<Option<Connection>>,
    session_conn: Mutex<Option<Connection>>,
    // Lock order invariant: slot (system_conn/session_conn) -> cancel_state.
    // close_connections() ONLY locks cancel_state, never slot, preventing deadlocks.
    cancel_state: Mutex<CancelState>,
    system_address: Option<String>,
    session_address: Option<String>,
}

#[cfg(feature = "zbus-backend")]
impl ZbusSystemBackend {
    pub fn new() -> Self {
        Self {
            system_conn: Mutex::new(None),
            session_conn: Mutex::new(None),
            cancel_state: Mutex::new(CancelState::default()),
            system_address: None,
            session_address: None,
        }
    }

    #[cfg(test)]
    pub fn with_addresses(system_address: Option<String>, session_address: Option<String>) -> Self {
        Self {
            system_conn: Mutex::new(None),
            session_conn: Mutex::new(None),
            cancel_state: Mutex::new(CancelState::default()),
            system_address,
            session_address,
        }
    }

    fn connect_bus(
        is_system: bool,
        addr_override: Option<&str>,
    ) -> Result<Connection, SystemBusError> {
        match addr_override {
            Some(addr) => zbus::blocking::ConnectionBuilder::address(addr)
                .map_err(|e| classify_zbus_error(&e))?
                .build()
                .map_err(|e| classify_zbus_error(&e)),
            None if is_system => Connection::system().map_err(|e| classify_zbus_error(&e)),
            None => Connection::session().map_err(|e| classify_zbus_error(&e)),
        }
    }

    fn is_closed(&self) -> bool {
        self.cancel_state.lock().map(|s| s.closed).unwrap_or(true)
    }

    fn try_register_cancel_handle(
        &self,
        is_system: bool,
        conn: Connection,
    ) -> Result<(), SystemBusError> {
        let closed_now = {
            match self.cancel_state.lock() {
                Ok(mut state) => {
                    if state.closed {
                        true
                    } else {
                        if is_system {
                            state.system = Some(conn.clone());
                        } else {
                            state.session = Some(conn.clone());
                        }
                        false
                    }
                }
                Err(_) => true,
            }
        };
        if closed_now {
            let _ = conn.close();
            return Err(SystemBusError::Disconnected(
                "D-Bus backend closed during connect".into(),
            ));
        }
        Ok(())
    }

    fn clear_cancel_handle(&self, is_system: bool) {
        if let Ok(mut state) = self.cancel_state.lock() {
            if is_system {
                state.system = None;
            } else {
                state.session = None;
            }
        }
    }

    fn with_cached_conn<T>(
        &self,
        slot: &Mutex<Option<Connection>>,
        is_system: bool,
        addr_override: Option<&str>,
        f: impl Fn(&Connection) -> Result<T, SystemBusError>,
    ) -> Result<T, SystemBusError> {
        if self.is_closed() {
            return Err(SystemBusError::Disconnected(
                "D-Bus backend has been closed".into(),
            ));
        }
        let mut guard = slot
            .lock()
            .map_err(|_| SystemBusError::Io("D-Bus connection mutex poisoned".into()))?;
        if self.is_closed() {
            *guard = None;
            return Err(SystemBusError::Disconnected(
                "D-Bus backend has been closed".into(),
            ));
        }
        if guard.is_none() {
            let c = Self::connect_bus(is_system, addr_override)?;
            self.try_register_cancel_handle(is_system, c.clone())?;
            *guard = Some(c);
        }
        let conn = guard.as_ref().expect("initialized");
        match f(conn) {
            Err(err) if err.should_reconnect() => {
                *guard = None;
                self.clear_cancel_handle(is_system);
                if self.is_closed() {
                    return Err(SystemBusError::Disconnected(
                        "D-Bus backend has been closed".into(),
                    ));
                }
                let fresh = Self::connect_bus(is_system, addr_override)?;
                self.try_register_cancel_handle(is_system, fresh.clone())?;
                *guard = Some(fresh);
                f(guard.as_ref().expect("reconnected"))
            }
            other => other,
        }
    }

    fn with_system_conn<T>(
        &self,
        f: impl Fn(&Connection) -> Result<T, SystemBusError>,
    ) -> Result<T, SystemBusError> {
        self.with_cached_conn(&self.system_conn, true, self.system_address.as_deref(), f)
    }

    fn with_session_conn<T>(
        &self,
        f: impl Fn(&Connection) -> Result<T, SystemBusError>,
    ) -> Result<T, SystemBusError> {
        self.with_cached_conn(
            &self.session_conn,
            false,
            self.session_address.as_deref(),
            f,
        )
    }
    #[cfg(test)]
    fn read_wifi_ssid_from_operstate(
        &self,
        operstate_path: &Path,
    ) -> Result<String, SystemBusError> {
        self.read_wifi_ssid_with_operstate_path(operstate_path)
    }

    fn read_wifi_ssid_with_operstate_path(
        &self,
        operstate_path: &Path,
    ) -> Result<String, SystemBusError> {
        // Fast-path: if wlan0 is not operstate=up, skip D-Bus queries.
        if let Ok(state) = fs::read_to_string(operstate_path) {
            if state.trim() != "up" {
                return Ok(String::new());
            }
        }
        self.with_system_conn(|conn| {
            let nm = zbus::blocking::Proxy::new(conn, NM_BUS_NAME, NM_PATH_NS, NM_BUS_NAME)
                .map_err(|e| classify_zbus_error(&e))?;
            let devices: Vec<OwnedObjectPath> = nm
                .call("GetDevices", &())
                .map_err(|e| classify_zbus_error(&e))?;
            for dev_path in devices {
                let dev = zbus::blocking::Proxy::new(
                    conn,
                    NM_BUS_NAME,
                    dev_path.as_str(),
                    "org.freedesktop.NetworkManager.Device",
                )
                .map_err(|e| classify_zbus_error(&e))?;
                let dev_type: u32 = dev
                    .get_property("DeviceType")
                    .map_err(|e| classify_zbus_error(&e))?;
                if dev_type != 2 {
                    continue;
                }
                let wifi = zbus::blocking::Proxy::new(
                    conn,
                    NM_BUS_NAME,
                    dev_path.as_str(),
                    "org.freedesktop.NetworkManager.Device.Wireless",
                )
                .map_err(|e| classify_zbus_error(&e))?;
                let ap_path: OwnedObjectPath = wifi
                    .get_property("ActiveAccessPoint")
                    .map_err(|e| classify_zbus_error(&e))?;
                if ap_path.as_str() == "/" {
                    continue;
                }
                let ap = zbus::blocking::Proxy::new(
                    conn,
                    NM_BUS_NAME,
                    ap_path.as_str(),
                    "org.freedesktop.NetworkManager.AccessPoint",
                )
                .map_err(|e| classify_zbus_error(&e))?;
                let ssid_bytes: Vec<u8> = ap
                    .get_property("Ssid")
                    .map_err(|e| classify_zbus_error(&e))?;
                return Ok(String::from_utf8_lossy(&ssid_bytes).to_string());
            }
            Ok(String::new())
        })
    }
}

#[cfg(feature = "zbus-backend")]
impl Default for ZbusSystemBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "zbus-backend")]
impl SystemBackend for ZbusSystemBackend {
    fn read_wifi_enabled(&self) -> Result<bool, SystemBusError> {
        self.with_system_conn(|conn| {
            let proxy = zbus::blocking::Proxy::new(conn, NM_BUS_NAME, NM_PATH_NS, NM_BUS_NAME)
                .map_err(|e| classify_zbus_error(&e))?;
            proxy
                .get_property::<bool>("WirelessEnabled")
                .map_err(|e| classify_zbus_error(&e))
        })
    }

    fn set_wifi_enabled(&self, enabled: bool) -> Result<(), SystemBusError> {
        self.with_system_conn(|conn| {
            let proxy = zbus::blocking::Proxy::new(conn, NM_BUS_NAME, NM_PATH_NS, NM_BUS_NAME)
                .map_err(|e| classify_zbus_error(&e))?;
            proxy
                .set_property("WirelessEnabled", enabled)
                .map_err(|e| classify_zbus_error(&zbus::Error::from(e)))
        })
    }

    fn read_wifi_ssid(&self) -> Result<String, SystemBusError> {
        self.read_wifi_ssid_with_operstate_path(Path::new("/sys/class/net/wlan0/operstate"))
    }

    fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError> {
        self.with_system_conn(|conn| {
            let obj_mgr = zbus::blocking::Proxy::new(
                conn,
                BLUEZ_BUS_NAME,
                "/",
                "org.freedesktop.DBus.ObjectManager",
            )
            .map_err(|e| classify_zbus_error(&e))?;
            let managed: ManagedObjects = obj_mgr
                .call("GetManagedObjects", &())
                .map_err(|e| classify_zbus_error(&e))?;
            Ok(extract_bluez_adapters(&managed)
                .into_iter()
                .map(|p| p.to_string())
                .collect())
        })
    }

    fn read_bt_powered(&self) -> Result<bool, SystemBusError> {
        // Fast-path: if no hci0/hci* exists in sysfs, avoid D-Bus wakeups.
        if !Path::new("/sys/class/bluetooth/hci0").exists() {
            let has_hci = fs::read_dir("/sys/class/bluetooth")
                .ok()
                .map(|mut it| it.next().is_some())
                .unwrap_or(false);
            if !has_hci {
                return Ok(false);
            }
        }
        let adapters = self.discover_bt_adapters()?;
        let Some(first) = adapters.first() else {
            return Ok(false);
        };
        self.with_system_conn(|conn| {
            let proxy = zbus::blocking::Proxy::new(
                conn,
                BLUEZ_BUS_NAME,
                first.as_str(),
                "org.bluez.Adapter1",
            )
            .map_err(|e| classify_zbus_error(&e))?;
            proxy
                .get_property::<bool>("Powered")
                .map_err(|e| classify_zbus_error(&e))
        })
    }

    fn set_bt_powered(&self, powered: bool) -> Result<(), SystemBusError> {
        let adapters = self.discover_bt_adapters()?;
        let Some(first) = adapters.first() else {
            return Err(SystemBusError::ServiceUnavailable(
                "no org.bluez.Adapter1 discovered".to_string(),
            ));
        };
        self.with_system_conn(|conn| {
            let proxy = zbus::blocking::Proxy::new(
                conn,
                BLUEZ_BUS_NAME,
                first.as_str(),
                "org.bluez.Adapter1",
            )
            .map_err(|e| classify_zbus_error(&e))?;
            proxy
                .set_property("Powered", powered)
                .map_err(|e| classify_zbus_error(&zbus::Error::from(e)))
        })
    }

    fn resolve_session_path(&self, pid: u32) -> Result<String, SystemBusError> {
        self.with_system_conn(|conn| {
            let mgr = zbus::blocking::Proxy::new(
                conn,
                "org.freedesktop.login1",
                "/org/freedesktop/login1",
                "org.freedesktop.login1.Manager",
            )
            .map_err(|e| classify_zbus_error(&e))?;
            let path: OwnedObjectPath = mgr
                .call("GetSessionByPID", &(pid,))
                .map_err(|e| classify_zbus_error(&e))?;
            Ok(path.to_string())
        })
    }

    fn set_brightness_logind(
        &self,
        subsystem: &str,
        name: &str,
        raw: u32,
    ) -> Result<(), SystemBusError> {
        let session_path = self.resolve_session_path(std::process::id())?;
        self.with_system_conn(|conn| {
            let proxy = zbus::blocking::Proxy::new(
                conn,
                "org.freedesktop.login1",
                session_path.as_str(),
                "org.freedesktop.login1.Session",
            )
            .map_err(|e| classify_zbus_error(&e))?;
            proxy
                .call::<_, _, ()>("SetBrightness", &(subsystem, name, raw))
                .map_err(|e| classify_zbus_error(&e))
        })
    }

    fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
        self.with_session_conn(|conn| {
            let proxy =
                zbus::blocking::Proxy::new(conn, "sm.puri.OSK0", "/sm/puri/OSK0", "sm.puri.OSK0")
                    .map_err(|e| classify_zbus_error(&e))?;
            proxy
                .get_property::<bool>("Visible")
                .map_err(|e| classify_zbus_error(&e))
        })
    }

    fn set_osk_visible(&self, visible: bool) -> Result<(), SystemBusError> {
        crate::system::ensure_osk_running();
        self.with_session_conn(|conn| {
            let proxy =
                zbus::blocking::Proxy::new(conn, "sm.puri.OSK0", "/sm/puri/OSK0", "sm.puri.OSK0")
                    .map_err(|e| classify_zbus_error(&e))?;
            proxy
                .call::<_, _, ()>("SetVisible", &(visible,))
                .map_err(|e| classify_zbus_error(&e))
        })
    }

    fn close_connections(&self) {
        let (sys, ses) = {
            if let Ok(mut state) = self.cancel_state.lock() {
                state.closed = true;
                (state.system.take(), state.session.take())
            } else {
                (None, None)
            }
        };
        if let Some(sys) = sys {
            let _ = sys.close();
        }
        if let Some(ses) = ses {
            let _ = ses.close();
        }
    }
}

/// Facade bundling the worker and signal listener for `system.rs`.
#[cfg(feature = "zbus-backend")]
pub struct BusFacade {
    pub worker: BackgroundBusWorker,
    listener: StdMutex<SignalListenerHandle>,
}

#[cfg(feature = "zbus-backend")]
impl BusFacade {
    pub fn start_system() -> Self {
        let worker = BackgroundBusWorker::spawn(ZbusSystemBackend::new());
        let listener = SignalListenerHandle::spawn_system(worker.dirty_flag(), worker.sender());
        Self {
            worker,
            listener: StdMutex::new(listener),
        }
    }

    pub fn shutdown(&self) {
        if let Ok(mut l) = self.listener.lock() {
            l.stop();
        }
        self.worker.shutdown();
    }
}

#[cfg(feature = "zbus-backend")]
use crate::system::{classify_nm_reason, WifiConnectError};

#[cfg(feature = "zbus-backend")]
fn find_wifi_device_path(conn: &Connection) -> Result<OwnedObjectPath, WifiConnectError> {
    let proxy = zbus::blocking::Proxy::new(
        conn,
        NM_BUS_NAME,
        NM_PATH_NS,
        "org.freedesktop.NetworkManager",
    )
    .map_err(|e| WifiConnectError::ServiceUnavailable(e.to_string()))?;
    let devices: Vec<OwnedObjectPath> = proxy
        .call("GetAllDevices", &())
        .map_err(|e| WifiConnectError::ServiceUnavailable(e.to_string()))?;
    for dev in devices {
        let dtype = zbus::blocking::Proxy::new(
            conn,
            NM_BUS_NAME,
            dev.as_str(),
            "org.freedesktop.NetworkManager.Device",
        )
        .ok()
        .and_then(|dproxy| dproxy.get_property::<u32>("DeviceType").ok());
        if dtype == Some(2) {
            return Ok(dev);
        }
    }
    Err(WifiConnectError::NetworkUnreachable)
}

#[cfg(feature = "zbus-backend")]
fn find_saved_wifi_connection(conn: &Connection, ssid: &str) -> Option<OwnedObjectPath> {
    let settings = zbus::blocking::Proxy::new(
        conn,
        NM_BUS_NAME,
        "/org/freedesktop/NetworkManager/Settings",
        "org.freedesktop.NetworkManager.Settings",
    )
    .ok()?;
    let conns: Vec<OwnedObjectPath> = settings.call("ListConnections", &()).ok()?;
    for cpath in conns {
        let Ok(cproxy) = zbus::blocking::Proxy::new(
            conn,
            NM_BUS_NAME,
            cpath.as_str(),
            "org.freedesktop.NetworkManager.Settings.Connection",
        ) else {
            continue;
        };
        let Ok(map): Result<HashMap<String, HashMap<String, OwnedValue>>, _> =
            cproxy.call("GetSettings", &())
        else {
            continue;
        };
        let is_wifi = map
            .get("connection")
            .and_then(|c| c.get("type"))
            .and_then(|v| <&str>::try_from(v).ok())
            == Some("802-11-wireless");
        if !is_wifi {
            continue;
        }
        if let Some(zbus::zvariant::Value::Array(arr)) = map
            .get("802-11-wireless")
            .and_then(|w| w.get("ssid"))
            .map(|v| &**v)
        {
            let raw_ssid: Vec<u8> = arr.iter().filter_map(|el| u8::try_from(el).ok()).collect();
            if raw_ssid == ssid.as_bytes() {
                drop(cproxy);
                return Some(cpath);
            }
        }
    }
    None
}

#[cfg(feature = "zbus-backend")]
pub fn has_saved_wifi_profile_zbus(ssid: &str) -> bool {
    let Ok(conn) = Connection::system() else {
        return false;
    };
    find_saved_wifi_connection(&conn, ssid).is_some()
}

/// Connects to Wi-Fi strictly over NetworkManager D-Bus without exposing secrets in argv/files/logs.
#[cfg(feature = "zbus-backend")]
pub fn connect_wifi_zbus(
    ssid: &str,
    password: Option<&str>,
    security_label: &str,
    save_profile: bool,
) -> Result<(), WifiConnectError> {
    let conn =
        Connection::system().map_err(|e| WifiConnectError::ServiceUnavailable(e.to_string()))?;
    let dev_path = find_wifi_device_path(&conn)?;
    let nm = zbus::blocking::Proxy::new(
        &conn,
        NM_BUS_NAME,
        NM_PATH_NS,
        "org.freedesktop.NetworkManager",
    )
    .map_err(|e| WifiConnectError::ServiceUnavailable(e.to_string()))?;

    let active_path: OwnedObjectPath = match password.filter(|p| !p.is_empty()) {
        None => {
            if let Some(saved) = find_saved_wifi_connection(&conn, ssid) {
                let root: zbus::zvariant::ObjectPath<'_> =
                    zbus::zvariant::ObjectPath::try_from("/")
                        .map_err(|e| WifiConnectError::Other(e.to_string()))?;
                nm.call("ActivateConnection", &(saved, dev_path.clone(), root))
                    .map_err(|e| WifiConnectError::Other(e.to_string()))?
            } else if !security_label.is_empty() && security_label != "Açık" {
                return Err(WifiConnectError::PasswordRequired);
            } else {
                let mut conn_sec: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
                conn_sec.insert("id", zbus::zvariant::Value::from(ssid));
                conn_sec.insert("type", zbus::zvariant::Value::from("802-11-wireless"));
                conn_sec.insert("autoconnect", zbus::zvariant::Value::from(save_profile));

                let mut wifi_sec: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
                wifi_sec.insert(
                    "ssid",
                    zbus::zvariant::Value::from(ssid.as_bytes().to_vec()),
                );
                wifi_sec.insert("mode", zbus::zvariant::Value::from("infrastructure"));

                let mut settings: HashMap<&str, HashMap<&str, zbus::zvariant::Value<'_>>> =
                    HashMap::new();
                settings.insert("connection", conn_sec);
                settings.insert("802-11-wireless", wifi_sec);

                let root: zbus::zvariant::ObjectPath<'_> =
                    zbus::zvariant::ObjectPath::try_from("/")
                        .map_err(|e| WifiConnectError::Other(e.to_string()))?;
                let (_settings_path, ac_path): (OwnedObjectPath, OwnedObjectPath) = nm
                    .call(
                        "AddAndActivateConnection",
                        &(settings, dev_path.clone(), root),
                    )
                    .map_err(|e| WifiConnectError::Other(e.to_string()))?;
                ac_path
            }
        }
        Some(pw) => {
            let mut conn_sec: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
            conn_sec.insert("id", zbus::zvariant::Value::from(ssid));
            conn_sec.insert("type", zbus::zvariant::Value::from("802-11-wireless"));
            conn_sec.insert("autoconnect", zbus::zvariant::Value::from(save_profile));

            let mut wifi_sec: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
            wifi_sec.insert(
                "ssid",
                zbus::zvariant::Value::from(ssid.as_bytes().to_vec()),
            );
            wifi_sec.insert("mode", zbus::zvariant::Value::from("infrastructure"));

            let key_mgmt = if security_label.contains("WPA3") && !security_label.contains("WPA2") {
                "sae"
            } else {
                "wpa-psk"
            };
            let mut wsec: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
            wsec.insert("key-mgmt", zbus::zvariant::Value::from(key_mgmt));
            wsec.insert("psk", zbus::zvariant::Value::from(pw));

            let mut settings: HashMap<&str, HashMap<&str, zbus::zvariant::Value<'_>>> =
                HashMap::new();
            settings.insert("connection", conn_sec);
            settings.insert("802-11-wireless", wifi_sec);
            settings.insert("802-11-wireless-security", wsec);

            let root: zbus::zvariant::ObjectPath<'_> = zbus::zvariant::ObjectPath::try_from("/")
                .map_err(|e| WifiConnectError::Other(e.to_string()))?;
            let (_settings_path, ac_path): (OwnedObjectPath, OwnedObjectPath) = nm
                .call(
                    "AddAndActivateConnection",
                    &(settings, dev_path.clone(), root),
                )
                .map_err(|e| WifiConnectError::Other(e.to_string()))?;
            ac_path
        }
    };

    let ac_proxy = zbus::blocking::Proxy::new(
        &conn,
        NM_BUS_NAME,
        active_path.as_str(),
        "org.freedesktop.NetworkManager.Connection.Active",
    )
    .map_err(|e| WifiConnectError::Other(e.to_string()))?;
    let dev_proxy = zbus::blocking::Proxy::new(
        &conn,
        NM_BUS_NAME,
        dev_path.as_str(),
        "org.freedesktop.NetworkManager.Device",
    )
    .ok();

    let deadline = Instant::now() + Duration::from_secs(18);
    while Instant::now() < deadline {
        match ac_proxy.get_property::<u32>("State") {
            Ok(2) => return Ok(()),
            Ok(4) | Err(_) => {
                let reason = dev_proxy
                    .as_ref()
                    .and_then(|d| d.get_property::<(u32, u32)>("StateReason").ok())
                    .map(|(_st, r)| r)
                    .unwrap_or(0);
                return Err(if reason == 0 {
                    WifiConnectError::WrongPassword
                } else {
                    classify_nm_reason(reason)
                });
            }
            Ok(_) => {}
        }
        thread::sleep(Duration::from_millis(200));
    }
    Err(WifiConnectError::Timeout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    struct MockBackend {
        calls: Arc<AtomicUsize>,
        delay: Duration,
        wifi_err: Option<SystemBusError>,
    }

    impl SystemBackend for MockBackend {
        fn read_wifi_enabled(&self) -> Result<bool, SystemBusError> {
            if !self.delay.is_zero() {
                thread::sleep(self.delay);
            }
            self.calls.fetch_add(1, Ordering::Relaxed);
            match &self.wifi_err {
                Some(e) => Err(e.clone()),
                None => Ok(true),
            }
        }
        fn set_wifi_enabled(&self, _enabled: bool) -> Result<(), SystemBusError> {
            Ok(())
        }
        fn read_wifi_ssid(&self) -> Result<String, SystemBusError> {
            Ok("TestNet".to_string())
        }
        #[cfg(feature = "zbus-backend")]
        fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError> {
            Ok(vec!["/org/bluez/hci0".to_string()])
        }
        fn read_bt_powered(&self) -> Result<bool, SystemBusError> {
            Ok(true)
        }
        fn set_bt_powered(&self, _powered: bool) -> Result<(), SystemBusError> {
            Ok(())
        }
        fn resolve_session_path(&self, pid: u32) -> Result<String, SystemBusError> {
            Ok(format!("/org/freedesktop/login1/session/_3{pid}"))
        }
        fn set_brightness_logind(&self, _s: &str, _n: &str, _r: u32) -> Result<(), SystemBusError> {
            Ok(())
        }
        fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
            Ok(false)
        }
        fn set_osk_visible(&self, _v: bool) -> Result<(), SystemBusError> {
            Ok(())
        }
    }

    #[test]
    fn background_worker_caches_and_invalidates_on_write_and_signal() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls: Arc::clone(&calls),
            delay: Duration::ZERO,
            wifi_err: Some(SystemBusError::ServiceUnavailable("nm down".into())),
        });

        let snap1 = worker.refresh_radio().unwrap();
        assert!(matches!(
            snap1.wifi_enabled,
            Err(SystemBusError::ServiceUnavailable(_))
        ));
        assert_eq!(calls.load(Ordering::Relaxed), 1);

        let _ = worker.refresh_radio().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 1);

        worker.set_wifi(true).unwrap();
        let _ = worker.refresh_radio().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 2);

        worker.mark_properties_changed("org.freedesktop.UPower");
        let _ = worker.refresh_radio().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 2);

        worker.mark_properties_changed("org.bluez.Adapter1");
        let _ = worker.refresh_radio().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 3);

        worker.set_bluetooth(false).unwrap();
        worker.invalidate();
        let _ = worker.refresh_radio().unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 4);

        assert!(!worker.get_osk_visible().unwrap());
        worker.set_osk_visible(true).unwrap();
    }

    #[test]
    fn worker_shutdown_is_idempotent_and_rejects_pending_calls() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(40),
            wifi_err: None,
        });
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Running);
        let tx = worker.sender();
        let (r_tx, r_rx) = mpsc::channel();
        tx.send(BusRequest::RefreshRadio { reply: r_tx }).unwrap();

        assert!(worker.shutdown_bounded(Duration::from_millis(500)));
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);
        // Second call after clean stop must still return true / Stopped.
        assert!(worker.shutdown_bounded(Duration::from_millis(10)));
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);

        let _ = r_rx.recv();
        let err = worker.refresh_radio().unwrap_err();
        assert!(matches!(err, SystemBusError::Disconnected(_)));
    }

    #[test]
    fn worker_shutdown_bounded_detaches_then_transitions_to_stopped_after_completion() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(220),
            wifi_err: None,
        });
        let tx = worker.sender();
        let (r_tx, _r_rx) = mpsc::channel();
        tx.send(BusRequest::RefreshRadio { reply: r_tx }).unwrap();
        // Give the worker a moment to enter the 220 ms sleep.
        thread::sleep(Duration::from_millis(20));

        let t0 = Instant::now();
        assert!(!worker.shutdown_bounded(Duration::from_millis(40)));
        assert!(t0.elapsed() < Duration::from_millis(120));
        assert_eq!(
            worker.shutdown_state(),
            WorkerShutdownState::DetachedAfterTimeout
        );

        // Second call while worker is STILL sleeping MUST NOT falsely return true!
        assert!(!worker.shutdown_bounded(Duration::from_millis(20)));
        assert_eq!(
            worker.shutdown_state(),
            WorkerShutdownState::DetachedAfterTimeout
        );

        // Once the worker finishes its 220ms call, state transitions to Stopped and joins.
        thread::sleep(Duration::from_millis(220));
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);
        assert!(worker.shutdown_bounded(Duration::from_millis(10)));
    }

    #[test]
    fn worker_shutdown_reports_shutting_down_while_waiting_then_stopped() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(120),
            wifi_err: None,
        });
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Running);
        let observer = worker.shutdown_state_observer();
        let tx = worker.sender();
        let (r_tx, _r_rx) = mpsc::channel();
        tx.send(BusRequest::RefreshRadio { reply: r_tx }).unwrap();
        thread::sleep(Duration::from_millis(20));

        let jh = thread::spawn(move || {
            thread::sleep(Duration::from_millis(35));
            observer
                .0
                .lock()
                .map(|s| worker_shutdown_state_from(&s))
                .unwrap()
        });

        assert!(worker.shutdown_bounded(Duration::from_millis(400)));
        assert_eq!(jh.join().unwrap(), WorkerShutdownState::ShuttingDown);
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);
    }

    #[test]
    fn dispatch_does_not_block_caller_thread_when_bus_is_slow() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(120),
            wifi_err: None,
        });
        let tx = worker.sender();
        let (r_tx, r_rx) = mpsc::channel();
        let start = Instant::now();
        tx.send(BusRequest::RefreshRadio { reply: r_tx }).unwrap();
        assert!(start.elapsed() < Duration::from_millis(10));
        let snap = r_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(snap.wifi_enabled, Ok(true));
    }

    #[test]
    fn request_refresh_radio_is_non_blocking_and_coalesces_on_slow_backend() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls: Arc::clone(&calls),
            delay: Duration::from_millis(180),
            wifi_err: None,
        });
        let (done_tx, done_rx) = mpsc::channel();
        let start = Instant::now();
        for i in 0..6 {
            let tx_c = done_tx.clone();
            assert!(worker
                .request_refresh_radio(Box::new(move |snap| {
                    let _ = tx_c.send((i, snap.wifi_enabled));
                }))
                .is_ok());
        }
        // All 6 public API calls must return immediately without waiting for the 180ms backend!
        assert!(start.elapsed() < Duration::from_millis(20));
        let results: Vec<_> = (0..6)
            .map(|_| done_rx.recv_timeout(Duration::from_secs(2)).unwrap())
            .collect();
        assert_eq!(results.len(), 6);
        assert!(results.iter().all(|(_, res)| *res == Ok(true)));
        // Coalesced into a single backend read!
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn refresh_queue_cap_explicitly_rejects_and_returns_callback_without_silent_drop() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(200),
            wifi_err: None,
        });
        let (done_tx, done_rx) = mpsc::channel();
        for i in 0..MAX_PENDING_REFRESH_CBS {
            let tx_c = done_tx.clone();
            assert!(worker
                .request_refresh_radio(Box::new(move |snap| {
                    let _ = tx_c.send((i, snap.wifi_enabled.is_ok()));
                }))
                .is_ok());
        }
        // 17th request must be explicitly rejected, returning the untouched callback!
        let rejected = worker.request_refresh_radio(Box::new(|_| {}));
        assert!(matches!(rejected, Err((SystemBusError::Timeout(_), _))));
        let results: Vec<_> = (0..MAX_PENDING_REFRESH_CBS)
            .map(|_| done_rx.recv_timeout(Duration::from_secs(2)).unwrap())
            .collect();
        assert_eq!(results.len(), MAX_PENDING_REFRESH_CBS);
        assert!(results.iter().all(|(_, ok)| *ok));
    }

    #[test]
    fn shutdown_completes_accepted_callbacks_and_rejects_new_requests_atomically() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(120),
            wifi_err: None,
        });
        let (tx, rx) = mpsc::channel();
        let tx_refresh = tx.clone();
        assert!(worker
            .request_refresh_radio(Box::new(move |snap| {
                let _ = tx_refresh.send(("refresh", snap.wifi_enabled.is_err()));
            }))
            .is_ok());
        let tx_wifi = tx.clone();
        assert!(worker
            .request_set_wifi(
                true,
                Box::new(move |res| {
                    let _ = tx_wifi.send(("wifi", res.is_err()));
                }),
            )
            .is_ok());

        let _ = worker.shutdown_bounded(Duration::from_millis(500));

        // Both accepted callbacks MUST have been invoked exactly once (no silent drop).
        let got: Vec<_> = (0..2)
            .map(|_| rx.recv_timeout(Duration::from_secs(2)).unwrap())
            .collect();
        assert_eq!(got.len(), 2);

        // New requests after shutdown MUST be rejected synchronously.
        assert!(matches!(
            worker.request_refresh_radio(Box::new(|_| {})),
            Err((SystemBusError::Disconnected(_), _))
        ));
        assert!(matches!(
            worker.request_set_wifi(false, Box::new(|_| {})),
            Err((SystemBusError::Disconnected(_), _))
        ));
        assert!(matches!(
            worker.request_set_bluetooth(false, Box::new(|_| {})),
            Err((SystemBusError::Disconnected(_), _))
        ));
        assert!(matches!(
            worker.request_set_osk_visible(false, Box::new(|_| {})),
            Err((SystemBusError::Disconnected(_), _))
        ));
    }

    #[test]
    fn concurrent_requests_and_shutdown_invoke_every_accepted_callback_exactly_once() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = Arc::new(BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(5),
            wifi_err: None,
        }));

        const THREADS: usize = 6;
        const ITERS_PER_THREAD: usize = 20;
        let accepted_counts: Arc<StdMutex<Vec<Arc<AtomicUsize>>>> =
            Arc::new(StdMutex::new(Vec::new()));
        let rejected_counts: Arc<StdMutex<Vec<Arc<AtomicUsize>>>> =
            Arc::new(StdMutex::new(Vec::new()));

        let mut handles = Vec::new();
        for t in 0..THREADS {
            let w = Arc::clone(&worker);
            let acc = Arc::clone(&accepted_counts);
            let rej = Arc::clone(&rejected_counts);
            handles.push(std::thread::spawn(move || {
                for i in 0..ITERS_PER_THREAD {
                    let count = Arc::new(AtomicUsize::new(0));
                    let c_cb = Arc::clone(&count);
                    let res = match (t + i) % 3 {
                        0 => w
                            .request_refresh_radio(Box::new(move |_| {
                                c_cb.fetch_add(1, Ordering::SeqCst);
                            }))
                            .map_err(|(e, _)| e),
                        1 => w
                            .request_set_wifi(
                                i % 2 == 0,
                                Box::new(move |_| {
                                    c_cb.fetch_add(1, Ordering::SeqCst);
                                }),
                            )
                            .map_err(|(e, _)| e),
                        _ => w
                            .request_set_bluetooth(
                                i % 2 == 0,
                                Box::new(move |_| {
                                    c_cb.fetch_add(1, Ordering::SeqCst);
                                }),
                            )
                            .map_err(|(e, _)| e),
                    };
                    match res {
                        Ok(()) => acc.lock().unwrap().push(count),
                        Err(_) => rej.lock().unwrap().push(count),
                    }
                    if i == ITERS_PER_THREAD / 2 && t == 0 {
                        let _ = w.shutdown_bounded(Duration::from_secs(2));
                    }
                }
            }));
        }

        for h in handles {
            h.join().expect("worker stress thread panicked");
        }
        assert!(worker.shutdown_bounded(Duration::from_secs(2)));

        let accepted = accepted_counts.lock().unwrap();
        let rejected = rejected_counts.lock().unwrap();
        assert!(!accepted.is_empty());
        assert!(accepted.iter().all(|c| c.load(Ordering::SeqCst) == 1));
        assert!(rejected.iter().all(|c| c.load(Ordering::SeqCst) == 0));

        // Post-shutdown requests must be rejected synchronously.
        assert!(matches!(
            worker.request_refresh_radio(Box::new(|_| {})),
            Err((SystemBusError::Disconnected(_), _))
        ));
    }

    #[test]
    fn concurrent_shutdown_bounded_calls_close_fn_once_and_joins_cleanly() {
        struct CountingCloseBackend(Arc<AtomicUsize>);
        impl SystemBackend for CountingCloseBackend {
            fn read_wifi_enabled(&self) -> Result<bool, SystemBusError> {
                Ok(true)
            }
            fn read_wifi_ssid(&self) -> Result<String, SystemBusError> {
                Ok("TestNet".into())
            }
            fn read_bt_powered(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
            #[cfg(feature = "zbus-backend")]
            fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError> {
                Ok(Vec::new())
            }
            fn set_wifi_enabled(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn set_bt_powered(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn resolve_session_path(&self, _: u32) -> Result<String, SystemBusError> {
                Ok(String::new())
            }
            fn set_brightness_logind(
                &self,
                _: &str,
                _: &str,
                _: u32,
            ) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
            fn set_osk_visible(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn close_connections(&self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        let close_count = Arc::new(AtomicUsize::new(0));
        let worker = Arc::new(BackgroundBusWorker::spawn(CountingCloseBackend(
            Arc::clone(&close_count),
        )));
        let barrier = Arc::new(std::sync::Barrier::new(6));
        let mut handles = Vec::new();
        for _ in 0..6 {
            let w = Arc::clone(&worker);
            let b = Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                b.wait();
                w.shutdown_bounded(Duration::from_secs(2))
            }));
        }
        for h in handles {
            assert!(h.join().unwrap());
        }
        assert_eq!(close_count.load(Ordering::SeqCst), 1);
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);
    }

    #[test]
    fn close_fn_panic_allows_retry_and_worker_still_terminates() {
        struct PanicOnceCloseBackend(Arc<AtomicUsize>);
        impl SystemBackend for PanicOnceCloseBackend {
            fn read_wifi_enabled(&self) -> Result<bool, SystemBusError> {
                Ok(true)
            }
            fn read_wifi_ssid(&self) -> Result<String, SystemBusError> {
                Ok("TestNet".into())
            }
            fn read_bt_powered(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
            #[cfg(feature = "zbus-backend")]
            fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError> {
                Ok(Vec::new())
            }
            fn set_wifi_enabled(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn set_bt_powered(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn resolve_session_path(&self, _: u32) -> Result<String, SystemBusError> {
                Ok(String::new())
            }
            fn set_brightness_logind(
                &self,
                _: &str,
                _: &str,
                _: u32,
            ) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
            fn set_osk_visible(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn close_connections(&self) {
                let n = self.0.fetch_add(1, Ordering::SeqCst);
                if n == 0 {
                    panic!("simulated close_fn panic");
                }
            }
        }

        let close_count = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(PanicOnceCloseBackend(Arc::clone(&close_count)));
        assert!(!worker.shutdown_bounded(Duration::from_secs(2)));
        assert_eq!(close_count.load(Ordering::SeqCst), 1);
        assert!(worker.shutdown_bounded(Duration::from_secs(2)));
        assert_eq!(close_count.load(Ordering::SeqCst), 2);
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);
    }

    #[test]
    fn concurrent_shutdown_waits_for_close_fn_completion_before_returning() {
        struct BarrierCloseBackend {
            entered_tx: mpsc::Sender<()>,
            release_rx: StdMutex<mpsc::Receiver<()>>,
            finished: Arc<AtomicBool>,
        }
        impl SystemBackend for BarrierCloseBackend {
            fn read_wifi_enabled(&self) -> Result<bool, SystemBusError> {
                Ok(true)
            }
            fn read_wifi_ssid(&self) -> Result<String, SystemBusError> {
                Ok("TestNet".into())
            }
            fn read_bt_powered(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
            #[cfg(feature = "zbus-backend")]
            fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError> {
                Ok(Vec::new())
            }
            fn set_wifi_enabled(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn set_bt_powered(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn resolve_session_path(&self, _: u32) -> Result<String, SystemBusError> {
                Ok(String::new())
            }
            fn set_brightness_logind(
                &self,
                _: &str,
                _: &str,
                _: u32,
            ) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
            fn set_osk_visible(&self, _: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn close_connections(&self) {
                let _ = self.entered_tx.send(());
                let _ = self.release_rx.lock().unwrap().recv();
                self.finished.store(true, Ordering::SeqCst);
            }
        }

        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let finished = Arc::new(AtomicBool::new(false));
        let worker = Arc::new(BackgroundBusWorker::spawn(BarrierCloseBackend {
            entered_tx,
            release_rx: StdMutex::new(release_rx),
            finished: Arc::clone(&finished),
        }));

        let w1 = Arc::clone(&worker);
        let t1 = std::thread::spawn(move || w1.shutdown_bounded(Duration::from_secs(2)));
        entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();

        // Second thread calls shutdown_bounded with a short timeout while close_fn is still running:
        // it must NOT return true before close_fn completes.
        assert!(!worker.shutdown_bounded(Duration::from_millis(30)));
        assert!(!finished.load(Ordering::SeqCst));

        // Now second thread waits with a sufficient timeout while we release close_fn.
        let w2 = Arc::clone(&worker);
        let t2 = std::thread::spawn(move || w2.shutdown_bounded(Duration::from_secs(2)));
        release_tx.send(()).unwrap();

        assert!(t1.join().unwrap());
        assert!(t2.join().unwrap());
        assert!(finished.load(Ordering::SeqCst));
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);
    }

    #[test]
    fn panicking_callback_does_not_drop_subsequent_callbacks_or_wedge_worker() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(5),
            wifi_err: None,
        });
        let ok_count = Arc::new(AtomicUsize::new(0));
        let ok_cb = Arc::clone(&ok_count);

        assert!(worker
            .request_refresh_radio(Box::new(|_| {
                panic!("simulated callback panic");
            }))
            .is_ok());
        assert!(worker
            .request_refresh_radio(Box::new(move |_| {
                ok_cb.fetch_add(1, Ordering::SeqCst);
            }))
            .is_ok());

        assert!(worker.shutdown_bounded(Duration::from_secs(2)));
        assert_eq!(ok_count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn poisoned_dispatch_gate_recovers_and_drains_pending_callbacks_on_shutdown() {
        let calls = Arc::new(AtomicUsize::new(0));
        let worker = Arc::new(BackgroundBusWorker::spawn(MockBackend {
            calls,
            delay: Duration::from_millis(5),
            wifi_err: None,
        }));
        let gate = Arc::clone(&worker.dispatch_gate);
        let _ = std::thread::spawn(move || {
            let _guard = gate.lock().unwrap();
            panic!("poison dispatch_gate");
        })
        .join();

        assert!(worker.shutdown_bounded(Duration::from_secs(2)));
        assert_eq!(worker.shutdown_state(), WorkerShutdownState::Stopped);
    }

    #[cfg(feature = "zbus-backend")]
    mod zbus_tests {
        use super::*;

        struct IsolatedDbusDaemon {
            child: std::process::Child,
            address: String,
        }

        impl IsolatedDbusDaemon {
            fn start() -> Self {
                use std::io::{BufRead, BufReader};
                use std::process::{Command, Stdio};
                let mut child = Command::new("dbus-daemon")
                    .args(["--session", "--nofork", "--nopidfile", "--print-address=1"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .expect("dbus-daemon must be installed in test env");
                let stdout = child.stdout.take().unwrap();
                let mut reader = BufReader::new(stdout);
                let mut addr = String::new();
                reader.read_line(&mut addr).unwrap();
                Self {
                    child,
                    address: addr.trim().to_string(),
                }
            }
        }

        impl Drop for IsolatedDbusDaemon {
            fn drop(&mut self) {
                let _ = self.child.kill();
                let _ = self.child.wait();
            }
        }

        #[test]
        fn error_classification_distinguishes_all_zbus_variants() {
            let e_unavail = zbus::Error::MethodError(
                "org.freedesktop.DBus.Error.ServiceUnknown"
                    .try_into()
                    .unwrap(),
                Some("no service".to_string()),
                zbus::Message::method("/", "Ping")
                    .unwrap()
                    .build(&())
                    .unwrap(),
            );
            assert!(matches!(
                classify_zbus_error(&e_unavail),
                SystemBusError::ServiceUnavailable(_)
            ));

            let e_um = zbus::Error::MethodError(
                "org.freedesktop.DBus.Error.UnknownMethod"
                    .try_into()
                    .unwrap(),
                Some("bad method".to_string()),
                zbus::Message::method("/", "Ping")
                    .unwrap()
                    .build(&())
                    .unwrap(),
            );
            let c_um = classify_zbus_error(&e_um);
            assert!(matches!(c_um, SystemBusError::InvalidCall(_)));
            assert!(!c_um.should_reconnect());

            let e_io = zbus::Error::InputOutput(Arc::new(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "pipe",
            )));
            assert!(classify_zbus_error(&e_io).should_reconnect());
            assert!(matches!(
                classify_zbus_error(&zbus::Error::Unsupported),
                SystemBusError::Unknown(_)
            ));
        }

        #[test]
        fn signal_listener_stops_deterministically_under_100ms() {
            let bus = IsolatedDbusDaemon::start();
            let addr = bus.address.clone();
            let dirty = Arc::new(AtomicBool::new(false));
            let (tx, _rx) = mpsc::channel();
            let mut listener = SignalListenerHandle::spawn_with_connector(
                move || {
                    zbus::blocking::ConnectionBuilder::address(addr.as_str())
                        .map_err(|e| classify_zbus_error(&e))?
                        .build()
                        .map_err(|e| classify_zbus_error(&e))
                },
                dirty,
                tx,
            );
            thread::sleep(Duration::from_millis(80));
            let t0 = Instant::now();
            listener.stop();
            assert!(t0.elapsed() < Duration::from_millis(100));
            listener.stop();
        }

        #[test]
        fn narrowed_match_rules_and_name_owner_changed_work() {
            let bus = IsolatedDbusDaemon::start();
            let addr = bus.address.clone();
            let dirty = Arc::new(AtomicBool::new(false));
            let (tx, rx) = mpsc::channel();
            let mut listener = SignalListenerHandle::spawn_with_connector(
                move || {
                    zbus::blocking::ConnectionBuilder::address(addr.as_str())
                        .map_err(|e| classify_zbus_error(&e))?
                        .build()
                        .map_err(|e| classify_zbus_error(&e))
                },
                Arc::clone(&dirty),
                tx,
            );
            thread::sleep(Duration::from_millis(80));

            let bluez_conn = zbus::blocking::ConnectionBuilder::address(bus.address.as_str())
                .unwrap()
                .name(BLUEZ_BUS_NAME)
                .unwrap()
                .build()
                .unwrap();
            let req = rx.recv_timeout(Duration::from_secs(1)).unwrap();
            assert!(
                matches!(req, BusRequest::NotifyPropertiesChanged { ref iface } if iface == BLUEZ_BUS_NAME)
            );
            drop(bluez_conn);
            let req_lost = rx.recv_timeout(Duration::from_secs(1)).unwrap();
            assert!(
                matches!(req_lost, BusRequest::NotifyPropertiesChanged { ref iface } if iface == BLUEZ_BUS_NAME)
            );
            listener.stop();
        }

        struct MockOsk {
            visible: Arc<AtomicBool>,
        }

        #[zbus::interface(name = "sm.puri.OSK0")]
        impl MockOsk {
            #[zbus(property)]
            fn visible(&self) -> bool {
                self.visible.load(Ordering::SeqCst)
            }
            fn set_visible(&self, visible: bool) {
                self.visible.store(visible, Ordering::SeqCst);
            }
        }

        #[test]
        fn session_connection_reused_and_osk_errors_propagate() {
            let bus = IsolatedDbusDaemon::start();
            let backend = ZbusSystemBackend::with_addresses(None, Some(bus.address.clone()));
            assert!(matches!(
                backend.get_osk_visible().unwrap_err(),
                SystemBusError::ServiceUnavailable(_)
            ));

            let _osk = zbus::blocking::ConnectionBuilder::address(bus.address.as_str())
                .unwrap()
                .name("sm.puri.OSK0")
                .unwrap()
                .serve_at(
                    "/sm/puri/OSK0",
                    MockOsk {
                        visible: Arc::new(AtomicBool::new(false)),
                    },
                )
                .unwrap()
                .build()
                .unwrap();

            assert!(!backend.get_osk_visible().unwrap());
            backend.set_osk_visible(true).unwrap();
            assert!(backend.get_osk_visible().unwrap());
        }

        #[test]
        fn listener_reconnect_backoff_and_immediate_stop() {
            assert_eq!(
                next_listener_backoff(LISTENER_BACKOFF_INITIAL),
                Duration::from_millis(200)
            );
            assert_eq!(
                next_listener_backoff(Duration::from_millis(2000)),
                LISTENER_BACKOFF_MAX
            );

            let attempts = Arc::new(AtomicUsize::new(0));
            let attempts_c = Arc::clone(&attempts);
            let dirty = Arc::new(AtomicBool::new(false));
            let (tx, _rx) = mpsc::channel();

            let mut listener = SignalListenerHandle::spawn_with_connector(
                move || {
                    attempts_c.fetch_add(1, Ordering::SeqCst);
                    Err(SystemBusError::Disconnected("bus down".into()))
                },
                dirty,
                tx,
            );
            // Allow 100ms + 200ms backoff steps -> should stay bounded (<= 4 attempts, not 40/sec).
            thread::sleep(Duration::from_millis(350));
            let count = attempts.load(Ordering::SeqCst);
            assert!(
                (2..=4).contains(&count),
                "expected 2..=4 backoff attempts in 350ms, got {count}"
            );

            // stop() must wake up the active 400ms+ backoff immediately (< 50ms).
            let t0 = Instant::now();
            listener.stop();
            assert!(t0.elapsed() < Duration::from_millis(50));
        }

        struct MockNm {
            devices: Vec<OwnedObjectPath>,
        }

        #[zbus::interface(name = "org.freedesktop.NetworkManager")]
        impl MockNm {
            fn get_devices(&self) -> Vec<OwnedObjectPath> {
                self.devices.clone()
            }
        }

        struct MockNmDevice {
            dev_type: u32,
        }

        #[zbus::interface(name = "org.freedesktop.NetworkManager.Device")]
        impl MockNmDevice {
            #[zbus(property)]
            fn device_type(&self) -> u32 {
                self.dev_type
            }
        }

        struct MockNmWireless {
            active_ap: OwnedObjectPath,
        }

        #[zbus::interface(name = "org.freedesktop.NetworkManager.Device.Wireless")]
        impl MockNmWireless {
            #[zbus(property)]
            fn active_access_point(&self) -> OwnedObjectPath {
                self.active_ap.clone()
            }
        }

        struct MockNmAp {
            ssid: Vec<u8>,
        }

        #[zbus::interface(name = "org.freedesktop.NetworkManager.AccessPoint")]
        impl MockNmAp {
            #[zbus(property)]
            fn ssid(&self) -> Vec<u8> {
                self.ssid.clone()
            }
        }

        #[test]
        fn wifi_ssid_sysfs_fast_path_skips_dbus_when_down() {
            let bus = IsolatedDbusDaemon::start();
            // NM is NOT running on this isolated bus, yet operstate=down must return Ok("").
            let backend = ZbusSystemBackend::with_addresses(Some(bus.address.clone()), None);
            let p = std::env::temp_dir().join("pardus_test_wlan0_operstate_down");
            fs::write(&p, "down\n").unwrap();
            let res = backend.read_wifi_ssid_from_operstate(&p);
            let _ = fs::remove_file(&p);
            assert_eq!(res.unwrap(), "");
        }

        #[test]
        fn wifi_ssid_distinguishes_disconnected_empty_from_dbus_errors() {
            let bus = IsolatedDbusDaemon::start();
            let backend = ZbusSystemBackend::with_addresses(Some(bus.address.clone()), None);
            // Non-existent operstate path guarantees D-Bus path is always exercised regardless of host wlan0.
            let missing_operstate =
                std::env::temp_dir().join("pardus_test_wlan0_operstate_nonexistent");
            let _ = fs::remove_file(&missing_operstate);

            // 1. NM unreachable -> Err(ServiceUnavailable), NOT Ok("").
            assert!(matches!(
                backend
                    .read_wifi_ssid_from_operstate(&missing_operstate)
                    .unwrap_err(),
                SystemBusError::ServiceUnavailable(_)
            ));

            let dev_path: OwnedObjectPath = "/org/freedesktop/NetworkManager/Devices/0"
                .try_into()
                .unwrap();
            let ap_path: OwnedObjectPath = "/org/freedesktop/NetworkManager/AccessPoint/1"
                .try_into()
                .unwrap();

            // 2. NM present, Wi-Fi device has ActiveAccessPoint == "/" -> valid Ok("").
            let _nm_conn = zbus::blocking::ConnectionBuilder::address(bus.address.as_str())
                .unwrap()
                .name(NM_BUS_NAME)
                .unwrap()
                .serve_at(
                    NM_PATH_NS,
                    MockNm {
                        devices: vec![dev_path.clone()],
                    },
                )
                .unwrap()
                .serve_at(dev_path.as_str(), MockNmDevice { dev_type: 2 })
                .unwrap()
                .serve_at(
                    dev_path.as_str(),
                    MockNmWireless {
                        active_ap: "/".try_into().unwrap(),
                    },
                )
                .unwrap()
                .build()
                .unwrap();
            assert_eq!(
                backend
                    .read_wifi_ssid_from_operstate(&missing_operstate)
                    .unwrap(),
                ""
            );

            // 3. Wi-Fi device points to an AP path that does NOT exist -> Err, NOT Ok("").
            drop(_nm_conn);
            let bus_broken = IsolatedDbusDaemon::start();
            let backend_broken =
                ZbusSystemBackend::with_addresses(Some(bus_broken.address.clone()), None);
            let _broken_nm =
                zbus::blocking::ConnectionBuilder::address(bus_broken.address.as_str())
                    .unwrap()
                    .name(NM_BUS_NAME)
                    .unwrap()
                    .serve_at(
                        NM_PATH_NS,
                        MockNm {
                            devices: vec!["/org/freedesktop/NetworkManager/Devices/1"
                                .try_into()
                                .unwrap()],
                        },
                    )
                    .unwrap()
                    .serve_at(
                        "/org/freedesktop/NetworkManager/Devices/1",
                        MockNmDevice { dev_type: 2 },
                    )
                    .unwrap()
                    .serve_at(
                        "/org/freedesktop/NetworkManager/Devices/1",
                        MockNmWireless {
                            active_ap: ap_path.clone(),
                        },
                    )
                    .unwrap()
                    .build()
                    .unwrap();
            assert!(
                backend_broken
                    .read_wifi_ssid_from_operstate(&missing_operstate)
                    .is_err(),
                "broken ActiveAccessPoint path must return Err, not Ok(\"\")"
            );

            // 4. Valid AP with SSID "PardusMobile" -> Ok("PardusMobile").
            let bus_ok = IsolatedDbusDaemon::start();
            let backend_ok = ZbusSystemBackend::with_addresses(Some(bus_ok.address.clone()), None);
            let _nm_ok = zbus::blocking::ConnectionBuilder::address(bus_ok.address.as_str())
                .unwrap()
                .name(NM_BUS_NAME)
                .unwrap()
                .serve_at(
                    NM_PATH_NS,
                    MockNm {
                        devices: vec![dev_path.clone()],
                    },
                )
                .unwrap()
                .serve_at(dev_path.as_str(), MockNmDevice { dev_type: 2 })
                .unwrap()
                .serve_at(
                    dev_path.as_str(),
                    MockNmWireless {
                        active_ap: ap_path.clone(),
                    },
                )
                .unwrap()
                .serve_at(
                    ap_path.as_str(),
                    MockNmAp {
                        ssid: b"PardusMobile".to_vec(),
                    },
                )
                .unwrap()
                .build()
                .unwrap();
            assert_eq!(
                backend_ok
                    .read_wifi_ssid_from_operstate(&missing_operstate)
                    .unwrap(),
                "PardusMobile"
            );
        }

        struct SlowService;

        #[zbus::interface(name = "tr.org.pardus.SlowTest")]
        impl SlowService {
            fn slow_ping(&self) -> bool {
                thread::sleep(Duration::from_millis(600));
                true
            }
        }

        #[test]
        fn connection_close_on_clone_aborts_inflight_blocking_call() {
            let bus = IsolatedDbusDaemon::start();
            let _svc = zbus::blocking::ConnectionBuilder::address(bus.address.as_str())
                .unwrap()
                .name("tr.org.pardus.SlowTest")
                .unwrap()
                .serve_at("/tr/org/pardus/SlowTest", SlowService)
                .unwrap()
                .build()
                .unwrap();

            let client = zbus::blocking::ConnectionBuilder::address(bus.address.as_str())
                .unwrap()
                .build()
                .unwrap();
            let cancel_clone = client.clone();

            let jh = thread::spawn(move || {
                let t0 = Instant::now();
                let res = client.call_method(
                    Some("tr.org.pardus.SlowTest"),
                    "/tr/org/pardus/SlowTest",
                    Some("tr.org.pardus.SlowTest"),
                    "SlowPing",
                    &(),
                );
                (res.is_err(), t0.elapsed())
            });

            // Let call_method enter blocking wait, then close via clone.
            thread::sleep(Duration::from_millis(50));
            let _ = cancel_clone.close();

            let (is_err, elapsed) = jh.join().unwrap();
            assert!(is_err, "expected in-flight call_method to fail on close()");
            assert!(
                elapsed < Duration::from_millis(250),
                "close() did not abort call_method promptly: {elapsed:?}"
            );
        }

        #[test]
        fn concurrent_cancel_handle_registration_and_close_never_leaks_open_handle() {
            let bus = IsolatedDbusDaemon::start();
            for _ in 0..8 {
                let backend = Arc::new(ZbusSystemBackend::with_addresses(
                    Some(bus.address.clone()),
                    None,
                ));
                let conn = ZbusSystemBackend::connect_bus(true, Some(bus.address.as_str()))
                    .expect("connect");
                let b_reg = Arc::clone(&backend);
                let b_close = Arc::clone(&backend);
                let conn_check = conn.clone();

                let t1 = thread::spawn(move || b_reg.try_register_cancel_handle(true, conn));
                let t2 = thread::spawn(move || b_close.close_connections());

                let reg_res = t1.join().unwrap();
                t2.join().unwrap();

                let state = backend.cancel_state.lock().unwrap();
                assert!(state.closed);
                assert!(state.system.is_none());
                assert!(state.session.is_none());
                drop(state);

                if reg_res.is_err() {
                    // Rejected connection must have been closed immediately.
                    assert!(conn_check
                        .call_method(
                            Some("org.freedesktop.DBus"),
                            "/org/freedesktop/DBus",
                            Some("org.freedesktop.DBus"),
                            "ListNames",
                            &(),
                        )
                        .is_err());
                }
            }
        }

        #[test]
        fn reconnect_during_close_rejects_and_leaves_no_open_handles() {
            let bus = IsolatedDbusDaemon::start();
            let backend = Arc::new(ZbusSystemBackend::with_addresses(
                Some(bus.address.clone()),
                None,
            ));

            // 1. Prime cached system connection.
            backend
                .with_system_conn(|c| {
                    c.call_method(
                        Some("org.freedesktop.DBus"),
                        "/org/freedesktop/DBus",
                        Some("org.freedesktop.DBus"),
                        "ListNames",
                        &(),
                    )
                    .map(|_| ())
                    .map_err(|e| classify_zbus_error(&e))
                })
                .unwrap();

            // 2. Trigger reconnect path while close_connections() runs concurrently.
            let b_close = Arc::clone(&backend);
            let res = backend.with_system_conn(|_| {
                b_close.close_connections();
                Err::<(), _>(SystemBusError::Disconnected("simulated drop".into()))
            });
            assert!(matches!(res, Err(SystemBusError::Disconnected(_))));

            // 3. Cached slot and cancel_state must both be clean and closed.
            assert!(backend.system_conn.lock().unwrap().is_none());
            let state = backend.cancel_state.lock().unwrap();
            assert!(state.closed);
            assert!(state.system.is_none());
            assert!(state.session.is_none());
        }
    }

    #[test]
    fn radio_subscribers_receive_deduplicated_push_on_properties_changed() {
        struct ToggleWifiBackend(Arc<AtomicBool>);
        impl SystemBackend for ToggleWifiBackend {
            fn read_wifi_enabled(&self) -> Result<bool, SystemBusError> {
                Ok(self.0.load(Ordering::SeqCst))
            }
            fn set_wifi_enabled(&self, enabled: bool) -> Result<(), SystemBusError> {
                self.0.store(enabled, Ordering::SeqCst);
                Ok(())
            }
            fn read_wifi_ssid(&self) -> Result<String, SystemBusError> {
                Ok(if self.0.load(Ordering::SeqCst) {
                    "TestNet".to_string()
                } else {
                    String::new()
                })
            }
            #[cfg(feature = "zbus-backend")]
            fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError> {
                Ok(vec!["/org/bluez/hci0".to_string()])
            }
            fn read_bt_powered(&self) -> Result<bool, SystemBusError> {
                Ok(true)
            }
            fn set_bt_powered(&self, _powered: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn resolve_session_path(&self, _pid: u32) -> Result<String, SystemBusError> {
                Ok("/org/freedesktop/login1/session/_1".to_string())
            }
            fn set_brightness_logind(
                &self,
                _s: &str,
                _n: &str,
                _r: u32,
            ) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn set_osk_visible(&self, _visible: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
        }

        let wifi_on = Arc::new(AtomicBool::new(true));
        let worker = BackgroundBusWorker::spawn(ToggleWifiBackend(Arc::clone(&wifi_on)));
        let (tx, rx) = mpsc::channel();
        worker.subscribe_radio_changes(move |snap| {
            let _ = tx.send(snap.wifi_enabled);
        });

        worker.mark_properties_changed("org.freedesktop.NetworkManager");
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), Ok(true));

        // Identical state on second signal must be deduplicated (no redundant UI push).
        worker.mark_properties_changed("org.freedesktop.NetworkManager.Device.Wireless");
        assert!(rx.recv_timeout(Duration::from_millis(80)).is_err());

        // Real state change on Connection.Active must push immediately.
        wifi_on.store(false, Ordering::SeqCst);
        worker.mark_properties_changed("org.freedesktop.NetworkManager.Connection.Active");
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), Ok(false));

        worker.shutdown();
    }

    #[test]
    fn radio_subscribers_receive_ssid_only_changes_and_nm_name_owner_changed() {
        struct DynamicSsidBackend {
            ssid: Arc<StdMutex<String>>,
        }
        impl SystemBackend for DynamicSsidBackend {
            fn read_wifi_enabled(&self) -> Result<bool, SystemBusError> {
                Ok(true)
            }
            fn set_wifi_enabled(&self, _enabled: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn read_wifi_ssid(&self) -> Result<String, SystemBusError> {
                Ok(self.ssid.lock().unwrap().clone())
            }
            #[cfg(feature = "zbus-backend")]
            fn discover_bt_adapters(&self) -> Result<Vec<String>, SystemBusError> {
                Ok(vec!["/org/bluez/hci0".to_string()])
            }
            fn read_bt_powered(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
            fn set_bt_powered(&self, _powered: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn resolve_session_path(&self, _pid: u32) -> Result<String, SystemBusError> {
                Ok("/org/freedesktop/login1/session/_1".to_string())
            }
            fn set_brightness_logind(
                &self,
                _s: &str,
                _n: &str,
                _r: u32,
            ) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn set_osk_visible(&self, _visible: bool) -> Result<(), SystemBusError> {
                Ok(())
            }
            fn get_osk_visible(&self) -> Result<bool, SystemBusError> {
                Ok(false)
            }
        }

        let ssid = Arc::new(StdMutex::new(String::new()));
        let worker = BackgroundBusWorker::spawn(DynamicSsidBackend {
            ssid: Arc::clone(&ssid),
        });
        let (tx, rx) = mpsc::channel();
        worker.subscribe_radio_changes(move |snap| {
            let _ = tx.send(snap.wifi_ssid);
        });

        // Test A: SSID-only transitions while wifi_enabled stays true.
        worker.mark_properties_changed("org.freedesktop.NetworkManager");
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            Ok(String::new())
        );

        *ssid.lock().unwrap() = "PardusWiFi".to_string();
        worker.mark_properties_changed("org.freedesktop.NetworkManager.Device.Wireless");
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            Ok("PardusWiFi".to_string())
        );

        // Duplicate SSID must not push again.
        worker.mark_properties_changed("org.freedesktop.NetworkManager.Device.Wireless");
        assert!(rx.recv_timeout(Duration::from_millis(80)).is_err());

        *ssid.lock().unwrap() = "OfficeNet".to_string();
        worker.mark_properties_changed("org.freedesktop.NetworkManager.Connection.Active");
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            Ok("OfficeNet".to_string())
        );

        // Test B: NameOwnerChanged on org.freedesktop.NetworkManager (service restart) pushes fresh state.
        *ssid.lock().unwrap() = "ReconnectedNet".to_string();
        worker.mark_properties_changed(NM_BUS_NAME);
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            Ok("ReconnectedNet".to_string())
        );

        worker.shutdown();
    }
}
