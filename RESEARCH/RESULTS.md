# Bulgular ve Deneysel Kanıt Dökümü (`RESEARCH/RESULTS.md`)

> **Bilimsel Dürüstlük İlkesi:** Bu belgede yer alan tüm bulgular, doğrulama ortamı ve kanıt düzeyine göre dört kesin kategoriye ayrılmıştır: **(1) Otomatik Yazılım ve İnşa Doğrulamaları**, **(2) Canlı Galaxy S7 Salt-Okunur Telemetrisi**, **(3) Arşivlenmiş Tek-Nokta Ön Bulgular (`n=1`)** ve **(4) Bekleyen / Henüz Yürütülmemiş Deneyler**. Hiçbir CSV satırı veya deney çıktısı üretilmemiştir/uydurulmamıştır.

---

## 1. Kategori A — Doğrulanmış Otomatik Yazılım ve İnşa Testleri (WSL2 / CI)

Aşağıdaki kontroller güncel `research/2204a-readiness` dalında doğrudan çalıştırılarak doğrulanmıştır:

| Kontrol | Komut / Kapsam | Sonuç | Kanıt Özeti |
|---|---|---|---|
| **Rust Çalışma Alanı Testleri** | `cargo test --workspace` | **28 / 28 Geçti** (Çıkış `0`) | `pardus-pure-calc` birim (`1/1`), `pardus-pure-core` birim (`8/8`; `auth::tests` `4/4` dahil), `gate2_regressions` (`7/7`), **`lock_security` (`8/8`)**, `redesign_acceptance` (`4/4`) |
| **Kilit Güvenliği Sözleşme Testleri** | `cargo test -p pardus-pure-core --test lock_security` | **8 / 8 Geçti** | Doğru parola ile açma (`r2_1`), yanlış parolada kilitli kalma (`r2_2`), boş kimlik bilgisinin PAM öncesi reddi (`r2_3`), `libpam.so.0` yokluğunda fail-closed (`r2_4`), servis hatasında fail-closed (`r2_5`), `5s -> 15s -> 30s` tavanlı bekleme ve DoS olmaması (`r2_6`), `SecretBuffer` bellek sıfırlama ve `[REDACTED]` maskelemesi (`r2_7`), `lock.rs`/`main.rs` kaydırma atlama yasağı + `KeyboardMode::Exclusive` + `ext-session-lock-v1` belgelemesi (`r2_8`) |
| **Rust Biçim & Statik Analiz** | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` | **Geçti** (`0` uyarı) | Tüm 5 crate uyarısız derlenmektedir |
| **ARM64 Sürüm Çapraz Derleme** | `bash scripts/build-rust-arm64.sh` (`/home/gemini/pardus23-mobile-build/rootfs` sysroot) | **Geçti** (`4/4` ikili) | `pardus-pure-shell`: **922,576 B**; `pardus-pure-settings`: **529,344 B**; `pardus-pure-files`: **398,264 B**; `pardus-pure-calc`: **398,264 B** |
| **Cihaz Profili Doğrulaması (Pozitif & Negatif)** | `python3 devices/common/scripts/validate-device-profile.py --all` + bozuk profil testleri | **Geçti** | `samsung/herolte` ve `qemu/arm64-virt` (`schema_version: "1.0"`) `[OK]`; `ssh_permit_root_login: "yes"` ve `width_px: 0` içeren negatif test profilleri sıfır-dışı çıkışla reddedildi |
| **Kök Dosya Sistemi Kuru-Çalıştırma (`herolte`)** | `DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh` | **Geçti** (Çıkış `0`) | `4/4` Rust ikilisini tespit etti, eksik 2 harici firmware/overlay öğesini (`vendor.img`, `halium-overlay`) ve `camera [BLOCKED]` durumunu raporladı, kimlik bilgisiz `build-manifest.json` üretti |
| **Kök Dosya Sistemi Kuru-Çalıştırma (`qemu/arm64-virt`)** | `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` | **Geçti** (Çıkış `0`); Kuru-çalıştırma dışı çağrı **Reddedildi** (Çıkış `1`) | `virtual-experimental` profili altında `9` donanım özelliğini `[UNSUPPORTED]` olarak bildirdi; `DRY_RUN=1` olmadan çalıştırıldığında `herolte` chroot adımlarına girmeden güvenli biçimde başarısız oldu |
| **Betik Sözdizimi & İstatistik Aracı** | `shellcheck -S warning scripts/*.sh`, `bash -n scripts/*.sh`, `py_compile`, `python3 scripts/summarize-trials.py` | **Geçti** (Çıkış `0`) | Tüm kabuk ve Python betikleri uyarısız doğrulandı |

---

## 2. Kategori B — Canlı Galaxy S7 (`herolte`) Deneysel Telemetrisi (`boot_trials.csv` n = 10 & `shell_resource_trials.csv` n = 15)

2026-12-25 tarihinde USB RNDIS (`root@10.15.19.82`) üzerinden canlı cihazda salt-okunur örneklemeler ve kullanıcı onaylı `n = 10` yeniden başlatma denemesi yürütülmüştür (`scripts/summarize-trials.py` ile özetlenmiştir):

### 2.1 Onaylı Soğuk Açılış / Yeniden Başlatma Serisi (`results/boot_trials.csv`, `COMPLETE (n = 10)`)
`CONFIRM_REBOOT=YES bash scripts/s7-collect-trials.sh --approve-reboot --trials 10` protokolüyle `10` bağımsız `ssh-reboot` döngüsü (`2026-12-25T15:21:35Z`–`15:31:06Z`) kaydedilmiştir:

| Ölçüt | Birim | `n` | Ortalama | Medyan | Std. Sapma ($s$) | Min | Maks | Not |
|---|---|---:|---:|---:|---:|---:|---:|---|
| Çekirdek Süresi (`kernel_s`) | sn | 10 | **2.744** | 2.737 | **0.033** | 2.695 | 2.812 | Yüksek kararlılık |
| Kullanıcı Alanı (`userspace_s`) | sn | 10 | **23.544** | 24.733 | 4.054 | 12.024 | 25.379 | Çift-tepe dağılım |
| Grafik Hedef (`graphical_target_s`) | sn | 10 | **23.182** | 24.413 | 4.168 | 11.337 | 25.031 | `systemd-analyze` |
| Toplam Açılış (`total_s`) | sn | 10 | **26.288** | **27.474** | **4.056** | **14.762** | **28.125** | Çekirdek + kullanıcı alanı |
| Başarısız Birimler (`failed_units`) | adet | 10 | **0.00** | 0.00 | 0.00 | 0.00 | 0.00 | Tüm 10 denemede `0` hata |

> **İki Modlu (Bimodal) Açılış ve `herolte-bluetooth` Gözlemi:** Denemeler iki belirgin kümeye ayrılmıştır: Deneme 2 (`14.762s` toplam; `graphical.target = 11.337s`, `anomalies=none`) hızlı açılırken, diğer `9` deneme (`1, 3–10`) `27.356–28.125s` toplam (`graphical.target = 24.245–25.031s`) aralığında toplanmış ve örnekleme anında `herolte-bluetooth=activating` durumu (`rows_with_anomalies = 9`) gözlenmiştir. Bu bulgu, eski tekil `14.258s` değerinin neden tek başına genellenemeyeceğini nicel olarak kanıtlamaktadır.

### 2.2 `pardus-pure-shell` Kaynak Kullanımı (`results/shell_resource_trials.csv`, `COMPLETE (n = 15)` `idle` örneği)
Canlı `/usr/bin/pardus-pure-shell` süreçleri (`5` başlangıç canlı örneği `PID 3569` + `10` açılış-sonrası örnek `PID 3563–3577`) üzerinde `10` saniyelik `idle` pencereleri ölçülmüş ve `scripts/summarize-trials.py` ile özetlenmiştir (`interaction` durumu kullanıcı tercihiyle çalıştırılmamıştır):

| Ölçüt | Birim | `n` | Ortalama | Medyan | Std. Sapma ($s$) | Min | Maks | Ölçüm Yöntemi / Not |
|---|---|---:|---:|---:|---:|---:|---:|---|
| Örnekleme Penceresi (`sample_duration_s`) | sn | 15 | 10.0 | 10.0 | 0.0 | 10.0 | 10.0 | Sabit `10s` pencere |
| Fiziksel Bellek (`vm_rss_kb`) | kB | 15 | **115,738.7** | **111,656.0** | 15,670.2 | **111,500.0** | **172,380.0** | `/proc/<pid>/status` (`~109–168 MiB`) |
| Orantılı Küme Boyutu (`pss_kb`) | kB | 15 | **88,142.4** | **86,561.0** | 8,214.3 | **80,197.0** | **117,241.0** | `/proc/<pid>/smaps` toplamı |
| Boşta CPU (`cpu_pct`) | % | 15 | **1.40** | **0.80** | 2.21 | **0.20** | **9.19** | `/proc/<pid>/stat` / `/proc/uptime` |
| SoC Sıcaklığı (`soc_temp_c`) | °C | 15 | **43.3** | 45.0 | 3.5 | **39.0** | **48.0** | `therm_zone0..4` (`thermal_zone1..5`) azamisi |

> **Açılış-Sonrası Isınma Uç Değeri ve CPU Yorumu:** Açılış-sonrası ilk örnekte (`trial_number=6`, `post-boot-trial-1`, `PID 3570`) oturum başlangıç ısınması nedeniyle `VmRSS = 172,380 kB`, `PSS = 117,241 kB` ve `CPU = %9,19` uç değeri gözlenmiştir. Kalan `14` kararlı-durum `idle` örneğinde `VmRSS` `111,500–112,172 kB`, `CPU` ise `%0,20–%1,60` aralığında kalmıştır; kararlı durumdaki periyodik CPU etkinliği `crates/pardus-pure-core/src/system.rs:70-125` içindeki `collect_status()` işlevinin 5 saniyede bir `nmcli`/`bluetoothctl` alt süreçleri başlatmasından kaynaklanmaktadır.

### 2.3 Sistem, SSH ve Wayland Durum Bulguları (Salt-Okunur)
- **Çekirdek ve Servisler:** `Linux pardus-mobile 3.18.140-g71309f857e27-dirty aarch64`, tüm `10` açılışta `systemctl --failed = 0`. `pardus-mobile`, `android-mount`, `lxc@android`, `android-service@hwcomposer`, `bluetooth`, `ofono`, `ssh`, `usb-tethering` etkin; `herolte-bluetooth` ise `10` denemenin `9`'unda açılış sonrası örnekleme anında `activating` durumunda gözlenmiştir.
- **Canlı `sshd -T` vs. İnşa Betiği Ayrımı:** `scripts/build-pardus-mobile-rootfs.sh` güncel olarak `PermitRootLogin prohibit-password` ve `PasswordAuthentication no` yazsa da, canlı cihazdaki `/etc/ssh/sshd_config.d/99-pardus-mobile.conf` ve `sshd -T` çıktısı **`permitrootlogin yes`** ve **`passwordauthentication yes`** döndürmüştür (canlı cihaza SSH bağlantısı kesilme riskine karşı izinsiz yazma yapılmamıştır).
- **Canlı Wayland (`wayland-0`) Protokolleri:** Canlı oturum sorgusu `zwlr_layer_shell_v1` ve `zwlr_foreign_toplevel_manager_v1` protokollerinin varlığını, buna karşılık **`ext-session-lock-v1`** ve **`wlr-session-lock-v1`** protokollerinin **yokluğunu** doğrulamıştır.

---

## 3. Kategori C — Önceki Taslak İddiaların Çürütülmesi ve Düzeltilmesi

İlk taslak belge (`tubitak_2204a_pardus_mobile_rapor.md`) ile canlı ölçüm/kod denetimi arasındaki farklar aşağıda şeffaf biçimde düzeltilmiştir:

| İddia (İlk Taslak) | Gerçek / Ölçülen Bulgu | Sonuç |
|---|---|---|
| Rust kabuk bellek ayak izi **`~27 MB` RSS** | `n = 15` canlı ölçümde `VmRSS` ortalama **`115,738.7 kB`** (medyan `111,656.0 kB`, aralık `111,500–172,380 kB`); ortalama `PSS` **`88,142.4 kB`** (medyan `86,561.0 kB`, aralık `80,197–117,241 kB`) | **`~27 MB` iddiası ampirik olarak çürütüldü ve geçersiz kılındı** |
| İşlemci (SoC) boşta sıcaklığı **`30,0 – 32,2 °C`** | `thermal_zone0` (`max77854-fuelgauge`) `31.2 °C`, `battery` `31.3 °C`; gerçek Exynos SoC bölgeleri (`therm_zone0..4`, `n=15`) ortalama **`43.3 °C`** (aralık `39.0–48.0 °C`) | İlk taslak yakıt ölçer/pil sensörünü SoC ile karıştırmıştı; düzeltildi |
| Yeni kabuk boşta CPU **`%0,0 – %0,5`** | `%3,2 -> %0,0` ölçümü silinen Python kabuğuna aitti; canlı `pardus-pure-shell` (`n=15`) ortalaması **`%1,40`**, medyan **`%0,80`** (`%0,20–%9,19`; `Trial 6` ısınma uç değeri hariç `%0,20–%1,60`) | Eski Python verisi ile mevcut Rust ikilisi birbirinden ayrıldı |
| Grafik açılış **`14,26 sn (%78,2 iyileşme)`** | Onaylı `n = 10` seride `graphical_target_s` ortalama **`23.182s`** (medyan `24.413s`, min `11.337s`, maks `25.031s`), toplam açılış ortalama **`26.288s`** (medyan `27.474s`, std `4.056s`, iki modlu: `14.762s` vs `27.36–28.13s`) | Tekil `14.26s` değerinin genellenemeyeceği `n = 10` dağılımıyla kanıtlandı |
| Kilit ekranı doğrulandı (`Kilidi Aç`) | Denetim öncesi `lock.rs` parolasız yukarı kaydırma ile açılıyordu | Faz 2'de PAM + `SecretBuffer` + hız sınırlama ile düzeltildi (canlı cihaza dağıtım beklemede) |
| Kişisel depo bağlantısı kaynakçada yer alıyordu | Kör hakemlik ihlali riski | Tüm rapor/ek belgelerden çıkarıldı |

*(Not: Önceki donanım/altyapı doğrulamalarından `bluebinder` timeout drop-in'i, `pardus-splash` `0.35s` korumalı `fb0` yazımı, PulseAudio `880 Hz` akustik geri-döngü kaydı `peak=16080, rms=5816.7`, `BCM4359` `hci0` taraması, `oFono /ril_0` arayüzü ve `squeekboard tr/tr+f` Türkçe Q/F klavye kanıtları geçerli tek-örnek/işlevsel kanıtlar olarak korunmaktadır.)*

---

## 4. Kategori D — Bekleyen ve Henüz Yürütülmemiş Deneyler

| Deney / Doğrulama | Durum | Eksik Koşul / Gerekçe |
|---|---|---|
| **Çoklu Soğuk Açılış İstatistikleri (`results/boot_trials.csv`)** | **Tamamlandı (`COMPLETE`, `n = 10`)** | Kullanıcı onaylı `10` `ssh-reboot` denemesi tamamlandı (yukarıda Bölüm 2.1'de raporlanmıştır); `interaction` durumu hariç tutulmuştur |
| **Etkileşimli (`interaction`) Kabuk Kaynak Ölçümü** | **Çalıştırılmadı / Kullanıcı Tercihiyle Atlandı (`n = 0`)** | Yalnızca `n = 15` `idle` örneği toplanmıştır; aktif çekmece/gölge/son-uygulamalar etkileşimi sırasında canlı operatör ölçümü bilinçli olarak yürütülmemiştir |
| **Canlı Cihazda Faz 2 PAM Kilit İkilisi Doğrulaması** | **Beklemede** | Güncel `aarch64` ikilisi (`922,576 B`) derlenmiştir, ancak canlı cihazdaki `/usr/bin/pardus-pure-shell` (`857,040 B`) güncellenip canlı PAM giriş/yanlış-parola testi henüz çalıştırılmamıştır |
| **Canlı `qemu/arm64-virt` Önyükleme Testi** | **Yürütülmedi (Harici Artefakt Eksik)** | WSL2 üzerinde `qemu-system-aarch64 10.2.1` ve `QEMU_EFI.fd` mevcuttur, ancak sysroot `boot/` dizini boş olduğu için bağımsız `virt` çekirdek/initrd/disk imajı yoktur |
| **Tam Telefon & Çevre Birimi Testleri** | **Test Edilmedi / Kısmen** | Fiziksel SIM arama/SMS/mobil veri, BT A2DP/HFP eşleştirme, 3.5 mm kulaklık, `mem` derin uyku/uyanma, kamera (`fimc-is2` `0600` kilitli), GPS, NFC, parmak izi |
