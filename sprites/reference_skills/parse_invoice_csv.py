"""Reference DropSprite Decimal skill for canonical vendor CSV invoices."""

import csv
import re
from decimal import Decimal, ROUND_HALF_UP
from typing import Any

EXPECTED_COLUMNS = (
    "vendor_name",
    "invoice_id",
    "line_ref",
    "invoice_date",
    "description",
    "qty",
    "unit_price",
    "Net Total",
    "currency",
    "contact_email",
)
TWO_DP = Decimal("0.01")


def _clean_money(raw: str) -> Decimal:
    cleaned = re.sub(r"[^0-9.\-]", "", raw.replace(",", ""))
    return Decimal(cleaned).quantize(TWO_DP, rounding=ROUND_HALF_UP)


def extract(text: str) -> dict[str, Any]:
    lines = [ln for ln in text.splitlines() if ln.strip()]
    if not lines:
        raise ValueError("SCHEMA_DRIFT: empty CSV input")

    reader = csv.DictReader(lines)
    headers = tuple(h.strip() for h in (reader.fieldnames or ()))
    if headers != EXPECTED_COLUMNS:
        raise ValueError(
            f"SCHEMA_DRIFT: CSV headers changed. expected={EXPECTED_COLUMNS} got={headers}"
        )

    seen_refs: set[str] = set()
    line_items: list[dict[str, str]] = []
    subtotal = Decimal("0.00")
    vendor_name = ""
    invoice_id = ""
    currency = "USD"
    invoice_date_iso = ""

    for row in reader:
        ref = (row.get("line_ref") or "").strip()
        if ref in seen_refs:
            continue
        seen_refs.add(ref)

        vendor_name = (row.get("vendor_name") or "").strip()
        invoice_id = (row.get("invoice_id") or "").strip()
        currency = (row.get("currency") or "USD").strip()
        if not invoice_date_iso:
            invoice_date_iso = (row.get("invoice_date") or "").strip()

        qty = Decimal((row.get("qty") or "0").strip())
        unit_price = _clean_money(row.get("unit_price") or "0")
        amount = _clean_money(row.get("Net Total") or "0")
        subtotal += amount
        line_items.append(
            {
                "desc": (row.get("description") or "").strip(),
                "qty": str(qty),
                "unit_price": f"{unit_price:.2f}",
                "amount": f"{amount:.2f}",
            }
        )

    subtotal = subtotal.quantize(TWO_DP, rounding=ROUND_HALF_UP)
    return {
        "vendor_name": vendor_name,
        "invoice_id": invoice_id,
        "invoice_date_iso": invoice_date_iso,
        "currency": currency,
        "tax_rate": "0.00",
        "line_items": line_items,
        "subtotal": f"{subtotal:.2f}",
        "tax_amount": "0.00",
        "total": f"{subtotal:.2f}",
    }
