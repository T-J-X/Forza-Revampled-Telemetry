# McLaren Slim Display

Catalog row 70 · `ClusterTheme::MclarenSlimDisplay` (config value `"MclarenSlimDisplay"`) · Supercar category · target `inspired` · Modern Digital 2027 family · cockpit+hood.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/mclaren_slim_display/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/mclaren_slim_display/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/mclaren_slim_display.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/MclarenSlimDisplay_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster MclarenSlimDisplay
cargo test -p fh6-clusters mclaren_slim_display
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters mclaren_slim_display
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster MclarenSlimDisplay --stats
```
`preview-export --cluster` writes `mockups/MclarenSlimDisplay/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-supercar, 2026-12-08)
- Round v1, direction A "Folding Binnacle" of `RESEARCH.md` §11.6: the cockpit view shows the full binnacle and the hood view the slim strip. Renders are in `D:\FH6\dashes\mclaren_slim_display\boards\v1\`:
  - the four cockpit states and four hood states, with their crops;
  - `sheet_v1.png`, and `sheet_board_vs_real.png` (the board beside the real 720S display and the press photo of the slim display);
  - the checks in `self_check\` and the generator `gen_v1.mjs.txt`.
- Cockpit (4K px):
  - **Shell:** a soft-touch hood with a 1200×400 black screen, and a 12-cell shift strip on the crown at y 1523, outside-in and white at the limiter.
  - **Ring tach:** at (1920, 1795), R 200, band 22 px. It follows the real face (photo 09): 6 at 12 o'clock, 30° per 1,000, 9 at 3 o'clock. The band is dim, lit orange from 0 to the rpm, with a red end from the limiter.
  - **Numerals and needle:** Michroma numerals, 8 and 9 in red, and a white needle with a tail.
  - **Gear and speed:** an orange Michroma gear (font 158) with an `M` mark. The speed sits in a rounded box in the open lower-right quadrant, as on the car.
  - **Side panels:** framed by orange hairlines that bend toward the ring. The left holds the G ring, THR and BRK; the right holds the tyre quad, power (4-digit "1015 hp" fits), boost, the logo zone and the mode word.
- Hood (4K px):
  - A carbon twill cowl 1440×190 with a visor sheen, around a black 1300×118 window.
  - In the order of photo 05: the gear and `M`; the 12-cell shift band over a scale line with the exact-rpm fill and marker, numerals 1 to 9 (8 and 9 red); the speed in a rounded box. The logo zone sits outside the cowl.
- Self-check:
  - Pass: cockpit gear 7.0:1, speed 5.5:1, power 10.8:1; hood gear 12.2:1, speed 7.3:1.
  - Static p95 at or below 0.20 and dimmer than the live data, in both views: yes.
- Open:
  - The fold animation between the two views is not drawn: its hinge, direction and timing are still unknown (RESEARCH §11.7).
  - The Comfort, Sport and Track looks are not seen in any photo; one look is drawn.
  - The orange cockpit gear sits right at 7:1.
- Penpot page `07 · MclarenSlimDisplay` (`38e3645b-0ebb-80a7-8009-10f1217f55a6`). The image shapes: cockpit `01` `38e3645b-0ebb-80a7-8009-10f12e6e7b06`, `02` `…10f12fb128da`, `03` `…10f131112f17`, `04` `…10f132fef221`; hood `01` `…10f134021b70`, `02` `…10f135061ea0`, `03` `…10f1362ea72f`, `04` `…10f13741ff5d`.
