<div align="center">

# Pardus Mobile (`herolte`) — **Pardus Pure**

**Farklı mobil donanımlara uyarlanabilir modüler Pardus mobil platformu mimarisi — İlk fiziksel referans cihaz: Samsung Galaxy S7 (`SM-G930F` / `herolte`, Exynos 8890) • Sanal doğrulama hedefi: QEMU ARM64 (`debian13-arm64`)**

[![CI](https://github.com/Xsoleils/pardus-mobile-herolte/actions/workflows/ci.yml/badge.svg)](https://github.com/Xsoleils/pardus-mobile-herolte/actions/workflows/ci.yml)
![Language](https://img.shields.io/badge/Rust-2021%20(1.100%2B)-F5A623?logo=rust&logoColor=white)
![Base](https://img.shields.io/badge/Pardus-23%20(yirmiuc)%20ARM64-0B0D12)
![Display](https://img.shields.io/badge/Wayland-phoc%200.28.0%20%2B%20libhybris-151922)
![License](https://img.shields.io/badge/License-GPL--3.0--or--later-blue)

*İlk fiziksel referans cihaz (`samsung/herolte`) üzerinde test edilen prototip (`n=10` soğuk açılış ort. `26.29s`, 27 Aralık drop-in sonrası `n=1` `15.25s`, `41+ saat` kesintisiz çalışma, `130` otomatik Rust testi); sanal hedef (`qemu/arm64-virt`) şema, `DRY_RUN=1` ve Debian 13 ARM64 canlı `phoc` Wayland smoke-test doğrulaması içindir (ikinci fiziksel cihaz kanıtı değildir).*

</div>

---

## Proje Kapsamı ve Dürüstlük İlkesi

Bu depo modüler, cihazdan bağımsız çekirdek ve cihaz profili (`devices/<vendor>/<device>/device.yaml` + JSON Schema) mimarisiyle Pardus mobil platformunu hedefler; ancak **çoklu fiziksel cihaz desteği iddia etmez**. Fiziksel olarak desteklenen ve canlı telemetrisi doğrulanmış tek hedef **Samsung Galaxy S7 (`SM-G930F` / `herolte`)** prototipidir (`support_tier: physical-prototype`). `devices/qemu/arm64-virt/` profili yalnızca şema, `DRY_RUN=1` ve Debian 13 ARM64 (`phoc`) sanal doğrulaması için kullanılan deneysel sanal referans hedeftir (`support_tier: virtual-experimental`). Çalışan **Halium 11 / Linux `3.18.140`** altyapısı korunurken, **Exynos 8890 Mainline Linux** çalışmaları ayrı bir araştırma hattı olarak yürütülür.

Tüm alt sistemler belgelerde beş açık sınıfa ayrılır:
- **Uygulandı ve Test Edildi (`implemented & tested`)**
- **Kısmen Test Edildi (`partially tested`)**
- **Deneysel / Yalnızca Sanal (`experimental / virtual-only`)**
- **Engellenmiş (`blocked`)**
- **Planlanan / Test Edilmedi (`planned / untested`)**

---

## Canlı Cihaz Ekran Görüntüleri (Samsung Galaxy S7 `SM-G930F`)

> Not: Aşağıdaki ekran görüntüleri canlı cihaz üzerinde `grim` aracılığıyla alınmıştır. 27 Aralık 2026 itibarıyla PAM kimlik doğrulaması + `0600` atomik disk lockout kalıcılığı (`r2_9`), Exynos `therm_zone*` SoC okuması ve cihaz-bağımsız `pardus-pure-settings` içeren güncel ARM64 ikilileri canlı S7'ye kurulup doğrulanmıştır (`docs/screenshots/pardus_pure_live_20261227.png`).

| Açılış Ekranı (`pardus-splash`) | Pardus Pure Ana Ekran (GTK3) | Yerel Ayarlar (GTK4) | Yerel Dosyalar (GTK4) | Çoklu Görev (`wlr-foreign-toplevel`) |
| :---: | :---: | :---: | :---: | :---: |
| ![Splash](docs/screenshots/pardus_pure_splash.png) | ![Home](docs/screenshots/pardus_pure_home.png) | ![Settings](docs/screenshots/pardus_pure_settings.png) | ![Files](docs/screenshots/pardus_pure_files.png) | ![Recents](docs/screenshots/pardus_pure_recents.png) |

---

## Mimari (`Cargo Workspace` — GTK3 / GTK4 Ayrımı)

```mermaid
flowchart TB
    PHOC["phoc 0.28.0 / libwlroots7d 0.12.0\n(libhybris hwcomposer, ext-session-lock-v1 YOK)"]
    SHELL["pardus-pure-shell\n(Rust + GTK3 gtk 0.18 + gtk-layer-shell 0.8)"]
    SPLASH["scripts/pardus-splash.py\n(fb0 mmap + Wayland GTK3 Gtk 3.0)"]
    CORE["pardus-pure-core\n(auth PAM dlopen, toplevel, apps, icons, system, theme)"]
    APPS["pardus-pure-settings / files / calc\n(Rust + GTK4 gtk4 0.7 v4_8)"]

    PHOC <-->|"zwlr_layer_shell_v1 (BOTTOM / TOP / OVERLAY)"| SHELL
    PHOC <-->|"zwlr_foreign_toplevel_manager_v1"| CORE
    PHOC <-->|"GtkLayerShell 0.1 (OVERLAY)"| SPLASH
    SHELL --> CORE
    APPS --> CORE
    CORE <-->|"sysfs / nmcli / bluetoothctl / libpam.so.0 / OSK0"| SYS["Pardus 23 (yirmiuc) • Linux 3.18.140"]
```

- **`crates/pardus-pure-core`** *(araç takımı bağımsız)*: Tema belirteçleri (`SHELL_CSS` GTK3 için, `APP_GTK4_CSS` GTK4 için), `zwlr_foreign_toplevel_manager_v1` istemcisi (`ToplevelController`), sistem/sysfs köprüsü (`system.rs`), uygulama kataloğu (`apps.rs`, 20 uygulama), SVG simgeler (`icons.rs`) ve kilit ekranı kimlik doğrulama çekirdeği (`auth.rs`: `SecretBuffer` bellek sıfırlama, `dlopen("libpam.so.0")` tabanlı `LinuxPamBackend`, `0/5/15/30s` sınırlı geri çekilmeli `LockController`).
- **`crates/pardus-pure-shell`** *(**GTK3**: `gtk = "0.18"`, `gtk-layer-shell = "0.8"`)*: Hareket çubuğu (`nav.rs`), `Layer::Top`/`Layer::Bottom` geçişli ana ekran (`home.rs`), uygulama çekmecesi (`drawer.rs`), hızlı ayarlar gölgeliği (`shade.rs`), tıklama-geçirgen gece ışığı katmanı (`main.rs`), `wlr-foreign-toplevel` son uygulamalar seçicisi (`recents.rs`) ve PAM destekli kilit ekranı (`lock.rs`). Canlı S7 üzerindeki derlenmiş `aarch64` ikili boyutu (`23 Aralık` derlemesi): `857.040 B` (`~837 KiB`).
- **`scripts/pardus-splash.py`** *(**GTK3**: PyGObject `Gtk 3.0` + `GtkLayerShell 0.1` ve Cairo `/dev/fb0` `mmap`)*: İki kipli açılış/kapanış ekranı.
- **`crates/pardus-pure-settings`, `pardus-pure-files`, `crates/pardus-pure-calc`** *(**GTK4**: `gtk4 = "0.7"`, `v4_8`)*: Dokunmatik odaklı yerel eşlikçi uygulamalar (canlı S7 boyutları: sırasıyla `529.336 B`, `398.264 B`, `398.264 B`).

---

## Alt Sistem Durum Özeti

Detaylı kanıtlar için [docs/DURUM.md](docs/DURUM.md), cihaz matrisi için [docs/DEVICE_SUPPORT.md](docs/DEVICE_SUPPORT.md) ve güvenlik sınırları için [docs/SECURITY.md](docs/SECURITY.md) belgelerine bakın.

| Bileşen / Yetenek | Sınıflandırma | Doğrulanmış Durum ve Sınırlar |
|---|---|---|
| **Çekirdek & Rootfs (`herolte`)** | Uygulandı ve Test Edildi | Pardus 23 (`yirmiuc`, `arm64`) microSD `/dev/mmcblk0p3`, Linux `3.18.140` (Halium 11), `mount-android.sh` + `lxc@android` |
| **Ekran & GPU (`Mali-T880` / `phoc`)** | Uygulandı ve Test Edildi | `phoc 0.28.0` + `libhybris` `hwcomposer`, `1440x2560` (`scale = 3`), `wlr-randr` 90° döndürme; gama denetimi desteklenmediği için gece ışığı katman bindirmesi kullanır |
| **Dokunmatik & Türkçe Q/F Klavye** | Uygulandı ve Test Edildi | `sec_touchscreen` (`/dev/input/event1`), `squeekboard 1.21.0` özel `tr` ve `tr+f` YAML düzenleri |
| **Wi-Fi & USB RNDIS** | Uygulandı ve Test Edildi | `wlan0` (`NetworkManager`), `rndis0` (`10.15.19.82/24`, 13s `usb_notify` gecikme korumalı `/usr/bin/usb-tethering`) |
| **Rust Çekirdek + PAM Kilit Mantığı** | Uygulandı ve Test Edildi | Çalışma alanında 28 Rust testi (`lock_security` 8, `auth` birim 4 dahil) geçer; canlı S7 ikilisi M2 öncesi (`23 Aralık`) olduğu için cihaz üstü yeniden kurulum bekler |
| **Kilit Ekranı Yalıtımı (`phoc 0.28.0`)** | Kısmen Test Edildi | `Layer::Overlay` + `KeyboardMode::Exclusive` + gerçek PAM doğrulaması uygulanmıştır; ancak `phoc 0.28.0` / `libwlroots7d 0.12.0` **`ext-session-lock-v1` desteklemediğinden** kompozitör düzeyinde süreç-çöküş yalıtımı yoktur |
| **Ses (`CS47L91` / `PulseAudio 14.2`)** | Kısmen Test Edildi | `pulseaudio-modules-droid-jb2q` (`+0x0d0` HIDL ofseti), hoparlör->mikrofon 880 Hz akustik geri-döngü doğrulandı (`2026-12-22`); 3.5 mm kulaklık (`event7`) ve ahize dinleme test edilmedi |
| **Bluetooth (`BCM4359` / `hci0`)** | Kısmen Test Edildi *(Depoda Düzeltildi / Fiziksel Doğrulama Bekliyor)* | `/dev/ttySAC1` @ 3 Mbps `herolte-bt-attach` + tarama doğrulandı (`2026-12-22`); `n=10` açılış serisinin `9/10` denemesinde `herolte-bluetooth=activating` gözlendi. Kök neden (`CRTSCTS` / `uport->hw_stopped` kilidi + `os.close()` askısı) `SPRINT_REPORTS/BLUETOOTH_ROOT_CAUSE.md` içinde belgelendi ve `herolte-bt-attach.py` + `herolte-bluetooth.service` ile **depoda düzeltildi** (`10/10` taklit birim testi geçti); **canlı S7 kurulumu ve soğuk açılış doğrulaması bekliyor**, A2DP/HFP eşleştirme test edilmedi |
| **Modem / RIL (`ofono 1.24`)** | Kısmen Test Edildi | Binder `/ril_0` (`Powered: true`, `G930FXXS8ETCA`) doğrulandı (`2026-12-22`); fiziksel SIM olmadığı için arama/SMS/mobil veri test edilmedi |
| **Sensörler & Güç/Uyku** | Kısmen Test Edildi | `K6DS3TR` ivmeölçer, `TMD4904` ışık/yakınlık, DPMS `--off/--on` doğrulandı (`2026-12-22`); pusula, fiziksel eğim/tuş basımı ve `mem` derin uyku test edilmedi |
| **Açılış/Kapanış Splash & Açılış Süresi** | Kısmen Test Edildi | `pardus-splash` korumalı `fb0` (`0.35s`) ve Wayland doğrulandı; `n = 10` onaylı yeniden başlatma serisi (`boot_trials.csv`, `COMPLETE (n=10)`, `failed_units=0`) iki-modlu davranış gösterdi (`14.762s` vs `27.36–28.13s`, toplam ortalama `26.288s`, medyan `27.474s`, ss `4.056s`) |
| **QEMU ARM64 Virt (`qemu/arm64-virt`)** | Deneysel / Yalnızca Sanal | Profil şeması, `DRY_RUN=1`, `VERIFY_PLATFORM_FULL_OK=1` (`44/44` core testi) ve Debian 13 (`Linux 6.12.117+deb13-arm64`) canlı `phoc 0.46.0` oturumu doğrulandı (`qemu-home-s10.png`, `qemu-settings-s10.png`); fiziksel donanım yokluğu pasif olarak gösterilir, ikinci fiziksel cihaz kanıtı değildir |
| **Kamera (`fimc-is2`)** | Engellenmiş | `99-exynos8890-fimc-lock.rules` ile `video*`/`v4l-subdev*` düğümleri `0600 root:root` olarak kilitlidir (`VIDIOC_ENUMINPUT` sonsuz döngüsünü önleme amaçlı geçici çözüm) |
| **Parmak İzi / NFC / GPS / Bildirim LED** | Planlanan / Test Edilmedi | Doğrulanmadı (`untested`) |

---

## Ölçüm ve Güvenlik Notları (Özet)

- **Canlı S7 Açılış Süresi Denemeleri (`results/boot_trials.csv`, `COMPLETE (n = 10)` onaylı yeniden başlatma):**
  - `kernel_s` ort. `2,744s` (`2,695–2,812s`), `userspace_s` ort. `23,544s`, `graphical_target_s` ort. `23,182s`, `total_s` ort. `26,288s` (medyan `27,474s`, ss `4,056s`, min `14,762s`, maks `28,125s`), `failed_units = 0` (`9/10` denemede `herolte-bluetooth=activating` ile `27,36–28,13s`, `1/10` denemede `14,762s` — iki-modlu dağılım).
- **Canlı S7 Kabuk Kaynak Telemetrisi (`results/shell_resource_trials.csv`, `COMPLETE (n = 15)` `idle` penceresi, `10s` örnekleme):**
  - Linux `3.18.140` `smaps_rollup` içermediğinden `PSS` `/proc/<PID>/smaps` toplamı ile ölçüldü:
  - `VmRSS` ort. `115.738,7 kB` (medyan `111.656,0 kB`, ss `15.670,2 kB`, `111.500–172.380 kB`), `PSS` ort. `88.142,4 kB` (medyan `86.561,0 kB`, ss `8.214,3 kB`, `80.197–117.241 kB`), `CPU` ort. `%1,40` (medyan `%0,80`, ss `%2,21`, `%0,20–%9,19`), `SoC` ort. `43,3 °C` (`39,0–48,0 °C`, `therm_zone0..4`).
  - `interaction` durumu telemetrisi **koşulmadı / kullanıcı tercihiyle atlandı** (`n = 0`).
- **SSH Yapılandırma Farkı:** `scripts/build-pardus-mobile-rootfs.sh` derleme zamanında `/etc/ssh/sshd_config.d/99-pardus-mobile.conf` içine `PermitRootLogin prohibit-password` ve `PasswordAuthentication no` yazar (`passwd -l root`, `chage -d 0 pardus`). Ancak canlı S7 üzerindeki mevcut (`f14d32c` öncesi) kurulumda ve yerel WSL2 sysroot'unda `sshd -T` hâlâ `permitrootlogin yes` ve `passwordauthentication yes` bildirmektedir; uzaktan erişimi kesme riskine karşı canlı cihaz SSH ayarı körü körüne değiştirilmemiştir.

---

## Hızlı Doğrulama ve Derleme Komutları

```bash
# 1. Rust biçim, lint ve tüm çalışma alanı testleri (28 test)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. Betik sözdizimi, Bluetooth birim testleri ve profil doğrulaması
shellcheck -S warning scripts/build-pardus-mobile-rootfs.sh scripts/build-rust-arm64.sh
bash -n scripts/build-pardus-mobile-rootfs.sh scripts/build-rust-arm64.sh
find scripts devices -name '*.py' -print0 | xargs -0 python3 -B -m py_compile
python3 -B -m unittest discover -s devices/samsung/herolte/services -v
python3 devices/common/scripts/validate-device-profile.py --all
DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh
DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh

# 3. Samsung Galaxy S7 (aarch64, Pardus 23 sysroot) çapraz derleme
bash scripts/build-rust-arm64.sh
```

---

## Belgeler Dizini

- [docs/DURUM.md](docs/DURUM.md) — Tarihsel (`2026-12-22`) ve güncel (`2026-12-25`) kanıtlanmış donanım/yazılım durum raporu
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Halium 11, `phoc`, GTK3/GTK4 ayrımı ve modüler profil mimarisi
- [docs/DEVICE_SUPPORT.md](docs/DEVICE_SUPPORT.md) — `samsung/herolte` (fiziksel prototip) ve `qemu/arm64-virt` (deneysel sanal) destek kapsamı
- [docs/SECURITY.md](docs/SECURITY.md) — PAM kilit ekranı, `ext-session-lock-v1` sınırı, SSH derleme/çalışma zamanı farkı ve Halium riskleri
- [docs/TESTING.md](docs/TESTING.md) — Otomatik, sanal, fiziksel, manuel ve test edilmemiş doğrulama matrisi
- [docs/BUILDING.md](docs/BUILDING.md) — Çapraz derleme, profil doğrulama ve rootfs oluşturma kılavuzu
- [docs/KURTARMA.md](docs/KURTARMA.md) — Bölüm koruma, `/dev/sda5` yedekleme ve kurtarma prosedürü

> **Not:** Bu proje bağımsız bir açık kaynak araştırma ve geliştirme çalışmasıdır; TÜBİTAK ULAKBİM'in resmî ürünü değildir.
