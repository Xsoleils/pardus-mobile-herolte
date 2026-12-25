# Cihaz Destek Kapsamı (`docs/DEVICE_SUPPORT.md`)

> **Kapsam Kuralı:** Bu proje **çoklu fiziksel cihaz desteği iddia etmez**. Fiziksel donanım desteği yalnızca **Samsung Galaxy S7 (`SM-G930F` / `herolte`)** prototipi için doğrulanmıştır. `qemu/arm64-virt` yalnızca profil şeması ve `DRY_RUN=1` derleme-betiği doğrulaması için kullanılan deneysel bir sanal hedeftir.

---

## 1. Desteklenen Profillerin Karşılaştırması

| Özellik | `samsung/herolte` (`devices/samsung/herolte/device.yaml`) | `qemu/arm64-virt` (`devices/qemu/arm64-virt/device.yaml`) |
|---|---|---|
| **Support Tier** | `physical-prototype` | `virtual-experimental` |
| **Mimari (`arch`)** | `arm64` (`Exynos 8890`) | `arm64` (`QEMU virt`) |
| **Çekirdek / Uyarlama** | `3.18.140` / `halium-11` | `6.1-mainline-virt` / `mainline-virt` (yalnızca bildirim) |
| **Rootfs Hedefi** | `/dev/mmcblk0p3` (ortak `/dev/sda5` `BOOT`) | `/dev/vda2` (tasarım hedefi) |
| **Profil Şema Doğrulaması** | Uygulandı ve Test Edildi (`validate-device-profile.py`) | Uygulandı ve Test Edildi (`validate-device-profile.py`) |
| **`DRY_RUN=1` Build Kontrolü** | Uygulandı ve Test Edildi | Uygulandı ve Test Edildi |
| **Tam Rootfs Oluşturma (`build-pardus-mobile-rootfs.sh`)** | Uygulandı (harici `vendor.img` + `halium-overlay` ile) | **Uygulanmadı — kasıtlı olarak hata ile reddedilir** |
| **Canlı Açılış & Telemetri** | Doğrulandı (`ssh root@10.15.19.82`, `n=10` onaylı `boot_trials.csv` + `n=15` `idle` `shell_resource_trials.csv`; `interaction` kullanıcı tercihiyle atlandı) | **Test edilmedi / Atlandı** (barındırıcı sysroot `rootfs/boot/` boş; `virt` çekirdeği/initrd/disk imajı yok) |

---

## 2. Fiziksel Prototip: `samsung/herolte` (Samsung Galaxy S7 Exynos)

### 2.1 Çalışma Zamanı & Depolama Sınırları
- **Pardus Rootfs:** microSD `/dev/mmcblk0p3` (`ext4`), kendi içinde izole `/var/lib/pardus-userdata/`.
- **Ortak `BOOT` (`/dev/sda5`):** Dahili depolamadaki Ubuntu Touch (`/dev/sda18`) ile aynı `BOOT` bölümünü paylaşır.
- **Korunan Bölümler:** `backups/`, `/dev/sda6` (`RECOVERY`), `/dev/sda14`, `/dev/sda18`, `EFS`, `CPEFS`, `PARAM` bölümlerine kesinlikle yazılmaz.

### 2.2 Alt Sistem Desteği (`devices/samsung/herolte/device.yaml` ile Birebir Eşleşik)

