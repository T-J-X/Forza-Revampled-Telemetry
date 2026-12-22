# AmgMbuxClassic: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). r, R and the photo numbers are those of [AGENTS.md](AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v3.7, passed | `automotive-hardware-parity`, the `penpot` MCP on one writer | Nothing changes it now but a photo. Photo beside board at the same size, as in the sheets of `boards\v3_7\` |
| Landscape | `comfyui-hero-textures` | One 4096 px picture of dark dusk dunes over the recipe's own sketch, p95 at most 0.20. One picture, no tile, no seam repaint. No clouds: those are `AmgMbuxSuperscreen`'s. No road |
| Plates v4, built | `film-grade-hardware` (steps 1 and 3), `blender-hero-assets` | Render again only for a named gap against photos 01 and 02. Step 4 of the film method (lip, ledge, wall) is for turned parts and would bring back the three lines of plates v3 |
| Code | `rust-best-practices`, `instrument-motion` (sections 1, 3 and 5) | `mod.rs`, `geom.rs` (scales), `lights.rs` (the rev states), `hands.rs` (needles, the long speed scale), `page.rs` (trip figures), `draw.rs` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift and limiter of 60 frames; blind read; low and high rpm cars |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs`, for board v3.7 since `c813f7bf`: one ring for both dials from Blender, the landscape from ComfyUI over the recipe's own sketch, and from it the two dial faces and the page's picture. The build refuses a file over its level: 0.20 for the still parts, 0.75 for the ring's highlights. This is a screen's drawing of a gauge: add no screws, hub, or brushed bezel. The car shows it on a screen, so its light stands still and one render of the ring is enough. Radii are in the car's units. From the back to the front:

| Part | Material and finish | Light and edge | Made with | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Landscape behind page and dials | a picture, not a part | still; darkened behind the digits; soft and black at its ends | ComfyUI over the recipe's sketch, seed in the ledger | built | the page's figures keep 4.5:1; no edge of the picture shows |
| Faces (two) | navy, nearly black in the middle, clear at the rim | the landscape behind it, a soft lift towards the light | one plate per dial, composed by the recipe (`face_plate`) | built | no step or gap between face and ring but the car's own black one |
| Glass wall (two) | clear acrylic tube, R 197.6 to 203.1, upper half only, with a bright outer line at R 203.65 | ends round at nine and three o'clock, and from there one clear edge, hung a little to the middle, closes the reflection right across (photos 01, 02); a thin line at R 197.2 runs on down the rim | the wall in the face plates (`face_plate`), the line in the ring's file (`glass_line`), because it is as bright as the ring and dims with it | built | reads as a wall, not as a second ring |
| Ring (two) | polished chrome in one swept piece, R 206.2 to 211, open at the bottom where the small gauge sits (`RING_END`) | a land 1.35 wide lit at every angle, a chamfer lit across the top and black from 85 degrees on; a jeweller's tent of small panels gives each part the light the photo has there (`tent`), so no lamp edge shows | Blender: one swept `Mesh`, roughness 0.10 on both faces. `plates.rs` holds its measured 95th percentile and peak for the Face light setting: read both off a new file again | built; v3 was sent back on 2026-12-22: three lines and a satin band over 19 px | 5 px at the top, one crisp line at the sides, beside photos 01 and 02; the brightest 10 degrees at least 7 times the darkest |
| Fine lines | light on the screen, 1 px | ten to a numbered step, R 192 to 95, fading inwards | the kit | in code | every tenth line on a number; no moiré at 960x540 |
| Marks | flat light, one level | two strokes at a number, R 198 to 182; one shorter stroke between, to R 190 | the kit | in code | a pair stays a pair at 960x540 |
| Small gauges (two) | flat light in the ring's foot: four segments a side, end ticks, R 204.6 to 209.8 | one level; the unlit ones dark | the kit | in code | width, segments and ends as on photo 01 |
| Needle | a red light with a white core, R 206 to 80 | core 3.2 px at the ring, 1.1 inside, fading out inwards | the kit, a linear `Gradient` along the stroke | in code | at 3x no end is cut square |
| Star | a white core of 6 px, a red glow, a streak of 68 x 1.6 px | sits on the ring at the needle's end | the kit, live, never baked | in code (`plates.rs`) | the brightest point of the dial |
| Page lines (two) | flat light, 2 px, 0.18 | one over the page, one under it, bent away towards the dials | the kit | in code | nothing closes round the page; the landscape runs on behind it |

- Look at one test crop of the ring before the full set. A part of the ring that falls outwards by `s` degrees mirrors what stands `90 - 2 s` degrees high: the land (11.5 degrees) the tent's upper rows, the chamfer (20 to 34 degrees) the lower ones.

## Motion plan

The constants are in the code. The real needle's own timing is unknown (Gaps). One rule holds the plan together: needle, star, fine lines and ring light all read the one shown value of their needle.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev needle | rpm with its rate | token needle spring, 0.07 s, damping 0.75, with feed-forward | stroke, later the star | in code (`hands.rs`) |
| Rev needle's manners | rpm, gear change | in the red zone it rests 0.1 s on the peak of a bounce under 200 rpm, then sinks 400 rpm/s, once per climb; no feed-forward for 0.15 s after a gear change; never outside its last place and the data | the same | in code |
| Speed needle | speed | the same spring, no feed-forward, never past the data | the same | in code |
| Speed scale | the fastest speed of this car | the car's own scale, or the long one once it has gone faster. The change waits for a standstill or the next car; until then the needle rests on the last mark | numbers and marks | in code (`LongScale`) |
| Fine lines, lit | the shown needles | light has no mass: a line is on once the needle has passed it. Behind the needle 0.30 + 0.70 exp(-angle / 26 degrees). The whole fan at 60% while `sig.limiter_held`; in a bounce it reaches to `light_rpm()`, so it stands still | the kit | in code |
| Ring light | the shown needles | red on the face along the ring's inner edge, 25 degrees either side of the star, 7 px wide at the star and 1.6 at the ends, and weaker on the ring itself | a crescent and an arc with a conic `Gradient` | in code (`plates.rs`) |
| Rev sector | rpm over the shift point | steps at 0.75, 0.85, 0.93 with 0.42, 0.70 and 1.00 of the light, hot at the shift point; the tokens' hysteresis on the way down; full on the first frame, dark after 50 ms. On an upshift the shift's lights and the block go out on its own frame, and none comes up while the revs fall: until they climb 1 %, or 0.25 s | the kit | in code (`lights.rs`) |
| Limiter's block | `sig.limiter_light_on`; fan, zone and bar read `sig.limiter_held` | dark at the shift; warm white at 10 Hz, half on, lit on the first frame; 2 Hz breath with reduced flash; simply lit in the Steady style. No board frame shows the breath or the steady one yet | the kit | in code |
| Gear | gear change | the shared `GearGlyph` on its tokens: 1.12 times as large at first. It slides a fifth of the tokens' 24 px, or it would cover the word over it or under it | text | in code |
| Speed digits | speed | hold of 0.6 on the raw value | text, set close and centred as if it ended in a 0, so nothing moves while only the last figure counts | in code |
| Small gauges | fuel, hottest tyre | 0.25 s smoothing; amber over 0.8 (tyre), under 0.15 (fuel) | kit, four segments a side | in code |
| Trip figures | `Signals.trip` | counted per packet, also while another dash shows; the average is distance over driving time | text | in code (`page.rs`) |
| Page change | parked for 2 s | a cut in one frame, as a digit changes | text | in code |
| Highlights | nothing | the ring is a picture on a screen, so its light stands still | the ring's one file | settled 2026-12-22 |
| Start-up | the first race start the dash sees | once, under 1 s: the needles rise from 0 to the live value on their own spring. No full sweep, since no picture of the car shows one. Gear and speed are live from the first frame | code | proposal for the board's motion notes |
| Return from a pause | a gap over 0.09 s | needles and gear jump to their values | code | in code |

## Reuse

- `common::GearGlyph`, `common::face_light`, `common::label` (`logo_zone`) and `housing.rs` are in use. `common::VirtualLight` is not: the ring's light stands still.
- `Shape::Ticks(TickRing)` draws a whole ring of lines as one instance; pattern in `valkyrie_lmp1/mod.rs`. It knows one width per ring and no pairs. `Gradient::conic` takes up to 8 stops. `TextStyle.slant` leans a text style.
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
