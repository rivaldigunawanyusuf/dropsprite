#!/usr/bin/env python3
"""Offline Run Sprite executor for SHA-256-pinned DropSprite skills.

Exit codes:
  0 = Verified exact 0-cent match
  1 = Runtime / parse error
  2 = SHA-256 digest mismatch
  3 = AST allowlist violation
  4 = Loud SCHEMA_DRIFT quarantine
"""

from __future__ import annotations

import argparse
import csv
import dataclasses
import datetime
import decimal
import hashlib
import hmac
import json
import math
import re
import sys
import time
import typing
from pathlib import Path
from typing import Any

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from ast_gate import ALLOWED_IMPORTS, validate_skill_source  # noqa: E402
from skill_contract import DriftError, canonical_json, validate_and_reconcile  # noqa: E402

SAFE_MODULE_MAP = {
    "decimal": decimal,
    "csv": csv,
    "re": re,
    "json": json,
    "datetime": datetime,
    "math": math,
    "typing": typing,
    "dataclasses": dataclasses,
}

SAFE_BUILTINS = {
    "len": len,
    "str": str,
    "int": int,
    "bool": bool,
    "list": list,
    "dict": dict,
    "set": set,
    "tuple": tuple,
    "range": range,
    "enumerate": enumerate,
    "zip": zip,
    "sum": sum,
    "min": min,
    "max": max,
    "abs": abs,
    "round": round,
    "sorted": sorted,
    "isinstance": isinstance,
    "ValueError": ValueError,
    "KeyError": KeyError,
    "IndexError": IndexError,
    "TypeError": TypeError,
    "Exception": Exception,
    "True": True,
    "False": False,
    "None": None,
}


def _safe_import(name: str, globals_: Any = None, locals_: Any = None, fromlist: Any = (), level: int = 0) -> Any:
    top = name.split(".")[0]
    if level > 0 or top not in ALLOWED_IMPORTS or top not in SAFE_MODULE_MAP:
        raise ImportError(f"Blocked import in Run Sprite sandbox: {name}")
    return SAFE_MODULE_MAP[top]


def extract_pdf_text(data: bytes) -> str:
    """Pure-stdlib PDF text extractor handling <FEFF...> UTF-16BE and balanced (...) Tj."""
    out: list[str] = []
    i = 0
    n = len(data)
    while i < n:
        if data[i : i + 5] == b"<FEFF":
            end = data.find(b">", i)
            if end != -1:
                try:
                    out.append(bytes.fromhex(data[i + 5 : end].decode("ascii")).decode("utf-16-be"))
                except ValueError:
                    pass
                i = end + 1
                continue
        if data[i : i + 1] == b"(":
            j = i + 1
            depth = 1
            buf = bytearray()
            while j < n and depth > 0:
                b = data[j]
                if b == 0x5C and j + 1 < n:
                    buf.append(data[j + 1])
                    j += 2
                    continue
                if b == 0x28:
                    depth += 1
                    buf.append(b)
                elif b == 0x29:
                    depth -= 1
                    if depth > 0:
                        buf.append(b)
                else:
                    buf.append(b)
                j += 1
            tail = data[j : j + 6].lstrip()
            if tail.startswith(b"Tj"):
                out.append(buf.decode("latin-1", errors="replace"))
            i = j
            continue
        i += 1
    return "\n".join(out)


def load_input_text(input_path: Path, fmt: str) -> str:
    raw = input_path.read_bytes()
    resolved = fmt
    if resolved == "auto":
        suffix = input_path.suffix.lower()
        if suffix == ".pdf":
            resolved = "pdf"
        elif suffix == ".csv":
            resolved = "csv"
        else:
            resolved = "text"
    if resolved == "pdf":
        return extract_pdf_text(raw)
    return raw.decode("utf-8", errors="replace")


