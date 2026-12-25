# Pardus Mobile (`herolte`) Sistem Mimarisi (`docs/ARCHITECTURE.md`)

Bu belge; donanım uyarlama katmanından (Halium 11 / Linux `3.18.140`) Wayland kompozitörüne (`phoc 0.28.0`), **GTK3** tabanlı `pardus-pure-shell` ve `pardus-splash.py` bileşenlerinden **GTK4** eşlikçi uygulamalara ve modüler `devices/` profil sistemine kadar tüm katmanları gerçek depo kodu ve doğrulanmış sistem çıktıları temelinde açıklar.

---

## 1. Katmanlı Sistem Mimarisi

```text
+-----------------------------------------------------------------------+
| Kullanıcı Alanı Uygulamaları (GTK4: gtk4 = "0.7", v4_8)               |
|   pardus-pure-settings | pardus-pure-files | pardus-pure-calc         |
+-----------------------------------------------------------------------+
| Mobil Kabuk ve Açılış Ekranı (GTK3 + Layer-Shell)                     |
|   pardus-pure-shell (gtk 0.18 + gtk-layer-shell 0.8)                  |
|   scripts/pardus-splash.py (PyGObject Gtk 3.0 + GtkLayerShell 0.1)    |
+-----------------------------------------------------------------------+
| Paylaşımlı Rust Çekirdeği (crates/pardus-pure-core)                    |
|   auth (dlopen libpam.so.0) | toplevel (wlr-foreign-toplevel) |       |
|   system (sysfs/nmcli/bluetoothctl/OSK0) | theme (GTK3+GTK4 CSS)      |
+-----------------------------------------------------------------------+
| Wayland Kompozitör & Giriş                                            |
|   phoc 0.28.0 / libwlroots7d 0.12.0 (hwcomposer, libinput)            |
|   squeekboard 1.21.0 (Türkçe Q/F: tr, tr+f)                           |
+-----------------------------------------------------------------------+
| Donanım Köprüsü (Pardus 23 yirmiuc arm64 + Halium 11 + LXC Android)   |
|   lxc@android (/var/lib/lxc/android) | mount-android.sh               |
|   android-service@hwcomposer (vendor.hwcomposer-2-1)                  |
|   pulseaudio 14.2 (jb2q +0x0d0) | herolte-bt-attach | ofono 1.24      |
+-----------------------------------------------------------------------+
| Çekirdek & Depolama (Samsung Galaxy S7 / Exynos 8890)                 |
|   Linux 3.18.140 (Halium 11) @ /dev/sda5 (ortak BOOT)                 |
|   Pardus Rootfs @ /dev/mmcblk0p3 (microSD, /var/lib/pardus-userdata)  |
+-----------------------------------------------------------------------+
```

---

## 2. Cargo Çalışma Alanı ve GTK3 / GTK4 Ayrımı

Depo kökündeki `Cargo.toml` (`edition = "2021"`, `resolver = "2"`, `version = "0.2.0"`) beş crate içerir. **GTK3 ve GTK4 tek bir süreçte karıştırılmaz**; ikili ve betikler arasında açık bir araç takımı sınırı vardır:

