#!/usr/bin/env python3
"""Schema-driven validator for Pardus Mobile device profile YAML files.

Implements a strict, explicitly documented JSON Schema Draft 2020-12 subset
and rejects any unsupported schema keywords rather than silently ignoring them.
"""

from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
import re
import sys
from typing import Any

import yaml

SCHEMA_PATH = Path(__file__).resolve().parents[1] / "schemas" / "device-profile.schema.json"


def load_schema(schema_path: Path = SCHEMA_PATH) -> dict[str, Any]:
    with schema_path.open("r", encoding="utf-8") as fh:
        return json.load(fh)


_SCHEMA = load_schema()


def _is_strict_int(val: Any) -> bool:
    return isinstance(val, int) and not isinstance(val, bool)


def _is_strict_number(val: Any) -> bool:
    return isinstance(val, (int, float)) and not isinstance(val, bool) and math.isfinite(float(val))


SUPPORTED_KEYWORDS = frozenset({
    "$schema", "$id", "title", "description", "type", "required",
    "properties", "additionalProperties", "minProperties", "items",
    "minItems", "maxItems", "minLength", "maxLength", "pattern",
    "const", "enum", "minimum", "maximum", "exclusiveMinimum",
    "exclusiveMaximum",
})


def _validate_node(val: Any, schema: dict[str, Any], path: str, errors: list[str]) -> None:
    unsupported = sorted(set(schema.keys()) - SUPPORTED_KEYWORDS)
    if unsupported:
        raise ValueError(f"Unsupported JSON Schema keywords at {path}: {unsupported}")
    expected_type = schema.get("type")
    if expected_type == "object":
        if not isinstance(val, dict):
            errors.append(f"{path}: expected object, got {type(val).__name__}")
            return
        for req in schema.get("required", []):
            if req not in val:
                errors.append(f"{path}.{req}: missing required key")
        min_props = schema.get("minProperties")
        if min_props is not None and len(val) < min_props:
            errors.append(f"{path}: expected at least {min_props} properties, got {len(val)}")
        props = schema.get("properties", {})
        add_props = schema.get("additionalProperties", True)
        for k, v in val.items():
            child_path = f"{path}.{k}"
            if k in props:
                _validate_node(v, props[k], child_path, errors)
            elif add_props is False:
                errors.append(f"{path}.{k}: unexpected key (additionalProperties=false)")
            elif isinstance(add_props, dict):
                _validate_node(v, add_props, child_path, errors)
        return

    if expected_type == "array":
        if not isinstance(val, list):
            errors.append(f"{path}: expected array, got {type(val).__name__}")
            return
        min_items = schema.get("minItems")
        if min_items is not None and len(val) < min_items:
            errors.append(f"{path}: expected at least {min_items} items, got {len(val)}")
        max_items = schema.get("maxItems")
        if max_items is not None and len(val) > max_items:
            errors.append(f"{path}: expected at most {max_items} items, got {len(val)}")
        item_schema = schema.get("items")
        if isinstance(item_schema, dict):
            for idx, item in enumerate(val):
                _validate_node(item, item_schema, f"{path}[{idx}]", errors)
        return

    if expected_type == "string":
        if not isinstance(val, str):
            errors.append(f"{path}: expected string, got {type(val).__name__}")
            return
        min_len = schema.get("minLength")
        if min_len is not None and len(val) < min_len:
            errors.append(f"{path}: string length {len(val)} < minLength {min_len}")
        max_len = schema.get("maxLength")
        if max_len is not None and len(val) > max_len:
            errors.append(f"{path}: string length {len(val)} > maxLength {max_len}")
        pattern = schema.get("pattern")
        if pattern is not None and re.search(pattern, val) is None:
            errors.append(f"{path}: {val!r} does not match pattern {pattern!r}")

    elif expected_type == "integer":
        if not _is_strict_int(val):
            errors.append(f"{path}: expected integer, got {val!r}")
            return

    elif expected_type == "number":
        if not _is_strict_number(val):
            errors.append(f"{path}: expected finite number, got {val!r}")
            return

    elif expected_type == "boolean":
        if not isinstance(val, bool):
            errors.append(f"{path}: expected boolean, got {val!r}")
            return

    if "const" in schema and val != schema["const"]:
        errors.append(f"{path}: expected {schema['const']!r}, got {val!r}")
    if "enum" in schema and val not in schema["enum"]:
        errors.append(f"{path}: {val!r} not in {schema['enum']!r}")
    if "minimum" in schema and _is_strict_number(val) and val < schema["minimum"]:
        errors.append(f"{path}: {val} < minimum {schema['minimum']}")
    if "maximum" in schema and _is_strict_number(val) and val > schema["maximum"]:
        errors.append(f"{path}: {val} > maximum {schema['maximum']}")
    if "exclusiveMinimum" in schema and _is_strict_number(val) and val <= schema["exclusiveMinimum"]:
        errors.append(f"{path}: {val} <= exclusiveMinimum {schema['exclusiveMinimum']}")
    if "exclusiveMaximum" in schema and _is_strict_number(val) and val >= schema["exclusiveMaximum"]:
        errors.append(f"{path}: {val} >= exclusiveMaximum {schema['exclusiveMaximum']}")


def validate_profile_data(data: Any, schema: dict[str, Any] = _SCHEMA) -> list[str]:
    errors: list[str] = []
    _validate_node(data, schema, "root", errors)
    return errors


def validate_file(path: Path) -> list[str]:
    try:
        with path.open("r", encoding="utf-8") as fh:
            data = yaml.safe_load(fh)
    except Exception as exc:
        return [f"{path}: YAML parse error: {exc}"]
    return validate_profile_data(data)


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate Pardus Mobile device profiles.")
    parser.add_argument("profiles", nargs="*", type=Path, help="YAML profile paths")
    parser.add_argument("--all", action="store_true", help="Validate all devices/*/*/device.yaml")
    args = parser.parse_args()

    targets = list(args.profiles)
    if args.all:
        devices_dir = Path(__file__).resolve().parents[2]
        targets.extend(sorted(devices_dir.glob("*/*/device.yaml")))

    if not targets:
        parser.error("Provide at least one profile path or --all")

    failed = False
    for path in targets:
        errs = validate_file(path)
        if errs:
            failed = True
            print(f"[FAIL] {path}", file=sys.stderr)
            for err in errs:
                print(f"  - {err}", file=sys.stderr)
        else:
            print(f"[OK] {path}")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
