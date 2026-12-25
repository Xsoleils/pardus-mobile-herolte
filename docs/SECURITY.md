# Güvenlik Mimarisi ve Bilinen Sınırlar (`docs/SECURITY.md`)

Bu belge; Pardus Mobile (`herolte`) üzerindeki kimlik doğrulama, Wayland kompozitör kilit yalıtımı, SSH yapılandırması ve Halium 11 / Linux `3.18.140` platform risklerini hiçbir zafiyeti veya geçici çözümü gizlemeden açıklar.

---

## 1. Kilit Ekranı Kimlik Doğrulama Mimarisi (R2)

### 1.1 Giderilen Önceki Açık
Başlangıç denetiminde (`AUDIT/INITIAL_AUDIT.md`), `crates/pardus-pure-shell/src/lock.rs` dosyasındaki `GestureDrag::connect_drag_end` işleyicisinin yukarı kaydırma hareketinde (`dy < -80.0`) hiçbir parola veya PAM doğrulaması istemeden `lock_win.hide()` çağırıp `lock_visible = false` yaptığı saptanmıştı. Ayrıca `KeyboardMode::OnDemand` kullanılıyor ve `delete-event` / `unmap` koruması bulunmuyordu.

### 1.2 Güncel Güvenlik Tasarımı (`crates/pardus-pure-core/src/auth.rs` & `crates/pardus-pure-shell/src/lock.rs`)

1. **Linux-PAM Dinamik Bağlama (`LinuxPamBackend`):**
   - Hem WSL2 `amd64` derleme ortamında hem de ARM64 sysroot'ta `libpam0g-dev` (`pam_appl.h` ve `libpam.so` sembolik bağı) yüklü olmadığı için `auth.rs` derleme zamanında `-lpam` bağlamaz; çalışma zamanında `libc::dlopen("libpam.so.0", libc::RTLD_NOW)` üzerinden `LIBPAM_1.0` sembollerini (`pam_start`, `pam_authenticate`, `pam_acct_mgmt`, `pam_end`, `pam_strerror`) çözer.
   - Varsayılan PAM hizmeti `"login"`dir (`PARDUS_LOCK_PAM_SERVICE` ile değiştirilebilir). Hedef kullanıcı `libc::geteuid()` + `libc::getpwuid_r()` (yedek `$USER`/`$LOGNAME`) ile çözülür.
   - Hedef Pardus 23 sisteminde `/sbin/unix_chkpwd` ikilisi `-rwxr-sr-x root:shadow` (`2755`) yetkisine sahip olduğundan, `User=pardus` (`UID 1000`) altındaki kabuk kendi parolasını `pam_unix.so` ile doğrulayabilir.
   - Boş kullanıcı adı veya boş parola, `dlopen` çağrılmadan önce `AuthOutcome::EmptyCredentials` olarak reddedilir (`pam_unix.so nullok` ihtimali engellenir) ve `pam_authenticate` `PAM_DISALLOW_NULL_AUTHTOK` bayrağıyla çağrılır.
   - `pam_conversation` içinde `num_msg` sınır kontrolü (`1..=16`) yapılır; `PAM_PROMPT_ECHO_ON` beklenmeyen istemlerde `PAM_CONV_ERR` döner (asla gizli parolayı sızdırmaz); hata durumunda ayrılmış tüm C yanıt tamponları sıfırlanıp `libc::free` edilir.

2. **Hassas Bellek Sıfırlama (`SecretBuffer`):**
   - Parola baytları `SecretBuffer` içinde tutulur; `clear()` ve `Drop` işlemleri tahsis edilmiş tüm kapasite (`0..capacity()`) boyunca `std::ptr::write_volatile(..., 0u8)` + `std::sync::atomic::compiler_fence(Ordering::SeqCst)` uygular.
   - `fmt::Debug` çıktısı `"SecretBuffer([REDACTED])"` olarak maskelenir.
   - `lock.rs` parola gönderiminde `entry.text()` alındıktan hemen sonra GTK giriş kutusunu temizler (`entry.set_text("")`), PAM işlemini arka plan iş parçacığında (`std::thread::spawn`) yürütür ve sonucu `mpsc` + `glib::timeout_add_local` ile UI iş parçacığına aktarır (böylece `pam_faildelay` GTK3 arayüzünü dondurmaz).

