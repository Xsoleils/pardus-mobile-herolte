#!/usr/bin/env python3
"""Single-source-of-truth design token validator and generator for Pardus Mobile.

Reads design-system/design-tokens.json, enforces WCAG 2.1 AA (>= 4.5:1) contrast
for all declared foreground/background pairs and 44-48px mobile touch target bounds,
and generates:
  - design-system/generated/pardus-ricing-gtk3.css
  - design-system/generated/pardus-ricing-gtk4.css
  - crates/pardus-pure-core/src/generated_tokens.rs
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any


def parse_hex_color(value: str) -> tuple[int, int, int]:
    """Parse a #RRGGBB hex string into (r, g, b) 0..255."""
    if not isinstance(value, str) or not value.startswith("#") or len(value) != 7:
        raise ValueError(f"Invalid hex color {value!r}; expected #RRGGBB")
    return int(value[1:3], 16), int(value[3:5], 16), int(value[5:7], 16)


def relative_luminance(rgb: tuple[int, int, int]) -> float:
    """Compute WCAG 2.1 relative luminance for sRGB (0..255)."""
    channels = []
    for c in rgb:
        srgb = c / 255.0
        lin = srgb / 12.92 if srgb <= 0.03928 else ((srgb + 0.055) / 1.055) ** 2.4
        channels.append(lin)
    return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2]


def contrast_ratio(fg_hex: str, bg_hex: str) -> float:
    """Compute WCAG 2.1 contrast ratio between two #RRGGBB colors."""
    l1 = relative_luminance(parse_hex_color(fg_hex))
    l2 = relative_luminance(parse_hex_color(bg_hex))
    lighter, darker = max(l1, l2), min(l1, l2)
    return (lighter + 0.05) / (darker + 0.05)


def validate_tokens(tokens: dict[str, Any]) -> list[str]:
    """Validate token structure, touch target range, and WCAG AA contrast pairs."""
    errors: list[str] = []
    colors = tokens.get("colors", {})
    metrics = tokens.get("metrics", {})
    typography = tokens.get("typography", {})

    required_colors = [
        "bg_base",
        "bg_elevated",
        "bg_sunken",
        "border_subtle",
        "accent_primary",
        "accent_active",
        "accent_decorative",
        "accent_muted",
        "text_primary",
        "text_secondary",
        "text_on_accent",
        "status_ok",
        "status_info",
        "status_warn",
        "status_danger",
    ]
    for key in required_colors:
        if key not in colors:
            errors.append(f"Missing color token: {key}")
        else:
            try:
                parse_hex_color(colors[key])
            except ValueError as exc:
                errors.append(f"colors.{key}: {exc}")

    touch_px = metrics.get("min_touch_target_px")
    if isinstance(touch_px, bool) or not isinstance(touch_px, int) or not (44 <= touch_px <= 48):
        errors.append(
            f"metrics.min_touch_target_px={touch_px!r} must be an integer in [44, 48]"
        )

    for rk in ("radius_card_px", "radius_control_px", "radius_pill_px"):
        val = metrics.get(rk)
        if isinstance(val, bool) or not isinstance(val, int) or val < 0:
            errors.append(f"metrics.{rk}={val!r} must be a non-negative integer")

    for tk in ("title_px", "heading_px", "body_px", "caption_px"):
        val = typography.get(tk)
        if isinstance(val, bool) or not isinstance(val, int) or val <= 0:
            errors.append(f"typography.{tk}={val!r} must be a positive integer")

    checks = tokens.get("contrast_checks", [])
    if not isinstance(checks, list) or not checks:
        errors.append("contrast_checks must be a non-empty list")
    else:
        for idx, item in enumerate(checks):
            fg_key = item.get("fg")
            bg_key = item.get("bg")
            min_ratio = float(item.get("min_ratio", 4.5))
            if fg_key not in colors or bg_key not in colors:
                errors.append(f"contrast_checks[{idx}] references unknown color key")
                continue
            ratio = contrast_ratio(colors[fg_key], colors[bg_key])
            if ratio < min_ratio:
                errors.append(
                    f"WCAG contrast fail: {fg_key} ({colors[fg_key]}) on {bg_key} "
                    f"({colors[bg_key]}) = {ratio:.2f}:1 < {min_ratio:.2f}:1"
                )

    return errors


