# Samsung Galaxy S7 (`herolte`) Proprietary Firmware & Android Overlay Artifacts

Proprietary vendor blobs (`vendor.img`, `android-rootfs.img`, BCM4359 Bluetooth `.hcd` firmware, and `/opt/halium-overlay`) are **not stored in this repository** due to redistribution/licensing constraints and binary size.

## Supplying Artifacts to `scripts/build-pardus-mobile-rootfs.sh`

Set environment variables when running the physical `herolte` rootfs build:

```bash
sudo UT_VENDOR_IMG=/path/to/vendor.img \
     UT_HALIUM_OVERLAY_DIR=/path/to/halium-overlay \
     bash scripts/build-pardus-mobile-rootfs.sh /home/gemini/pardus23-mobile-build/rootfs
```

If either variable is omitted during a build or `DRY_RUN=1`, the builder reports the missing firmware/overlay items clearly in both console output and `build-manifest.json` (`missing_firmware`).