3. **Sınırlı Geri Çekilme (`LockController`):**
   - Kalıcı kilitleme / DoS oluşturmadan kaba kuvvet denemelerini yavaşlatır:
     - `1–3` hatalı deneme: `0s` bekleme
     - `4–5` hatalı deneme: `5s` bekleme
     - `6–7` hatalı deneme: `15s` bekleme
     - `>= 8` hatalı deneme: en fazla `30s` bekleme (tavan)
   - Aktif bekleme süresindeyken `submit` arka ucu (`AuthBackend`) hiç çağırmadan `UnlockDecision::RateLimited` döner.
   - `lock()` çağrısı mevcut `failed_attempts` ve `cooldown_until` değerlerini sıfırlamaz (yeniden kilitleyerek hız sınırını aşma engellenir).
   - `PamUnavailable` veya `ServiceError` durumlarında oturum **fail-closed** (`is_locked = true`) kalır ve kullanıcıya hata mesajı gösterilir.

4. **Kabuk Katmanı UI Korumaları (`lock.rs` & `main.rs`):**
   - `gtk::Stack` içinde `"clock"` ve `"auth"` sayfaları ayrılmıştır; yukarı kaydırma yalnızca `"auth"` sayfasını açar ve OSK'yı gösterir, **asla `lock_win`'i gizlemez veya `lock_visible = false` yapmaz**.
   - `Layer::Overlay` + `KeyboardMode::Exclusive` ile odak alt pencerelere sızmaz.
   - `win.connect_delete_event`, `lock_visible == true` iken `glib::Propagation::Stop` döner.
   - `win.connect_unmap` ve `main.rs` içindeki `lock_ui.win.connect_hide`, `lock_visible == true` iken `top_win`/`nav_ui.win` çubuklarının geri gelmesini engeller ve `lock_win` penceresini `KeyboardMode::Exclusive` ile yeniden gösterir.

### 1.3 Kompozitör ve Dağıtım Sınırı (Dürüst Açıklama)
- **Kompozitör Protokol Eksikliği:** Hedef sistemdeki `phoc 0.28.0` / `libwlroots7d 0.12.0` ikili incelemesi (`strings` ve Wayland globals), `zwlr_layer_shell_v1` ve `zwlr_foreign_toplevel_manager_v1` protokollerinin bulunduğunu, ancak **`ext-session-lock-v1` ve `wlr-session-lock-v1` protokollerinin BULUNMADIĞINI** doğrulamıştır.
- **Güvenlik Anlamı:** `Layer::Overlay` + `KeyboardMode::Exclusive` + Linux-PAM, **gerçek kimlik doğrulamalı kabuk/uygulama katmanı kilit ekranı koruması** sağlar; **kompozitör düzeyinde `ext-session-lock-v1` yalıtımı sağlamaz**. Örneğin:
  - `pardus-pure-shell` süreci çökerse `systemd` (`Restart=always`, `RestartSec=3s`) kabuğu yeniden başlatana kadar açık uygulama pencereleri kısa süreliğine görünür kalabilir.
  - Çoklu ekran veya VT geçişi yalıtımı `phoc`/`wlroots` `>= 0.16` yükseltmesi olmadan garanti edilemez.
- **Canlı Cihaz Dağıtım Durumu:** Canlı Galaxy S7 üzerindeki `/usr/bin/pardus-pure-shell` ikilisi (`857.040 B`, `23 Aralık`) M2 güvenlik değişikliğinden önceki derlemedir. M2 korumalarının canlı cihazda etkin olması için `scripts/build-rust-arm64.sh` çıktısının cihaza kurulması gerekir.

---

## 2. SSH Yapılandırması — Derleme Zamanı vs. Çalışma Zamanı (R3)