| Bileşen | Yol | Araç Takımı / Bağımlılıklar | Rol |
|---|---|---|---|
| `pardus-pure-core` | `crates/pardus-pure-core` | Araç takımı bağımsız (`chrono 0.4`, `libc 0.2`, `wayland-client 0.31`, `wayland-protocols-wlr 0.2`) | Paylaşımlı çekirdek: `apps`, `auth`, `icons`, `system`, `theme` (`SHELL_CSS` + `APP_GTK4_CSS`), `toplevel` |
| `pardus-pure-shell` | `crates/pardus-pure-shell` | **GTK3** (`gtk = "0.18"`, `gtk-layer-shell = "0.8"` `v0_6`) | Modüler mobil kabuk: `main.rs`, `home.rs`, `drawer.rs`, `shade.rs`, `recents.rs`, `lock.rs`, `nav.rs` |
| `pardus-splash.py` | `scripts/pardus-splash.py` | **GTK3** (`Gtk 3.0`, `Gdk 3.0`, `GtkLayerShell 0.1`) + Cairo `/dev/fb0` `mmap` | Erken framebuffer ve Wayland açılış/kapanış ekranı |
| `pardus-pure-settings` | `crates/pardus-pure-settings` | **GTK4** (`gtk4 = "0.7"`, `v4_8`) | Dokunmatik ayarlar (`Ağ`, `Ekran`, `Ses`, `Sistem`) |
| `pardus-pure-files` | `crates/pardus-pure-files` | **GTK4** (`gtk4 = "0.7"`, `v4_8`) | Dokunmatik dosya yöneticisi |
| `pardus-pure-calc` | `crates/pardus-pure-calc` | **GTK4** (`gtk4 = "0.7"`, `v4_8`) | Dokunmatik hesap makinesi |

### Neden `pardus-pure-shell` GTK3 Kullanır?
`gtk-layer-shell` (`libgtk-layer-shell0` / `0.8` Rust bağlaması) ve hedef Pardus 23 / Droidian `bookworm` sistem kökündeki `libgtk-layer-shell.so.0` (`LD_PRELOAD`) GTK3 pencere yüzeylerini doğrudan `zwlr_layer_shell_v1` yüzeylerine bağlar. Eşlikçi uygulamalar (`settings`, `files`, `calc`) ise standart `xdg_toplevel` pencereleri olarak açıldıkları için GTK4 (`gtk4 = "0.7"`) ile derlenir.

---

## 3. Oturum Başlatma ve Wayland Kompozitörü (`phoc 0.28.0`)

1. **`pardus-mobile.service`**: `User=pardus` (`UID 1000`), `PAMName=login`, `TTYPath=/dev/tty7`, `WLR_BACKENDS=hwcomposer,libinput`, `EGL_PLATFORM=hwcomposer`, `WLR_HWC_SKIP_VERSION_CHECK=1` ortamıyla `/usr/bin/pardus-mobile-session` başlatır. `android-service@hwcomposer.service` gerektirir ve `graphical.target` öncesinde çalışır.
2. **`/usr/bin/pardus-mobile-session`**: `phoc -X -C /etc/phosh/phoc.ini` komutunu `LD_PRELOAD=/usr/lib/aarch64-linux-gnu/libgtk-layer-shell.so.0 dbus-run-session -- /usr/local/bin/pardus-mobile-launch` ile çalıştırır.
3. **`/usr/local/bin/pardus-mobile-launch`**: Önce arka planda Wayland geçiş splash'ini başlatır (`pardus-splash --mode wayland --duration 1.3`), ardından `/usr/bin/pardus-pure-shell` (yoksa `/usr/bin/pardus-mobile-shell` bağlantısı) sürecini `exec` ile devralır.
4. **Çıkış Ölçeklemesi (`/etc/phosh/phoc.ini`)**: `HWCOMPOSER-1` ve `HWCOMPOSER-2` için `scale = 3` (`1440x2560` fiziksel -> `480x853` mantıksal alan).

### Kompozitör Protokol Gerçekliği ve Çalışma Biçimleri
Yerel ARM64 sysroot içindeki `phoc 0.28.0` ve `libwlroots7d 0.12.0` üzerinde yapılan ikili inceleme (`strings`):
- **Desteklenen protokoller:** `zwlr_layer_shell_v1`, `zwlr_foreign_toplevel_manager_v1`.
- **Eksik protokoller:** **`ext-session-lock-v1` ve `wlr-session-lock-v1` YOKTUR** (bu protokoller `wlroots >= 0.16` ile gelmiştir).
- **`set_minimized()` Geçici Çözümü:** `phoc 0.28.0`, `zwlr_foreign_toplevel_handle_v1::set_minimized()` isteğini yoksaydığı için `pardus-pure-shell`:
  - Ana tuşuna basıldığında (`on_home`) `home_win`'i `Layer::Top` katmanına yükseltir.
  - Bir uygulama başlatıldığında veya `recents`/`shade` üzerinden seçildiğinde `home_win`'i tekrar `Layer::Bottom` katmanına indirir (`gate2_regressions.rs` sözleşmesiyle korunur).
