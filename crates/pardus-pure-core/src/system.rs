use chrono::{Datelike, Local, Timelike};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
#[cfg(not(feature = "zbus-backend"))]
use std::sync::Mutex;
use std::sync::OnceLock;
#[cfg(feature = "zbus-backend")]
use std::sync::{Arc, Mutex as StdMutex};
#[cfg(not(feature = "zbus-backend"))]
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WifiConnectError {
    WrongPassword,
    Timeout,
    NetworkUnreachable,
    PasswordRequired,
    ServiceUnavailable(String),
    Other(String),
}

impl std::fmt::Display for WifiConnectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongPassword => {
                write!(f, "Hatalı Wi-Fi parolası veya kimlik doğrulama reddedildi")
            }
            Self::Timeout => write!(f, "Wi-Fi bağlantısı zaman aşımına uğradı"),
            Self::NetworkUnreachable => {
                write!(f, "Ağa erişilemiyor veya Wi-Fi donanımı hazır değil")
            }
            Self::PasswordRequired => write!(f, "Bu ağ için parola gerekli"),
            Self::ServiceUnavailable(msg) => write!(f, "NetworkManager erişilemiyor: {msg}"),
            Self::Other(msg) => write!(f, "{msg}"),
        }
    }
}

/// Maps NetworkManager `NMDeviceStateReason` codes to structured `WifiConnectError`.
pub fn classify_nm_reason(reason: u32) -> WifiConnectError {
    match reason {
        7 | 10 => WifiConnectError::WrongPassword,
        5 | 9 => WifiConnectError::Timeout,
        3 | 11 | 12 | 38 => WifiConnectError::NetworkUnreachable,
        other => WifiConnectError::Other(format!("Bağlantı sonlandı (NM neden kodu: {other})")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusServiceAvailability {
    Available,
    Degraded,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioHealth {
    pub wifi_enabled: Result<bool, String>,
    pub wifi_ssid: Result<String, String>,
    pub bt_powered: Result<bool, String>,
    pub last_error_code: Option<String>,
    pub last_error_user_message: Option<String>,
    pub is_cached: bool,
    pub cache_age_ms: Option<u64>,
    pub availability: BusServiceAvailability,
}

#[cfg(not(feature = "zbus-backend"))]
const RADIO_CACHE_TTL: Duration = Duration::from_secs(15);

#[cfg(not(feature = "zbus-backend"))]
struct RadioCache {
    updated_at: Instant,
    wifi_ssid: String,
    bt_powered: bool,
}

#[cfg(not(feature = "zbus-backend"))]
fn radio_cache() -> &'static Mutex<Option<RadioCache>> {
    static CACHE: OnceLock<Mutex<Option<RadioCache>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

#[cfg(feature = "zbus-backend")]
fn bus_slot() -> &'static StdMutex<Option<Arc<crate::bus::BusFacade>>> {
    static BUS: OnceLock<StdMutex<Option<Arc<crate::bus::BusFacade>>>> = OnceLock::new();
    BUS.get_or_init(|| StdMutex::new(Some(Arc::new(crate::bus::BusFacade::start_system()))))
}

#[cfg(feature = "zbus-backend")]
fn last_write_error_slot() -> &'static StdMutex<Option<(String, String)>> {
    static ERR: OnceLock<StdMutex<Option<(String, String)>>> = OnceLock::new();
    ERR.get_or_init(|| StdMutex::new(None))
}

#[cfg(feature = "zbus-backend")]
fn record_bus_write_result(res: &Result<(), crate::bus::SystemBusError>) {
    if let Ok(mut guard) = last_write_error_slot().lock() {
        match res {
            Ok(()) => *guard = None,
            Err(err) => {
                *guard = Some((err.code().to_string(), err.user_message().to_string()));
            }
        }
    }
}

/// Write-error retention policy:
/// - Successful writes clear `last_write_error_slot`.
/// - A fresh (`!from_cache`) live D-Bus probe where all three radio reads succeed
///   also clears `last_write_error_slot` so transient write errors do not keep
///   `RadioHealth.availability` permanently `Degraded` once the bus recovers.
/// - Cached snapshots (`from_cache == true`) or partial/failed probes retain it.
#[cfg(any(test, feature = "zbus-backend"))]
fn resolve_write_error_for_snapshot(
    slot: &std::sync::Mutex<Option<(String, String)>>,
    snap_res: Result<&crate::bus::RadioSnapshot, &crate::bus::SystemBusError>,
) -> Option<(String, String)> {
    let Ok(mut guard) = slot.lock() else {
        return None;
    };
    if let Ok(snap) = snap_res {
        if !snap.from_cache
            && snap.wifi_enabled.is_ok()
            && snap.wifi_ssid.is_ok()
            && snap.bt_powered.is_ok()
        {
            *guard = None;
        }
    }
    guard.clone()
}

/// Acquires an `Arc<BusFacade>` and immediately drops the global `bus_slot()` mutex
/// before any worker dispatch or D-Bus wait occurs, preventing global lock contention
/// and allowing `shutdown_system_bus()` to proceed without waiting on in-flight calls.
#[cfg(feature = "zbus-backend")]
fn clone_bus_facade() -> Result<Arc<crate::bus::BusFacade>, crate::bus::SystemBusError> {
    let guard = bus_slot()
        .lock()
        .map_err(|_| crate::bus::SystemBusError::Io("bus facade mutex poisoned".into()))?;
    guard.as_ref().map(Arc::clone).ok_or_else(|| {
        crate::bus::SystemBusError::Disconnected("system bus facade has been shut down".into())
    })
}

#[cfg(feature = "zbus-backend")]
fn with_bus_worker<T>(
    f: impl FnOnce(&crate::bus::BackgroundBusWorker) -> Result<T, crate::bus::SystemBusError>,
) -> Result<T, crate::bus::SystemBusError> {
    let facade = clone_bus_facade()?;
    f(&facade.worker)
}

/// Explicitly and idempotently stops the background D-Bus worker and signal listener.
/// Safe to call multiple times or when `zbus-backend` is disabled.
pub fn shutdown_system_bus() {
    #[cfg(feature = "zbus-backend")]
    {
        let taken = bus_slot().lock().ok().and_then(|mut g| g.take());
        if let Some(facade) = taken {
            facade.shutdown();
        }
    }
}

pub fn invalidate_radio_cache() {
    #[cfg(not(feature = "zbus-backend"))]
    if let Ok(mut guard) = radio_cache().lock() {
        *guard = None;
    }
    #[cfg(feature = "zbus-backend")]
    let _ = with_bus_worker(|w| {
        w.invalidate();
        Ok(())
    });
}

pub fn read_device_label_from(profile_path: &Path, dt_model_path: &Path) -> String {
    if let Ok(raw) = fs::read_to_string(profile_path) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Ok(raw) = fs::read_to_string(dt_model_path) {
        let cleaned = raw.trim_matches(|c: char| c == '\0' || c.is_whitespace());
        if !cleaned.is_empty() {
            return cleaned.to_string();
        }
    }
    "Pardus Mobile ARM64".to_string()
}

pub fn read_device_label() -> String {
    read_device_label_from(
        Path::new("/etc/pardus-mobile/device-profile"),
        Path::new("/proc/device-tree/model"),
    )
}

pub fn read_kernel_release() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

const TR_DAYS: [&str; 7] = [
    "Pazartesi",
    "Salı",
    "Çarşamba",
    "Perşembe",
    "Cuma",
    "Cumartesi",
    "Pazar",
];

const TR_MONTHS: [&str; 12] = [
    "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
    "Kasım", "Aralık",
];

#[derive(Debug, Clone)]
pub struct SystemStatus {
    pub hour: String,
    pub minute: String,
    pub date_tr: String,
    pub battery_pct: u8,
    pub battery_charging: bool,
    pub wifi_ssid: String,
    pub bt_powered: bool,
    pub soc_temp_c: f32,
}

fn spawn_reaped(mut cmd: Command) {
    cmd.stdout(Stdio::null()).stderr(Stdio::null());
    if let Ok(mut child) = cmd.spawn() {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

pub fn format_turkish_date(weekday_mon0: usize, day: u32, month1: usize) -> String {
    let d = TR_DAYS.get(weekday_mon0).copied().unwrap_or("Gün");
    let m = month1
        .checked_sub(1)
        .and_then(|idx| TR_MONTHS.get(idx))
        .copied()
        .unwrap_or("");
    format!("{d}, {day} {m}")
}

pub fn read_battery() -> (u8, bool) {
    let cap = fs::read_to_string("/sys/class/power_supply/battery/capacity")
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .unwrap_or(100);
    let charging = fs::read_to_string("/sys/class/power_supply/battery/status")
        .map(|s| s.trim().eq_ignore_ascii_case("Charging"))
        .unwrap_or(false);
    (cap, charging)
}

fn parse_temp_millic(raw: &str) -> Option<f32> {
    raw.trim()
        .parse::<f32>()
        .ok()
        .map(|v| if v > 200.0 { v / 1000.0 } else { v })
}

pub fn read_soc_temp_from_dir(thermal_dir: &Path) -> f32 {
    let mut max_soc: Option<f32> = None;
    if let Ok(entries) = fs::read_dir(thermal_dir) {
        for entry in entries.flatten() {
            let zone_path = entry.path();
            let zone_type = fs::read_to_string(zone_path.join("type")).unwrap_or_default();
            if zone_type.trim().starts_with("therm_zone") {
                if let Some(temp) = fs::read_to_string(zone_path.join("temp"))
                    .ok()
                    .and_then(|s| parse_temp_millic(&s))
                {
                    max_soc = Some(max_soc.map_or(temp, |m| m.max(temp)));
                }
            }
        }
    }
    if let Some(temp) = max_soc {
        return temp;
    }
    fs::read_to_string(thermal_dir.join("thermal_zone0/temp"))
        .ok()
        .and_then(|s| parse_temp_millic(&s))
        .unwrap_or(0.0)
}

pub fn read_soc_temp_c() -> f32 {
    read_soc_temp_from_dir(Path::new("/sys/class/thermal"))
}

pub fn read_wifi_ssid() -> String {
    // Fast-path: if wlan0 is not operstate=up, skip D-Bus/nmcli.
    if let Ok(state) = fs::read_to_string("/sys/class/net/wlan0/operstate") {
        if state.trim() != "up" {
            return String::new();
        }
    }
    #[cfg(feature = "zbus-backend")]
    {
        with_bus_worker(|w| w.refresh_radio())
            .ok()
            .and_then(|s| s.wifi_ssid.ok())
            .unwrap_or_default()
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let Ok(out) = Command::new("nmcli")
            .args(["-t", "-f", "ACTIVE,SSID", "dev", "wifi"])
            .output()
        else {
            return String::new();
        };
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if let Some(ssid) = line
                .strip_prefix("yes:")
                .or_else(|| line.strip_prefix("evet:"))
            {
                return ssid.to_string();
            }
        }
        String::new()
    }
}

pub fn read_wifi_enabled() -> bool {
    #[cfg(feature = "zbus-backend")]
    {
        with_bus_worker(|w| w.refresh_radio())
            .ok()
            .and_then(|s| s.wifi_enabled.ok())
            .unwrap_or(true)
    }
    #[cfg(not(feature = "zbus-backend"))]
    Command::new("nmcli")
        .args(["radio", "wifi"])
        .output()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_lowercase();
            s == "enabled" || s == "etkin"
        })
        .unwrap_or(true)
}

pub fn read_bt_powered() -> bool {
    // Fast-path: if no HCI adapter exists in sysfs, avoid D-Bus/bluetoothctl.
    if !Path::new("/sys/class/bluetooth/hci0").exists() {
        return false;
    }
    #[cfg(feature = "zbus-backend")]
    {
        with_bus_worker(|w| w.refresh_radio())
            .ok()
            .and_then(|s| s.bt_powered.ok())
            .unwrap_or(false)
    }
    #[cfg(not(feature = "zbus-backend"))]
    Command::new("bluetoothctl")
        .arg("show")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("Powered: yes"))
        .unwrap_or(false)
}

