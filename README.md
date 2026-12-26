# DropSprite

**Smart folders for Finance & Ops teams, powered by Fly.io Sprites.**

Drop invoices, POs, or CSV exports into a watched Box folder. DropSprite verifies every line item and tax total to the exact cent, flags duplicate bills and bank account changes, learns each vendor layout once (so repeat bills check in under a second for `$0` AI cost), and isolates suspicious PDFs or Excel command formulas before they can touch your ledger or Box login.

> **Current Monorepo Stage:** The **SvelteKit 5 frontend (`dropsprite-app/`)** is complete and runnable as a full interactive demo backed by in-memory JSON sample data (refreshing restores defaults). The **Rust Control Plane (`dropsprite-api/`)** and **Fly.io Sprites runtime (`sprites/`)** are designed in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and scheduled next in this monorepo.

---

## Monorepo Layout

| Path | Stack | Status | Description |
| :--- | :--- | :--- | :--- |
| `dropsprite-app/` | SvelteKit 2, Svelte 5, Tailwind CSS 3, Three.js, GSAP | Ready (Interactive Demo) | Marketing landing page, 3D splash/hero, auth, 3-step onboarding, and full Finance & Ops workspace. |
| `dropsprite-api/` | Rust (`axum`, `tokio`, `sqlx` SQLite WAL) | Planned | Control plane API, webhook verification, pluggable storage connectors, and static frontend hosting. |
| `sprites/` | Python (`Decimal`), Fly.io Sprites 2.0 | Planned | Isolated two-Sprite compile/run environment with default-deny egress and AST/SHA-256 gating. |
| `docs/` | Markdown | Ready | [Architecture](docs/ARCHITECTURE.md) and [Frontend Handbook](docs/FRONTEND.md). |
| `.github/workflows/` | GitHub Actions | Ready | Automated `npm run check` and static production build CI for `dropsprite-app/`. |

---

## Key Features (`dropsprite-app/`)

- **Informative 3D Landing Page (`/`)**: Interactive Three.js folder reacting to 3 real invoice cases (`Verified`, `Bank swap`, `Blocked PDF`), standout feature breakdown, a plain-English **Why files get blocked vs. not blocked** 3-outcome explainer, and honest security isolation diagrams.
- **3D Splash, Auth & Onboarding**: Seamless 3D splash intro (`?splash=1` replays, `?splash=0` skips), sign-in/register with 1-click demo personas, and a 3-step guided smart-folder setup wizard.
- **Cloud-Style File Explorer (`/app/folders`)**: Familiar Box/Drive/Dropbox-inspired list and grid views with breadcrumbs, search, status filters, sorting, drag-and-drop upload, Smart Shield folder badges, and a contextual right-hand inspector (`Smart Checks` / `Details`).
- **Side-by-Side Invoice Review (`/app/review`)**: Paper invoice preview with clickable region highlights, cent-exact checks, bank-change warnings, pre-approval field corrections, and progressive-disclosure technical execution proof (`Developer View`).
- **Human-Friendly Blocked Files Room (`/app/blocked`)**: Plain-English explanations for hidden PDF instructions and disguised Excel command formulas (`=CMD...`), reassuring status framing, expandable exact-text evidence, and an IT/engineers isolation proof panel.
- **Custom 3D Icon System & Zero-Flicker Theme**: 18 custom transparent-alpha WebP 3D icons (`static/images/icons/`) with Porcelain / Royal Cobalt / Signal Tangerine light mode and Obsidian dark mode switched atomically via View Transitions.

---

## Domain-Accurate Access & CRUD Controls

Permissions mirror real Finance/AP internal controls rather than exposing unrestricted CRUD on sensitive audit records:

