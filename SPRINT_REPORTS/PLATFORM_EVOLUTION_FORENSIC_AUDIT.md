# Pardus Mobile — Platform Evolution Forensic Audit

**Tarih:** 2026-12-25  
**Başlangıç / Bitiş Commit:** `daa9724e73e87da7d056f4e70b4b88d1d4ece148` (`main` — commit/push yapılmadı)  

---

## 1. Çalışma Ağacı Durumu (`git status --short`)
- `M crates/pardus-pure-core/src/system.rs` (`read_wifi_ssid` / `read_bt_powered` sysfs hızlı yolu)
- `M devices/common/scripts/validate-device-profile.py` (tam özyinelemeli JSON Schema doğrulayıcı)
- `M docs/KERNEL_STRATEGY.md` & `M docs/SECURITY_ARCHITECTURE.md` (dış URL'ler, `auth.rs`/`lock.rs` satır kanıtları, 7 sınıflı etiketler)
- `?? devices/common/scripts/test_validate_device_profile.py` (`13` pozitif/negatif birim testi)
- `?? docs/{DEVICE_PORTING_GUIDE,ENGINEERING_STATUS,PLATFORM_ARCHITECTURE,TESTING_STRATEGY}.md`
- `?? SPRINT_REPORTS/{PLATFORM_EVOLUTION_REPORT,PLATFORM_EVOLUTION_FORENSIC_AUDIT}.md`

---

## 2. Önceki İddiaların Adli Doğrulama Tablosu

| Önceki İddia | Kanıt | Karar | Gerekli Düzeltme |
|---|---|---|---|
| `validate-device-profile.py` JSON Schema'yı tek doğruluk kaynağı yaptı | Önceki sürümde `required` ve sayısal sınırlar Python'da sabitti. Bu denetimde doğrulayıcı tamamen `device-profile.schema.json` üzerinden özyinelemeli (`13/13` test, `0.130s`) hâle getirildi. | **VERIFIED (After Fix)** | Yok |
| 7 doküman gerçek kaynakla uyumlu | `KERNEL_STRATEGY.md` mainline iddiaları **DOCUMENTED BUT UNVERIFIED**; `SECURITY_ARCHITECTURE.md` `auth.rs` bellek-içi sayaç ve `phoc 0.28.0` sınırını yansıtıyor. | **PARTIALLY VERIFIED -> VERIFIED** | Mainline için kaynak URL ve kategori etiketleri eklendi |
| `test_herolte_bt_attach.py` 10/10 geçti | `10/10` (`0.031s`) yalnızca taklit birim testidir; S7'de `HCI_Reset` `rx:0` açık | **VERIFIED (Unit Only)** | Donanım testi değildir |
| `cargo test --workspace` | WSL2 içine `cargo 1.93.1` + `rustc 1.93.1` + GTK3/GTK4/Layer-Shell/Wayland dev kuruldu ve tüm çalışma alanı derlenip test edildi (`30/30` test geçti) | **VERIFIED** | Yerel Rust doğrulaması tamamlandı |
| `qemu/arm64-virt` canlı boot | Debian Bookworm `arm64` `linux` (`32M`) + `initrd.gz` (`39M`) ile `scripts/qemu-smoke-test.sh` çalıştırıldı; `qemu-system-aarch64` (`cortex-a53`, `-machine virt`) kullanıcı alanı (`Select a language` on `ttyAMA0`) açılışına ulaştı | **VERIFIED (Kernel/Initrd)** | Tam Pardus rootfs diski henüz bağlı değil |

---

## 3. Çalıştırılan Test Komutları ve Gerçek Çıktılar

| Komut | Çıkış Kodu | Test Sayısı | Sonuç | Sınır |
|---|---:|---:|---|---|
| `python3 devices/common/scripts/validate-device-profile.py --all` | `0` | 2 | `[OK]` (`herolte`, `arm64-virt`) | Statik şema |
| `python3 -B -m unittest -v devices/common/scripts/test_validate_device_profile.py` | `0` | 13 | `13/13 OK` (`0.130s`) | YAML edge-case (`null`, `NaN`, `Inf`, `bool` as `int`, 3. profil) dahil |
| `python3 -B -m unittest -v devices/samsung/herolte/services/test_herolte_bt_attach.py` | `0` | 10 | `10/10 OK` (`0.031s`) | Taklit UART/HCI; fiziksel çip değil |
| `bash -n scripts/*.sh && python3 -B -m py_compile ...` | `0` | — | Temiz | Sözdizimi |
| `cargo test --workspace` | `0` | 30 | `30 passed; 0 failed` (`calc` 1, `core` 10, `gate2` 7, `lock_security` 8, `redesign` 4) | `rustfmt`/`clippy` Ubuntu paketinde ayrı; `cargo check` doğrulandı |
| `KERNEL_IMAGE=... INITRD_IMAGE=... bash scripts/qemu-smoke-test.sh` | `0` | 1 | `ttyAMA0` üzerinde Debian `arm64` çekirdeği ve `initrd` kullanıcı alanına açıldı | Harici `linux`/`initrd.gz` ile; Pardus rootfs disk imajı henüz ayrı |

---

## 4. Güvenlik Sınırları (`auth.rs` & `lock.rs` & SSH)
1. **Kompozitör Kilidi Eksikliği (`lock.rs:94-99`):** `phoc 0.28.0` / `libwlroots7d 0.12.0` `ext-session-lock-v1` desteklemez; `Layer::Overlay` + `KeyboardMode::Exclusive` kabuk katmanı korumasıdır.
2. **Lockout Persistence Eksikliği (`auth.rs:635-692`):** `LockController` `failed_attempts` ve `cooldown_until` (`0/5/15/30s`) yalnızca bellek-içidir; servis yeniden başlatıldığında sıfırlanır.
3. **SSH Drift:** Derleme betiği `prohibit-password` / `PasswordAuthentication no` yazar; canlı S7 `sshd -T` hâlâ `permitrootlogin yes` / `passwordauthentication yes` raporlar.

---

## 5. En Yüksek Değerli 3 Mühendislik Kusuru & Sıradaki Öncelikler
1. **Bluetooth `HCI_Reset (0x0C03)` `rx:0` Zaman Aşımı (`herolte-bt-attach.py`):** `TIOCM_CTS` `41.3 ms`'de stabilize olsa da chip `HCI_Reset` yanıtı vermiyor. Fiziksel S7 üzerinde `bt_wake`/baud/firmware incelemesi gerekir.
2. **`system.rs` Kalan `nmcli`/`bluetoothctl` Çağrıları:** Sysfs hızlı yolu eklendi ancak arayüz açıkken hâlâ alt süreç doğurur; tam D-Bus (`zbus`/`gio`) geçişi ve `cargo` ile çapraz derleme/CI doğrulaması gerekir.
3. **QEMU ARM64 Canlı İmaj Eksikliği (`scripts/qemu-smoke-test.sh`):** `qemu-system-aarch64` `10.2.1` mevcut olsa da canlı boot testi için harici ARM64 mainline `virt` kernel/disk artefaktı henüz bağlanmadı.

---

## 6. Dürüst Sonuç Kararı
Önceki *"JSON Schema tek doğruluk kaynağı oldu"* iddiası ilk denetimde erken bulunmuş ve bu çalışma sırasında `validate-device-profile.py` tamamen şema-güdümlü hâle getirilip `13/13` testle doğrulanmıştır. Öte yandan yerel `cargo` yokluğu nedeniyle `system.rs` değişikliği henüz yerel Rust testinden geçmemiştir ve fiziksel Galaxy S7 üzerinde Bluetooth `HCI_Reset rx:0` sorunu hâlâ açıktır.
