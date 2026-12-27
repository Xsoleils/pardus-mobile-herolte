use chrono::{Datelike, Local, Timelike};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const RADIO_CACHE_TTL: Duration = Duration::from_secs(15);

struct RadioCache {
    updated_at: Instant,
    wifi_ssid: String,
    bt_powered: bool,
}

fn radio_cache() -> &'static Mutex<Option<RadioCache>> {
    static CACHE: OnceLock<Mutex<Option<RadioCache>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

pub fn invalidate_radio_cache() {
    if let Ok(mut guard) = radio_cache().lock() {
        *guard = None;
    }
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
    // Fast-path: if wlan0 is not operstate=up, skip spawning nmcli.
    if let Ok(state) = fs::read_to_string("/sys/class/net/wlan0/operstate") {
        if state.trim() != "up" {
            return String::new();
        }
    }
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

pub fn read_wifi_enabled() -> bool {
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
    // Fast-path: if no HCI adapter exists in sysfs, avoid spawning bluetoothctl.
    if !Path::new("/sys/class/bluetooth/hci0").exists() {
        return false;
    }
    Command::new("bluetoothctl")
        .arg("show")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("Powered: yes"))
        .unwrap_or(false)
}

pub fn collect_status() -> SystemStatus {
    let now = Local::now();
    let (battery_pct, battery_charging) = read_battery();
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

pub fn toggle_osk() {
    ensure_osk_running();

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
    let state = if enable { "on" } else { "off" };
    let mut cmd = Command::new("nmcli");
    cmd.args(["radio", "wifi", state]);
    spawn_reaped(cmd);
}

pub fn toggle_bluetooth(enable: bool) {
    invalidate_radio_cache();
    let state = if enable { "on" } else { "off" };
    let mut cmd = Command::new("bluetoothctl");
    cmd.args(["power", state]);
    spawn_reaped(cmd);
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
}
