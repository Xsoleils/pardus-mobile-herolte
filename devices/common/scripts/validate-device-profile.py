#!/usr/bin/env python3
"""Validate Pardus Mobile device profile YAML files against schema v1.0.

Uses Python standard library + PyYAML only (no third-party jsonschema package).
"""

from __future__ import annotations

import argparse
import math
from pathlib import Path
import re
import sys
from typing import Any

import yaml

SUPPORTED_SCHEMA_VERSION = "1.0"
VALID_ARCHES = ("arm64",)
VALID_SUPPORT_TIERS = ("physical-prototype", "virtual-experimental")
VALID_ADAPTATIONS = ("halium-11", "mainline-virt")
VALID_COMPOSITORS = ("phoc",)
VALID_SSH_ROOT_LOGIN = ("prohibit-password", "no")
VALID_FEATURE_STATUSES = ("supported", "partial", "blocked", "unsupported", "untested")
DEVICE_ID_RE = re.compile(r"^[a-z0-9-]+/[a-z0-9-]+$")


def _is_non_empty_str(val: Any) -> bool:
    return isinstance(val, str) and len(val.strip()) > 0


def _is_strict_int(val: Any) -> bool:
    return isinstance(val, int) and not isinstance(val, bool)


def _is_strict_number(val: Any) -> bool:
    return isinstance(val, (int, float)) and not isinstance(val, bool) and math.isfinite(float(val))


def _check_keys(
    obj: Any,
    section: str,
    required: tuple[str, ...],
    errors: list[str],
    *,
    allow_extra: bool = False,
) -> dict[str, Any] | None:
    if not isinstance(obj, dict):
        errors.append(f"{section}: expected mapping/object, got {type(obj).__name__}")
        return None
    for key in required:
        if key not in obj:
            errors.append(f"{section}.{key}: missing required key")
    if not allow_extra:
        extra = sorted(set(obj.keys()) - set(required))
        for key in extra:
            errors.append(f"{section}.{key}: unexpected key (not allowed by schema v{SUPPORTED_SCHEMA_VERSION})")
    return obj


def _require_non_empty_str(obj: dict[str, Any], section: str, key: str, errors: list[str]) -> str | None:
    if key not in obj:
        return None
    val = obj[key]
    if not _is_non_empty_str(val):
        errors.append(f"{section}.{key}: expected non-empty string, got {val!r}")
        return None
    return val


def _require_bool(obj: dict[str, Any], section: str, key: str, errors: list[str]) -> bool | None:
    if key not in obj:
        return None
    val = obj[key]
    if not isinstance(val, bool):
        errors.append(f"{section}.{key}: expected boolean, got {val!r}")
        return None
    return val


def _require_str_list(
    obj: dict[str, Any],
    section: str,
    key: str,
    errors: list[str],
    *,
    min_items: int = 0,
) -> None:
    if key not in obj:
        return
    val = obj[key]
    if not isinstance(val, list):
        errors.append(f"{section}.{key}: expected list of strings, got {type(val).__name__}")
        return
    if len(val) < min_items:
        errors.append(f"{section}.{key}: expected at least {min_items} item(s), got {len(val)}")
    for idx, item in enumerate(val):
        if not _is_non_empty_str(item):
            errors.append(f"{section}.{key}[{idx}]: expected non-empty string, got {item!r}")


