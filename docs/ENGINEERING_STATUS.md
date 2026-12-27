# Pardus Mobile — Mühendislik Durumu ve Kanıt Tablosu

| İddia / Bileşen | Kaynak Dosya | Kanıt | Durum |
|---|---|---|---|
| PAM kilit ekranı + `SecretBuffer` + backoff | `crates/pardus-pure-core/src/auth.rs`, `lock.rs` | `lock_security.rs` (8 test) + S7'ye ARM64 ikili kurulumu (`PID 6266`) | VERIFIED |
| `phoc 0.28.0` `ext-session-lock-v1` eksikliği | `docs/SECURITY_ARCHITECTURE.md`, `device.yaml` | Kompozitör sürümü `0.28.0` / `libwlroots7d 0.12.0` | VERIFIED |
| `n=10` soğuk açılış (`26.288s` ort.) | `results/boot_trials.csv` | `s7-collect-trials.sh` (`0` başarısız servis) | VERIFIED |
| `n=15` kabuk PSS (`88.1 MB` ort.) | `results/shell_resource_trials.csv` | `s7-probe-readonly.sh` (`/proc/<PID>/smaps`) | VERIFIED |
| SoC termal bölge (`therm_zone*`) | `crates/pardus-pure-core/src/system.rs` | `soc_temp_prefers_exynos_therm_zones_over_fuelgauge` | PARTIALLY VERIFIED (birim testi; S7'de yeni derleme bekliyor) |
| `validate-device-profile.py` tek kaynak şema | `devices/common/scripts/validate-device-profile.py` | `--all` çıkış kodu `0` | VERIFIED |
| `herolte-bt-attach` CTS unlatch | `devices/samsung/herolte/services/herolte-bt-attach.py` | S7 journal: `TIOCM_CTS stabilized in 41.3 ms`; `HCI_Reset` `rx:0` | PARTIALLY VERIFIED |
| Bluetooth `hci0` soğuk açılışta kararlı | `herolte-bluetooth.service` | `HCI_Reset (0x0C03)` `rx:0` zaman aşımı | HARDWARE TEST REQUIRED |
| QEMU `arm64-virt` canlı boot | `scripts/qemu-smoke-test.sh` | `DRY_RUN=1` geçti; harici kernel/disk yok | NOT IMPLEMENTED (canlı imaj) |
| Exynos 8890 mainline kernel boot | `docs/KERNEL_STRATEGY.md` | Yalnızca araştırma ve uyumluluk matrisi | DOCUMENTED ONLY |
