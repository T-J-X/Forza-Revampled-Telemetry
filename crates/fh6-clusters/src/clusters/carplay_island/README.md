# CarPlay Island

Catalog row 53 · `ClusterTheme::CarplayIsland` (config value `"CarplayIsland"`) · Apple Vision category · target `inspired` · Liquid Glass family · cockpit.

Status: **in build** on `claude/dash-carplay_island` (PR #144). Board R8.3 is in force (R0 pass and the film yes, Lead · Design, 2026-12-23) and the code follows it; its rendered plates are in the 3070's line. The current step is in [TASK.md](TASK.md), the build order in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order).

## What it shows

Two round dials in turned aluminium seats, with a wide band of light in each scale that rises out of the dark foot and ends in a clean cut at the value (speed left, revs right with the gear and the driven wheels in its middle); a clear pane between them with the car from above, its tyre temperatures and the G; and the island over them, a glass capsule that opens with one bar of light towards the shift point. Fuel shows as an arc under the speed when the game sends a fuel level, and the trip distance when it does not. In an instrument opening that is too small for all this the compact layout goes in: two dials without numerals, larger figures, and the car without its pane.

## Files this dash owns

| File | What it holds |
|---|---|
| `mod.rs` | the `Cluster` impl, `make`, the figures and the glass |
| `geom.rs` | every size and place, for the full layout (1440 × 560 px) and the compact one (1200 × 540 px), and the two scales; `Layout::compact` picks the one that is drawn |
| `light.rs` | every colour and light level, read off the board |
| `motion.rs` | everything that moves, as plain numbers |
| `hardware.rs` | the rendered metal, glass and car, and their drawn stand-ins |
| `tiles.rs` | how the ring-shaped pictures are cut into pieces that hug the ring, so that the graphics card computes no empty corners |
| `draw.rs` | the drawing, back to front |

Also its documents here; `assets/clusters/carplay_island/` with its `ASSETS.md`; `tools/asset-forge/src/recipes/carplay_island.rs` with `carplay_island/scene.rs`, `dial.rs`, `glass.rs` and `car.rs`; `tests/golden/images/CarplayIsland_*.png`; and its row in `docs/TELEMETRY_USAGE_MATRIX.md`. Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster CarplayIsland
cargo test -p fh6-clusters carplay_island
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters carplay_island
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster CarplayIsland --stats
```
`preview-export --cluster` writes `mockups/CarplayIsland/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot boards

Page `07 · CarplayIsland` (`30cd9ce6-ec0a-8053-8009-07e1ce192195`) of the master file. Each cockpit board is the envelope at 1:1 of the 4K frame (x 1200..2640, y 1515..2075); a compact board is the 1200 × 540 box. Sources and PNGs: `D:\FH6\dashes\carplay_island\boards\<round>\`.

**Current: R8.3** (R0 pass, Lead · Design, 2026-12-23; `boards\R8_3\review_lead-design\FINDINGS.md`): the layout of R8.2 with the look of TJX's film render. Wells, crystals, pane and bar come out of one Blender scene, the gear has a sign of its own on the limiter, and the car brand's colour is only in the rings and, from the build-up on, in the bar.

| State | Cockpit | Compact |
|---|---|---|
| A idle | `0e17e9eb-2093-801b-8009-23602844931b` | |
| B cruise | `0e17e9eb-2093-801b-8009-2360289f4ba2` | `0e17e9eb-2093-801b-8009-23602b2d1a2a` |
| C build-up | `0e17e9eb-2093-801b-8009-23602900c5cc` | `0e17e9eb-2093-801b-8009-23602b865f04` |
| C last frame before the shift | `a2d39610-19b4-80fc-8009-23664a0dfca5` | `a2d39610-19b4-80fc-8009-23664c116f1e` |
| D shift point | `0e17e9eb-2093-801b-8009-2360296277c4` | `0e17e9eb-2093-801b-8009-23602beb5398` |
| E limiter, lit | `0e17e9eb-2093-801b-8009-236029b7c945` | `0e17e9eb-2093-801b-8009-23602c4b08fd` |
| E limiter, dark | `0e17e9eb-2093-801b-8009-23602a15a7fd` | `0e17e9eb-2093-801b-8009-23602ca9373a` |
| F braking | `0e17e9eb-2093-801b-8009-23602a727c02` | `0e17e9eb-2093-801b-8009-23602d0320de` |
| G gear 10 | `0e17e9eb-2093-801b-8009-23602ac85d81` | `0e17e9eb-2093-801b-8009-23602d5fd380` |
| H Porsche: last build-up, shift, limiter, braking, cruise | `0e17e9eb-2093-801b-8009-23602dbe08e4`, `…-23602e1a1a28`, `…-23602e6fcd15`, `…-23602ec9901a`, `a2d39610-19b4-80fc-8009-23664e0f7f62` | |
| checks: beside the film, over a dimmed display, without colour | `0e17e9eb-2093-801b-8009-2360277d3e3f`, `…-236027e11b58`, `…-23602f248bf3` | |

**R8.2**, R8.1 with the light through the foot, one baseline for speed and gear and a tick every 2 mph (2026-12-22).

| State | Cockpit | Compact |
|---|---|---|
| A idle | `8052882e-a1a2-80c6-8009-22b5438d5da9` | |
| B cruise | `8052882e-a1a2-80c6-8009-22b543f29c48` | `8052882e-a1a2-80c6-8009-22b5459207bc` |
| C build-up | `8052882e-a1a2-80c6-8009-22b544583a15` | `8052882e-a1a2-80c6-8009-22b545da5af5` |
| D shift point | `8052882e-a1a2-80c6-8009-22b544aaf872` | `8052882e-a1a2-80c6-8009-22b5462bb564` |
| E limiter | `8052882e-a1a2-80c6-8009-22b544f55844` | `8052882e-a1a2-80c6-8009-22b5467a45d8` |
| beside Apple's display | `8052882e-a1a2-80c6-8009-22b54541de20` | |
| in the Subaru's opening | | `8052882e-a1a2-80c6-8009-22b546cd33d9` |

**R8.1** (R0 pass, Lead · Design, 2026-12-22; findings in `boards\R8_1_review_orch-reviewers\FINDINGS.md`).

| State | Cockpit | Compact |
|---|---|---|
| A idle | `1af73689-7eb5-8011-8009-22709821ac03` | |
| B cruise | `1af73689-7eb5-8011-8009-22709873a723` | `1af73689-7eb5-8011-8009-227099cf6d1c` |
| C build-up | `1af73689-7eb5-8011-8009-227098cc8f67` | `1af73689-7eb5-8011-8009-22709a1966e0` |
| D shift point | `1af73689-7eb5-8011-8009-2270992ceeea` | `1af73689-7eb5-8011-8009-22709a6c814d` |
| E limiter | `1af73689-7eb5-8011-8009-2270997e38a5` | `1af73689-7eb5-8011-8009-22709abeb35e` |
| in the GT-R's opening | | `1af73689-7eb5-8011-8009-22709b124c68` |

Earlier rounds stay on the page, renamed "[Rn, superseded by Rn+1]":

| Round | What changed | Boards |
|---|---|---|
| R2 | 2026-12-01, the real twin-dial layout | A_idle `30cd9ce6-ec0a-8053-8009-07e49244aef4`, B_cruise `30cd9ce6-ec0a-8053-8009-07e49426fb1f`, C_shift_window `30cd9ce6-ec0a-8053-8009-07e4952db4e4`, D_limiter_lateral `30cd9ce6-ec0a-8053-8009-07e4960f84bf` |
| R3 | 2026-12-01, image boards | A_idle `30cd9ce6-ec0a-8053-8009-07ef6ad0e5c3`, B_cruise_toast `30cd9ce6-ec0a-8053-8009-07ef6b73e6e3`, C_shift_point `30cd9ce6-ec0a-8053-8009-07ef6c14526d`, D_limiter_lateral `30cd9ce6-ec0a-8053-8009-07ef6c99dbd7` |
| R4 | 2026-12-01, after the R3 re-check | A_idle `76c02443-993d-80cc-8009-080dd7f00a75`, B_cruise_toast `76c02443-993d-80cc-8009-080dd897a764`, C_shift_point `76c02443-993d-80cc-8009-080dd982fe16`, D_limiter_lateral `76c02443-993d-80cc-8009-080dda1ab9b5` |
| R5 | 2026-12-08, fixes 1 to 11 of the R4 findings | A_idle `7d82493a-995e-805c-8009-10ee727676cd`, B_cruise_toast `7d82493a-995e-805c-8009-10ee72ef8139`, C_shift_point `7d82493a-995e-805c-8009-10ee73cf87af`, D_limiter_lateral `7d82493a-995e-805c-8009-10ee7448a0e6` |
| R6 | 2026-12-08, the last three "still no" items | A_idle `c2a76036-9ed1-8048-8009-10f8c928e0e3`, B_cruise_toast `c2a76036-9ed1-8048-8009-10f8c998ca79`, C_shift_point `c2a76036-9ed1-8048-8009-10f8ca10d8eb`, D_limiter_lateral `c2a76036-9ed1-8048-8009-10f8ca94766e` |
| R6.1 | 2026-12-09, the toast in sentence case; passed | B_cruise_toast `523010b1-c6df-8019-8009-11450ed23efa` |
| R7 | 2026-12-09, one colour per meaning, a build-up state | A_idle `beb24e17-e99c-806e-8009-123a0cf1fd52`, B_cruise_toast `beb24e17-e99c-806e-8009-123a0d08283d`, C_build_up `beb24e17-e99c-806e-8009-123a0d1f332e`, D_shift_point `beb24e17-e99c-806e-8009-123a0d385bd0`, E_limiter_lateral `beb24e17-e99c-806e-8009-123a0d4e7edd` |
