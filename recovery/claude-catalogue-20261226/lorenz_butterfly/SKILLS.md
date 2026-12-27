# LorenzButterfly: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board round 2 | `fh6-hmi-design-rules`, `instrument-motion`, `driver-glance-and-motion-audit`, `kit-and-prebuild-reuse-gate`; then the `penpot` MCP on one writer | In the generator of round 1b first: shape, light, rings, corners. On the Penpot page once the sheet beside the benchmark holds |
| Model, clock, trail | `rust-best-practices`, `rust-testing`, `instrument-motion` | Files without a `Painter`, tests before any drawing; may start before R0 |
| Room for the rim to mirror | `comfyui-hero-textures` | One dark panorama with a window and a strip lamp; no machines, no letters |
| Pad | `film-grade-hardware`, `blender-hero-assets` | The plan below, both sizes in one render run, FG1 to FG12 with the request |
| First build, direction check | `fh6-visual-review`, `optical-oled-physics-audit` | Crops at 1:1 of a wing beside reference 01 |
| Verify, closing review | `driver-glance-and-motion-audit`, the other three audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Flash audit with the butterfly open, and on limiter bounces |

## Blender plan

The only solid thing on this dash is the pad that carries the gear. The figure, the curve and the eyes are computed live, and no render may stand in for them.

The ring is one `Part::lathe` with a material slot for each band, listed from the outside in. The radii are for the cockpit, and they follow the type: in Jost 600 at a cap of 150 px the digits 1 to 9 reach up to 97 px from the centre, N 107 and 10 126 (measured on the font). So the black is 104 px, and N is set at a cap of 135 px and 10 at 115, because `HeroGear::draw` takes a cap and fits nothing. In the hood: cap 112, black 78 px, N at 100, 10 at 86, and bands of the same width: it is not a scaled copy. An eye never comes nearer than 155 px to the centre in either view, so its light stays off the ring.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Outer roll, 116 to 113 px | black powder coat that runs over the edge | rolls down 3 px to the back; mirrors the side lights and goes dark below | `pad_rim_powder_coat` (computed, seed 330001), made for this | grain exists; the render is missing | no even outline: the brightest 10 degrees are 7 times the darkest |
| Coated face, 113 to 108 px | the same coat, fine soft orange peel | crowned by 1 px, so that the light changes across it | the same | the same | the grain alone tells it from the land |
| Bare land, 108 to 105.5 px | the ring's own aluminium, cut after the coat: `mat::machined_alu`, satin | a crisp edge against the coat. The one part that gleams: at most 0.35, p95 at most 0.20 | none | missing | you can name the window in it, and the glint ends on the ring |
| Inner wall, 105.5 to 104 px | `mat::matte`, black | 8 px deep, so that the gear stands in a well | none | missing | a wall you can see, not a 1 px circle |
| Pad face | no render: `#000000`, drawn live under the numeral | none | none | code | the numeral sits on pure black, and every gear from R to 10 clears the wall by 5 px or more |
| Wing light, left and right | the same ring, lit by a sheet of light where each wing stands, one pass for each | rendered in white and tinted live with the wing's colour, because the palette can change it; faded in with the figure | none | missing, proposal | the rim picks up the wing nearest to it |
| Room | a dark laboratory with one tall window and one narrow strip lamp | what the land mirrors | ComfyUI panorama, 4096 px | missing; it takes the place of the brief's grain plate at 2% (TASK.md, item 3) | the window keeps its straight edges in the land |

Exposure -4.5 with a knee from 0.12 to 0.35, four `Light::soft` round the ring (`film-grade-hardware`, steps 1 and 3), one key at rest and two for the G-swing, `.scaled(2.0)`. The wings are light, so the ring hides them and never throws a shadow on them. The eyes need no sprite: `Painter::glow` draws them, with a sigma that keeps the glow inside 42 px.

## Motion plan