pub fn collect_status() -> SystemStatus {
    let now = Local::now();
    let (battery_pct, battery_charging) = read_battery();
    #[cfg(feature = "zbus-backend")]
    let (wifi_ssid, bt_powered) = {
        let snap = with_bus_worker(|w| w.refresh_radio()).ok();
        let ssid = snap
            .as_ref()
            .and_then(|s| s.wifi_ssid.as_ref().ok().cloned())
            .unwrap_or_default();
        let bt = snap
            .as_ref()
            .and_then(|s| s.bt_powered.as_ref().ok().copied())
            .unwrap_or(false);
        (ssid, bt)
    };
    #[cfg(not(feature = "zbus-backend"))]
    let (wifi_ssid, bt_powered) = {
        let now_mono = Instant::now();
        let cached = radio_cache().lock().ok().and_then(|guard| {
            guard.as_ref().and_then(|entry| {
                if now_mono.duration_since(entry.updated_at) < RADIO_CACHE_TTL {
                    Some((entry.wifi_ssid.clone(), entry.bt_powered))
                } else {
                    None
                }
            })
        });
        if let Some(pair) = cached {
            pair
        } else {
            let ssid = read_wifi_ssid();
            let bt = read_bt_powered();
            if let Ok(mut guard) = radio_cache().lock() {
                *guard = Some(RadioCache {
                    updated_at: now_mono,
                    wifi_ssid: ssid.clone(),
                    bt_powered: bt,
                });
            }
            (ssid, bt)
        }
    };
    SystemStatus {
        hour: format!("{:02}", now.hour()),
        minute: format!("{:02}", now.minute()),
        date_tr: format_turkish_date(
            now.weekday().num_days_from_monday() as usize,
            now.day(),
            now.month() as usize,
        ),
        battery_pct,
        battery_charging,
        wifi_ssid,
        bt_powered,
        soc_temp_c: read_soc_temp_c(),
    }
}

pub fn set_brightness_percent(pct: u8) {
    let clamped = pct.clamp(5, 100);
    let mut cmd = Command::new("brightnessctl");
    cmd.args(["set", &format!("{clamped}%")]);
    spawn_reaped(cmd);
}

/// Applies brightness synchronously (call off the UI thread) and returns the read-back percentage.
pub fn set_brightness_percent_verified(pct: u8) -> u8 {
    let clamped = pct.clamp(5, 100);
    let _ = Command::new("brightnessctl")
        .args(["set", &format!("{clamped}%")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    get_brightness_percent()
}

pub fn get_brightness_percent() -> u8 {
    let cur = Command::new("brightnessctl")
        .arg("get")
        .output()
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .parse::<f32>()
                .ok()
        });
    let max = Command::new("brightnessctl")
        .arg("max")
        .output()
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .parse::<f32>()
                .ok()
        });
    match (cur, max) {
        (Some(c), Some(m)) if m > 0.0 => ((c / m) * 100.0).round().clamp(5.0, 100.0) as u8,
        _ => 65,
    }
}

/// Returns `true` if a writable hardware backlight sysfs node exists in `dir`.
pub fn has_backlight_control_in(dir: &Path) -> bool {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.join("brightness").exists() && p.join("max_brightness").exists() {
                return true;
            }
        }
    }
    false
}

/// Returns `true` if `/sys/class/backlight` exposes a hardware backlight node.
pub fn has_backlight_control() -> bool {
    has_backlight_control_in(Path::new("/sys/class/backlight"))
}

pub fn ensure_osk_running() {
    let running = Command::new("pgrep")
        .args(["-x", "squeekboard"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !running {
        let mut cmd = Command::new("squeekboard");
        cmd.env_remove("LD_PRELOAD");
        spawn_reaped(cmd);
    }
}

pub fn set_osk_visible(visible: bool) {
    ensure_osk_running();
    #[cfg(feature = "zbus-backend")]
    {
        let res = with_bus_worker(|w| w.set_osk_visible(visible));
        record_bus_write_result(&res);
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let next = if visible { "true" } else { "false" };
        let mut cmd = Command::new("gdbus");
        cmd.args([
            "call",
            "--session",
            "--dest",
            "sm.puri.OSK0",
            "--object-path",
            "/sm/puri/OSK0",
            "--method",
            "sm.puri.OSK0.SetVisible",
            next,
        ]);
        spawn_reaped(cmd);
    }
}

pub fn toggle_osk() {
    ensure_osk_running();

    #[cfg(feature = "zbus-backend")]
    let visible_now = with_bus_worker(|w| w.get_osk_visible()).unwrap_or(false);

    #[cfg(not(feature = "zbus-backend"))]
    let visible_now = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "sm.puri.OSK0",
            "--object-path",
            "/sm/puri/OSK0",
            "--method",
            "org.freedesktop.DBus.Properties.Get",
            "sm.puri.OSK0",
            "Visible",
        ])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .to_lowercase()
                .contains("true")
        })
        .unwrap_or(false);

    set_osk_visible(!visible_now);
}

