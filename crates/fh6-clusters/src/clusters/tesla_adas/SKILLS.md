# TeslaAdas: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| References | the built-in browser, web search, `automotive-hardware-parity` | R1, R2 and the v14 photo, addresses in [TASK.md](TASK.md); Tesla's pages open in the browser, a plain fetch gets a 403. Measure with `visual-review probe` and `crop --zoom 4` |
| Board | `penpot` MCP on one writer, `kit-and-prebuild-reuse-gate`, `driver-glance-and-motion-audit` | The camera first, as an SVG drawn by `visual-review render-svg`. Then real display, board and render on one sheet: cockpit, hood and compact, the four rev states, the three limiter settings |
| Night plate | `comfyui-hero-textures` | A new surround: one soft glow that fades, no lamp rows, no signs. The old plate stripes the glass and has smears and false signs; it leaves the runtime folder (F38) |
| Cars and road | `film-grade-hardware`, `blender-hero-assets` | The table below, as one run and one row to Asset check |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs`, `scene.rs` and a new `revline.rs` that holds numbers only, no `Painter`; keep every Japanese character inside `JP_TEXT` |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` | Light outside the envelope in redline and drift; hood labels under 0.20; `flash` in all three limiter settings |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | Run by orch-sci-fi |

## Blender plan

Recipe [tesla_adas.rs](../../../../../tools/asset-forge/src/recipes/tesla_adas.rs). It builds its own cars, materials and lights and uses nothing of the hero library (F39). Change three things first: the even world of 0.30, the AgX view at -0.7 stops, the 8-bit beauty pass. Use a dark world, the Standard view at -3 stops or lower, 16 bits, twice the drawn size, then `img::box_down`. The camera comes from the board.

