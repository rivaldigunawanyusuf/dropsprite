# DropSprite Architecture

This document describes the current frontend architecture and the planned Rust Control Plane + Fly.io Sprites 2.0 backend that will join this monorepo.

## System Overview

```mermaid
flowchart LR
    U[Finance / Ops User] --> WEB[dropsprite-app\nSvelteKit 5 Static SPA]
    BOX[Box Cloud Folder] -->|Webhook HMAC-SHA256| API[dropsprite-api\nRust Axum Control Plane]
    WEB <-->|HTTPS JSON API| API
    API --> DB[(SQLite WAL\nLedger & Audit Log)]
    API -->|Sprites HTTP API| GW[Sprites Connector Gateway\nHolds Box & LLM Keys]
    GW -->|Scoped File Read/Write| RUN[Run Sprite\nDefault-Deny Egress\nPinned Python Skill]
    API -->|New Vendor Layout Only| COMP[Compile Sprite\nAST Check & SHA-256 Pin]
    COMP -->|Verified Skill Artifact| RUN
```

## 1. Current Monorepo Layer: `dropsprite-app/`

- Static SPA built with **SvelteKit 2 + Svelte 5 runes + Tailwind CSS 3 + `@sveltejs/adapter-static`**.
- Pure in-memory reactive state (`src/lib/stores/workspace.svelte.ts`) seeded from `src/lib/data/defaultWorkspace.json`. Refreshing the browser restores clean default sample data.
- Structured so store methods map cleanly to future REST/JSON endpoints on `dropsprite-api/` (see [FRONTEND.md](FRONTEND.md)).

## 2. Planned Backend Layer: `dropsprite-api/` (Rust)

- **Stack**: `axum` (HTTP router), `tokio` (async runtime), `sqlx` (SQLite in WAL mode), `reqwest` (outbound HTTP client), `tower-http` (CORS, compression, security headers), `tracing` (structured logs).
- **Responsibilities**:
  - Verify incoming storage webhooks (e.g., Box Webhooks V2 HMAC-SHA256 signatures).
  - Manage user sessions, RBAC (`Owner`, `Approver`, `Auditor (Read-Only)`), Smart Folder rules, and approval thresholds.
  - Enforce immutable append-only `activity_log` inserts and controlled invoice status transitions (`needs_review` -> `approved` / `blocked`, and audited `approved` -> `needs_review` reopen).
  - Coordinate Compile vs. Run Sprite lifecycles and pin verified Python skill SHA-256 digests.
  - Optionally embed or serve `dropsprite-app/build/` via Caddy reverse proxy with automatic HTTPS.

### Pluggable Storage Connector Trait

To keep Box decoupled from core workflow logic (and simplify adding Google Drive, S3, or IMAP Email later), storage access sits behind a Rust trait boundary:

```rust
pub trait StorageConnector: Send + Sync {
    async fn verify_webhook(&self, headers: &HeaderMap, body: &[u8]) -> Result<(), AuthError>;
    async fn list_folder(&self, folder_id: &str) -> Result<Vec<RemoteFile>, StorageError>;
    async fn download_file(&self, file_id: &str) -> Result<bytes::Bytes, StorageError>;
    async fn upload_artifact(&self, folder_id: &str, name: &str, data: &[u8]) -> Result<RemoteFile, StorageError>;
}
```

## 3. Planned Agent Runtime: `sprites/` (Fly.io Sprites 2.0)

- **Two-Sprite Isolation**:
  - **Compile Sprite**: Invoked only when an unseen vendor layout arrives. Generates a deterministic Python parser using `decimal.Decimal` arithmetic. Output undergoes static AST validation and test verification before pinning its SHA-256 hash.
  - **Run Sprite**: Executes only pinned Python skills against untrusted PDFs/CSVs with **default-deny network egress**. No LLM API call and no `$` token spend on repeat layouts.
- **Credential Zero-Exposure**: Box and LLM keys remain inside the Fly.io Sprites Connector gateway; the Sprite only accesses explicitly allowed proxy endpoints (blocking delete, share, and admin operations).
- **Checkpoints & Rollback**: Versioned automation rules map to immutable checkpoints so Finance teams can roll back cleanly if a vendor template changes.

## 4. Low-Footprint VPS Deployment Strategy

Target initial production host: **Ubuntu 22.04 LTS, 8 GB RAM, 15 GB total disk**.

- **Zero builds on VPS**: Cross-compile or build the Rust release binary + static SvelteKit bundle in GitHub Actions (`ubuntu-22.04` glibc or `musl` target).
- **Artifact deploy**: Ship only the stripped binary and static assets over SSH/`rsync`, then restart via `systemd`.
- **Disk hygiene**:
  - Cap `systemd-journald` log retention (e.g., `SystemMaxUse=200M`).
  - Run SQLite in WAL mode with continuous off-host replication (e.g., Litestream to S3/R2).
  - Avoid Docker images, Rust toolchains, and `node_modules/` on the production server.

## 5. Planned Monorepo Evolution

```text
dropsprite/
├── dropsprite-app/        # SvelteKit 5 static frontend (present)
├── dropsprite-api/        # Rust Axum Control Plane (next)
├── sprites/               # Python skill templates & policy fixtures (next)
├── docs/                  # Architecture & developer handbooks (present)
└── .github/workflows/     # Per-package CI (frontend-ci.yml present)
```
