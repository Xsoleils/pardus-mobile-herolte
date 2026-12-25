# Derleme ve Rootfs Oluşturma Kılavuzu (`docs/BUILDING.md`)

Bu belge; çalışma alanını yerel olarak doğrulama, Samsung Galaxy S7 (`herolte`, `aarch64`) için çapraz derleme yapma ve modüler cihaz profili destekli rootfs oluşturma adımlarını açıklar.

---

## 1. Barındırıcı (Host / WSL2) Gereksinimleri

### 1.1 Yerel Rust Derleme ve Test İçin
- Rust araç zinciri (`rustc`, `cargo`, `rustfmt`, `clippy`; önerilen `1.100+`, `edition = "2021"`).
- Geliştirme kütüphaneleri:
  - `pkg-config`
  - **GTK3 (kabuk için):** `libgtk-3-dev`, `libgtk-layer-shell-dev`
  - **GTK4 (eşlikçi uygulamalar için):** `libgtk-4-dev`
  - **Wayland:** `libwayland-dev`
- **Önemli PAM Notu:** `libpam0g-dev` (`pam_appl.h`) **gerekmez**. `crates/pardus-pure-core/src/auth.rs` çalışma zamanında `libc::dlopen("libpam.so.0")` kullandığından derleme zamanında PAM C başlıklarına bağımlılık yoktur.

### 1.2 ARM64 Çapraz Derleme ve Profil Araçları İçin
- `aarch64-linux-gnu-gcc` (`rustup target add aarch64-unknown-linux-gnu`)
- Hedef ARM64 sysroot (varsayılan `/home/gemini/pardus23-mobile-build/rootfs`, içinde `libgtk-3-dev`, `libgtk-4-dev`, `libgtk-layer-shell-dev`, `libwayland-dev` kurulu)
- `python3` + `python3-yaml` (`PyYAML`, üçüncü parti `jsonschema` gerekmez)
- `shellcheck`
- Tam rootfs inşası için ayrıca: `debootstrap`, `qemu-user-static` ve kök (`root`) yetkisi.

---

## 2. Yerel Doğrulama (x86_64 / WSL2)

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

shellcheck -S warning scripts/*.sh
bash -n scripts/*.sh
python3 -m py_compile scripts/*.py devices/common/scripts/*.py
python3 devices/common/scripts/validate-device-profile.py --all
```

---

## 3. Samsung Galaxy S7 (`aarch64`) İçin Çapraz Derleme

`scripts/build-rust-arm64.sh`, `PKG_CONFIG_ALLOW_CROSS=1` ve `PKG_CONFIG_SYSROOT_DIR="$SYSROOT"` ayarlarıyla `pardus-pure-shell`, `pardus-pure-settings`, `pardus-pure-files` ve `pardus-pure-calc` ikililerini `target/aarch64-unknown-linux-gnu/release/` altında üretir:

```bash
SYSROOT=/home/gemini/pardus23-mobile-build/rootfs bash scripts/build-rust-arm64.sh
```

> Not: `Cargo.toml` release profili `opt-level = "z"`, `lto = "thin"`, `codegen-units = 1`, `strip = true` kullanır.

---

## 4. Cihaz Profili Doğrulaması ve `DRY_RUN=1` Rootfs Kontrolü

`scripts/build-pardus-mobile-rootfs.sh`, kök yetkisi veya chroot değişikliği gerektirmeyen `--dry-run` / `DRY_RUN=1` kipini destekler:

```bash
# Fiziksel herolte profili için dry-run (profil doğrulama + eksik firmware/ikili raporu + manifest JSON)
DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh

# Sanal qemu/arm64-virt profili için dry-run
DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh
```

`DRY_RUN=1` kipinde betik:
1. `devices/common/scripts/validate-device-profile.py` ile `device.yaml` dosyasını doğrular.
2. `samsung/herolte` için `UT_VENDOR_IMG` / `UT_HALIUM_OVERLAY_DIR` ve `target/aarch64-unknown-linux-gnu/release/pardus-pure-*` varlığını kontrol eder.
3. Profilde `unsupported` veya `blocked` olarak işaretlenen donanım özelliklerini bildirir.
4. `devices/common/scripts/render-build-manifest.py` ile kimlik bilgisi içermeyen `build-manifest.json` özetini standart çıktıya yazar.

---

## 5. Tam Fiziksel `samsung/herolte` Rootfs Oluşturma

> **Uyarı:** `qemu/arm64-virt` (`support_tier != physical-prototype`) profilini `DRY_RUN=1` olmadan çalıştırmak kasıtlı olarak hata verir; sanal profil için tam rootfs kurulumu uygulanmamıştır.

Fiziksel `samsung/herolte` rootfs oluşturmak için (önce `scripts/build-rust-arm64.sh` çalıştırılmış olmalıdır):

```bash
sudo UT_VENDOR_IMG=/yol/vendor.img \
     UT_HALIUM_OVERLAY_DIR=/yol/halium-overlay \
     RUST_BIN_DIR="$(pwd)/target/aarch64-unknown-linux-gnu/release" \
     bash scripts/build-pardus-mobile-rootfs.sh /home/gemini/pardus23-mobile-build/rootfs
```

Adım `[5/6]` içinde betik:
- `scripts/pardus-splash.py` dosyasını `$ROOTFS/usr/local/bin/pardus-splash` olarak kurar.
- Bulunan `pardus-pure-{shell,settings,files,calc}` ikililerini `$ROOTFS/usr/bin/` altına (`0755`) kopyalar ve `/usr/bin/pardus-mobile-shell -> pardus-pure-shell` sembolik bağını oluşturur (ikili bulunamazsa sessizce atlamak yerine açık uyarı verir).
- `UT_VENDOR_IMG` ve `UT_HALIUM_OVERLAY_DIR` verilmişse rootfs içine kopyalar.
- `$ROOTFS/etc/pardus-mobile/build-manifest.json` meta veri bildirimini yazar (parola, SSH anahtarı veya özel veri içermez).

### SSH & Bölüm Güvenliği Hatırlatması
- `build-pardus-mobile-rootfs.sh` tarafından üretilen yeni bir rootfs, `/etc/ssh/sshd_config.d/99-pardus-mobile.conf` içinde `PermitRootLogin prohibit-password` ve `PasswordAuthentication no` ayarlar (`passwd -l root`, `pardus:pardus` + `chage -d 0 pardus`).
- Bu betik **yalnızca Pardus rootfs dizinini** hazırlar; `/dev/sda5` (`BOOT`), `/dev/sda6` (`RECOVERY`) veya `/dev/sda18` (Ubuntu Touch) bölümlerine yazmaz. Bölüm yedekleme/kurtarma işlemleri için [docs/KURTARMA.md](KURTARMA.md) belgesine uyulmalıdır.
