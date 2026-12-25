# Sınırlılıklar ve Teknik Kısıtlar (`RESEARCH/LIMITATIONS.md`)

> **Belge Kapsamı:** Bu belge, araştırmanın donanımsal, çekirdek düzeyindeki, güvenlik mimarisindeki ve istatistiksel geçerliliğindeki tüm doğrulanmış sınırlılıkları hiçbir işlevi gizlemeden açıklar.

---

## 1. Halium-11 ve Linux `3.18.140` Çekirdek Sınırlılıkları

1. **Eski Çekirdek Arayüzleri (`3.18.140`):**
   - Linux `4.14` ile gelen `/proc/<PID>/smaps_rollup` dosyası çekirdekte bulunmamaktadır; süreç bellek (`PSS`) ölçümleri `/proc/<PID>/smaps` üzerinden satır satır toplanmak zorundadır.
   - `/proc/config.gz` içinde `CONFIG_BACKPORT_BT_HCIVHCI` kapalıdır (`/dev/vhci` yoktur); standart `bluebinder` kullanılamadığı için `/dev/ttySAC1` üzerinde özel UART H4 (`herolte-bt-attach`) servisi gerekmektedir.
   - Çekirdekteki `overlayfs` `EINVAL` davranışı ve Samsung `usb_notify` 12 saniyelik `booting_delay` gecikmesi, `mount-android.sh` ve `/usr/bin/usb-tethering` içinde ek uyumluluk katmanları gerektirmiştir.
2. **IOMMU Ekran Tamponu Paniği (`13a10000.sysmmu`):**
   - `hwcomposer` etkinleştikten sonra `/dev/fb0` üzerinde `FBIOPAN_DISPLAY` çağrılması `decon_f` IOMMU çekirdek paniğini tetiklemektedir. Geliştirilen `scripts/pardus-splash.py` koruma kontrolleri kalıcı bir çekirdek sürücüsü yaması değil, tetikleyici yolu kapatan kullanıcı alanı önlemidir.
3. **Ses HAL ABI Farkı (`+0x0d0`):**
   - `herolte` `/android/system/lib64/hw/audio.hidl_compat.default.so` kitaplığı `open_output_stream` işaretçisini `+0x0d0` ofsetinde tuttuğundan modern `pulseaudio 16.1` / `droid-modern` ile uyumsuzdur ve `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` sürüm sabitlemesine bağımlıdır.

---

## 2. Kamera Alt Sisteminin Devre Dışı Olması (Workaround)

- Exynos 8890 `fimc-is2` V4L2 kamera sürücüsü `VIDIOC_ENUMINPUT` sorgularında sonsuz çekirdek döngüsüne girerek cihaz sıcaklığını artırmakta ve sistem kararlılığını bozmaktadır.
- Mevcut çözüm (`99-exynos8890-fimc-lock.rules`), `video*` ve `v4l-subdev*` düğümlerini `0600 root:root` izinleriyle kilitleyen **geçici bir udev yalıtımıdır**. Bu nedenle ön/arka kamera ve flaş alt sistemi çalışır durumda değildir (`blocked`).

---

## 3. Wayland Compositor Kilit Protokolü ve Güvenlik Sınırları

1. **`ext-session-lock-v1` Yokluğu:**
   - Hedef ortamdaki `phoc 0.28.0` ve `libwlroots7d 0.12.0` paketleri `zwlr_layer_shell_v1` ve `zwlr_foreign_toplevel_manager_v1` sunmakta, buna karşılık `ext-session-lock-v1` (wlroots `>= 0.16`) veya `wlr-session-lock-v1` protokollerini **desteklememektedir** (hem sysroot ikililerinde hem canlı `wayland-0` oturumunda doğrulanmıştır).
   - Sonuç olarak `pardus-pure-shell::lock` (`Layer::Overlay` + `KeyboardMode::Exclusive` + PAM) gerçek parola doğrulamalı **uygulama/kabuk katmanı kilit koruması** sağlar; ancak kabuk sürecinin çökmesi ve `systemd` tarafından yeniden başlatılması arasındaki kısa aralıkta alttaki pencerelerin geçici olarak açığa çıkmasını engelleyen **compositor-zorunlu oturum kilidi yalıtımını sağlamaz**.
