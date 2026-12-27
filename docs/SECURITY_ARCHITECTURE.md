# Pardus Mobile — Güvenlik Mimarisi

## 1. Tehdit Modeli ve Güvenlik Sınırları
- **Fiziksel Erişim (`DOCUMENTED BUT UNVERIFIED` koruma):** Çıkarılabilir microSD (`/dev/mmcblk0p3`) şifresizdir (LUKS2 yok).
- **Ağ / Uzaktan Erişim (`IMPLEMENTED` / `VERIFIED ON PHYSICAL HARDWARE`):** USB RNDIS (`10.15.19.82`) ve Wi-Fi üzerinden SSH açıktır.

## 2. Kimlik Doğrulama ve Kilit Ekranı (`crates/pardus-pure-core/src/auth.rs`, `crates/pardus-pure-shell/src/lock.rs`)
- **PAM Doğrulama (`IMPLEMENTED` + `TESTED IN CI`):** `auth.rs` `dlopen("libpam.so.0")` üzerinden `login` servisiyle `PAM_DISALLOW_NULL_AUTHTOK` bayrağıyla doğrular.
- **Bellek Güvenliği (`IMPLEMENTED` + `TESTED IN CI`):** `SecretBuffer::clear()` (`auth.rs:80-94`) tüm `capacity` baytlarını `ptr::write_volatile` + `compiler_fence(Ordering::SeqCst)` ile sıfırlar; `Drop` üzerinde otomatik çalışır.
- **Hız Sınırlama & Disk Kalıcılığı (`IMPLEMENTED` + `TESTED`):** `LockController` (`auth.rs:635-760`) `0..=3 -> 0s`, `4..=5 -> 5s`, `6..=7 -> 15s`, `>=8 -> 30s` geri çekilme uygular ve `LockController::new_with_persistence()` üzerinden `0600` izinli atomik durum dosyasına (`$XDG_STATE_HOME/pardus-pure/lock_state`) yazar. Kabuk yeniden başlatıldığında başarısız giriş sayacı ve aktif bekleme süresi korunur; bozuk dosyada kalıcı DoS oluşmadan güvenli kurtarma yapılır (`r2_9` testi doğrulandı).
- **Kompozitör Sınırı (`VERIFIED` kısıt):** `phoc 0.28.0` (`libwlroots7d 0.12.0`) **`ext-session-lock-v1` veya `wlr-session-lock-v1` desteklemez** (`lock.rs:94-99`). `Layer::Overlay` + `KeyboardMode::Exclusive` yalnızca uygulama/kabuk katmanı kilididir; kompozitör düzeyinde izole oturum kilidi değildir.

## 3. SSH Yapılandırma Tutarsızlığı (`VERIFIED` fark)
- `scripts/build-pardus-mobile-rootfs.sh` derleme zamanında `PermitRootLogin prohibit-password` ve `PasswordAuthentication no` yazar.
- Canlı S7 `sshd -T` ise `permitrootlogin yes` ve `passwordauthentication yes` raporlar (uzaktan erişim güvenliği için körü körüne değiştirilmemiştir).
