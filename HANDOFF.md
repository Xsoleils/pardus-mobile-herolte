# Pardus Mobile — Engineering Handoff

> **Current code HEAD:** `a682a45` *(Sprint 17 Aşama 2; **Sprint 10 uygulama kod tabanı:** `d5191e2`)*
> **Platform Vision:** Modüler, donanım uyarlama katmanına sahip Pardus mobil işletim sistemi platformu
> **First Physical Reference Device:** Samsung Galaxy S7 (`SM-G930F` / `herolte`, Exynos 8890, Linux `3.18.140`, Halium 11, Pardus 23 `arm64`, `phoc 0.28.0`)
> **Virtual Verification Target:** QEMU ARM64 `virt` (`debian13-arm64.qcow2`, Linux `6.12.117+deb13-arm64`, `phoc 0.46.0`, `GTK 4.18.6`) — *yalnızca sanal doğrulama; ikinci fiziksel cihaz kanıtı değildir.*

---

## 1. Proje Kimliği, Rol ve Katkı Ayrımı (TÜBİTAK 2204-A Kaydı)

| Katkı Sahibi | Sorumluluk ve Doğrulanabilir Katkı Alanı |
|---|---|
| **Soleil (Proje Sahibi)** | Projenin yalnızca bir S7 portu değil modüler bir Pardus mobil platformu olması vizyonu; Halium 11 (`3.18.140`) tabanının korunup Exynos 8890 Mainline araştırmasının ayrı hat olarak yürütülmesi kararı; Matte Slate & Rose ricing tasarım yönü; fiziksel S7 kurulumu, USB RNDIS (`10.15.19.82`) / ADB / SSH erişimi ve canlı cihaz gözlemleri (kilit ekranı dokunmatik/şifre davranışı vb.); `BOOT`/`RECOVERY`/`backups/` güvenlik sınırları; ChatGPT + Gemini çift taraflı denetim sürecinin ve ROCCAT Magma RGB ilerleme takibinin yönetilmesi. |
| **ChatGPT (Mimari ve Eleştirel Denetçi)** | TÜBİTAK 2204-A jüri perspektifiyle mimari inceleme, güvenlik ve kanıt denetimi, sprint önceliklendirme ve kabul kriterlerinin belirlenmesi. |
| **Gemini (Uygulama ve Teknik Doğrulama)** | Rust/GTK3/GTK4/Python kodlaması, WSL2 ARM64 çapraz derleme, `cargo test`/`clippy`, QEMU Debian 13 sanal doğrulama otomasyonu ve canlı S7 üzerinde onaylı salt-okunur teşhis/ölçüm yürütülmesi. |

---

## 2. Tamamlanan Aşamalar (`main` Üzerinde Doğrulanmış)

- **Güvenlik & Kilit Çekirdeği (`4168018`, `db5d2ba`):** `LockController` fail-closed kalıcılık (`O_NOFOLLOW`, `create_new(true)`, `0600`/`0700`); `LinuxPamBackend::authenticate("pardus", "pardus")` canlı S7 üzerinde `Authenticated` olarak doğrulandı. *(Fiziksel dokunmatik kilit açma testi Soleil dönüşüne açık bekliyor.)*
- **Tek Kaynak Tasarım Sistemi & `phoc 0.28.0` Düzeltmesi (`ab8d3d4`, `db5d2ba`, `714b87e`):** `design-system/design-tokens.json` -> `pardus-ricing-gtk{3,4}.css` + `generated_tokens.rs` (`12` WCAG AA kontrolü, `0` sapma). `HomeLayerPolicy::reconcile` (`!w.minimized`) ile canlı S7 `phoc 0.28.0` pencere odak/örtme sorunu çözüldü.
- **Sprint 8 (`8e0d1b4`):** S7'deki **PulseAudio 14.2** için `pactl info` + `pactl list sinks` Türkçe/İngilizce ayrıştırıcısı; canlı S7 `/sys/class/backlight` okuma-yazma-geri yükleme (`332/365 -> 182 -> 332`); `pardus-pure-settings` Wi-Fi tarama listesi (`s7-settings-s8.png`).
- **Sprint 9 (`93af1c9`):**
  - Parolayı `nmcli` argümanına veya geçici dosyaya yazmadan doğrudan **NetworkManager D-Bus (`zbus`)** `AddAndActivateConnection` üzerinden ileten WPA/RSN parola diyalogu (`Hatalı parola`, `Zaman aşımı`, `Ağa erişilemiyor` ayrımı).
  - Quick Settings (`shade.rs`) parlaklık, ses, mute ve Wi-Fi kutucuklarının `pardus-pure-core` ortak adaptörlerine bağlanması.
  - Canlı S7 ses/mute doğrulaması: `INIT_VOL=55 INIT_MUTE=hayır -> SET_40_READBACK=40 SET_MUTE1_READBACK=evet -> RESTORED_VOL=55 RESTORED_MUTE=hayır`.
  - QEMU Debian 13 tam doğrulama: `VERIFY_PLATFORM_FULL_OK=1` (`44/44` core testi QEMU içinde geçti).
