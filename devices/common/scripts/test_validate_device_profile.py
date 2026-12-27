#!/usr/bin/env python3
"""Negative and positive unit tests for validate-device-profile.py."""

import copy
from pathlib import Path
import sys
import unittest

import yaml

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))
import importlib.util

SPEC = importlib.util.spec_from_file_location(
    "validate_device_profile", SCRIPT_DIR / "validate-device-profile.py"
)
MOD = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(MOD)

HEROLTE_YAML = SCRIPT_DIR.parents[1] / "samsung" / "herolte" / "device.yaml"


class DeviceProfileValidatorTests(unittest.TestCase):
    def setUp(self) -> None:
        with HEROLTE_YAML.open("r", encoding="utf-8") as fh:
            self.base = yaml.safe_load(fh)

    def _validate(self, data: dict) -> list[str]:
        return MOD.validate_profile_data(data)

    def test_valid_herolte_passes(self) -> None:
        self.assertEqual(self._validate(copy.deepcopy(self.base)), [])

    def test_invalid_architecture_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["device"]["arch"] = "x86_64"
        self.assertTrue(self._validate(d))

    def test_invalid_compositor_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["display"]["compositor"] = "kwin"
        self.assertTrue(self._validate(d))

    def test_missing_required_property_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        del d["boot"]["kernel_version"]
        self.assertTrue(self._validate(d))

    def test_unexpected_property_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["device"]["unexpected_key"] = "oops"
        self.assertTrue(self._validate(d))

    def test_invalid_feature_status_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["features"]["wifi"]["status"] = "maybe"
        self.assertTrue(self._validate(d))

    def test_invalid_ssh_setting_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["security"]["ssh_permit_root_login"] = "yes"
        self.assertTrue(self._validate(d))

    def test_invalid_numeric_dimensions_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["display"]["width_px"] = 0
        self.assertTrue(self._validate(d))

    def test_boolean_used_as_integer_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["display"]["refresh_hz"] = True
        self.assertTrue(self._validate(d))

    def test_malformed_firmware_entry_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["firmware"]["required_blobs"] = ["not-a-dict"]
        self.assertTrue(self._validate(d))

    def test_null_value_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["device"]["model"] = None
        self.assertTrue(self._validate(d))

    def test_non_finite_number_rejected(self) -> None:
        d = copy.deepcopy(self.base)
        d["display"]["refresh_hz"] = float("nan")
        self.assertTrue(self._validate(d))

        d2 = copy.deepcopy(self.base)
        d2["display"]["refresh_hz"] = float("inf")
        self.assertTrue(self._validate(d2))

    def test_third_device_profile_schema_compatibility(self) -> None:
        d = copy.deepcopy(self.base)
        d["device"]["id"] = "pine64/pinephone"
        d["device"]["vendor"] = "PINE64"
        d["device"]["model"] = "PinePhone"
        d["device"]["codename"] = "pinephone"
        d["device"]["support_tier"] = "virtual-experimental"
        d["boot"]["adaptation"] = "mainline-virt"
        self.assertEqual(self._validate(d), [])

    def test_render_build_manifest_reproducible_with_source_date_epoch(self) -> None:
        import json
        import os
        import subprocess

        env = os.environ.copy()
        env["SOURCE_DATE_EPOCH"] = "1700000000"
        cmd = [
            sys.executable,
            str(SCRIPT_DIR / "render-build-manifest.py"),
            "--profile",
            str(HEROLTE_YAML),
            "--git-commit",
            "deadbeef1234",
            "--dry-run",
        ]
        out1 = subprocess.check_output(cmd, env=env, text=True)
        out2 = subprocess.check_output(cmd, env=env, text=True)
        self.assertEqual(out1, out2)
        parsed = json.loads(out1)
        self.assertEqual(parsed["build_timestamp_utc"], "2023-11-14T22:13:20Z")
        self.assertEqual(len(parsed["profile_sha256"]), 64)
        self.assertEqual(len(parsed["schema_sha256"]), 64)

    def test_max_items_and_unsupported_keyword_enforcement(self) -> None:
        tiny_schema = {"type": "array", "maxItems": 1, "items": {"type": "string"}}
        self.assertEqual(MOD.validate_profile_data(["a"], tiny_schema), [])
        self.assertTrue(MOD.validate_profile_data(["a", "b"], tiny_schema))
        with self.assertRaises(ValueError):
            MOD.validate_profile_data({}, {"type": "object", "oneOf": []})


if __name__ == "__main__":
    unittest.main()
