# Geodesic Well

Catalog row 40 · `ClusterTheme::GeodesicWell` (config value `"GeodesicWell"`) · Apple Vision category · target `concept` · ADAS & HUD family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/geodesic_well/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/geodesic_well/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/geodesic_well.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/GeodesicWell_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster GeodesicWell
cargo test -p fh6-clusters geodesic_well
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters geodesic_well
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster GeodesicWell --stats
```
`preview-export --cluster` writes `mockups/GeodesicWell/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-01)
Master file page `07 · GeodesicWell` (`30cd9ce6-ec0a-8053-8009-07ed30a80adc`), round 1, cockpit envelope at 1:1 (image boards; the lattice is too many vectors for SVG import, source SVGs on D:): `R1_A_cruise` `30cd9ce6-ec0a-8053-8009-07ed52726f76`, `R1_B_braking` `30cd9ce6-ec0a-8053-8009-07ed531f1b36`, `R1_C_shift_point` `30cd9ce6-ec0a-8053-8009-07ed53af6a13`, `R1_D_grip_loss` `30cd9ce6-ec0a-8053-8009-07ed541e9358`. Hood board to come. PNGs: `D:\FH6\dashes\geodesic_well\boards\R1\`. Reviews: `D:\FH6\orchestrators\reviewers\out\GeodesicWell\`.
Hood, round 1 (2026-12-08; image boards, sources in `D:\FH6\dashes\geodesic_well\boards\R1_hood\`): `R1H_A_cruise` `1125b44b-6616-80da-8009-10e3449a7a2f`, `R1H_B_braking` `1125b44b-6616-80da-8009-10e345208dd9`, `R1H_C_shift_point` `1125b44b-6616-80da-8009-10e345c980b0`, `R1H_D_grip_loss_bright` `1125b44b-6616-80da-8009-10e346600a1e`.