def execute_pinned_skill(
    skill_path: Path,
    expected_sha256: str,
    input_text: str,
) -> tuple[int, dict[str, Any]]:
    skill_bytes = skill_path.read_bytes()
    actual_sha256 = hashlib.sha256(skill_bytes).hexdigest()
    if not hmac.compare_digest(actual_sha256.lower(), expected_sha256.strip().lower()):
        return 2, {
            "status": "hash_mismatch",
            "expected_sha256": expected_sha256,
            "actual_sha256": actual_sha256,
            "ai_cost_usd": 0.0,
        }

    source = skill_bytes.decode("utf-8")
    ast_report = validate_skill_source(source)
    if not ast_report["passed"]:
        return 3, {
            "status": "ast_rejected",
            "violations": ast_report["violations"],
            "skill_sha256": actual_sha256,
            "ast_check": "FLAGGED",
            "ai_cost_usd": 0.0,
        }

    restricted_builtins = dict(SAFE_BUILTINS)
    restricted_builtins["__import__"] = _safe_import
    namespace: dict[str, Any] = {"__builtins__": restricted_builtins, "__name__": "dropsprite_skill"}

    t0 = time.perf_counter()
    try:
        exec(compile(source, str(skill_path.name), "exec"), namespace, namespace)  # noqa: S102
        fn = namespace.get("extract") or namespace.get("verify_invoice")
        if not callable(fn):
            return 3, {"status": "missing_entrypoint", "ast_check": "FLAGGED", "ai_cost_usd": 0.0}
        raw_result = fn(input_text)
        reconciled = validate_and_reconcile(raw_result)
    except DriftError as exc:
        ms = round((time.perf_counter() - t0) * 1000.0, 3)
        return 4, {
            "status": "schema_drift",
            "reason": str(exc),
            "execution_ms": ms,
            "skill_sha256": actual_sha256,
            "ast_check": "PASS",
            "ai_cost_usd": 0.0,
        }
    except ValueError as exc:
        ms = round((time.perf_counter() - t0) * 1000.0, 3)
        if "SCHEMA_DRIFT" in str(exc):
            return 4, {
                "status": "schema_drift",
                "reason": str(exc),
                "execution_ms": ms,
                "skill_sha256": actual_sha256,
                "ast_check": "PASS",
                "ai_cost_usd": 0.0,
            }
        return 1, {
            "status": "validation_error",
            "reason": str(exc),
            "execution_ms": ms,
            "skill_sha256": actual_sha256,
            "ast_check": "PASS",
            "ai_cost_usd": 0.0,
        }
    except Exception as exc:  # noqa: BLE001
        ms = round((time.perf_counter() - t0) * 1000.0, 3)
        return 1, {
            "status": "runtime_error",
            "reason": f"{type(exc).__name__}: {exc}",
            "execution_ms": ms,
            "skill_sha256": actual_sha256,
            "ast_check": "PASS",
            "ai_cost_usd": 0.0,
        }

    ms = round((time.perf_counter() - t0) * 1000.0, 3)
    return 0, {
        "status": "ok",
        "execution_ms": ms,
        "skill_sha256": actual_sha256,
        "ast_check": "PASS",
        "ai_cost_usd": 0.0,
        "exact_math_ok": True,
        "result": reconciled,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Execute a SHA-256-pinned DropSprite skill offline.")
    parser.add_argument("--skill", required=True, help="Path to skill.py")
    parser.add_argument("--expected-sha256", required=True, help="Pinned SHA-256 hex digest")
    parser.add_argument("--input", required=True, help="Path to invoice PDF/CSV/text file")
    parser.add_argument("--format", default="auto", choices=("auto", "pdf", "csv", "text"))
    args = parser.parse_args()

    input_text = load_input_text(Path(args.input), args.format)
    code, report = execute_pinned_skill(Path(args.skill), args.expected_sha256, input_text)
    print(canonical_json(report))
    return code


if __name__ == "__main__":
    raise SystemExit(main())
