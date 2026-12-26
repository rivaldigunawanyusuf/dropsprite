"""Unit tests for offline Run Sprite executor."""

from __future__ import annotations

import hashlib
import sys
import tempfile
import unittest
from pathlib import Path

SPRITES_DIR = Path(__file__).resolve().parents[1]
if str(SPRITES_DIR) not in sys.path:
    sys.path.insert(0, str(SPRITES_DIR))

from run_skill import execute_pinned_skill  # noqa: E402


SAMPLE_CSV = """vendor_name,invoice_id,line_ref,invoice_date,description,qty,unit_price,Net Total,currency,contact_email
PixelOps Studio,INV-CSV-2026-4004,Row-01,2026-11-04,Design Sprint,1,1250.00,"$1,250.00",USD,ap@pixelops.invalid
PixelOps Studio,INV-CSV-2026-4004,Row-01,2026-11-04,Design Sprint,1,1250.00,"$1,250.00",USD,ap@pixelops.invalid
PixelOps Studio,INV-CSV-2026-4004,Row-02,2026-11-05,Domain Renewal,2,18.50,37.00,USD,ap@pixelops.invalid
"""

DRIFT_CSV = """vendor_name,invoice_id,line_ref,invoice_date,description,qty,unit_price,Amount Due (USD),currency,contact_email
PixelOps Studio,INV-DRIFT-1,D-01,2026-12-14,Compute,2,140.00,280.00,USD,ap@pixelops.invalid
"""


class TestRunSkill(unittest.TestCase):
    def setUp(self) -> None:
        self.csv_skill = SPRITES_DIR / "reference_skills" / "parse_invoice_csv.py"
        self.csv_sha = hashlib.sha256(self.csv_skill.read_bytes()).hexdigest()

    def test_exact_decimal_match_and_dedup(self) -> None:
        code, report = execute_pinned_skill(self.csv_skill, self.csv_sha, SAMPLE_CSV)
        self.assertEqual(code, 0, report)
        self.assertEqual(report["status"], "ok")
        self.assertEqual(report["ai_cost_usd"], 0.0)
        self.assertEqual(report["result"]["total"], "1287.00")
        self.assertEqual(len(report["result"]["line_items"]), 2)

    def test_sha256_mismatch_aborts(self) -> None:
        code, report = execute_pinned_skill(self.csv_skill, "0" * 64, SAMPLE_CSV)
        self.assertEqual(code, 2)
        self.assertEqual(report["status"], "hash_mismatch")

    def test_tampered_ast_aborts(self) -> None:
        bad_src = "import os\nfrom decimal import Decimal\ndef extract(text):\n    return {'x': Decimal('1')}\n"
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as tf:
            tf.write(bad_src)
            bad_path = Path(tf.name)
        try:
            bad_sha = hashlib.sha256(bad_path.read_bytes()).hexdigest()
            code, report = execute_pinned_skill(bad_path, bad_sha, SAMPLE_CSV)
            self.assertEqual(code, 3)
            self.assertEqual(report["status"], "ast_rejected")
        finally:
            bad_path.unlink(missing_ok=True)

    def test_schema_drift_quarantines_loudly(self) -> None:
        code, report = execute_pinned_skill(self.csv_skill, self.csv_sha, DRIFT_CSV)
        self.assertEqual(code, 4)
        self.assertEqual(report["status"], "schema_drift")
        self.assertIn("SCHEMA_DRIFT", report["reason"])


if __name__ == "__main__":
    unittest.main()
