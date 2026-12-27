# Revuelto Corsa

Catalog row 67 · `ClusterTheme::RevueltoCorsa` (config value `"RevueltoCorsa"`) · Supercar category · target `inspired` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/revuelto_corsa/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/revuelto_corsa/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/revuelto_corsa.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/RevueltoCorsa_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster RevueltoCorsa
cargo test -p fh6-clusters revuelto_corsa
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters revuelto_corsa
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster RevueltoCorsa --stats
```
`preview-export --cluster` writes `mockups/RevueltoCorsa/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot boards
Page "07 · RevueltoCorsa" (`7d82493a-995e-805c-8009-10edf2da8f98`) in the v2 design-system file. Board v3.1 (2026-12-16, after the R0 hold) is 22 image boards at 3840x2160, each filled with its 4K render from `D:\FH6\dashes\revuelto_corsa\boards\v3\frames\`. The boards are named `v3.1 · <Look> · <state>`, in four rows:

| Row | y | Boards |
|---|---|---|
| Corsa states | 2800 | 01 idle `59651fc1-7154-80a4-8009-1aea21666ed6`, 02 mid cruise `…1aea22e57994`, 03 redline strobe `…1aea243e3abd`, 04 drift braking `…1aea2590e6b9` |
| Corsa rev stages | 5200 | s0 rest `…1aea30efbb3b`, s1 `…1aea32c6695b`, s2 `…1aea343a16d0`, s3 `…1aea35715c50`, s4 shift `…1aea3fccdbe1`, s5 limiter on `…1aea40feee36`, s6 limiter off `…1aea4255572a` |
| Strada states | 7600 | 01 `…1aea439dc681`, 02 `…1aea4cfce15a`, 03 `…1aea4ef50882`, 04 `…1aea502af247` |
| Strada rev stages | 10000 | s0 `…1aea5177a081`, s1 `…1aea5dca0743`, s2 `…1aea5ef310e7`, s3 `…1aea601d3bb6`, s4 shift `…1aea616ab865`, s5 `…1aea6a9c5609`, s6 `…1aea6bba63b3` |

Every id begins `59651fc1-7154-80a4-8009-`. The v1 boards (y 0) stay on the page as history. The checks are in `boards\v3\check\CHECK_v3.md`.
