# Yedekleme ve Kurtarma Rehberi (`herolte` / SM-G930F)

## 1. Kritik Bölüm Uyarıları
- **ASLA** `EFS` (IMEI), `CPEFS`, `PARAM` veya `RECOVERY` (`/dev/sda6`) bölümlerine yazmayın.
- **Ortak `BOOT` (`/dev/sda5`):** Dahili depolamadaki Ubuntu Touch (`/dev/sda18`) ile microSD'deki Pardus Mobile (`/dev/mmcblk0p3`) aynı `BOOT` bölümünü paylaşır. Herhangi bir `BOOT` flaşlamasından önce mutlaka cihaz üzerinde yedek alın ve yazım sonrası `sha256sum` ile doğrulayın.

## 2. Flaşlama Öncesi Zorunlu Yedekleme (TWRP / Kurtarma Modu)
```bash
dd if=/dev/block/sda5 of=/sdcard/boot_backup.img bs=4096
sha256sum /dev/block/sda5 /sdcard/boot_backup.img
```

## 3. Ubuntu Touch / Android'e Geri Dönüş
1. Cihazı Kurtarma Moduna (`Ses Açma + Home + Güç`) alın.
2. Önceden alınan `boot_backup.img` yedeğini `/dev/block/sda5` üzerine geri yazın:
   ```bash
   dd if=/sdcard/boot_backup.img of=/dev/block/sda5 bs=4096
   sync
   sha256sum /dev/block/sda5 /sdcard/boot_backup.img
   ```
3. `reboot` ile cihazı yeniden başlatın.
