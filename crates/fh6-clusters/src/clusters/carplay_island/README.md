# CarPlay Island

Catalog row 53 · `ClusterTheme::CarplayIsland` (config value `"CarplayIsland"`) · Apple Vision category · target `inspired` · Liquid Glass family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/carplay_island/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/carplay_island/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/carplay_island.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/CarplayIsland_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster CarplayIsland
cargo test -p fh6-clusters carplay_island
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters carplay_island
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster CarplayIsland --stats
```
`preview-export --cluster` writes `mockups/CarplayIsland/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-apple-vision, 2026-12-01)
Master file page `07 · CarplayIsland` (`30cd9ce6-ec0a-8053-8009-07e1ce192195`). Round 2, the real CarPlay Ultra twin-dial layout (gear in the tach centre, one clear card between the dials) plus the island: `R2_A_idle` `30cd9ce6-ec0a-8053-8009-07e49244aef4`, `R2_B_cruise` `30cd9ce6-ec0a-8053-8009-07e49426fb1f`, `R2_C_shift_window` `30cd9ce6-ec0a-8053-8009-07e4952db4e4`, `R2_D_limiter_lateral` `30cd9ce6-ec0a-8053-8009-07e4960f84bf`. Round 1 (the brief's gear-in-pane layout) stays on the page as "[R1 option B, superseded]". Each board is the cockpit envelope 1440x560 at 1:1 of the 4K frame (x 1200..2640, y 1515..2075). PNGs and the real-vs-board sheet: `D:\FH6\dashes\carplay_island\boards\R2\`. Reviews: `D:\FH6\orchestrators\reviewers\out\CarplayIsland\`.
Round 3 (2026-12-01, image boards; source SVGs and the real-vs-board sheet in `D:\FH6\dashes\carplay_island\boards\R3\`): `R3_A_idle` `30cd9ce6-ec0a-8053-8009-07ef6ad0e5c3`, `R3_B_cruise_toast` `30cd9ce6-ec0a-8053-8009-07ef6b73e6e3`, `R3_C_shift_point` `30cd9ce6-ec0a-8053-8009-07ef6c14526d`, `R3_D_limiter_lateral` `30cd9ce6-ec0a-8053-8009-07ef6c99dbd7`. Round 2 stays on the page as "[R2, superseded by R3]".
Round 4 (2026-12-01, after orch-reviewers' R3 re-check; image boards, sources in `D:\FH6\dashes\carplay_island\boards\R4\`): `R4_A_idle` `76c02443-993d-80cc-8009-080dd7f00a75`, `R4_B_cruise_toast` `76c02443-993d-80cc-8009-080dd897a764`, `R4_C_shift_point` `76c02443-993d-80cc-8009-080dd982fe16`, `R4_D_limiter_lateral` `76c02443-993d-80cc-8009-080dda1ab9b5`. Earlier rounds stay on the page marked superseded.
Round 5 (2026-12-08; fixes 1-11 of orch-reviewers' R4 findings; sources in `D:/FH6/dashes/carplay_island/boards/R5/`): `R5_A_idle` `7d82493a-995e-805c-8009-10ee727676cd`, `R5_B_cruise_toast` `7d82493a-995e-805c-8009-10ee72ef8139`, `R5_C_shift_point` `7d82493a-995e-805c-8009-10ee73cf87af`, `R5_D_limiter_lateral` `7d82493a-995e-805c-8009-10ee7448a0e6`. The R4 boards are kept, renamed "[R4, superseded by R5]".
Round 6 (2026-12-08; the three R5 "still no" items; sources in `D:/FH6/dashes/carplay_island/boards/R6/`): `R6_A_idle` `c2a76036-9ed1-8048-8009-10f8c928e0e3`, `R6_B_cruise_toast` `c2a76036-9ed1-8048-8009-10f8c998ca79`, `R6_C_shift_point` `c2a76036-9ed1-8048-8009-10f8ca10d8eb`, `R6_D_limiter_lateral` `c2a76036-9ed1-8048-8009-10f8ca94766e`. The R5 boards are kept, renamed "[R5, superseded by R6]".
Round 7 (2026-12-09; REV-LIMITER-SPEC section 7: one colour per meaning (blue revs, violet shift and limiter, orange tyre heat only), the tach zone from the live shift_rpm, a build-up state; sources in `D:/FH6/dashes/carplay_island/boards/R7/`): `R7_A_idle` `beb24e17-e99c-806e-8009-123a0cf1fd52`, `R7_B_cruise_toast` `beb24e17-e99c-806e-8009-123a0d08283d`, `R7_C_build_up` `beb24e17-e99c-806e-8009-123a0d1f332e`, `R7_D_shift_point` `beb24e17-e99c-806e-8009-123a0d385bd0`, `R7_E_limiter_lateral` `beb24e17-e99c-806e-8009-123a0d4e7edd`. Awaiting R0 at Lead · Design.

Round 6.1 (2026-12-09): `R6_1_B_cruise_toast` `523010b1-c6df-8019-8009-11450ed23efa` replaces R6_B; boards A, C and D stay R6. The toast is in sentence case, "New top speed · 118 mph", Titillium Web 700, 32 px. **The board passed orch-reviewers on 2026-12-09**: R4 to R6.1 have no open "no" (`D:\FH6\dashes\carplay_island\boards\R6_1\review_orch-reviewers\FINDINGS.md`). Item 12, V19 and TV1-3/TV6 stay with the build render.
