# Doğrulama ve Test Matrisi (`docs/TESTING.md`)

Bu belge; projedeki doğrulama katmanlarını **Otomatik (Automated)**, **Sanal Cihaz (Virtual-Device)**, **Fiziksel Cihaz (Physical-Device)**, **Manuel (Manual)** ve **Test Edilmemiş / Bekleyen (Untested / Pending)** olarak ayırır. Kesin çalıştırma çıktıları ve dönüş kodları `TESTING/TEST_REPORT.md` içinde kayıt altına alınır.

---

## 1. Otomatik Testler ve Statik Kontroller (`Automated`)

### 1.1 Rust Çalışma Alanı (`28` Test)
Çalışma alanında (`crates/pardus-pure-*`) 5 test grubunda toplam **28** test tanımlıdır:

| Paket / Test Takımı | Adet | Kapsam |
|---|---:|---|
| `pardus-pure-calc` (birim) | 1 | `calc_evaluates_basic_ops` |
| `pardus-pure-core` (birim) | 8 | `apps` (1), `auth` (4: `current_username`, `linux_pam_backend`, `lock_controller`, `secret_buffer`), `icons` (1), `system` (1), `theme` (1) |
| `pardus-pure-core/tests/lock_security.rs` | 8 | R2 kilit güvenliği: doğru/hatalı/boş kimlik, PAM yok (`PamUnavailable`), servis hatası (`ServiceError`), `0/5/15/30s` geri çekilme ve kalıcı DoS olmaksızın kurtarma, `SecretBuffer` bellek sıfırlama ve `[REDACTED]`, `lock.rs`/`main.rs` statik baypas & `KeyboardMode::Exclusive` & `delete-event`/`unmap` kontrolleri |
| `pardus-pure-core/tests/gate2_regressions.rs` | 7 | `48px` dokunmatik hedef, `home_win` katman kurtarma, Türkçe büyük/küçük harf, kilit sırasında `top_win`/`nav_win` gizleme, `nav` basılı tutma, `shade` sürükleme/iptal |
| `pardus-pure-core/tests/redesign_acceptance.rs` | 4 | Modül ayrımı, simge ve Wayland ID sözleşmeleri, CSS dokunmatik hedefleri |

Komutlar:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### 1.2 Betik, Sözdizimi ve Profil Doğrulama Komutları
```bash
shellcheck -S warning scripts/build-pardus-mobile-rootfs.sh scripts/build-rust-arm64.sh
bash -n scripts/build-pardus-mobile-rootfs.sh scripts/build-rust-arm64.sh
find scripts devices -name '*.py' -print0 | xargs -0 python3 -B -m py_compile
python3 devices/common/scripts/validate-device-profile.py --all
systemd-analyze verify devices/samsung/herolte/services/herolte-bluetooth.service
```
*(Not: `scripts/s7-collect-trials.sh` ve `scripts/s7-probe-readonly.sh` CRLF satır sonları nedeniyle `shellcheck`/`bash -n` üzerinde sıfır-dışı çıkış verir; ayrıca `systemd-analyze verify` WSL2 DrvFs izin uyarıları ve hedef `/usr/local/bin/herolte-bt-attach` ikilisinin konak `/` üzerinde değil `$ROOTFS` içinde yer alması nedeniyle çıkış `1` verir. Ayrıntılar için `SPRINT_REPORTS/BLUETOOTH_TEST_RESULTS.md` dosyasına bakın.)*
Negatif doğrulama (geçersiz profiller sıfır dışı çıkışla reddedilmelidir):
- `ssh_permit_root_login: "yes"` içeren profil -> reddedilir.
- `width_px: 0` içeren profil -> reddedilir.

Bu kontrollerin tamamı `.github/workflows/ci.yml` içinde `ubuntu-latest` üzerinde otomatikleştirilmiştir.

