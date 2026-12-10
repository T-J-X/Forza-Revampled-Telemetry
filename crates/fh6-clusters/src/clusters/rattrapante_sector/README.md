# Rattrapante Sector

Catalog row 36 · `ClusterTheme::RattrapanteSector` (config value `"RattrapanteSector"`) · Hypercar category · target `concept` · Classic Analog family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/rattrapante_sector/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/rattrapante_sector/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/rattrapante_sector.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/RattrapanteSector_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster RattrapanteSector
cargo test -p fh6-clusters rattrapante_sector
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters rattrapante_sector
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster RattrapanteSector --stats
```
`preview-export --cluster` writes `mockups/RattrapanteSector/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Board v2 (orch-hypercar, 2026-12-09)
Board v2 replaces v1: five states in cockpit and hood (the fifth is the gLat drift), a separate filmstrip of the split-seconds moment, the 110 deg fan with a flat sapphire window, hood R 844 with pivot 644, rail R 873 / 839, a 56x56 logo zone, a mechanism band (wheel segment, clamp jaws, column wheel, dark ruby). Departures from the brief and the pre-check (lens physics, hood R, ruby, primary-colour lume, amber coach at 7500 rpm) are in `RESEARCH.md`, "Board v2 and its departures". Source `gen2.mjs`, renders, crops and checks: `D:\FH6\dashes\rattrapante_sector\boards\v2\`. The Penpot page below is still board v1.

## Penpot board (v1, drawn ahead by orch-hypercar, 2026-12-01)
Page `07 · RattrapanteSector` (`aafb1b1d-d2ca-802d-8009-07f44fed709f`) in the master file. Board v1 follows the step-1 design input (`RESEARCH.md`, "Step 1 completed ahead"): the 110° fan, coaxial main and split hands, and the clamp-and-column-wheel band.

| Board | Cockpit | Hood |
|---|---|---|
| 01 idle | `aafb1b1d-d2ca-802d-8009-07f451d10bf9` | `aafb1b1d-d2ca-802d-8009-07f466c865bc` |
| 02 mid cruise | `aafb1b1d-d2ca-802d-8009-07f4538124d5` | `aafb1b1d-d2ca-802d-8009-07f467f8462e` |
| 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f455108968` | `aafb1b1d-d2ca-802d-8009-07f4695d0990` |
| 04 catch-up after an upshift (drift-braking slot) | `aafb1b1d-d2ca-802d-8009-07f456a27bdc` | `aafb1b1d-d2ca-802d-8009-07f46a758322` |
| Notes | `aafb1b1d-d2ca-802d-8009-07f46a8ad2ec` | |

The board's vector source (`gen.mjs`), its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\rattrapante_sector\boards\v1\`.
