# Pardus Mobile (`herolte` / SM-G930F) — Doğrulanmış Durum Raporu

> **Kural:** Bu belgede yalnızca doğrudan cihaz çıktısı, ekran görüntüsü veya depo dosyası ile doğrulanmış maddeler `Çalışıyor` / `Kısmen` / `Bozuk` olarak işaretlenir. Henüz test edilmeyen veya cihaz kapalı olduğu için yeniden doğrulanamayan maddeler `Test edilmedi` olarak bırakılmıştır.

## 1. Sistem & Çekirdek Özeti
| Bileşen | Durum | Kanıt / Not |
|---|---|---|
| Çekirdek (`3.18.140-g71309f857e27-dirty`, `arm64`) | Çalışıyor | `Hakkında` ekran görüntüsü (`pardus-about`), canlı `ssh` oturumu |
| Kök Dosya Sistemi (Pardus 23 `yirmiuc`, microSD `/dev/mmcblk0p3`) | Çalışıyor | `pardus-mycomputer` ve canlı `ssh` oturumu |
| Halium 11 / `android-service@hwcomposer.service` | Çalışıyor | `systemctl is-active` + Wayland (`phoc`) ekran çıktısı |
| `pardus-mobile.service` (`phoc` + `/usr/bin/pardus-mobile-shell`) | Çalışıyor | `systemctl is-active`, `journalctl -u pardus-mobile`, `grim` ekran görüntüsü |
| Cihaz canlı erişim (`10.15.19.82` / `rndis0`) | Çalışıyor | Canlı `ssh root@10.15.19.82` oturumu aktif; `systemctl --failed` = `0` |