- **Gece Işığı Geçici Çözümü:** `hwcomposer` arka ucu `zwlr_gamma_control_manager_v1` isteğini reddettiği için `main.rs::build_night_overlay()`, `Layer::Overlay` + boş `cairo::Region` maskeli tıklama-geçirgen bir katman kullanır.

---

## 4. `pardus-pure-shell` Pencere Katmanları ve Kilit Ekranı Akışı

- **`top_win`** (`home.rs`): `Layer::Overlay`, üst kenar sabit (`30px` yükseklik), durum saati, Wi-Fi SSID ve pil yüzdesini gösterir; aşağı kaydırma (`GestureDrag`) bildirim gölgeliğini açar.
- **`home_win`** (`home.rs`): `Layer::Bottom` (Ana tuşta `Layer::Top`), saat, tarih, 4x3 uygulama ızgarası (`GRID_APPS`), arama kapsülü ve 4 simgeli alt rıhtım (`DOCK_APPS`).
- **`drawer.rs`**: 20 uygulamanın tamamında (`ALL_APPS`) Türkçe küçük-harf eşlemeli (`tr_lower`: `İ -> i`, `I -> ı`) canlı arama.
- **`shade.rs`**: Hızlı ayarlar (Wi-Fi, Bluetooth, Gece Işığı, Ekran Döndürme, Ekran Görüntüsü, Ayarlar, Kilitle) ve `brightnessctl` parlaklık kaydırıcısı.
- **`recents.rs`**: `ToplevelController` üzerinden canlı açık pencereleri listeler; odaklama (`Activate`) veya kapatma (`Close`/`CloseAll`) komutları gönderir.
- **`nav.rs`**: Alt kenarda `48px` yüksekliğinde hareket çubuğu (dokunma/yukarı kaydırma -> Ana Ekran; `320ms` basılı tutma -> Son Uygulamalar; OSK düğmesi -> `sm.puri.OSK0`).
- **`lock.rs` + `pardus-pure-core::auth`**: `Layer::Overlay` + `KeyboardMode::Exclusive` + `gtk::Stack` (`"clock"` ve `"auth"` sayfaları) ile Linux-PAM doğrulaması (detaylar [SECURITY.md](SECURITY.md) içinde).

---

## 5. Halium 11 & Linux `3.18.140` Alt Sistem Mimarisi (`herolte`)

- **`/usr/sbin/mount-android.sh` + `/var/lib/lxc/android/*`**:
  - Linux `3.18` `overlayfs` üzerinde `EINVAL` ürettiği için `/opt/halium-overlay` dosyalarını `tmpfs` + `mount -o bind` yöntemleriyle `/android` altına birleştirir.
  - `/dev/mmcblk0p3` üzerinde `/var/lib/pardus-userdata/` kullanarak Ubuntu Touch (`/dev/sda18`) `USERDATA` bölümünü tamamen izole bırakır (`fstab.samsungexynos8890` içindeki `USERDATA` satırları atlanır).
  - Çakışan Android RC dosyalarını (`usb.rc`, `wifi`, `bluetooth@1.0`, `livedisplay`) `/dev/null` ile maskeler.
  - İkincil pil sysfs düğümlerini (`max77854-fuelgauge`, `p9220-charger`) `ro` `tmpfs` ile gizler.