2. **`set_minimized()` Desteklenmemesi:**
   - `phoc 0.28.0`, `zwlr_foreign_toplevel_handle_v1::set_minimized()` isteğini yoksaydığı için ana ekrana dönüş (`home_win`) `Layer::Top` / `Layer::Bottom` katman geçişleriyle simüle edilmektedir.
3. **Halium Aygıt İzinleri ve Kısıtsız LXC:**
   - `70-exynos8890.rules` içindeki grafik/IPC düğümleri (`mali0`, `ion`, `ump`, `fimg2d`, `binder`, `ashmem`) `0666` iznine sahiptir ve `/var/lib/lxc/android/config` `lxc.apparmor.profile = unconfined` kullanmaktadır. Bu durum tek kullanıcılı deneysel prototip için kabul edilse de çok kullanıcılı üretim ortamına uygun değildir.

---

## 4. İnşa Zamanı ile Canlı Cihaz Arasındaki Sapmalar

1. **SSH Yapılandırma Farkı:** `scripts/build-pardus-mobile-rootfs.sh` `PermitRootLogin prohibit-password` ve `PasswordAuthentication no` ayarlarını uygular; ancak daha önce kurulmuş canlı Galaxy S7 cihazı (ve eski yerel sysroot) `sshd -T` çıktısında hâlen `permitrootlogin yes` ve `passwordauthentication yes` çalıştırmaktadır. Uzaktan erişim kaybı riskine karşı canlı cihaz SSH ayarı kullanıcı onayı olmadan değiştirilmemiştir.
2. **İkili Dağıtım Farkı:** Faz 2 PAM kilit ekranı güvenlik kodu `aarch64` hedefi için derlenmiş ve 28/28 testle doğrulanmış olsa da, canlı cihazdaki `/usr/bin/pardus-pure-shell` (`857,040 B`, 23 Aralık) henüz yeni ikili (`922,576 B`) ile güncellenmemiştir.
3. **Kabuk Durum Yoklama ve Sıcaklık Okuma:** `crates/pardus-pure-core/src/system.rs` içindeki `collect_status()` her 5 sn'de `nmcli`/`bluetoothctl` alt süreçleri başlatmakta (`n=15` `idle` ortalaması `%1,40`, medyan `%0,80` CPU etkinliğine katkıda bulunmakta) ve `read_soc_temp_c()` `therm_zone0..4` yerine `thermal_zone0` (`max77854-fuelgauge`) okumaktadır.

---

## 5. İstatistiksel ve Deneysel Örneklem Sınırları

- **Tek Cihaz Örneklemi (`N = 1`):** Tüm fiziksel ölçümler tek bir Galaxy S7 (`herolte`) cihazından alınmıştır; sonuçlar diğer SoC veya Halium sürümlerine doğrudan genellenemez.
- **İki Modlu Açılış Dağılımı ve `herolte-bluetooth` Zamanlaması (`n = 10`):** Onaylı `10` yeniden başlatma denemesinde (`boot_trials.csv`) `total_s` `14.762s` (`Trial 2`) ile `27.356–28.125s` (`9` deneme; ortalama `26.288s`, medyan `27.474s`, `stddev = 4.056s`) arasında iki modlu davranış göstermiştir ve `9` denemede örnekleme anında `herolte-bluetooth=activating` gözlenmiştir. Ayrıca bu döngüler sıcak `ssh-reboot` ile gerçekleştirildiğinden tam güç-kesimli (battery-pull) soğuk açılıştan farklılık gösterebilir.
- **Kabuk Telemetrisi (`n = 15`, Yalnızca `idle`):** `results/shell_resource_trials.csv` `15` `idle` örneği içerir (`Trial 6` açılış-sonrası ısınma uç değeri `172,380 kB` VmRSS / `%9,19` CPU dahil); **`interaction` (aktif dokunmatik kullanım) telemetrisi kullanıcı tercihiyle atlanmıştır / çalıştırılmamıştır**.
- **Sanal Profil (`qemu/arm64-virt`):** Şema ve `DRY_RUN=1` inşa mantığı doğrulanmıştır; ancak sysroot `boot/` dizininde `virt` çekirdek/initrd imajı bulunmadığı için canlı QEMU önyükleme testi yürütülmemiştir.
- **Tamamlanmamış Donanım Testleri:** Fiziksel SIM arama/SMS/mobil veri, Bluetooth A2DP/HFP ses aktarımı, 3.5 mm kulaklık, `mem` derin uyku, fiziksel tuş basımları, GPS, NFC ve parmak izi henüz doğrulanmamıştır.