## 2. Donanım & Çekirdek Modülleri
| Özellik | Durum | Kanıt / Not |
|---|---|---|
| Ekran / GPU (`ARM Mali-T880`, `libhybris` + `phoc`) | Çalışıyor | `pardus-about` çıktısı + tam ekran Wayland shell (`phoc 0.28.0`) |
| Dokunmatik Ekran (`sec_touchscreen`, `/dev/input/event1`) | Çalışıyor | `evtest`/`libinput`: 10-parmak `ABS_MT_SLOT` (`0..9`), `ABS_MT_POSITION_X/Y` (`0..4095`), tüm buton ve 17 uygulama gerçek dokunuşla doğrulandı |
| Fiziksel Tuşlar (`gpio_keys`, `sec_touchkey`) | Kısmen | `event8` (`KEY_VOLUMEDOWN`, `KEY_VOLUMEUP`, `KEY_POWER`, `KEY_HOMEPAGE`) ve `event0` (`KEY_BACK`, `254`) + `10-mobile.conf` (`HandlePowerKey=ignore`, `HandlePowerKeyLongPress=poweroff`) doğrulandı; fiziksel basma testi kullanıcı varlığı bekliyor |
| Parlaklık, Gece Işığı & Ekran Döndürme | Çalışıyor | `brightnessctl` (`/sys/class/backlight/panel` `0–365`); `hwcomposer` gama kontrolünü reddettiği (`gamma control failed`) için Wayland tıklama-geçirgen sıcak filtre (`GtkLayerShell`) + `wlr-randr` `HWCOMPOSER-2` `90°` döndürme ve adaptif yatay arayüz doğrulandı |
| Türkçe Q & Türkçe F Sanal Klavye (`squeekboard`) | Çalışıyor | `squeekboard 1.21.0` içine `tr.yaml`, `tr+f.yaml`, `tr_wide.yaml`, `tr+f_wide.yaml` eklendi; `gsettings` `[('xkb', 'tr'), ('xkb', 'tr+f')]` geçişi ve `grim` ekran görüntüleri doğrulandı |
| Wi-Fi (`wlan0`, `wpasupplicant`) | Çalışıyor | `Yusufpc` ağına bağlı (`192.168.1.18`), üst çubukta `Gio.DBusProxy` üzerinden doğrulandı |
| USB RNDIS (`rndis0`, `10.15.19.82`) | Çalışıyor | Parolasız SSH üzerinden doğrulandı |
| Pil Yüzdesi Okuma | Çalışıyor | `/sys/class/power_supply/battery/capacity` (`100%` üst çubukta) |
| Isıl Yönetim & CPU Frekans Ölçekleme | Kısmen | `99-exynos8890-fimc-lock.rules` ile kamera düğümleri `0600` (geçici udev workaround); boşta SoC `40–41°C`, pil `31.6°C`, `cpu0..5` `interactive`; kabuk `nmcli` döngüsü D-Bus'a taşınıp boşta CPU `%3.2 -> %0.0` indirildi |
| Ses (Hoparlör, Ahize, Mikrofon, Kulaklık, BT Ses) | Kısmen | `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` + `pulseaudio-modules-droid-hidl` + `pulseaudio-module-bluetooth` ile `droid_card.primary` (`sink.primary-out`, `source.droid`) etkin; `output-speaker`/`output-earpiece` ve `input-builtin_mic`/`input-back_mic` geçişi ile `880 Hz` akustik hoparlör->mikrofon geri-döngüsü (`peak=16080`, `rms=5816.7`) doğrulandı; 3.5mm kulaklık (`event7`) ve insan kulağıyla ahize dinleme kullanıcı varlığı bekliyor |
| Bluetooth (`bcm4359`, `hci0`) | Kısmen | Çekirdekte `CONFIG_BACKPORT_BT_HCIVHCI` olmadığı için `bluebinder` yerine `/usr/local/bin/herolte-bt-attach` + `herolte-bluetooth.service` (`/dev/ttySAC1`, `3000000 baud`, `bcm4359C0_semco.hcd`, `N_HCI` H4) ile `hci0` (`90:97:F3:1E:1C:D5`) ve `bluetoothd 5.66` çalıştırıldı; canlı tarama yakındaki cihazları buldu (`Grundig QLED Google TV`, `66-DE-47-31-67-D6`); eşleştirme hedef cihaz bekliyor |
| Modem / SIM / Arama / SMS / Mobil Veri | Kısmen | Android LXC içinde `cbd` + `rild` (`libsec-ril.so`, `IRadio@1.4/slot1`) + `ofono 1.24` (`ofono-ril-binder-plugin`) bağlantısı doğrulandı (`Revision: G930FXXS8ETCA`, `Powered: true`, `SimManager Present: false` — fiziksel SIM yok); arama/SMS/mobil veri için fiziksel SIM ve `gnome-calls`/`chatty` için `ModemManager`/`ofono` köprüsü gerekiyor |
| Kamera (Ön/Arka, Flaş) | Test edilmedi | `fimc-is2` udev kısıtlaması nedeniyle kamera erişimi devre dışı |
| Sensörler (İvmeölçer, Yönelim, Işık, Yakınlık, Pusula) | Kısmen | `iio-sensor-proxy` açılış yarışı `20-wait-sensorfwd-hybris.conf` ile giderildi; `K6DS3TR` ivmeölçer (`-9, 9, 1002`), `TMD4904` ışık & yakınlık ve yönelim doğrulandı; pusula (`magcoordinatealignfilter` eksik) ve fiziksel eğim testi kullanıcı varlığı bekliyor |
| Parmak İzi / NFC / GPS / Bildirim LED | Test edilmedi | Henüz doğrulanmadı |
| Uyku / Derin Uyku (`suspend/resume`) & DPMS | Kısmen | `freeze mem`, `rtc0/wakealarm`, `upower`, `power-profiles-daemon` ve `wlr-randr --off/--on` DPMS doğrulandı (`--on` ölçeği `1.0`'a sıfırladığı için `--scale 3` gerekti); `mem` uyku USB RNDIS'i düşürebileceğinden fiziksel güç tuşuyla uyandırma kullanıcı onayı bekliyor |

## 3. Arayüz & Uygulamalar (`Pardus Mobile Shell`)
| Bileşen | Durum | Kanıt / Not |
|---|---|---|
| Üst Çubuk & Hızlı Ayarlar (Parlaklık, Gece Işığı, Döndür, Ekran G., Kilitle) | Çalışıyor | Gerçek dokunuş + `tr.org.pardus.MobileShell` D-Bus + `grim` ekran görüntüleri (`pardus_night_light_live.png`, `pardus_landscape_live.png`) |
| Kilit Ekranı & `Kilidi Aç` | Çalışıyor | `lock_only.png` -> `unlock_only.png` |
| Alt Gezinme Çubuğu (`◀`, `●`, `▢`, `⌨`) | Çalışıyor | `s04_osk.png`, `recents_b1.png` |
| Açık Uygulamalar (`Aç`, `✕`, `Tümünü Kapat`) | Çalışıyor | `recents_after_x.png`, `cleared_b1.png`, test sonunda `0` artık süreç |
| 17 Uygulama (Grid + Dock) | Çalışıyor | `Hesap`, `Saatler`, `Hakkında`, `Dosyalar`, `Konsol`, `Ayarlar`, `Tarayıcı`, `Mağaza`, `Takvim`, `Kişiler`, `Hava`, `Galeri`, `Güncelle`, `Sistem`, `Gece Işığı`, `Telefon`, `Mesajlar` açılıp kapandı |
| Açılış / Kapanış Animasyonu (`fb0` + Wayland AyYıldız) | Kısmen | `plymouth` 3.18.140'ta uyumsuz/panik tetikledi (kaldırıldı); yerine `pardus-splash` (`fb0` mmap + Wayland `GtkLayerShell`) canlı doğrulandı; gerçek soğuk açılış ve kapanış yürütmesi kullanıcı reboot onayı bekliyor |

## 4. Aşama 1 — Açılış, Kapanış ve Performans Temeli (2026-12-22)

### 4.1 Açılış Süresi İyileştirmesi (`bluebinder.service` Döngüsü)
- **Tespit (Başlangıç):** `systemd-analyze` çıktısında kullanıcı alanı `2min 5.573s`, `graphical.target` ise `1min 5.332s` sürüyordu (`Startup finished in 2.904s (kernel) + 2min 5.573s (userspace) = 2min 8.477s`). `systemctl list-jobs` içinde `bluebinder.service` (`WantedBy=graphical.target`, `TimeoutStartSec=60`, `Restart=always`) her 60 saniyede bir zaman aşımına düşüyordu; çünkü `/usr/sbin/mount-android.sh` `/android/vendor/etc/init/android.hardware.bluetooth@1.0-service.rc` dosyasını `/dev/null` ile maskeliyordu.
- **Kök Neden Çözümü:** `/etc/systemd/system/bluebinder.service.d/10-herolte-boot.conf` eklendi (`After=android-mount.service lxc@android.service`, `ConditionFileNotEmpty=/android/vendor/etc/init/android.hardware.bluetooth@1.0-service.rc`, `TimeoutStartSec=10`, `Restart=on-failure`). Böylece BT HAL maskeliyken `bluebinder` 0 ms'de temizce atlanıyor, ancak Aşama 5'te `.rc` maskesi kaldırıldığında yeniden kullanılabiliyor.
- **Ek İzin Düzeltmesi:** `systemd-analyze verify` uyarı veren dünya-yazılabilir birim izinleri (`/etc/systemd/system/herolte-mask-fuelgauge.service`, `android-mount.service`) `0644` olarak düzeltildi (`usb-tethering.service` içindeki 13s `usb_notify` korumasına dokunulmadı).
- **Sonuç (Canlı Doğrulama):**
  - `systemctl --failed`: `0 loaded units listed.`
  - `systemctl list-jobs`: `No jobs running.`
  - `systemd-analyze verify`: hatasız / uyarısız.
  - Plymouth panik reseti sonrası ölçülen `systemd-analyze`: `Startup finished in 5.469s (kernel) + 15.714s (userspace) = 21.184s`, `graphical.target reached after 14.258s in userspace.` (`1min 5.3s -> 14.26s`, **%78 hızlanma**).

### 4.2 Boşta CPU Yükü Analizi (`phoc` + `hwcomposer`)
- `top -H` ve `/proc/interrupts` incelemesinde boşta `phoc` (~%41–44 CPU, `mali-cm+` ~%16) ve `android.hardware.graphics.composer@2.1-service` (~%22–24 CPU) süreçlerinin `13960000.decon_f` ve `14ac0000.mali` üzerinde saniyede ~60 kesme ile çalıştığı görüldü.
- `/lib/aarch64-linux-gnu/libwlroots.so.7d` içindeki `backend/hwcomposer/output.c` (`vsync_timer` / `WLR_HWC_IDLE_TIME`) incelendi; `WLR_HWC_IDLE_TIME=2` denemesinde 60 Hz döngü durmadı (test drop-in'i kaldırıldı). Ayrıca `shell/pardus-mobile-shell.py` içindeki `GLib.timeout_add_seconds(2, self.update_status)` döngüsünün her 2 saniyede `nmcli` çağırarak ~%2.4 CPU tükettiği belirlendi (Aşama 2 kapsamında ele alınacak).

### 4.3 Plymouth Canlı Testi ve `fb0` / Wayland AyYıldız Açılış Ekranı
- **Plymouth Testi (`22.02.122-3`):**
  - Varsayılan (`DeviceTimeout=8`) çalıştırmada `/dev/dri` bulunmadığı ve `/dev/fb0` sürücüsü `visual=0` (`FB_VISUAL_MONO01`) bildirdiği için `plymouthd` hata günlüğünde `no displays available to show splash on, waiting...` ile ekran açamadı.
  - `DeviceTimeout=1` ile `frame-buffer.so` eklentisi `/dev/fb0` üzerinde zorlandığında ise `hwcomposer` sonrası değişen `decon_f` DMA-BUF durumu nedeniyle `plymouthd [decon_wait_for_vsync]` içinde **`13a10000.sysmmu` (irq-225) IOMMU kernel panik** tetiklendi (`/var/lib/systemd/pstore/dmesg-ramoops-0.enc.z` ile doğrulandı). `plymouth` ve `initramfs-tools` paketleri cihazdan tamamen temizlendi.
- **Kalıcı Çözüm (`scripts/pardus-splash.py` -> `/usr/local/bin/pardus-splash`):**
  - **Erken Açılış (`pardus-boot-splash.service`, `Before=android-service@hwcomposer.service pardus-mobile.service`, `TimeoutStartSec=5`):** `/usr/share/plymouth/themes/ayyildiz/` varlıklarını Cairo ile `1440x2560` BGRA32 tampona çizip `/dev/fb0` `mmap` ile yazar. `13a10000.sysmmu` paniğini önlemek için yalnızca `hwcomposer` etkin değilken ve erken açılış tampon boyutu (`smem_len >= 29491200`, `yres_virtual >= 5120`) korunurken `FBIOPAN_DISPLAY` çağırır.
  - **Wayland Geçiş & Kapanış (`pardus-mobile-launch` + `pardus-mobile.service.d/20-splash-shutdown.conf`):** Oturum açılışında 1.3s animasyonlu AyYıldız geçişi sağlar; `ExecStop` kancası `--shutdown-guard` ile yalnızca `poweroff.target` / `reboot.target` / `halt.target` işi varken Wayland aktifken 1.5s *"Sistem kapatılıyor..."* ekranını gösterir.
- **Canlı Doğrulama Kanıtları:**
  - `/dev/fb0` koruması (`hwc_active=True`): `skipping fb0 write ... to protect decon_f/sysmmu` (çıkış `0`).
  - `/dev/fb0` Cairo BGRA `mmap` yazım testi (`--allow-live-fb0-mmap`, pan olmadan): `0.35s` içinde `fb0 mmap write verified without pan (1440x2560, smem=0x10000000, sample_nonzero=57600)`.
  - Wayland AyYıldız ekran görüntüsü: `docs/screenshots/pardus_splash_wayland.png` (`grim`, `179K`).
  - Hizmet yeniden başlatma ve `pardus-mobile-shell` geri dönüş `grim` doğrulaması: `pardus-boot-splash.service` `enabled`, `pardus-mobile.service` & `android-service@hwcomposer.service` `active`, `grim` ekran görüntüsü `880K`.
- **Yeniden Başlatma (Reboot) Onayı Bekleyen Maddeler:**
  - `pardus-boot-splash.service` biriminin soğuk açılışta (`hwcomposer` öncesi `0s..12s`) fiziksel ekrandaki ilk görüntüsü (staged, reboot edilmedi).
  - `20-splash-shutdown.conf` (`ExecStop --shutdown-guard`) kancasının gerçek `poweroff`/`reboot` sırasındaki yürütmesi (staged, cihaz kapatılmadı/reboot edilmedi).

## 5. Aşama 2 & 3 — Ekran, Giriş, Güç ve Isı (2026-12-22)

### 5.1 Dokunmatik Ekran ve Fiziksel Tuşlar (Güvenli Denetim)
- `/etc/systemd/logind.conf.d/10-mobile.conf` doğrulandı: `HandlePowerKey=ignore`, `HandlePowerKeyLongPress=poweroff`.
- `libinput list-devices` ve sınırlı `timeout 0.4s evtest` denetimleri:
  - `/dev/input/event1` (`sec_touchscreen`): `Capabilities: keyboard touch`, `ABS_MT_SLOT` `0..9`, `ABS_MT_POSITION_X/Y` `0..4095`, `INPUT_PROP_DIRECT`.
  - `/dev/input/event0` (`sec_touchkey`): `Capabilities: keyboard`, `KEY_BACK (158)`, `254`, `LED_MISC`.
  - `/dev/input/event8` (`gpio_keys`): `Capabilities: keyboard`, `KEY_VOLUMEDOWN (114)`, `KEY_VOLUMEUP (115)`, `KEY_POWER (116)`, `KEY_HOMEPAGE (172)`.
  - `/dev/input/event7` (`Headset`): `KEY_VOLUMEDOWN/UP`, `217`, `KEY_MEDIA/MUTE (226)`, `582`.
- Fiziksel düğme basma (`gpio_keys` / `sec_touchkey`) canlı doğrulaması cihaz başında insan etkileşimi gerektirdiği için `Kısmen` / kullanıcı varlığı bekliyor olarak işaretlendi.

### 5.2 Parlaklık, Gece Işığı, Ekran Döndürme ve Sensörler
- **Arka Işık (`brightnessctl`):** `/sys/class/backlight/panel` (`max_brightness=365`): başlangıç `332 (%91)` -> `brightnessctl set 35%` (`128`, `actual_brightness=183`) -> `332` geri yüklendi. Hızlı Ayarlar parlaklık kaydırıcısı artık açılışta `/sys/class/backlight/panel` değerini okuyarak senkronize başlıyor.
- **Gece Işığı (`wlsunset` vs Wayland Overlay):** `phoc` `zwlr_gamma_control_manager_v1` reklam etse de `wlsunset -l 41.0 -L 29.0 -t 3500 -T 3501` testinde `hwcomposer` arka ucu `gamma control of output 39 failed` hatası verdi. Ayrıca stok `pardus-night-light` uygulaması X11 `redshift` çağırıyor. Bunun yerine `shell/pardus-mobile-shell.py` içinde `GtkLayerShell.Layer.OVERLAY` + boş `cairo.Region()` giriş maskeli, 100% tıklama-geçirgen sıcak kehribar katmanı (`rgba(1.0, 0.50, 0.08, 0.24)`) geliştirildi; hem Hızlı Ayarlar (`Gece Işığı: Açık`), hem ızgara simgesi (`tr.org.pardus.night-light.desktop`), hem de oturum D-Bus (`tr.org.pardus.MobileShell.SetNightLight`) ile `docs/screenshots/pardus_night_light_live.png` üzerinden doğrulandı.
- **Ekran Döndürme & Sensörler:**
  - `wlr-randr` üzerinde çıkış adı `HWCOMPOSER-2` (`1440x2560 px @ 60 Hz`, `Scale: 3.000000`). `wlr-randr --output HWCOMPOSER-2 --transform 90` donanımsal döndürmeyi başarıyla uyguladı (`2560x1440` piksel / `853x480` mantıksal); `shell/pardus-mobile-shell.py` içindeki sabit `480x854` duvar kağıdı varsayımı kaldırılıp dinamik monitör geometrisi + 6 sütunlu yatay ızgara uyumu eklendi (`docs/screenshots/pardus_landscape_live.png`).
  - **Sensör Başlatma Yarışı Kök Neden Çözümü:** Açılışta `iio-sensor-proxy` (`hadess-sensorfw-proxy`) `sensorfwd` Hybris başlatmasını (`4s`) beklemeden plugin yüklediği için `monitor-sensor` `No accelerometer/light/proximity` bildiriyordu. `/etc/systemd/system/iio-sensor-proxy.service.d/20-wait-sensorfwd-hybris.conf` ile `com.nokia.SensorService` `pluginAvailable("orientationsensor")` hazır olana dek beklenerek sorun çözüldü.
  - Canlı sensör çıktısı (`timeout 4s monitor-sensor` + `sensorfwd` D-Bus): `Has accelerometer`, `Has ambient light sensor (0.000000 lux)`, `Has proximity sensor (near: 0)`, `K6DS3TR` ivmeölçer `xyz=((904649959, -9, 9, 1002),)`, `orientationsensor=((774540640, 6),)` (`FaceUp`). Pusula (`magcoordinatealignfilter` eksik) ve fiziksel eğim testi kullanıcı varlığı bekliyor.

### 5.3 Türkçe Q ve Türkçe F Sanal Klavye (`squeekboard`)
- **Tespit:** `squeekboard 1.21.0-1` içinde gömülü `tr` düzeni bulunmadığı (`Warning: Failed to load layout from Resource: tr: Missing resource, skipping` -> `us` düşüşü) canlı günlükle saptandı.
- **Çözüm:** XKB `tr` ve `tr(f)` standartlarına birebir uyumlu `/home/pardus/.local/share/squeekboard/keyboards/{tr,tr+f,tr_wide,tr+f_wide}.yaml` düzenleri (tüm Türkçe karakterler `ğ Ğ ü Ü ş Ş ı I i İ ö Ö ç Ç ₺` açık Unicode `text:` eşlemeleriyle) oluşturuldu ve `org.gnome.desktop.input-sources sources` değeri `[('xkb', 'tr'), ('xkb', 'tr+f')]` olarak ayarlandı.
- **Canlı Kanıt:**
  - `squeekboard` günlüğü: `Info: Loaded layout Path: "/home/pardus/.local/share/squeekboard/keyboards/tr.yaml"` ve `"/home/pardus/.local/share/squeekboard/keyboards/tr+f.yaml"` (sıfır uyarı/hata).
  - Ekran görüntüleri: `docs/screenshots/pardus_osk_turkish_q.png` ve `docs/screenshots/pardus_osk_turkish_f.png`.

### 5.4 Uyku/Uyanma, Isıl Yönetim, CPU Frekansı ve Kabuk CPU İyileştirmesi
- **Güç & Uyku Denetimi:** `/sys/power/state` = `freeze mem`, `/sys/power/wake_lock` = `sensorfwd_pass_data ss310`, `/sys/class/rtc/rtc0/wakealarm` mevcut, `upower` (`battery 100%`, `4.296V`, `30.8°C`) ve `power-profiles-daemon` (`balanced`/`power-saver`, `placeholder`) etkin. `wlr-randr --output HWCOMPOSER-2 --off` / `--on` DPMS testi `phoc` çökmeden geçti (`grim` kurtarma `249K`), ancak `--on` ölçeği `1.0`'a sıfırladığı için `--scale 3` gerektiği saptandı. USB RNDIS (`10.15.19.82`) SSH bağlantısını koruma kuralı gereği `mem` derin uyku tetiklenmedi; fiziksel güç tuşuyla `suspend/resume` testi kullanıcı onayına bırakıldı.
- **Isıl & CPUfreq Durumu:** Boşta tüm ısıl bölgeler `<50°C` altında kararlı: `max77854-fuelgauge` `31.5°C`, `therm_zone0..4` `40.0–41.0°C` (`therm_zone0` çekirdek/DT tarafından `mode=disabled`), `ac` `36.1°C`, `battery` `31.6°C`. `cpu0..3` `interactive` (`442–1586 MHz`), `cpu4..5` `interactive` (`728–2288 MHz`), `cpu6..7` Exynos hotplug tarafından parklı. `99-exynos8890-fimc-lock.rules` etkin (kalıcı sürücü düzeltmesi değil, udev workaround).
- **Kabuk CPU İyileştirmesi:** `shell/pardus-mobile-shell.py` içindeki her 2 saniyede `nmcli` alt süreci başlatan döngü kaldırıldı; `Gio.DBusProxy` (`org.freedesktop.NetworkManager` `ActiveConnections`) + 5 saniyelik döngüye geçildi. `top -b -n 2 -d 3 -p <shell_pid>` ölçümünde `pardus-mobile-shell` boşta CPU tüketimi **`%3.2` -> `%0.0`** düzeyine indi; tüm `ruff check` (24 hata -> `0`) ve `py_compile` kontrolleri temizlendi.

## 6. Aşama 4 & 5 — Ses, Bluetooth ve Modem/RIL (2026-12-22)

### 6.1 Ses (`PulseAudio 14.2`, `module-droid-card` ve `CS47L91`)
- **Tespit (İki Katmanlı Kök Neden):**
  1. `scripts/build-pardus-mobile-rootfs.sh` içindeki APT pinlemesi `pulseaudio-modules-droid*` paketini Droidian'a pinlediği hâlde `pulseaudio` / `libpulse*` paketlerini pinlemediği için Pardus `yirmiuc-deb` deposundan **`pulseaudio 16.1`** kurulmuştu. `pulseaudio-modules-droid-modern` ise modüllerini `/usr/lib/pulse-14.2/modules/` altına (`libpulsecore-14.2.so` bağımlılığıyla) kurduğundan `pulseaudio 16.1` yalnızca `0 sink.fake.sco` ile açılıyordu.
  2. Droidian **`pulseaudio 14.2-2+droidian0`** + `pulseaudio-modules-droid-hidl` + `pulseaudio-module-bluetooth` + `alsa-utils` (`aplay -l` / `arecord -l`: `card 0: Sound [Lucky CS47L91 Sound]`) kurulduğunda `module-droid-card.so` yüklendi ancak `Open output stream "primary-out"->"Speaker"` çağrısında `SIGSEGV` (`pc=0x0`, `lr=libdroid-util.so+0x6f3c`) oluştu. Çekirdek dökümü incelemesinde `pulseaudio-modules-droid-modern` paketinin `open_output_stream` işlevini `audio_hw_device_t +0x110` ofsetinden okuduğu, buna karşın `herolte` `/android/system/lib64/hw/audio.hidl_compat.default.so` (`version=0x200`) yapısının `open_output_stream` işaretçisini `+0x0d0` ofsetinde tuttuğu saptandı.
- **Çözüm:** `/etc/apt/preferences.d/99-pardus-halium.pref` içinde `pulseaudio*` ve `libpulse*` Droidian'a (`900`) pinlendi; `pulseaudio 14.2` ile birlikte `pulseaudio-modules-droid-modern` yerine `+0x0d0` uyumlu **`pulseaudio-modules-droid-jb2q`** (`+ pulseaudio-modules-droid-hidl`) kuruldu.
- **Canlı Doğrulama Kanıtları (`pardus` `uid=1000`):**
  - `systemctl --user is-active pulseaudio.service`: `active` (`droid_card.primary` yüklendi; profiller: `default`, `voicecall`, `voicecall-record`, `communication`, `ringtone`, `off`).
  - `pactl list sinks short`: `0 sink.primary-out module-droid-card.c s16le 2ch 48000Hz`
  - `pactl list sources short`: `1 source.droid module-droid-card.c s16le 2ch 48000Hz`
  - Port geçişi: `pactl set-sink-port sink.primary-out output-earpiece` -> `output-speaker` ve `pactl set-source-port source.droid input-back_mic` -> `input-builtin_mic` hatasız geçti.
  - **Akustik Hoparlör -> Mikrofon Geri-Döngü Testi:** `paplay` ile `880 Hz` sinyali `sink.primary-out` üzerinden çalınırken eşzamanlı `timeout 3s parec --device=source.droid` kaydında `Captured bytes=544768 samples=272384 nonzero=256256 peak=16080 rms=5816.7` ölçüldü; çekirdek günlüğünde `lucky-audio sound: playback-eax2-0 2ch, 48000Hz`, `Main Mic BIAS: 8 -> 1`, `playback-pri-1 2ch, 48000Hz` doğrulandı.
  - **Kullanıcı Varlığı Bekleyen Fiziksel Testler:** 3.5mm kablolu kulaklık (`Headset` `event7`) takma algılaması ve insan kulağıyla ahize/hoparlör ses kalitesi doğrulaması.

### 6.2 Bluetooth (`bcm4359`, `/dev/ttySAC1` ve `herolte-bluetooth.service`)
- **Tespit:** `/proc/config.gz` incelemesinde çekirdeğin **`# CONFIG_BACKPORT_BT_HCIVHCI is not set`** (dolayısıyla `/dev/vhci` yok, `bluebinder` çalışamaz) buna karşın `CONFIG_BACKPORT_BT_HCIUART=y`, `CONFIG_BACKPORT_BT_HCIUART_H4=y` ve `CONFIG_BACKPORT_BT_HCIUART_BCM=y` ile derlendiği saptandı. Standart `hciattach` ve `btattach` ise `bcm4359` UART (`/dev/ttySAC1`) başlatmasında `CRTSCTS` donanım akış kontrolünü ilk `HCI_Reset` öncesi etkinleştirmediği için zaman aşımına düşüyordu (`115200 flow=True` -> `04 0e 04 01 03 0c 00`, `LocalName: BCM4359C0`, `flow=False` -> yanıtsız).
- **Çözüm:** `/usr/local/bin/herolte-bt-attach` ve `/etc/systemd/system/herolte-bluetooth.service` (`Type=notify`, `Before=bluetooth.service`, `WantedBy=bluetooth.target multi-user.target`) oluşturuldu. Betik `rfkill0` sıfırlaması sonrası `/dev/ttySAC1` portunu `115200` + `CRTSCTS` ile açıp `bcm4359C0_semco.hcd` (`305` komut / `59462` bayt) ürün yazılımını ve `/android/efs/bluetooth/bt_addr` MAC adresini (`90:97:F3:1E:1C:D5`) yükleyip `3000000 baud` hızında `N_HCI` (`HCI_UART_H4`) hattını bağlıyor.
- **Canlı Doğrulama Kanıtları:**
  - `systemctl is-active herolte-bluetooth.service bluetooth.service`: `active` / `active` (`Status: "BCM4359 hci0 attached on /dev/ttySAC1 at 3000000 baud"`, PulseAudio `A2DPSink/sbc` ve `A2DPSource/sbc` uç noktaları kayıtlı).
  - `hciconfig -a`: `hci0: Type: Primary Bus: UART`, `BD Address: 90:97:F3:1E:1C:D5`, `UP RUNNING`, `LMP Version: 4.2 (0x8) Subversion: 0x6106`, `Manufacturer: Broadcom Corporation (15)`.
  - `timeout 10s bluetoothctl --timeout 8 scan on`: `[NEW] Device 66:DE:47:31:67:D6` ve `[NEW] Device D8:74:EF:B0:DB:7E Grundig QLED Google TV` keşfedildi (`Pairable: yes` açıldı).
  - **Kullanıcı Varlığı Bekleyen Test:** Yakındaki eşleştirilebilir bir hedef BT cihazı ile gerçek eşleştirme ve A2DP/HFP ses aktarımı; ayrıca `herolte-bluetooth.service`'in soğuk açılış testi (reboot kapılı).

### 6.3 Modem, SIM ve RIL Durumu (`cbd`, `rild`, `ofono` Binder Transport)
- **Güvenlik Sınırı:** `/dev/umts_rfs0` düğümüne veya modem NV/EFS alanlarına **hiçbir yazma yapılmadı**.
- **Tespit:** Android LXC içinde `cbd` (`PID 103`, `-tss310`) ve `rild` (`PID 118`, `/vendor/lib64/libsec-ril.so`) çalışıyor ve `lshal` üzerinde `android.hardware.radio@1.0..1.4::IRadio/slot1` ile `IRadioConfig/default` hizmetlerini sunuyor. `ModemManager 1.20.4` ise Android Binder `IRadio` desteklemediği için `mmcli -L` -> `No modems were found` bildiriyordu. Ayrıca `rild` günlüğünde `/android/mnt` `tmpfs` olduğu için `/mnt/vendor/efs/nv_data.bin` yolunu bulamadığı (`nv::ComputeChecksum` uyarısı) gözlendi.
- **Çözüm:** Droidian **`ofono 1.24`** + `ofono-ril-binder-plugin` + `ofono-config-ril-binder` (`/etc/ofono/ril_subscription.conf` -> `transport=binder:name=slot1`) + `ofono-scripts` kuruldu ve `ofono*` / `libmce-glib*` / `libwspcodec*` / `libgbinder*` paketleri `99-pardus-halium.pref` içine eklendi.
- **Canlı Doğrulama Kanıtları:**
  - `systemctl is-active ofono.service ModemManager.service`: `active` / `active` (`ofono.service` çakışmasız çalışıyor; `systemctl --failed` = `0`).
  - `gdbus call --system --dest org.ofono --object-path / --method org.ofono.Manager.GetModems`: `/ril_0` modemi göründü (`Revision: 'G930FXXS8ETCA'`, `Serial: '359620083XXXXXX'`, `Powered: true`, `Online: false`, `Interfaces: ['org.ofono.VoiceCallManager', 'org.ofono.SimManager', 'org.ofono.OemRaw', 'org.nemomobile.ofono.CellInfo', 'org.nemomobile.ofono.SimInfo']`).
  - `org.ofono.SimManager.GetProperties`: `({'Present': <false>},)` — cihazda fiziksel SIM kart takılı değil (`ril.hasisim=0`).
  - **Eksik / Bekleyenler:** Fiziksel SIM kart ile şebeke/arama/SMS/mobil veri doğrulaması; ayrıca GNOME `gnome-calls` / `chatty` uygulamalarının `ofono` modemini görmesi için ileride `ofono2mm` veya `ofono` uyumlu arama/SMS arayüzü entegrasyonu gerekiyor.

## 7. Güvenlik, Build, CI & Kullanıcı Onayı Bekleyen Maddeler
| Alan | Durum | Tespit Edilen Sorun / Not |
|---|---|---|
| Build Betiği (`scripts/build-pardus-mobile-rootfs.sh`) | Çalışıyor | Aşama 1–5 + canlı kök-dosya-sistemi eşliği tam senkronize: `mount-android.sh` (`find_partition_path`/`parse_mount_flags`), `android-mount.service`, `phoc.ini` (`scale = 3`), `70-exynos8890.rules`, `usb-tethering` `10-herolte-delay.conf`, `99-pardus-halium.pref`, `pulseaudio-modules-droid-jb2q` + `droid-hidl`, `herolte-bt-attach` + `herolte-bluetooth.service`, `ofono-ril-binder-plugin`, `pardus-splash` (`+x`), `squeekboard` `tr`/`tr+f` + `99-pardus-mobile.gschema.override` ve zombi-süreç temizleyicili `pardus-mobile-shell.py` |
| SSH & Aygıt İzinleri | Bozuk | `PermitRootLogin yes`, `PasswordAuthentication yes`, bazı Android düğümlerinde `0666` |
| GitHub Actions CI & Otomatik Testler | Çalışıyor | `.github/workflows/ci.yml` (`ShellCheck`, `py_compile`, `ruff`) `0` hata ile geçiyor (`51154863028`, `conclusion=success`) |

### Kullanıcı Onayı ve Fiziksel Varlık Bekleyen Maddeler (Reboot / `/dev/sda5` Yapılmadı)
- **Canlı cihaz kesintisiz korundu:** `backups\`, `/dev/sda6` (`RECOVERY`), `/dev/sda14`, `/dev/sda18` (Ubuntu Touch) alanlarına dokunulmadı; `/dev/sda5` (`BOOT`) **flaşlanmadı** ve cihaz **reboot edilmedi** (`uptime > 1h 12m`).
- **Reboot onayı ile doğrulanacak hazır (staged) iyileştirmeler:**
  1. `pardus-boot-splash.service` (soğuk açılışta `hwcomposer` öncesi `fb0` AyYıldız çizimi) ve `pardus-mobile.service.d/20-splash-shutdown.conf` (`poweroff`/`reboot` kapanış ekranı).
  2. `bluebinder` döngüsü kaldırılmış soğuk açılış `systemd-analyze` süresi (`graphical.target < 25s` hedefi) ve `herolte-bluetooth.service` + `ofono.service` + `pulseaudio 14.2` açılış sıralaması.
- **Fiziksel etkileşim / harici donanım gerektiren testler:**
  1. Fiziksel tuş basımları (`gpio_keys` Güç/Ses/Home ve `sec_touchkey` Geri/Son Uygulamalar).
  2. `mem` derin uyku + fiziksel Güç tuşu ile uyandırma (USB RNDIS bağlantısını düşürebileceği için otonom tetiklenmedi).
  3. Fiziksel cihaz eğimi ile ekran döndürme (`orientationsensor`) ve pusula kalibrasyonu.
  4. 3.5mm kablolu kulaklık (`Headset` `event7`), insan kulağı ile ahize/hoparlör dinleme, Bluetooth eşleştirme/A2DP-HFP ve SIM kartlı arama/SMS/mobil veri.
- **`/dev/sda5` (`BOOT`) flaşlama ihtiyacı:** Şu an için zorunlu **değil** (Aşama 1–5 ses, BT, ekran, dokunmatik, klavye, termal ve RIL mevcut çekirdek üzerinde çalıştı). İleride yalnızca `bluebinder`/VHCI (`CONFIG_BACKPORT_BT_HCIVHCI=y`) veya kalıcı `fimc-is2` kamera sürücü yaması istenirse onaylı kernel `BOOT` derlemesi gerekecektir.
