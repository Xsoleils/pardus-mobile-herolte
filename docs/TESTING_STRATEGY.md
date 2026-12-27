# Pardus Mobile — Test Stratejisi

## Test Kategorileri
1. **Statik Doğrulama:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `shellcheck -S warning scripts/*.sh`, `bash -n scripts/*.sh`, `python3 -m py_compile`, `validate-device-profile.py --all`.
2. **Birim Testleri:** `cargo test --workspace` (PAM `lock_security.rs`, `system.rs` SoC termal bölge & tarih testleri, `calc`), `unittest` (`test_herolte_bt_attach.py` — `10/10` UART/HCI/opcode negatif testleri dahil).
3. **Entegrasyon Testleri:** `DRY_RUN=1 DEVICE_PROFILE=... bash scripts/build-pardus-mobile-rootfs.sh` + geçersiz profil reddi (`bad_ssh.yaml`, `bad_width.yaml`).
4. **QEMU Testleri:** `scripts/qemu-smoke-test.sh` (`qemu-system-aarch64` `10.2.1` mevcut; canlı boot için harici `KERNEL_IMAGE`/`DISK_IMAGE` gerekir).
5. **Fiziksel Donanım Testleri:** `scripts/s7-collect-trials.sh` (`n=10` soğuk açılış), `scripts/s7-probe-readonly.sh` (`n=15` kabuk telemetrisi), canlı S7 `herolte-bt-attach` / `ofono` / `pactl` doğrulamaları.