pub fn toggle_wifi(enable: bool) {
    invalidate_radio_cache();
    #[cfg(feature = "zbus-backend")]
    {
        let res = with_bus_worker(|w| w.set_wifi(enable));
        record_bus_write_result(&res);
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let state = if enable { "on" } else { "off" };
        let mut cmd = Command::new("nmcli");
        cmd.args(["radio", "wifi", state]);
        spawn_reaped(cmd);
    }
}

pub fn toggle_bluetooth(enable: bool) {
    invalidate_radio_cache();
    #[cfg(feature = "zbus-backend")]
    {
        let res = with_bus_worker(|w| w.set_bluetooth(enable));
        record_bus_write_result(&res);
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let state = if enable { "on" } else { "off" };
        let mut cmd = Command::new("bluetoothctl");
        cmd.args(["power", state]);
        spawn_reaped(cmd);
    }
}

pub fn take_screenshot() {
    let ts = Local::now().timestamp();
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/pardus".into());
    let path = format!("{home}/pardus_pure_{ts}.png");
    let mut cmd = Command::new("grim");
    cmd.arg(path);
    spawn_reaped(cmd);
}

pub fn spawn_clean(bin: &str, args: &[&str]) {
    let mut cmd = Command::new(bin);
    cmd.args(args).env_remove("LD_PRELOAD");
    spawn_reaped(cmd);
}

#[cfg(any(test, feature = "zbus-backend"))]
pub fn radio_health_from_snapshot(
    snap_res: Result<&crate::bus::RadioSnapshot, &crate::bus::SystemBusError>,
    last_write_err: Option<(String, String)>,
) -> RadioHealth {
    match snap_res {
        Ok(snap) => {
            let mut err_info = last_write_err;
            let wifi_enabled = snap.wifi_enabled.as_ref().copied().map_err(|e| {
                if err_info.is_none() {
                    err_info = Some((e.code().to_string(), e.user_message().to_string()));
                }
                e.user_message().to_string()
            });
            let wifi_ssid = snap.wifi_ssid.as_ref().cloned().map_err(|e| {
                if err_info.is_none() {
                    err_info = Some((e.code().to_string(), e.user_message().to_string()));
                }
                e.user_message().to_string()
            });
            let bt_powered = snap.bt_powered.as_ref().copied().map_err(|e| {
                if err_info.is_none() {
                    err_info = Some((e.code().to_string(), e.user_message().to_string()));
                }
                e.user_message().to_string()
            });
            let ok_count = [wifi_enabled.is_ok(), wifi_ssid.is_ok(), bt_powered.is_ok()]
                .into_iter()
                .filter(|b| *b)
                .count();
            let availability = match ok_count {
                3 if err_info.is_none() => BusServiceAvailability::Available,
                0 => BusServiceAvailability::Unavailable,
                _ => BusServiceAvailability::Degraded,
            };
            RadioHealth {
                wifi_enabled,
                wifi_ssid,
                bt_powered,
                last_error_code: err_info.as_ref().map(|(c, _)| c.clone()),
                last_error_user_message: err_info.map(|(_, m)| m),
                is_cached: snap.from_cache,
                cache_age_ms: Some(snap.fetched_at.elapsed().as_millis() as u64),
                availability,
            }
        }
        Err(err) => RadioHealth {
            wifi_enabled: Err(err.user_message().to_string()),
            wifi_ssid: Err(err.user_message().to_string()),
            bt_powered: Err(err.user_message().to_string()),
            last_error_code: Some(err.code().to_string()),
            last_error_user_message: Some(err.user_message().to_string()),
            is_cached: false,
            cache_age_ms: None,
            availability: BusServiceAvailability::Unavailable,
        },
    }
}

/// Non-blocking health query distinguishing real `false`/empty states from D-Bus failures.
pub fn collect_radio_health() -> RadioHealth {
    #[cfg(feature = "zbus-backend")]
    {
        let res = with_bus_worker(|w| w.refresh_radio());
        let write_err = resolve_write_error_for_snapshot(last_write_error_slot(), res.as_ref());
        radio_health_from_snapshot(res.as_ref(), write_err)
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        RadioHealth {
            wifi_enabled: Ok(read_wifi_enabled()),
            wifi_ssid: Ok(read_wifi_ssid()),
            bt_powered: Ok(read_bt_powered()),
            last_error_code: None,
            last_error_user_message: None,
            is_cached: false,
            cache_age_ms: None,
            availability: BusServiceAvailability::Available,
        }
    }
}

/// Fast local-only status (clock, Turkish date, sysfs battery & thermal) with zero D-Bus or subprocess I/O.
pub fn read_local_clock_status() -> SystemStatus {
    let now = Local::now();
    let (battery_pct, battery_charging) = read_battery();
    SystemStatus {
        hour: format!("{:02}", now.hour()),
        minute: format!("{:02}", now.minute()),
        date_tr: format_turkish_date(
            now.weekday().num_days_from_monday() as usize,
            now.day(),
            now.month() as usize,
        ),
        battery_pct,
        battery_charging,
        soc_temp_c: read_soc_temp_c(),
        wifi_ssid: String::new(),
        bt_powered: false,
    }
}

/// Dispatches a non-blocking radio health refresh. Returns immediately on the caller thread;
/// `on_complete` is guaranteed to be invoked **exactly once** (either with the snapshot or
/// with an `Unavailable` diagnostic if the worker is shut down or busy).
pub fn request_radio_health_async<F>(on_complete: F)
where
    F: FnOnce(RadioHealth) + Send + 'static,
{
    #[cfg(feature = "zbus-backend")]
    {
        let cb: Box<dyn FnOnce(crate::bus::RadioSnapshot) + Send> = Box::new(move |snap| {
            let write_err = resolve_write_error_for_snapshot(last_write_error_slot(), Ok(&snap));
            let health = radio_health_from_snapshot(Ok(&snap), write_err);
            on_complete(health);
        });
        match clone_bus_facade() {
            Ok(facade) => {
                if let Err((err, cb_back)) = facade.worker.request_refresh_radio(cb) {
                    cb_back(crate::bus::RadioSnapshot {
                        wifi_enabled: Err(err.clone()),
                        wifi_ssid: Err(err.clone()),
                        bt_powered: Err(err),
                        fetched_at: std::time::Instant::now(),
                        from_cache: false,
                    });
                }
            }
            Err(err) => {
                cb(crate::bus::RadioSnapshot {
                    wifi_enabled: Err(err.clone()),
                    wifi_ssid: Err(err.clone()),
                    bt_powered: Err(err),
                    fetched_at: std::time::Instant::now(),
                    from_cache: false,
                });
            }
        }
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        std::thread::spawn(move || {
            on_complete(collect_radio_health());
        });
    }
}

/// Registers a push callback invoked on the background bus worker whenever NetworkManager or
/// BlueZ `PropertiesChanged` / `NameOwnerChanged` alters the deduplicated radio state.
pub fn subscribe_radio_health_changes<F>(on_change: F)
where
    F: Fn(RadioHealth) + Send + Sync + 'static,
{
    #[cfg(feature = "zbus-backend")]
    {
        if let Ok(facade) = clone_bus_facade() {
            facade.worker.subscribe_radio_changes(move |snap| {
                let write_err =
                    resolve_write_error_for_snapshot(last_write_error_slot(), Ok(&snap));
                let health = radio_health_from_snapshot(Ok(&snap), write_err);
                on_change(health);
            });
        }
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let _ = on_change;
    }
}

