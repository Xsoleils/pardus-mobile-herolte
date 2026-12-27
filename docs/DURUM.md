# Pardus Mobile (`herolte` / SM-G930F) — Doğrulanmış Durum Raporu

> **Kanıt ve Sınıflandırma Kuralı:** Bu belgede yalnızca doğrudan cihaz çıktısı, `procfs`/`sysfs` telemetrisi, depo kodu veya CI/yerel test çıktısı ile doğrulanmış maddeler raporlanır. Tarihsel cihaz günlükleri (`2026-12-22`), güncel salt-okunur canlı yoklama (`2026-12-25`) ve yerel çalışma alanı (`research/2204a-readiness`) değişiklikleri kaynaklarıyla açıkça ayrılmıştır.

## 1. Sistem & Çekirdek Özeti (`2026-12-25` Canlı Yoklama + Tarihsel Kanıtlar)
| Bileşen | Sınıflandırma | Kanıt / Not |
|---|---|---|
| Çekirdek (`3.18.140-g71309f857e27-dirty`, `arm64`) | Uygulandı ve Test Edildi | `2026-12-25` canlı `ssh` (`uname -a`) ve `pardus-about` çıktısı |
| Kök Dosya Sistemi (Pardus 23 `yirmiuc`, microSD `/dev/mmcblk0p3`) | Uygulandı ve Test Edildi | `os-release`: `Pardus GNU/Linux 23 (yirmiuc) Mobile`; `/var/lib/pardus-userdata` ile `/dev/sda18` (Ubuntu Touch) korunuyor |
| Halium 11 / `android-service@hwcomposer.service` & `lxc@android` | Uygulandı ve Test Edildi | `2026-12-25` `systemctl is-active` -> `active`; `systemctl --failed` = `0` |
| `pardus-mobile.service` (`phoc 0.28.0` + `/usr/bin/pardus-pure-shell`) | Uygulandı ve Test Edildi | `2026-12-25` canlı cihazda `/usr/local/bin/pardus-mobile-launch` -> `/usr/bin/pardus-pure-shell` (`857.040 B`, `23 Aralık`) etkin |
| Cihaz canlı erişim (`10.15.19.82` / `rndis0`) | Uygulandı ve Test Edildi | `2026-12-25` salt-okunur `ssh root@10.15.19.82` doğrulandı (`usb-tethering` `active`) |

---

