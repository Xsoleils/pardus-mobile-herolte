import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "scripts"))

import generate_design_tokens as gdt  # noqa: E402


class DesignTokensTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tokens = json.loads(
            (REPO_ROOT / "design-system" / "design-tokens.json").read_text(encoding="utf-8")
        )

    def test_repo_tokens_pass_validation_and_check_mode(self) -> None:
        self.assertEqual(gdt.validate_tokens(self.tokens), [])
        self.assertEqual(gdt.run(REPO_ROOT, check_only=True), 0)

    def test_low_contrast_pair_is_rejected(self) -> None:
        bad = copy.deepcopy(self.tokens)
        bad["colors"]["text_on_accent"] = "#8C646B"
        errs = gdt.validate_tokens(bad)
        self.assertTrue(any("WCAG contrast fail" in e for e in errs), errs)

    def test_touch_target_out_of_bounds_is_rejected(self) -> None:
        for invalid in (40, 52, True):
            bad = copy.deepcopy(self.tokens)
            bad["metrics"]["min_touch_target_px"] = invalid
            errs = gdt.validate_tokens(bad)
            self.assertTrue(any("min_touch_target_px" in e for e in errs), (invalid, errs))

    def test_gtk3_and_gtk4_share_identical_core_token_values(self) -> None:
        gtk3 = gdt.render_gtk3_css(self.tokens)
        gtk4 = gdt.render_gtk4_css(self.tokens)
        for token_val in (
            self.tokens["colors"]["bg_base"],
            self.tokens["colors"]["bg_elevated"],
            self.tokens["colors"]["accent_primary"],
            self.tokens["colors"]["text_primary"],
            f"min-height: {self.tokens['metrics']['min_touch_target_px']}px;",
        ):
            self.assertIn(token_val, gtk3)
            self.assertIn(token_val, gtk4)

    def test_check_mode_detects_drift(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "design-system").mkdir(parents=True)
            (root / "design-system" / "design-tokens.json").write_text(
                json.dumps(self.tokens), encoding="utf-8"
            )
            self.assertEqual(gdt.run(root, check_only=False), 0)
            self.assertEqual(gdt.run(root, check_only=True), 0)
            gtk4_path = root / "design-system" / "generated" / "pardus-ricing-gtk4.css"
            gtk4_path.write_text("/* stale */\n", encoding="utf-8")
            self.assertEqual(gdt.run(root, check_only=True), 1)

    def test_shell_sources_have_no_leftover_gold_or_obsidian_hex(self) -> None:
        shell_src = REPO_ROOT / "crates" / "pardus-pure-shell" / "src"
        for rs_file in sorted(shell_src.glob("*.rs")):
            for lineno, line in enumerate(rs_file.read_text(encoding="utf-8").splitlines(), 1):
                code = line.split("//", 1)[0]
                for legacy in ("#F5A623", "#0B0D12", "#151922"):
                    self.assertNotIn(
                        legacy,
                        code,
                        f"Legacy color {legacy} found in {rs_file.name}:{lineno}",
                    )


if __name__ == "__main__":
    unittest.main()