| Alt Sistem | Profil Durumu | Arka Uç / Mekanizma | Sınıf ve Kanıt Notu |
|---|---|---|---|
| `display_gpu` | `supported` | `phoc 0.28.0` + `libhybris hwcomposer` + `ARM Mali-T880` | **Uygulandı ve Test Edildi** — `1440x2560 @ 60 Hz`, `phoc.ini` `scale=3`, gama kontrolü yok (katman gece ışığı) |
| `touchscreen` | `supported` | `sec_touchscreen` (`/dev/input/event1`) + `libinput` | **Uygulandı ve Test Edildi** — 10-parmak çoklu dokunma doğrulandı |
| `turkish_osk` | `supported` | `squeekboard 1.21.0` (`tr`, `tr+f`) | **Uygulandı ve Test Edildi** — Özel Türkçe Q ve F YAML düzenleri |
| `wifi` | `supported` | `wlan0` (`NetworkManager` + `wpasupplicant`) | **Uygulandı ve Test Edildi** — Canlı bağlantı doğrulandı |
| `usb_rndis` | `supported` | `/usr/bin/usb-tethering` (`rndis0` `10.15.19.82/24`) | **Uygulandı ve Test Edildi** — 13s `usb_notify` bekleme koruması |
| `battery_telemetry` | `supported` | `/sys/class/power_supply/battery` | **Uygulandı ve Test Edildi** — Yüzde ve ısıl okuma (`max77854-fuelgauge` gizleme korumalı) |
| `audio` | `partial` | `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` + `CS47L91` | **Kısmen Test Edildi** — 880 Hz hoparlör->mikrofon geri-döngü (`2026-12-22`); 3.5 mm kulaklık (`event7`) ve ahize dinleme bekliyor |
| `bluetooth` | `partial` | `herolte-bt-attach` (`/dev/ttySAC1` @ 3 Mbps) + `bluez` | **Kısmen Test Edildi (Depoda Düzeltildi / Fiziksel Doğrulama Bekliyor)** — `hci0` tarama (`2026-12-22`); `n=10` reboot serisinde `9/10` örnekte `activating` gözlendi (`CRTSCTS` / `uport->hw_stopped` yarışı + `os.close()` askısı kök nedeni doğrulandı). `herolte-bt-attach.py` ve `herolte-bluetooth.service` depoda düzeltildi ve `10/10` taklit birim testi + statik kontrollerden geçti; canlı S7 kurulumu, `n=10` soğuk açılış doğrulaması ve A2DP/HFP eşleştirme bekliyor |
| `modem_ril` | `partial` | `ofono 1.24` + `ofono-ril-binder-plugin` (`/ril_0`) | **Kısmen Test Edildi** — Binder RIL (`G930FXXS8ETCA`, `Powered=true`); fiziksel SIM yok, arama/SMS/veri test edilmedi |
| `sensors` | `partial` | `sensorfwd` + `iio-sensor-proxy` (`20-wait-sensorfwd-hybris.conf`) | **Kısmen Test Edildi** — `K6DS3TR` & `TMD4904` doğrulandı (`2026-12-22`); pusula ve fiziksel eğim testi bekliyor |
| `physical_keys_power` | `partial` | `gpio_keys` / `sec_touchkey` + `10-mobile.conf` | **Kısmen Test Edildi** — Düğüm ve tuş kodları + DPMS doğrulandı; fiziksel basım ve `mem` derin uyku bekliyor |
| `boot_shutdown_splash` | `partial` | `pardus-splash.py` (`/dev/fb0` `mmap` + Wayland GTK3) | **Kısmen Test Edildi** — Canlı korumalı testler geçti; `n=10` `ssh-reboot` telemetrisi (`boot_trials.csv`) tamamlandı, ancak ekran başı görsel doğrulama ve gerçek `poweroff` kapanış kancası gözlemlenmedi |
| `lock_screen` | `partial` | `pardus-pure-shell` `Layer::Overlay` + `KeyboardMode::Exclusive` + PAM (`libpam.so.0`) | **Kısmen Test Edildi** — Çalışma alanında PAM + sıfırlama + backoff doğrulandı; canlı S7 kurulumu ve `ext-session-lock-v1` (yok) sınırlaması açık |
| `camera` | `blocked` | `99-exynos8890-fimc-lock.rules` (`0600 root:root`) | **Engellenmiş** — `fimc-is2` `VIDIOC_ENUMINPUT` sonsuz döngüsünü önlemek için bilerek devre dışı |
| `fingerprint` | `untested` | `/dev/vfsspi` | **Planlanan / Test Edilmedi** |
| `nfc` | `untested` | `none` | **Planlanan / Test Edilmedi** |
| `gps` | `untested` | `vendor.samsung.hardware.gnss@1.0` | **Planlanan / Test Edilmedi** — Overlay bağlaması hazır, GNSS fix test edilmedi |
| `notification_led` | `untested` | `none` | **Planlanan / Test Edilmedi** |

