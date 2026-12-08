# Pagani Horologerie

Catalog row 8 · `ClusterTheme::PaganiHorologerie` (config value `"PaganiHorologerie"`) · Hypercar category · target `recreation` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/pagani_horologerie/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/pagani_horologerie/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/pagani_horologerie.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/PaganiHorologerie_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster PaganiHorologerie
cargo test -p fh6-clusters pagani_horologerie
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters pagani_horologerie
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster PaganiHorologerie --stats
```
`preview-export --cluster` writes `mockups/PaganiHorologerie/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-hypercar, 2026-12-01)
Page `07 · PaganiHorologerie` (`aafb1b1d-d2ca-802d-8009-07f01e2754ec`) in the master file. Board v1 recreates the Pagani Utopia binnacle from the reference photos (step 1 is in `RESEARCH.md`, "Step 1 completed ahead").

| Board | ID |
|---|---|
| Render, cockpit, 01 idle | `aafb1b1d-d2ca-802d-8009-07f020c63988` |
| Render, cockpit, 02 mid cruise | `aafb1b1d-d2ca-802d-8009-07f02251e39c` |
| Render, cockpit, 03 redline strobe | `aafb1b1d-d2ca-802d-8009-07f023b6ef98` |
| Render, cockpit, 04 drift braking | `aafb1b1d-d2ca-802d-8009-07f0252cbf3c` |
| Notes (layout, mapping, departures, motion) | `aafb1b1d-d2ca-802d-8009-07f0387ad753` |

The board's vector source (`gen.mjs`), its 4K renders and 1:1 envelope crops are in `D:\FH6\dashes\pagani_horologerie\boards\v1\`.

Board v2 (2026-12-08, after a pre-review of v1): `0b0f2908-51fb-80d7-8009-10e7a78ff7b3` (01 idle), `…10e7b378def0` (02 mid cruise), `…10e7b4d07ce1` (03 redline strobe), `…10e7b6357b93` (04 drift braking), notes `…10e7b6584c7d`; renders and source in `D:\FH6\dashes\pagani_horologerie\boards\v2\`.