| Ortam / Kaynak | `PermitRootLogin` | `PasswordAuthentication` | `PubkeyAuthentication` / Hesap Notu |
|---|---|---|---|
| **Derleme Betiği** (`scripts/build-pardus-mobile-rootfs.sh`, `f14d32c`) | `prohibit-password` | `no` | `passwd -l root`; `pardus` (UID 1000) oluşturulur ve ilk oturumda parola değişimi zorlanır (`chage -d 0 pardus`) |
| **Cihaz Profilleri** (`devices/*/*/device.yaml`) | `prohibit-password` (veya `no`) | `false` | `validate-device-profile.py` `ssh_permit_root_login: "yes"` değerini reddeder |
| **Yerel WSL2 Sysroot** (`/home/gemini/pardus23-mobile-build/rootfs/etc/ssh/sshd_config.d/99-pardus-mobile.conf`, `21 Aralık`) | `yes` | `yes` | `f14d32c` öncesi kök dosya sistemi |
| **Canlı Galaxy S7 Çalışma Zamanı (`sshd -T`, `2026-12-25` `10.15.19.82`)** | `permitrootlogin yes` | `passwordauthentication yes` | `pubkeyauthentication yes`, `usepam yes` — cihazda halen `f14d32c` öncesi imaj çalışmaktadır |

- **Operasyonel Karar:** Canlı Galaxy S7 üzerindeki `sshd` ayarları uzaktan SSH/USB RNDIS erişimini riske atmamak için **otomatik olarak değiştirilmemiştir**. Yeni bir rootfs kurulduğunda veya kullanıcı onayıyla senkronize edildiğinde `99-pardus-mobile.conf` anahtar-temelli (`prohibit-password` / `PasswordAuthentication no`) varsayılana geçecektir; bu geçiş öncesi `/home/pardus/.ssh/authorized_keys` (veya anahtar erişimi) doğrulanmalıdır.

---

## 3. Halium 11 & Linux `3.18.140` Platform Riskleri

| Risk / Sınır | Konum / Kanıt | Etki ve Sınıflandırma |
|---|---|---|
| **Geniş Aygıt Düğümü İzinleri (`0666`)** | `scripts/build-pardus-mobile-rootfs.sh` (`70-exynos8890.rules`: `mali0`, `ion`, `ump`, `fimg2d`, `mobicore-user`, `binder`, `hwbinder`, `vndbinder`, `anbox-*`, `ashmem`) | **Platform Prototip Kısıtı:** `libhybris`/`phoc` erişimi için Droidian/Halium kalıbından devralınmıştır; tek kullanıcılı prototipte yerel IPC/sürücü saldırı yüzeyini genişletir |
| **Kısıtlanmamış Android LXC (`unconfined`)** | `/var/lib/lxc/android/config` (`lxc.apparmor.profile = unconfined`) | **Platform Prototip Kısıtı:** Halium 11 / `3.18.140` ortamında AppArmor profili uygulanmamıştır |
| **Kamera Düğümü Kilidi (`0600`)** | `99-exynos8890-fimc-lock.rules` | **Geçici Çözüm (`blocked`):** `fimc-is2` `VIDIOC_ENUMINPUT` çekirdek döngüsünü önlemek için kamera erişimi kapatılmıştır |
| **Derleme Bildirimi Güvenliği** | `devices/common/scripts/render-build-manifest.py` | **Kontrol:** `/etc/pardus-mobile/build-manifest.json` dosyasına hiçbir parola, SSH anahtarı veya özel kimlik bilgisi yazılmaz |

---

## 4. Donanım & Bölüm Koruma Kuralları

- `c:\Users\Admin\Desktop\ios16s7\backups\` içeriğine **ASLA** dokunulmaz.
- `/dev/sda6` (`RECOVERY`), `/dev/sda14`, `/dev/sda18` (Ubuntu Touch), `EFS`, `CPEFS` ve `PARAM` bölümlerine **ASLA** yazılmaz.
- `/dev/sda5` (`BOOT`) flaşlama veya cihazı `reboot`/`poweroff` etme işlemleri, o turda **açık kullanıcı onayı** ve flaş öncesi/sonrası **SHA-256** doğrulaması olmadan **ASLA** yapılmaz (bkz. [KURTARMA.md](KURTARMA.md)).
