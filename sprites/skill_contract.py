#!/usr/bin/env python3
"""Canonical Decimal invoice skill contract and reconciliation helpers."""

from __future__ import annotations

import json
from decimal import Decimal, InvalidOperation, ROUND_HALF_UP
from typing import Any

TWO_DP = Decimal("0.01")


class DriftError(ValueError):
    """Raised loudly when an incoming document deviates from the compiled schema."""


def to_decimal(value: Any, field: str = "amount") -> Decimal:
    if isinstance(value, bool):
        raise ValueError(f"Invalid boolean for decimal field {field}")
    try:
        return Decimal(str(value).strip())
    except (InvalidOperation, ValueError) as exc:
        raise ValueError(f"Invalid decimal for {field}: {value!r}") from exc


def q2(value: Decimal) -> Decimal:
    return value.quantize(TWO_DP, rounding=ROUND_HALF_UP)


def validate_and_reconcile(payload: dict[str, Any]) -> dict[str, Any]:
    """Validate required fields and assert exact 0-cent Decimal reconciliation."""
    if not isinstance(payload, dict):
        raise ValueError("Skill output must be a dict")

    required = ("vendor_name", "invoice_id", "currency", "line_items", "subtotal", "tax_amount")
    for key in required:
        if key not in payload:
            raise DriftError(f"SCHEMA_DRIFT: missing required field '{key}'")

    total_key = "total" if "total" in payload else "grand_total"
    if total_key not in payload:
        raise DriftError("SCHEMA_DRIFT: missing required field 'total'")

    items_out: list[dict[str, str]] = []
    computed_subtotal = Decimal("0.00")
    for idx, item in enumerate(payload["line_items"]):
        if not isinstance(item, dict):
            raise ValueError(f"Line item {idx} must be a dict")
        qty = to_decimal(item.get("qty", "0"), f"line_items[{idx}].qty")
        unit_price = to_decimal(item.get("unit_price", "0"), f"line_items[{idx}].unit_price")
        amount = q2(to_decimal(item.get("amount", q2(qty * unit_price)), f"line_items[{idx}].amount"))
        expected_line = q2(qty * unit_price)
        if amount != expected_line:
            raise ValueError(
                f"LINE_MATH_MISMATCH at row {idx}: expected {expected_line}, got {amount}"
            )
        computed_subtotal += amount
        items_out.append(
            {
                "desc": str(item.get("desc", "")),
                "qty": str(qty),
                "unit_price": f"{q2(unit_price):.2f}",
                "amount": f"{amount:.2f}",
            }
        )

    subtotal = q2(to_decimal(payload["subtotal"], "subtotal"))
    tax_amount = q2(to_decimal(payload["tax_amount"], "tax_amount"))
    total = q2(to_decimal(payload[total_key], "total"))

    if q2(computed_subtotal) != subtotal:
        raise ValueError(
            f"SUBTOTAL_MISMATCH: sum(line_items)={q2(computed_subtotal):.2f} != subtotal={subtotal:.2f}"
        )
    if q2(subtotal + tax_amount) != total:
        raise ValueError(
            f"TOTAL_MISMATCH: subtotal({subtotal:.2f})+tax({tax_amount:.2f})={q2(subtotal + tax_amount):.2f} != total={total:.2f}"
        )

    return {
        "vendor_name": str(payload["vendor_name"]),
        "invoice_id": str(payload["invoice_id"]),
        "invoice_date_iso": str(payload.get("invoice_date_iso", "")),
        "currency": str(payload["currency"]),
        "tax_rate": str(payload.get("tax_rate", "")),
        "line_items": items_out,
        "subtotal": f"{subtotal:.2f}",
        "tax_amount": f"{tax_amount:.2f}",
        "total": f"{total:.2f}",
        "exact_math_ok": True,
    }


def canonical_json(data: dict[str, Any]) -> str:
    return json.dumps(data, sort_keys=True, separators=(",", ":"))
