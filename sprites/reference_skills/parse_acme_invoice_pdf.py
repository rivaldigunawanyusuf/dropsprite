"""Reference DropSprite Decimal skill for Acme-style PDF invoice text."""

import re
from decimal import Decimal, ROUND_HALF_UP
from typing import Any

TWO_DP = Decimal("0.01")


def extract(text: str) -> dict[str, Any]:
    lower = text.lower()
    if "tax-inclusive" in lower or "incl. vat" in lower or "including vat" in lower:
        raise ValueError("SCHEMA_DRIFT: unexpected tax-inclusive pricing layout")

    header_match = re.search(
        r"Invoice ID:\s*([^\s|]+)\s*\|\s*Date:\s*([^\s|]+)\s*\|\s*Currency:\s*([A-Z]{3})",
        text,
    )
    if not header_match:
        raise ValueError("SCHEMA_DRIFT: invoice header line missing")

    invoice_id = header_match.group(1).strip()
    invoice_date_iso = header_match.group(2).strip()
    currency = header_match.group(3).strip()

    vendor_name = "Acme Supply Inc."
    lines = [ln.strip() for ln in text.splitlines() if ln.strip()]
    if lines:
        vendor_name = lines[0].split("—")[0].strip().title() if lines[0].isupper() else lines[0]

    line_items: list[dict[str, str]] = []
    item_re = re.compile(r"^(.+?)\s*\|\s*(\d+(?:\.\d+)?)\s*\|\s*(\d+\.\d{2})\s*\|\s*(\d+\.\d{2})$")
    for ln in lines:
        m = item_re.match(ln)
        if not m:
            continue
        desc = m.group(1).strip()
        qty = Decimal(m.group(2))
        unit_price = Decimal(m.group(3)).quantize(TWO_DP, rounding=ROUND_HALF_UP)
        amount = Decimal(m.group(4)).quantize(TWO_DP, rounding=ROUND_HALF_UP)
        line_items.append(
            {
                "desc": desc,
                "qty": str(qty),
                "unit_price": f"{unit_price:.2f}",
                "amount": f"{amount:.2f}",
            }
        )

    sub_m = re.search(r"Subtotal:\s*[A-Z]{3}\s*(\d+\.\d{2})", text)
    tax_m = re.search(r"Sales Tax\s*\(([\d.]+)%\):\s*[A-Z]{3}\s*(\d+\.\d{2})", text)
    tot_m = re.search(r"Net Total:\s*[A-Z]{3}\s*(\d+\.\d{2})", text)
    if not (sub_m and tax_m and tot_m and line_items):
        raise ValueError("SCHEMA_DRIFT: missing expected subtotal/tax/total lines")

    tax_rate = (Decimal(tax_m.group(1)) / Decimal("100")).quantize(Decimal("0.0001"))
    return {
        "vendor_name": vendor_name,
        "invoice_id": invoice_id,
        "invoice_date_iso": invoice_date_iso,
        "currency": currency,
        "tax_rate": str(tax_rate),
        "line_items": line_items,
        "subtotal": sub_m.group(1),
        "tax_amount": tax_m.group(2),
        "total": tot_m.group(1),
    }
