# TÜBİTAK 2204-A (58. Dönem / 2026–2027) Rapor Hazırlık ve Uyum Kontrol Listesi (`RESEARCH/REPORT_CHECKLIST.md`)

> **Belge Amacı:** Bu liste, `RESEARCH/` ve `FINAL/` belgelerinden nihai TÜBİTAK 2204-A başvuru PDF'lerinin üretilmesi sırasında 2026–2027 (58. Dönem) resmi kural ve kör hakemlik ölçütlerinin eksiksiz sağlanması için hazırlanmıştır.

---

## 1. Resmî 2026–2027 (58. Dönem) Biçim ve Yükleme Kuralları

| Kural | Resmî Gereklilik (2026–2027 Rehberi) | Mevcut Durum / Yapılacak İşlem |
|---|---|---|
| **Kapak Sayfası Yasağı** | Ayrı bir **kapak sayfası hazırlanmaz**. Rapor doğrudan üst bilgi bloğu (Proje Ana Alanı, Tematik Alan, Proje Adı — kişisel bilgi olmadan) ve ana başlıklarla başlar. | **KRİTİK DÜZELTME GEREKLİ:** Eski taslak `proje_raporu.pdf` Sayfa 1'de ayrı bir kapak sayfası içeriyordu; nihai PDF'de kaldırılmalıdır. |
| **Sayfa Sınırı** | Kaynakça dâhil **en az 2, en fazla 20 sayfa**. Sığmayan uzun günlükler, CSV tabloları ve ekran görüntüleri **Ek Belgeler** olarak ayrı yüklenir. | Hedef **10–15 sayfa** (ana rapor), ekran görüntüleri ve ayrıntılı tablolar `Ek Belgeler` PDF'sine ayrılmalıdır. |
| **Zorunlu Başlık Sırası** | `Özet` (150–250 kelime), `Amaç`, `Giriş`, `Yöntem`, `Bulgular`, `Sonuç ve Tartışma`, `Öneriler`, `Kaynakça` + `Yapay Zeka Araçları Kullanım Beyanı`. | `RESEARCH/{RESEARCH_QUESTION,METHODOLOGY,RESULTS,LIMITATIONS}.md` verileri bu sıraya göre derlenmelidir. |
| **Dosya Boyutu & Adı** | PDF boyutu **<= 10 MB**; dosya adı **<= 25 karakter** (Türkçe karakter/boşluksuz önerilir). | Önerilen adlar: `pardus_mobil_rapor.pdf` (**22 karakter**), `pardus_mobil_ekler.pdf` (**22 karakter**). |
| **Kör Hakemlik (Anonimlik)** | Öğrenci adı, danışman adı, okul adı, il/ilçe adı, kişisel e-posta, **kişisel GitHub kullanıcı adı / depo URL'si** kesinlikle yer almamalıdır. | Eski `tubitak_2204a_pardus_mobile_rapor.md` içindeki kişisel depo bağlantısı çıkarılmıştır. **Ek Kontrol:** Ekran görüntülerindeki (`step1_home.png`–`step7_lock.png`) üst durum çubuğunda görünen Wi-Fi ağ adı (SSID) kişisel isim çağrışımı yapıyorsa nihai Ek Belgeler PDF'sinden önce bulanıklaştırılmalı/kırpılmalı veya temiz oturum görüntüsü alınmalıdır; PDF dosya meta verileri (`Author`, `Creator`, `Producer`) `exiftool` / `qpdf` ile temizlenmelidir. |
| **Yapay Zeka Beyanı** | Üretken Yapay Zekâ araçları kullanıldıysa araç adı/sürümü, erişim tarihi, kullanım amacı ve kapsamını belirten **Yapay Zeka Araçları Kullanım Beyanı** bölümü zorunludur. | Eski `proje_raporu.pdf` içinde bu beyan eksikti; Bölüm 3'teki hazır şablon rapora eklenmelidir. |

---

## 2. Önceki Taslak (`proje_raporu.pdf`) Üzerinde Yapılacak Güncelleme Kontrol Listesi

Eski `proje_raporu.pdf` (10 sayfa) teknik dürüstlük açısından erken taslağa göre iyileştirilmiş olsa da, Faz 0–10 çalışması sonrasında şu maddeler güncellenmelidir:

