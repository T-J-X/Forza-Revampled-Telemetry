# MclarenSlimDisplay: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Sport relief at native resolution, 23 December

The body in `instruments.rs` has 104 by 242 cells before cutting. Use the glass profile for both its height and the canopy seam. Intersect the painted boundaries once on each shared edge. At the lamp tip choose the diagonal from the material at the centre of the face. A single cut through four alternating corners folds the surface.

Run the McLaren tests, then check both `binnacle` and `binnacle_rim` with all three lights. The mesh test checks winding and area, the original 692 perimeter edges, the Euler characteristic of a disc, and the three trim profiles. Check the 5,760 by 2,240 centre render beside the untouched 1544b499 render. Use native pixels for the lip of the glass and the intake openings. Keep the 4K design board as a separate reference in the Blender scene. Live lettering and readings belong to the kit.

## Adjacent frames and material review, 23 December

The lighting comparison in masters/v42/studio1/film uses the earlier shell. The wider source softened the reflection but the projected car and the lower return still lack relief. Inspect studio2/film at 1:1 before transferring a setup. Preserve the independent fitted seat geometry from ac18fab0, then recheck the red emitter against the folded carbon. Compare both cases under identical lighting.

Use boards/v4_2_codex/adjacent58 for the four matched 96 mph pairs. The same drawn needle, speed and engine scale stand in both pictures, which isolates the gear and strip. Run the board preflight with `--before`, `--shift`, `--on` and `--off`. The accepted before-frame proof excludes any gain from the rising wedge. Recheck in motion on the actual hardware.

| View | Changed 4K pixels at 1.5 to 1 or more | Gear contrast just below shift | Pearl contrast across all four phases |
|---|---:|---:|---:|
| Sport | 17,024 | 8.5 | 5.2 |
| Track | 31,936 | 8.5 | 3.8 to 4.0 |
| Folded | 15,232 | 10.3 | 4.8 |
| Compact | 26,016 | 9.0 | 5.0 |

Keep the manufacturer artwork slot completely clear before placing the narrower pearl. Board 406 approves 0.50 for these views. The approved letters stand under FACES.md. Preserve uppercase MPH.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v4.1 | `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate`, then the `penpot` MCP on one writer | Cockpit, hood, slim, compact, the fold's key frames, the logo zone, free roam without lap or tyre values |
| Board check | `fh6-visual-review`, `automotive-hardware-parity` | `visual-review glance` on every state: on the first build labels measured 1.4 to 2.3 (2.5 needed) and the G value 3.5 to 4.3 (4.5 needed) |
| Plates v4 | `film-grade-hardware`, `comfyui-hero-textures`, `blender-hero-assets` | The table below in one batch, the Alcantara first |
| Code | `rust-best-practices`, `rust-testing`, `instrument-motion` | The pointer and the digits first, as types with no `Painter` |
| Verify | `driver-glance-and-motion-audit`, `optical-oled-physics-audit`, `fh6-visual-review` | Limiter, fold, folded state, white bonnet |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Track and folded views, 2026-12-22

Use the film alongside photo 05. The ring plate belongs to the cockpit. Use the film arc for Track, three fixed-colour blocks and one separate end lamp on each hood face. Match the carbon to the window height at one tow per sixteenth. Use a single projected body and switch the readings exactly at 60 degrees. The code still needs the live coverage test in both directions.

In the test projection, measure the front edge in screen pixels relative to the hinge drawing. Clip at y ≥ 199. The shadow covers the last 20 px above the stop. Multiply its strength by the distance the projected bottom extends below 199 divided by 20, clamped to 0–1. At 5° the opacity at y = 189 is about 0.7263. At 24° it is 0.5. At 48°, 59° and 60° it is 1. The intermediate curve is a proposal. The corrected 24° board is the reference for the fade. The older 48° and handover pictures predate that correction.

Run `cargo test --locked -p fh6-clusters --lib mclaren_slim_display` from the root. The slot test checks three fixed rows and the stop every 0.01°. A moving source pixel may still pass behind the stop. Inspect it in motion before accepting the fold.

## Housing comparison, 23 December

Check the assembled polariser and glass against the outside edge of every bare bezel. A centred scale of the black sheet left 0.62 px above Sport, 0.11 px at Track, 0.14 px on the strip and 0.41 px around Compact. Limit the overlap to 69 percent of each local land for the backing and 56 percent for the glass. Sample every second station on the fold and every fourth elsewhere. Read seat-clearance.json in masters/v42. The tightest black margin is 0.316 px on the fold, the glass has 0.442 px. Retain the interpolation test as well as the vertex checks.

