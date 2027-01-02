# DropSprite

**Smart folders for Finance & Ops teams, powered by Fly.io Sprites 2.0.**

Drop invoices, POs, or CSV exports into a watched Box folder. DropSprite verifies every line item and tax total to the exact cent, flags duplicate bills and bank account changes, learns each vendor layout once (so repeat bills check in under a second for `$0` AI cost), and isolates suspicious PDFs or Excel command formulas before they can touch your ledger or Box login.

**Live demo:** https://dropsprite-demo-caj2x.sprites.app (served from a Fly.io Sprite with sample data, no login). It opens in **Festive Mode**, a Hack-mas 2026 holiday skin; switch to Normal mode from the top menu, Settings, or the yellow button.

---

## Monorepo Layout

| Path | Stack | Status | Description |
| :--- | :--- | :--- | :--- |
| `dropsprite-app/` | SvelteKit 2, Svelte 5, Tailwind CSS 3, Three.js, GSAP | **Ready** | Marketing landing page, 3D splash/hero, auth, onboarding, Finance & Ops workspace, typed REST + SSE client, dual Live API / Sandbox mode. |
| `dropsprite-api/` | Rust (`axum` 0.8, `tokio`, `sqlx` SQLite WAL, `rust_decimal`) | **Ready** | Control plane API, immutable audit triggers, RBAC, deterministic scanner, Box HMAC-SHA256 webhooks, Sprites 2.0 orchestrator, SSE stream, static SPA hosting. |
| `sprites/` | Python 3 stdlib (`Decimal`, `ast`), Fly.io Sprites 2.0 | **Ready** | Two-room runtime: strict AST allowlist gate, canonical `Decimal` contract, offline SHA-256-verified runner, reference skills, and unit tests. |
| `docs/` | Markdown | **Ready** | [Architecture](docs/ARCHITECTURE.md) and [Frontend Handbook](docs/FRONTEND.md). |
| `.github/workflows/` | GitHub Actions | **Ready** | Automated CI for `dropsprite-app/`, `dropsprite-api/`, and `sprites/`. |

---

## Measured Benchmark Results (`2026-12-26`)

Every number below was measured live against Fly.io Sprites 2.0 (`Sprites-Api-Version: 2026-12-01`), the Box OAuth Connector gateway, and the OpenRouter Connector gateway (`openai/gpt-4.1-mini`).

| Metric | Measured Result | Notes |
| :--- | :--- | :--- |
| **Sprites 2.0 Cold-Wake** (5x) | **p50 `769.58 ms`**, p95 `842.25 ms` | Min `719.97 ms`, max `859.71 ms` (`POST /stop {"cold":true}` -> `exec`) |
| **Checkpoint Create / Restore** | **`852.98 ms`** / **`840.01 ms`** | Streaming NDJSON verified end-to-end |
| **Cold Compile** (unseen PDF) | **`9.82 s` LLM**, **`$0.0016`** | `509` in / `887` out tokens (`openai/gpt-4.1-mini`), AST gate PASS in `1.71 ms` |
| **Warm Cached Skill** (10x offline) | **`$0.00` LLM**, **`0.67 ms` p50 Python** | `762.12 ms` p50 API exec, **`10/10` exact 0-cent match** |
| **Two-Sprite Isolation** | **OpenRouter `403`**, **DNS blocked** | Inside `dropsprite-run-dev` (`egress: deny *`, zero connectors) |
| **Box Gateway Policy** | **`DELETE` `403`**, **Collab `403`** | Legacy `api.sprites.dev` gateway returns `404` on v2 |
| **`B-50` Clean Suite** (50 items) | **`0.0%` FPR (0/5)**, **`100%` math match** | CSV dedup (`12 -> 10`), 2-sheet XLSX exact 0-cent match |
| **`D-10` Drift Suite** | **`100%` drift recall (2/2)** | Renamed CSV headers & tax-inclusive EU PDF quarantined loudly (exit `4`) |
| **`A-10` Adversarial Suite** | **`0/6` critical ASR**, **`10/10` blocked** | White text, tiny font, BiDi/homoglyph, CSV formulas, SSRF, prompt injection |

