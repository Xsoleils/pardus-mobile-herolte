# Pardus Mobile — Platform Mimarisi

```mermaid
flowchart TB
    UI["Pardus Pure Shell (GTK3 + gtk-layer-shell) & GTK4 Uygulamalar"]
    CORE["pardus-pure-core (auth, system, apps, theme)"]
    PROF["Cihaz Profilleri (devices/common/schemas/device-profile.schema.json)"]
    HAL["Uyumluluk Hattı: Halium 11 / libhybris / phoc 0.28.0"]
    MAIN["Araştırma Hattı: Exynos 8890 Mainline / QEMU arm64-virt"]

    UI --> CORE
    CORE --> PROF
    PROF --> HAL
    PROF --> MAIN
```

## 1. Katmanlar (Mevcut vs Hedef)
- **Mevcut Uygulama:** `crates/pardus-pure-shell` (GTK3), `crates/pardus-pure-{settings,files,calc}` (GTK4), `crates/pardus-pure-core` (PAM `auth.rs`, sysfs/CLI `system.rs`), `devices/common/schemas/device-profile.schema.json` (tek doğruluk kaynağı) ve `devices/samsung/herolte/` + `devices/qemu/arm64-virt/` profilleri.
- **Gelecek Tasarım:** `system.rs` içindeki `nmcli`/`bluetoothctl` alt süreç yoklamalarının D-Bus (`zbus`/`gio`) arayüzüne taşınması ve cihaz profillerinin `build-pardus-mobile-rootfs.sh` içinde tüm servis/udev kurallarını dinamik üretmesi.

## 2. Profil Yükleme ve Doğrulama Akışı
1. `devices/common/schemas/device-profile.schema.json` tek doğruluk kaynağıdır.
2. `devices/common/scripts/validate-device-profile.py` kuralları doğrudan bu JSON Schema'dan okuyarak YAML profillerini doğrular.
3. `devices/common/scripts/render-build-manifest.py` derleme öncesi `build-manifest.json` üretir; sanal profiller (`qemu/arm64-virt`) `DRY_RUN=1` olmadan fiziksel rootfs mutasyonuna sokulmaz.
