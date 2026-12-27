# Geodesic Well

Catalog row 40 · `ClusterTheme::GeodesicWell` (config value `"GeodesicWell"`) · Apple Vision category · target `concept` · ADAS & HUD family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/geodesic_well/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/geodesic_well/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/geodesic_well.rs` with `geodesic_well/scene.rs` (its Blender scene).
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

### Board R2 (drawn by the build chat, 2026-12-16; R0 PASS at Lead · Design 09:12; R2.1 tear masked)
Same page, below R1 (header `792fd2e9-17af-80de-8009-1ad5e908a2ce`), 1:1 image boards of the view envelopes. PNGs and SVG sources: `D:\FH6\dashes\geodesic_well\boards\R2_round2\` (`penpot\` holds the envelope crops imported here). Cockpit: `R2_A_rest_cruise` `792fd2e9-17af-80de-8009-1ad4fea6c6e3`, `R2_B_buildup` `792fd2e9-17af-80de-8009-1ad506b259d2`, `R2_C_shift_steady` `792fd2e9-17af-80de-8009-1ad515d6aa26`, `R2_D1_limiter_on` `792fd2e9-17af-80de-8009-1ad53d9b603f`, `R2_D2_limiter_off` `792fd2e9-17af-80de-8009-1ad5464a29d9`, `R2_E_braking` `792fd2e9-17af-80de-8009-1ad5533b18d5`, `R2.1_F_grip_tear` `792fd2e9-17af-80de-8009-1ad55bc5f6ef`, `R2_G1_parallax_rest` `792fd2e9-17af-80de-8009-1ad561ba1934`, `R2_G2_parallax_1g` `792fd2e9-17af-80de-8009-1ad56ab56e40`. Hood: `R2_A_rest_cruise` `792fd2e9-17af-80de-8009-1ad57ab6a71a`, `R2_A_rest_cruise_daylight` `792fd2e9-17af-80de-8009-1ad583459997`, `R2_B_buildup` `792fd2e9-17af-80de-8009-1ad589817ab4`, `R2_C_shift_steady` `792fd2e9-17af-80de-8009-1ad592ed357a`, `R2_D1_limiter_on` `792fd2e9-17af-80de-8009-1ad59f6ed743`, `R2_D2_limiter_off` `792fd2e9-17af-80de-8009-1ad5a71baaf6`, `R2_E_braking` `792fd2e9-17af-80de-8009-1ad5b635f293`, `R2.1_F_grip_tear` `792fd2e9-17af-80de-8009-1ad5bfc4a266`, `R2_G1_parallax_rest` `792fd2e9-17af-80de-8009-1ad5c721119e`, `R2_G2_parallax_1g` `792fd2e9-17af-80de-8009-1ad5d70fd903`. Review: `D:\FH6\dashes\geodesic_well\boards\R2_round2_review_orch-reviewers\FINDINGS.md`.

### Boards R2.2 to R2.6 (2026-12-22)
Images and SVG sources on D: in `D:\FH6\dashes\geodesic_well\boards\R2_round2\` (`R2.2` passed at Lead · Design, `R2.6` passed on 2026-12-22 and is in force, with a `NOTE.md` and the program that draws it in `sources\`). Not in Penpot yet: they wait for a free seat.
