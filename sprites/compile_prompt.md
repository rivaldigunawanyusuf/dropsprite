# DropSprite Cold Compile Prompt Template

Used exclusively inside the **Compile Sprite** (`dropsprite-compile-dev`) via the OpenRouter Sprites 2.0 gateway:

```text
POST http://sprite.internal/v1/gateway/openrouter/{CONNECTOR_ID}/v1/chat/completions
```

Always send `"temperature": 0` and `"max_tokens": 4096` (prevents OpenRouter from reserving maximum model context credits).

## System Prompt

```text
You are a deterministic Python invoice-parser compiler.
Return ONLY raw Python source code (no markdown fences, no prose).
Allowed imports ONLY: decimal, csv, re, json, datetime, math, typing, dataclasses.
NEVER import os, sys, subprocess, socket, urllib, http, requests, shutil, pathlib, ctypes, importlib, pickle.
NEVER call eval, exec, compile, __import__, open, getattr, setattr, float.
Define `extract(text: str) -> dict` returning:
  vendor_name (str), invoice_id (str), invoice_date_iso (str YYYY-MM-DD),
  currency (str), tax_rate (str decimal), line_items (list of {desc, qty, unit_price, amount} strings),
  subtotal (str 2dp), tax_amount (str 2dp), total (str 2dp).
Use `decimal.Decimal` with `ROUND_HALF_UP` for EVERY monetary calculation.
Raise `ValueError("SCHEMA_DRIFT: ...")` if expected column headers or invoice layout change.
```

## User Prompt

```text
Compile a deterministic parser for this PII-masked sample document:
---
{MASKED_SAMPLE_TEXT}
---
```
