# Pardus Mobile (`herolte` / SM-G930F) — Doğrulanmış Durum Raporu

> **Kural:** Bu belgede yalnızca doğrudan cihaz çıktısı, ekran görüntüsü veya depo dosyası ile doğrulanmış maddeler `Çalışıyor` / `Kısmen` / `Bozuk` olarak işaretlenir. Henüz test edilmeyen veya cihaz kapalı olduğu için yeniden doğrulanamayan maddeler `Test edilmedi` olarak bırakılmıştır.

## 1. Sistem & Çekirdek Özeti
| Bileşen | Durum | Kanıt / Not |
|---|---|---|
| Çekirdek (`3.18.140-g71309f857e27-dirty`, `arm64`) | Çalışıyor | `Hakkında` ekran görüntüsü (`pardus-about`), canlı `ssh` oturumu |
| Kök Dosya Sistemi (Pardus 23 `yirmiuc`, microSD `/dev/mmcblk0p3`) | Çalışıyor | `pardus-mycomputer` ve canlı `ssh` oturumu |
| Halium 11 / `android-service@hwcomposer.service` | Çalışıyor | `systemctl is-active` + Wayland (`phoc`) ekran çıktısı |
| `pardus-mobile.service` (`phoc` + `/usr/bin/pardus-mobile-shell`) | Çalışıyor | `systemctl is-active`, `journalctl -u pardus-mobile` |
| Cihaz canlı erişim (`10.15.19.82` / `adb`) | Test edilmedi | Cihaz `2026-12-22 00:01` tarihinde `systemctl poweroff` ile kapatıldı; şu an kapalı |

## 2. Donanım & Çekirdek Modülleri
| Özellik | Durum | Kanıt / Not |
|---|---|---|
| Ekran / GPU (`ARM Mali-T880`, `libhybris` + `phoc`) | Çalışıyor | `pardus-about` çıktısı + tam ekran Wayland shell |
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
| Açılış / Kapanış Animasyonu (Plymouth / Splash) | Bozuk / Yok | Açılışta animasyonlu Pardus yükleme ekranı yok |

## 4. Güvenlik, Build & CI Teknik Borçları
| Alan | Durum | Tespit Edilen Sorun |
|---|---|---|
| Build Betiği (`scripts/build-pardus-mobile-rootfs.sh`) | Kısmen | `--no-check-gpg`, `trusted=yes`, mevcut rootfs varsa debootstrap'i atlama |
| SSH & Aygıt İzinleri | Bozuk | `PermitRootLogin yes`, `PasswordAuthentication yes`, bazı Android düğümlerinde `0666` |
| GitHub Actions CI & Otomatik Testler | Bozuk / Yok | Depoda `.github/workflows/` altında CI/lint/test yok |