The dressed sets are binnacle, track, cowl and compact. The seated versions carry the same stem with _rim appended. They use the same 4096 sections and the last 14 vertices per section. The reveal rises vertically from the back to the satin land. No alpha cut is needed. Use the normal look study for the dressed pieces, rim-look for the seats. Each writes to scratch only. The set without a selection produces both families and the two needles.

The verified drawing is seating361C. Inspect the four *-one.png files, edge.png, readme.md and carbon/sweep.csv. On the folded strip the area above the red light measured 2.9 with carbon and 3.6 with the seat alone. The larger area including both edges gave 2.6 and 2.9. Keep the emitter fixed. Compare that area in both actual keys and check the dimmed car behind each housing choice. Include both sizes of evidence with the request to Lead Design.

## Blender plan

Plates v3.2 (`33e18007`) passed Asset check and stage 4 on 2026-12-16. The direction check of 2026-12-22 found their hardware too dark and too thin to see, and three shapes differ from the real display. This is the plan for v4, from the back to the front; R and h as in [AGENTS.md](AGENTS.md). Put all still parts into one `Scene`, each at its own `z`, so that they shade and mirror each other. The speed box plate goes: the real speed has no box.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| 1. Hood round the screen, cockpit only | black Alcantara over a shell, 0.36 R at the sides, 0.71 R at the top; `mat::leather(..).rough(0.92).set("sheen", 1.0)` on `Part::mesh` | the nap lights along the upper roll and dies into the opening; no gloss | ComfyUI nap of 4096 px through `texture`: this dash's bespoke ComfyUI asset | rows 1 to 3 are the housing, which the v4 sheet leaves to orch-scrim: hand this recipe over. The nap itself is made here, for row 7 | nap and roll beside photo 09, not an even grey |
| 2. Trim over the hood | satin aluminium, `mat::brushed(metal::ALUMINIUM)`, 0.09 R | brightest at the top, gone at the sides | none | with row 1 | it fades; it is no outline |
| 3. Bead on the sill | `mat::polished(metal::CHROME)`, 0.015 R | a hairline glint that ends before the corners | none | with row 1 | broken, not even |
| 4. Ring | rim 1.000 to 0.976 R, `mat::spun(metal::ALUMINIUM)`; black gap; floor 0.971 to 0.844 R, `mat::anodised`; at each 1,000 a wedge seat, 0.047 R wide outside and 0.024 R inside; small triangles at the 500s; the car's START/STOP tab closes the ring at six o'clock (RESEARCH.md 11.11 on the branch) | rim brightest at 12 o'clock; each wedge has one lit edge; the light band lies in a groove | none; grain by `aniso` | new plate: v3.2 is R 128 with a grain nobody can see | grain fans round the rim; wedges read as cuts, not lines |
| 5. Pointer | the spear of AGENTS.md, crowned: `mat::enamel([0.90, 0.90, 0.92])`, 8 light keys | white at every angle, a soft line along the crest; the kit draws its shadow | none | new plate, for the cockpit only: v3.2 is chrome, thick inside, pointing out; lacquer for chrome needs Lead · Design's yes | thick end at the rim, white on all 8 keys |
| 6. Strip cowl | 2x2 twill under gloss: `mat::carbon(4.0).set("floats", 1.0)` for a 64 px window, 4.6 for the 74 px of v4.1, with `coat`; brow 0.5 h and sill 0.08 h on the car (v4.1: 20 and 13 px, and a rail of 20 under the window), window set back 0.2 h, a splayed cheek at each end | one gloss patch on the left shoulder; a thin lit line on the brow's lower lip, dark throat under it | none: a regular twill is geometry, ComfyUI cannot keep it in step | new plate: v3.2 has tows of 2.5 px on a 10 px rim. Tows of 4 px failed on that rim, because one repeat (16 px) did not fit | 14 to 18 tows to the window's height, the diagonal visible on brow and rail, no brickwork |
| 7. Soft edge under the strip | the screen's front edge seen when folded; the hood's material | flat and dark: in photo 05 its median is 0.020 and its p95 0.025 | the hood's nap | to build | a matte band against the gloss above it |
| 8. Hinge | satin gunmetal, `mat::brushed(metal::GUNMETAL).rough(0.55)` | a crown of light on each barrel, a dark gap between two | none | built with 16 knuckles of 72 x 8 px, nine times as long as thick, so it reads as a line with ticks. Make them about 24 px long, in one group at each end | barrels you can count; no 1 px glint |
| 9. Car from above | generic supercar, 0.75 R x 0.39 R: dark body, silver edge light, four wheels; start from `assets/adas/supercar.glb` | rim light all round, the roof darker than the edges | none | today flat outlines from the kit; one sprite | a body, not a rounded box; no maker's marks |
| 10. Fold face | anti-glare glass at four fold angles | broad soft sheen | none | built, shown only while folding. Board v4 proposes the shell's move as a flipbook instead: its free edge has to narrow as in the motion plan | no banding at 12x stretch |
| 11. Drift fan, left panel | nine blades on one pivot, like a hand fan (RESEARCH.md 11.12 on the branch); material to choose at R0 | dimmer than the ring | none | new in v4.1, in place of the G dish that Lead · Design refused | the ring stays the first thing seen |

