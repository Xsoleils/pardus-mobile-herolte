# Pardus Mobile 23 (`yirmiuc`) — Samsung Galaxy S7 (`SM-G930F` / `herolte`)

Türkiye'nin açık kaynaklı GNU/Linux dağıtımı **Pardus 23 (`yirmiuc`, `arm64`)** tabanlı, **Phosh** mobil arayüzlü, **AMOLED koyu Pardus temalı** ve **Halium 11 (`Linux 3.18.140`)** donanım adaptasyonlu **canlı çalışan topluluk mobil portu** (Samsung Galaxy S7 Exynos `SM-G930F` / `herolte`).

> **Not:** Bu proje bağımsız bir açık kaynak topluluk portudur; TÜBİTAK ULAKBİM'in resmi bir mobil sürümü değildir. Tüm işletim sistemi paketleri, temalar ve uygulamalar doğrudan resmi **`depo.pardus.org.tr`** (`yirmiuc` + `yirmiuc-deb` + `guvenlik`) `arm64` depolarından kurulur.

<p align="center">
  <img src="docs/screenshots/pardus_shell_home.png" alt="Pardus Mobile Shell (Özgün Wayland Telefon Kabuğu)" width="260" />
  <img src="docs/screenshots/pardus_about_live.png" alt="Pardus 23 Hakkında (Mali-T880 + Exynos 8890)" width="260" />
  <img src="docs/screenshots/pardus_software_live.png" alt="Pardus Mağaza (Pardus Software Center)" width="260" />
</p>

## Mimari
- **Temel İşletim Sistemi:** Resmi **Pardus 23 (`yirmiuc` + `yirmiuc-deb`) `arm64`** (`systemd 252.39` `cgroup v1`, `libc6 2.36`, yerel `tr_TR.UTF-8` Türkçe dil desteği)
- **Mobil Arayüz (Wayland):** **Phosh** (`phosh`, `hwcomposer` destekli `phoc` / `libwlroots7d`, `squeekboard` Türkçe Q klavye)
- **Pardus Görsel Kimliği & Uygulamaları:** `pardus-xfce-dark`, `pardus-gnome-yuzyil-dark`, `pardus-wallpaper-23-0`, `pardus-yuzyil`, `ayyildiz-theme`, `pardus-software`, `pardus-about`, `pardus-update`, `pardus-package-installer`, `pardus-mycomputer`, `pardus-night-light`, `pardus-power-manager`
- **Donanım Katmanı (Halium 11):** Samsung Galaxy S7 `herolte` `Linux 3.18.140` çekirdeği + Android 11 vendor LXC konteyneri + Droidian `bookworm` (`arm64`) Halium-11 adaptasyonu (`libhybris`, `hwcomposer` Wayland EGL)
- **Dual-Boot Dostu Depolama:** Dahili UFS (`sda14` / `sda18` Ubuntu Touch `24.04`) bölümüne **hiç dokunmadan** microSD karttaki `/dev/mmcblk0p3` (`PardusMobile`, `32 GB ext4`) bölümünden çalışır.

## Canlı Donanım Durumu (`SM-G930F` / `herolte`)
| Bileşen | Durum | Canlı Kanıt / Not |
|---|---|---|
| Çekirdek (`3.18.140` Halium 11) | Çalışıyor | S-Boot `ATAG_CMDLINE` bypass + `/proc/cmdline` `cgroup v1` bind-mount |
| microSD (`/dev/mmcblk0p3` rootfs) | Çalışıyor | Non-destructive 32 GB ext4, Ubuntu Touch (`sda14`/`sda18`) dokunulmaz |
| Ekran & Mali-T880 GPU (`hwcomposer`) | Çalışıyor | `phoc` `HWCOMPOSER-2` (`1440x2560`, `scale = 3`), AMOLED koyu tema |
| Dokunmatik Ekran (`sec_ts`) | Çalışıyor | `libinput` tam dokunmatik giriş |
| Wi-Fi (`wlan0` / `bcmdhd`) | Çalışıyor | 5 GHz & 2.4 GHz `270 Mbit/s` (`wpasupplicant` + `NetworkManager`) |
| USB RNDIS SSH (`10.15.19.82`) | Çalışıyor | `04E8:6863`, `wceis=1`, `426 Mbps` |
| Termal & Performans | Optimize Edildi | `99-exynos8890-fimc-lock.rules` ile `fimc-is2` `VIDIOC_ENUMINPUT` döngüsü kapatıldı (`77°C` -> `38°C` pil / `51°C` SoC, `0` failed systemd ünitesi) |
| Resmi Pardus Uygulamaları & APT | Çalışıyor | `pardus-software`, `pardus-about`, `pardus-update`, `depo.pardus.org.tr` |
| Ses / Bluetooth / Modem | Geliştirme Aşamasında | `pulseaudio-modules-droid-modern`, `bluebinder`, `ModemManager` |

## Hızlı Başlangıç
```bash
# WSL2 / Debian-Ubuntu üzerinde tekrar üretilebilir Pardus 23 (yirmiuc, arm64) rootfs oluştur
sudo bash scripts/build-pardus-mobile-rootfs.sh
```