#[cfg(any(test, not(feature = "zbus-backend")))]
fn run_command_async<F>(mut cmd: Command, on_complete: F)
where
    F: FnOnce(Result<(), String>) + Send + 'static,
{
    std::thread::spawn(move || {
        cmd.stdout(Stdio::null());
        let res = match cmd.output() {
            Ok(out) if out.status.success() => Ok(()),
            Ok(out) => {
                let err_txt = String::from_utf8_lossy(&out.stderr).trim().to_string();
                if err_txt.is_empty() {
                    Err(format!(
                        "Komut başarısız oldu (kod: {:?}).",
                        out.status.code()
                    ))
                } else {
                    Err(err_txt)
                }
            }
            Err(e) => Err(format!("Komut çalıştırılamadı: {e}")),
        };
        on_complete(res);
    });
}

/// Dispatches a non-blocking Wi-Fi toggle. Returns immediately without waiting on D-Bus/nmcli;
/// `on_complete` is invoked **exactly once** with the real operation result.
pub fn toggle_wifi_async<F>(enable: bool, on_complete: F)
where
    F: FnOnce(Result<(), String>) + Send + 'static,
{
    invalidate_radio_cache();
    #[cfg(feature = "zbus-backend")]
    {
        let cb: Box<dyn FnOnce(Result<(), crate::bus::SystemBusError>) + Send> =
            Box::new(move |res| {
                record_bus_write_result(&res);
                on_complete(res.map_err(|e| e.user_message().to_string()));
            });
        match clone_bus_facade() {
            Ok(facade) => {
                if let Err((err, cb_back)) = facade.worker.request_set_wifi(enable, cb) {
                    cb_back(Err(err));
                }
            }
            Err(err) => cb(Err(err)),
        }
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let state = if enable { "on" } else { "off" };
        let mut cmd = Command::new("nmcli");
        cmd.args(["radio", "wifi", state]);
        run_command_async(cmd, on_complete);
    }
}

/// Dispatches a non-blocking Bluetooth power toggle. Returns immediately without waiting;
/// `on_complete` is invoked **exactly once** with the real operation result.
pub fn toggle_bluetooth_async<F>(enable: bool, on_complete: F)
where
    F: FnOnce(Result<(), String>) + Send + 'static,
{
    invalidate_radio_cache();
    #[cfg(feature = "zbus-backend")]
    {
        let cb: Box<dyn FnOnce(Result<(), crate::bus::SystemBusError>) + Send> =
            Box::new(move |res| {
                record_bus_write_result(&res);
                on_complete(res.map_err(|e| e.user_message().to_string()));
            });
        match clone_bus_facade() {
            Ok(facade) => {
                if let Err((err, cb_back)) = facade.worker.request_set_bluetooth(enable, cb) {
                    cb_back(Err(err));
                }
            }
            Err(err) => cb(Err(err)),
        }
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let state = if enable { "on" } else { "off" };
        let mut cmd = Command::new("bluetoothctl");
        cmd.args(["power", state]);
        run_command_async(cmd, on_complete);
    }
}

/// Spawns `squeekboard` check/launch on a background thread so UI startup never blocks on `pgrep`.
pub fn ensure_osk_running_async() {
    std::thread::spawn(|| {
        ensure_osk_running();
    });
}

/// Dispatches OSK visibility update without blocking the GTK main thread (neither `pgrep` nor D-Bus).
pub fn set_osk_visible_async(visible: bool) {
    #[cfg(feature = "zbus-backend")]
    {
        let cb: Box<dyn FnOnce(Result<(), crate::bus::SystemBusError>) + Send> =
            Box::new(move |res| {
                record_bus_write_result(&res);
            });
        match clone_bus_facade() {
            Ok(facade) => {
                if let Err((err, cb_back)) = facade.worker.request_set_osk_visible(visible, cb) {
                    cb_back(Err(err));
                }
            }
            Err(err) => cb(Err(err)),
        }
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        std::thread::spawn(move || {
            ensure_osk_running();
            let next = if visible { "true" } else { "false" };
            let mut cmd = Command::new("gdbus");
            cmd.args([
                "call",
                "--session",
                "--dest",
                "sm.puri.OSK0",
                "--object-path",
                "/sm/puri/OSK0",
                "--method",
                "sm.puri.OSK0.SetVisible",
                next,
            ]);
            cmd.stdout(Stdio::null()).stderr(Stdio::null());
            let _ = cmd.status();
        });
    }
}

/// Reads `PRETTY_NAME` from an os-release file, falling back to `"Linux (Bilinmiyor)"`.
pub fn read_os_pretty_name_from(path: &Path) -> String {
    if let Ok(raw) = fs::read_to_string(path) {
        for line in raw.lines() {
            if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                let cleaned = rest.trim().trim_matches('"').trim();
                if !cleaned.is_empty() {
                    return cleaned.to_string();
                }
            }
        }
    }
    "Linux (Bilinmiyor)".to_string()
}

/// Reads host `PRETTY_NAME` from `/etc/os-release`.
pub fn read_os_pretty_name() -> String {
    read_os_pretty_name_from(Path::new("/etc/os-release"))
}

/// Parses `ip -o -4 addr show up` output into `(interface_name, cidr)`, preferring USB/RNDIS
/// when present and ignoring loopback (`lo`).
pub fn parse_primary_ipv4_from_ip_output(ip_out: &str) -> Option<(String, String)> {
    let mut first_non_lo: Option<(String, String)> = None;
    for line in ip_out.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        // Format: `2: usb0    inet 10.15.19.82/24 brd ...`
        let Some(inet_idx) = parts.iter().position(|&p| p == "inet") else {
            continue;
        };
        if parts.len() <= inet_idx + 1 || parts.len() < 2 {
            continue;
        }
        let iface = parts[1].trim_end_matches(':');
        if iface == "lo" {
            continue;
        }
        let cidr = parts[inet_idx + 1].to_string();
        if iface.starts_with("usb") || iface.starts_with("rndis") {
            return Some((iface.to_string(), cidr));
        }
        if first_non_lo.is_none() {
            first_non_lo = Some((iface.to_string(), cidr));
        }
    }
    first_non_lo
}

/// Discovers the active primary IPv4 interface from the live host network stack.
pub fn read_primary_network_info() -> (String, String) {
    if let Ok(out) = Command::new("ip")
        .args(["-o", "-4", "addr", "show", "up"])
        .output()
    {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Some((iface, cidr)) = parse_primary_ipv4_from_ip_output(&stdout) {
                let label = if iface.starts_with("usb") || iface.starts_with("rndis") {
                    format!("USB Ağ ({iface})")
                } else {
                    format!("Ağ Arayüzü ({iface})")
                };
                return (label, cidr);
            }
        }
    }
    (
        "Ağ Arayüzü".to_string(),
        "Bağlı değil / Kullanılamıyor".to_string(),
    )
}

/// Reads active display resolution from DRM sysfs or fb0 virtual_size without hardcoding hardware.
pub fn read_display_summary_from(drm_dir: &Path, fb_virtual_size: &Path) -> String {
    if let Ok(entries) = fs::read_dir(drm_dir) {
        let mut names: Vec<std::path::PathBuf> = entries.flatten().map(|e| e.path()).collect();
        names.sort();
        for p in names {
            let status_path = p.join("status");
            let modes_path = p.join("modes");
            if let Ok(st) = fs::read_to_string(&status_path) {
                if st.trim() == "connected" {
                    if let Ok(modes) = fs::read_to_string(&modes_path) {
                        if let Some(first_mode) =
                            modes.lines().map(str::trim).find(|l| !l.is_empty())
                        {
                            return format!("Wayland / DRM ({first_mode})");
                        }
                    }
                }
            }
        }
    }
    if let Ok(fb) = fs::read_to_string(fb_virtual_size) {
        let parts: Vec<&str> = fb.trim().split(',').collect();
        if parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty() {
            return format!("Wayland / Framebuffer ({}×{})", parts[0], parts[1]);
        }
    }
    "Wayland (Sanal / Headless)".to_string()
}