**Light.** The v3.2 recipe darkened the metals themselves (0.010 to 0.075), so their glints went dark too. Give each part its real metal's colour, lower the exposure (`sc.rig.exposure = -4.5`), push four `Light::soft` at 30 degrees round the plate, and hold the caps with the recipe's `KNEE`: the 20:09 film ruling supersedes the earlier hardware exception. Keep still hardware at p95 0.20 and peak 0.35, with the first trials at -4.5 stops, knee 0.12 and ceiling 0.34. Printed light retains its R0 limit of 0.75 with Face light. The target is photo 05's brow, where the p95 is 6 times the median (0.162 and 0.027).

## Implementation at 22 December 2026

The current recipe supersedes the v3.2 sizes above. The folded carbon uses a 4.75 px pitch and a 76 px glass height. Left and right each carry three 24 px barrels on the Track face. The turned Sport channel extends from radius 211 to 251.1 px. The tab and channel stay in the hardware. Wedges, their red ends and the drift fan are live graphics because the scale follows the engine and the fan follows slip. A separate white spear takes eight light keys. The other four pieces take three each. For the coupe the wheelbase and channels informed a loft with four separate tyres. Check it against the board before accepting it. Material approval is still due.

## Motion plan

From the code at `a9ff648f` and the direction check. Rows marked "proposal" are not in the code.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Unfold | once at the first race start or on a driver request | motor trapezoid with 15% ramps. Welcome 0.60 s, mode change 2.10 s, rigid stops. Reverse at the current angle. | The strip sinks as the front turns toward the driver. At 45 degrees the far end narrows to 0.908 of the join. Gear and speed change panels together at 60 degrees. The lower edge disappears over 20 px. | Motor in use. Projection and handover under test until plate approval |
| Handover of gear and speed to the strip | the fold angle | exact frame at 60 degrees, where the display has half its height; never both, never neither | text on the strip | v4.2, tested in the two-face projection and drawing commands. Check the live visibility again after glass |
| Hinge glow, ghost sweep of the ring | the same move | only while it moves | kit | built |
| Pointer | `rpm`, `rpm_rate` | token `needle` (0.070 s, ζ 0.75) with `Spring::update_tracking`. The 40 ms filtered rate contributes only in the direction of the actual sample interval. The pointer rests at the kit peak while held. On a shift it moves straight to the reading | sprite, `Painter::rotate_about` | sensor implemented, new artwork due |
| Wake | the pointer's one value | 30 degrees behind it, fading to nothing (photo 09, at idle) | `Shape::arc` with `Gradient::conic` | proposal |
| Ring band | the pointer's one value, `sig.limiter_held` | whole at every rpm: 0.20 ahead of the pointer, 0.45 behind it, full at the shift, about 60% on the limiter and for 0.5 s after it (the kit's hold, PR 183: no timer of our own) | kit | Sport light in dial.rs, pending hardware |
| Rim's end, gear, lamp, cockpit only | `shift_rpm`, `limiter_light_on(limiter_style)` | at the shift the rim's end goes red and the gear white on the frame; the lamp stays dark until the limiter, then strobes in 21 x 36 px | kit | v4.1 |
| Strip fill, cursor, marks | `rpm` against `shift_rpm` | marks on the exact frame; the cursor takes the pointer's value | kit | tested with the shared peak. Confirm on the limiter sequence |
| Sector | `shift_rpm`, `limiter_light_on(limiter_style)` | steps on the frame; `Strobe::LIMITER` with a `StrobeClock` on the limiter only | kit | built |
| Three blocks, approved | `rpm` against `shift_rpm` | green grows from 0.75 to 0.93, red from 0.93 to 1.00, blue comes on at shift. During a hold all three stay at 60% linear light. The separate end lamp measures 26 × 22 on Track and 26 × 18 folded | kit | tested in instruments.rs. Verify against the lit plates |
| Gear | `gear` | changes on the frame. Keep one complete glyph on one face even during the fold | text | no extra entrance, matching the film |
| Speed | `speed` | `TabularSpeed` | text | built |
| Power, boost digits | `power`, `boost`; torque on a car that has shown no boost (RESEARCH.md 11.13 on the branch) |  `Hysteresis`, power 3 hp or 1% | text | held since 1fefef0e |
| Drift fan | `Signals::slip_deg` | the blades spread to the side the car slides to; held at 0 under about 10 mph, where the angle is noise; a mark keeps the best angle of the run | signed blades over the common axle | gauges.rs and lcd.rs. Keep the 80 ms filter from Signals and use 0.65° hysteresis for the digits |
| Pressure or torque and power | boost, power, rpm, peak watts and the pedal | token `needle`. Stop at the target and cancel momentum on reversal. Change instrument with a closed throttle after the car shows boost | mirrored LCD needles | tested at 60, 120 and 144 Hz |
| Throttle and brake | throttle and brake fractions | token `ribbon`, travel from 0 to 1, settle within 0.0001 | opposed bars | tested at all three rates |
| Tyres | one Fahrenheit sample per wheel | 0.65 °C hysteresis after conversion. Hot on the exact frame at or above 100 °C. A lost sample clears just its own number and mark | digits and four lights | tested at the threshold and on recovery |
| Track scale opening | seconds after the view change | measured arc positions at 0, 90, 200, 330 and 450 ms. Side fields from 330 to 500 ms | a changing circular arc, then fields on the same face | tested against the design. Clock to connect after hardware |
| Light on the hardware | `g_lat` | `VirtualLight`, cross-fade of three keys; the pointer between its two nearest of 8 | sprites | built |

