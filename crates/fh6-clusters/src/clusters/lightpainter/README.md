# Lightpainter

Catalog row 41 · `ClusterTheme::Lightpainter` (config value `"Lightpainter"`) · Apple Vision category · target `concept` · ADAS & HUD family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/lightpainter/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/lightpainter/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/lightpainter.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/Lightpainter_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster Lightpainter
cargo test -p fh6-clusters lightpainter
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters lightpainter
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster Lightpainter --stats
```
`preview-export --cluster` writes `mockups/Lightpainter/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-01)
Master file page `07 · Lightpainter` (`30cd9ce6-ec0a-8053-8009-07eb7a4a8fc9`), round 1, cockpit envelope at 1:1: `R1_A_cruise` `30cd9ce6-ec0a-8053-8009-07eb7b3e60a7`, `R1_B_pull` `30cd9ce6-ec0a-8053-8009-07eb8681d329`, `R1_C_shift_point` `30cd9ce6-ec0a-8053-8009-07eb910912fb`, `R1_D_camera_move` `30cd9ce6-ec0a-8053-8009-07eb9bc4f031`. Hood board to come. PNGs: `D:\FH6\dashes\lightpainter\boards\R1\`. Reviews: `D:\FH6\orchestrators\reviewers\out\Lightpainter\`.
Hood, round 1 (2026-12-08; image boards, sources in `D:\FH6\dashes\lightpainter\boards\R1_hood\`): `R1H_A_cruise` `1125b44b-6616-80da-8009-10e353c3e7d3`, `R1H_B_pull` `1125b44b-6616-80da-8009-10e354fa8d05`, `R1H_C_shift_point` `1125b44b-6616-80da-8009-10e3560bf18e`, `R1H_D_camera_move` `1125b44b-6616-80da-8009-10e356dd672c`. The hood camera is flatter (pitch 0.16 rad) so the 2 km path fills the wide band.