/// Reads host display summary from `/sys/class/drm` and `/sys/class/graphics/fb0/virtual_size`.
pub fn read_display_summary() -> String {
    read_display_summary_from(
        Path::new("/sys/class/drm"),
        Path::new("/sys/class/graphics/fb0/virtual_size"),
    )
}

/// Reads default audio sink name, volume percentage, and mute state from `pactl`.
/// Returns `(sink_description, Some(volume_pct), muted)` when available, or
/// `("Ses sunucusu kullanılamıyor", None, false)` when `pactl`/daemon is absent.
pub fn read_audio_summary() -> (String, Option<u8>, bool) {
    let Ok(sink_out) = Command::new("pactl").args(["info"]).output() else {
        return (
            "Ses sunucusu kullanılamıyor (pactl yok)".to_string(),
            None,
            false,
        );
    };
    if !sink_out.status.success() {
        return ("Ses sunucusu etkin değil".to_string(), None, false);
    }
    let sink_name = parse_pactl_default_sink(&String::from_utf8_lossy(&sink_out.stdout));
    if sink_name.is_empty() {
        return ("Varsayılan ses çıkışı yok".to_string(), None, false);
    }
    let (vol_pct, muted) = Command::new("pactl")
        .args(["list", "sinks"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_pactl_sink_state(&String::from_utf8_lossy(&o.stdout), &sink_name))
        .unwrap_or((None, false));
    (sink_name, vol_pct, muted)
}

/// Parses `Default Sink:` / `Varsayılan Alıcı:` from `pactl info` output (PA 14.2+ compatible).
pub fn parse_pactl_default_sink(info_out: &str) -> String {
    for line in info_out.lines() {
        let trimmed = line.trim();
        for prefix in ["Default Sink:", "Varsayılan Alıcı:"] {
            if let Some(rest) = trimmed.strip_prefix(prefix) {
                return rest.trim().to_string();
            }
        }
    }
    String::new()
}

/// Parses volume % and mute state for `target_sink` from `pactl list sinks` output (PA 14.2+ compatible).
pub fn parse_pactl_sink_state(list_out: &str, target_sink: &str) -> (Option<u8>, bool) {
    let mut in_target = false;
    let mut vol_pct: Option<u8> = None;
    let mut muted = false;
    for line in list_out.lines() {
        let t = line.trim();
        if t.starts_with("Sink #") || t.starts_with("Alıcı #") {
            if in_target {
                break;
            }
            in_target = false;
            continue;
        }
        if let Some(name) = t.strip_prefix("Name:").or_else(|| t.strip_prefix("Ad:")) {
            in_target = name.trim() == target_sink;
            continue;
        }
        if !in_target {
            continue;
        }
        if let Some(m) = t
            .strip_prefix("Mute:")
            .or_else(|| t.strip_prefix("Sessiz:"))
        {
            let low = m.trim().to_ascii_lowercase();
            muted = low == "yes" || low == "evet";
        } else if (t.starts_with("Volume:") || t.starts_with("Ses:")) && vol_pct.is_none() {
            if let Some(pct_str) = t.split('%').next().and_then(|p| p.split('/').next_back()) {
                vol_pct = pct_str.trim().parse::<u8>().ok().map(|v| v.min(100));
            }
        }
    }
    (vol_pct, muted)
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatteryTelemetry {
    pub has_battery: bool,
    pub capacity_pct: Option<u8>,
    pub status: Option<String>,
    pub voltage_v: Option<f32>,
    pub external_power_online: Option<bool>,
}

/// Discovers real power_supply battery and AC/USB online state from sysfs.
/// Never fabricates a percentage when no battery node is present (e.g. QEMU).
pub fn read_battery_telemetry_from(power_supply_dir: &Path) -> BatteryTelemetry {
    let mut out = BatteryTelemetry {
        has_battery: false,
        capacity_pct: None,
        status: None,
        voltage_v: None,
        external_power_online: None,
    };
    let Ok(entries) = fs::read_dir(power_supply_dir) else {
        return out;
    };
    let mut paths: Vec<std::path::PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        let ptype = fs::read_to_string(p.join("type"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if ptype == "battery" && !out.has_battery {
            out.has_battery = true;
            out.capacity_pct = fs::read_to_string(p.join("capacity"))
                .ok()
                .and_then(|s| s.trim().parse::<u8>().ok())
                .map(|v| v.min(100));
            out.status = fs::read_to_string(p.join("status"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            out.voltage_v = fs::read_to_string(p.join("voltage_now"))
                .ok()
                .and_then(|s| s.trim().parse::<f32>().ok())
                .map(|uv| uv / 1_000_000.0);
        } else if matches!(ptype.as_str(), "mains" | "usb" | "usb_pd" | "usb_cdp") {
            if let Ok(online) = fs::read_to_string(p.join("online")) {
                let is_on = online.trim() == "1";
                out.external_power_online =
                    Some(out.external_power_online.unwrap_or(false) || is_on);
            }
        }
    }
    out
}

pub fn read_battery_telemetry() -> BatteryTelemetry {
    read_battery_telemetry_from(Path::new("/sys/class/power_supply"))
}

/// Discovers real thermal zones from sysfs (millidegree Celsius -> °C) without guessing missing sensors.
pub fn read_thermal_summary_from(thermal_dir: &Path) -> String {
    let Ok(entries) = fs::read_dir(thermal_dir) else {
        return "Termal sensör algılanmadı".to_string();
    };
    let mut zones: Vec<(String, f32)> = Vec::new();
    let mut paths: Vec<std::path::PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with("thermal_zone") {
            continue;
        }
        let ztype = fs::read_to_string(p.join("type"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let Ok(raw_temp) = fs::read_to_string(p.join("temp")) else {
            continue;
        };
        let Ok(milli_c) = raw_temp.trim().parse::<f32>() else {
            continue;
        };
        let label = if ztype.is_empty() {
            name.to_string()
        } else {
            ztype
        };
        zones.push((label, milli_c / 1000.0));
    }
    if zones.is_empty() {
        return "Termal sensör algılanmadı".to_string();
    }
    zones
        .into_iter()
        .take(3)
        .map(|(k, v)| format!("{k}: {v:.1}°C"))
        .collect::<Vec<_>>()
        .join(" • ")
}

pub fn read_thermal_summary() -> String {
    read_thermal_summary_from(Path::new("/sys/class/thermal"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioSinkInfo {
    pub name: String,
    pub is_default: bool,
}

/// Parses `pactl list sinks short` output, filtering out dummy null-sink SCO placeholders.
pub fn parse_audio_sinks_output(raw: &str, default_sink: &str) -> Vec<AudioSinkInfo> {
    let mut sinks = Vec::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let name = parts[1];
        let driver = parts[2];
        if driver == "module-null-sink.c" || name == "sink.fake.sco" {
            continue;
        }
        sinks.push(AudioSinkInfo {
            name: name.to_string(),
            is_default: name == default_sink,
        });
    }
    sinks
}

/// Lists real PulseAudio/PipeWire audio output sinks (empty when unavailable).
pub fn list_audio_sinks() -> Vec<AudioSinkInfo> {
    let default_sink = Command::new("pactl")
        .args(["info"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_pactl_default_sink(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();
    let Ok(out) = Command::new("pactl")
        .args(["list", "sinks", "short"])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_audio_sinks_output(&String::from_utf8_lossy(&out.stdout), &default_sink)
}

/// Sets default audio sink via `pactl set-default-sink` and verifies by re-reading `pactl info`.
pub fn set_default_audio_sink(sink_name: &str) -> Result<String, String> {
    let status = Command::new("pactl")
        .args(["set-default-sink", sink_name])
        .status()
        .map_err(|e| format!("pactl çalıştırılamadı: {e}"))?;
    if !status.success() {
        return Err(format!("set-default-sink hata kodu: {status}"));
    }
    let verify = Command::new("pactl")
        .args(["info"])
        .output()
        .map_err(|e| format!("pactl info doğrulanamadı: {e}"))?;
    let actual = parse_pactl_default_sink(&String::from_utf8_lossy(&verify.stdout));
    if actual == sink_name {
        Ok(actual)
    } else {
        Err(format!("Beklenen `{sink_name}`, okunan `{actual}`"))
    }
}

/// Sets `@DEFAULT_SINK@` volume percentage via `pactl` and verifies via PA 14.2-compatible read-back.
pub fn set_audio_volume_percent(pct: u8) -> Result<u8, String> {
    let clamped = pct.min(100);
    let status = Command::new("pactl")
        .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{clamped}%")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("pactl çalıştırılamadı: {e}"))?;
    if !status.success() {
        return Err(format!("set-sink-volume hata kodu: {status}"));
    }
    let (_, vol_opt, _) = read_audio_summary();
    vol_opt.ok_or_else(|| "Ses seviyesi geri okunamadı".to_string())
}

/// Sets `@DEFAULT_SINK@` mute state via `pactl` and verifies via PA 14.2-compatible read-back.
pub fn set_audio_mute(mute: bool) -> Result<bool, String> {
    let arg = if mute { "1" } else { "0" };
    let status = Command::new("pactl")
        .args(["set-sink-mute", "@DEFAULT_SINK@", arg])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("pactl çalıştırılamadı: {e}"))?;
    if !status.success() {
        return Err(format!("set-sink-mute hata kodu: {status}"));
    }
    let (_, vol_opt, actual_mute) = read_audio_summary();
    if vol_opt.is_none() {
        return Err("Ses durumu geri okunamadı".to_string());
    }
    Ok(actual_mute)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetworkInfo {
    pub ssid: String,
    pub signal: u8,
    pub secured: bool,
    pub security_label: String,
    pub active: bool,
}

pub fn normalize_wifi_security(raw: &str) -> String {
    let t = raw.trim();
    if t.is_empty() || t == "--" {
        return "Açık".to_string();
    }
    let up = t.to_ascii_uppercase();
    let has_wpa3 = up.contains("SAE") || up.contains("WPA3");
    let has_wpa2 = up.contains("WPA2");
    let has_wpa1 = up.contains("WPA1");
    let has_wep = up.contains("WEP");
    match (has_wpa2, has_wpa3) {
        (true, true) => "WPA2/WPA3".to_string(),
        (false, true) => "WPA3".to_string(),
        (true, false) => "WPA2".to_string(),
        (false, false) => {
            if has_wpa1 {
                "WPA".to_string()
            } else if has_wep {
                "WEP".to_string()
            } else {
                t.to_string()
            }
        }
    }
}

/// Parses `nmcli -t -f IN-USE,SSID,SIGNAL,SECURITY dev wifi list` output into deduplicated networks.
pub fn parse_nmcli_wifi_list(raw: &str) -> Vec<WifiNetworkInfo> {
    let mut nets: Vec<WifiNetworkInfo> = Vec::new();
    for line in raw.lines() {
        // nmcli -t escapes ':' inside fields as '\:'
        let mut fields: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(next_ch) = chars.next() {
                    cur.push(next_ch);
                }
            } else if ch == ':' {
                fields.push(std::mem::take(&mut cur));
            } else {
                cur.push(ch);
            }
        }
        fields.push(cur);
        if fields.len() < 4 {
            continue;
        }
        let active = fields[0].trim() == "*";
        let ssid = fields[1].trim().to_string();
        if ssid.is_empty() {
            continue;
        }
        let signal = fields[2].trim().parse::<u8>().unwrap_or(0).min(100);
        let security_label = normalize_wifi_security(&fields[3]);
        let secured = security_label != "Açık";
        if let Some(existing) = nets.iter_mut().find(|n| n.ssid == ssid) {
            if active {
                existing.active = true;
            }
            if signal > existing.signal {
                existing.signal = signal;
            }
            if !existing.secured && secured {
                existing.secured = true;
                existing.security_label = security_label;
            }
        } else {
            nets.push(WifiNetworkInfo {
                ssid,
                signal,
                secured,
                security_label,
                active,
            });
        }
    }
    nets.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| b.signal.cmp(&a.signal))
    });
    nets
}

/// Scans available Wi-Fi networks via `nmcli` without blocking UI when called on a worker thread.
fn run_command_with_timeout(
    cmd: &mut Command,
    timeout: std::time::Duration,
    timeout_msg: &str,
) -> Result<std::process::Output, String> {
    use std::io::Read;
    use std::process::Stdio;
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("komut çalıştırılamadı: {e}"))?;
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_handle = std::thread::spawn(move || -> std::io::Result<Vec<u8>> {
        let mut buf = Vec::new();
        if let Some(ref mut r) = out_pipe {
            r.read_to_end(&mut buf)?;
        }
        Ok(buf)
    });
    let err_handle = std::thread::spawn(move || -> std::io::Result<Vec<u8>> {
        let mut buf = Vec::new();
        if let Some(ref mut r) = err_pipe {
            r.read_to_end(&mut buf)?;
        }
        Ok(buf)
    });
    let kill_group = |ch: &mut std::process::Child| {
        #[cfg(unix)]
        {
            let pgid = ch.id() as libc::pid_t;
            if pgid > 0 {
                // Safety: pgid is a positive process group ID created by process_group(0).
                let rc = unsafe { libc::kill(-pgid, libc::SIGKILL) };
                if rc != 0 {
                    let err = std::io::Error::last_os_error();
                    if err.raw_os_error() != Some(libc::ESRCH) {
                        eprintln!("kill(-{pgid}, SIGKILL) uyarısı: {err}");
                    }
                }
            }
        }
        let _ = ch.kill();
        let _ = ch.wait();
    };
    let start = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    kill_group(&mut child);
                    let _ = out_handle.join();
                    let _ = err_handle.join();
                    return Err(timeout_msg.to_string());
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            Err(e) => {
                kill_group(&mut child);
                let _ = out_handle.join();
                let _ = err_handle.join();
                return Err(format!("komut beklenemedi: {e}"));
            }
        }
    };
    let stdout = out_handle
        .join()
        .map_err(|_| "stdout okuyucu panikledi".to_string())?
        .map_err(|e| format!("stdout okunamadı: {e}"))?;
    let stderr = err_handle
        .join()
        .map_err(|_| "stderr okuyucu panikledi".to_string())?
        .map_err(|e| format!("stderr okunamadı: {e}"))?;
    Ok(std::process::Output {
        status,
        stdout,
        stderr,
    })
}

pub fn scan_wifi_networks() -> Result<Vec<WifiNetworkInfo>, String> {
    let mut cmd = Command::new("nmcli");
    cmd.args([
        "-t",
        "-f",
        "IN-USE,SSID,SIGNAL,SECURITY",
        "dev",
        "wifi",
        "list",
        "--rescan",
        "yes",
    ]);
    let out = run_command_with_timeout(
        &mut cmd,
        std::time::Duration::from_secs(12),
        "Wi-Fi taraması zaman aşımına uğradı",
    )?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Wi-Fi taraması başarısız".to_string()
        } else {
            err
        });
    }
    Ok(parse_nmcli_wifi_list(&String::from_utf8_lossy(&out.stdout)))
}