## 2. Donanım & Çekirdek Modülleri (Tarihsel + Güncel Doğrulama)
| Özellik | Sınıflandırma | Kanıt / Not |
|---|---|---|
| Ekran / GPU (`ARM Mali-T880`, `libhybris` + `phoc`) | Uygulandı ve Test Edildi | `phoc 0.28.0` (`HWCOMPOSER-1/2`, `1440x2560 @ 60 Hz`, `scale = 3`) ve tam ekran Wayland kabuğu |
| Dokunmatik Ekran (`sec_touchscreen`, `/dev/input/event1`) | Uygulandı ve Test Edildi | `2026-12-22` `evtest`/`libinput`: 10-parmak `ABS_MT_SLOT` (`0..9`), `ABS_MT_POSITION_X/Y` (`0..4095`), dokunmatik UI doğrulandı |
| Fiziksel Tuşlar (`gpio_keys`, `sec_touchkey`) | Kısmen Test Edildi | `2026-12-22` `event8` (`KEY_VOLUMEDOWN`, `KEY_VOLUMEUP`, `KEY_POWER`, `KEY_HOMEPAGE`) ve `event0` (`KEY_BACK`, `254`) + `10-mobile.conf` (`HandlePowerKey=ignore`, `HandlePowerKeyLongPress=poweroff`) okundu; canlı fiziksel basma testi yapılmadı |
| Parlaklık, Gece Işığı & Ekran Döndürme | Uygulandı ve Test Edildi | `brightnessctl` (`/sys/class/backlight/panel` `0–365`); `hwcomposer` gama denetimini reddettiği için `pardus-pure-shell` içinde `Layer::Overlay` + boş `cairo::Region` tıklama-geçirgen sıcak filtre (`main.rs`); `wlr-randr` `HWCOMPOSER-2` `90°` döndürme (`pardus_landscape_live.png`, `2026-12-22`) |
| Türkçe Q & Türkçe F Sanal Klavye (`squeekboard`) | Uygulandı ve Test Edildi | `squeekboard 1.21.0` için `/home/pardus/.local/share/squeekboard/keyboards/{tr,tr+f,tr_wide,tr+f_wide}.yaml` ve `gsettings` `[('xkb', 'tr'), ('xkb', 'tr+f')]` (`2026-12-22` günlük + `grim` kanıtlı) |
| Wi-Fi (`wlan0`, `wpasupplicant`) | Uygulandı ve Test Edildi | `NetworkManager` üzerinden bağlantı ve `192.168.1.18` doğrulandı |
| USB RNDIS (`rndis0`, `10.15.19.82`) | Uygulandı ve Test Edildi | `usb-tethering` (13s `usb_notify` gecikmesiyle uyumlu) üzerinden SSH erişimi aktif |
| Pil & Isıl Bölgeler | Kısmen Test Edildi | `/sys/class/power_supply/battery/capacity`; `2026-12-25` canlı yoklama: `thermal_zone0` (`max77854-fuelgauge`) `31,2 °C`, `thermal_zone1..5` (`therm_zone0..4` SoC) `39,0–41,0 °C`, `thermal_zone6` (`ac`) `35,7 °C`, `thermal_zone7` (`battery`) `31,3 °C`. Not: `pardus-pure-core/src/system.rs:63` halen `thermal_zone0` (fuelgauge) okur; ölçüm betikleri (`s7-probe-readonly.sh`) doğru biçimde `therm_zone*` tepe değerini (`39,0 °C`) okur |
| Ses (Hoparlör, Ahize, Mikrofon, Kulaklık, BT Ses) | Kısmen Test Edildi | `2026-12-22`: `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` (`+0x0d0` HIDL ofseti) + `droid-hidl` ile `droid_card.primary` etkin, `880 Hz` akustik geri-döngü doğrulandı (`peak=16080, rms=5816.7`); 3.5 mm kulaklık (`event7`) ve insan kulağıyla ahize testi yapılmadı |
| Bluetooth (`bcm4359`, `hci0`) | Kısmen Test Edildi (Depoda Düzeltildi / Canlı Doğrulama Bekliyor) | `2026-12-22`: `hci0` (`90:97:F3:1E:1C:D5`) ve tarama doğrulandı. `2026-12-25` onaylı `n=10` açılış serisinde 9/10 denemede `herolte-bluetooth=activating` (`1/10` `active`, `14.762s`) gözlendi. Kök neden (`serial_core.c`/`samsung.c` `CRTSCTS` / `uport->hw_stopped=1` kilidi + `os.close(fd)` `tty_wait_until_sent` askısı) salt-okunur canlı yoklamayla doğrulandı ve `herolte-bt-attach.py` + `herolte-bluetooth.service` içinde **depoda düzeltildi** (`10/10` taklit birim testi geçti); **fiziksel S7 dağıtımı ve soğuk açılış doğrulaması bekliyor**, A2DP/HFP eşleştirme test edilmedi |
| Modem / SIM / Arama / SMS / Mobil Veri | Kısmen Test Edildi | `2026-12-22`: `cbd` + `rild` + `ofono 1.24` (`/ril_0`, `Revision: G930FXXS8ETCA`, `Powered: true`, `SimManager Present: false`) doğrulandı; fiziksel SIM olmadığı için arama/SMS/veri ve `ofono`-`gnome-calls`/`chatty` köprüsü test edilmedi |
| Kamera (Ön/Arka, Flaş) | Engellenmiş (`blocked`) | `99-exynos8890-fimc-lock.rules` ile `video*`/`v4l-subdev*` düğümleri `0600 root:root` olarak kilitli (`fimc-is2` `VIDIOC_ENUMINPUT` sonsuz çekirdek döngüsü geçici çözümü) |
| Sensörler (İvmeölçer, Yönelim, Işık, Yakınlık, Pusula) | Kısmen Test Edildi | `2026-12-22`: `20-wait-sensorfwd-hybris.conf`, `K6DS3TR` (`-9, 9, 1002`), `TMD4904` ve yönelim doğrulandı; pusula (`magcoordinatealignfilter` eksik) ve fiziksel eğim testi yapılmadı |
| Parmak İzi / NFC / GPS / Bildirim LED | Planlanan / Test Edilmedi | `overlay` bağlaması kısmen mevcut olsa da doğrulanmadı |
| Uyku / Derin Uyku (`suspend/resume`) & DPMS | Kısmen Test Edildi | `2026-12-22`: `freeze mem`, `rtc0/wakealarm`, `wlr-randr --off/--on` (`--scale 3` gerektirir) doğrulandı; `mem` derin uyku + fiziksel güç tuşu uyanması test edilmedi |
| Açılış / Kapanış Animasyonu (`fb0` + Wayland) | Kısmen Test Edildi | `plymouth` `13a10000.sysmmu` paniği sonrası kaldırıldı; `pardus-splash.py` (`fb0` `0,35s` korumalı yazım + Wayland GTK3) doğrulandı (`2026-12-22`), `n=10` reboot serisi `boot_trials.csv` içinde tamamlandı, ancak ekran başı görsel doğrulama ve gerçek `poweroff` kapanış kancası gözlemlenmedi |