| Workspace Area | Allowed Actions | Rationale |
| :--- | :--- | :--- |
| **Settings > Team & Roles** | Full CRUD (`Add`, `Read`, `Edit`, `Remove`) | Admins manage Finance approvers and read-only auditors (last member protected). |
| **Settings > Workspace & Profile** | Read + Edit | Update workspace name, display name, and role. |
| **Settings > Box Connection & Privacy** | Read-only | Displays connection status and honest scope/region limits. |
| **My Files > Smart Folders** | Full CRUD (`Create`, `Read`, `Edit`, `Pause/Resume`, `Delete`) | Configure watched Box paths, rules, and dollar thresholds (files move safely on delete). |
| **Saved Automations** | Full CRUD (`Create`, `Read`, `Edit` with auto-versioning, `Restore`, `Pause`, `Delete`) | Manage vendor checking rules with version rollback history. |
| **Review & Approve** *(pending)* | Read + Edit corrections (pre-approval) + Approve + Block | Fix extraction typos before approval; no silent deletes or status bypasses. |
| **Approved Ledger** | Read + Filter + Export CSV + `Reopen` | Books cannot be forged manually, silently edited, or deleted. Changes must reopen to Review. |
| **Blocked Files** | Read + Inspect Evidence + `Move to Review` + `Delete Safely` | Untrusted files cannot be forged or modified. |
| **Activity Log** | Read-only (Append-Only) + Filter + `Export Audit CSV` | Tamper-evident audit trail. Entries are logged automatically and cannot be added, edited, or deleted. |

---

## Tech Stack

- **Frontend**: SvelteKit `2.x`, Svelte `5` runes (`$state`, `$derived`, `$effect`, `$props`), TypeScript `5.7`, Tailwind CSS `3.4`, `@sveltejs/adapter-static`.
- **Visuals & Motion**: Lazy-loaded `three` (with `performance.now()` timing), `gsap` scroll and entrance choreography, `@lucide/svelte` for crisp chrome glyphs, and 18 custom `@2x` WebP 3D icons.
- **Typography**: `Bricolage Grotesque` (display), `Plus Jakarta Sans` (UI/body), `JetBrains Mono` (numbers, IDs, code).
- **Planned Backend & Runtime**: Rust (`axum`, `tokio`, `sqlx` SQLite WAL) + Fly.io Sprites 2.0 (`Box` + managed LLM connectors).

---

## Quick Start

Requires **Node.js 22+** and **npm**.

```bash
git clone https://github.com/rivaldigunawanyusuf/dropsprite.git
cd dropsprite/dropsprite-app

# Install dependencies
npm ci

# Start local dev server at http://127.0.0.1:4173
npm run dev

# Type-check and Svelte diagnostics (fails on warnings)
npm run check

# Build static production output into dropsprite-app/build/
npm run build

# Preview production build locally
npm run preview
```

Useful URL parameters while exploring:
- `/?splash=1` forces the 3D splash screen to replay.
- `/?splash=0` skips the splash intro and lands directly on the hero.
- Toggle **Developer View** inside the `/app` top bar to expand optional Fly.io Sprite isolation details, SHA-256 hashes, and generated Python rule previews.

---

## Honest Security Summary

DropSprite is designed around strict isolation between untrusted documents and account credentials:

- **Credential separation**: Box and LLM API credentials stay outside the Fly.io Sprite inside the Sprites Connector gateway.
- **Default-deny egress**: Document inspection runs without general outbound internet access.
- **Human-in-the-loop controls**: High-value bills, duplicate invoice numbers, bank account changes, and suspicious attachments stop before reaching approved exports.
- **Current honest limits**:
  - The current frontend demo runs purely in memory with sample JSON (no live backend persistence yet).
  - The planned Box connector uses Box root read/write scope while blocking delete/share/admin endpoints at the connector policy layer.
  - Hosted Fly.io Sprites 2 workloads currently target Virginia (`iad`, US-East) and do not yet carry SOC 2 Type II certification.

See [SECURITY.md](SECURITY.md) for the full trust-boundary breakdown and vulnerability reporting instructions.

---

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Target monorepo architecture, Rust Control Plane, Fly.io Sprites isolation, and 15 GB VPS deployment budget.
- [docs/FRONTEND.md](docs/FRONTEND.md) — Design tokens, theme switching, routes, store contract, and API integration plan.
- [CONTRIBUTING.md](CONTRIBUTING.md) — Local workflow, commit conventions, and verification checklist.
- [SECURITY.md](SECURITY.md) — Security disclosures, threat boundaries, and reporting policy.

---

## License

Released under the [MIT License](LICENSE).