def _shared_css_rules(tokens: dict[str, Any]) -> str:
    c = tokens["colors"]
    m = tokens["metrics"]
    t = tokens["typography"]
    return f"""/* GENERATED FROM design-system/design-tokens.json — DO NOT EDIT BY HAND */
.ricing-surface {{
    background-color: {c["bg_base"]};
    color: {c["text_primary"]};
    font-family: {t["font_family"]};
    font-size: {t["body_px"]}px;
}}
.ricing-panel {{
    background-color: {c["bg_sunken"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_card_px"]}px;
}}
.ricing-card {{
    background-color: {c["bg_elevated"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_card_px"]}px;
    padding: 12px 16px;
}}
.ricing-title {{
    color: {c["text_primary"]};
    font-size: {t["title_px"]}px;
    font-weight: 700;
}}
.ricing-heading {{
    color: {c["text_primary"]};
    font-size: {t["heading_px"]}px;
    font-weight: 600;
}}
.ricing-muted {{
    color: {c["text_secondary"]};
    font-size: {t["caption_px"]}px;
}}
.ricing-button {{
    background-image: none;
    background-color: {c["bg_elevated"]};
    color: {c["text_primary"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
    min-width: {m["min_touch_target_px"]}px;
    padding: 8px 14px;
    font-weight: 600;
}}
.ricing-button:active {{
    background-color: {c["accent_active"]};
    color: {c["text_on_accent"]};
    border-color: {c["accent_decorative"]};
}}
.ricing-accent {{
    background-image: none;
    background-color: {c["accent_primary"]};
    color: {c["text_on_accent"]};
    border: 1px solid {c["accent_decorative"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
    min-width: {m["min_touch_target_px"]}px;
    padding: 8px 14px;
    font-weight: 600;
}}
.ricing-accent:active,
.ricing-accent.active {{
    background-color: {c["accent_active"]};
    color: {c["text_on_accent"]};
}}
.ricing-status-ok {{ color: {c["status_ok"]}; }}
.ricing-status-info {{ color: {c["status_info"]}; }}
.ricing-status-warn {{ color: {c["status_warn"]}; }}
.ricing-status-danger {{ color: {c["status_danger"]}; }}
"""


