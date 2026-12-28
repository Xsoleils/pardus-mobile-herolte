# Pardus Mobile — Engineering Handoff

> **Current `main` HEAD:** `56c7e89` *(dokümantasyon güncellemesi; **Sprint 10 teknik kod tabanı:** `d5191e2`)*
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
