# Araştırma Sorusu ve Kapsam (`RESEARCH/RESEARCH_QUESTION.md`)

> **Belge Kapsamı:** Bu belge, TÜBİTAK 2204-A (58. Dönem, 2026–2027) yazılım alanı araştırma raporu için kör hakemlik kurallarına uygun, teknik olarak doğrulanabilir araştırma başlığını, amacını, araştırma sorularını ve kapsam sınırlarını tanımlar.

---

## 1. Tarafsız ve Doğrulanabilir Proje Başlığı

- **Türkçe Başlık (Önerilen Resmî Başlık):**  
  **Halium-11 ve Linux 3.18.140 Çekirdeği Üzerinde Pardus 23 (ARM64) Kullanıcı Alanı Uyumluluğu, Rust/GTK3–GTK4 Mobil Kabuk Mimarisi ve Modüler Cihaz Profili Soyutlaması (`herolte` Prototipi)**
- **İngilizce Karşılık (Technical Title):**  
  *Pardus 23 (ARM64) Userspace Adaptation over Halium-11 / Linux 3.18.140, Modular Rust/GTK3–GTK4 Mobile Shell Architecture, and Versioned Device-Profile Abstraction (`herolte` Prototype)*
- **Proje Ana Alanı:** Yazılım
- **Tematik Alan:** Milli Teknoloji Hamlesi *(Alternatif: Sürdürülebilirlik / Elektronik Atığın Azaltılması)*
- **Anahtar Kelimeler:** Pardus 23, Halium 11, Wayland, Rust, Cihaz Profili Soyutlaması, Mobil Güvenlik

### Başlık Seçim İlkeleri (Bilimsel Dürüstlük)
Bu başlık kasıtlı olarak yalnızca deneysel olarak çalışılan alanı yansıtır:
1. **Çoklu fiziksel cihaz desteği iddia etmez:** Fiziksel doğrulama yalnızca tek bir cihaz modeli (`N = 1`, Samsung Galaxy S7 Exynos 8890 / `herolte`) üzerinde yapılmıştır; `qemu/arm64-virt` yalnızca şema ve kuru-çalıştırma (`DRY_RUN=1`) doğrulaması için tanımlanmış sanal-deneysel bir profildir.
2. **Ticari işletim sistemi hazır oluşu iddia etmez:** Çalışma, günlük kullanıma hazır eksiksiz bir telefon işletim sistemi değil; donanım uyumsuzluklarının kök neden analizi, güvenli kilit ekranı entegrasyonu ve modüler inşa mimarisi üzerine çalışan bir araştırma prototipidir.
3. **Tamamlanmayan gelecek çalışmaları tamamlanmış gibi sunmaz:** Fiziksel SIM/arama/SMS testleri, kamera sürücü yaması ve çalıştırılmayan `interaction`-durumu kabuk ölçümleri açıkça gelecek çalışma / sınırlılık olarak ayrılır.

---

## 2. Araştırma Problemi ve Motivasyonu

Üretici yazılım ve güvenlik desteği 2–4 yıl içinde sonlanan 64-bit ARM (`arm64`) akıllı telefonlar, sekiz çekirdekli işlemci, 4 GB RAM ve yüksek çözünürlüklü ekran gibi donanım kaynakları işlevsel kalmasına rağmen yazılımsal eskitme nedeniyle elektronik atığa (e-atık) dönüşmektedir. Öte yandan yerel açık kaynak ekosistemi açısından TÜBİTAK ULAKBİM tarafından geliştirilen **Pardus 23 (`yirmiuc`, `arm64`)** dağıtımının masaüstü dışındaki dokunmatik mobil donanımlarda nasıl uyarlanabileceğine dair uçtan uca doğrulanmış, tekrarlanabilir mühendislik çalışmaları sınırlıdır.

Bu araştırmada iki temel teknik engel ele alınmaktadır:
1. **Eski Üretici Çekirdeği ile Modern Kullanıcı Alanı Uyumsuzluğu:** `herolte` (Exynos 8890) donanımı üretici bağımlı **Linux 3.18.140** çekirdeğine bağlıdır. Modern Linux kullanıcı alanı bileşenleri (`systemd 252`, `phoc 0.28.0`, `PulseAudio`, `BlueZ 5.66`, `iio-sensor-proxy`) ile Android 11 tabanlı Halium-11/vendor katmanı arasında açılış kilitlenmeleri, IOMMU çekirdek panikleri, ses HAL ABI uyuşmazlıkları ve UART Bluetooth hataları ortaya çıkmaktadır.
2. **Prototip Kabuktan Güvenli ve Modüler Mimariye Geçiş İhtiyacı:** İlk arayüz prototiplerinde görülen kimlik doğrulamasız kilit ekranı atlama riski, birleşik olmayan inşa betiği varsayımları, tek-cihaza gömülü yapılandırma ve istatistiksel olarak yetersiz (`n=1`) performans iddialarının bilimsel yöntemle düzeltilmesi gerekmektedir.

---

## 3. Araştırma Soruları (Research Questions)