### 1.3 `herolte` Bluetooth Servis Birim ve Regresyon Testleri (`10` Taklit Test)
`devices/samsung/herolte/services/test_herolte_bt_attach.py`, gerçek `/dev/ttySAC1` veya BCM4359 donanımı olmadan `os`, `fcntl`, `termios`, `select`, `socket`, `signal` ve sysfs çağrılarını taklit ederek `herolte-bt-attach.py` ve `herolte-bluetooth.service` sözleşmelerini doğrular (`10/10` geçti):
```bash
python3 -B -m unittest discover -s devices/samsung/herolte/services -v
```
- Kapsam: `CRTSCTS` kapatma -> `2` ardışık `TIOCM_CTS` yoklaması -> `CRTSCTS` açma sırası, CTS zaman aşımında `READY=1` göndermeden dürüst çıkış, `BlockingIOError`/kısa yazma ve bayat bayt atma, `.hcd` sınır denetimi, hata/`SIGTERM` sırasında `safe_close_tty` (`crtscts=False` + `tcflush(TCIOFLUSH)` + `os.close`), başlangıç `0x0C03` tekil yeniden deneme, 3 Mbps/`N_HCI` bağlama ve `StartLimitIntervalSec=120`/`StartLimitBurst=3` birim sözleşmesi.

---

## 2. Sanal Cihaz Doğrulaması (`Virtual-Device` — `qemu/arm64-virt`)