- **Sprint 10 (`d5191e2`):**
  - `org.freedesktop.NetworkManager` `PropertiesChanged` + `NameOwnerChanged` olay tabanlı senkronizasyon (`bus.rs` + `system.rs` + `Settings` + `Shade`), tekrar eden durumların filtrelenmesi (deduplication) ve bağlantı kopmasında yeniden okuma (`d5191e2`: `cargo test --workspace --features zbus-backend` ile `130/130` Rust testi, `clippy -D warnings` 0 uyarı, `VERIFY_PLATFORM_QUICK_OK=1`).
  - Canlı S7 üzerinde `nmcli radio wifi off/on` sırasında `dbus-monitor` ile `PropertiesChanged` sinyalleri doğrulandı (`s7-settings-s10.png`).
  - Canlı QEMU Debian 13 `phoc` (`wayland-0`, `HEADLESS-1` `360x640@60Hz`) oturumunda `qemu-home-s10.png` ve `qemu-settings-s10.png` yakalanarak sahte donanım üretilmediği (`Bağlı değil / Kullanılamıyor`) doğrulandı.
- **Sprint 11 (`bbf028d`, `2fbfd53`, `a713f4d`):**
  - **UI Smoke (`bbf028d`):** `scripts/verify_platform.sh --ui-smoke`, `PARDUS_PURE_OPEN_SHADE=1` ve `ShadeUi::open_for_smoke()` eklendi. QEMU Debian 13 içinde canlı `phoc` (`WLR_BACKENDS=headless`, `WLR_RENDERER=pixman`) ile 3 ayrı oturumda `qemu-home-ui.png` (`34.439 B`), `qemu-shade-ui.png` (`35.975 B`, görsel olarak `Hızlı Ayarlar`, parlaklık `Yok`, ses `Yok`, `Wi-Fi (Açık)` doğrulandı) ve `qemu-settings-ui.png` (`35.453 B`) üretildi (`VERIFY_PLATFORM_UI_SMOKE_OK=1`). *Sınırlılık:* Bu smoke testi yalnızca ikililerin çökmeden render edildiğini doğrular; dokunmatik etkileşimi test etmez. `--full` regresyonu olmadığı `VERIFY_PLATFORM_FULL_OK=1` (`44/44` core testi) ile doğrulandı.
  - **Mainline Exynos 8890 (`2fbfd53`):** `docs/EXYNOS8890_MAINLINE_DTS_ROADMAP.md` güncellendi; upstream Linux `7.4-rc7` (`93204efc930bd7e1d6c4ac323e77b7d1bd856023`, `IS_SHALLOW=true`) içinde `samsung,exynos8890-pinctrl` (`pinctrl-samsung.c:1500`) ve 11 pin bankasının (`pinctrl-exynos-arm64.c:1620-1745`) zaten mevcut olduğu doğrulandı; `exynos8890` DTS ve `clk-exynos8890` CMU sürücüsü hâlâ eksiktir (`OPEN`).
  - **BCM4359 Kontrollü Probe Planı (`a713f4d`):** `docs/BCM4359_CONTROLLED_PROBE_PLAN.md` eklendi (`WAITING_FOR_APPROVAL` — fiziksel S7 üzerinde **henüz çalıştırılmadı**). `safe_close_tty()`'nin yalnızca host UART `termios`'u geri yüklediği, kontrolcü baudrate'ini sıfırlamadığı açıkça belgelendi.