---

## 3. Arayüz & Uygulamalar (`Pardus Pure` — Rust + GTK3/GTK4)

`ad1d1ee` (`2026-12-22`) ve `af61c2f` (`2026-12-23`) ile önceki Python `shell/pardus-mobile-shell.py` prototipi kaldırılarak yerel Rust çalışma alanı (`Cargo.toml`) getirildi. Canlı S7 cihazında `/usr/bin/pardus-pure-*` ikilileri kuruludur (`23 Aralık` tarihli derleme):

| Bileşen | Araç Takımı / Kaynak | Canlı S7 İkili Boyutu | Sınıflandırma & Notlar |
|---|---|---|---|
| `pardus-pure-core` | Araç takımı bağımsız Rust kitaplığı (`crates/pardus-pure-core`) | Kitaplık (`pardus-pure-*` içine bağlı) | Uygulandı ve Test Edildi (`24` test `core` + entegrasyon testleri; `auth.rs` M2 ile eklendi) |
| `pardus-pure-shell` | **GTK3** (`gtk = "0.18"`, `gtk-layer-shell = "0.8"`) | `902 KiB` (`27 Aralık`) | Canlı S7'de kurulu ve çalışıyor (`PID 3573`); PAM kilidi + `0600` atomik disk lockout persistence (`r2_9`) ve 15s radyo TTL önbelleği etkin |
| `pardus-pure-settings` | **GTK4** (`gtk4 = "0.7"`, `v4_8`) | `529.336 B` | Uygulandı ve canlı ekran görüntüsü alındı (`pardus_pure_settings.png`); `Ağ`, `Ekran`, `Ses`, `Sistem` sekmeleri |
| `pardus-pure-files` | **GTK4** (`gtk4 = "0.7"`, `v4_8`) | `398.264 B` | Uygulandı ve canlı ekran görüntüsü alındı (`pardus_pure_files.png`) |
| `pardus-pure-calc` | **GTK4** (`gtk4 = "0.7"`, `v4_8`) | `398.264 B` | Uygulandı ve birim testi (`calc_evaluates_basic_ops`) + canlı ekran görüntüsü (`pardus_pure_calc.png`) |
| `scripts/pardus-splash.py` | **GTK3** (`Gtk 3.0` + `GtkLayerShell 0.1`) ve Cairo `/dev/fb0` | Python betiği | Kısmen Test Edildi (`--mode fb0` korumalı ve `--mode wayland` canlı doğrulandı; gerçek cold-boot/shutdown bekliyor) |

