# Fibre-Optic Corona

Catalog row 33 · `ClusterTheme::FibreOpticCorona` (config value `"FibreOpticCorona"`) · Liquid Glass category · target `concept` · Liquid Glass family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/fibre_optic_corona/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/fibre_optic_corona/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/fibre_optic_corona.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/FibreOpticCorona_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster FibreOpticCorona
cargo test -p fh6-clusters fibre_optic_corona
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters fibre_optic_corona
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster FibreOpticCorona --stats
```
`preview-export --cluster` writes `mockups/FibreOpticCorona/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (Penpot, drawn ahead by orch-liquid-glass, 2026-12-01)
Master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · FibreOpticCorona` (`aa81ad5d-008b-80e5-8009-07fafc6bfa64`). Drawn from section 0 of [RESEARCH.md](RESEARCH.md) before this dash's thread starts, refined in rounds with the `fh6-visual-review` checklist and sent to the reviewers' orchestrator; the build thread takes it over at its board step.

| Board | ID |
|---|---|
| v1 · Cockpit · 01 Idle | `aa81ad5d-008b-80e5-8009-07fafce6929c` |
| v1 · Cockpit · 02 Mid cruise | `aa81ad5d-008b-80e5-8009-07fafd0d59c7` |
| v1 · Cockpit · 03 Redline strobe | `aa81ad5d-008b-80e5-8009-07fafd2795b4` |
| v1 · Cockpit · 04 Drift braking | `aa81ad5d-008b-80e5-8009-07fafd3c4542` |
| v1 · Notes · zones, optics, motion | `aa81ad5d-008b-80e5-8009-07fc3fd0d097` |

Board exports (4K frames and 1:1 envelope crops, round v1r2) are on the external drive under `D:\FH6\dashes\fibre_optic_corona\boards\`.
