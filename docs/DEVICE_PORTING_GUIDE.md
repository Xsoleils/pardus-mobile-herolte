# Pardus Mobile — Yeni Cihaz Portlama Rehberi

1. **Dizin Oluşturma:** `devices/<vendor>/<codename>/` altında `device.yaml` ve gerekiyorsa `kernel/`, `firmware/`, `services/` alt dizinlerini oluşturun.
2. **Şema Uyumu:** `device.yaml` dosyasını `devices/common/schemas/device-profile.schema.json` (v1.0) şemasına göre doldurun.
3. **Doğrulama:**
   ```bash
   python3 devices/common/scripts/validate-device-profile.py devices/<vendor>/<codename>/device.yaml
   DRY_RUN=1 DEVICE_PROFILE=<vendor>/<codename> bash scripts/build-pardus-mobile-rootfs.sh
   ```
4. **Kapsam Kuralı:** Fiziksel donanımda test edilmeyen özellikler için `untested` veya `unsupported` durumunu kullanın; yalnızca YAML eklemek çoklu cihaz desteği kanıtı değildir.
