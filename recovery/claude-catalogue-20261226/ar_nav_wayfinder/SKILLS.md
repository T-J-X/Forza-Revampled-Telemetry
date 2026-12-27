# ArNavWayfinder: skills, Blender plan and motion plan

What to load at each step still ahead, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board R3.2 | `film-grade-hardware`, `fh6-visual-review`, `driver-glance-and-motion-audit`, the `penpot` MCP on one writer | pictures from the look test's scripts, type and layout from the R3.1 generator; every point of item 1 in `TASK.md` in one round |
| Ground photo | `comfyui-hero-textures` | old tarmac from above with seams, patches and worn wheel tracks; no painted lines, no upscaler; it drives the road's bump and gloss, not its colour |
| Road, kerbs, beads, gate | `film-grade-hardware`, `blender-hero-assets` | the table below; bar: the black-titanium still of the film |
| Code | `rust-best-practices`, `instrument-motion` | camera, memory, gate rule and grain; every mover in a file without a `Painter` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | held limiter over 21 frames or more, top gear, a slide, a hill, hood on a white bonnet, repeated view switches |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | run by orch-apple-vision |

## Blender plan

A view into a road, built in the dash's own camera. From the ground up: the road, two kerbs with a bead each, and the gate. The look test of 2026-12-22 has a first version of every part; sizes are from `body.py` and `look3.json`, the gate's from look test 4 (`body4.py`).

| Part | Material and finish | Edge and light | Made with | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Road, standing | old dark tarmac with a 3 mm bump: grit, seams and patches 0.1 to 2 m large; worn wheel tracks glossier | black except in the light of the kerbs, the gate and the way ahead | `asphalt()`, its bump from the ComfyUI photo | look test: grit and tracks, no seams or patches | beside `ref_01`: seams and patches show in the light |
| Road, running | the same road with `stones`, `grit` and `lane` off | the same light | the same passes once more | new; look test 4's light picture still has stones that stand still | nothing in it shows which way the car goes |
| Kerb, body | black titanium extrusion, 206 x 125 mm: brushed ledge behind the light, 7 mm groove in the top, outer edge rolled at 20 mm | two polished lips of 6 mm that gleam and go dark along the run; p95 .20, max .35 on every key | `kerb_profile()`, `prism()` | look test 3: p95 .32, spots at 1.0 | beside film still 03, at the near end and at the gear end |
| Kerb, light face | frosted acrylic at 45°, 92 mm between the lips, crowned 4 mm, set back behind both | hot in the middle, softer at the lips; levels in `AGENTS.md` | material `pipe` | look test 4, by the chat's own numbers: bare .006, lit .45 at most in cruise, where .04 and .50 are allowed; a 6% ripple left of the LEDs | lit and bare part differ in the blur gate |
| Kerb, near end | cockpit and compact: none, the plain kerb runs on to the bottom corner; hood: the end plate stays ([TASK.md](TASK.md), item 1) | the plain kerb fades out before the envelope ends | a longer run of `prism()`; for the hood the 12 mm plate of the look test | the look test has the plate with three screws in every view | cockpit and compact: no cut edge, no plate, no screw |
| Limiter bead | stepped lens, 31 px, in a machined bezel, 39 px, on a short neck | off: dark rings; on: white-hot, nothing past 42 px | `lathe_y`, material `lens` | look test | two lamps, not two discs |
| Gate, frame | black titanium portal in one piece, 2.4 x 1.0 m, members 0.16 m, corners rounded at 0.30 m | 16 mm polished chamfer; a face that falls from light to dark | `portal()` | look test 4; plates v3: one flat grey, .0153 to .0161 | 158 px wide at 30 m, lintel below the horizon; beside film still 03 |
| Gate, light guide | frosted, 54 mm wide, in a milled slot with black walls, 4 mm under the face | hottest in the middle; its light on both lips and on the road at both feet | a slot in `portal()`'s ring, the guide in it | look test 4 lets it into the face (`body4.py`); v3 stood 15 mm proud | a lit tube in a slot, not a stripe |
| Logo on the road | no part: light in the shape of the car's wordmark, or the name TJX | grain of the road shows in it | `common::label::logo_zone`, drawn with `BlendMode::Add` | look test, Porsche | readable on the dark and on the amber road |
| Far gates, way ahead, sill | drawn light, no hardware | a hot core and a soft edge; strokes of 3 px or more (R1 review) | kit paths | look test | light, not metal |

- **Into the recipe.** The look test is Python on D:, and the repo takes only Rust. Put the parts into `tools/asset-forge/src/recipes/ar_nav_wayfinder.rs` as `Part::mesh` with one material per band (`Mesh.mats`), so that Asset check judges what the repo can rebuild.
- **The hood** has the same kerb at ±4.03 m, and there it keeps its end plate (Lead · Design, 2026-12-22, no. 274). R3.1's rails run there from 16.6 to 33.2 m, where the light face is 12 px wide at the near end, against 22 px in the cockpit (computed, the face alone).
- **Every material on its own strip first**, as in `film-grade-hardware`: the kerb's lips and the gate's chamfer failed on brightness, not on shape.

## Motion plan