def render_gtk3_css(tokens: dict[str, Any]) -> str:
    c = tokens["colors"]
    m = tokens["metrics"]
    return _shared_css_rules(tokens) + f"""/* GTK3-specific ricing rules (pardus-pure-shell) */
.home-wallpaper {{
    background-color: {c["bg_sunken"]};
}}
.home-clock-hour {{
    color: {c["text_primary"]};
    font-size: 46px;
    font-weight: 700;
    text-shadow: none;
}}
.home-clock-min {{
    color: {c["accent_decorative"]};
    font-size: 46px;
    font-weight: 700;
    text-shadow: none;
}}
.home-date-sub {{
    color: {c["text_secondary"]};
    font-size: {tokens["typography"]["body_px"]}px;
    font-weight: 500;
    text-shadow: none;
}}
.icon-label {{
    color: {c["text_primary"]};
    font-size: {tokens["typography"]["caption_px"]}px;
    font-weight: 500;
    text-shadow: none;
}}
.ricing-dock {{
    background-color: {c["bg_sunken"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_card_px"]}px;
    padding: 8px 10px;
}}
.ricing-search-pill {{
    background-image: none;
    background-color: {c["bg_elevated"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
    padding: 6px 16px;
}}
.home-search-placeholder {{
    color: {c["text_secondary"]};
}}
.ricing-search-pill:active {{
    border-color: {c["accent_decorative"]};
    background-color: {c["bg_sunken"]};
}}
/* Full-shell Matte Slate & Rose overrides (lock, drawer, shade, recents, nav) */
.squircle-tile:active {{
    background-color: rgba(192, 108, 122, 0.22);
}}
.gesture-pill-active {{
    background-color: {c["accent_decorative"]};
}}
.clock-hour {{
    color: {c["text_primary"]};
}}
.clock-min {{
    color: {c["accent_decorative"]};
}}
.date-sub {{
    color: {c["text_secondary"]};
}}
.lock-bg {{
    background-color: {c["bg_sunken"]};
}}
.lock-hint {{
    color: {c["text_secondary"]};
    text-shadow: none;
}}
.lock-pill {{
    background-color: {c["accent_decorative"]};
}}
.lock-auth-card {{
    background-color: {c["bg_elevated"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_card_px"]}px;
}}
.lock-auth-title {{
    color: {c["text_primary"]};
}}
.lock-auth-user {{
    color: {c["accent_decorative"]};
}}
.lock-auth-entry {{
    background-color: {c["bg_sunken"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_control_px"]}px;
    color: {c["text_primary"]};
    caret-color: {c["accent_decorative"]};
    min-height: {m["min_touch_target_px"]}px;
}}
.lock-auth-entry:focus {{
    border-color: {c["accent_decorative"]};
}}
.lock-auth-status {{
    color: {c["text_secondary"]};
}}
.lock-auth-error {{
    color: {c["status_danger"]};
}}
.lock-btn-primary {{
    background-color: {c["accent_primary"]};
    color: {c["text_on_accent"]};
    border: 1px solid {c["accent_decorative"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
}}
.lock-btn-primary:active {{
    background-color: {c["accent_active"]};
}}
.lock-btn-secondary {{
    background-color: {c["bg_sunken"]};
    color: {c["text_primary"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
}}
.drawer-bg {{
    background-color: rgba(35, 39, 49, 0.97);
}}
.recents-bg {{
    background-color: rgba(35, 39, 49, 0.96);
}}
.shade-scrim {{
    background-color: rgba(25, 28, 36, 0.72);
}}
.shade-panel {{
    background-color: {c["bg_base"]};
    border-bottom: 1px solid {c["border_subtle"]};
    border-radius: 0px 0px 14px 14px;
}}
.shade-hdr-time {{
    color: {c["text_primary"]};
}}
.shade-hdr-date, .shade-notif-text, .recent-sub {{
    color: {c["text_secondary"]};
}}
.shade-bat-pill, .shade-notif-card {{
    background-color: {c["bg_elevated"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_card_px"]}px;
}}
.qs-circle {{
    background-color: {c["bg_elevated"]};
    color: {c["text_primary"]};
    border: 1px solid {c["border_subtle"]};
}}
.qs-circle-active {{
    background-color: {c["accent_primary"]};
    color: {c["text_on_accent"]};
    border-color: {c["accent_decorative"]};
}}
.brightness-scale trough {{
    background-color: {c["bg_sunken"]};
}}
.brightness-scale highlight {{
    background-color: {c["accent_decorative"]};
}}
.brightness-scale slider {{
    background-color: {c["accent_primary"]};
    border: 2px solid {c["text_primary"]};
}}
.quick-strip {{
    background-color: {c["bg_sunken"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_card_px"]}px;
}}
.quick-tile {{
    background-color: {c["bg_elevated"]};
    color: {c["text_primary"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
}}
.quick-tile-active {{
    background-color: {c["accent_primary"]};
    color: {c["text_on_accent"]};
    border-color: {c["accent_decorative"]};
}}
.recent-card {{
    background-color: {c["bg_elevated"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_card_px"]}px;
}}
.recent-card-active {{
    border-color: {c["accent_decorative"]};
}}
.recent-pill-active {{
    background-color: {c["accent_primary"]};
    color: {c["text_on_accent"]};
    border: 1px solid {c["accent_decorative"]};
}}
.gold-pill {{
    background-color: {c["accent_primary"]};
    color: {c["text_on_accent"]};
    border: 1px solid {c["accent_decorative"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
}}
.close-pill {{
    background-color: {c["bg_sunken"]};
    color: {c["status_danger"]};
    border: 1px solid {c["status_danger"]};
    border-radius: {m["radius_control_px"]}px;
    min-height: {m["min_touch_target_px"]}px;
    min-width: {m["min_touch_target_px"]}px;
}}
"""


def render_gtk4_css(tokens: dict[str, Any]) -> str:
    c = tokens["colors"]
    m = tokens["metrics"]
    return _shared_css_rules(tokens) + f"""/* GTK4-specific ricing rules (pardus-pure-settings & companion apps) */
.ricing-surface switch {{
    min-height: 28px;
    min-width: 52px;
    background-color: {c["bg_sunken"]};
    border: 1px solid {c["border_subtle"]};
    border-radius: {m["radius_pill_px"]}px;
}}
.ricing-surface switch:checked {{
    background-color: {c["accent_primary"]};
    border-color: {c["accent_decorative"]};
}}
.ricing-surface scale trough {{
    min-height: 10px;
    border-radius: {m["radius_pill_px"]}px;
    background-color: {c["bg_sunken"]};
}}
.ricing-surface scale trough highlight {{
    background-color: {c["accent_decorative"]};
    border-radius: {m["radius_pill_px"]}px;
}}
"""


