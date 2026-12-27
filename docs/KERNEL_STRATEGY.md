# Pardus Mobile — Çekirdek Stratejisi (`herolte` & Exynos 8890 Mainline Araştırması)

> **Sınıflandırma Kuralı:** Bu belgedeki mainline/custom kernel maddeleri **DOCUMENTED BUT UNVERIFIED** veya **PLANNED** durumundadır; fiziksel Galaxy S7 üzerinde yalnızca Halium 11 (`3.18.140`) çekirdeği **VERIFIED ON PHYSICAL HARDWARE** durumundadır.

## 1. Mevcut Çekirdek Mimarisi (Uyumluluk Hattı — `VERIFIED ON PHYSICAL HARDWARE`)
- **Çekirdek:** Linux `3.18.140-g71309f857e27-dirty` (`arm64`), Halium 11 uyarlaması.
- **Önyükleme:** `/dev/sda5` (`BOOT`, Ubuntu Touch `/dev/sda18` ile ortak); Pardus kök dosya sistemi microSD `/dev/mmcblk0p3` üzerinde.

## 2. Exynos 8890 Mainline Uyumluluk Matrisi (`DOCUMENTED BUT UNVERIFIED`)

| Donanım | Mevcut Çekirdek (`3.18.140`) | Mainline Durumu | Kanıt / Kaynak URL | Zorluk |
|---|---|---|---|---|
| **CPU (M1 + Cortex-A53)** | Supported through vendor code | Partially supported | Topluluk ağaçları (*Exynos-Theseus*: `https://github.com/Exynos-Theseus`) | Orta |
| **GPU (ARM Mali-T880 MP12)** | Supported through vendor code | Partially supported | Mainline **Panfrost** (`https://docs.mesa3d.org/drivers/panfrost.html`) + DT OPP/IOMMU | Orta-Yüksek |
| **Ekran (DECON + DSIM)** | Supported through vendor code | Partially supported | `exynos-drm` (`https://docs.kernel.org/gpu/exynos.html`), panel DT uyarlaması gerekir | Yüksek |
| **Dokunmatik (`sec_touchscreen`)** | Supported through vendor code | Partially supported | Input/I2C sürücüleri (`https://docs.kernel.org/input/`) | Orta |
| **Depolama (UFS / microSD)** | Supported through vendor code | Partially supported | Exynos UFS & DW-MMC sürücüleri (`https://docs.kernel.org/scsi/ufs.html`) | Orta |
| **USB (DWC3 / RNDIS)** | Supported through vendor code | Partially supported | `dwc3-exynos` mainline mevcut, gadget DT gerekir | Orta |
| **Wi-Fi (`brcmfmac`)** | Supported through vendor code | Supported upstream | `brcmfmac` (`https://wireless.wiki.kernel.org/en/users/drivers/brcm80211`) | Düşük-Orta |
| **Bluetooth (`BCM4359`)** | **Verified on this S7 (`3/3` cold boot, `3.18.140` + `CRTSCTS=False`; does NOT prove mainline)** | Partially supported (`DOCUMENTED BUT UNVERIFIED`) | `hci_bcm` serdev + `bt_wake` GPIO DT düğümü | Orta |
| **Ses (`CS47L91`)** | Partially supported | Unsupported / Unknown | ASoC Madera/Arizona + DSP firmware + UCM2 | Yüksek |
| **Modem (Shannon 335)** | Partially supported (`ofono` RIL) | Unsupported | Kapalı IPC/firmware protokolü | Çok Yüksek |
| **Kamera (`fimc-is2`)** | Unsupported (`0600` kilitli) | Unsupported | Kapalı ISP; upstream `libcamera` desteği yok | Çok Yüksek |
| **Güç Yönetimi & Suspend** | Partially supported | Unknown | PMIC (`S2MPS15`/`S2MPB02`) & `mem` derin uyku doğrulanmalı | Yüksek |

## 3. Aşamalı Geçiş & Geri Dönüş Stratejisi (`PLANNED`)
1. **Çalışan Hattı Koru:** Halium 11 (`3.18.140`) `/dev/sda5` üzerinde korunur; doğrulanmamış mainline imajı fiziksel cihaza flaşlanmaz.
2. **İzole Derleme & Test:** Mainline `Image` (`6.18 LTS` hedef araştırma adayı) + `exynos8890-herolte.dtb` ayrı çıktı dizininde derlenir; fiziksel test yalnızca ayrı test microSD kartıyla veya SHA-256 doğrulamalı `BOOT` yedeği sonrası yapılır.
3. **Bileşen Portlama Sırası & Risk Özeti (`DOCUMENTED BUT UNVERIFIED`):**
   - **Aşama 1 (Düşük-Orta Risk):** `exynos8890` SMP + `uart1` (`ttySAC1`) + `dwc3-exynos` USB RNDIS konsol açılışı.
   - **Aşama 2 (Orta-Yüksek Risk):** `exynos-drm` (`DECON` + `DSIM` panel zamanlaması) + `Panfrost` (`Mali-T880 MP12` OPP/IOMMU DT).
   - **Aşama 3 (Orta Risk):** `hci_bcm` serdev Bluetooth (`bcm4359C0_semco.hcd`, `bt_en`/`bt_wake`/`bt_hostwake` DT) + `brcmfmac` Wi-Fi.
   - **Aşama 4 (Yüksek-Çok Yüksek Risk):** ASoC `CS47L91` ses (DSP firmware + ALSA UCM2) ve `Shannon 335` modem (kapalı IPC protokolü).
