# Pardus Mobile — Mühendislik Durumu ve Kanıt Tablosu

| İddia / Bileşen | Kaynak Dosya | Kanıt | Durum |
|---|---|---|---|
| PAM kilit ekranı + `SecretBuffer` + disk kalıcılıklı backoff | `crates/pardus-pure-core/src/auth.rs`, `lock.rs` | `lock_security.rs` (`9/9` test, `r2_9` restart persistence dahil) | VERIFIED |
| `phoc 0.28.0` `ext-session-lock-v1` eksikliği | `docs/SECURITY_ARCHITECTURE.md`, `device.yaml` | Kompozitör sürümü `0.28.0` / `libwlroots7d 0.12.0` | VERIFIED |
| `n=10` soğuk açılış (`26.288s` ort.) | `results/boot_trials.csv` | `s7-collect-trials.sh` (`0` başarısız servis) | VERIFIED |
| `n=15` kabuk PSS (`88.1 MB` ort.) | `results/shell_resource_trials.csv` | `s7-probe-readonly.sh` (`/proc/<PID>/smaps`) | VERIFIED |
| 41+ saat kesintisiz çalışma & `load average +5.0` kökeni | Canlı S7 (`10.15.19.82`) `ps` / `uptime` | 5 Exynos `D`-state vendor kernel thread (`tee_irq_bh`, `tee_scheduler`, `lpeff_worker`, `exynos_hpgov`, `exynos_hp`); SoC `38 °C`, `pardus-pure-shell` `%0.3` CPU | VERIFIED |
| SoC termal bölge (`therm_zone*`) + 15s radyo TTL önbellek | `crates/pardus-pure-core/src/system.rs` | `cargo test --workspace` (`32/32` test geçti) | VERIFIED |
| `validate-device-profile.py` tek kaynak şema + deterministik manifest | `devices/common/scripts/{validate-device-profile,render-build-manifest}.py` | `14/14` birim testi (`SOURCE_DATE_EPOCH` + `SHA-256` dahil) | VERIFIED |
| `bluetooth.service` dürüst bağlama (`10-herolte-requires-attach.conf`) | `devices/samsung/herolte/services/10-herolte-requires-attach.conf` | Canlı S7 doğrulaması: `herolte-bluetooth` başarısızken `bluetooth.service` `inactive` | VERIFIED |
| `herolte-bt-attach` CTS unlatch | `devices/samsung/herolte/services/herolte-bt-attach.py` | S7 journal: `TIOCM_CTS stabilized in 41.3 ms`; sıcak `rfkill` sonrası `HCI_Reset` `rx:0` | PARTIALLY VERIFIED |
| Bluetooth `hci0` soğuk açılışta kararlı | `herolte-bluetooth.service` | `HCI_Reset (0x0C03)` `rx:0` zaman aşımı (sıcak reset) | HARDWARE TEST REQUIRED |
| QEMU `arm64-virt` canlı kernel/initrd boot | `scripts/qemu-smoke-test.sh` | Debian Bookworm `arm64` `linux` + `initrd.gz` `ttyAMA0` kullanıcı alanı açılışı doğrulandı | PARTIALLY VERIFIED (tam Pardus disk imajı bekliyor) |
| Exynos 8890 mainline kernel boot | `docs/KERNEL_STRATEGY.md` | Yalnızca araştırma ve uyumluluk matrisi | DOCUMENTED ONLY |