> **Önemli Güncelleme — `system.rs` Durum Yoklaması:** Tarihsel Python prototipi `Gio.DBusProxy` ile boşta CPU'yu `%3,2 -> %0,0` düzeyine indirmişti (`2026-12-22`). Güncel Rust `pardus-pure-core/src/system.rs` (`collect_status()`) ise her 5 saniyede bir `nmcli` ve `bluetoothctl` alt süreçleri başlatır; bu durum canlı `idle` CPU ölçümündeki (`n=15`) ortalama `%1,40` (medyan `%0,80`) değerini açıklar ve ileride D-Bus bağlantısına taşınması planlanan bir iyileştirmedir.

---

## 4. Performans, Açılış ve Kaynak Telemetrisi (Ayrıştırılmış Kanıtlar)

### 4.1 Tarihsel (`2026-12-22`) ve Onaylı `n = 10` Yeniden Başlatma Serisi (`2026-12-25`)
- **Tarihsel Başlangıç (`bluebinder` döngüsü öncesi, `2026-12-22`):** `bluebinder.service` (`/dev/null` maskeli BT HAL `.rc` yüzünden 60 sn zaman aşımı döngüsüne girerken) `graphical.target` `1min 5.332s`, toplam `2min 8.477s`.
- **Tarihsel Tekil Düzeltme Ölçümü (`2026-12-22`, `10-herolte-boot.conf` sonrası, `n=1`):** `Startup finished in 5.469s (kernel) + 15.714s (userspace) = 21.184s`, `graphical.target reached after 14.258s in userspace`.
- **Onaylı Kontrollü Yeniden Başlatma Denemeleri (`2026-12-25`, `results/boot_trials.csv`, `COMPLETE (n = 10)`):** `CONFIRM_REBOOT=YES bash scripts/s7-collect-trials.sh --approve-reboot --trials 10` ile `root@10.15.19.82` üzerinde toplanan özet (`scripts/summarize-trials.py`):

| Metrik | n | Ortalama | Medyan | Std. Sapma (`s`) | Min | Maks | Not |
|---|---:|---:|---:|---:|---:|---:|---|
| `kernel_s` | 10 | `2.744` | `2.737` | `0.033` | `2.695` | `2.812` | Çekirdek başlatma süresi |
| `userspace_s` | 10 | `23.544` | `24.733` | `4.054` | `12.024` | `25.379` | Kullanıcı alanı süresi |
| `graphical_target_s` | 10 | `23.182` | `24.413` | `4.168` | `11.337` | `25.031` | `graphical.target` hedefi |
| `total_s` | 10 | `26.288` | `27.474` | `4.056` | `14.762` | `28.125` | İki-modlu (`14.762s` vs `27.36–28.13s`) |
| `failed_units` | 10 | `0.00` | `0.00` | `0.00` | `0` | `0` | Tüm denemelerde `0` başarısız birim |

- **Yorum:** Deneme 2 (`14.762s` toplam, `11.337s` `graphical.target`, `anomalies=none`) tarihsel `14.258s` hızlı açılışı doğrularken, 9 denemede (`27.356–28.125s` toplam, `24.245–25.031s` `graphical.target`) `herolte-bluetooth=activating` durumu gözlendiği için dağılım açıkça **iki-modlu (bimodal)** karakter sergilemiştir. Kök neden incelemesi (`SPRINT_REPORTS/BLUETOOTH_ROOT_CAUSE.md`), BCM4359 `CTS` sinyalinin `0.8s` uykusundan sonra (`+0.9–1.1s`) yükselmesi nedeniyle `serial_core.c` içinde `uport->hw_stopped = 1` kilitlendiğini ve `os.close(fd)` çağrısının `tty_wait_until_sent` içinde `TimeoutStartSec=20`'ye kadar askıda kaldığını göstermiştir. Depoda çıkarılan düzeltme (`herolte-bt-attach.py` + `herolte-bluetooth.service`) statik kontroller ve `10/10` taklit birim testiyle doğrulanmıştır; canlı cihazda kurulum ve tekrarlı açılış doğrulaması henüz çalıştırılmamıştır.