pub fn classify_wifi_error(raw: &str) -> WifiConnectError {
    let low = raw.to_ascii_lowercase();
    if low.contains("secrets were required")
        || low.contains("no secrets")
        || low.contains("bad password")
        || low.contains("incorrect password")
        || low.contains("auth")
        || low.contains("parola")
    {
        WifiConnectError::WrongPassword
    } else if low.contains("timeout") || low.contains("timed out") || low.contains("zaman aşımı")
    {
        WifiConnectError::Timeout
    } else if low.contains("no network with ssid")
        || low.contains("not found")
        || low.contains("unreachable")
        || low.contains("no wi-fi device")
    {
        WifiConnectError::NetworkUnreachable
    } else {
        WifiConnectError::Other(raw.trim().to_string())
    }
}

/// Returns `true` if NetworkManager already has a saved Wi-Fi connection profile for `ssid`.
pub fn has_saved_wifi_profile(ssid: &str) -> bool {
    #[cfg(feature = "zbus-backend")]
    {
        crate::bus::has_saved_wifi_profile_zbus(ssid)
    }
    #[cfg(not(feature = "zbus-backend"))]
    {
        let Ok(out) = Command::new("nmcli")
            .args(["-t", "-f", "NAME,TYPE", "connection", "show"])
            .output()
        else {
            return false;
        };
        if !out.status.success() {
            return false;
        }
        String::from_utf8_lossy(&out.stdout).lines().any(|line| {
            let mut parts = line.splitn(2, ':');
            let name = parts.next().unwrap_or("");
            let ctype = parts.next().unwrap_or("");
            name == ssid && ctype == "802-11-wireless"
        })
    }
}

