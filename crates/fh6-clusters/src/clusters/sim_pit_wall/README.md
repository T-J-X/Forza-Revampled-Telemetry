# Sim Pit Wall

Catalog row 65 · `ClusterTheme::SimPitWall` (config value `"SimPitWall"`) · Motorsport category · target `concept` · Race Dash family · cockpit.

Status: **in work** (branch `claude/dash-sim-pit-wall`, PR #148): the approved board is in code (r5c: r5b with Lead · Design's answers of 2026-12-22), its Blender plate is not rendered yet. What is left is in [TASK.md](TASK.md). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

Two pen recorders on one machine. The rev recorder learns the engine's power curve and shows where the revs stand under it; the g-g recorder dots down the G the car has held. The gear and the speed stand between them, and a channel report beside them reads each channel now and at its best.

| Module | Holds |
|---|---|
| `session.rs` | everything that is learned or moves, advanced once a frame; it never draws |
| `revs.rs`, `curve.rs`, `gg.rs`, `channels.rs`, `motion.rs` | its parts: the rev stages, the power curve and the landing after an upshift, the g-g recorder, the report's figures, the two pens |
| `rev_view.rs`, `gg_view.rs`, `report_view.rs`, `hero_view.rs` | the drawing |
| `geom.rs`, `ink.rs`, `hardware.rs` | the places, the colours and type, the Blender parts and their shadows |

A dash that draws what it has learned is empty on its first frame, so its review pictures start after a practice lap (`stint.rs`, through `Cluster::history`). The overlay never drives it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/sim_pit_wall/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/sim_pit_wall/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/sim_pit_wall.rs` (the machined plate, its moving parts and the granite).
- `tests/golden/images/SimPitWall_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Board
Penpot page `07 · SimPitWall` (`716abfcb-648b-80e7-8009-10e854822edd`), board r5c. Its sources and renders are in `D:\FH6\dashes\sim_pit_wall\boards\src\r5c\`.

| Frame | Full, 1440 x 590 | Compact, 1200 x 540 |
|---|---|---|
| cruise | `58da99c2-7ff2-80ef-8009-226b9c2ba824` | `58da99c2-7ff2-80ef-8009-226c74e75b8f` |
| build-up | `58da99c2-7ff2-80ef-8009-226bb154cb19` | `58da99c2-7ff2-80ef-8009-226c8d5b60bd` |
| shift, steady | `58da99c2-7ff2-80ef-8009-226bcd739a8b` | `58da99c2-7ff2-80ef-8009-226c7550ec83` |
| limiter, strobe on | `58da99c2-7ff2-80ef-8009-226be39d0ffa` | `58da99c2-7ff2-80ef-8009-226c8d989b9e` |
| limiter, strobe off | `58da99c2-7ff2-80ef-8009-226bff313d64` | `58da99c2-7ff2-80ef-8009-226ce110d731` |
| drift and braking | `58da99c2-7ff2-80ef-8009-226c1e2ab1f3` | none |
| 1,480 hp fit | `58da99c2-7ff2-80ef-8009-226c419ec24b` | `58da99c2-7ff2-80ef-8009-226d3b02cc6f` |
| landing after an upshift | `2b084a70-b62f-8093-8009-227489670432` | `2b084a70-b62f-8093-8009-2274ad00d2ec` |
| new car, first pull | `af2007a6-b497-803c-8009-233113d51704` | none |

## Commands
```
cargo run --release -p preview-export -- --cluster SimPitWall
cargo test -p fh6-clusters sim_pit_wall
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters sim_pit_wall
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster SimPitWall --stats
```
`preview-export --cluster` writes `mockups/SimPitWall/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-motorsport, 2026-12-08)
Penpot page `07 · SimPitWall` `716abfcb-648b-80e7-8009-10e854822edd`, round 1: 04 drift braking (cockpit) `716abfcb-648b-80e7-8009-10e854aa5bfe`, drawn to `RESEARCH.md` §11.6 (three columns: g-g square, gear and speed stack, LIVE / MAX table; LED row and learned power-curve rev bar across the top). Exports: `D:\FH6\dashes\sim_pit_wall\boards\`. Sent to orch-reviewers (`board`). Still to draw: the other three states.
