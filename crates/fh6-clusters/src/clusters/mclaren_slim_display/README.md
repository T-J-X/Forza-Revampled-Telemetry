# McLaren Slim Display

Catalog row 70 · `ClusterTheme::MclarenSlimDisplay` (config value `"MclarenSlimDisplay"`) · Supercar category · target `inspired` · Modern Digital 2027 family · cockpit+hood.

Status: **board v4.1: cockpit and compact passed R0; hood, slim and fold are being redrawn as v4.2 (2026-12-22)**. `mod.rs` still draws the first build (`a9ff648f`, board v3.3), whose look is replaced by board v4.1 once the board and the plates pass; what is next stands in [TASK.md](TASK.md). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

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

## Penpot board: v4.1 (2026-12-22, the current one)
Page `07 · MclarenSlimDisplay` (`38e3645b-0ebb-80a7-8009-10f1217f55a6`), from y 14220 down. 41 boards named `v4.1 · ...`, at 1:1 with named layers. The first board of each group:

| Group | Boards | Size | First to open |
|---|---|---|---|
| cockpit | 11 states: idle, cruise, build-up, shift, limiter (lamp lit and dark), drift, braking, early-shift car, no turbo, electric with four digits | 1440 x 560 | `02 cruise` = `ae66f733-eed6-80dd-8009-2293246911e9` |
| hood | 6 states | 1480 x 412 | `02 cruise` = `ae66f733-eed6-80dd-8009-228853b385e5` |
| slim | 5 states, the hood unit folded | 1480 x 412 | `02 cruise` = `ae66f733-eed6-80dd-8009-22893ea9fabf` |
| compact | 5 states | 1200 x 540 | `02 cruise` = `ae66f733-eed6-80dd-8009-2290946eb74d` |
| fold | 5 key frames, 0 to 90 degrees | 1480 x 412 | `1 of 5` = `ae66f733-eed6-80dd-8009-22899ad97688` |
| in view | 7: cockpit without a wheel, hood and slim on a bonnet, compact in the GT-R and the Subaru | as the picture | `cockpit without a wheel, cruise` = `ae66f733-eed6-80dd-8009-22970326bc2d` |
| real 720S beside the board | 1 | 1500 x 750 | `ae66f733-eed6-80dd-8009-229706424af7` |
| notes: sizes, colours, packet fields, timing | 1 | 1500 wide | `ae66f733-eed6-80dd-8009-22904a6de811` |

The hood, slim, fold and hood-view boards above are out of use: McLaren's film shows another Track screen and another fold ([RESEARCH.md](RESEARCH.md) 11.14). Nothing of v4.2 is in Penpot yet.