- [ ] **1. Kapak sayfasını kaldır:** `proje_raporu.pdf` Sayfa 1'deki kapak düzenini kaldırıp raporu doğrudan `Proje Bilgileri` şerit başlığı + `ÖZET` ile başlat.
- [ ] **2. Başlığı güncelle:** Çoklu cihaz veya ticari ürün çağrışımı olmayan `RESEARCH/RESEARCH_QUESTION.md` içindeki tarafsız başlığı kullan.
- [ ] **3. `ÖZET` kelime sayısını doğrula:** `150–250` kelime aralığında tut; güncel `28/28` test, `n=10` açılış (`26.288s` ort. / `27.474s` medyan), `n=15` `idle` kabuk bellek/CPU verisi ve cihaz profili katkısını ekle.
- [ ] **4. Kilit ekranı bulgusunu güncelle (Faz 2):** Eski rapordaki "yukarı kaydırmalı kilit" tanımı yerine `dlopen("libpam.so.0")` PAM doğrulaması, `SecretBuffer` bellek sıfırlama, `5s/15s/30s` hız sınırlama, `KeyboardMode::Exclusive` ve `phoc 0.28.0` / `wlroots 0.12.0` üzerinde `ext-session-lock-v1` yokluğu sınırını açıkça yaz.
- [ ] **5. Modüler Cihaz Profili ve İnşa Entegrasyonunu ekle (Faz 4–5):** `devices/common/schemas/device-profile.schema.json` (`v1.0`), `validate-device-profile.py`, `samsung/herolte` ve `qemu/arm64-virt` (`DRY_RUN=1`) ayrımını ile `build-pardus-mobile-rootfs.sh` Rust ikili kurulum entegrasyonunu yöntem/bulgulara ekle.
- [ ] **6. Canlı Rust Kabuk Telemetrisini ekle (Faz 6):** `proje_raporu.pdf` Sayfa 9'daki "Rust kabuğun RSS/CPU ölçümü yapılmadı" notunu güncel `n=15` `idle` veriyle (`VmRSS` ort. `115,738.7 kB` / medyan `111,656.0 kB`, `PSS` ort. `88,142.4 kB`, `CPU` ort. `%1,40` / medyan `%0,80`, `SoC` ort. `43,3 °C`, `Trial 6` ısınma uç değeri dahil) güncelle; önceki `~27 MB` tahmininin çürütüldüğünü ve `interaction` testinin kullanıcı tercihiyle atlandığını belirt.
- [ ] **7. Açılış süresi istatistiğini (`n=10`) dürüstçe raporla:** `boot_trials.csv` (`COMPLETE`, `n=10`) verilerini (`total_s` ort. `26,288s`, medyan `27,474s`, `stddev = 4,056s`, min `14,762s`, maks `28,125s`, `0` başarısız birim) ve iki modlu dağılım ile `9/10` denemedeki `herolte-bluetooth=activating` gözlemini göster.
- [ ] **8. SSH ve ikili senkron farkını açıkla:** İnşa betiğindeki `PermitRootLogin prohibit-password` / `PasswordAuthentication no` ile canlı cihazdaki `sshd -T` (`yes` / `yes`) farkını ve canlı cihazdaki `857,040 B` kabuk ikilisinin güncel `922,576 B` PAM-kilitli ikiliden eski olduğunu belirt.
- [ ] **9. Yapay Zeka Araçları Kullanım Beyanı ekle:** Bölüm 3'teki beyan metnini rapora yerleştir.
- [ ] **10. Ek Belgeler & Meta Veri Temizliği:** Ekran görüntüleri, tam CSV tabloları ve komut çıktılarını `<= 10 MB` ve `<= 25` karakter adla (`pardus_mobil_ekler.pdf`) ayır; durum çubuğundaki Wi-Fi SSID görünürlüğünü ve PDF meta verilerini kontrol et.

---

## 3. Yapay Zeka Araçları Kullanım Beyanı (Rapora Doğrudan Eklenebilir Şablon)

> **YAPAY ZEKA ARAÇLARI KULLANIM BEYANI**
>
> Bu projenin geliştirme, kod denetimi ve raporlama süreçlerinde **üretken yapay zekâ destekli yazılım/araştırma asistanlarından** (büyük dil modeli tabanlı kodlama ve teknik yazım araçları, Aralık 2026 erişimi) yardımcı araç olarak yararlanılmıştır. Yapay zekâ araçlarının kullanım amacı ve kapsamı aşağıda şeffaf biçimde sınırlandırılmıştır:
>
> - **Kullanım Amacı ve Kapsamı:**
>   1. **Kod Yeniden Yapılandırma ve Modülerleştirme:** Rust çalışma alanı (`pardus-pure-core`, `pardus-pure-shell`) içinde PAM dinamik yükleme (`dlopen`), bellek sıfırlama (`SecretBuffer`), hız sınırlama durum makinesi (`LockController`) ve versiyonlu cihaz profili (`device.yaml`) doğrulama betiklerinin yapılandırılmasında yazılım geliştirme desteği alınmıştır.
>   2. **Otomatik Test ve Doğrulama Üretimi:** Kilit ekranı güvenlik sözleşmeleri (`lock_security.rs`), negatif şema doğrulama senaryoları ve `ShellCheck`/`clippy` uyumluluk kontrollerinin oluşturulmasında destek alınmıştır.
>   3. **Metin ve Belge Düzenleme:** Teknik dokümantasyonun, yöntem akışının ve TÜBİTAK 2204-A yazım kurallarına uygun yapısal düzenlemenin oluşturulmasında dil ve biçim desteği alınmıştır.
> - **İnsan Denetimi ve Bilimsel Sorumluluk:** Üretilen tüm kodlar, kabuk betikleri ve belgeler proje ekibi tarafından satır satır incelenmiş; tüm derleme kontrolleri (`cargo test`, `aarch64` çapraz derleme, `DRY_RUN=1`), canlı Samsung Galaxy S7 (`herolte`) üzerindeki salt-okunur ölçümler (`VmRSS`, `PSS`, `CPU`, `systemd-analyze`, `sshd -T`, `wayland-0`) ve donanım güvenlik sınırlarının doğrulanması doğrudan gerçek ortam ve cihaz çıktılarıyla teyit edilmiştir. Raporlanan hiçbir deneysel veri yapay zekâ tarafından üretilmemiştir; çalışmanın bilimsel doğruluğu ve tüm içeriği bütünüyle proje sorumluluğundadır.
