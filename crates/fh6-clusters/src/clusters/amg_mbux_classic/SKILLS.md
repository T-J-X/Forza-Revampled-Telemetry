# AmgMbuxClassic: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). r, R and the photo numbers are those of [AGENTS.md](AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v4.0, passed | `film-grade-hardware`, `automotive-hardware-parity`, the `penpot` MCP on one writer | `boards\v4_0\full.sh PLATES OUT` draws all states with and without the frame over any set of plates and checks them |
| Landscape | `comfyui-hero-textures` | One 4096 px picture of dark dusk dunes over the recipe's own sketch, p95 at most 0.20. One picture, no tile, no seam repaint. No clouds: those are `AmgMbuxSuperscreen`'s. No road |
| Plates v5 | `film-grade-hardware`, `blender-hero-assets` ("The film's build") | One scene for every still part. Try light on a half-size render with every lamp in a picture of its own and mix them beside the film (`renders\2026-12-22_look-film2\src\tune.py`), then put the shares into `scene.rs` |
| Code | `rust-best-practices`, `instrument-motion` (sections 1, 3 and 5) | `mod.rs`, `geom.rs` (scales), `lights.rs` (the rev states), `hands.rs` (needles, the long speed scale), `page.rs` (trip figures), `draw.rs`, `plates.rs` (the display, the needles) |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift and limiter of 60 frames; blind read; low and high rpm cars |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs` with `scene.rs` (materials, light, the pictures taken) and `shape.rs` (the forms), for board v4.0. All still parts are one Cycles scene with real heights, seen from the driver's eye 1,300 px over the display. The build lays its renders and the landscape together into two files, `plate.png` in the frame and `plate_open.png` without it, and refuses a file over its level: p95 0.20, peak 0.35. The light stands still, so one key is enough. No figure, letter, tick or lamp is in a file. Sizes in px; z over the display's picture.

| Part | Material and finish | Form | Check at 1:1 |
|---|---|---|---|
| Outside frame | satin aluminium, roughness 0.30, bead grain | 16 to 30 wide, widest in the lower corners; its outer side rolls down 13 over 44 % of the width, its face leans 19 degrees towards the glass; top at z 38 | light runs along it and dies away, nowhere one even tone; grain at 3x |
| Its inner edge | polished, 2.3 wide | then a dark joint and a soft black wall down to the glass at z 10, which has its own ground edge | four tones from metal to glass |
| Cover glass | black, with three soft panes mirrored in it | flat, a hole of 233.4 for each dial | the panes are faint and end on the glass; nothing over 0.08 behind figures |
| Rims (two) | turned metal between polished edges: lip 217.4 to 222.3, land to 230.4, chamfer to 233.4 | a dark ledge inside the lip, open to a rod in the foot | rim beside rim the finish differs; the brightest stretch is at the upper left |
| Wells (two) | turned dark metal, 2.6 px wide towards the light and 5.3 on the far side | 12 deep, to the face | it reads as depth, and the rim's shadow lies on the face |
| Faces (two) | dark satin with fine rays, [.03, .039, .057] | disc of 218 at z -12, under the navy picture | rays only where the light is, black under the figures |
| Gauge rods (two) | piano black glass, half width 2.75 at 221 | in the rim's open foot, 32.8 degrees to each side, three marks | the kit's light fits it |
| Landscape | a picture, not a part | ComfyUI over the recipe's sketch, seed in the ledger; behind page and dials; the metal's shadow falls on it | the page's figures keep 4.5:1; no edge of the picture shows |
| Needle | clear acrylic that glows, in white | a blade 8 px over the face, two texels per px; its file is tinted by the palette and drawn a tenth longer, so that its point stands on the lip | no flank brighter than the other, no end cut square |
| Its light on the dial | what a glowing tip and a glowing line throw on face, well and lip | a sprite that turns with it and is added | the lip over the tip lights up red |

Live, from the kit: hairlines, marks, numerals, red zone and block, the gauges' light, the needle's core, halo, shadow and star, its red on the lip, the page and its two lines.

- **One long lamp far away gives a grey line.** The film's lights at a tenth to a third of their strength, and five small windows near the display (`WINDOWS`), give each edge a light that begins, peaks and dies.
- **Put what lies behind the glass under the metal's own shadow** (`Scene::shadow_pass` at the page's and at the faces' height), or the picture floats in front of the frame.

## Motion plan

The constants are in the code. The real needle's own timing is unknown (Gaps). One rule holds the plan together: the needle, its star, its light, its shadow and the fine lines all read the one shown value of that needle.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev needle | rpm with its rate | token needle spring, 0.07 s, damping 0.75, with feed-forward | sprite, core and star | in code (`hands.rs`) |
| Rev needle's manners | rpm, throttle, limiter, gear change | with the throttle over half it rests on a peak. On the limiter at the top of the bounce, however deep the engine drops, as long as the kit keeps `limiter_peak_rpm`. In the red zone before it through a shake of less than 1.2 % of the limiter: 0.1 s, then it sinks 400 rpm/s, once per climb. A lift, an upshift or the end of the hold lets go on its own frame. No feed-forward for 0.15 s after a gear change; never outside its last place and the data | the same | in code (`RevHand`) |
| Speed needle | speed | the same spring, no feed-forward, never past the data | the same | in code |
| Speed scale | the fastest speed of this car | the car's own scale, or the long one once it has gone faster. The change waits for a standstill or the next car; until then the needle rests on the last mark | numbers and marks | in code (`LongScale`) |
| Fine lines, lit | the shown needles | light has no mass: a line is on once the needle has passed it. Behind the needle 0.30 + 0.70 exp(-angle / 26 degrees). The whole fan at 60% while `sig.limiter_held`. It ends at the needle and rests with it | the kit | in code |
| The needle's light and shadow | the shown needles | turn with the needle; the shadow always falls 14 px right and 14 px down, whichever way the needle points, and its end stays on the face | the sprite `glow.png` added, a halo and a soft shadow from the kit | in code (`plates.rs`) |
| Rev sector | rpm over the shift point | steps at 0.75, 0.85, 0.93 with 0.42, 0.70 and 1.00 of the light, hot at the shift point; the tokens' hysteresis on the way down; full on the first frame, dark after 50 ms. On an upshift the shift's lights and the block go out on its own frame, and none comes up while the revs fall: until they climb 1 %, or 0.25 s | the kit | in code (`lights.rs`) |
| Limiter's block | `sig.limiter_light_on`; fan, zone and bar read `sig.limiter_held` | dark at the shift; warm white at 10 Hz, half on, lit on the first frame; 2 Hz breath with reduced flash; simply lit in the Steady style. No board frame shows the breath or the steady one yet | the kit | in code |
| Gear | gear change | none: a new gear stands whole and in its place on its first frame, and the old one is gone on that frame. The rule of all dashes since 2026-12-23 | text | in code |
| Speed digits | speed | hold of 0.6 on the raw value | text, set close and centred as if it ended in a 0, so nothing moves while only the last figure counts | in code |
| Small gauges | fuel, hottest tyre | 0.25 s smoothing; amber over 0.8 (tyre), under 0.15 (fuel) | kit, four segments and two hooks each | in code |
| Trip figures | `Signals.trip` | counted per packet, also while another dash shows; the average is distance over driving time | text | in code (`page.rs`) |
| Page change | parked for 2 s | a cut in one frame, as a digit changes | text | in code |
| Highlights | nothing | the display hangs still in front of the driver and so does its light. The needle is lit alike from all sides, so no glint turns with it | the plate's one light | settled 2026-12-22 |
| Start-up | the first race start the dash sees | once, under 1 s: the needles rise from 0 to the live value on their own spring. No full sweep, since no picture of the car shows one. Gear and speed are live from the first frame | code | proposal for the board's motion notes |
| Return from a pause | a gap over 0.09 s | needles and gear jump to their values | code | in code |

## Reuse

- `common::GearGlyph`, `common::face_light`, `common::label` (`logo_zone`) and `housing.rs` are in use. `common::VirtualLight` is not: the light on the metal stands still.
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