The memory, the camera, the revs and the gate rule are written (`road_memory.rs`, `view.rs`, `revs.rs`, `guide.rs`; on the branch with their tests since `b397ab07`, 2026-12-22); nothing is drawn yet. Constants come from R3.1, Lead · Design's answers, `RESEARCH.md` and the computed values in `AGENTS.md`; spring names are the tokens in `data/design_tokens.json`.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Kerb fill | rpm with its rate, idle to limiter | `ribbon` spring, 0.070 s, ζ 0.9, with feed-forward; none for 0.15 s after a gear change; rests on the peak of a limiter bounce; never past the data (`instrument-motion` section 3) | the baked bare face, and on it one four-cornered `Shape::Polygon` a side whose corners come from the camera | look test |
| Its light on the road | the fill's own value and colour, on its frame | none of its own | one picture of the full light, `ImagePaint::tint`, `BlendMode::Add`, cut by `Painter::clip` at the row 2176 / z (hood 2660 / z) of the fill's end | look test: 10 slices |
| Shift look and sill | `shift_rpm`, live | exact frame, steady, no spring | tint of face, light and sill | `revs.rs`; the drawing is left |
| Limiter beads | `on_limiter` | 10 Hz strobe; 2 Hz breath at 40% with reduced flash | the two lenses only | `revs.rs`; the drawing is left |
| Road, standing to running | speed | cross-fade from 1 to 3 m/s, where the near road moves 1 to 3 px a frame (computed) | two baked pictures | new |
| The grain | the car's path: speed, slip angle, frame time | marks at fixed places on the road, each as long as one frame of travel, 0.83 m at 50 m/s and 60 Hz | `Shape::line` between two projected points, `BlendMode::Multiply` over the light, so that it shows only where light falls | look test: a photo tile smeared on the CPU, which the kit cannot draw |
| Swing in a slide | `Signals::slip_deg`, smoothed over 80 ms by the kit | true camera, 25° at most, off below 5 m/s; the road may leave the picture ([TASK.md](TASK.md), item 3); eased in from 5 to 8 m/s (proposal) | yaw of the camera for road, gates and grain | settled 2026-12-22; written in `view.rs` |
| The view itself | position, direction of travel, remembered heights | direction: the last 0.5 m plus curvature x (0.25 m + the distance since); the slope under the car off every height (the memory does it); between packets carried on by speed x time, one packet at most (proposal) | `Camera25`, eye (0, 1.1, 0), no pitch, horizon at y -100, hood -60 | the direction still comes in steps |
| Remembered road | the memory's 200 points, 2 m apart | drawn from the view each frame, no spring | `Camera25::project`, two edges as light on the asphalt | look test |
| Uncharted line | lateral G / max(v, 3)² | full to 1 s of travel, gone at 2 s | `RoadCurve { kappa, tan_beta: 0.0 }`, one line | board draws a whole road: item 1 |
| Gate's size and place | distance along the remembered path | f x 2.4 / z by f x 1.0 / z at every distance; width times the cosine of the road's turn; no spring. The amber light at its foot keeps its smallest width ([TASK.md](TASK.md), item 1) | `Painter::nine_slice`; its insets grow with the post, f x 0.16 / z: 3 px at 95 m, 16 px at 20 m, never under 3 px | true size in `view.rs`; the light is left |
| Gate near the gear, the sill and the car | px to gear and sill; metres to the car | fades within 12 px of the first two (settled), and from 20 m to 12 m of the car (proposal) | opacity of frame, guide and its light on the road | new |
| Passed gate | the car crosses it | lies flat, and the next one rises over 200 ms (`materialize`) | plate squeezed on its base line | board |
| Dashes of a gate seen once | the gate's size | a fixed number a side, so that they grow with it; dashes of 14 px crawl round the frame | short strokes | board, 14 px |
| Target-gear ghost | brake point ahead | shows from max(150 m, 4 s x speed) (proposal); when it merges, the gear's rim flashes one frame at 60%, left out with reduced flash | `HeroGear` tint | the rule is in `guide.rs` |
| Parallax | felt G | 4 px per g near, 0 at the horizon; critically damped at 12 rad/s, token `parallax` | offset per depth | board |
| Lap delta | the memory's times, only while the road is matched; the game's fields once they are checked | held by `Hysteresis`, 5 Hz in `guide.rs` | `TabularSpeed` style digits | board shows it uncharted: item 1 |

## Reuse

- `perspective::Camera25` with its fields set by hand, never `Camera25::adas`; `RoadCurve` with `kappa` from lateral G, because `from_motion` wants the unverified yaw rate; `HeroGear`, `TabularSpeed` and `label::logo_zone` from `common`; kit `Hysteresis`, `StrobeClock`, the blue-noise tile.
- Not `AdasRoad` with its traffic. Not `fh6_core::trail`: it keeps 120 points and no brake data.
- `road_memory.rs` is the path ring that Lightpainter needs too. Offer it as a shared part before a second one is written.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters ar_nav_wayfinder
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters ar_nav_wayfinder build --set ar_nav_wayfinder
cargo run --release -p preview-export -- --cluster ArNavWayfinder --out D:\FH6\dashes\ar_nav_wayfinder\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\ArNavWayfinder\held_sequence --frames 45-71
```

## Gaps

- The review states start with an empty memory, so no gate shows. The goldens need a fixture with two passes, or a pre-roll in the review tool (coordinator).
- KIT GAP: no picture in perspective (`ImagePaint` fills an upright rectangle, `MeshData` has no texture coordinates) and no dashed stroke. The look test's moving photo tile needs the first; a grain of lines does not.
- LIBRARY GAP: `Frame::persp` has a lens and a tilt but no lens shift. The look test sets Blender's `shift_y` itself; the recipe cannot hold this level camera until the library has it (Tools · Blender).
- FG12 of `film-grade-hardware` keeps perspective out of a plate. The R3.2 request says that these plates are rendered through the board's camera, and Lead · Design's four yes name no objection. Quote both in the Asset check row.
