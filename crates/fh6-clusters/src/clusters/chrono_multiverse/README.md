# Chrono Multiverse

Catalog row 29 · `ClusterTheme::ChronoMultiverse` (config value `"ChronoMultiverse"`) · Psychedelic category · target `concept` · Fluid / Generative family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/chrono_multiverse/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/chrono_multiverse/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/chrono_multiverse.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ChronoMultiverse_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ChronoMultiverse
cargo test -p fh6-clusters chrono_multiverse
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters chrono_multiverse
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ChronoMultiverse --stats
```
`preview-export --cluster` writes `mockups/ChronoMultiverse/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot boards drawn ahead (orch-psychedelic)
Page `07 · ChronoMultiverse` (id ea1f2d55-c4b9-8054-8009-07e1c4b84bb4), board "02 · mid cruise (cockpit)" id 76c02443-993d-80cc-8009-080962a41c90, round 3 (2026-12-01); exports and orch-reviewers findings in `D:\FH6\dashes\chrono_multiverse\boards\`. The build thread starts from these boards and their findings.
