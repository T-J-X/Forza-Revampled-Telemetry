# IsochromaticLoadPath: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board (r3.1 is passed; for a next round) | `fh6-hmi-design-rules`, `fh6-visual-review`, `kit-and-prebuild-reuse-gate`, `driver-glance-and-motion-audit` | The load path below, both layouts in one picture; at idle and in cruise the wing's lines at most 0.50, every other rev part 0.20 |
| Wear map | `comfyui-hero-textures` | Hairline scratches and scribe marks for roughness only, no colour |
| Plate | `film-grade-hardware`, `blender-hero-assets` | Clear plastic, not metal: take its lit edges, true heights and double-size render. In FG3 name the black faces: they are the dark field |
| Code | `rust-best-practices`, `instrument-motion` | Loads, unit maps, wing cells and movers in files without a `Painter`, tests first |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Fringes against digits at 960x540; no shimmer of thin fringes in the sequence |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by orch-psychedelic |

## Blender plan

There is no plate yet. The outline is final: `car.py` of r3.1, passed on 2026-12-22. Look test 1 (`TASK.md`, Now) tried its edge as a thin 8.7 px chamfer: too faint and too even, a drawn double line. Look test 2 tried a solid 33 px thick with flat cuts (6 px at 45 degrees above, 8 px at 35 below) in a tent of even light: bright enough, but a flat cut shows one value all across, so the edge was a grey tube. Look test 3 tried a rolled rim, a satin wall and a foot in a light solved for them: a grey band of 12 px, worse. What works is lamps: strips with soft ends below the sheet (28 to 33 degrees from straight below, one group for each side), a window 24 degrees off the zenith behind, twice the tilt, which the faces mirror at 5% and which also runs through the slab to the front walls, and next to no even light. Render each group as a picture of its own and mix afterwards. **Trap:** a light panorama wraps at its pole, so the camera's straight-down view mixes in half of the brightest row overhead and the black background lights up (3.2 instead of 0). Keep the first and the last row of the panorama black, and read a corner pixel of each picture. One scene, dark field, at least 256 samples, no denoiser, twice its size on screen and box-filtered. The camera is orthographic and tilted 4.3 degrees back, which shows 2.5 px more of a rear wall. Three light keys for lateral G, at -152, -118 and -84 degrees, as the board swings them.

The rig is four `Light::strip` at 12 to 14 degrees round the plate, `hdri` 0 and nothing overhead, as in r2's proof. Not `Rig::hero`: its key at 38 and its skies at 64 and 76 degrees lay a grey veil on flat faces seen from above.

| Part, from the bottom up | Material and finish | Light and edge | Status | Check at 1:1 |
|---|---|---|---|---|
| Body: nose, tub, floor, blades and four tyres in one outline, taken from `car.py` | clear polycarbonate, milled and polished: `mat::glass([0.97, 0.985, 1.0]).rough(0.035).set("ior", 1.585)`; one `Part::extrude`, 33 px thick; wear map for roughness and normal, 3% at most | faces black; a polished chamfer of about 11 px: two lines of 3.75 px at 0.20 with 3.5 px clear between | board, by formula, on a wall of 7 px | one unbroken outline, never a grey tube |
| Tub hoop and sidepods, the inner lines | the same plate, milled steps 3 px high | thinner and dimmer than the outline (board: 0.125), a soft shade on the lower face | board, by formula | you can tell which face is higher |
| Tyre faces | the same plate | black corners; the fringe under the face, not on it | board | a block with depth, not a printed tile |
| Front and rear wing with their endplates | two plates of the same sheet, laid on the body | their edges run on where the body passes under them; a contact shade beside them | board, by formula | you can tell which lies on top |
| Puck: a loading roller seen end-on, 22 px across | hardened steel, `mat::polished`; its end is black in the dark field | a thin rim and a contact shade; a sprite of its own; the face also in the emission pass, white-hot | board, by formula | black metal with a rim, not a hole |
| Second roller, on the trailing edge 31 px inboard | the same steel, a little smaller, never strobes | the same rim and shade | not drawn; asked | the lines on that edge start at a body you can see |

Baked highlights stay at 0.35 or less, their p95 at 0.20 or less.

**The field.** The fringes are always the model's, never painted. The board solves all three shapes on the CPU (`physics.py`, `sheet.py`); that is the reference for the Rust version.

| Shape | Solution | N at run time |
|---|---|---|
| Wing | exact: Flamant under each roller, the rest of the strip as a Fourier integral. Rerun on 2026-12-22: pure bending to 2e-5, shear through the cut 1.0000 of the load | the highest order times one table of (distance from the puck, depth) |
| Tyre | 1 px plane-stress elements, Poisson's ratio 0.37 (to confirm); road and blade press on opposite faces; five pressed spots, up to 27 px from the middle in front and 36 behind | `sqrt((sx - sy)^2 + 4 txy^2) x w / 2.459 x 2.0 x load`. A second solver gives the middle's stress within 7% |
| Body and blades | 2 px elements on the outline, held inside the tub's hoop. Four unit loads on the tyres' outer faces: along and across the car, front and rear; mirrored for the left side. A second solver took 4 s for all four | sum the stresses first, then `sqrt((sx - sy)^2 + 4 txy^2)` times the sheet's constant; loads in quarters of the weight |

