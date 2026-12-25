# Araştırma Yöntemi ve Sistem Mimarisi (`RESEARCH/METHODOLOGY.md`)

> **Belge Kapsamı:** Bu belge, `pardus-mobile-herolte` projesinde uygulanan sistem mimarisini, kök neden analiz yöntemini, kilit ekranı PAM/Wayland güvenlik tasarımını, modüler cihaz profili soyutlamasını ve ampirik ölçüm protokolünü tekrarlanabilir biçimde açıklar.

---

## 1. Hedef Donanım ve Depolama Güvenliği

Doğrulama donanımı olarak 2016 model tek bir fiziksel cihaz (**`N = 1`**, Samsung Galaxy S7 `SM-G930F` / `herolte`, Exynos 8890 64-bit ARMv8 SoC, ARM Mali-T880 MP12 GPU, 1440×2560 AMOLED ekran, 4 GB LPDDR4 RAM) kullanılmıştır.

Deneysel veri bütünlüğünü ve cihaz kurtarılabilirliğini korumak için şu depolama izolasyonu uygulanmıştır:
- **Çıkarılabilir Kök Dosya Sistemi:** Pardus 23 (`yirmiuc`, `arm64`) kök dosya sistemi ve kullanıcı verisi (`/var/lib/pardus-userdata`) microSD karttaki `/dev/mmcblk0p3` bölümüne yerleştirilmiştir.
- **Dahili Depolama Koruması:** Cihazın dahili UFS bölümlerine (`EFS` / `CPEFS` IMEI/kalibrasyon alanı, `PARAM`, `/dev/sda6` `RECOVERY`, `/dev/sda14`, `/dev/sda18` Ubuntu Touch) yazma yapılmamıştır. `/dev/sda5` (`BOOT`) üzerinde mevcut Halium-11 çekirdeği (`Linux 3.18.140`) değiştirilmeden korunmuştur.

---

## 2. Dört Katmanlı Sistem Mimarisi

```text
+-----------------------------------------------------------------------+
| 4. ÖZGÜN MOBİL ARAYÜZ & UYGULAMALAR                                   |
|    - pardus-pure-shell (Rust + GTK3 + gtk-layer-shell 0.8)            |
|      Modüller: home, drawer, shade, recents, lock, nav (+ PAM auth)   |
|    - Yardımcı Uygulamalar (Rust + GTK4 0.7): settings, files, calc    |
|    - scripts/pardus-splash.py (fb0 mmap & GTK3 Wayland geçişi)        |
+-----------------------------------------------------------------------+
                                   | Wayland / Layer-Shell / D-Bus / PAM
+-----------------------------------------------------------------------+
| 3. WAYLAND GÖRÜNTÜ BİRLEŞTİRİCİ (COMPOSITOR)                          |
|    - phoc 0.28.0 + libwlroots7d 0.12.0 (hwcomposer arka ucu, 60 Hz)   |
|    - Desteklenen protokoller: zwlr_layer_shell_v1,                    |
|      zwlr_foreign_toplevel_manager_v1 (ext-session-lock-v1 YOK)       |
+-----------------------------------------------------------------------+
                                   | systemd / libhybris / Unix soketleri
+-----------------------------------------------------------------------+
| 2. PARDUS 23 (ARM64) + DROİDİAN UYUMLULUK KULLANICI ALANI             |
|    - Debian 12 bookworm tabanı, systemd 252, APT pinleme (öncelik 900)|
|    - PulseAudio 14.2 (jb2q), BlueZ 5.66, oFono 1.24, Squeekboard 1.21 |
+-----------------------------------------------------------------------+
                                   | Halium LXC (/var/lib/lxc/android)
+-----------------------------------------------------------------------+
| 1. ÇEKİRDEK VE DONANIM SOYUTLAMA KATMANI                              |
|    - Üretici Linux 3.18.140 + Android 11 Vendor HAL + herolte-bt-attach|
+-----------------------------------------------------------------------+
```