def validate_profile_data(data: Any) -> list[str]:
    """Return a list of validation error strings for a parsed YAML profile."""
    errors: list[str] = []
    top_required = (
        "schema_version",
        "device",
        "boot",
        "display",
        "security",
        "features",
        "firmware",
        "services",
    )
    root = _check_keys(data, "root", top_required, errors)
    if root is None:
        return errors

    # schema_version
    if "schema_version" in root:
        sv = root["schema_version"]
        if not isinstance(sv, str) or sv != SUPPORTED_SCHEMA_VERSION:
            errors.append(
                f"schema_version: expected exact string {SUPPORTED_SCHEMA_VERSION!r}, got {sv!r}"
            )

    # device
    dev = _check_keys(
        root.get("device"),
        "device",
        ("id", "vendor", "model", "codename", "arch", "support_tier", "description"),
        errors,
    ) if "device" in root else None
    if dev is not None:
        dev_id = _require_non_empty_str(dev, "device", "id", errors)
        if dev_id is not None and not DEVICE_ID_RE.match(dev_id):
            errors.append(f"device.id: must match '<vendor>/<codename>' lowercase pattern, got {dev_id!r}")
        _require_non_empty_str(dev, "device", "vendor", errors)
        _require_non_empty_str(dev, "device", "model", errors)
        _require_non_empty_str(dev, "device", "codename", errors)
        _require_non_empty_str(dev, "device", "description", errors)
        arch = _require_non_empty_str(dev, "device", "arch", errors)
        if arch is not None and arch not in VALID_ARCHES:
            errors.append(f"device.arch: unsupported architecture {arch!r}; expected one of {VALID_ARCHES}")
        tier = _require_non_empty_str(dev, "device", "support_tier", errors)
        if tier is not None and tier not in VALID_SUPPORT_TIERS:
            errors.append(
                f"device.support_tier: invalid value {tier!r}; expected one of {VALID_SUPPORT_TIERS}"
            )

    # boot
    boot = _check_keys(
        root.get("boot"),
        "boot",
        ("kernel_version", "adaptation", "rootfs_target", "partition_notes", "cmdline_or_dtb"),
        errors,
    ) if "boot" in root else None
    if boot is not None:
        _require_non_empty_str(boot, "boot", "kernel_version", errors)
        adaptation = _require_non_empty_str(boot, "boot", "adaptation", errors)
        if adaptation is not None and adaptation not in VALID_ADAPTATIONS:
            errors.append(
                f"boot.adaptation: invalid value {adaptation!r}; expected one of {VALID_ADAPTATIONS}"
            )
        _require_non_empty_str(boot, "boot", "rootfs_target", errors)
        _require_non_empty_str(boot, "boot", "partition_notes", errors)
        _require_non_empty_str(boot, "boot", "cmdline_or_dtb", errors)

    # display
    display = _check_keys(
        root.get("display"),
        "display",
        ("compositor", "width_px", "height_px", "refresh_hz", "scale", "outputs", "session_lock_protocol"),
        errors,
    ) if "display" in root else None
    if display is not None:
        compositor = _require_non_empty_str(display, "display", "compositor", errors)
        if compositor is not None and compositor not in VALID_COMPOSITORS:
            errors.append(
                f"display.compositor: invalid value {compositor!r}; expected one of {VALID_COMPOSITORS}"
            )
        for dim_key in ("width_px", "height_px"):
            if dim_key in display:
                dim_val = display[dim_key]
                if not _is_strict_int(dim_val) or dim_val <= 0:
                    errors.append(f"display.{dim_key}: expected integer > 0, got {dim_val!r}")
        if "refresh_hz" in display:
            hz = display["refresh_hz"]
            if not _is_strict_number(hz) or float(hz) <= 0.0:
                errors.append(f"display.refresh_hz: expected number > 0, got {hz!r}")
        if "scale" in display:
            sc = display["scale"]
            if not _is_strict_number(sc) or float(sc) < 1.0:
                errors.append(f"display.scale: expected number >= 1, got {sc!r}")
        _require_str_list(display, "display", "outputs", errors, min_items=1)
        _require_non_empty_str(display, "display", "session_lock_protocol", errors)

    # security
    security = _check_keys(
        root.get("security"),
        "security",
        ("ssh_permit_root_login", "ssh_password_auth", "pam_service", "lock_mechanism"),
        errors,
    ) if "security" in root else None
    if security is not None:
        root_login = _require_non_empty_str(security, "security", "ssh_permit_root_login", errors)
        if root_login is not None and root_login not in VALID_SSH_ROOT_LOGIN:
            errors.append(
                "security.ssh_permit_root_login: insecure or invalid value "
                f"{root_login!r}; must be one of {VALID_SSH_ROOT_LOGIN}"
            )
        _require_bool(security, "security", "ssh_password_auth", errors)
        _require_non_empty_str(security, "security", "pam_service", errors)
        _require_non_empty_str(security, "security", "lock_mechanism", errors)

    # features
    if "features" in root:
        features = root["features"]
        if not isinstance(features, dict) or len(features) == 0:
            errors.append("features: expected non-empty mapping of feature entries")
        else:
            for feat_name, feat_val in features.items():
                if not _is_non_empty_str(feat_name):
                    errors.append(f"features: feature key must be non-empty string, got {feat_name!r}")
                    continue
                f_obj = _check_keys(
                    feat_val,
                    f"features.{feat_name}",
                    ("status", "backend", "notes"),
                    errors,
                )
                if f_obj is not None:
                    status = _require_non_empty_str(f_obj, f"features.{feat_name}", "status", errors)
                    if status is not None and status not in VALID_FEATURE_STATUSES:
                        errors.append(
                            f"features.{feat_name}.status: invalid status {status!r}; "
                            f"expected one of {VALID_FEATURE_STATUSES}"
                        )
                    _require_non_empty_str(f_obj, f"features.{feat_name}", "backend", errors)
                    _require_non_empty_str(f_obj, f"features.{feat_name}", "notes", errors)

    # firmware
    firmware = _check_keys(
        root.get("firmware"),
        "firmware",
        ("required_blobs", "overlay_dir_required"),
        errors,
    ) if "firmware" in root else None
    if firmware is not None:
        _require_bool(firmware, "firmware", "overlay_dir_required", errors)
        if "required_blobs" in firmware:
            blobs = firmware["required_blobs"]
            if not isinstance(blobs, list):
                errors.append(
                    f"firmware.required_blobs: expected list, got {type(blobs).__name__}"
                )
            else:
                for idx, blob in enumerate(blobs):
                    b_obj = _check_keys(
                        blob,
                        f"firmware.required_blobs[{idx}]",
                        ("name", "target_path", "source", "optional"),
                        errors,
                    )
                    if b_obj is not None:
                        _require_non_empty_str(b_obj, f"firmware.required_blobs[{idx}]", "name", errors)
                        _require_non_empty_str(
                            b_obj, f"firmware.required_blobs[{idx}]", "target_path", errors
                        )
                        _require_non_empty_str(b_obj, f"firmware.required_blobs[{idx}]", "source", errors)
                        _require_bool(b_obj, f"firmware.required_blobs[{idx}]", "optional", errors)

    # services
    services = _check_keys(
        root.get("services"),
        "services",
        ("systemd_enable", "systemd_dropins", "udev_rules"),
        errors,
    ) if "services" in root else None
    if services is not None:
        _require_str_list(services, "services", "systemd_enable", errors)
        _require_str_list(services, "services", "systemd_dropins", errors)
        _require_str_list(services, "services", "udev_rules", errors)

    return errors


