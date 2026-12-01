# Windshield HUD

Catalog row 16 · `ClusterTheme::WindshieldHud` (config value `"WindshieldHud"`) · Apple Vision category · target `concept` · ADAS & HUD family · raised HUD.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/windshield_hud/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/windshield_hud/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/windshield_hud.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/WindshieldHud_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster WindshieldHud
cargo test -p fh6-clusters windshield_hud
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters windshield_hud
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster WindshieldHud --stats
```
`preview-export --cluster` writes `mockups/WindshieldHud/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-01)
Master file page `07 · WindshieldHud` (`30cd9ce6-ec0a-8053-8009-07e7e05e65c2`), round 1, raised HUD (4K x 1200..2640, y 1240..1840 at 1:1): `R1_A_cruise_bend` `30cd9ce6-ec0a-8053-8009-07e7e16f52eb`, `R1_B_brake_zone` `30cd9ce6-ec0a-8053-8009-07e7e220ba42`, `R1_C_shift_point` `30cd9ce6-ec0a-8053-8009-07e7e3881559`, `R1_D_drift_parallax` `30cd9ce6-ec0a-8053-8009-07e7e426a655`, `R1_E_over_sky` `30cd9ce6-ec0a-8053-8009-07e7e4a34b5b`. PNGs: `D:\FH6\dashes\windshield_hud\boards\R1\`. Reviews: `D:\FH6\orchestrators\reviewers\out\WindshieldHud\`.