## Current build, 2026-12-22

The 720S uses one piece of hardware in each view. Each rolls over the same stack of glass, air and black backing. The cockpit uses Alcantara from the 4096 px master on the upper and lower return. The two hood faces use it below the carbon. The folded face retains carbon across the lower rail, with 2.5 to 3.8 px of the upholstery visible under it through the central 1000 px. The 19 px repeat must fit in the remaining carbon before the satin land. The cockpit centre lies 40 px above the mount. Keep the top of the opening at -315 and the sill at +222 from that mount. The fitted boards place the nearest lit pixel 14 px in from this opening.

The build accepts `--only nap` for the source and `--only look` for the six proofs, including the nine shoulder crops. Each group of renders uses the shared Blender process. The masters go through the same light and finish as the proofs. A material test does not approve a plate.

## Checking the instrument light

First compare the 1:1 part against the film with beside_film.py. On the 5eaaab9a build the median lit pixel on each housing was 0.004. Roughness on its own changed very little. Inspect the eye reflection on the cover and the material change at the rolled corner. The brightest streak needs a soft falloff. Use the original scene in hero-scene for trials. Transfer lighting changes to the Rust recipe for any production keys, including the film finishing curve.

Keep the ruler in output pixels. The small LCD studies use visual-review glance at 960 × 540 with 9 output pixels around each measurement. The earlier masks that scaled the margin down too are excluded. Use full-size stripes for the 60% hold. Isolating the shoulder or the white rail is a diagnostic only. Use the clear black directly above the red block for contrast. Preserve the mask coordinates and reported full-frame scores. See HANDOVER and masters/v42/actual60.

## Reuse

- `fh6_kit::logo::draw` with the shared brand fit and one zone per visible face. The compact uses its own position after the main merge. Use `common::speed::TabularSpeed` and the sampled lap from `readout.rs`.
- `LimiterHold` and `Readout` in `porsche_analog/readout.rs`: private to that dash, so copy the pattern and its tests.
- `fold.rs` is the only motor-driven fold in the project; other dashes may copy its `trapezoid`.
- `tests.rs` holds shift and limiter tests for several cars.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters mclaren_slim_display
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters mclaren_slim_display build --set mclaren_slim_display
cargo run --release -p preview-export -- --cluster MclarenSlimDisplay --out D:\FH6\dashes\mclaren_slim_display\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\MclarenSlimDisplay\sequence --frames 30-41
```

## Gaps

- The real change takes 2.0 to 2.1 s in McLaren’s film at 25 fps. See RESEARCH 11.14. The 0.60 s welcome is the shorter project choice.
- No photo of a lit 765LT strip, and none of the display in Track mode with its shift lights in colour.
- Check the nap from the verified ComfyUI master at 1:1 on both the sill and the cockpit roll.
- KIT GAP: nothing in the kit bends a drawn group in perspective. Placing each group with `fold::project` avoids it.
- LIBRARY GAP: `mat::alcantara` names no `texture` key; `mat::leather` does.