| Kod | Araştırma Sorusu | Doğrulama Yaklaşımı | Mevcut Kanıt Durumu |
|---|---|---|---|
| **AS-1** | **Halium-11 & microSD İzolasyonu:** Pardus 23 (`arm64`) kullanıcı alanı ve Droidian uyumluluk katmanı, cihazın dahili UFS/EFS/BOOT/RECOVERY bölümlerine zarar vermeden çıkarılabilir microSD (`/dev/mmcblk0p3`) üzerinde çalıştırılabilir mi? | Canlı cihaz üzerinde `systemd`, `lxc@android`, `android-mount` ve donanım alt sistemlerinin salt-okunur denetimi | **Doğrulandı** (seçilmiş alt sistemler tam/kısmen çalışıyor; kamera `udev` ile kapalı) |
| **AS-2** | **Kök Neden Analizi ile Çekirdek/HAL Uyumsuzluklarının Giderilmesi:** `bluebinder` açılış kilitlenmesi, `decon_f` / `13a10000.sysmmu` IOMMU paniği, PulseAudio `+0x0d0` ABI çökmesi, BCM4359 UART zaman aşımı ve `sensorfwd` yarışı kök neden analiziyle giderilebilir mi? | Çekirdek dökümü (`pstore`/coredump), `systemd-analyze`, `n = 10` onaylı açılış serisi, ses geri-döngü kaydı (`880 Hz`), `hciconfig` taraması ve `monitor-sensor` | **Doğrulandı** (`boot_trials.csv` `n = 10` `COMPLETE`: ortalama `26.288s`, `0` başarısız birim; iki modlu `14.762s` vs `27.36–28.13s` davranışı gözlendi) |
| **AS-3** | **Güvenli Rust/GTK3 Kabuk, GTK4 Uygulamalar ve Compositor Sınırları:** GTK3 + `gtk-layer-shell` tabanlı modüler Rust mobil kabuğu (`pardus-pure-shell`) ve GTK4 yardımcı uygulamaları, `libpam0g-dev` başlık dosyası olmayan cross-sysroot ortamında gerçek Linux-PAM kimlik doğrulaması, bellek sıfırlama ve hız sınırlama ile çalıştırılabilir mi? Compositor düzeyinde `ext-session-lock-v1` eksikliği nasıl sınırlandırılır? | `dlopen("libpam.so.0")` tabanlı `pardus-pure-core::auth`, `SecretBuffer` bellek sıfırlama, `LockController` durum makinesi, 8 otomatik güvenlik testi (`lock_security.rs`) ve canlı `wayland-0` protokol sorgusu | **Yazılım/Test Doğrulandı** (28/28 test + `aarch64` derleme + canlı `wayland-0` protokol doğrulaması; canlı cihazda PAM kilit ikilisi kurulumu beklemede) |
| **AS-4** | **Versiyonlu Cihaz Profili Soyutlaması:** Donanım gereksinimleri, firmware listeleri, güvenlik varsayılanları ve servis envanteri; mevcut `herolte` inşa yolunu bozmadan `schema_version: "1.0"` cihaz profilleriyle kök dosya sistemi inşa betiğinden (`build-pardus-mobile-rootfs.sh`) ayrıştırılabilir mi? | JSON şema/PyYAML doğrulayıcı (`validate-device-profile.py`), pozitif ve negatif testler, `DRY_RUN=1` inşa testleri (`samsung/herolte` ve `qemu/arm64-virt`) | **Statik ve Kuru-Çalıştırma Doğrulandı** (canlı QEMU önyüklemesi harici `virt` çekirdeği olmadığı için yürütülmedi) |
| **AS-5** | **Ampirik Performans ve Bellek Gerçekliği:** `pardus-pure-shell` sürecinin gerçek bellek ayak izi (`VmRSS` ve `PSS`), boşta CPU kullanımı, açılış süresi dağılımı ve ısıl profili tekrarlanabilir salt-okunur ve kontrollü ölçüm betikleriyle ölçüldüğünde önceki tek-nokta tahminleriyle nasıl farklılaşır? | `s7-probe-readonly.sh`, `s7-collect-trials.sh`, `/proc/<PID>/smaps` PSS toplaması, `summarize-trials.py`, `boot_trials.csv` (`n=10`) ve `shell_resource_trials.csv` (`n=15` `idle`) | **Doğrulandı (`idle` & açılış)** (`n=15` `idle` örneği `~27 MB` iddiasını çürüttü: ort. `VmRSS = 115,738.7 kB`, medyan `111,656.0 kB`, ort. `PSS = 88,142.4 kB`; `boot_trials.csv` `n=10` ort. `26.288s`; `interaction` durumu kullanıcı tercihiyle atlandı) |

---

## 4. Kapsam Dışı Tutulan Alanlar (Non-Goals)

Bilimsel dürüstlük ve kapsam netliği amacıyla aşağıdaki konular bu projenin mevcut sürümünün **kapsamı dışındadır**:
- Birden fazla fiziksel telefon modelinde (ör. Snapdragon veya MediaTek cihazlarda) donanım doğrulaması.
- Linux `3.18.140` çekirdek kaynağının yeniden derlenip `/dev/sda5` (`BOOT`) bölümüne yazılması (mevcut çalışmada kullanıcı onayı olmadan çekirdek flaşlama ve cihaz yeniden başlatma yasaklanmıştır).
- `exynos-fimc-is2` V4L2 kamera çekirdek sürücüsünün kaynak koddan yamalanması (mevcut durumda `udev 0600` ile güvenli kapatma uygulanmıştır).
- `phoc 0.28.0` / `libwlroots7d 0.12.0` yerine daha yeni `wlroots >= 0.16` derlenerek `ext-session-lock-v1` protokolünün birleştiriciye (compositor) eklenmesi.
- Tam hücresel günlük kullanım (SIM takılı arama, SMS, VoLTE, mobil veri, GPS, NFC, parmak izi).

---

## 5. Kör Hakemlik ve Etik Uyum Notu

TÜBİTAK 2204-A (2026–2027) kör değerlendirme kuralları gereğince bu araştırma belgelerinde öğrenci, danışman, okul, il veya kişisel kaynak kodu deposu/kullanıcı adı bilgileri yer almamaktadır. Tüm teknik kanıtlar göreli dosya yolları, tekrarlanabilir komut çıktıları ve cihaz kimliksiz deney kayıtlarıyla izlenebilir kılınmıştır.