| Kontrol | Komut | Durum |
|---|---|---|
| Statik profil doğrulaması | `python3 devices/common/scripts/validate-device-profile.py devices/qemu/arm64-virt/device.yaml` | Uygulandı ve Test Edildi (`OK`) |
| Rootfs dry-run & manifest | `DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` | Uygulandı ve Test Edildi (`dry_run: true` manifest JSON) |
| Non-dry-run güvenlik engeli | `DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh` | Uygulandı ve Test Edildi (kasıtlı hata ile çıkar, `herolte` chroot'u çalıştırmaz) |
| Canlı `qemu-system-aarch64` açılışı | — | **Test Edilmedi / Atlandı** (`rootfs/boot/` boş; `virt` çekirdeği/initrd/disk imajı yok) |

---

## 3. Fiziksel Cihaz Doğrulaması (`Physical-Device` — `samsung/herolte`)

### 3.1 Salt-Okunur Canlı Yoklama ve Kabuk Kaynak Telemetrisi
Araç: `scripts/s7-probe-readonly.sh` (hiçbir cihaz dosyasını veya güç durumunu değiştirmez; Linux `3.18.140` `smaps_rollup` içermediği için `PSS` değerini `/proc/<PID>/smaps` üzerinden toplar ve `soc_temp_c` için `therm_zone*` tepe değerini okur).

```bash
bash scripts/s7-probe-readonly.sh --duration 10 --state idle
bash scripts/s7-probe-readonly.sh --duration 10 --state idle --append-csv
python3 scripts/summarize-trials.py
```

**Doğrulanmış Canlı S7 Çıktıları (`2026-12-25`, `root@10.15.19.82`, `results/shell_resource_trials.csv`, `COMPLETE (n = 15)`):**
- **`pardus-pure-shell` (`idle` durumu, `n = 15` deneme: `5` probe + `10` açılış sonrası, `10s` pencere):**
  - `VmRSS`: ortalama `115.738,7 kB`, medyan `111.656,0 kB`, ss `15.670,2 kB`, min `111.500 kB`, maks `172.380 kB`
  - `PSS` (`/proc/<PID>/smaps`): ortalama `88.142,4 kB`, medyan `86.561,0 kB`, ss `8.214,3 kB`, min `80.197 kB`, maks `117.241 kB`
  - `CPU`: ortalama `%1,40`, medyan `%0,80`, ss `%2,21`, min `%0,20`, maks `%9,19`
  - `SoC` (`therm_zone0..4`): ortalama `43,3 °C`, medyan `45,0 °C`, ss `3,5 °C`, min `39,0 °C`, maks `48,0 °C`
- **`interaction` durumu:** Koşulmadı / kullanıcı tercihiyle atlandı (`n = 0`).
- **Canlı `sshd -T`:** `permitrootlogin yes`, `passwordauthentication yes`, `pubkeyauthentication yes`, `usepam yes`.

### 3.2 Kontrollü Soğuk Açılış Denemeleri (`scripts/s7-collect-trials.sh`)
- **Güvenlik Kilidi:** Betik hem `--approve-reboot` bayrağını hem de `CONFIRM_REBOOT=YES` ortam değişkenini zorunlu kılar; aksi halde cihazı yeniden başlatmaz ve sıfır dışı kodla çıkar.
- **Doğrulanmış Seri (`results/boot_trials.csv`, `COMPLETE (n = 10)`):** Açık kullanıcı reboot onayı ile `10` deneme tamamlandı (`scripts/summarize-trials.py`):
  - `kernel_s`: ortalama `2,744s` (medyan `2,737s`, ss `0,033s`, min `2,695s`, maks `2,812s`)
  - `userspace_s`: ortalama `23,544s` (medyan `24,733s`, ss `4,054s`, min `12,024s`, maks `25,379s`)
  - `graphical_target_s`: ortalama `23,182s` (medyan `24,413s`, ss `4,168s`, min `11,337s`, maks `25,031s`)
  - `total_s`: ortalama `26,288s` (medyan `27,474s`, ss `4,056s`, min `14,762s`, maks `28,125s`)
  - `failed_units`: tüm 10 denemede `0` (`mean=0,00`).
  - **İki-modlu (bimodal) bulgu:** Deneme 2 `14,762s` (`anomalies=none`) sürerken, diğer 9 deneme `27,36–28,13s` aralığında tamamlanmış ve açılış sonrası kontrolde `herolte-bluetooth=activating` bildirmiştir.

---

## 4. Manuel ve Test Edilmemiş / Bekleyen Maddeler

| Kategori | Madde | Durum |
|---|---|---|
| **Fiziksel Varlık / Manuel** | Bluetooth (`herolte-bt-attach.py` + `herolte-bluetooth.service`) düzeltmesinin onaylı kurulumu ve 6 maddelik S7 doğrulaması (`n=10` soğuk açılış dahil) | **Depoda Düzeltildi / Taklit Testi Geçti (`10/10`) / Fiziksel Cihaz Doğrulaması Bekliyor** (`SPRINT_REPORTS/BLUETOOTH_TEST_RESULTS.md`) |
| **Fiziksel Varlık / Manuel** | `pardus-pure-shell` `interaction` durumu telemetrisi | Koşulmadı / Kullanıcı tercihiyle atlandı (`n = 0`) |
| **Fiziksel Varlık / Manuel** | M2 PAM kilit ekranının `aarch64` derlemesiyle canlı S7 üzerinde gerçek `pardus` parolasıyla denenmesi | Bekliyor (canlı cihazda `23 Aralık` ikilisi var) |
| **Fiziksel Varlık / Manuel** | Fiziksel düğmeler (`gpio_keys`/`sec_touchkey`), `mem` derin uyku + güç tuşuyla uyanma, eğim sensörü/pusula | Test Edilmedi |
| **Harici Donanım / Manuel** | 3.5 mm kulaklık (`event7`), ahize insan kulağı testi, Bluetooth A2DP/HFP eşleştirme, fiziksel SIM ile arama/SMS/mobil veri | Test Edilmedi |
| **Ekran Başı Gözlem** | `pardus-boot-splash.service` gerçek soğuk açılış görsel doğrulaması ve `20-splash-shutdown.conf` gerçek `poweroff` kapanış kancası | Gözlemlenmedi (`n=10` reboot süresi/servis telemetrisi `boot_trials.csv` içinde tamamlandı) |
| **Engellenmiş / Kapsam Dışı** | Kamera (`99-exynos8890-fimc-lock.rules`), Parmak izi, NFC, GPS, Bildirim LED, canlı `qemu-system-aarch64` açılışı | Engellenmiş / Test Edilmedi |
