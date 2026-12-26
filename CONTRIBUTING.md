# Contributing to DropSprite

Thank you for helping build DropSprite. Because this repository is transitioning from the finished SvelteKit 5 frontend (`dropsprite-app/`) into a full **SvelteKit + Rust + Fly.io Sprites** monorepo, keeping commits small, scoped, and easy to review helps everyone move quickly.

## Monorepo Conventions

- `dropsprite-app/`: Frontend web application (SvelteKit 2 + Svelte 5 runes + Tailwind CSS 3).
- `dropsprite-api/` *(planned)*: Rust Control Plane (`axum`, `tokio`, `sqlx` SQLite WAL).
- `sprites/` *(planned)*: Deterministic Python skill runtime templates and Fly.io Sprites policies.
- `docs/`: Technical architecture and frontend design/handoff documentation.

## Development Workflow

1. **Create a focused branch** from `main`:
   ```bash
   git checkout -b feat/your-short-topic
   ```
2. **Follow `.editorconfig` formatting**:
   - Tabs for `.svelte`, `.ts`, `.js`, `.css`, `.html`, `.json`.
   - 2 spaces for `.yml`, `.yaml`, `.md`.
   - 4 spaces for `.rs`, `.toml`, `.py`.
3. **Keep secrets and local artifacts out of Git**:
   - Never commit `.env` files, API tokens, real invoices, or personal PII.
   - Local databases (`*.sqlite*`) and build output (`build/`, `target/`, `node_modules/`) are ignored by `.gitignore`.

## Verification Checklist Before Opening a PR

### Frontend (`dropsprite-app/`)
```bash
cd dropsprite-app
npm run check
npm run build
```
Both commands must exit `0` with zero warnings or errors.

### Secret Scan (Recommended)
```bash
gitleaks detect --source . --verbose
```

### Future Backend (`dropsprite-api/`)
Once the Rust crate is added, also run:
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Commit Style

Use [Conventional Commits](https://www.conventionalcommits.org/) with a clear scope that matches the directory or domain:

- `feat(web): ...` / `feat(files): ...` / `feat(api): ...`
- `fix(ui): ...`
- `style(web): ...`
- `assets(web): ...`
- `refactor(state): ...`
- `ci(web): ...`
- `docs(repo): ...`
- `chore(repo): ...`

Group related file changes into focused commits so git history stays readable for future contributors.

## Design & UX Principles

- Write UI copy for non-technical Finance and Operations users first; keep engineering proof (Python rules, SHA-256 hashes, Fly.io Sprite traces) behind progressive disclosure (`Developer View`).
- Preserve domain-accurate internal controls: do not add manual create/edit/delete actions to append-only audit logs (`Activity Log`) or silently mutate `Approved Ledger` rows.
- Verify both Light and Dark mode contrast and avoid adding `transition-colors` on elements that break atomic theme switching.
