# AmgMbuxClassic: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). r, R and the photo numbers are those of [AGENTS.md](AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v3.5, passed | `automotive-hardware-parity`, the `penpot` MCP on one writer | Only an answer to an open question in [TASK.md](TASK.md) still changes it. Photo beside board at the same size, as in `sheet_v3_5_one_picture.png` |
| Landscape, free to render | `comfyui-hero-textures` | One 4096 px picture of dark dusk dunes over the board's own sketch, `pano_standin.png` in the folder of v3.5; brightest point 0.16. No clouds: those are `AmgMbuxSuperscreen`'s. No road |
| Plates v4 | `film-grade-hardware` (steps 1 and 3), `blender-hero-assets` | The ring first: one test crop at 1:1 beside photo 02. Step 4 of the film method (lip, ledge, wall) is for turned parts and would bring back the three lines of plates v3 |
| Code | `rust-best-practices`, `instrument-motion` (sections 1, 3 and 5) | `mod.rs` and `geom.rs` on the branch; since `4c7c4ea2` also `hands.rs` (needles, red zone) and `page.rs` (trip figures), not wired in, so the dash crate does not build at that head |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift and limiter of 60 frames; blind read; low and high rpm cars |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs` on the branch, rewritten for plates v4 at `4c7c4ea2` (2026-12-22 09:49 UTC) and not rendered yet: one ring for both dials and the page's frame from Blender, the landscape from ComfyUI over the recipe's own sketch, and from it the two dial faces and the page's picture. The build refuses a file over its level: 0.20 for the still parts, 0.75 for the ring's highlights. This is a screen's drawing of a gauge: add no screws, hub, or brushed bezel. Sizes are those of board v3.4 unless the row says v3.5, where the dial is 1.066 times as large. From the back to the front:

| Part | Material and finish | Light and edge | Made with | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Landscape behind page and dials | a picture, not a part | still; darkened behind the digits | ComfyUI over the recipe's sketch, seed in the ledger | in the recipe, to render | the page's figures keep 4.5:1; no edge of the picture shows |
| Faces (two) | navy, nearly black in the middle, clear at the rim | the landscape behind it, a soft lift towards the light | one plate per dial, composed by the recipe (`face_plate`) | in the recipe, to render | no step or gap between face and ring |
| Glass wall (two) | clear acrylic tube, R 196 to 203, upper half only | ends at the middle line with a rounded corner; the reflection below it fades to nothing over 70 px (v3.5) | in the face plates (`face_plate`) | in the recipe, to render | reads as a wall, not as a second ring |
| Ring (two) | polished chrome in one part: outer edge R 225 on v3.5, 5 px wide across the top, 1.5 px at the sides, open at the bottom where the small gauge sits (`ring_width`, `RING_END`) | a crowned face with a bevel at each edge, lit by a run of soft lights at the kit's key azimuth (`ring_rig`), so that the light falls away from the top left | Blender: one swept `Mesh` | in the recipe, to render. v3 was sent back on 2026-12-22: three lines and a satin band over 19 px | one line beside photo 02; the brightest 10 degrees at least 7 times the darkest |
| Fine lines | light on the screen, 1 px | ten to a numbered step, R 192 to 95, fading inwards | `Shape::Ticks(TickRing)`, one ring per step of length | missing in code | every tenth line on a number; no moiré at 960x540 |
| Marks | flat light, one level | two strokes at a number, R 198 to 182 and 4.7 px apart; one shorter stroke between, to R 190 | three `TickRing`s: the pair is one ring turned 0.7 degrees either way. Their taper is 1 px, so straight strokes will do | single 38 px strokes in code | a pair stays a pair at 960x540 |
| Small gauges (two) | flat light in the ring's foot: four segments a side, end ticks | one level; the unlit ones dark | the kit. The side-arc tubes of plates v3 are not used any more | passed on v3.5, missing in code | width, segments and ends as on photo 01 |
| Needle | a red light with a white core, R 206 to 80 | core 3.2 px at the ring, 1.1 inside, fading out inwards | the kit, a linear `Gradient` along the stroke. If the blade's body is wanted back, render `geom::blade` out to the ring | passed, missing in code; `blade_0` to `blade_7` passed at the old length | at 3x no end is cut square |
| Star | a white core of 6 px, a red glow, a streak of 68 x 1.6 px | sits on the ring at the needle's end | the kit, live, never baked | missing in code | the brightest point of the dial |
| Page edge | black glass chamfers round a dark land, 6 px | light on two sides only | Blender | in the recipe as in v3; it goes only if the page is opened | light on two sides, not on four |

- Look at one test crop of the ring before the full set. The crown of v3 split its light into three lines, and the new section has a crown again. If more than one line shows, use one slope of 26 to 30 degrees outwards: seen from straight above, 26 degrees of tilt mirrors the key and 30 the surround (`film-grade-hardware`, step 3).

## Motion plan

Constants in code are those of `c3e05501` on the branch. The real needle's own timing is unknown (Gaps). One rule holds the plan together: needle, star, fine lines and ring light all read the one shown value of their needle.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev needle | rpm with its rate | token needle spring, 0.07 s, damping 0.75, with feed-forward | stroke and star | in code with the old blade |
| Rev needle's manners | rpm, gear change | from `porsche_analog/readout.rs`: a drop under 200 rpm is held 0.1 s, then sinks 400 rpm/s; no feed-forward for 0.15 s after a gear change; never past the data (the bare spring runs 2.8% past a step) | the same | in `hands.rs` at `4c7c4ea2`, not wired in; `mod.rs` still follows the limiter's bounce |
| Speed needle | speed | the same spring, no feed-forward, never past the data | the same | in code |
| Speed scale | the fastest speed of this car | 0 to 220 mph, or 0 to 330 once it has gone faster. The change waits for a standstill or the next car; until then the needle rests on the last mark | numbers and marks | both scales passed; the wait is our proposal, not asked yet |
| Fine lines, lit | the shown needles | light has no mass: a line is on once the needle has passed it. Behind the needle the board has 0.30 + 0.70 exp(-angle / 26 degrees); photo 03 fits exp(-angle / 9 degrees) on both dials, on a small tile. The whole fan at 60% while `sig.limiter_held` | the same `TickRing`s in `primary`, a conic `Gradient` ending hard at the needle | missing; replaces the solid band and the afterglow of the code |
| Ring light | the shown needles | red on the ring 24 degrees either side of the star, (1 - angle / 24)^1.7 on the board, 7 px wide at the star and 1.6 at the ends; RESEARCH.md 1.9 has about 15 degrees | arc with a conic `Gradient` | missing |
| Rev sector | rpm over the shift point | steps at 0.75, 0.85, 0.93 with 0.42, 0.70 and 1.00 of the light; 1% of hold on the way down | kit | in code with older levels |
| Limiter's block | `sig.on_limiter`; fan, zone and bar read `sig.limiter_held` (PR 183) | dark at the shift; warm white at 10 Hz, half on, lit on the first frame; 2 Hz breath with reduced flash; simply lit in the Steady style (`FrameInput::limiter_style`, PR 177). No board frame shows the breath or the steady one yet | kit, outside the bloom layer | in code the whole sector strobes, with a halo |
| Gear | gear change | the shared `GearGlyph` on its tokens | text | in code |
| Speed digits | speed | hold of 0.6 on the raw value | text, tabular, tracked in | in code, not seen yet |
| Small gauges | fuel, hottest tyre | 0.25 s smoothing; amber over 0.8 (tyre), under 0.15 (fuel) | kit, four segments a side | in code as side arcs |
| Trip figures | `Signals.trip` | counted per packet, also while another dash shows; the average is distance over driving time | text | the counter is merged into this branch (PR 178), not on `main` yet; `page.rs` reads it, not wired in |
| Page change | parked for 2 s | a cut in one frame, as a digit changes | text | in code |
| Highlights | lateral G | three keys cross-faded by `VirtualLight` | ring and tube sprites | in code |
| Start-up | the first race start the dash sees | once, under 1 s: the needles rise from 0 to the live value on their own spring. No full sweep, since no picture of the car shows one. Gear and speed are live from the first frame | code | proposal for the board's motion notes |
| Return from a pause | a gap over 0.09 s | needles and gear jump to their values | code | in code |

## Reuse

- `common::GearGlyph`, `common::VirtualLight`, `common::label` (`logo_zone`), `housing.rs`: all in use on the branch.
- `Shape::Ticks(TickRing)` draws a whole ring of lines as one instance; pattern in `valkyrie_lmp1/mod.rs`. It knows one width per ring and no pairs. `Gradient::conic` takes up to 8 stops. `TextStyle.slant` leans a text style; those of build 1 all stand upright.
- The branch adds `img::cap_highlights` and `img::dither_8bit` to asset-forge. The first came from the hypercar branch, so expect a merge there. `fh6_core::trail` is back at `main`'s version since `f4608805`.
- `titanium_ring_480` and `dial_ring_480` are other dashes' hardware: not here.

## Commands

Run each through its lane (shared rules). The last one unrolls the rev counter of photo 02, whose ring lies at 403.7 px; for its speedometer take `--center 729.1,919.8`, ring at 395.8.

```
cargo test -p fh6-clusters --lib amg_mbux_classic
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic
cargo run --release -p preview-export -- --cluster AmgMbuxClassic --out D:\FH6\dashes\amg_mbux_classic\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\AmgMbuxClassic\held_sequence --frames 45-71
cargo run --release -p visual-review -- unwrap <photo 02> --center 2277.7,933.8 --radius 200,440 --ppd 4 --out <png>
```

## Gaps

- No picture of Classic at the limiter, at a gear change, at start-up or at night is on file, and none of the videos in `SOURCES.md` has been opened (frames F2 to F8 of the research). Photo 03 is the one view of it on the move, and it is Mercedes' own drawing.
- The light round the needle on photo 12 is one frame of a parked car.
- Tyre temperature and fuel are read from the packet but not checked against the real game; the small gauges depend on them.