Exports, view pictures, scripts and checks are in `D:\FH6\dashes\mclaren_slim_display\boards\v4\` (`work\README.txt` says which script does what). The measurements of the real display behind it are in [RESEARCH.md](RESEARCH.md) 11.10 to 11.14.

## Older boards (v1 to v3.3, history)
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
- **Round v2 (2026-12-09, after orch-reviewers' v1 review; board files in the dash's D: folder under boards/v2):** drawn offline (headless Chrome, generator copy `gen_v2.mjs.txt`). It goes on the Penpot page once it passes. `sheet_v2.png` sets v2 beside the real 720S display, v1 and the slim display.
  - **The real display's light, no backing slab:** the cluster-wide slab and screen panel are gone, so everything sits on black.
    - A warm glow sits behind the tach where the needle is, and moves with it (live).
    - The lit arc runs red to orange with a bloom and a bright outer lip. At the limiter it turns white-hot, which is the shift cue.
    - The needle is a short tapered chrome pointer from the rim, rim-lit in orange, and it stops at R 122, clear of the gear.
  - **Rank:** the gear is Saira wide 800, cap about 125, in #FFB05A. The speed, power, boost and G figures drop to #C4C7CC.
    - Glance peaks: gear 0.52, speed 0.33, power 0.33.
    - At the gate: gear 9.1 to 11.4:1 (7:1 needed), speed 6.7 to 7.2:1, power 6.5 to 7.4:1.
  - **Static at the cap:** the outlines of the MPH box, the tyre outline, the scale ticks and the hood speed box are #6E7074 (0.16). The orange swoosh lines are #8A3A10 and the M mark #A0582A.
    - Masked to the structure (readouts masked), the cockpit static p95 is 0.187, max 0.195.
    - Unmasked, the areas over the cap are readout glyphs that overlap between the four states. Without the slab, they are most of the static pixels.
  - **Tyre pads:** dark (#16171B) unless a tyre runs hot (over 0.8), then amber. Alarm by exception: only 04 lights them.
  - **The logo placeholder is gone.** The logo zone is reserved in the right panel, top (2270, 1640, 140 × 36), and is not drawn on the board.
  - **Hood, the real slim bar:**
    - The 12 blocks are gone. In their place is one 7 px bar over the scale, as in the press photo: its fill grows with rpm, it shows a red section from 7,000 and the limit from 8,700, and the whole bar flashes white at the limiter.
    - Under it is a hairline baseline with 500-rpm ticks and a live cursor.
    - The numerals are Saira wide 700 at 40 px. The one nearest the rpm is lit white (9.8:1 at the gate). The rest are static at 0.187 and read 2.7:1 (v1 1.9 to 2.1:1), logged as an exception in `spec.md`.
  - **Carbon cowl:** a 2×2 twill at a coarser pitch with brighter tows, a lit top lip, a fall into shade and dark ends. It is still a vector stand-in; the Blender plate replaces it.
  - **Still open:** the fold (frames to fetch; a fold or cross-fade before the build). Legibility over a bright bonnet needs a backdrop run.
- **Round v2.1 (2026-12-09, after the v2 re-check):** the red static 8 and 9 (cockpit and hood) are lifted from #9A3A2E to #C8403A, about 0.16 luminance. The hood 8 now reads 2.7:1 and the 9 reads 2.6:1, which passes the interim static print basis of 2.5:1, pending TJX. The unlit tach ring is lifted to #4A2410, so the ring reads lit all round, as on the real one. Static masked: cockpit yes, hood yes. Still open: the fold, and the carbon plate (held for plates).
- **Round v3 hood (2026-12-09, Project lead after TJX: the hood view must also be a dash):** the hood view is now a full McLaren dash in the 1760x400 envelope, not only the strip. The slim strip stays as its own rev band across the top (bar, ticks, numerals 1 to 9, cursor, white at the limiter). Below it: ring tach with gear and M, speed box, G ring with THR and BRK left, tyre quad, power, boost and mode right. The cockpit is unchanged (v2.1). Four states and a real-versus-board sheet are in `D:\FH6\dashes\mclaren_slim_display\boards\v3\` (generator `gen_v3.mjs.txt`); on page `07 · MclarenSlimDisplay` below the v1 images at y 4700 and 5300 (shape ids `5b5cce06-6255-80c6-8009-11e463cedbac`, `...11e46eab3b3e`, `...11e479431591`, `...11e483a507a6`, sheet `...11e4938763b7`). Not yet checked: glance and static gates, bright-bonnet run; spec.md still describes the old hood strip.
- **Hood v3.1 twist (2026-12-09, TJX: "animation wild crazy unique"):** the strip is the display's fold line. The hood dash unfolds from it on a hinge in about 1,000 ms (key frames `fold_f0..f5` and `sheet_fold.png` in `boards\v3\`: folded, lift with the hinge lit, opening, 4% overshoot, settle, open); the hinge glow follows the revs and the three shift stages (0.75, 0.85, 0.93) are marked on the strip. A planned ghost needle sweep (0 to 9 and back, with a fading trail) is not yet visible in the frames. The Penpot page still holds the first v3 images; re-sync pending.
- **Round v3.2 hood (2026-12-15, after Lead · Design held v3):** the strip alone carries build-up, shift and limiter from live shift_rpm; the ring and gear stay calm; seven states; tyre temperatures and lap/trip added. `boards\v3_2\`; Penpot y 9000 (`d8fc39d6-5f27-8012-8009-19b86cbd42eb`). R0 request `reviewers\requests\20261215-1320_MclarenSlimDisplay_hood_v3.2.md`.
- **Round v3.3 hood (2026-12-15, after Lead · Design held v3.2 on glance):** shift sector steps to 25 px and a brighter red; the gear steps to the shift colour; no halo; tyre values 30 px; gearbox M and drive mode dropped (no telemetry source), drivetrain as static print; bright-bonnet pass via 3 px black keylines and kit Pools. `boards\v3_3\`; Penpot y 11500 (`23ba23bd-4108-8001-8009-19bfb58f925a`). R0 request `reviewers\requests\20261215-1500_MclarenSlimDisplay_hood_v3.3.md`.