Nothing is in code. The values come from `RESEARCH.md` sections 4 and 7, its check on the orchestrator's branch, the design tokens, and the model run again on 2026-12-22 ("computed").

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Eyes on the curve | rpm against the shift point | closed form from rho; `ribbon` spring, 0.070 s, damping 0.9, with feed-forward and its three rules (`instrument-motion`, section 3). Above the shift point rho stays 28, so a limiter bounce does not move them | a ring of light, 24 px across, 3 px stroke, dark core | proposal |
| The two trails | rho | Runge-Kutta, step 0.005, remainder carried over; 20 units of trail, about 21,500 px long; cut into straight pieces where the chord error reaches 0.3 px: about 1,030 a trail (computed) | `Shape::Line` with `Cap::Butt` in `BlendMode::Add`, core 2 px, one solid colour each, light = model time ÷ length | proposal; measure its CPU time first |
| Head and tail | age along the trail | the newest 0.15 unit is white, or the whole path of this frame if that is longer; behind it the wing's colour at 1 ÷ (1 + age ÷ 2 units) (tried on a small plot only) | the same pieces | proposal |
| Clock | speed; in the shift window the revs | one unit for each 50 m, at least 0.5 unit a second. From rho 24.74 to 28 every rise of 1.94% of the shift rpm owes one unit, 6 in all, paid at up to 128 steps a frame with the rest carried over: 10 frames at most. While the revs hold or creep there: one unit for each 50 engine turns, at most 3 a second. The larger count wins | none | proposal, needs R0; checked against the cars of `shift_sim.rs` (computed) |
| Release | rho rising through 24.74 | each point is set 10 units from its eye in the plane it leaves by. By the shift point each wing then holds 7 loops or more and at least one strand has changed wings, at all 360 angles tried; from 6 units out 59% never change (computed) | a new trail starts; no line joins it to the old one | proposal; needs R0 |
| Catch | a gear change, or rho falling through 24: once each, or it catches its own spiral again | set 7 units from its eye up to rho 14, falling evenly to 3 at rho 20 and above, in the plane in which the eye unwinds, not on the line to the old point. The first loop is 145 to 170 px wide up to rho 14 and about 75 px at rho 20, and settles in a median of 4 to 11 units up to rho 20 (computed); the old trail fades in 300 ms | the same pieces | proposal; the catalog's 0.5 unit shows almost nothing |
| Turn of the figure | lateral G | across = x cos a + y sin a, with a = 12 degrees times the size of the g, held at 1 g; 8 degrees at most in the hood. The reach grows from 412 to 498 px in either corner; the outer wing keeps full light, the other falls to 0.6; `ribbon` spring | projection and light | proposal; the game's sign of the g is not checked on a lap |
| Brightness of the lines | throttle | 0.55 to 1.0 of the cap; the cap is 30% of the gear | kit | on the board only |
| Shift and limiter | `Signals` | on the exact frame. The two cores read `on_limiter`: 10 Hz, or a 2 Hz breath with reduced flash. The dark curve and the stretch beside each eye read `limiter_held`, which the kit holds for 0.5 s: no timer in this dash | `Strobe::LIMITER` with a `StrobeClock` | proposal |
| Light on the ring | lateral G; the figure | the three keys cross-faded by `common::VirtualLight`; the two wing passes follow the figure's brightness | `ImagePaint::tint`, `BlendMode::Add` | proposal |
| After a pause | a gap of 0.09 s or more | springs jump to their target; the missing time is not integrated, and nothing stays owed | none | proposal |

At a steady cruise both points rest and the trail shrinks into the eye: that is right. After a gear change at 100 km/h and rho 10 the spiral lives for about 8 s (4.5 units), so the dash goes quiet only when the driving does.

In the review `sequence` the revs cross the shift window in three frames, 24 to 26. The wings then fill up to frame 33, under the limiter strobe: say so beside the frames.

## Reuse

- Kit: `Shape::Line`, `Painter::glow`, `Spring`, `Strobe`, bloom, `Oklch` for the wing colours. A frame holds 16,384 shapes, and a solid colour takes none of its 2,048 paints.
- `common::HeroGear`, `TabularSpeed`, `ShiftLights::update_split` for the states only, `label` for the logo zone.
- Type: `TypeSet::of(Category::Abstract)` in `common/type_sets.rs`. It lists Jost at 400, so ask `resolve_weight` for 500 or more: 600 for the gear (proposal), 500 for the speed.
- The generator of round 1b already holds the model, the release and a catch at 3 units: port it, do not write it again.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters lorenz_butterfly
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters lorenz_butterfly build --set lorenz_butterfly
cargo run --release -p preview-export -- --cluster LorenzButterfly --out D:\FH6\dashes\lorenz_butterfly\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\LorenzButterfly\sequence --frames 0-59
```

## Gaps

- KIT GAP: no beam stroke. `Shape::Polyline` has one width and round ends, so its pieces show a bead at each joint when they are added; `Shape::Line` does not, but takes one shape a piece, about 2,060 a frame. A stroke with its own light at each point, drawn as the line integral of a round spot, adds up exactly at the joints ([formula](https://m1el.github.io/woscope-how/)). HarmonographDrive's ink curve could use it too.
- LIBRARY GAP: `hero/mat.rs` has no powder coat, and `Rig` knows no room but Blender's `studio.exr`. Write both in the recipe and name them in the handover.
- The dates and page details of the 1963 paper were not read again: the scan has no text layer.
