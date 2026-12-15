# AMG MBUX Classic

Catalog row 61 · `ClusterTheme::AmgMbuxClassic` (config value `"AmgMbuxClassic"`) · Supercar category · target `recreation` · Modern Digital 2027 family · cockpit.

Status: **scaffold**. `mod.rs` draws the shared under-construction frame from `common::scaffold` until the dash thread replaces it. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_mbux_classic/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/amg_mbux_classic/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_mbux_classic.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/AmgMbuxClassic_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AmgMbuxClassic
cargo test -p fh6-clusters amg_mbux_classic
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_mbux_classic
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxClassic --stats
```
`preview-export --cluster` writes `mockups/AmgMbuxClassic/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Penpot board (drawn ahead by orch-supercar, 2026-12-08)
- Round v1, direction "Lit Sector" of `RESEARCH.md` §11.6, laid out from its proposed zone table. The renders are in `D:\FH6\dashes\amg_mbux_classic\boards\v1\`:
  - the four states at 4K and their cockpit crops;
  - `sheet_v1_cockpit.png`;
  - `sheet_real_board_swap.png`: the real CLE 53 Classic, this board, and the same state with blue needles as the palette-swap check;
  - the glance and static checks in `self_check\`;
  - the generator, `gen_v1.mjs.txt` (SVG rendered by headless Chrome with the repo's OFL fonts).
- Penpot page `07 · AmgMbuxClassic` (`7d82493a-995e-805c-8009-10eb782df0e5`). The image shapes: `01` `7d82493a-995e-805c-8009-10eb7fadf57e`, `02` `…10eb810499a4`, `03` `…10eb823e37e4`, `04` `…10eb83645b94`, and `02` with blue needles `…10eb848a0475`.
- Layout (4K px):
  - **Dials:** two Ø468 dials centred at (1465, 1795) and (2375, 1795), with no hub and no bezel. The ring is 3 px at 0.20 luminance (#767B84). Majors are doubled hairlines, minors single. A hairline fan (every 2.5°, r 120 to 216) is lit red from 0 to the needle, and the ring is lit red from 0 to the needle.
  - **Needle:** a red light needle from the ring to r 56, white-hot for its outer 40 px, with a star flare at the ring.
  - **Speedometer:** mph, linear from 0 to 220 by 20 over 265°, as photo 01's mph face. A run-out tick in `primary` marks where this gear meets the limiter.
  - **Rev counter:** 0 to 9 ×1000 over 260°, with a red area from the limiter to the end of the scale.
  - **Numerals:** Saira italic at r 172. The nearest one or two to the needle light up (white, weight 560, 42 px); the rest are static at 0.19.
- Centre column:
  - **Upshift bar:** 12 cells, 560×18 at y 1518, outside-in, the only strobe. It is flagged keep-or-drop: no photo of the real Classic shows one.
  - **Speed:** Saira 300 italic, cap about 84, at y 1592, with the real top-centre hairlines and "mph".
  - **Gear:** one Saira Condensed 800 numeral, cap 150, centred at y 1756, with a dimmed amber `M` tag. There is no rolling strip, which the merged Supersport owns.
  - **Centre content:** "Engine data", with torque (derived from power and rpm) and power, each with a bar.
- Shared horizon:
  - One full-width sky, ridge and dotted floor between and behind both dials, seen through their tinted faces.
  - Dim at rest and rising with speed (live), so the static cap holds where the real display is bright.
- Bottom of the dials and status row:
  - A fuel arc with TRIP under the left dial; a boost arc and value under the right dial.
  - The status row: event time, a PARK lamp (only when parked), the class chip `A 800`, the `R N M` stack with the engaged letter large, and a dimmed `AWD` badge.
  - The logo zone sits under the speedometer's centre, where the real wordmark sits.
- Palette: the red default (`primary` #E3122E) for the needles, lit sectors, red area and run-out tick. The board also shows the blue needles to prove role binding.
- Self-check (`self_check\`):
  - Pass: gear 16.7:1, speed 8.9:1, lit numerals 6.1 to 7.5:1, engine values 6.7:1, TRIP 5.9:1, BOOST 5.4:1, event time 5.1:1, needle tip 5.2:1.
  - Static p95 is 0.076, and static parts are dimmer than the live data: yes.
  - Logged, not forced: static numerals read 1.4 to 1.6:1 at glance scale because they are held at the OLED static cap, as on Gt3RsApogee and AmgMbuxTrackPace. Only the numerals near the needle carry the reading.
- Departures, to log in the handover:
  - The real carousel art's `3 4 5` gear strip is given up for one numeral (sibling rule).
  - The sky is dim at rest where the real one is bright (OLED static cap).
  - Static numerals are dim, lit near the needle.
  - Red is the default palette (DESIGN_BAR §2).
- **Round v2 (2026-12-09, after orch-reviewers' v1 review; board files in the dash's D: folder under boards/v2):** drawn offline (headless Chrome, generator copy `gen_v2.mjs.txt`). It goes on the Penpot page once it passes. `sheet_v2.png` sets v2 beside ref 02 and v1.
  - **The real Classic's light (ref 02):**
    - The needles are glowing light-blades with a hot core.
    - The sectors are luminous wedges, with an afterglow that decays behind the blade.
    - The red limit sector is a lit band.
    - The tubes get a stand-in glass lens: a gradient lip, a prismatic edge and glare.
    - The sky is edge-less radial light, with no band.
  - **Own idea:** the instrument's light follows rpm (level 0.40 + 0.60 × rpm / 8,700; 0.46 at idle).
  - **Upshift bar:** a thin red strip above the speed. It is dark below 82 %, then a steady ramp, with a 2 Hz strobe only at the limiter. It is never green.
  - **Gear:** the idle N reads 15.4:1. The gear column is now the real R N D with a large engaged letter. The M tag beside the gear and the R/N/M column are gone, to keep it apart from TrackPace; M is a small chip.
  - **Brand zone:** the placeholder is gone. The zone is kept and is empty on the board.
  - **Motion notes:** a fifth board, `05_motion_notes`, draws the afterglow, the light level and the strip outside the envelope.
  - **Gates:** gear at least 15.4:1, every other readout at least 6.1:1, static p95 0.159 with the readouts masked.
  - **Open for Blender:** the real lens and the rendered dial plate. The separation from TrackPace is only partly settled, since both have a centre speed over a large gear.
- **Round v2.1 (2026-12-09, after the v2 re-check):** the M chip is removed. The AWD chip goes grey (#76787C), so no green is lit without meaning. The unlit R and N in the gear column go to Saira Condensed 700 at 32 px, static at the cap, and read 2.9:1, which passes the interim static print basis of 2.5:1, pending TJX. Still open: glass depth in the dials (Blender plate).

## Round v3 (2026-12-09, Project lead after TJX's twin-gauge reference)
Reworked to `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp`, made better: twin round gauges (speed and revs, glass lens, red light blade), a centre page that switches between our own driven trail (no map: FH6 sends none) and a menu, side arcs (tyre temperature left, fuel right), a P R N D S strip, AMG red house rules, and the rev-limiter spec (stage cells from 0.75 of shift, white then amber then orange from stage 3, a steady shift picture with a gear bar, a strobing limiter strip over the shift-to-limit sector only). Five states, the real-versus-reference-versus-board sheet and the generator are in `D:\FH6\dashes\amg_mbux_classic\boards\v3\` (`sheet_v3.png`, `gen_v3.mjs.txt`). Not yet on Penpot (writers 4 and 5 had no connected session at 11:20 UTC); not yet gate-checked. The temperature arc is tyre temperature (a decoded field), not coolant, to confirm.
- v3 is on the Penpot page `07 · AmgMbuxClassic` at y 11800 (five states, shape ids `fb841ab2-9a5e-8070-8009-121060835b44` to `...121075a4042c`) and the sheet at y 12500 (`...12107b4c3795`).
- **Round v3.2 (2026-12-15, after Lead · Design held v3):** dot row deleted; the tach red sector (live shift_rpm to limiter_rpm) carries build-up, shift and the limiter strobe; the sweep keeps its colour; seven states. `boards\v3_2\`; Penpot y 14000 (`d8fc39d6-5f27-8012-8009-19b89017d371`). R0 request `reviewers\requests\20261215-1320_AmgMbuxClassic_v3.2.md`.
