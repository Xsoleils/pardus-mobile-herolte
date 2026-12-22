<div align="center">

# Pardus Mobile (`herolte`) — **Pardus Pure**

**Native Rust Wayland Smartphone OS running on Samsung Galaxy S7 (`SM-G930F` / Exynos 8890)**

[![CI](https://github.com/Xsoleils/pardus-mobile-herolte/actions/workflows/ci.yml/badge.svg)](https://github.com/Xsoleils/pardus-mobile-herolte/actions/workflows/ci.yml)
![Language](https://img.shields.io/badge/Rust-1.100%2B-F5A623?logo=rust&logoColor=white)
![Base](https://img.shields.io/badge/Pardus-23%20(yirmiuc)%20ARM64-0B0D12)
![Display](https://img.shields.io/badge/Wayland-phoc%20%2B%20libhybris-151922)
![License](https://img.shields.io/badge/License-GPL--3.0-blue)

*Gerçek donanımda çalışan, sıfırdan **Rust** ile geliştirilmiş mobil kabuk ve dokunmatik-öncelikli yerel uygulamalar.*

</div>

---

## Canlı Cihaz Ekran Görüntüleri (Samsung Galaxy S7 `SM-G930F`)

| Açılış Ekranı | Pardus Pure Ana Ekran | Yerel Mobil Ayarlar (Rust) | Çoklu Görev (`wlr-foreign-toplevel`) |
| :---: | :---: | :---: | :---: |
| ![Splash](docs/screenshots/pardus_pure_splash.png) | ![Home](docs/screenshots/pardus_pure_home.png) | ![Settings](docs/screenshots/pardus_pure_files.png) | ![Recents](docs/screenshots/pardus_pure_recents.png) |

---

## Mimari (`Cargo Workspace` — Saf Rust)

```mermaid
flowchart TB
    PHOC["phoc Wayland Compositor (libhybris / hwcomposer)"]
    SHELL["pardus-pure-shell (Rust • 773 KB)"]
    CORE["pardus-pure-core (Rust Library)"]
    APPS["pardus-pure-settings / files / calc (Rust + GTK4)"]

    PHOC <-->|"wlr-layer-shell (BOTTOM / TOP / OVERLAY)"| SHELL
    PHOC <-->|"wlr-foreign-toplevel-management"| CORE
    SHELL --> CORE
    CORE <-->|"sysfs / nmcli / bluetoothctl / OSK0"| SYS["Pardus 23 (yirmiuc) • Linux 3.18.140"]
    APPS --> CORE
```

- **`crates/pardus-pure-core`**: Obsidyen (`#0B0D12`) & Pardus Altın (`#F5A623`) tema token'ları, gerçek Wayland `zwlr_foreign_toplevel_manager_v1` pencere yöneticisi, pil/sıcaklık/parlaklık/Wi-Fi/BT/OSK sistem köprüsü ve birim testleri.
- **`crates/pardus-pure-shell`**: 773 KB derlenmiş `aarch64` Rust mobil kabuk — hareket çubuğu (`Gesture Pill`), `Layer::Top`/`Layer::Bottom` geçişli ana ekran, tıklama-geçirgen gece ışığı katmanı, hızlı kontrol şeridi ve canlı `wlr-foreign-toplevel` kartlı çoklu görev.
- **`crates/pardus-pure-settings`**: Masaüstü `gnome-control-center` yerine alt sekmeli (`Ağ`, `Ekran`, `Ses`, `Sistem`) yerel Rust + GTK4 Ayarlar uygulaması.
- **`crates/pardus-pure-files`**: Başparmak erişimli yerel Rust + GTK4 Dosyalar uygulaması.
- **`crates/pardus-pure-calc`**: Anında açılan yerel Rust + GTK4 Hesap Makinesi.

---

## Doğrulanmış Donanım Matrisi (`SM-G930F` / `herolte`)

Detaylı kanıtlar, loglar ve test kayıtları için [docs/DURUM.md](docs/DURUM.md) ve kurtarma adımları için [docs/KURTARMA.md](docs/KURTARMA.md) dosyalarına bakın.

| Bileşen | Durum | Detay |
|---|---|---|
| **Çekirdek & Rootfs** | ✅ Çalışıyor | Pardus 23 (`yirmiuc`, `arm64`) microSD `/dev/mmcblk0p3`, Linux `3.18.140` (Halium 11) |
| **Ekran & GPU** | ✅ Çalışıyor | `ARM Mali-T880` (`libhybris` + `phoc`), 60 Hz, 90° döndürme & parlaklık (`brightnessctl`) |
| **Açılış Süresi & Splash** | ✅ Çalışıyor | `graphical.target` `14.26s`, Apple tarzı saf siyah + beyaz Pardus logosu |
| **Dokunmatik & Türkçe Q/F Klavye** | ✅ Çalışıyor | `sec_touchscreen`, `squeekboard` Türkçe Q (`tr`) & F (`tr+f`) |
| **Wi-Fi & USB RNDIS** | ✅ Çalışıyor | `wlan0` (`NetworkManager`/`wpasupplicant`) + USB `10.15.19.82` |
| **Bluetooth** | ✅ Çalışıyor | BCM4359 `hci0` (`/dev/ttySAC1`, `herolte-bluetooth.service`), A2DP & tarama |
| **Ses (Hoparlör / Ahize / Mik.)** | ✅ Çalışıyor | `pulseaudio 14.2` + `droid_card.primary` (`sink.primary-out`, `source.droid`) |
| **Modem / RIL** | ✅ Çalışıyor | `ofono 1.24` + `ofono-ril-binder-plugin` (`/ril_0`, `Powered: true`) |
| **Isıl Yönetim** | ⚠️ Kısmen | `99-exynos8890-fimc-lock.rules` ile `30–44°C` (kamera sürücüsü geçici olarak kilitli) |

---

## Derleme ve Test

```bash
# Yerel doğrulama (format, clippy, birim testleri)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Samsung Galaxy S7 (aarch64, Pardus 23 sysroot) çapraz derleme
bash scripts/build-rust-arm64.sh
```

> **Not:** Bu proje bağımsız bir açık kaynak topluluk çalışmasıdır; TÜBİTAK ULAKBİM'in resmî ürünü değildir.
