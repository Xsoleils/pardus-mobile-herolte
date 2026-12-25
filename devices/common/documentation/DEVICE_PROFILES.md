# Pardus Mobile Modular Device Profile Architecture (`schema_version: "1.0"`)

This directory defines a minimal, versioned device-profile contract for Pardus Mobile (`arm64`), decoupling device metadata, kernel requirements, firmware blob manifests, and systemd/udev unit inventory from the rootfs builder (`scripts/build-pardus-mobile-rootfs.sh`).

## 1. Directory Layout

```text
devices/
├── common/
│   ├── documentation/DEVICE_PROFILES.md
│   ├── schemas/device-profile.schema.json
│   └── scripts/
│       ├── validate-device-profile.py
│       └── render-build-manifest.py
├── samsung/
│   └── herolte/
│       ├── device.yaml
│       ├── firmware/{README.md,firmware-manifest.yaml}
│       ├── kernel/{README.md,kernel-requirements.yaml}
│       └── services/services-manifest.yaml
└── qemu/
    └── arm64-virt/
        ├── device.yaml
        └── README.md
```

## 2. Schema v1.0 Contract

Every `devices/<vendor>/<codename>/device.yaml` must conform to `devices/common/schemas/device-profile.schema.json` (`schema_version: "1.0"`):

- **`schema_version`**: Exact string `"1.0"`.
- **`device`**: `id` (`<vendor>/<codename>`), `vendor`, `model`, `codename`, `arch` (`"arm64"`), `support_tier` (`"physical-prototype"` or `"virtual-experimental"`), `description`.
- **`boot`**: `kernel_version`, `adaptation` (`"halium-11"` or `"mainline-virt"`), `rootfs_target`, `partition_notes`, `cmdline_or_dtb`.
- **`display`**: `compositor` (`"phoc"`), `width_px` (`> 0`), `height_px` (`> 0`), `refresh_hz` (`> 0`), `scale` (`>= 1`), `outputs` (non-empty list), `session_lock_protocol`.
- **`security`**:
  - `ssh_permit_root_login`: `"prohibit-password"` or `"no"` (rejects `"yes"`).
  - `ssh_password_auth`: boolean (`false` for build-time hardened profile).
  - `pam_service`: e.g. `"login"`.
  - `lock_mechanism`: e.g. `"gtk-layer-shell-overlay-pam-no-ext-session-lock"`.
- **`features`**: Map of subsystem keys -> `{ status, backend, notes }`, where `status` is one of `supported`, `partial`, `blocked`, `unsupported`, `untested`.
- **`firmware`**: `{ required_blobs: [{ name, target_path, source, optional }], overlay_dir_required }`.
- **`services`**: `{ systemd_enable, systemd_dropins, udev_rules }`.

## 3. Validation & Build Manifest Commands

Both Python utilities use **Python stdlib + `PyYAML` only** (no `jsonschema` dependency) so they run cleanly in WSL2, Debian/Pardus, and GitHub Actions CI (`python3-yaml`):

```bash
# Validate all repository device profiles
python3 devices/common/scripts/validate-device-profile.py --all

# Validate a specific profile
python3 devices/common/scripts/validate-device-profile.py devices/samsung/herolte/device.yaml

# Dry-run rootfs build validation (no root required, no filesystem mutation)
DRY_RUN=1 DEVICE_PROFILE=samsung/herolte bash scripts/build-pardus-mobile-rootfs.sh
DRY_RUN=1 DEVICE_PROFILE=qemu/arm64-virt bash scripts/build-pardus-mobile-rootfs.sh
```

During rootfs builds (or `DRY_RUN=1`), `devices/common/scripts/render-build-manifest.py` generates a sanitized `build-manifest.json` (`$ROOTFS/etc/pardus-mobile/build-manifest.json`) containing only build metadata (`profile_id`, `schema_version`, `arch`, `support_tier`, `git_commit`, `build_timestamp_utc`, `dry_run`, `installed_rust_binaries`, `missing_firmware`, `unsupported_features`) and **zero credentials, private keys, or user passwords**.

## 4. Support Tier Separation

- **`physical-prototype` (`samsung/herolte`)**: Target with an implemented Halium-11/Pardus-23 rootfs assembly path in `scripts/build-pardus-mobile-rootfs.sh`. Hardware subsystems are explicitly separated into `supported`, `partial`, `blocked`, and `untested` matching `AUDIT/INITIAL_AUDIT.md`.
- **`virtual-experimental` (`qemu/arm64-virt`)**: Schema and dry-run build-logic reference target only. Non-dry-run execution of `scripts/build-pardus-mobile-rootfs.sh` fails cleanly rather than executing `herolte`-specific chroot/Halium steps, and live QEMU boot requires a separate arm64 `virt` kernel/initrd/rootfs artifact.