### 2.3 Depo Dışı Zorunlu Tescilli İkili/Blob Gereksinimleri (`firmware-manifest.yaml`)
Telif/lisans ve boyut nedeniyle aşağıdaki dosyalar Git deposunda tutulmaz; rootfs derlemesinde dışarıdan sağlanmalıdır:
- `UT_VENDOR_IMG` -> `/var/lib/lxc/android/vendor.img` (BCM4359 `.hcd` bellenimleri `vendor.img` içinden gelir)
- `UT_HALIUM_OVERLAY_DIR` -> `/opt/halium-overlay`
- `android-rootfs.img` -> `/var/lib/lxc/android/android-rootfs.img` (Droidian `adaptation-hybris` veya harici imaj)

---

## 3. Deneysel Sanal Profil: `qemu/arm64-virt`

`devices/qemu/arm64-virt/device.yaml`, profil şeması v1.0'ın ve `scripts/build-pardus-mobile-rootfs.sh` çoklu-profil mimarisinin yalnızca `herolte` anahtarlarına sıkıca sabitlenmediğini kanıtlamak için tanımlanmıştır:

- **Doğrulanmış Kapsam (`Deneysel / Yalnızca Sanal`):**
  1. `python3 devices/common/scripts/validate-device-profile.py devices/qemu/arm64-virt/device.yaml` -> `OK` (çıkış `0`).
  2. `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` -> profili, desteklenmeyen donanım özelliklerini (`wifi`, `usb_rndis`, `bluetooth`, `modem_ril`, `sensors`, `camera`, `fingerprint`, `nfc`, `gps` = `unsupported`) ve manifest çıktısını doğrulayarak çıkış `0` verir.
  3. `DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` (dry-run olmadan) -> **`herolte` Halium/chroot adımlarını yanlışlıkla çalıştırmamak için kasıtlı olarak sıfır dışı çıkışla durur.**
- **Test Edilmeyen / Atlanan Kapsam:**
  - Barındırıcıda `qemu-system-aarch64` (`10.2.1`) ve `/usr/share/qemu-efi-aarch64/QEMU_EFI.fd` bulunsa dahi yerel sysroot `/boot/` dizini boştur; doğrudan veya UEFI üzerinden önyüklenebilecek ayrı bir `mainline arm64 virt` çekirdeği (`vmlinuz`), `initrd` veya disk imajı bulunmadığından **canlı QEMU açılış testi çalıştırılmamıştır**.

---

## 4. Profil Şema Doğrulaması (`schema_version: "1.0"`)

`devices/common/schemas/device-profile.schema.json` sözleşmesi `validate-device-profile.py` tarafından Python stdlib + `PyYAML` ile zorlanır:
- `schema_version` tam olarak `"1.0"` olmalıdır.
- `device.arch` yalnızca `"arm64"`, `device.support_tier` yalnızca `"physical-prototype"` veya `"virtual-experimental"` olabilir.
- `display.width_px > 0`, `height_px > 0`, `refresh_hz > 0`, `scale >= 1`, `outputs` boş olmamalıdır.
- `security.ssh_permit_root_login` yalnızca `"prohibit-password"` veya `"no"` olabilir (`"yes"` reddedilir).
- Tüm `features.*` girdileri yalnızca `supported`, `partial`, `blocked`, `unsupported`, `untested` değerlerinden birini alabilir.