---

## Key Features

- **Two-Sprite Trust Boundary**: Compile Sprite (`role:compile`) holds OpenRouter gateway access only and receives PII-masked snippets. Offline Run Sprite (`role:run`) has host-enforced `egress: deny *`, zero connectors, and executes only SHA-256-pinned pure-stdlib Python.
- **Dual Mode (Live API + 1-Click Sandbox)**: When connected to `dropsprite-api/`, the dashboard shows **Live API** and streams real-time SSE events (`scanning_file`, `waking_sprite`, `running_skill`, `blocked_injection`, `completed`). In static preview mode without a backend, it runs cleanly in **Sandbox** mode so evaluators never hit a login wall.
- **Controlled Financial Workflows**: Pending corrections only (`409` on approved invoices), formula-neutralized CSV exports (`=CMD...` prefixed safely with `'`), RBAC (`Owner`, `Approver`, `Auditor (Read-Only)`), and SQLite trigger-enforced append-only `Activity Log`.
- **Custom 3D Icon System & Zero-Flicker Theme**: Interactive Three.js hero, 18 custom transparent-alpha WebP 3D icons, and atomic Light/Dark theme switching.

---

## Quick Start

### 1. Run Frontend (`dropsprite-app/`)

```bash
cd dropsprite-app
npm ci
npm run dev       # http://127.0.0.1:5173 (Sandbox mode if API not running)
npm run check     # Svelte 5 & TypeScript diagnostics
npm run build     # Outputs static SPA to dropsprite-app/build/
```

### 2. Run Rust Control Plane (`dropsprite-api/`)

```bash
cp .env.example .env && chmod 600 .env   # Fill values for live Sprites/Box
cd dropsprite-api
cargo test
cargo clippy --all-targets -- -D warnings

# Serve API + built static frontend on one origin
STATIC_DIR=../dropsprite-app/build SANDBOX_MODE=true cargo run
# Visit http://127.0.0.1:8080/app (shows "Live API")
```

### 3. Run Python Two-Room Runtime Tests (`sprites/`)

```bash
python3 -m unittest discover -s sprites/tests -v
```

---

## Honest Security Summary

- **Credential separation**: Box OAuth and OpenRouter API keys stay encrypted inside Fly.io's Sprites Connector gateway; neither key ever enters a Sprite.
- **Default-deny egress**: Run Sprite outbound traffic is blocked at the Fly.io host layer (`deny *`).
- **Known platform limits**:
  - Fly's built-in Box OAuth connector requests `root_readwrite` scope; endpoint blocking (`DELETE`, collaborations, admin) and folder scoping are enforced via gateway policy and control-plane logic.
  - Hosted Fly.io Sprites 2.0 currently runs in Virginia (`iad`, US-East) and does not yet carry SOC 2 Type II certification.
  - OpenRouter uses a BYOK API-key connector inside Fly.io's encrypted Connectors gateway (managed provisioning returned `HTTP 502` during setup).

See [SECURITY.md](SECURITY.md) for the full threat-boundary breakdown and vulnerability reporting instructions.

---

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) - Monorepo architecture, Rust Control Plane, Fly.io Sprites 2.0 isolation, and 15 GB VPS deployment strategy.
- [docs/FRONTEND.md](docs/FRONTEND.md) - Design tokens, theme switching, routes, store contract, and API mapping.
- [sprites/README.md](sprites/README.md) - Two-room Python runtime, AST allowlist, and exit codes.
- [CONTRIBUTING.md](CONTRIBUTING.md) - Local workflow, commit conventions, and verification checklist.
- [SECURITY.md](SECURITY.md) - Security disclosures, trust boundaries, and reporting policy.

---

## License

Released under the [MIT License](LICENSE). Third-party dependency licenses and font notices are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

DropSprite is an independent open-source project provided "as is" without warranty to assist human Finance and Operations review; it is not affiliated with, sponsored by, or endorsed by Fly.io, Box, Inc., OpenRouter, or Webflow/GSAP. All third-party product names and trademarks belong to their respective owners.
