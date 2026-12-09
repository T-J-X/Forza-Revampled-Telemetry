# T.50 Floodlit

Catalog row 63 · `ClusterTheme::T50Floodlit` (config value `"T50Floodlit"`) · Hypercar category · target `inspired` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/t50_floodlit/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/t50_floodlit/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/t50_floodlit.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/T50Floodlit_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster T50Floodlit
cargo test -p fh6-clusters t50_floodlit
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters t50_floodlit
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster T50Floodlit --stats
```
`preview-export --cluster` writes `mockups/T50Floodlit/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-hypercar, 2026-12-01)
Page `07 · T50Floodlit` (`aafb1b1d-d2ca-802d-8009-07f1f044fdf7`) in the master file. Board v1: one floodlit tube rev counter between two low panes, after the T.50's real dial (step 1 is in `RESEARCH.md`, "Step 1 completed ahead").

| Board | ID |
|---|---|
| Render, cockpit, 01 idle | `aafb1b1d-d2ca-802d-8009-07f1f1ee6144` |
| Render, cockpit, 02 mid cruise | `aafb1b1d-d2ca-802d-8009-07f1f318c6b8` |
| Render, cockpit, 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f1f4847281` |
| Render, cockpit, 04 drift braking | `aafb1b1d-d2ca-802d-8009-07f1f6450d21` |
| Notes (layout, light and shadow, departures) | `aafb1b1d-d2ca-802d-8009-07f1f659cd98` |

The board's vector source (`gen.mjs`), its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\t50_floodlit\boards\v1\`.

Board v2 (2026-12-08, after a pre-review of v1): `0b0f2908-51fb-80d7-8009-10e7c42e5df3` (01 idle), `…10e7c56fc385` (02 mid cruise), `…10e7c6b9174d` (03 redline strobe), `…10e7c7f1e4a1` (04 drift braking), notes `…10e7c80c6a92`; renders and source in `D:\FH6\dashes\t50_floodlit\boards\v2\`.

Board v3 (2026-12-09, after orch-reviewers held v2 for plates): renders, guides and checks in `D:FH6dashes	50_floodlitoards3` (Penpot page when a writer is free).
