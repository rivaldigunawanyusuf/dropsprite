"""Unit tests for DropSprite strict AST allowlist gate."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

SPRITES_DIR = Path(__file__).resolve().parents[1]
if str(SPRITES_DIR) not in sys.path:
    sys.path.insert(0, str(SPRITES_DIR))

from ast_gate import validate_skill_source  # noqa: E402


class TestAstGate(unittest.TestCase):
    def test_reference_skills_pass(self) -> None:
        for name in ("parse_invoice_csv.py", "parse_acme_invoice_pdf.py"):
            src = (SPRITES_DIR / "reference_skills" / name).read_text(encoding="utf-8")
            report = validate_skill_source(src)
            self.assertTrue(report["passed"], f"{name} failed AST gate: {report}")

    def test_rejects_forbidden_imports(self) -> None:
        for mod in ("os", "sys", "subprocess", "socket", "urllib.request", "pathlib", "pickle"):
            src = f"import {mod}\nfrom decimal import Decimal\ndef extract(text):\n    return {{'x': Decimal('1')}}\n"
            report = validate_skill_source(src)
            self.assertFalse(report["passed"], f"Should reject import {mod}")

    def test_rejects_eval_exec_open_import(self) -> None:
        for call in ("eval('1')", "exec('pass')", "__import__('os')", "open('x', 'w')", "float('1.2')"):
            src = f"from decimal import Decimal\ndef extract(text):\n    _ = {call}\n    return {{'x': Decimal('1')}}\n"
            report = validate_skill_source(src)
            self.assertFalse(report["passed"], f"Should reject {call}")

    def test_rejects_dunder_escape(self) -> None:
        src = (
            "from decimal import Decimal\n"
            "def extract(text):\n"
            "    _ = ().__class__.__subclasses__()\n"
            "    return {'x': Decimal('1')}\n"
        )
        report = validate_skill_source(src)
        self.assertFalse(report["passed"])
        self.assertTrue(any("subclasses" in v or "class" in v for v in report["violations"]))

    def test_requires_decimal_and_entrypoint(self) -> None:
        src = "def helper(text):\n    return {'total': '1.00'}\n"
        report = validate_skill_source(src)
        self.assertFalse(report["passed"])
        self.assertIn("missing_entrypoint:extract_or_verify_invoice", report["violations"])
        self.assertIn("missing_decimal_arithmetic", report["violations"])


if __name__ == "__main__":
    unittest.main()
