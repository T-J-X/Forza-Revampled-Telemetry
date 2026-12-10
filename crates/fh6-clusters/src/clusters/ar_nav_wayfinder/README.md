# AR Nav Wayfinder

Catalog row 17 · `ClusterTheme::ArNavWayfinder` (config value `"ArNavWayfinder"`) · Apple Vision category · target `concept` · ADAS & HUD family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/ar_nav_wayfinder/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/ar_nav_wayfinder/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/ar_nav_wayfinder.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/ArNavWayfinder_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster ArNavWayfinder
cargo test -p fh6-clusters ar_nav_wayfinder
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters ar_nav_wayfinder
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster ArNavWayfinder --stats
```
`preview-export --cluster` writes `mockups/ArNavWayfinder/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-01)
Master file page `07 · ArNavWayfinder` (`30cd9ce6-ec0a-8053-8009-07e9f7fcae36`), round 1, cockpit envelope at 1:1: `R1_A_cruise_charted` `30cd9ce6-ec0a-8053-8009-07e9f8c4c142`, `R1_B_brake_gate` `30cd9ce6-ec0a-8053-8009-07e9f97ad325`, `R1_C_shift_point` `30cd9ce6-ec0a-8053-8009-07e9f9e53432`, `R1_D_uncharted_parallax` `30cd9ce6-ec0a-8053-8009-07e9faadfde3`. Hood board to come. PNGs: `D:\FH6\dashes\ar_nav_wayfinder\boards\R1\`. Reviews: `D:\FH6\orchestrators\reviewers\out\ArNavWayfinder\`.
Hood, round 1 (2026-12-08; image boards, sources in `D:\FH6\dashes\ar_nav_wayfinder\boards\R1_hood\`): `R1H_A_cruise_charted` `1125b44b-6616-80da-8009-10e26b20af78`, `R1H_B_brake_gate` `1125b44b-6616-80da-8009-10e26c536570`, `R1H_C_shift_point` `1125b44b-6616-80da-8009-10e26d1e0742`, `R1H_D_over_bright_scene` `1125b44b-6616-80da-8009-10e26db882c2`.
