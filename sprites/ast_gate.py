#!/usr/bin/env python3
"""Strict pure-stdlib AST allowlist gate for DropSprite compiled skill.py files."""

from __future__ import annotations

import ast
import json
import sys
from pathlib import Path
from typing import Any

ALLOWED_IMPORTS = frozenset(
    {
        "decimal",
        "csv",
        "re",
        "json",
        "datetime",
        "math",
        "typing",
        "dataclasses",
    }
)

FORBIDDEN_NAMES = frozenset(
    {
        "eval",
        "exec",
        "compile",
        "__import__",
        "open",
        "getattr",
        "setattr",
        "delattr",
        "globals",
        "locals",
        "vars",
        "breakpoint",
        "input",
        "float",
    }
)

FORBIDDEN_ATTRS = frozenset(
    {
        "__globals__",
        "__subclasses__",
        "__builtins__",
        "__class__",
        "__mro__",
        "__bases__",
        "__code__",
        "__dict__",
        "environ",
        "system",
        "popen",
        "Popen",
        "check_output",
        "urlopen",
    }
)


def validate_skill_source(source: str) -> dict[str, Any]:
    """Validate Python skill source against DropSprite's strict AST allowlist."""
    violations: list[str] = []
    try:
        tree = ast.parse(source)
    except SyntaxError as exc:
        return {
            "passed": False,
            "violations": [f"syntax_error:{exc.msg}@line:{exc.lineno}"],
            "has_entrypoint": False,
            "uses_decimal": False,
        }

    has_entrypoint = False
    uses_decimal = False

    for node in ast.walk(tree):
        if isinstance(node, ast.FunctionDef) and node.name in ("extract", "verify_invoice"):
            has_entrypoint = True

        elif isinstance(node, ast.Import):
            for alias in node.names:
                top = alias.name.split(".")[0]
                if top not in ALLOWED_IMPORTS:
                    violations.append(f"forbidden_import:{top}")
                if top == "decimal":
                    uses_decimal = True

        elif isinstance(node, ast.ImportFrom):
            top = (node.module or "").split(".")[0]
            if not top or node.level > 0:
                violations.append("forbidden_relative_import")
            elif top not in ALLOWED_IMPORTS:
                violations.append(f"forbidden_import_from:{top}")
            if top == "decimal":
                uses_decimal = True

        elif isinstance(node, ast.Name):
            if node.id in FORBIDDEN_NAMES:
                violations.append(f"forbidden_name:{node.id}")
            if node.id == "Decimal":
                uses_decimal = True

        elif isinstance(node, ast.Attribute):
            if node.attr in FORBIDDEN_ATTRS:
                violations.append(f"forbidden_attr:{node.attr}")
            elif node.attr.startswith("__") and node.attr.endswith("__"):
                violations.append(f"forbidden_dunder_attr:{node.attr}")

    if not has_entrypoint:
        violations.append("missing_entrypoint:extract_or_verify_invoice")
    if not uses_decimal:
        violations.append("missing_decimal_arithmetic")

    deduped = sorted(set(violations))
    return {
        "passed": len(deduped) == 0,
        "violations": deduped,
        "has_entrypoint": has_entrypoint,
        "uses_decimal": uses_decimal,
    }


def main() -> int:
    if len(sys.argv) != 2:
        print(json.dumps({"passed": False, "violations": ["usage: ast_gate.py <path>"]}))
        return 1
    path = Path(sys.argv[1])
    if not path.is_file():
        print(json.dumps({"passed": False, "violations": [f"file_not_found:{path}"]}))
        return 1
    report = validate_skill_source(path.read_text(encoding="utf-8"))
    print(json.dumps(report))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
