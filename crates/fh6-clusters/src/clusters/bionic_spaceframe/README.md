# Bionic Spaceframe

Catalog row 39 · `ClusterTheme::BionicSpaceframe` (config value `"BionicSpaceframe"`) · Hypercar category · target `inspired` · Race Dash family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/bionic_spaceframe/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/bionic_spaceframe/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/bionic_spaceframe.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/BionicSpaceframe_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster BionicSpaceframe
cargo test -p fh6-clusters bionic_spaceframe
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters bionic_spaceframe
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster BionicSpaceframe --stats
```
`preview-export --cluster` writes `mockups/BionicSpaceframe/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-hypercar, 2026-12-01)
Page `07 · BionicSpaceframe` (`aafb1b1d-d2ca-802d-8009-07f572d0ae3d`) in the master file. Board v1 follows the step-1 design input (`RESEARCH.md`, "Step 1 completed ahead"): the open Michell-truss frame with every instrument in a node.

| Board | ID |
|---|---|
| Render, cockpit, 01 idle | `aafb1b1d-d2ca-802d-8009-07f57413f9f1` |
| Render, cockpit, 02 mid cruise (in a corner) | `aafb1b1d-d2ca-802d-8009-07f575209a1c` |
| Render, cockpit, 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f5762997f6` |
| Render, cockpit, 04 drift braking | `aafb1b1d-d2ca-802d-8009-07f57732867f` |
| Render, cockpit, 05 upshift glint (signature) | `aafb1b1d-d2ca-802d-8009-07f578385ce3` |
| Notes | `aafb1b1d-d2ca-802d-8009-07f5822fcd55` |

The board's vector source (`gen.mjs`), its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\bionic_spaceframe\boards\v1\`.
