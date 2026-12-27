# KoenigseggGyro: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Twill | `comfyui-hero-textures`, `film-grade-hardware` | The first master of seed 52011 was damaged by our own seam pass. It is made again from a new computed weave, in which every tow has its own tone and fibre; 8 px tows |
| Recess, frame, lip, ring, glass, G-meter | `film-grade-hardware` (FG1 to FG12), `blender-hero-assets` | The table below; the bar is `03-black-titanium-G04621.png` beside photos 02 and 03 |
| Compact layout | `automotive-hardware-parity`, `fh6-hmi-design-rules` | Board v5c has R0. In code (`geom::COMPACT`): the display at 1.37 times without its frame, the chevrons beside the gear. `draw` takes it when the host sets `layout.compact`; the dash's row in `binnacle.rs` says in which openings |
| Movers and their tests | `instrument-motion` (IM1 and up), `rust-testing` | One file with no `Painter`, tested at 60, 120 and 144 Hz |
| Direction check | `fh6-visual-review`, the cold reviewer, `design:design-critique` | Against the freeze list for v5b, in both orders |
| Verify | `instrument-motion`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | A steering sweep from lock to lock, a held limiter, the live bench |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`. Four sprites (frame, ring, meter, pendulum), each cropped to its part and rendered at twice its size; one studio for all, each sprite with its own light levels (`LEVELS`); exposure -3 stops, light rolled off from 0.28 to 0.72, and the metal then developed about one stop darker (`develop`: frame 0.50, airbag's ring 0.415, G-meter 0.40, its bar 0.70, the lime face not at all; Orchestrator · Hypercar 2026-12-22 20:11 UTC); `--only look` renders each sprite once in the rest light. A file `levels.txt` in its scratch folder brings other light levels for a look test. What five look tests on 2026-12-22 taught: at a roughness of 0.10 metal smears the window it mirrors, so the metals are mirrors now (0.05 to 0.09); a reflection that starts in a point needs a window of slats that begins beside the cluster; a level crown mirrors straight up, so what hangs there decides how grey it is. And of the second round, the same day: a strip of one even light reads as grey paint, so along every strip the light runs up to one brightest place and dies away, with many short lamps, each at its own level (`hang_run`, `edge_lamps`); of two lamps in one plane a mirror shows only the first, so the sunlit half of the left window hangs 12 px nearer.

Deepest part first. "Rendered" means: in the final plates of 2026-12-22, measured beside its photo; the verdicts stand in `HANDOVER.md`.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Recess floor | gloss carbon: `mat::forged` with its `direction` map under a clear `coat` | single tows flash beside black ones: the tows across lean to one narrow lamp over the driver, one in seven falls out of line; they flash beside the ring's shoulders and go dark towards the outer corners (`lie::BOW`), and under the ledge | ComfyUI twill, seed 52011, 8 px tows (`TOW_PX`); every stretch of a tow shows one of four rolls of the tile (`ROLLS`), so no piece comes twice | rendered; the brightest twentieth is 9 to 16 times the middle (photo 03: 5 to 13) | each visible tow is 16 x 8 px and each row starts one tow further on; a chequerboard is a plain weave |
| Case, legs and flanks | real chrome, the ring's own, with the exposure lowered (Lead · Design, 2026-12-22); roughness 0.05; flanks 48 px wide | a long reflection down each flank, left and right different: brightest at about mid height, less than half of that at both ends (photo 01; `LEFT_RUN`, `RIGHT_RUN`); no closed foot, no post | none | rendered; the lit bands are 20 px wide on the left and 26 on the right (photo 03: 15 to 20 and 25 to 34) | flank and ring read as one metal in one light, as on photo 03 |
| Crown | the same metal, bowed at radius 1800 px, 61 px high in the middle and 28 at the corners | dark, because it mirrors the dark roof (Lead · Design, 2026-12-22); only its outer edge carries a light, brightest a little left of the middle, a third of that at both corners, one dark break on the right (photo 01; `EDGE`); the face fades 2.3 times towards the lip (photo 03: about 2.5) | none | rendered | the face has no step and no patch in it; on 2026-12-16 it was one flat grey |
| Lip | the same metal, 11 px, four sloped sides that meet in a mitre | four tones; a bright spark at each mitre; thin lines that swell and break, one white dash right of the middle | none | rendered; its mesh needs points all along a side: with one facet a side it stayed dark | the four sides can be told apart |
| Step to the glass | matt black, 1.6 px | none: it is the line that sets the glass below the lip | none | rendered | unbroken all round |
| Lit screen | `mat::emissive` shapes for band, tiles and cells, in the scene only; the live screen covers them | tints lip and ring violet where its light falls | none | live in the kit, because the palette and the gauges change it: on the airbag's ring only, with the new `hardware.rs` | violet on the ring's shoulder, none on the crown |
| Cover glass | not rendered | one soft window, live in the kit (`glass.rs`): it comes in beside the lip's own light (x 128 to 246), leans to the lower left, 0.024 at most, and is gone above the trip figures. The frame's shadow on the upper and left edge | none | live since board v5e (2026-12-22) | no light on the glass that the frame does not show |
| Hub ring | the same chrome, `Part::lathe`: bead, step, broad band, lip, then the airbag's leather; each band its own roughness | bands of light that break along the curve, with two crisp dark bars (photo 02); the leather is opaque and goes black towards the floor; its contact shadow in its own alpha, because the frame moves under it | none | rendered | the nearest part; no step or bead along the curve |
| G-meter arm and case | dark, deep, seen to the right and below; it stands still behind the frame | an edge light only | none | rendered | beside photo 02 |
| G-meter ring | polished and smooth, two halves that meet in a dark step at 3 and at 9 o'clock; the lower half deeper, a ridge at 6 | a wide bright band above, a dark well inside | none | rendered (`Rim`), measured off photo 02 at 5x | beside photo 02 at 5x |
| G-meter face | satin lime, dished; the board's paint, hue 82 to 84 | 0.27 at the upper left to 0.10 at the lower right: a grade over the finished sprite (`lime_grade`; Lead · Design, 2026-12-22 17:00 UTC) | none | rendered | fresh lacquer, not olive; p95 at most 0.28 on all three keys |
| Bar, needle and cap | a polished bar across the whole face, 0.13 of its diameter wide; a black hair line at right angles, its small heads at 0.65 to 0.88 of the radius | upper half bright, lower half dark; five renders with the room turned back (`TURNS`), so the light stays put | none | rendered | the highlight stays on the light's side when the bar hangs at 45 degrees |

**Not in Blender: the name in the crown.** It is the driver's own, so the kit writes it, inside the frame's rotation: cap 20 px at y -228, dark letters with a thin bright edge on the side away from the light. Baked letters would show one name to everybody.

## Motion plan

As the skill `instrument-motion` asks (IM1). The code is [motion.rs](motion.rs): one value per part and frame, no clock but the limiter light's (`StrobeClock`), no `Painter`; its tests step 60, 120 and 144 Hz. Positions are px round the pivot, the middle of the band. "Built" means built and tested on board v5's geometry.

| Part | Fixed to | Driven by | Model and constants | Drawn | Status |
|---|---|---|---|---|---|
| Frame, screen, lime circle, shields, four corner gauges | one piece, turning round the pivot | `steer` | `4 x tanh(steer / 40)` degrees (orch-hypercar, 2026-12-22), critically damped at 12 rad/s (`FRAME_SPRING`) | frame sprite in three light keys, the rest live, all by one angle | built; no review state steers |
| Core: rev ring, POWER and BOOST, gear, band, logo, trip, speed; the hub ring below | the car's body | nothing | no spring and no correction: never inside the frame's rotation | live; the hub ring a sprite over the frame | built |
| Light on the frame | the room | lateral G, less the tilt | the windows turn 3 degrees (`SLIDE`) for 25 of light: blend at `0.12 x light angle - tilt`, held at 3 degrees; tested at -4 and +4. Along the straight sides the light runs (74 px on the flanks, 145 on the left lip, 86 on the outer edges for one step), along the crown's edge it turns 1.55 degrees | three renders cross-faded; the sides and the crown's edge drawn once more with each render moved to the light's place (`mirrored.rs`) | built |
| Light on ring and G-meter | the room | lateral G | `VirtualLight`: -135 degrees, up to 25 either way, 0.150 s. The windows in the ring turn 2.4 degrees for one step | three renders cross-faded; the ring's windows drawn once more, turned to the light's place (`mirrored.rs`) | built |
| G-meter's bar, needle and cap with their shadow | the G-meter's axis at (-500, 0) | lateral G | minus atan of the G, 70 degrees at most; 0.5 s, damping 0.6 (`PENDULUM_SPRING`), so one overshoot of 9.5%. **A guess**: no source gives the damping (`RESEARCH.md` 4.3) | five renders at -70, -35, 0, 35 and 70 degrees, the two nearest cross-faded; the shadow live | built |
| Rev cells | the ring | rpm, `limiter_held` | none, light has no inertia; the leading cell fills in part; at the peak through a limiter bounce (`light_rpm`); lit cells at 0.50 while the limiter holds, so the shift stays the brightest moment | live | built |
| Shift arrows | the band | rpm, shift point | fill from the tail over the last 8% before the shift point, whole at it, no attack | live | built |
| Arrow heads | the arrows | `on_limiter`, limiter style | Strobe 10 Hz, its first frame a change: heads the shift has lit go dark first, dark ones (top gear) light up first; the dark half keeps a fifth; Breath 2 Hz, 40% deep, from its top; Steady. The only parts that strobe | live | built |
| Rim of the band's noses | the band | `limiter_held` | one steady rise, 0.6 of the lime | live | built |
| Chevrons | the core | shift point | none: whole at once and out on the frame the revs fall (RL10); dark in top gear when the host says so | live | built |
| POWER, BOOST | the ring | power, boost | `Smoothed` 0.10 s against the most the car has shown while driving: POWER's peak is the shared trip's, BOOST's the dash's own; both start again when `car_ordinal` changes | live | built |
| Throttle, brake and G cells | the corner gauges | their raw values | none; between two cells they share one cell's light | live | built |
| Digits | their cells | rpm, speed | hysteresis 0.8 % of the limiter (60 rpm at least) and 0.6 (`common::SpeedReadout`). While the engine bounces off its limiter under power the revs rest on their highest value, and a lift, an upshift or the end of the hold lets them go on its frame (`figure_rpm`; RL13, note on rev figures) | live | built |
| Gear | the ring | gear | `HeroGear`: whole on its first frame, token `fast` | live | built |

Start-up: none. The first frame, a race start and a gap of 0.09 s or more snap every part to the telemetry. Idle: nothing moves, and `Motion::moving` is false.

## Reuse

- `common::{HeroGear, SpeedReadout, VirtualLight}` and `common::label::{logo_zone, LogoVariant}`, in use. A mark is at most 220 x 44 px there; ours are 206 px long or 37 px tall, in a zone that is larger by the pictures' own margin (29 px of 1024 a side). A Koenigsegg's lettering is cut out of `koenigsegg_dial.png` by `screen::draw_maker`.
- `porsche_analog/hardware.rs` for the fade between renders of a turning part; `valkyrie_lmp1/mod.rs` for `POWER_TAU` and the reset on a new car.
- The first twill master in `D:\FH6\dashes\koenigsegg_gyro\masters\comfyui\` is damaged (noise from the old seam pass): do not use it.
- `img::cap_highlights`, then `img::box_down`, for the light's roll-off and the size (`tools/asset-forge/src/img.rs`).
- **A light that travels must not fade over.** Two renders mixed in place show the same window twice, once faintly where it was. Where the metal is straight or round, `mirrored.rs` moves both renders to one place first; how far the light goes is read off the renders (best match row by row, what is left over under 0.005 of up to 0.08). A new render of the frame or the ring needs these numbers read again. The upper and the right lip and the G-meter still fade: their lights are too soft to show twice, stay put or change shape. Where a light runs off the end of a side, give it the distance that takes it all the way off: one that is too short leaves a step where the second render sets in (look 8, the left lip).
- **Without the outside frame** (`housing::shown` is false) `draw_rim` shows the frame's own picture through one rounded rectangle, 15 px outside the glass (`RIM`): the lip, the groove and the thin edge beyond it. The kit's clip cannot turn with the wheel, but a shape filled with a picture can. Of the running lights only the left lip's lies inside it.
- **The fade at the floor** is level also when the frame leans, so it cannot be baked into the frame's sprite: at 4 degrees it would sit 26 px off at the flanks. `draw_frame` sets the upright `Painter::clip` before the rotation and lays a black gradient over the feet from y 258 to 285, level as well.
- **GPU.** p99 0.251 ms in the full layout, 0.186 in the compact one, 0.202 without the outside frame (4d60f605, 2026-12-23, budget 0.5); before the cover glass and the running light 0.190 and 0.181. Build 1 took 0.473 with 1.67 million px of sprites for each light; today's four have 0.59 million.

## Commands

Run each through its lane (shared rules). `camera_sync` steers from lock to lock at 0.64 Hz with 2.5 g; `bmw_m4_cs` gives 2.5 degrees of tilt.

```
cargo test -p fh6-clusters koenigsegg_gyro
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro
cargo run --release -p preview-export -- --cluster KoenigseggGyro --out D:\FH6\dashes\koenigsegg_gyro\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\KoenigseggGyro\sequence --frames 30-41
cargo run -p mock-udp -- --scenario camera_sync --port 8000 --duration 30
```

## Penpot

Page `07 · KoenigseggGyro` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); the ids of its boards are in [README.md](README.md).

## Gaps

- The review states never steer (`crates/fh6-clusters/src/review.rs`): ask the coordinator for one that does. Until then the tilt shows only live, with `mock-udp` and `tools/stand-in-game`.
- The second trip figure, the distance since the last stop, starts again when a camera change builds the dash anew. The first does not.
- KIT GAP: `Painter::clip` cuts only upright rectangles, so no group of parts can be clipped inside the turned frame. End the lime arcs at x -176.6 and 176.6 with strips of the ground colour.
- LIBRARY GAP: `Part::extrude` has one bevel and one material, so the lip and the crown are meshes made by hand; there is no pass for a shadow alone.
- Roll and pitch are 0 in the golden packets, so nothing on this dash uses them.