/// Connects to a Wi-Fi SSID via NetworkManager D-Bus (`zbus-backend`) without passing secrets in argv/files/logs.
pub fn connect_wifi_network_with_options(
    ssid: &str,
    password: Option<&str>,
    security_label: &str,
    save_profile: bool,
) -> Result<(), WifiConnectError> {
    #[cfg(feature = "zbus-backend")]
    let res = crate::bus::connect_wifi_zbus(ssid, password, security_label, save_profile);
    #[cfg(not(feature = "zbus-backend"))]
    let res = {
        use std::io::Write;
        let _ = (security_label, save_profile);
        let mut cmd = Command::new("nmcli");
        if password.is_some_and(|p| !p.is_empty()) {
            cmd.args(["--wait", "15", "dev", "wifi", "connect", ssid, "--ask"]);
            cmd.stdin(Stdio::piped());
        } else {
            cmd.args(["--wait", "15", "dev", "wifi", "connect", ssid]);
        }
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| WifiConnectError::ServiceUnavailable(e.to_string()))?;
        if let Some(pw) = password.filter(|p| !p.is_empty()) {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = writeln!(stdin, "{pw}");
            }
        }
        let out = child
            .wait_with_output()
            .map_err(|e| WifiConnectError::Other(e.to_string()))?;
        if out.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(classify_wifi_error(&err))
        }
    };
    if res.is_ok() {
        invalidate_radio_cache();
    }
    res
}