- **The sheet's constant: 8 px, not 16.** r3.1 has 16 (`SHEET_ORDERS`, 10:11 UTC). In a corner at 0.58 g of braking that still reads: 4.8 orders, 4.0 px a fringe. At 1 g 70% of the front blade falls under 3 px a fringe and fades to grey, just when it should say the most. With 8 px it has 3.4 orders at 1 g and nothing under 3 px; the rear neck has 2.9 at 0.62 g of drive, and cruise stays under 0.4. [solved 2026-12-22 on r3.1's outline, inside the walls]
- **The wing at the shift.** Black fringes in the plain shift colour average 0.14 over the wing, less than the build-up's 0.21. r3.1 passed with crests that run hot, toward linear (1.0, 0.36, 0.08): the wing averages 0.28 and the shift stays the brightest. Its hue goes from 40 degrees in the dark parts to 56 in the brightest, toward amber. Never mix in ink: half way there the orange is pink (hue 18) and has passed the alarm red (29). From the next board on it is lifted along its own hue (rule G).
- `primary` has a luminance of 0.63: a lamp of 0.317 gives the 0.20 of rest. The board has that at idle, and 0.46 in cruise.
- White light is `led_table`: bands at 455, 530 and 625 nm, 12, 18 and 12 wide, looked up by N. `RESEARCH.md` 4.6 has the flat white.

## Motion plan

The optics have no lag: all smoothing is in the springs (`RESEARCH.md` section 3).

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Puck, and the end of the light | `rpm`, `rpm_rate` | token `ribbon`, 0.070 s, damping 0.9, feed-forward; x from -516 at 0 to +516 at the limiter | sprite and wing cell at one x | board |
| Lines on the wing | the same value over `shift_rpm` | the order law of AGENTS.md; lines enter at both edges and move inward; held from the shift until 2% under it (board note) | two nearest cells, mixed | board |
| Wing light | the same share | `wing_lamp` of r3.1, which climbs from 0.1 of the shift point on, up to 0.66 at the shift | tint | board |
| Shift | `shift_rpm`, `no_shift_cue` | wing, its cut edge and the gear's rim on one frame, no spring | the same cells, tinted hot | board |
| Limiter | `limiter_light_on(limiter_style)` | 10 Hz, lit on frame 1, the dark half black; 2 Hz breath with reduced flash | `StrobeClock` on the puck, 42 px at most with its glow | board |
| Load path in blades and floor | `g_long`, `g_lat` | braking 60/40, drive on the driven axle, `g_lat` times each load; token `fast`, 0.168 s, damping 0.9; dead band 2% (proposal) | own pass | r3.1 |
| Tyre loops | the same | load model of `RESEARCH.md` 4.4 on the same springs, so that tyre and blade move as one | own pass | board |
| Light of tyres and sheet | each load, each grip | tyre 0.20 at the static load, growing to the power 2.4, 0.80 at most; sheet 0.25 at 1.2 units, power 1.7 (r3.1) | level of the pass | board |
| Pressed spot | the same | lean `atan(Ft / Fn)`, at most atan 1.2, eased by tanh to 27 px in front and 36 behind | tables mixed | board |
| Dark brushes | `g_lat` | both plates turn 45 degrees at 1.2 g, token `light`, 0.150 s; tyres only | own pass | board |
| Gear change | `gear` | the puck jumps on the frame; the wing's order runs from 0 to its new value on token `snap`, 0.102 s, so the lines come in again from both edges (proposal) | cells | to draw |
| Light in the plate's edges | `g_lat` | 34 degrees to each side at 1.2 g, 0.150 s | cross-fade of three keys | board |
| Airborne | all suspension under 0.05 for 3 frames | the loops fade out in 0.15 s (board note) | level | field to confirm |
| First light | the first race start | rims in 0.4 s, loads then grow; the digits are live from frame 1 | level | board note |

At a steady load `animating()` is false. After a gap of 0.09 s or more everything snaps.

## Reuse

- `common::HeroGear`, `common::speed::TabularSpeed`, `common::label`; `fh6_kit::{LogoZone, Hysteresis, StrobeClock}`; `assets/glass/blue_noise_128.png` for the field's gradients.
- **The wing needs no shader.** Its picture depends only on the order and the distance from the puck. Bake 57 cells, orders 0 to 3.5 in steps of 1/16, each 72 x 62 px round the puck: 576 x 496 px, one channel, drawn as an `ImagePaint` with a `tint`. The straight part is the cell's left edge, stretched to the endplate. `common::liquid::atlas_cell(8, 8, 57, 1.0, step)` finds the cell; hold `step` at 56, the function wraps.
- **Tyres and sheet need a pass of their own:** ten tyre tables and four sheet maps of three stresses each, and the colour table. `Fluid::step_submit` in `crates/fh6-kit/src/fluid.rs` shows a pass from `Cluster::update`, and `Images::register_view` how to draw its result.

## Commands

```
cargo test -p fh6-clusters isochromatic_load_path
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters isochromatic_load_path build --set isochromatic_load_path
cargo run --release -p preview-export -- --cluster IsochromaticLoadPath --out D:\FH6\dashes\isochromatic_load_path\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\IsochromaticLoadPath\held_sequence --frames 45-71
```

## Gaps

- The kit has no paint that sums images or puts their value through a formula or a colour table. Tyres and sheet need it (TASK item 6).
- The hero beauty pass always denoises (`gpu_cycles(.., denoise=True, ..)` in `tools/asset-forge/src/hero/bpy.rs`), and on black faces that leaves mottle; cutting it away broke r2's outline. Add a switch there, and a dark-field rig; name both in the handover.
- `Part::extrude` has one round bevel and one material. The hero library has no polycarbonate: use the `mat::glass` call above.
- `img::cap_highlights` is on `main` now. `Part::machined` with its `EdgeSpec` is not (PR 197). No tool here solves a stress field: the recipe brings its own conjugate-gradient solver, with no new crate.
- An outline scan under the glance blur has to see black on all sides: cut the frame close under the rear wing and it reads 2.2:1 instead of 2.5:1.
