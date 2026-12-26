# DropSprite Two-Room Runtime (`sprites/`)

Hardware-isolated execution layer built for **Fly.io Sprites 2.0** (`Sprites-Api-Version: 2026-12-01`).

## Two-Sprite Trust Boundary

| Room | Sprite | Attached Connectors | Egress Policy | Sees Untrusted File? |
| --- | --- | --- | --- | --- |
| **Compile Sprite** | `dropsprite-compile-dev` | OpenRouter gateway only (`role:compile`) | Restricted via connector allowlist | **No** — masked sample snippet only |
| **Run Sprite** | `dropsprite-run-dev` | **None** | Host-enforced `deny *` | Yes — executes SHA-256-pinned pure-stdlib Python only |

Neither Sprite ever receives raw Box OAuth tokens or raw OpenRouter API keys.

## Runtime Files

- `ast_gate.py` — Pure-stdlib AST allowlist validator rejecting unsafe imports, calls, dunder access, and float money casts.
- `skill_contract.py` — `Decimal` quantization, canonical JSON serializer, and exact 0-cent reconciliation validator.
- `run_skill.py` — Offline Run Sprite executor verifying exact SHA-256 (`hmac.compare_digest`), AST allowlist, and `SCHEMA_DRIFT` quarantine (exit code `4`).
- `compile_prompt.md` — Minimal prompt template for Cold Compile (always passes `max_tokens: 4096`).
- `reference_skills/` — Hand-verified `Decimal` reference skills for CSV and PDF invoices.
- `tests/` — Unit tests (`python3 -m unittest discover -s sprites/tests -v`).

## Exit Codes (`run_skill.py`)

| Code | Meaning |
| ---: | --- |
| `0` | Verified exact 0-cent match |
| `1` | Unexpected parse/runtime error |
| `2` | Skill SHA-256 digest mismatch (aborted) |
| `3` | AST allowlist security gate failed (aborted) |
| `4` | Loud `SCHEMA_DRIFT` quarantine (routed to manual review) |
