# Pardus Mobile — Exynos 8890 (`herolte`) Mainline / Custom Linux Yol Haritası

> **Amaç:** Halium 11 + Android `3.18.140` çekirdek bağımlılığından kurtularak uzun vadede doğrudan mainline Linux çekirdeği (6.x) üzerinde çalışan, cihazdan bağımsız bir Pardus Mobile platformuna geçişin teknik boşluk analizini ve güvenli araştırma protokolünü tanımlamak.

## 1. Mevcut Halium 11 (`3.18.140`) Bağımlılık Envanteri

| Alt Sistem | Mevcut Halium/Android Katmanı (`3.18.140`) | Mainline Linux (`6.x`) Karşılığı | Geçiş Zorluğu |
|---|---|---|---|
| **Ekran / Kompozitör** | `libhybris` + `android-service@hwcomposer` + `phoc` | DRM/KMS (`exynos-drm` DECON + DSIM) + `phoc`/`wlroots` | Yüksek (Panel/DECON zamanlaması & DT) |
| **GPU (3D Hızlandırma)** | `libhybris` + `mali.ko` (`r12p0`/`r28p0` ikili blob) | Açık kaynak **Panfrost** (`Mali-T880 MP12`) + Mesa | Orta-Yüksek (DVFS/OPP & IOMMU DT) |
| **Ses** | `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` + `droid-hidl` | ASoC (`CS47L91` Arizona codec) + ALSA UCM2 + PipeWire/PA | Yüksek (DSP firmware & UCM profilleri) |
| **Modem / RIL** | `cbd` + `rild` + `ofono 1.24` (`ofono-ril-binder-plugin`) | Shannon 335 IPC sürücüsü / `ModemManager` | Çok Yüksek (Kapalı IPC/firmware protokolü) |
| **Bluetooth** | `/dev/ttySAC1` + `herolte-bt-attach` (`bcm4359C0_semco.hcd`) | `hci_bcm` serdev + `exynos-tty` (`DT` `bluetooth` düğümü) | Orta (`bt_wake`/GPIO & serdev DT) |
| **Wi-Fi** | `brcmfmac` + Android firmware yolu | Mainline `brcmfmac` + `linux-firmware` | Düşük-Orta |
| **Kamera** | `fimc-is2` (şu an `0600` ile kilitli) | V4L2 + `libcamera` | Çok Yüksek |
| **Sensörler** | `sensorfwd` + Halium HIDL | `IIO` (`K6DS3TR`, `TMD4904`) + `iio-sensor-proxy` | Düşük-Orta |

## 2. Topluluk Mainline Durumu (Exynos 8890 / `herolte`)

- Resmi Linus Torvalds mainline ağacında Samsung Exynos 8890 için tam destek birleştirilmemiştir.
- Topluluk tabanlı **Exynos-Theseus** ve bağımsız geliştirici ağaçları, Linux **6.x** (6.12–6.18) üzerinde şu bileşenlerde ilerleme kaydetmiştir:
  - **CPU:** 8 çekirdek (Samsung Mongoose M1 + Cortex-A53 kümeleri) ve SMP açılışı.
  - **GPU:** **Panfrost** üzerinden Mali-T880 MP12 3D hızlandırma.
  - **Çevre Birimleri:** Depolama, USB, Wi-Fi, Bluetooth, temel ekran/dokunmatik ve pil şarj raporlaması; **postmarketOS** ve yerel **Ubuntu** açılışları topluluk tarafından gösterilmiştir.

## 3. Güvenli ve İzole Araştırma Protokolü (`AGENTS.md` Uyumlu)

1. **Çalışan Sistemi Koru:** `/dev/sda5` (`BOOT`), `/dev/sda6` (`RECOVERY`), `/dev/sda18` (Ubuntu Touch) ve `/dev/mmcblk0p3` (Pardus Halium rootfs) üzerine **asla doğrudan mainline deneme yazılmaz**.
2. **İzole Derleme Hedefi:** Mainline `Image` + `exynos8890-herolte.dtb` çapraz derlemesi ayrı bir çıktı dizininde (`build/mainline-herolte/`) tutulur.
3. **Ayrı Test Ortamı:** Fiziksel test yalnızca ayrı bir **test microSD kartı** ve onaylı, SHA-256 doğrulamalı geçici `BOOT` yedeği ile yapılır.
4. **Öncelik Sırası:**
   - Aşama M1: Mainline DTS (`exynos8890-herolte.dts`) + UART/USB RNDIS konsol açılışı.
   - Aşama M2: `exynos-drm` + `Panfrost` ile grafik oturum (`pardus-pure-shell` — Halium olmadan).
   - Aşama M3: `hci_bcm` serdev Bluetooth + `brcmfmac` Wi-Fi + `IIO` sensörler.
   - Aşama M4: ASoC `CS47L91` ses ve Shannon modem araştırması.
