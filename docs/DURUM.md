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
| Dokunmatik Ekran (`sec_touchscreen`, `/dev/input/event1`) | Çalışıyor | `human_full_test2.py` ile tüm buton ve 17 uygulama gerçek dokunuşla doğrulandı |
| Wi-Fi (`wlan0`, `wpasupplicant`) | Çalışıyor | `Yusufpc` ağına bağlı (`192.168.1.18`), üst çubukta doğrulandı |
| USB RNDIS (`rndis0`, `10.15.19.82`) | Çalışıyor | Parolasız SSH üzerinden doğrulandı |
| Pil Yüzdesi Okuma | Çalışıyor | `/sys/class/power_supply/battery/capacity` (`100%` üst çubukta) |
| Isıl Yönetim (`fimc-is2` `VIDIOC_ENUMINPUT` döngüsü) | Kısmen | `99-exynos8890-fimc-lock.rules` ile SoC `77°C -> 32°C` düşürüldü; **kalıcı sürücü düzeltmesi değil, udev workaround** |
| Ses (Hoparlör, Ahize, Mikrofon, Kulaklık, BT Ses) | Test edilmedi | Canlı ses testi henüz yapılmadı |
| Bluetooth | Test edilmedi | Canlı BT eşleştirme/tarama testi yapılmadı |
| Modem / SIM / Arama / SMS / Mobil Veri | Test edilmedi | `gnome-calls` açılışında *"Modem veya uygun VoIP hesabı yok"* uyarısı görüldü |
| Kamera (Ön/Arka, Flaş) | Test edilmedi | `fimc-is2` udev kısıtlaması nedeniyle kamera erişimi devre dışı |
| Sensörler (İvmeölçer, Jiroskop, Pusula, Işık, Yakınlık) | Test edilmedi | Henüz doğrulanmadı |
| Parmak İzi / NFC / GPS / Bildirim LED | Test edilmedi | Henüz doğrulanmadı |
| Uyku / Derin Uyku (`suspend/resume`) | Test edilmedi | Henüz doğrulanmadı |

## 3. Arayüz & Uygulamalar (`Pardus Mobile Shell`)
| Bileşen | Durum | Kanıt / Not |
|---|---|---|
| Üst Çubuk & Hızlı Ayarlar (Parlaklık, Ekran G., Kilitle) | Çalışıyor | Gerçek dokunuş + `grim` ekran görüntüleri (`pardus_ekran_1797886068.png`, `lock_only.png`) |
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

## 5. Güvenlik, Build & CI Teknik Borçları
| Alan | Durum | Tespit Edilen Sorun |
|---|---|---|
| Build Betiği (`scripts/build-pardus-mobile-rootfs.sh`) | Kısmen | Aşama 1 (`bluebinder` drop-in, `pardus-splash`, `pardus-boot-splash.service`, `pardus-mobile.service`) senkronize edildi; ses/BT/klavye adımları sonraki aşamalarda eklenecek |
| SSH & Aygıt İzinleri | Bozuk | `PermitRootLogin yes`, `PasswordAuthentication yes`, bazı Android düğümlerinde `0666` |
| GitHub Actions CI & Otomatik Testler | Çalışıyor | `.github/workflows/ci.yml` (`ShellCheck`, `py_compile`, `ruff`) `scripts/pardus-splash.py` ile güncellendi |