### 4.2 Canlı `pardus-pure-shell` Kaynak Telemetrisi (`2026-12-25`, `COMPLETE (n = 15)`)
`scripts/s7-probe-readonly.sh --append-csv` (`n=5`, `PID 3569`) ve `scripts/s7-collect-trials.sh` (`n=10`, açılış sonrası `idle`) ile canlı cihazda her biri `10s` pencerede toplanan `results/shell_resource_trials.csv` özeti (`scripts/summarize-trials.py`):

| Metrik | n | Ortalama | Medyan | Std. Sapma (`s`) | Min | Maks | Not |
|---|---:|---:|---:|---:|---:|---:|---|
| `vm_rss_kb` | 15 | `115738.7` | `111656.0` | `15670.2` | `111500` | `172380` | `/proc/<PID>/status` (ilk açılış sonrası anlık yükseliş dahil) |
| `pss_kb` | 15 | `88142.4` | `86561.0` | `8214.3` | `80197` | `117241` | Linux 3.18 `smaps_rollup` içermediğinden `/proc/<PID>/smaps` toplamı |
| `cpu_pct` | 15 | `1.40` | `0.80` | `2.21` | `0.20` | `9.19` | 10s pencerede `/proc/<PID>/stat` |
| `soc_temp_c` | 15 | `43.3` | `45.0` | `3.5` | `39.0` | `48.0` | `therm_zone0..4` tepe değeri |

- `interaction` durumu telemetrisi **koşulmadı / kullanıcı tercihiyle atlandı** (`n = 0`). Eski taslaklarda yer alan `~27 MB` Rust RSS iddiası canlı `VmRSS` / `PSS` verisiyle çürütülmüştür.

