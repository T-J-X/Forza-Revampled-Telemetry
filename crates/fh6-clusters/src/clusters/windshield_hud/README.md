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

Hood boards, round 1 (2026-12-09, orch-apple-vision): hood envelope 1760x400 at 4K (1040,1540), anchor (1920,1760). The crown runs across the top, the ribbon down the middle to the ego chevron, and the gear and speed sit either side of it. Same page, at x 3100: `R1H_A_cruise_bend` `523010b1-c6df-8019-8009-1144d62f7388`, `R1H_B_brake_zone` `523010b1-c6df-8019-8009-1144d6bcbd08`, `R1H_C_shift_point` `523010b1-c6df-8019-8009-1144d71469a4`, `R1H_D_drift_parallax` `523010b1-c6df-8019-8009-1144d7732a09`, `R1H_E_over_sky` `523010b1-c6df-8019-8009-1144d7e702ac`. PNGs: `D:\FH6\dashes\windshield_hud\boards\R1_hood\`.

Round 2 (2026-12-09), same page, from y 2600. Cockpit envelope: the standard one raised 240 px (AGENTS.md 3B; final per BRIEFING Update 11, 2026-12-09); the hood keeps the hood rules. What changed: `D:\FH6\dashes\windshield_hud\boards\R2\CHANGES.md`.
- Cockpit: R2_A `75ca64ea-6610-80dd-8009-114c10226762`, R2_B `…114c1091168d`, R2_C `…114c1103c1fa`, R2_D `…114c11748944`, R2_E `…114c1220a67c`.
- Hood: R2H_A `…114c128f1594`, R2H_B `…114c13041a87`, R2H_C `…114c137c3c30`, R2H_D `…114c14051d9a`, R2H_E `…114c148efe4b`.

Round 3 (2026-12-09), same page, from y 4800. It answers the R2 re-check; see `D:\FH6\dashes\windshield_hud\boards\R3\CHANGES.md`.
- Cockpit: R3_A `75ca64ea-6610-80dd-8009-1174218f1dc2`, R3_B `…1174221c7131`, R3_C `…1174227c6a37`, R3_D `…117422db6d92`, R3_E `…1174235360e5`.
- Hood: R3H_A `…117423a6ed23`, R3H_B `…117423f93368`, R3H_C `…117424d10bf2`, R3H_D `…1174252be841`, R3H_E `…1174258d6996`.
