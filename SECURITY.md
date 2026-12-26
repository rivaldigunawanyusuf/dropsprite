# Security Policy

DropSprite processes sensitive business documents (vendor invoices, purchase orders, contracts, and CSV exports). Security transparency is a core product requirement.

## Reporting a Vulnerability

If you discover a security vulnerability, please **do not open a public GitHub issue** with exploit details.

Instead, report it privately via GitHub Security Advisories on this repository (**Security** tab > **Report a vulnerability**). Include:
- Affected path or component
- Steps to reproduce or minimal proof of concept
- Potential impact and suggested mitigation (if known)

## Trust Boundaries & Architecture

DropSprite separates document processing into three isolated layers:

1. **Control Plane (`dropsprite-api/`)**: Handles user authentication, webhook signature verification (HMAC-SHA256), rule metadata, SQLite WAL audit ledger, and policy enforcement. Never executes untrusted document parsers directly.
2. **Isolated Fly.io Sprite Runtime (`sprites/`)**: Untrusted PDFs and CSVs open inside a hardware-isolated Linux computer with default-deny outbound egress. A separate **Compile Sprite** and **Run Sprite** ensure compiled skills are AST-checked and SHA-256 pinned before execution.
3. **Sprites Connector Gateway**: Holds third-party API credentials (such as Box and managed LLM providers) strictly outside the Sprite filesystem and environment variables.

## What This Architecture Does and Does Not Guarantee

### Mitigated by Design
- **Credential exfiltration via indirect prompt injection**: External API keys never enter the Sprite where untrusted PDFs/CSVs are parsed.
- **Rogue outbound exfiltration**: Default-deny network egress prevents untrusted scripts from posting extracted data to arbitrary external hosts.
- **Uncontrolled spreadsheet command execution**: CSV formula neutralization catches dangerous leading formulas (for example `=CMD|...`) before ledger export.
- **Silent tampering of approved books**: `Approved Ledger` rows cannot be forged manually or deleted directly; changes must reopen to Review and emit an immutable `Activity Log` event.

### Current Honest Limitations
- The `dropsprite-app/` frontend supports both Live API mode (connected to `dropsprite-api/`) and a client-side Sandbox mode using synthetic JSON data so evaluators can test safely without uploading real documents.
- Native Box integration via Fly.io's built-in Box OAuth connector requests `root_readwrite` scope; endpoint blocking (delete, share, collaborations, and admin endpoints) and folder scoping are enforced via gateway policy and control-plane logic.
- Hosted Fly.io Sprites 2 instances currently run in Virginia (`iad`, US-East) and do not yet hold SOC 2 Type II certification.
- First-time compilation of a new vendor layout sends extracted document text to the configured LLM provider once; repeat documents matching the pinned Python skill run locally with zero LLM calls.

## Repository Hygiene

- Never commit real customer invoices, API keys, OAuth tokens, `.env` files, or private keys.
- Run `gitleaks detect --source . --verbose` before publishing branches or tags.