At 102 px wide the driving car has 52 px a metre, so a 10 mm gap is half a pixel: outline, black glass, lamp bar and one light on the boot lid carry it. The detail shows in the parked view, which R2 draws at 41% of the panel's width. Parts from the road up:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Road surface | flat dark ground, no gloss; grain only if R0 keeps it | one pool of light that dies before the frame's edge; the ground is 0.011 in R1 and 0.035 to 0.046 in the v14 photo | none, or fine asphalt height | live drawing; 0.0006 beside the car, rings in the falloff | no ring, no rectangle, no dark disc that stops short of the lines (F25, F26) |
| Contact shadow | none | four tight dark patches under the tyres, fainter under the sill | none | live, `contact_shadow` | no light under a tyre |
| Tyres and wheels | rubber: `mat::matte`, rough 0.8; a dark rim with open spokes in place of the closed aero cover | the edge of each spoke catches the strip, as in R2 and the v14 photo | none | shipped; hardly show | the spokes can be counted in the parked view |
| Arches, sill, bumper | black `mat::matte`; the arch has a rolled lip | the lip takes one hairline; the bumper is darker than the boot lid (0.23 against 1.0 in R1) | none | shipped as a plain cut-out | the lip shows as a line in the parked view |
| Own car, paint | one neutral pale paint in two lobes, which the code tints in the brand colour, with a mask of the painted parts so that glass, tyres and lamps keep their own (proposal); start from the film's white ceramic: colour .95 .94 .91, metallic .55, rough .40, clear coat 1 at .05 | two `Light::strip` that end on the shoulder and on the boot lid; dark sides | none | shipped, reads as grey clay (F20): boot lid 0.429 to 0.457 | the boot lid's p95 is at least twice its p5 and you can name the strip, in the palest and in the darkest brand colour |
| Shut lines, ducktail | a gap with two rounded lips, black inside | each lip takes a hairline of light | none | drawn in the paint's shader, 10 mm wide | parked: a dark line between two light ones; driving: nothing |
| Own car, glass | windscreen, roof and rear window as one black shape: `mat::glass`, dark, over a dim cabin | one soft sky that fades along the roof, as in R2 | the new surround | shipped; reads as wood, from `night_card`'s lamp rows | no bar can be counted; the roof bar reads through the glass |
| Mirrors | housing in body colour on a black stalk | the strip on the top edge only | none | balls on nothing (F21) | each mirror has a stalk |
| Tail lamps | smoked lens over a lit core: `mat::led_cap` under `mat::glass` | red on the bumper, and on the road behind the car as in the v14 photo; no red while cruising (F27) | none | a flat orange-red bar | depth at 3x; on the brake clearly brighter and a new shape |
| Number plate | white sheet with green blocks, yellow on the kei box, no readable number | lit by the scene only | none | shipped | reads as a plate, not as a lamp |
| Parked view | the same car from R2's angle, three-quarter front | strips over it and beside it | none | shipped, same clay paint | black roof, open spokes, at most as bright as the speed |
| Traffic | plain grey matte, real proportions; a kei box is at most 3.4 x 1.48 x 2.0 m | the same rig, dimmer | none | shipped; 0.48, brighter than your car; drawn 1.4 times larger than rendered | sharp at its drawn size; at most a third as bright as your car |

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Lane paint and posts | speed x time | exact distance; 20 m period, posts every 50 m. From 134 mph a dash passes three times a second: at 0.33 each pass counts as a flash, under 0.10 none does (computed) | kit | built; seams show between the pieces of a lane line at 3x |
| Zoom | speed; the game sends no road type | Tesla's manual: the scene zooms with the road type. Here change the focal length only, so the baked pictures keep their angle; range and time are set on the board | `SceneGeom::camera` | not built, proposal |
| Road bend | lateral G over speed squared | smoothed 0.18 s, speed floor 3 m/s | kit | built |
| Own car's yaw | body slip | smoothed 0.10 s; 11 renders 8 degrees apart, ±40; cross-fade the two nearest by their weights | sprite | built with the nearest only, so it steps (F35) |
| Own car's tint | the driven car's brand, `assets/car_brands/car_brands.json` | changes with the car, on one frame | the paint layer of the sprite | to build; ruled on 2026-12-22 |
| Brake lamp | brake over 5% | on on its own frame, off by a 25 ms decay, inside the 50 ms that token `shiftLights` allows | added light | built with a 0.08 s fade both ways |
| Slow-down dashes | braking, distance | smoothed 0.12 s, fade 0.20 s; 2.5 m period: blur from 84 mph, a solid line before 168 mph at 60 Hz (IM5) | kit | built without the blur; shown in no review state |
| Stop bar and its text | v² / (2 x the braking) | floor 2 m/s², up to 80 m | kit and Noto Sans JP | built; shown in no review state (F16) |
| Nose dive on the brake | long G | the brief's 4 degrees lift the tail about 10 px at half today's size (computed) | needs pitch renders | not built; R0 decides whether to drop it (F37) |
| Upshift wake | gear up | 250 ms up the path, alpha only, off with reduced flash | kit | not built (F37) |
| Path | driving line, braking cue | smoothed 0.25 s and 0.10 s | kit, blue to amber | built; sign and scale not proven in the game |
| Power line | power over the highest seen | token fast spring | round-capped line | built |
| Rev line | raw rpm | light has no inertia: no spring; solid to the shift point, dotted from there; the gate on the exact frame of `shift_rpm` | `Shape::Line` with `Cap::Round`, as in `draw_power` | to build; replaces the pills |
| Limiter dots | `on_limiter`, `limiter_style` | 10 Hz with a fifth of the light left in the dark half, a 2 Hz breath, or steady; at most 42 px with their glow | the end of the same line | to build, after PR 177 |
| Glow under the car | shift stages | steady from the shift point on; a tight band along the sills, as the blue one in the v14 photo | sprite, tinted | built; too large and too violet at the limiter (F24) |
| G ball, peak trace | G as filtered in `Signals` | the shared G-meter; the peak holds until the engine changes | kit | built |
| Rpm and power figures | raw values | held to steps of 50 rpm, 1.5 steps; power 4 | text | built; the G figure's last digit still flickers (F34) |
| Parked view | speed | in under 0.5 m/s, out over 1.5, fade 0.12 s; the parked car goes out first, then the road comes in | sprite | built; both are see-through at once (F33) |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `GBall`, `LimiterCue`, `label::logo_zone`, and `ShiftLights::update_split` for the states even after the pills are gone. Not `common::tach::TachBar`: its 45 segments are another row of pills.
- `common/adas_road.rs` for the lane constants shared with the family.
- `fh6_kit`: `Shape::Dome` is the one shape that dithers its falloff, so try it for the road's pool of light (F26). `mesh.rs` can draw a real model, if sprites cannot carry the yaw and the dive; its cost has to fit 0.5 ms.
- Hero library: `mat::glass`, `mat::led_cap`, `mat::matte`, `mat::polished`, `Light::strip`, `img::box_down`. It has no car paint and no tyre rubber, and `Frame::persp` has no lens shift, so keep the recipe's `chase_cam`.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters tesla_adas
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters tesla_adas build --set tesla_adas
cargo run --release -p preview-export -- --cluster TeslaAdas --out D:\FH6\dashes\tesla_adas\renders\<date>_<label>
cargo run --release -p visual-review -- stretch <render folder>\TeslaAdas\03_redline_strobe.png
```

These three use the CPU only and need no lane or build (`%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe`):

```
visual-review render-svg <board>.svg --guide --dash tesla_adas
visual-review probe <picture>.png --region <x>,<y>,<w>,<h>
visual-review sheet <R1>.png <render>.png --labels "real|ours" --out <sheet>.png
```

## Gaps

- The kit cannot paint an image in perspective, so road text and a road texture are drawn as text or strips.
- `preview-export` has no state for a wet road, a kerb, a race or the stop bar.
- No driving line, kerb, puddle or lap value has been checked against a real capture.
- R1 and R2 are drawings in a manual, and the v14 photo is a Model Y's centre screen. No photo of the driver display itself is on file, so its true brightness is not known.
