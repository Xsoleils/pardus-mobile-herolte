#!/usr/bin/env python3
"""Render sanitized Pardus Mobile build metadata manifest JSON from a device profile.

Uses Python standard library + PyYAML only. Never embeds credentials, keys, or secrets.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
from typing import Any

import yaml

# Allow sibling import of validate-device-profile.py (hyphenated filename)
SCRIPT_DIR = Path(__file__).resolve().parent
_VALIDATOR_PATH = SCRIPT_DIR / "validate-device-profile.py"
_SPEC = importlib.util.spec_from_file_location("validate_device_profile", _VALIDATOR_PATH)
if _SPEC is None or _SPEC.loader is None:
    raise ImportError(f"Unable to load validator module at {_VALIDATOR_PATH}")
_VALIDATOR_MOD = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_VALIDATOR_MOD)
validate_profile_data = _VALIDATOR_MOD.validate_profile_data


def _detect_git_commit(repo_root: Path) -> str:
    try:
        res = subprocess.run(
            ["git", "-C", str(repo_root), "rev-parse", "--short=12", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
            timeout=5,
        )
        commit = res.stdout.strip()
        return commit if commit else "unknown"
    except (OSError, subprocess.SubprocessError):
        return "unknown"


def _sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    h.update(path.read_bytes())
    return h.hexdigest()


def _resolve_timestamp_utc(override: str) -> str:
    if override.strip():
        return override.strip()
    epoch_raw = os.environ.get("SOURCE_DATE_EPOCH", "").strip()
    if epoch_raw.isdigit():
        return datetime.fromtimestamp(int(epoch_raw), tz=timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def build_manifest_payload(
    profile: dict[str, Any],
    *,
    git_commit: str,
    build_timestamp_utc: str,
    dry_run: bool,
    installed_rust_binaries: list[str],
    missing_firmware: list[str],
    profile_sha256: str = "",
    schema_sha256: str = "",
) -> dict[str, Any]:
    features = profile.get("features", {})
    unsupported_features: list[dict[str, str]] = []
    for name in sorted(features.keys()):
        entry = features[name]
        status = entry.get("status", "")
        if status in ("unsupported", "blocked"):
            unsupported_features.append(
                {
                    "feature": name,
                    "status": status,
                    "notes": str(entry.get("notes", "")),
                }
            )

    dev = profile["device"]
    payload: dict[str, Any] = {
        "profile_id": dev["id"],
        "schema_version": profile["schema_version"],
        "arch": dev["arch"],
        "support_tier": dev["support_tier"],
        "git_commit": git_commit,
        "build_timestamp_utc": build_timestamp_utc,
        "dry_run": bool(dry_run),
        "installed_rust_binaries": sorted(set(installed_rust_binaries)),
        "missing_firmware": list(missing_firmware),
        "unsupported_features": unsupported_features,
    }
    if profile_sha256:
        payload["profile_sha256"] = profile_sha256
    if schema_sha256:
        payload["schema_sha256"] = schema_sha256
    return payload


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Render sanitized build-manifest.json for a Pardus Mobile device profile."
    )
    parser.add_argument(
        "--profile",
        required=True,
        type=Path,
        help="Path to validated device.yaml profile.",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="Output JSON file path. If omitted or '-', prints to stdout.",
    )
    parser.add_argument(
        "--stdout",
        action="store_true",
        help="Also print rendered manifest JSON to stdout.",
    )
    parser.add_argument(
        "--git-commit",
        default="",
        help="Override git commit hash (defaults to auto-detected HEAD).",
    )
    parser.add_argument(
        "--timestamp-utc",
        default="",
        help="Override UTC ISO-8601 timestamp (defaults to current UTC time).",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Mark build manifest as dry_run=true.",
    )
    parser.add_argument(
        "--installed-rust-binary",
        action="append",
        default=[],
        help="Installed Rust binary name (repeatable).",
    )
    parser.add_argument(
        "--missing-firmware",
        action="append",
        default=[],
        help="Missing firmware or overlay item description (repeatable).",
    )
    args = parser.parse_args(argv)

    if not args.profile.is_file():
        print(f"ERROR: Profile file not found: {args.profile}", file=sys.stderr)
        return 1

    try:
        profile = yaml.safe_load(args.profile.read_text(encoding="utf-8"))
    except (OSError, yaml.YAMLError) as exc:
        print(f"ERROR: Failed to parse {args.profile}: {exc}", file=sys.stderr)
        return 1

    errors = validate_profile_data(profile)
    if errors:
        for err in errors:
            print(f"[INVALID] {args.profile}: {err}", file=sys.stderr)
        return 1

    repo_root = Path(__file__).resolve().parents[3]
    git_commit = args.git_commit.strip() or _detect_git_commit(repo_root)
    ts_utc = _resolve_timestamp_utc(args.timestamp_utc)
    schema_path = _VALIDATOR_MOD.SCHEMA_PATH

    payload = build_manifest_payload(
        profile,
        git_commit=git_commit,
        build_timestamp_utc=ts_utc,
        dry_run=args.dry_run,
        installed_rust_binaries=[b for b in args.installed_rust_binary if b],
        missing_firmware=[f for f in args.missing_firmware if f],
        profile_sha256=_sha256_file(args.profile),
        schema_sha256=_sha256_file(schema_path) if schema_path.is_file() else "",
    )
    rendered = json.dumps(payload, indent=2, ensure_ascii=False) + "\n"

    if args.output is not None and str(args.output) != "-":
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered, encoding="utf-8")
        if args.stdout:
            sys.stdout.write(rendered)
    else:
        sys.stdout.write(rendered)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