### Özgün Katkıların Mevcut Açık Kaynak Temelinden Ayrımı
- **Mevcut Upstream Temel:** Linux 3.18.140 çekirdeği, Halium-11 LXC konteyner modeli, Pardus 23 `yirmiuc` ARM64 depoları, Droidian `bookworm` paketleri (`libhybris`, `phoc`, `pulseaudio 14.2`, `ofono 1.24`), `squeekboard` motoru.
- **Bu Projenin Özgün Mühendislik Katkıları:**
  1. Tekrarlanabilir Pardus 23 + Halium-11 `arm64` kök dosya sistemi inşa betiği (`scripts/build-pardus-mobile-rootfs.sh`) ve donanım/servis kök-neden çözümleri.
  2. Modüler Rust çalışma alanı (`pardus-pure-core`, GTK3 `pardus-pure-shell`, GTK4 `pardus-pure-{settings,files,calc}`).
  3. `libpam0g-dev` gerektirmeyen `dlopen("libpam.so.0")` tabanlı kilit doğrulama altyapısı (`crates/pardus-pure-core/src/auth.rs`).
  4. Versiyonlu cihaz profili mimarisi (`devices/common/schemas/device-profile.schema.json` v`1.0`, doğrulayıcı ve manifest üreteci).
  5. İstatistiksel doğrulamalı cihaz ölçüm ve özetleme araçları (`scripts/s7-probe-readonly.sh`, `scripts/s7-collect-trials.sh`, `scripts/summarize-trials.py`).

---

## 3. Donanım ve Sistem Uyumsuzluğu Kök Neden Analiz Yöntemi

Her sistem arızası **İlk Belirti → Teşhis Kaynağı → Mühendislik Müdahalesi → Doğrulama → Kalan Sınırlılık** döngüsüyle ele alınmıştır:

1. **`bluebinder.service` 60 sn Açılış Kilidi:** `systemd-analyze` ve `systemctl list-jobs` ile `mount-android.sh` betiğinin Bluetooth HAL `.rc` dosyasını `/dev/null` ile maskelemesine rağmen `bluebinder`'ın her açılışta 60 sn zaman aşımına düştüğü saptandı. `bluebinder.service.d/10-herolte-boot.conf` içine `ConditionFileNotEmpty` eklenerek servis maskeli durumda temizce atlandı.
2. **`decon_f` / `13a10000.sysmmu` IOMMU Çekirdek Paniği:** `/var/lib/systemd/pstore/dmesg-ramoops-0.enc.z` kaydından, `hwcomposer` etkinleşip `fb0` sanal boyutunu küçülttükten sonra `FBIOPAN_DISPLAY` çağrısının `13a10000.sysmmu` (irq-225) paniği ürettiği saptandı. `plymouth` kaldırıldı ve yalnızca `hwcomposer` pasifken ve `smem_len >= 29491200` koşulu sağlanırken `fb0` `mmap` yazan `scripts/pardus-splash.py` geliştirildi.
3. **PulseAudio Sürüm ve ABI Ofset Uyuşmazlığı (`+0x0d0`):** Çekirdek dökümünde (`SIGSEGV`, `pc=0x0`) `pulseaudio-modules-droid-modern` paketinin `open_output_stream` işaretçisini `+0x110` ofsetinden okuduğu, cihazdaki `audio.hidl_compat.default.so` kütüphanesinin ise `+0x0d0` kullandığı tespit edildi. APT pinleme (`99-pardus-halium.pref`) ile `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` kuruldu.
4. **BCM4359 Bluetooth UART Akış Kontrolü:** `/proc/config.gz` içinde `CONFIG_BACKPORT_BT_HCIVHCI` kapalı olduğu ve standart `hciattach`/`btattach` araçlarının ilk `HCI_Reset` öncesi donanım akış kontrolünü (`CRTSCTS`) açmadığı saptandı. `/dev/ttySAC1` üzerinde `115200` + `CRTSCTS` ile `bcm4359C0_semco.hcd` yükleyip `3000000 baud` `N_HCI` hattına geçen `herolte-bt-attach` betiği yazıldı.
5. **Sensör Başlatma Yarışı (`sensorfwd` / `iio-sensor-proxy`):** `iio-sensor-proxy`'nin `sensorfwd` Hybris eklentisinden önce başlaması `20-wait-sensorfwd-hybris.conf` drop-in'i ile giderildi.

---

## 4. Kilit Ekranı Güvenlik ve PAM Kimlik Doğrulama Yöntemi (Faz 2)

Denetim aşamasında `crates/pardus-pure-shell/src/lock.rs` içinde yukarı kaydırma hareketinin (`dy < -80.0`) herhangi bir parola doğrulaması olmadan `lock_win.hide()` ve `lock_visible = false` çağırdığı kritik güvenlik açığı olarak saptandı. Bunu gidermek için şu mimari uygulandı:

