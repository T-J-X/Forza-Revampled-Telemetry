# RevueltoCorsa: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Recipe and plates | `film-grade-hardware`, `comfyui-hero-textures`, `blender-hero-assets` | The table below, six plates, with the panorama from ComfyUI first. The recipe is written, but has faults that would spoil the render: repair it first |
| Board v3.3 | `penpot` MCP on one writer, `fh6-hmi-design-rules`, `automotive-hardware-parity` | Everything open in one round (TASK.md, item 2), drawn by a copy of `gen_v3.mjs` |
| Code | `rust-best-practices`, `instrument-motion`, `kit-and-prebuild-reuse-gate` | `mod.rs` is a scaffold today |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Both looks, a held shift, a held limiter, the top gear |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/revuelto_corsa.rs` on the branch: one plate per look over the whole envelope, 192 samples, three light keys, 2 px per screen px. Written, not rendered. The parts stand in the order of their layers, from the floor up. "Written" below means that the part is in the recipe.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Window outline | nothing outside it, `#000000` | sides that lean 8 degrees, cut bottom corners; the floor sinks into black at the edge, no bright rim | none | missing: floor and tiles fill the whole 1440 x 560 box | no straight edge of the box shows in any corner |
| Floor, the web under the tiles | dark 2 x 2 twill, 4 px: `mat::carbon(4.0)` | in shadow, darker than any tile | none | written | a dark ground, no moire |
| Hex tiles | forged carbon, dark resin 0.004 to flake 0.20, clear coat at roughness 0.06: `mat::forged` on a `Part::mesh`. The car's own tiles are plain satin grey; forged is the ruling | light that rises to the sides: outer tiles about 0.15, the middle of each wing 0.05, beside the dial 0.01 (`ref_05`; the board has 0.04 almost everywhere). Each top tilts with the bowl (about 11 degrees at the rim), 3 px high, chamfered; a raking key that reaches flakes of different directions | shared forged carbon v3b, layout and direction map, one repeat in 700 px | written; the projection is wrong (2 below) | several flakes in one tile, no two neighbours alike; the gap about a third of the pitch at rim and centre, never over two fifths; beside `01-forged-carbon-G04083.png` |
| Light-guide channels | polished black chrome, 12 px wide: `mat::polished` | a thin lit lip on the light's side, black inside; one groove per side with rounded elbows | none | written; the elbows are butt joints (3 below) | the rod sits in a groove with a visible wall, no notch at an elbow |
| Guide rods | clear acrylic, 7 px, unlit: `mat::led_cap` with glow 0 | one fine line along the round top, rounded ends | none | written | reads as a clear rod when dark, not as a grey stripe |
| Slots for THR, BRK, tyres, power | piano black in a 2 px black-chrome lip | one soft reflection, from the ComfyUI panorama | none | written, without the panorama; THR and BRK get the lean of the window after v3.3 | glass under a lip, not a flat bar |
| G ring | polished gunmetal, radius 56, Corsa only | a lit lip | none | written | a ring with a wall |
| Strada dial | piano-black face, radius 262, in a black-chrome ring; two side wells, radius 118 | a chamfer on the ring, a shadow on the face | none | written; the fade eats the ring (1 below) | the face lies below its ring; the ring is as clear at 3 and 9 o'clock as at 12 |
| Mode rotors | as on the car (`ref_05`): satin ring with six lugs and one grip tab at the top, dark hexagonal cap: `Part::extrude` on an `Outline` of your own, bevelled; radius 96 (Corsa), 78 (Strada) | light on each lug, a fan of light on the cap | none | written as a knurled gunmetal ring with a spun round cap: change it ([TASK.md](TASK.md), item 1) | depth and a wall, not drawn ticks |

Before the render, in the recipe:
1. **`fade_centre` dims every pixel of the plate,** although its comment says that it spares the hardware. Computed from its constants, the Strada ring and the guides beside it keep 0.2 to 1% of their light at 3 and 9 o'clock, the inner edge of the side wells 13%, the inner side of Corsa's G ring 33%, the left end of its power slot 36% and the crest of its rotors 41%. Mask it with the recipe's own outlines (`band`, `polar`, the slot boxes), so that one scene still holds all parts. Test: the ring at 3 o'clock keeps its light.
2. **`tile_corners` spreads the centres and shrinks the tile.** Put centres and corners through one projection that narrows both toward the rim: at the right of `ref_05` a tile is about 16 px wide and 19 high, where a regular one would be 22 wide. Test: web over pitch at the centre and at the rim.
3. **A guide is one bent rod.** The Strada straights meet the ring at 85 to 92 degrees, and two channels with flat ends leave a notch there. Pass `guide` one polyline per side with a rounded elbow, as in `ref_02`.
4. **Caps.** It checks only the p95 of the static light, over the whole plate. The ruling also asks for highlights of at most 0.35 through a knee, on every key: copy `knee_static` from MclarenSlimDisplay's recipe (branch `claude/dash-mclaren-slim-display`).
5. **The film's light.** Real metal colours with the exposure lowered by 3 stops, in place of darkened metal (the rotor cap is 0.06 today), and four large soft lights round the plate (`Light::soft`), so that every rim and rod has something to mirror.
6. The ledger text it writes still calls the tiles bead-blast graphite.