/// Connects to a Wi-Fi SSID (never logs or passes passwords in command-line arguments).
pub fn connect_wifi_network(ssid: &str, password: Option<&str>) -> Result<(), String> {
    connect_wifi_network_with_options(ssid, password, "WPA2", true).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_date_formats_properly() {
        assert_eq!(format_turkish_date(1, 22, 12), "Salı, 22 Aralık");
        assert_eq!(format_turkish_date(0, 1, 1), "Pazartesi, 1 Ocak");
    }

    #[test]
    fn soc_temp_prefers_exynos_therm_zones_over_fuelgauge() {
        let dir = std::env::temp_dir().join("pardus_pure_therm_exynos");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("thermal_zone0")).unwrap();
        fs::create_dir_all(dir.join("thermal_zone1")).unwrap();
        fs::create_dir_all(dir.join("thermal_zone2")).unwrap();
        fs::write(dir.join("thermal_zone0/type"), "max77854-fuelgauge\n").unwrap();
        fs::write(dir.join("thermal_zone0/temp"), "31200\n").unwrap();
        fs::write(dir.join("thermal_zone1/type"), "therm_zone0\n").unwrap();
        fs::write(dir.join("thermal_zone1/temp"), "39500\n").unwrap();
        fs::write(dir.join("thermal_zone2/type"), "therm_zone1\n").unwrap();
        fs::write(dir.join("thermal_zone2/temp"), "42100\n").unwrap();

        let temp = read_soc_temp_from_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!((temp - 42.1).abs() < 0.01);
    }

    #[test]
    fn soc_temp_falls_back_to_zone0_when_no_therm_zone() {
        let dir = std::env::temp_dir().join("pardus_pure_therm_fallback");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("thermal_zone0")).unwrap();
        fs::write(dir.join("thermal_zone0/type"), "acpitz\n").unwrap();
        fs::write(dir.join("thermal_zone0/temp"), "44000\n").unwrap();

        let temp = read_soc_temp_from_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!((temp - 44.0).abs() < 0.01);
    }

    #[test]
    fn device_label_prefers_profile_file_then_dt_model() {
        let dir = std::env::temp_dir().join("pardus_pure_dev_label");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let prof = dir.join("device-profile");
        let dt = dir.join("model");
        fs::write(&dt, "Samsung Galaxy S7 (herolte)\0").unwrap();
        assert_eq!(
            read_device_label_from(&prof, &dt),
            "Samsung Galaxy S7 (herolte)"
        );
        fs::write(&prof, "samsung/herolte\n").unwrap();
        assert_eq!(read_device_label_from(&prof, &dt), "samsung/herolte");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn os_pretty_name_parses_os_release_and_handles_missing() {
        let dir = std::env::temp_dir().join("pardus_pure_os_release");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let osr = dir.join("os-release");
        assert_eq!(read_os_pretty_name_from(&osr), "Linux (Bilinmiyor)");
        fs::write(
            &osr,
            "NAME=\"Debian GNU/Linux\"\nPRETTY_NAME=\"Debian GNU/Linux 13 (trixie)\"\n",
        )
        .unwrap();
        assert_eq!(
            read_os_pretty_name_from(&osr),
            "Debian GNU/Linux 13 (trixie)"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn primary_ipv4_prefers_usb_and_ignores_loopback() {
        let lo_only = "1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever preferred_lft forever\n";
        assert_eq!(parse_primary_ipv4_from_ip_output(lo_only), None);

        let qemu_net = "1: lo    inet 127.0.0.1/8 scope host lo\n2: enp0s2    inet 10.0.2.15/24 brd 10.0.2.255 scope global dynamic enp0s2\n";
        assert_eq!(
            parse_primary_ipv4_from_ip_output(qemu_net),
            Some(("enp0s2".to_string(), "10.0.2.15/24".to_string()))
        );

        let s7_usb = "1: lo    inet 127.0.0.1/8 scope host lo\n3: wlan0    inet 192.168.1.50/24 scope global wlan0\n5: usb0    inet 10.15.19.82/24 scope global usb0\n";
        assert_eq!(
            parse_primary_ipv4_from_ip_output(s7_usb),
            Some(("usb0".to_string(), "10.15.19.82/24".to_string()))
        );
    }

    #[test]
    fn display_summary_reads_drm_fb0_or_headless() {
        let dir = std::env::temp_dir().join("pardus_pure_disp_summary");
        let _ = fs::remove_dir_all(&dir);
        let drm = dir.join("drm");
        let fb0 = dir.join("virtual_size");
        assert_eq!(
            read_display_summary_from(&drm, &fb0),
            "Wayland (Sanal / Headless)"
        );

        fs::create_dir_all(drm.join("card0-DSI-1")).unwrap();
        fs::write(&fb0, "1440,2560\n").unwrap();
        assert_eq!(
            read_display_summary_from(&drm, &fb0),
            "Wayland / Framebuffer (1440×2560)"
        );

        fs::write(drm.join("card0-DSI-1/status"), "connected\n").unwrap();
        fs::write(drm.join("card0-DSI-1/modes"), "1440x2560\n").unwrap();
        assert_eq!(
            read_display_summary_from(&drm, &fb0),
            "Wayland / DRM (1440x2560)"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn battery_and_thermal_report_absent_honestly_and_parse_real_sysfs() {
        let dir = std::env::temp_dir().join("pardus_pure_bat_therm");
        let _ = fs::remove_dir_all(&dir);
        let ps = dir.join("power_supply");
        let th = dir.join("thermal");
        let empty_bat = read_battery_telemetry_from(&ps);
        assert!(!empty_bat.has_battery);
        assert_eq!(empty_bat.capacity_pct, None);
        assert_eq!(read_thermal_summary_from(&th), "Termal sensör algılanmadı");

        fs::create_dir_all(ps.join("battery")).unwrap();
        fs::create_dir_all(ps.join("ac")).unwrap();
        fs::write(ps.join("battery/type"), "Battery\n").unwrap();
        fs::write(ps.join("battery/capacity"), "84\n").unwrap();
        fs::write(ps.join("battery/status"), "Discharging\n").unwrap();
        fs::write(ps.join("battery/voltage_now"), "4120000\n").unwrap();
        fs::write(ps.join("ac/type"), "Mains\n").unwrap();
        fs::write(ps.join("ac/online"), "0\n").unwrap();
        let bat = read_battery_telemetry_from(&ps);
        assert!(bat.has_battery);
        assert_eq!(bat.capacity_pct, Some(84));
        assert_eq!(bat.status.as_deref(), Some("Discharging"));
        assert!((bat.voltage_v.unwrap() - 4.12).abs() < 0.01);
        assert_eq!(bat.external_power_online, Some(false));

        fs::create_dir_all(th.join("thermal_zone0")).unwrap();
        fs::write(th.join("thermal_zone0/type"), "exynos-therm\n").unwrap();
        fs::write(th.join("thermal_zone0/temp"), "38400\n").unwrap();
        assert_eq!(read_thermal_summary_from(&th), "exynos-therm: 38.4°C");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn audio_sink_parser_filters_fake_null_sinks() {
        let raw = "0\tsink.primary-out\tmodule-droid-card.c\ts16le 2ch 48000Hz\tIDLE\n1\tsink.fake.sco\tmodule-null-sink.c\ts16le 1ch 8000Hz\tIDLE\n";
        let sinks = parse_audio_sinks_output(raw, "sink.primary-out");
        assert_eq!(sinks.len(), 1);
        assert_eq!(sinks[0].name, "sink.primary-out");
        assert!(sinks[0].is_default);
    }

    #[test]
    fn nmcli_wifi_list_parser_deduplicates_and_handles_escaped_colons() {
        let raw =
            " :My\\:HomeNet:65:WPA2\n*:PardusGuest:82:--\n :My\\:HomeNet:78:WPA2\n : :40:WPA2\n";
        let nets = parse_nmcli_wifi_list(raw);
        assert_eq!(nets.len(), 2);
        assert_eq!(nets[0].ssid, "PardusGuest");
        assert!(nets[0].active);
        assert!(!nets[0].secured);
        assert_eq!(nets[1].ssid, "My:HomeNet");
        assert_eq!(nets[1].signal, 78);
        assert!(nets[1].secured);
    }

    #[test]
    fn pactl_14_turkish_and_english_parsers_work() {
        let tr_info = "Sunucu Adı: pulseaudio\nVarsayılan Alıcı: sink.primary-out\n";
        assert_eq!(parse_pactl_default_sink(tr_info), "sink.primary-out");
        let en_info = "Server Name: pulseaudio\nDefault Sink: alsa_output.virt\n";
        assert_eq!(parse_pactl_default_sink(en_info), "alsa_output.virt");

        let tr_list = "Alıcı #0\n\tAd: sink.primary-out\n\tSessiz: hayır\n\tSes: front-left: 36044 /  55% / -15,58 dB\nAlıcı #1\n\tAd: sink.fake.sco\n\tSessiz: evet\n";
        assert_eq!(
            parse_pactl_sink_state(tr_list, "sink.primary-out"),
            (Some(55), false)
        );
        assert_eq!(
            parse_pactl_sink_state(tr_list, "sink.fake.sco"),
            (None, true)
        );
    }

    #[test]
    fn radio_health_distinguishes_real_false_from_dbus_errors() {
        let now = std::time::Instant::now();
        let snap_off = crate::bus::RadioSnapshot {
            wifi_enabled: Ok(false),
            wifi_ssid: Ok(String::new()),
            bt_powered: Ok(false),
            fetched_at: now,
            from_cache: true,
        };
        let h_off = radio_health_from_snapshot(Ok(&snap_off), None);
        assert_eq!(h_off.wifi_enabled, Ok(false));
        assert_eq!(h_off.bt_powered, Ok(false));
        assert_eq!(h_off.availability, BusServiceAvailability::Available);
        assert!(h_off.is_cached);
        assert!(h_off.last_error_code.is_none());

        let snap_err = crate::bus::RadioSnapshot {
            wifi_enabled: Err(crate::bus::SystemBusError::ServiceUnavailable(
                "nm down".into(),
            )),
            wifi_ssid: Err(crate::bus::SystemBusError::ServiceUnavailable(
                "nm down".into(),
            )),
            bt_powered: Err(crate::bus::SystemBusError::ServiceUnavailable(
                "bluez down".into(),
            )),
            fetched_at: now,
            from_cache: false,
        };
        let h_err = radio_health_from_snapshot(Ok(&snap_err), None);
        assert!(h_err.wifi_enabled.is_err());
        assert!(h_err.wifi_ssid.is_err());
        assert!(h_err.bt_powered.is_err());
        assert_eq!(h_err.availability, BusServiceAvailability::Unavailable);
        assert_eq!(h_err.last_error_code.as_deref(), Some("ServiceUnavailable"));
        assert!(h_err.last_error_user_message.is_some());
    }

    #[test]
    fn radio_health_write_error_retained_on_cache_and_cleared_on_fresh_healthy_probe() {
        let now = std::time::Instant::now();
        let slot = std::sync::Mutex::new(Some((
            "MethodFailed".to_string(),
            "Sistem servisi işlemi reddetti.".to_string(),
        )));
        let cached_ok = crate::bus::RadioSnapshot {
            wifi_enabled: Ok(true),
            wifi_ssid: Ok("Pardus".into()),
            bt_powered: Ok(true),
            fetched_at: now,
            from_cache: true,
        };
        // Cached hit MUST retain prior write error until a fresh probe or successful write.
        let retained = resolve_write_error_for_snapshot(&slot, Ok(&cached_ok));
        assert!(retained.is_some());

        // Fresh live probe with all 3 reads Ok MUST clear the write error.
        let fresh_ok = crate::bus::RadioSnapshot {
            wifi_enabled: Ok(true),
            wifi_ssid: Ok("Pardus".into()),
            bt_powered: Ok(true),
            fetched_at: now,
            from_cache: false,
        };
        let cleared = resolve_write_error_for_snapshot(&slot, Ok(&fresh_ok));
        assert!(cleared.is_none());
        let h = radio_health_from_snapshot(Ok(&fresh_ok), cleared);
        assert_eq!(h.availability, BusServiceAvailability::Available);
    }

    #[test]
    fn legacy_async_command_reports_real_exit_status() {
        let (tx_ok, rx_ok) = std::sync::mpsc::channel();
        run_command_async(Command::new("true"), move |res| {
            let _ = tx_ok.send(res);
        });
        assert!(rx_ok
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap()
            .is_ok());

        let (tx_err, rx_err) = std::sync::mpsc::channel();
        run_command_async(Command::new("false"), move |res| {
            let _ = tx_err.send(res);
        });
        assert!(rx_err
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap()
            .is_err());
    }

    #[test]
    fn set_osk_visible_async_returns_immediately_without_blocking() {
        let t0 = std::time::Instant::now();
        set_osk_visible_async(false);
        assert!(t0.elapsed() < std::time::Duration::from_millis(25));
    }

    #[test]
    fn wifi_security_and_error_classification_work() {
        assert_eq!(normalize_wifi_security("--"), "Açık");
        assert_eq!(normalize_wifi_security("WPA2"), "WPA2");
        assert_eq!(normalize_wifi_security("WPA2 SAE"), "WPA2/WPA3");
        assert_eq!(normalize_wifi_security("SAE"), "WPA3");

        assert_eq!(
            classify_wifi_error("Error: Secrets were required, but not provided."),
            WifiConnectError::WrongPassword
        );
        assert_eq!(
            classify_wifi_error("Connection activation timed out"),
            WifiConnectError::Timeout
        );
        assert_eq!(
            classify_wifi_error("No network with SSID 'TestNet' found."),
            WifiConnectError::NetworkUnreachable
        );
        assert_eq!(classify_nm_reason(7), WifiConnectError::WrongPassword);
        assert_eq!(classify_nm_reason(9), WifiConnectError::Timeout);
        assert_eq!(classify_nm_reason(38), WifiConnectError::NetworkUnreachable);
    }

    #[cfg(unix)]
    #[test]
    fn run_command_with_timeout_kills_process_group_and_returns_promptly() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "sleep 5 & wait"]);
        let start = std::time::Instant::now();
        let res = run_command_with_timeout(
            &mut cmd,
            std::time::Duration::from_millis(150),
            "test timeout",
        );
        assert_eq!(res.unwrap_err(), "test timeout");
        assert!(start.elapsed() < std::time::Duration::from_secs(2));
    }
}
