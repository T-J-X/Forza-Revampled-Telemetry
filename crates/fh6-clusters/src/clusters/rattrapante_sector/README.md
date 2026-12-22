# Rattrapante Sector

Catalog row 36 · `ClusterTheme::RattrapanteSector` (config value `"RattrapanteSector"`) · Hypercar category · target `concept` · Classic Analog family · cockpit+hood.

Status: **in work**, not merged. `main` draws the shared under-construction frame from `common::scaffold`; the dash is on `claude/dash-rattrapante_sector` (draft pull request 143). Where it stands is in [TASK.md](TASK.md). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Boards
| Board | Where | State |
|---|---|---|
| v4.1 | `D:\FH6\dashes\rattrapante_sector\boards\v4.1\` (its `README.md` has every size) and the Penpot page `07 · RattrapanteSector` (`aafb1b1d-d2ca-802d-8009-07f44fed709f`): cockpit states at y 14800, hood states at y 17400, sheets at y 20000 | with Lead · Design for R0 since 2026-12-22, 15:59 UTC |
| v3 | `D:\FH6\dashes\rattrapante_sector\boards\v3\` | R0 PASS, 2026-12-16 |

## Files this dash owns
- `crates/fh6-clusters/src/clusters/rattrapante_sector/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/rattrapante_sector/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/rattrapante_sector.rs` with its folder `rattrapante_sector/` (`shape.rs`, `parts.rs`, `metals.rs`, `ply.rs`).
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
