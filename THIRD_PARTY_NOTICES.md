# Third-Party Notices

DropSprite is released under the [MIT License](LICENSE). This file summarizes the licenses of third-party packages and fonts bundled or used by this repository.

## Frontend (`dropsprite-app/`)

| Package | Version | License | Notes |
| :--- | :--- | :--- | :--- |
| `@lucide/svelte` | `1.96.0` | ISC | UI icons |
| `three` | `0.188.0` | MIT | 3D hero sculpture |
| `gsap` | `3.15.1` | Standard 'no charge' license ([gsap.com/standard-license](https://gsap.com/standard-license)) | Used solely for DropSprite UI motion; not a visual web or animation builder |
| `@fontsource/bricolage-grotesque` | `6.0.0` | OFL-1.1 | Self-hosted display font (weights 500, 600, 700) |
| `@fontsource/plus-jakarta-sans` | `6.0.0` | OFL-1.1 | Self-hosted UI font (weights 400, 500, 600, 700) |
| `@fontsource/jetbrains-mono` | `6.0.0` | OFL-1.1 | Self-hosted monospace font (weights 400, 500) |

All remaining frontend build and development dependencies use permissive licenses (`MIT`, `ISC`, `Apache-2.0`, `BSD-3-Clause`, and build-only `CC-BY-4.0` for `caniuse-lite`). No external font CDNs are queried at runtime.

## Backend (`dropsprite-api/`)

The Rust control plane (`dropsprite-api/Cargo.toml`, 306 resolved crates in `Cargo.lock`) uses exclusively permissive licenses:

- `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `0BSD`, `Unlicense`, `Unicode-3.0`, and `CDLA-Permissive-2.0`.
- Zero mandatory copyleft (`GPL`, `AGPL`, `SSPL`, or `LGPL`-only) dependencies are linked.
- Multi-licensed transitive crates that offer permissive options are used under their `MIT` or `Apache-2.0` license choices:
  - `r-efi` (`5.3.0`, `7.2.0`): `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (used under `MIT` / `Apache-2.0`)
  - `ryu` (`1.0.23`): `Apache-2.0 OR BSL-1.0` (used under `Apache-2.0`)
  - `wasite` (`0.1.0`): `Apache-2.0 OR BSL-1.0 OR MIT` (used under `MIT` / `Apache-2.0`)
  - `whoami` (`1.6.1`): `Apache-2.0 OR BSL-1.0 OR MIT` (used under `MIT` / `Apache-2.0`)

## Sprite Runtime (`sprites/`)

The Python scripts inside `sprites/` rely strictly on the Python 3 standard library (`ast`, `csv`, `decimal`, `hashlib`, `json`, `re`, etc.) and declare zero third-party package dependencies.

## Trademarks & Non-Affiliation

DropSprite is an independent open-source project and is not affiliated with, sponsored by, or endorsed by Fly.io, Box, Inc., OpenRouter, or Webflow/GSAP. All third-party product names, service names, and trademarks remain the property of their respective owners.