1. **Çekirdek Kimlik Doğrulama Katmanı (`crates/pardus-pure-core/src/auth.rs`):**
   - **Sıfırlanabilir Gizli Tampon (`SecretBuffer`):** `clear()` ve `Drop` çağrılarında yalnızca `Vec::len` değil tüm ayrılmış kapasite (`capacity()`) `std::ptr::write_volatile` ve `compiler_fence(Ordering::SeqCst)` ile sıfırlanır; `fmt::Debug` çıktısı `SecretBuffer([REDACTED])` olarak maskelenir.
   - **Derleme Bağımlılıksız Linux-PAM Yükleyici (`LinuxPamBackend`):** Hem WSL2 ana makinesinde hem de ARM64 sysroot'ta `libpam0g-dev` (`pam_appl.h` / `libpam.so`) bulunmadığı için `libc::dlopen("libpam.so.0", RTLD_NOW)` ile `LIBPAM_1.0` sembolleri (`pam_start`, `pam_authenticate`, `pam_acct_mgmt`, `pam_end`, `pam_strerror`) çalışma zamanında çözülür. Boş kullanıcı adı veya boş parola `pam_authenticate` çağrılmadan `EmptyCredentials` olarak reddedilir (`nullok` sızıntısı önlenir); `libpam.so.0` yoksa güvenli biçimde `PamUnavailable` (fail-closed) döner. Etkin kullanıcı `geteuid()` + `getpwuid_r` ile çözülür; hedef sysroot'ta setgid-`shadow` `/sbin/unix_chkpwd` (`-rwxr-sr-x`) bulunduğu için `User=pardus` (UID 1000) kendi parolasını doğrulayabilir.
   - **Sınırlı Hız Sınırlama Durum Makinesi (`LockController<B: AuthBackend>`):** Kalıcı kilitlenme (DoS) oluşturmadan kaba kuvvet denemelerini yavaşlatmak için basamaklı bekleme uygular: 1–3 hatalı deneme `0s`, 4–5 `5s`, 6–7 `15s`, `>= 8` en fazla `30s` tavanı. `lock()` çağrısı etkin bekleme sayacını sıfırlamaz; `PamUnavailable` ve `ServiceError` durumlarında daima kilitli kalır (fail-closed).
2. **GTK3 Kabuk Entegrasyonu (`crates/pardus-pure-shell/src/lock.rs`, `main.rs`):**
   - `lock_win`, `Layer::Overlay` ve `KeyboardMode::Exclusive` ile yapılandırılır.
   - `gtk::Stack` iki sayfaya ayrılmıştır: `"clock"` (saat ve yukarı kaydırma daveti) ve `"auth"` (parola giriş alanı, durum etiketi, `"Giriş"` / `"Geri"` düğmeleri). Yukarı kaydırma artık kilidi açmaz; yalnızca `"auth"` sayfasına geçer ve sanal klavyeyi açar.
   - `LinuxPamBackend::authenticate`, `pam_faildelay` gecikmesinin (~2–3 sn) GTK3 ana döngüsünü dondurmaması için `std::thread::spawn` üzerinde çalışır ve sonucu `std::sync::mpsc` + `glib::timeout_add_local` ile arayüze iletir.
   - `delete-event` (`glib::Propagation::Stop`), `unmap` (kilitliyken yeniden `show_all()`), `main.rs` `connect_hide` koruma kontrolleri ve `8` otomatik güvenlik testi (`crates/pardus-pure-core/tests/lock_security.rs`) eklenmiştir.
3. **Compositor Sınırlarının Dürüst Konumlandırılması:** Sysroot ve canlı cihazdaki `phoc 0.28.0` / `libwlroots7d 0.12.0` ikililerinde `ext-session-lock-v1` ve `wlr-session-lock-v1` protokollerinin bulunmadığı `strings` ve canlı `wayland-0` incelemesiyle doğrulanmıştır. Bu nedenle mevcut tasarım, **gerçek PAM doğrulamalı kabuk/uygulama katmanı kilit koruması** olarak tanımlanır; compositor düzeyinde oturum kilidi yalıtımı sağlamadığı açıkça belgelenir.

---

## 5. Modüler Cihaz Profili ve İnşa Entegrasyonu (Faz 4–5)