def validate_profile_file(path: Path) -> list[str]:
    if not path.exists():
        return [f"file not found: {path}"]
    if not path.is_file():
        return [f"not a regular file: {path}"]
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        return [f"failed to read file {path}: {exc}"]
    try:
        data = yaml.safe_load(text)
    except yaml.YAMLError as exc:
        return [f"YAML parse error: {exc}"]
    return validate_profile_data(data)


def discover_profiles(repo_root: Path) -> list[Path]:
    devices_dir = repo_root / "devices"
    return sorted(devices_dir.glob("*/*/device.yaml"))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Validate Pardus Mobile device profile YAML files (schema v1.0)."
    )
    parser.add_argument(
        "profiles",
        nargs="*",
        type=Path,
        help="Path(s) to device.yaml files to validate.",
    )
    parser.add_argument(
        "--all",
        action="store_true",
        help="Validate all devices/*/*/device.yaml profiles in the repository.",
    )
    parser.add_argument(
        "--quiet",
        action="store_true",
        help="Suppress OK lines for valid profiles; still print errors.",
    )
    args = parser.parse_args(argv)

    repo_root = Path(__file__).resolve().parents[3]
    targets: list[Path] = []
    if args.all:
        targets.extend(discover_profiles(repo_root))
    targets.extend(args.profiles)

    if not targets:
        print("ERROR: No profile paths supplied and --all not set.", file=sys.stderr)
        return 2

    # Deduplicate preserving order
    seen: set[Path] = set()
    unique_targets: list[Path] = []
    for t in targets:
        resolved = t.resolve()
        if resolved not in seen:
            seen.add(resolved)
            unique_targets.append(t)

    failed = 0
    for path in unique_targets:
        errs = validate_profile_file(path)
        if errs:
            failed += 1
            for err in errs:
                print(f"[INVALID] {path}: {err}", file=sys.stderr)
        elif not args.quiet:
            print(f"[OK] {path}")

    if failed > 0:
        print(
            f"Validation failed: {failed}/{len(unique_targets)} profile(s) invalid.",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