### 4.3 Tarihsel Donanım Alt Sistemleri Kayıt Özeti (`2026-12-22`, Yeniden Koşulmadı)
- **Boşta `phoc` + `hwcomposer` CPU Yükü:** `top -H` ve `/proc/interrupts` incelemesinde `phoc` (~%41–44 CPU) ve `android.hardware.graphics.composer@2.1-service` (~%22–24 CPU) süreçlerinin `13960000.decon_f` / `14ac0000.mali` üzerinde saniyede ~60 kesme ürettiği ve `WLR_HWC_IDLE_TIME=2` denemesinin 60 Hz döngüyü durdurmadığı gözlenmiştir.
- **Plymouth & `pardus-splash`:** `plymouth 22.02.122-3` `hwcomposer` sonrası `decon_wait_for_vsync` içinde `13a10000.sysmmu` IOMMU paniğine yol açtığı için kaldırılmıştır; `pardus-splash --mode fb0 --allow-live-fb0-mmap` yalnızca `hwcomposer` etkin değilken ve `smem_len >= 29491200` korunurken `0.35s` içinde paniksiz yazmıştır.
- **Ses (`CS47L91`):** `pulseaudio 16.1` ve `pulseaudio-modules-droid-modern` (`+0x110` vs `+0x0d0` HIDL ofset uyuşmazlığı nedeniyle `SIGSEGV`) yerine Droidian `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` kuruldu; `sink.primary-out` -> `source.droid` `880 Hz` akustik geri-döngüsü (`544.768 B`, `peak=16080`, `rms=5816.7`) doğrulandı.
- **Bluetooth (`BCM4359`):** Çekirdekte `# CONFIG_BACKPORT_BT_HCIVHCI is not set` olduğundan `bluebinder` çalışmaz. `2026-12-27` (`64defc5`) tarihinde `115200` baud ROM/firmware aşamasında `CRTSCTS=False` tutan ve yalnızca `3.000.000` baud geçişinde `CRTSCTS=True` + `wait_for_cts()` açan `devices/samsung/herolte/services/herolte-bt-attach.py` canlı S7'ye kurularak **3/3 ardışık soğuk açılışta** doğrulandı (her üç açılışta ilk `HCI_Reset` ~103 ms sonra zaman aşımına uğrayıp tek retry `2.34–2.35 ms`'de yanıt verdi; `305/305` firmware komutu, BDADDR programlama, `TIOCM_CTS` `20.3 ms`, `hci0 UP RUNNING`, `bluetooth.service active`, `0` TX/RX hatası). Ek olarak 20 saniyelik canlı radyo taramasında (`bluetoothctl --timeout 20 scan on`) yakındaki **2 fiziksel Bluetooth cihazı** hatasız keşfedildi (`+887 B` RX, `+15` HCI event, `0` hata; `SPRINT_REPORTS/BLUETOOTH_TEST_RESULTS.md` Bölüm 6). Bilinen sınırlılıklar: ilk `HCI_Reset` zaman aşımı (retry ile aşılıyor), sıcak `rfkill` sonrası kurtarma (`RX=""`), ve BlueZ A2DP uç noktaları kayıtlı olsa da gerçek BT A2DP/HFP ses eşleştirme/çalma henüz test edilmedi.
- **Modem/RIL:** `ofono 1.24` + `ofono-ril-binder-plugin` (`transport=binder:name=slot1`) ile `/ril_0` (`Revision: G930FXXS8ETCA`, `Powered: true`, `SimManager Present: false`) doğrulandı; NV/EFS/rfs düğümlerine yazılmadı.

---

## 5. Kilit Ekranı, SSH, Build ve CI Güncel Durumu (`2026-12-25`)

| Alan | Sınıflandırma | Güncel Durum ve Açık Farklar |
|---|---|---|
| **Kilit Ekranı Güvenliği (`auth.rs` + `lock.rs`)** | Uygulandı ve Test Edildi (Çalışma Alanı + Canlı İkili) / Kısmen (Kompozitör) | `lock.rs` üzerindeki kimlik doğrulamasız yukarı kaydır-aç açığı kaldırıldı. `pardus-pure-core::auth` `dlopen("libpam.so.0")`, `SecretBuffer` (`write_volatile`), `0/5/15/30s` geri çekilme, `0600` atomik disk lockout persistence (`r2_9`, `lock_security.rs` `9/9` test), `KeyboardMode::Exclusive` ve `delete-event`/`unmap` koruması canlı S7'ye kuruldu (`27 Aralık`). Ancak `phoc 0.28.0` **`ext-session-lock-v1` desteklemez**. |
| **SSH Yapılandırması (`99-pardus-mobile.conf`)** | Tutarsızlık Belgelenmiş (`scripts` vs canlı `sshd -T`) | `scripts/build-pardus-mobile-rootfs.sh` (`f14d32c`) `PermitRootLogin prohibit-password`, `PasswordAuthentication no`, `passwd -l root`, `chage -d 0 pardus` yazar; ancak yerel WSL2 sysroot ve canlı S7 `sshd -T` hâlâ `permitrootlogin yes` + `passwordauthentication yes` raporlar (uzaktan erişim güvenliği için canlı cihazda körü körüne değiştirilmedi). |
| **Rootfs Betiği & Cihaz Profilleri (`devices/`)** | Uygulandı ve Test Edildi (`DRY_RUN=1`) | `scripts/build-pardus-mobile-rootfs.sh` artık ölü `shell/pardus-mobile-shell.py` kontrolü yerine `pardus-pure-*` ikililerini kurar, `devices/common/scripts/validate-device-profile.py` ile profil doğrular, `build-manifest.json` üretir ve `qemu/arm64-virt` için `DRY_RUN=1` dışında yürütmeyi engeller. |
| **GitHub Actions CI (`.github/workflows/ci.yml`)** | Uygulandı ve Güncellendi | İki iş tanımlıdır: `rust` (`cargo fmt`, `cargo clippy -- -D warnings`, `cargo test --workspace`) ve `scripts-and-profiles` (`shellcheck`, `bash -n`, `py_compile`, `validate-device-profile.py --all`, geçersiz profil reddi, `DRY_RUN=1` her iki profil + non-dry-run sanal profil engeli). |