## Motion plan

There is no code. Every row is a proposal; the springs are named in `data/design_tokens.json`.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Arc or dial fill, and marker | `rpm` | no spring: a lit scale has no inertia. Place from the look's table, never `rpm / end`. For a car with another scale end, the curve t = 0.38u + 0.62u^2.7 (u = rpm / end) meets the eleven Corsa figures within 0.3% of the width (computed). Within 200 rpm of the limiter it rests on the peak: a smaller drop is held for 0.1 s, then sinks at 400 rpm/s (`instrument-motion`, Needle, rule 1), or the marker jumps 10 px at 30 Hz | kit: `Shape::arc` for the fill, `Shape::capsule` for the marker | proposal |
| Frame stages | `rpm` against `shift_rpm` | on at the crossing frame, off 120 rpm lower | kit light in the rods, halo, body and core; plates stay still | proposal |
| Crown and gear flood | `shift_rpm`, off with `no_shift_cue` | on at the exact frame, no spring | kit | proposal |
| Keystone | `on_limiter`; its dark gate reads `sig.limiter_held`, which lasts 0.5 s longer (PR 183) | 10 Hz, 3 frames on and 3 off, lit on the first; with reduced flash a 2 Hz breath, 40% deep; simply lit in the Steady style (PR 177) | `Strobe::LIMITER` with a `StrobeClock` | proposal |
| Gear and its neighbours | `gear` | whole on its first frame, 24 px out at 1.12 scale, then `fast` (0.168 s); the row moves one step with it | outline text | proposal |
| Speed, power, G digits | `speed`, `power`, `g_lat`, `g_long` | `Hysteresis` on the raw value: speed 0.6, power 3 hp or 1%; the G figure is the readout of `common::gball` | text | proposal |
| Power arc | `power` | `Smoothed` over 0.10 s | kit, cyan | proposal |
| THR and BRK bars | `throttle`, `brake` | the raw value: a pedal is not smoothed | kit light in the slot | proposal |
| Tyre bars | `tyre_temp`, front and rear | `Smoothed` over 0.5 s (a guess); amber on the exact frame of the hot step, no flash; its temperature is not set yet | kit light in the slot | proposal |
| G dot | `g_lat`, `g_long` | the 60 ms that `Signals` already applies; `common::gball` adds the `gBall` spring, so check its lag first | kit | proposal |
| Ring of names on the left rotor | the look chosen in the OSD | one step of 58 degrees brings the new name to 12 o'clock, critically damped over 0.20 s (a guess: no source times it). The metal stands still | letters placed one by one with `Painter::rotate_about` | content ruled on 2026-12-22; the motion is a proposal |
| Axle split on the right rotor | front against rear tyre slip ratio on an AWD car, marked MODEL (RESEARCH.md section 5, item 2) | not chosen yet: slip jumps with every wheelspin, so it needs a spring and a hold | kit light on the rotor, white | content ruled on 2026-12-22; to draw on v3.3 |
| Light on the hardware | `g_lat` | -135 degrees and up to 25 more at 1.5 g, critically damped over 0.150 s | plates, cross-fade of the three keys | proposal |
| Greeting | first frame shown | tiles fade in from the rim in 400 ms, the arms draw to the crown in 300 ms and empty again; no flash | kit over the plates | proposal |

## Reuse

- `common::gball`, `common::speed`, `common::signed_bar`, `common::shift` (its latch only), `common::label` for the logo zone. Not `common::tach::TachArc`: it spaces its scale evenly (`angle_at`).
- `tests.rs` on MclarenSlimDisplay's branch tests the shift and limiter for several cars: copy the pattern.
- `assets/clusters/revuelto_corsa/prebuild/` holds an older forged carbon. The recipe does not use it.

## Commands

Run each through its lane (shared rules).

```
cargo test -p asset-forge revuelto_corsa
cargo test -p fh6-clusters revuelto_corsa
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters revuelto_corsa build --set revuelto_corsa
cargo run --release -p preview-export -- --cluster RevueltoCorsa --out D:\FH6\dashes\revuelto_corsa\renders\<date>_<label>
```

## Gaps

- The kit's `TextStyle` has a fill and a synthetic weight, no stroke. The outlined gear needs a stroke style (a request to the coordinator), or a dark thinner numeral drawn over a red one.
- The kit has no text along a ring, and the names on the rotors stand on one.
- The set has no ComfyUI asset yet: the tiles use the scrim's shared carbon, which is computed (`fc3.py`). The panorama that Lead · Design named on 2026-12-22 is not made, and the recipe loads none.
- No source times the real screen's start-up or mode change (RESEARCH.md section 1a, row 17). Lamborghini's own pages still answer 404 or redirect (tried again on 2026-12-22).