`scripts/build-pardus-mobile-rootfs.sh` içindeki donanıma gömülü varsayımları ayrıştırmak ve silinen `shell/pardus-mobile-shell.py` referansını düzeltmek için şu yapı tasarlanmıştır:
- **Şema (`devices/common/schemas/device-profile.schema.json`, `schema_version: "1.0"`):** `device`, `boot`, `display`, `security`, `features`, `firmware`, `services` alanlarını zorunlu kılar; `ssh_permit_root_login: "yes"` değerini veya sıfır/negatif ekran ölçülerini reddeder.
- **Doğrulayıcı ve Manifest Üreteci (`devices/common/scripts/{validate-device-profile.py,render-build-manifest.py}`):** Yalnızca Python standart kütüphanesi + `PyYAML` kullanır. Üretilen `build-manifest.json` yalnızca profil kimliği, mimari, destek düzeyi, Rust ikilileri, eksik firmware ve desteklenmeyen özellikleri içerir; kesinlikle parola/anahtar barındırmaz.
- **Profiller:** `devices/samsung/herolte/device.yaml` (`support_tier: physical-prototype`) ve `devices/qemu/arm64-virt/device.yaml` (`support_tier: virtual-experimental`).
- **İnşa Betiği Korumaları:** `build-pardus-mobile-rootfs.sh`, adım `[0/6]`'da profili doğrular; `support_tier != physical-prototype` iken `DRY_RUN=1` verilmezse `herolte` chroot adımlarını çalıştırmadan temiz hata ile durur; adım `[5/6]`'da `aarch64` Rust ikililerini (`pardus-pure-shell`, `pardus-pure-settings`, `pardus-pure-files`, `pardus-pure-calc`) kurar ve `/usr/bin/pardus-mobile-shell` sembolik bağlantısını sağlar.

---

## 6. Ampirik Ölçüm ve İstatistiksel Özetleme Protokolü (Faz 6)

`results/measurement_methodology.md` kapsamında iki ayrı ölçüm aracı geliştirilmiştir:
1. **`scripts/s7-probe-readonly.sh` (Salt-Okunur Canlı Örnekleme):**
   - Uzak komutları `LC_ALL=C` altında çalıştırır.
   - Linux `comm` alanının 15 baytlık kesme sınırı (`pardus-pure-she`) nedeniyle süreci `pgrep -f '/usr/bin/pardus-pure-shell'` ile bulur.
   - Bellek: `VmRSS` değerini `/proc/<PID>/status` üzerinden okur; Linux `3.18.140` çekirdeğinde `/proc/<PID>/smaps_rollup` bulunmadığı için `/proc/<PID>/smaps` içindeki tüm `^Pss:` satırlarını toplar (`pss_source=smaps`).
   - CPU: Sabit `SAMPLE_DURATION_S` (varsayılan `10` sn) aralığında `/proc/<PID>/stat` (`utime + stime`) ve `/proc/uptime` farklarından `CLK_TCK` (`100`) kullanarak Irix-modu CPU yüzdesini hesaplar.
   - Sıcaklık: `thermal_zone0` (`max77854-fuelgauge`) yerine Exynos SoC bölgeleri olan `therm_zone0..4` (`thermal_zone1..5`) azamisini `soc_temp_c` olarak kaydeder.
- **Ölçüm Kapsamı ve Durumu (`2026-12-25`):** Onaylı `n = 10` yeniden başlatma denemesi (`results/boot_trials.csv`) ve `n = 15` `idle` `pardus-pure-shell` kaynak örneği (`results/shell_resource_trials.csv`) tamamlanmıştır (`COMPLETE`). `interaction` durumu ölçümleri kullanıcı tercihiyle atlanmıştır / çalıştırılmamıştır.
- **`scripts/s7-collect-trials.sh` ve `scripts/summarize-trials.py`:**
   - Yeniden başlatma betiği yalnızca `--approve-reboot` ve `CONFIRM_REBOOT=YES` çift kilidiyle çalışır; `boot_id` değişimini ve `graphical.target` etkinliğini doğrular.
   - `summarize-trials.py` eksik satır üretmeden yalnızca geçerli CSV satırları üzerinden `n`, ortalama, medyan, örneklem standart sapması (`ddof=1`, `n >= 2`), `min` ve `max` hesaplar; `n = 0` ise `PENDING`, `n >= 10` ise `COMPLETE` raporlar.