### Kullanıcı Onayı ve Fiziksel Varlık Bekleyen Maddeler
1. **Bölüm & Flaşlama Kuralı:** `backups/`, `/dev/sda6` (`RECOVERY`), `/dev/sda14`, `/dev/sda18` (Ubuntu Touch), `EFS`, `CPEFS`, `PARAM` dokunulmadı; `/dev/sda5` (`BOOT`) flaşlanmadı.
2. **2026-12-27 Canlı S7 Doğrulama Özeti (`root@10.15.19.82`):**
   - **41+ Saat Kararlılık & `load average` Teşhisi:** Cihaz `1 day, 17:14` aralıksız ayakta kaldı (`pardus-pure-shell` `%0,3` CPU, SoC `38,0 °C`, pil `27,1 °C`). Gözlenen `load average ~5.5–6.2` değerinin gerçek CPU yükünden değil, Exynos `3.18.140` çekirdeğindeki 5 adet sürekli `TASK_UNINTERRUPTIBLE` (`D`) vendor thread'inden (`tee_irq_bh`, `tee_scheduler`, `lpeff_worker`, `exynos_hpgov`, `exynos_hp`) kaynaklandığı doğrulandı.
   - **Yeni ARM64 İkilileri + Soğuk Açılış:** PAM disk lockout persistence (`r2_9`), 15s radyo TTL önbelleği, Exynos `therm_zone*` SoC okuması ve cihaz-bağımsız `pardus-pure-settings` ile derlenen 4 ARM64 ikilisi (`902K / 517K / 389K / 389K`) ve `10-herolte-requires-attach.conf` drop-in'i S7'ye yedekli kuruldu.
   - **Ölçülen Soğuk Açılış:** `Startup finished in 2.727s (kernel) + 12.522s (userspace) = 15.249s`, `graphical.target reached after 12.497s` (`herolte-bluetooth.service`: `failed`, `bluetooth.service`: dürüstçe `inactive` — sahte-pozitif giderildi).
   - **Ölçülen Boşta Kabuk (`n=5`, `10s` pencere, `PID 3573`):** `VmRSS` `111,612 kB` (sabit), `PSS` `88,898 kB` (sabit), `CPU` `%1,30–1,60` (ort. `%1,44`), `SoC` `38–40 °C`. (15s TTL önbellek sonrası CPU'nun `%1,44` düzeyinde kalması, kalan yükün alt süreçlerden değil GTK3/Wayland çerçeve döngüsünden geldiğini doğruladı.)
   - **Otomatik Testler:** `cargo test --workspace` (`32/32`), `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `test_validate_device_profile.py` (`14/14`, `SOURCE_DATE_EPOCH` + `SHA-256` deterministik manifest dahil) ve `test_herolte_bt_attach.py` (`10/10`) geçti.
3. **Fiziksel Varlık / Donanım Bekleyenler:** Sıcak `rfkill` sonrası `BCM4359` kurtarma (`3/3` soğuk açılış ve canlı tarama doğrulandı), fiziksel tuş basımları (`gpio_keys`/`sec_touchkey`), `mem` derin uyku, eğim/pusula, 3.5 mm kulaklık, BT A2DP/HFP ses eşleştirme/çalma ve fiziksel SIM ile arama/SMS/mobil veri.
