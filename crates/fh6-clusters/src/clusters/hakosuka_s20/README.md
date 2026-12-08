# Hakosuka S20

Catalog row 64 · `ClusterTheme::HakosukaS20` (config value `"HakosukaS20"`) · Retro category · target `inspired` · Classic Analog family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/hakosuka_s20/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/hakosuka_s20/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/hakosuka_s20.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/HakosukaS20_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster HakosukaS20
cargo test -p fh6-clusters hakosuka_s20
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters hakosuka_s20
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster HakosukaS20 --stats
```
`preview-export --cluster` writes `mockups/HakosukaS20/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-retro, 2026-12-01)
Penpot master file, page `07 · HakosukaS20` (`30cd9ce6-ec0a-8053-8009-07f2fc179f84`), round 1: `01_idle` `30cd9ce6-ec0a-8053-8009-07f379fc391b`, `02_mid_cruise` `30cd9ce6-ec0a-8053-8009-07f37a07e403`, `03_redline_strobe` `30cd9ce6-ec0a-8053-8009-07f37a151dd2`, `04_drift_braking` `30cd9ce6-ec0a-8053-8009-07f37a215b5f`, and option (b), needle only with odometer drums, `30cd9ce6-ec0a-8053-8009-07f37a2db55f`. The 4K exports, SVG sources and the real-vs-board sheet are in `D:\FH6\dashes\hakosuka_s20\boards\r1\`; the layout follows `RESEARCH.md` §11.6. Reviews come back in `D:\FH6\orchestrators\reviewers\out\HakosukaS20\`.
Round 2 (2026-12-08, from orch-retro's own R1 findings against ref_18 and ref_20), page y 4700 and below: `01_idle` `0b0f2908-51fb-80d7-8009-10e45c8fe8dd`, `02_mid_cruise` `0b0f2908-51fb-80d7-8009-10e45ca3c7ef`, `03_redline_strobe` `0b0f2908-51fb-80d7-8009-10e45cb805bf`, `04_drift_braking` `0b0f2908-51fb-80d7-8009-10e45ccb60fc`, option (b) `0b0f2908-51fb-80d7-8009-10e45cdd8e35`; exports in `D:\FH6\dashes\hakosuka_s20\boards\r2\`.
