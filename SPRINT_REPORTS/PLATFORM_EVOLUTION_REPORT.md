# Pardus Mobile — Platform Evolution Raporu

**Tarih:** 2026-12-25  
**Başlangıç Commit:** `daa9724` (`main`)

## 1. Yapılan Mimari ve Mühendislik İyileştirmeleri
- **Tek Kaynak Cihaz Şeması:** `devices/common/scripts/validate-device-profile.py` içindeki tekrarlanan şema sabitleri kaldırıldı; kurallar doğrudan `devices/common/schemas/device-profile.schema.json` dosyasından okunuyor.
- **Çekirdek & Güvenlik & Platform Dokümantasyonu:** `docs/KERNEL_STRATEGY.md`, `docs/SECURITY_ARCHITECTURE.md`, `docs/PLATFORM_ARCHITECTURE.md`, `docs/DEVICE_PORTING_GUIDE.md`, `docs/TESTING_STRATEGY.md` ve `docs/ENGINEERING_STATUS.md` oluşturuldu.
- **Dürüst Kanıt Ayrımı:** `phoc 0.28.0` (`ext-session-lock-v1` yokluğu), Bluetooth `HCI_Reset (0x0C03)` `rx:0` durumu, QEMU canlı imaj eksikliği ve Exynos 8890 mainline araştırma durumu gerçeklerle uyumlu biçimde ayrıştırıldı.

## 2. Doğrulama Sonuçları
- `python3 devices/common/scripts/validate-device-profile.py --all`: **PASS** (`2/2` profil)
- `python3 -m unittest discover -s devices/samsung/herolte/services -p 'test_*.py'`: **PASS** (`10/10`)
- `bash -n scripts/*.sh` ve `python3 -m py_compile`: **PASS**

## 3. Sıradaki 3 Öncelik
1. Canlı S7 üzerinde `BCM4359` `HCI_Reset (0x0C03)` `rx:0` nedenini (`bt_wake` / baud / firmware) çözmek.
2. `crates/pardus-pure-core/src/system.rs` içindeki `nmcli`/`bluetoothctl` alt süreçlerini D-Bus'a taşıyıp yeni ikilileri S7'ye derlemek.
3. `qemu/arm64-virt` için gerçek Debian/Pardus `arm64` kernel/initrd ile canlı `qemu-system-aarch64` boot testini otomatikleştirmek.