- **Bluetooth (`herolte-bt-attach`)**: Çekirdekte `CONFIG_BACKPORT_BT_HCIVHCI` bulunmadığı için `bluebinder` yerine `/dev/ttySAC1` üzerinde `115200 + CRTSCTS` -> `bcm4359C0_semco.hcd` -> `3.000.000 baud` `N_HCI` H4 bağlantısı kurar.
- **Ses (`PulseAudio 14.2`)**: `herolte` `audio.hidl_compat.default.so` `+0x0d0` ofsetiyle uyumlu `pulseaudio-modules-droid-jb2q` + `pulseaudio-modules-droid-hidl` kullanır (`pulseaudio 16.1` / `droid-modern` ile pinleme çatışması `99-pardus-halium.pref` ile önlenir).
- **Modem (`oFono 1.24`)**: `ofono-ril-binder-plugin` üzerinden Android `IRadio/slot1` (`rild`) ile konuşur.
- **Sensörler (`sensorfwd` -> `iio-sensor-proxy`)**: `20-wait-sensorfwd-hybris.conf` açılış yarışını önler.

---

## 6. Modüler Cihaz Profili Mimarisi (`devices/`)

`devices/` ağacı donanım tanımlarını betik mantığından ayırır:
- `devices/common/schemas/device-profile.schema.json`: `schema_version: "1.0"` sözleşmesi.
- `devices/common/scripts/validate-device-profile.py`: Yalnızca Python stdlib + `PyYAML` ile tüm zorunlu alanları, türleri, destek katmanlarını (`physical-prototype` | `virtual-experimental`), SSH sıkılaştırma varsayılanlarını (`prohibit-password` | `no`) ve özellik durumlarını doğrular.
- `devices/common/scripts/render-build-manifest.py`: Kimlik bilgisi içermeyen `/etc/pardus-mobile/build-manifest.json` üretir.
- `devices/samsung/herolte/`: `device.yaml`, `kernel/`, `firmware/`, `services/`.
- `devices/qemu/arm64-virt/`: `device.yaml`, `README.md` (yalnızca şema ve `DRY_RUN=1` referans profili).

---

## 7. Alt Sistem Sınıflandırma Matrisi

| Alt Sistem | Sınıf | Kanıt Özeti |
|---|---|---|
| `pardus-pure-core` (`auth`, `apps`, `icons`, `system`, `theme`, `toplevel`) | Uygulandı ve Test Edildi | 19 `core` + entegrasyon testi geçer (`auth`, `lock_security`, `gate2_regressions`, `redesign_acceptance`) |
| `pardus-pure-calc`, `files`, `settings` (GTK4) | Uygulandı ve Test Edildi | Derleme, lint ve canlı cihaz ekran görüntüleri |
| `pardus-pure-shell` (GTK3 + PAM kilit kodu) | Uygulandı ve Test Edildi (Çalışma Alanı) / Kısmen Test Edildi (Canlı S7) | Çalışma alanı testleri tam; canlı S7 ikilisi M2 öncesi (`23 Aralık`) derleme |
| Wayland Kompozitör Kilit Yalıtımı (`phoc 0.28.0`) | Kısmen Test Edildi | `Layer::Overlay` + `KeyboardMode::Exclusive` aktif; `ext-session-lock-v1` yok |
| Ses, Bluetooth, Modem/RIL, Sensörler, Uyku/DPMS, Splash | Kısmen Test Edildi | Tarihsel alt küme doğrulandı; `n=10` `ssh-reboot` serisi (`boot_trials.csv`) tamamlandı, ancak kulaklık, BT A2DP, fiziksel SIM, ekran başı görsel cold-boot/`poweroff` ve `mem` uyku/uyanma doğrulanmadı |
| `qemu/arm64-virt` Profili | Deneysel / Yalnızca Sanal | Şema ve `DRY_RUN=1` geçer; tam rootfs ve canlı QEMU açılışı yok |
| Kamera (`fimc-is2`) | Engellenmiş | `99-exynos8890-fimc-lock.rules` ile `0600` kilitli |
| Parmak İzi, NFC, GPS, Bildirim LED | Planlanan / Test Edilmedi | Entegrasyon ve canlı doğrulama yapılmadı |