def render_rust_module(tokens: dict[str, Any]) -> str:
    c = tokens["colors"]
    m = tokens["metrics"]
    gtk3 = render_gtk3_css(tokens)
    gtk4 = render_gtk4_css(tokens)
    return f"""// @generated from design-system/design-tokens.json by scripts/generate_design_tokens.py
// Do not edit manually. Run `python3 scripts/generate_design_tokens.py` to regenerate.

pub const SLATE_BG: &str = "{c["bg_base"]}";
pub const SLATE_ELEVATED: &str = "{c["bg_elevated"]}";
pub const SLATE_SUNKEN: &str = "{c["bg_sunken"]}";
pub const SLATE_BORDER: &str = "{c["border_subtle"]}";
pub const ACCENT_PRIMARY: &str = "{c["accent_primary"]}";
pub const ACCENT_ACTIVE: &str = "{c["accent_active"]}";
pub const MUTED_ROSE: &str = "{c["accent_muted"]}";
pub const MATTE_TERRACOTTA: &str = "{c["accent_decorative"]}";
pub const PASTEL_SAGE: &str = "{c["status_ok"]}";
pub const PASTEL_BLUE: &str = "{c["status_info"]}";
pub const PASTEL_SAND: &str = "{c["status_warn"]}";
pub const STATUS_DANGER: &str = "{c["status_danger"]}";
pub const SLATE_TEXT_PRIMARY: &str = "{c["text_primary"]}";
pub const SLATE_TEXT_SECONDARY: &str = "{c["text_secondary"]}";
pub const TEXT_ON_ACCENT: &str = "{c["text_on_accent"]}";

pub const MIN_TOUCH_TARGET_PX: i32 = {m["min_touch_target_px"]};
pub const RADIUS_CARD_PX: i32 = {m["radius_card_px"]};
pub const RADIUS_CONTROL_PX: i32 = {m["radius_control_px"]};

pub const RICING_GTK3_CSS: &str = r#"{gtk3}"#;

pub const RICING_GTK4_CSS: &str = r#"{gtk4}"#;
"""


def run(repo_root: Path, check_only: bool) -> int:
    tokens_path = repo_root / "design-system" / "design-tokens.json"
    tokens = json.loads(tokens_path.read_text(encoding="utf-8"))
    errors = validate_tokens(tokens)
    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    outputs = {
        repo_root / "design-system" / "generated" / "pardus-ricing-gtk3.css": render_gtk3_css(tokens),
        repo_root / "design-system" / "generated" / "pardus-ricing-gtk4.css": render_gtk4_css(tokens),
        repo_root / "crates" / "pardus-pure-core" / "src" / "generated_tokens.rs": render_rust_module(tokens),
    }

    if check_only:
        drift = False
        for path, expected in outputs.items():
            if not path.exists():
                print(f"DRIFT: missing generated file {path}", file=sys.stderr)
                drift = True
                continue
            actual = path.read_text(encoding="utf-8")
            if actual != expected:
                print(f"DRIFT: {path} is out of date with design-tokens.json", file=sys.stderr)
                drift = True
        if drift:
            return 1
        print(
            f"DESIGN_TOKENS_OK: {len(tokens['contrast_checks'])} WCAG AA checks passed, "
            f"touch_target={tokens['metrics']['min_touch_target_px']}px, 0 drift."
        )
        return 0

    for path, content in outputs.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8", newline="\n")
        print(f"GENERATED: {path}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate and validate Pardus Mobile design tokens.")
    parser.add_argument("--repo-root", type=Path, default=Path(__file__).resolve().parent.parent)
    parser.add_argument("--check", action="store_true", help="Verify generated outputs match design-tokens.json.")
    args = parser.parse_args()
    return run(args.repo_root, check_only=args.check)


if __name__ == "__main__":
    raise SystemExit(main())