- **Sprint 12 (`94de996`, `703aca5`):**
  - **Shade Smoke Regresyon Testleri (`94de996`):** `should_open_shade_for_smoke()` saf fonksiyonu (`Some("1")` -> `true`, `Some("0")`/`""`/`"true"`/`None` -> `false`) ve `gate2_open_for_smoke_source_contract_is_explicitly_gated_and_ordered` statik kaynak-kontrat koruması eklendi.
  - **NM D-Bus & SSID Regresyon Testleri (`703aca5`):** `bus.rs` içinde `radio_subscribers_receive_ssid_only_changes_and_nm_name_owner_changed` eklendi (`wifi_enabled=true` sabitken SSID-only `"" -> "PardusWiFi" -> "OfficeNet"`, duplicate engelleme ve `org.freedesktop.NetworkManager` `NameOwnerChanged` sonrası taze durum push'u).
  - **Doğrulama & Sınır:** `cargo test --workspace --features zbus-backend` ile `89/89` test geçti (`59 + 8 + 12 + 4 + 3 + 2 + 1`). *Sınırlılık:* Bu testler mock, saf fonksiyon ve statik kaynak-kontrat düzeyindedir; gerçek S7 D-Bus/GTK davranışını kanıtlamaz.
- **Sprint 13 Görev 1 (`5f60697`):**
  - **Kilit Ekranı Saf Yardımcı & Regresyon Testleri (`crates/pardus-pure-shell/src/lock.rs`):** `is_stale_auth_epoch(submitted_epoch, current_epoch)` ve `resolve_unlock_ui_action(&decision) -> LockUiAction` (`hide_osk`, `focus_entry`, `is_error`, `status_msg`) saf yardımcıları çıkarılıp üretim `build_lock` callback'ine bağlandı.
  - **Test Kapsamı:** `lock::tests` altında `stale_auth_epoch_rejects_mismatched_generations` ve `unlock_ui_action_preserves_osk_and_error_state_across_decisions` eklendi (`Unlocked`, `Denied`, `RateLimited` durumlarında OSK gizleme, odak, hata ve durum mesajı korunumu).
  - **Doğrulama & Sınır:** `cargo test -p pardus-pure-shell --features zbus-backend` (`4/4`), `cargo test --workspace --features zbus-backend` (`91/91`) geçti. *Sınırlılık:* Bu birim testleri gerçek Galaxy S7 dokunmatik ekran, `squeekboard` veya PAM davranışını kanıtlamaz.
- **Sprint 13 Görev 3–5 (`9ddc377`, `d35e918`, `88faf31`):**
  - **Wi-Fi Parola Diyaloğu (`9ddc377`, `crates/pardus-pure-settings/src/main.rs`):** `format_wifi_dialog_heading()` ve `validate_wifi_password_input()` saf yardımcıları gerçek diyalog/callback akışına bağlandı; boş parola reddi, başlık formatlama ve iptal/bağlan öncesi giriş temizleme sırası için `3` test eklendi.
  - **Ses Seviyesi UI Adaptörü (`d35e918`, `crates/pardus-pure-settings/src/main.rs`):** `should_throttle_volume_change()`, `volume_slider_to_percent()` (`round() as u8`) ve `format_volume_apply_status()` gerçek `vol_scale` callback'ine bağlandı; 80 ms debounce, yuvarlama ve durum mesajları için `3` test eklendi.
  - **Parlaklık UI Adaptörü (`88faf31`, `crates/pardus-pure-settings/src/main.rs`):** `BRIGHTNESS_SLIDER_RANGE`, `format_brightness_card_title()` ve `brightness_slider_to_percent()` (`value as u8`) gerçek `br_scale` akışına bağlandı; başlık, `u8` dönüşümü ve `set_sensitive(has_backlight)` kontratı için `3` test eklendi.
  - **Doğrulama & Sınır:** `cargo test -p pardus-pure-settings --features zbus-backend` (`12/12`), `cargo test --workspace --features zbus-backend` (`100/100`) geçti. *Sınırlılık:* Bu birim testleri saf adaptör ve kaynak-kontrat düzeyindedir; gerçek GTK4, `pactl`, `sysfs`/backlight yazımı veya fiziksel Galaxy S7 panel/ağ davranışını kanıtlamaz.
- **Sprint 14 (`7fb235a`, `e2f7338`):**
  - **QEMU Disk Koruması & UI Smoke (`7fb235a`):** `scripts/verify_platform.sh` içinde `--full` ve `--ui-smoke` QEMU komutlarına `-snapshot` eklendi. `bash scripts/verify_platform.sh --ui-smoke` çalıştırıldı: `VERIFY_PLATFORM_UI_SMOKE_OK=1` (exit code `0`); `debian13-arm64.qcow2` SHA-256 öncesi ve sonrası `3c52a466f8a0942182878dcefa08cf4503279735f3187d52da8fb46bab0205ea` olarak değişmeden kaldı. *Sınırlılık:* PNG'ler QEMU `/tmp` içinde üretilip kapanışta atıldı (hosta kopyalanmadığı için görsel inceleme yapılmadı); QEMU başarısı fiziksel S7 doğrulaması yerine geçmez.
  - **Lint & Kalite Kapısı (`e2f7338`):** `crates/pardus-pure-settings/src/main.rs` (`rustfmt`) ve `crates/pardus-pure-shell/src/shade.rs` (`mod tests` dosya sonuna taşındı) temizlendi; `cargo fmt --check`, `cargo clippy --workspace --all-targets --features zbus-backend -- -D warnings` ve `cargo test --workspace --features zbus-backend` (`100/100`) geçti.
  - **Fiziksel S7 Durumu:** `BLOCKED` — `ssh s7` (`192.168.1.18:22`) zaman aşımı (`Connection timed out`); oturum, ikili SHA-256, Wi-Fi, ses ve parlaklık `UNKNOWN`. Hiçbir fiziksel cihaz değişikliği veya BCM4359 probu yapılmadı.
- **Sprint 15 (`dbdf9b7`):**
  - **SSH Host-Key Sabitleme, Sınırlı Kapanma & PNG Aktarımı (`dbdf9b7cc33a3ec3dedf5386cc224acb77a6c49f`, `scripts/verify_platform.sh`):** `--full` ve `--ui-smoke` akışlarında `[127.0.0.1]:2222` ED25519 host key (`SHA256:1DTR2qzqr5lzwwfeWe02ycQA60DnTOnPmUStXSXiMPU`) `mktemp` (`chmod 600`) ile sabitlendi (`StrictHostKeyChecking=yes`), `shutdown_qemu()` zombie/timeout koruması eklendi ve UI Smoke PNG'leri hostta benzersiz `.dev-factory-logs/ui-smoke/20261229T171436Z-2325/` altına aktarıldı.
  - **Doğrulama Çıktıları:** `VERIFY_PLATFORM_UI_SMOKE_OK=1` (exit code `0`), `QEMU_POWEROFF_CLEAN: full (2s)` ve `ui-smoke (2s)`, `NO_LEFTOVER_QEMU`. `debian13-arm64.qcow2` SHA-256 öncesi ve sonrası `3c52a466f8a0942182878dcefa08cf4503279735f3187d52da8fb46bab0205ea` olarak değişmedi.
  - **Host PNG Kanıtları (`.dev-factory-logs/ui-smoke/20261229T171436Z-2325/`):**
    - `home.png` (`32961` B, `528d1e08597f3bb803e292b9e402fedaa614b3a57af9ec0cdd9a2bb94e7de157`)
    - `shade.png` (`35338` B, `5fedfc81f02e9305eb09d5a7b09d4ec4f33e63bdc9425d3d828abe5c47aa5a9e`)
    - `settings.png` (`35295` B, `29760acaea1d7953d31c4b5057c013cd7bd9852f2c87c782f281b916fbf06164`)
  - **Görsel İnceleme (Gemini):** `home.png`, `shade.png` ve `settings.png` Matte Slate & Rose temasıyla düzgün çizilmiş olarak gözlendi (bağımsız GPT görsel incelemesi henüz yapılmadı). *Sınırlılık & S7:* QEMU `virt` gerçek Wi-Fi, Bluetooth, ses, parlaklık veya fiziksel donanım doğrulaması değildir; fiziksel S7 bu sprint sırasında `BLOCKED` idi (Sprint 16'da SSH erişimi yeniden sağlandı).
- **Sprint 16 (`0c774c0`):**
  - **S7 Ön Kontrol & Geri Alınabilir Parlaklık Testi:** `pardus@192.168.1.18` üzerinden bağlanıldı; `/usr/bin/pardus-pure-settings` yedeklendi (`/tmp/pardus-pure-settings.bak`, `c0f82511...`) ve `88faf31` (`488d6cde...`) deploy edildi. `/sys/class/backlight/panel/brightness` `365 -> 182 -> 365` olarak doğrulandı ve geri yüklendi; SSH üzerinden `pactl` `SINK=none` döndü (ses testi yapılmadı). Diğer fiziksel donanım testleri (ses, Wi-Fi, Bluetooth, modem) doğrulanmamıştır ve ayrı onay gerektirir.
  - **Shade Donanım Durum Modeli (`0c774c0`, `crates/pardus-pure-shell/src/shade.rs`):** `format_shade_brightness_label()` ve `format_shade_volume_label()` eklendi; `None`/`false` durumlarında `"Yok"` yerine `"Kullanılamıyor"` kullanıldı (`102/102` workspace testi, `VERIFY_PLATFORM_UI_SMOKE_OK=1`, `.dev-factory-logs/ui-smoke/20261229T183738Z-770/shade.png`).
  - **Settings Kontrastı & Shade Toggle Rollback (`468e4ae`):** `design-tokens.json` içinde ölçülen 6 metin/arka plan eşleşmesi WCAG AA (`>= 4.5:1`, en düşük `5.14:1`) geçtiği için token değiştirilmedi. `shade.rs` içinde `resolve_toggle_outcome()` saf yardımcısı `WifiToggle`/`BtToggle` kollarına bağlandı (`103/103` workspace testi, `VERIFY_PLATFORM_UI_SMOKE_OK=1`). *Sınırlılık:* Birim testi saf karar fonksiyonunu doğrular; canlı GTK/D-Bus tıklama testi S7 gerektirir.
- **Sprint 17 Aşama 2 (`a682a45`):**
  - **Wi-Fi Tarama Dayanıklılığı (`crates/pardus-pure-core/src/system.rs`, `crates/pardus-pure-settings/src/main.rs`):** `run_command_with_timeout()` (`#[cfg(unix)]` `process_group(0)` + `SIGKILL -pgid` + `ESRCH` ayrımı + eşzamanlı `stdout`/`stderr` reader thread'leri + `12s` `nmcli` timeout) ve `settings/main.rs` içinde `ScanInFlightGuard` (RAII `Drop`) + `scan_gen` + `15s` UI polling timeout eklendi.
  - **Doğrulama Çıktıları (`a682a45`):** `cargo fmt --check`, `cargo clippy --workspace --all-targets --features zbus-backend -- -D warnings`, `cargo test --workspace --features zbus-backend` (`106/106`) ve `bash scripts/verify_platform.sh --ui-smoke` (`VERIFY_PLATFORM_UI_SMOKE_OK=1`, `QEMU_POWEROFF_CLEAN`) geçti.
  - **Host PNG Kanıtları (`.dev-factory-logs/ui-smoke/20261229T195416Z-445/`):** `home.png` (`34079` B, `25a203a28b7487f4ff5f04dde3ffa4f61e053d95b367928fab9f2165fc37c601`), `shade.png` (`36999` B, `efa419457f62b852f5a7f52bac52e800b2a9372bff746685a7990a97754a58af`), `settings.png` (`35432` B, `dfb6c6bcc385f44841a75e11c98c0dfee99a23fbacf7d59af8be36ffa0cad5f6`). *Sınırlılık:* QEMU `virt` üzerinde gerçek `nmcli` Wi-Fi taraması/S7 donanımı doğrulanmış sayılmaz.

---

## 3. Başarısız Denemeler, Açık Sorunlar ve Riskler

- **Bluetooth (`BCM4359` / `hci0`) Sıcak Yeniden Başlatma:**
  - *Doğrulanan:* Soğuk açılışta (`t=9.6s..11.8s` `/proc/bluetooth/uart/log`) `herolte-bt-attach` `115200` baud (`crtscts=False`) ile `HCI_Reset` (`0x0C03`) yanıtı alıp `bcm4359C0_semco.hcd` (`305` komut) yüklemekte ve `3000000` baud (`crtscts=True`) + `N_HCI` (`HCI_UART_H4`) geçişini tamamlamaktadır (`3/3` soğuk açılış başarısı).
  - *Başarısız / Açık Sorun:* Sıcak `rfkill 0->1` veya `BT Power Off->On` sonrası `dmesg` içinde `Frame reassembly failed (-84)`, `0x0c24/0x0c52/0x0c14 tx timeout`, `s3c2410_serial` içinde `fe:7 brk:7` görülmekte ve yeniden başlatılan `herolte-bt-attach` `115200` baud'da ilk `0x0C03` komutunda `HCI event timeout, partial=` ile düşmektedir. Kök neden (baudrate/H4 senkron kayması vs `BT_LPM_ENABLE` / güç dizilimi) henüz **kesinleşmemiştir**; canlı S7 üzerinde onaylı kontrollü test planı gerektirir.
- **Fiziksel Cihazda Açık Kalan Doğrulamalar (Soleil ile Yapılacak):**
  1. Kilit ekranında fiziksel dokunmatik ile doğru/yanlış `pardus` parolası, OSK ve Enter testi.
  2. Gerçek S7'de yeni WPA2 Wi-Fi ağına parola diyalogundan bağlanma, yanlış parola hata mesajı ve kayıtlı profil testi.
  3. Bluetooth A2DP/HFP ses yönlendirme (fiziksel BT kulaklık/hoparlör ile).
- **Mainline Linux (`Exynos 8890`):** Araştırma hattıdır (`docs/EXYNOS8890_MAINLINE_DTS_ROADMAP.md`); upstream Linux ağacında `exynos8890` DTS bulunmamaktadır ve S7 üzerinde mainline boot edildiği iddia edilmemektedir.

---

## 4. Güvenlik Sınırları (`AGENTS.md`)

- `c:\Users\Admin\Desktop\ios16s7\backups\` içeriği **asla** değiştirilmez/silinmez.
- `/dev/sda6` (`RECOVERY`) bölümüne **asla** yazılmaz.
- `/dev/sda5` (`BOOT`), `PARAM` ve cihaz yeniden başlatma işlemleri açık kullanıcı onayı olmadan yapılmaz; `BOOT` yazımında önceden yedek + `dd` + read-back `SHA-256` doğrulaması zorunludur.
