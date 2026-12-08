# Sim Input Trace

Catalog row 59 · `ClusterTheme::SimInputTrace` (config value `"SimInputTrace"`) · Motorsport category · target `concept` · Race Dash family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/sim_input_trace/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/sim_input_trace/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/sim_input_trace.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/SimInputTrace_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster SimInputTrace
cargo test -p fh6-clusters sim_input_trace
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters sim_input_trace
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster SimInputTrace --stats
```
`preview-export --cluster` writes `mockups/SimInputTrace/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-motorsport, 2026-12-08)
Penpot page `07 · SimInputTrace` `d7533802-800c-8041-8009-10e25c22e32a`, round 1: 04 drift braking (cockpit) `d7533802-800c-8041-8009-10e25c56ef62`, drawn to `RESEARCH.md` §11.6. Exports: `D:\FH6\dashes\sim_input_trace\boards\`. Sent to orch-reviewers (`board`). Still to draw: the other three states and the hood layout. Penpot note: never call `penpotUtils.findShapeById` in the master file; use `penpot.currentPage.getShapeById`.
