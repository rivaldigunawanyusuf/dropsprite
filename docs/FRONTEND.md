# Frontend Developer Handbook (`dropsprite-app/`)

Guide for contributors extending the SvelteKit 5 frontend or wiring it to the upcoming Rust Control Plane (`dropsprite-api/`).

## Directory Structure

```text
dropsprite-app/
├── src/
│   ├── app.css                        # Design tokens, dark mode, atomic theme switch & utility rules
│   ├── app.html                       # Google Fonts + initial theme bootstrap script
│   ├── lib/
│   │   ├── components/
│   │   │   ├── AppIcon.svelte         # Unified 3D WebP icon component (18 icons)
│   │   │   ├── BrandMark.svelte       # Sculptural isometric layered folder-prism SVG logo
│   │   │   ├── ConfirmDialog.svelte   # Accessible modal confirmation ($props.id() safe)
│   │   │   ├── DropFileModal.svelte   # Drag-and-drop upload + 4 sample scenario triggers
│   │   │   ├── InvoiceEditorModal.svelte  # Pre-approval pending invoice correction modal
│   │   │   ├── SidebarIcon.svelte     # Sidebar navigation 3D icon wrapper
│   │   │   ├── SplashOverlay.svelte   # 3D splash screen (?splash=1 / ?splash=0)
│   │   │   ├── ThemeToggle.svelte     # Light / Dark / System selector
│   │   │   ├── ThreeFolderHero.svelte # Lazy-loaded Three.js interactive 3D folder
│   │   │   └── ToastStack.svelte      # Overflow-safe toast stack (overflow-wrap: anywhere)
│   │   ├── data/
│   │   │   └── defaultWorkspace.json  # Clean synthetic seed dataset
│   │   ├── motion/
│   │   │   └── gsap.ts                # Reduced-motion-aware GSAP & ScrollTrigger helpers
│   │   ├── stores/
│   │   │   ├── theme.svelte.ts        # Atomic Light/Dark/System theme state
│   │   │   ├── toasts.svelte.ts       # Ephemeral notification queue
│   │   │   └── workspace.svelte.ts    # Reactive workspace state & domain actions
│   │   ├── format.ts                  # Currency formatting helpers
│   │   └── types.ts                   # Shared TypeScript interfaces
│   └── routes/
│       ├── +layout.svelte / +layout.ts
│       ├── +page.svelte               # Public landing page
│       ├── login/+page.svelte         # Sign-in + 1-click demo personas
│       ├── register/+page.svelte      # Registration flow
│       ├── onboarding/+page.svelte    # 3-step guided smart-folder wizard
│       └── app/
│           ├── +layout.svelte         # Dashboard shell + custom 3D sidebar + mobile drawer
│           ├── +page.svelte           # Overview KPIs, SVG weekly chart, attention queue
│           ├── review/+page.svelte    # Side-by-side invoice preview & approval
│           ├── folders/+page.svelte   # Cloud-drive My Files explorer + folder CRUD + inspector
│           ├── ledger/+page.svelte    # Controlled Approved Ledger + Reopen + CSV export
│           ├── blocked/+page.svelte   # Human-friendly Blocked Files room + IT proof panel
│           ├── automations/+page.svelte # Versioned Saved Automations CRUD
│           ├── activity/+page.svelte  # Immutable append-only Activity Log + Audit CSV export
│           └── settings/+page.svelte  # Box status, Profile edit, Team CRUD, honest limits
└── static/
    ├── favicon.svg
    └── images/
        ├── splash-3d-prism.webp
        ├── auth-3d-sculpture.webp
        ├── bento-3d-folder.webp
        ├── bento-3d-shield.webp
        └── icons/                     # 18 transparent-alpha 128x128 WebP 3D icons
```

## Design System & Tokens

- **Palette**: Porcelain (`#F4F6FA` canvas, `#FFFFFF` surface), Royal Cobalt (`#1D4ED8` primary), Signal Tangerine (`#E04F16` accent), Obsidian Dark (`#070B14` canvas, `#0F1624` surface).
- **Typography**: `Bricolage Grotesque` (display), `Plus Jakarta Sans` (UI/body), `JetBrains Mono` (currency totals, invoice numbers, code snippets).
- **Atomic Theme Switching**: `theme.svelte.ts` sets `data-theme-switching` on `:root` briefly during toggles and uses `document.startViewTransition()` where supported so tabs, buttons, and cards flip simultaneously without flicker. Avoid adding `transition-colors` onto icons or chrome that should snap with the theme.
- **Unbroken Filename Resilience**: Always apply `min-w-0`, `break-words`, `[overflow-wrap:anywhere]`, or constrained `truncate` + `title={fileName}` on dynamic filename outputs (toasts, tables, headers, dialogs).
- **Unique Dialog IDs**: `ConfirmDialog.svelte` uses Svelte 5 `$props.id()` so pages with multiple confirmation dialogs maintain distinct `aria-labelledby` / `aria-describedby` associations.

## Custom 3D Icon Catalog (`AppIcon.svelte`)

- **Sidebar set (`sidebar-*.webp`)**: `overview`, `review`, `folders`, `ledger`, `blocked`, `automations`, `activity`, `settings`.
- **UI & status set (`icon-*.webp`)**: `verified`, `alert`, `shield-safe`, `clock`, `upload`, `pdf-doc`, `csv-sheet`, `lock`, `users`, `info`.
- Small navigation chrome (`12px-16px` arrows, chevrons, close `X`, search, sort) uses `@lucide/svelte` for crisp vector sharpness.

## Wiring to the Future Rust API (`dropsprite-api/`)

Replace the in-memory mutations inside `src/lib/stores/workspace.svelte.ts` one domain at a time while preserving existing TypeScript interfaces in `src/lib/types.ts`:

| Store Method | Planned HTTP Endpoint |
| :--- | :--- |
| Initial load (`defaultWorkspace.json`) | `GET /api/v1/workspace` |
| `updateWorkspaceProfile` | `PATCH /api/v1/workspace/profile` |
| `addTeamMember` / `updateTeamMember` / `deleteTeamMember` | `POST / PATCH / DELETE /api/v1/team-members` |
| `addFolder` / `updateFolder` / `deleteFolder` | `POST / PATCH / DELETE /api/v1/folders` |
| `toggleFolderStatus` / `toggleFolderRule` / `updateFolderThreshold` | `PATCH /api/v1/folders/:id/rules` |
| `createAutomation` / `updateAutomation` / `deleteAutomation` | `POST / PATCH / DELETE /api/v1/automations` |
| `rollbackAutomation` | `POST /api/v1/automations/:id/rollback` |
| `simulateIncomingFile` | `POST /api/v1/folders/:id/upload` |
| `updateInvoice` *(pending only)* | `PATCH /api/v1/invoices/:id` |
| `approveInvoice` | `POST /api/v1/invoices/:id/approve` |
| `sendToBlocked` / `releaseBlockedToReview` / `reopenToReview` | `POST /api/v1/invoices/:id/status` |
| `keepBlocked` | `DELETE /api/v1/blocked/:id` |
| `exportLedgerCsv` / `exportActivityCsv` | `GET /api/v1/exports/ledger.csv` / `audit.csv` |

Keep `Activity Log` strictly append-only on both frontend and backend.
