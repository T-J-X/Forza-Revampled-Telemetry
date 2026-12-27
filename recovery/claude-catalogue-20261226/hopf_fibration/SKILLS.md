# HopfFibration: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Round 3, on the CPU | `fh6-hmi-design-rules`, `fh6-visual-review` | The board script in node, then `visual-review render-svg`. Mend the list in `TASK.md` item 1 before you draw anything new |
| Penpot final | `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate`, `penpot` MCP on one writer | Six pictures: rest, build-up, shift, limiter, 1 g to the right, 1 g of braking. Take the rings from the mended script, never by hand. No corners at 1:1 |
| Studio band | `comfyui-hero-textures` | One dim band for the ball and the sphere to mirror; at most 3% luminance |
| Rod picture, seat, sphere, stones | `film-grade-hardware`, `blender-hero-assets` | The table below, in one run of the recipe. `ref_03_key_ring_model_hopf.jpg` beside every render |
| Code | `rust-best-practices`, `instrument-motion` | The maths in its own file with its tests; then the depth order; then the light |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Crossings at 3x, the upshift strip, the held limiter, thin rods in the throat for shimmer |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by Orchestrator · Abstract |

## Blender plan

The rings change shape every frame, so no plate can hold them. But a polished rod under far lights shows at each point only what its normal faces. One picture of a polished ball holds that for every normal, and the code lights any rod at any angle from it. Turning the picture turns the whole studio, so the swing of the light needs no second and third key. The recipe is still to be written: one set, one run, one row to Tools · Asset check. The rows go from back to front.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Studio band, 4096 x 1024 | dark studio with two long soft lights | the lights end; they do not wrap round | ComfyUI, at most 3% luminance | not made | no picture detail you could recognise in a ring |
| Seat of the ellipse, the whole ring | a turned ring with a groove all the way round: body `mat::machined_alu`, ledge `mat::spun`, wall `mat::matte` | a lip of `mat::polished` outside, a dark wall inside. It is a round ring seen from the torus's eye: the near half shows its outer wall, the far half its inner wall. Resting at most 0.20 | fine turning marks along the ring | board shows a 1-colour line | the unlit part is a made part, not a grey stroke |
| Light guide in the groove (live) | milky acrylic, dull when unlit; under the gear a piece of its own for the limiter, between two thin joints | the tach fills the groove's width, the closing line half of it; both stop at the lip | none | board shows a painted stroke | the light sits in the groove, not on it |
| Rod picture: a polished ball, master 4096, runtime 512 | neutral steel: `Part::dome` with its height equal to its radius and no collar, `mat::polished`, in `Frame::square` | two `Light::strip`s that end, the second weaker: a streak over about a third of the width, a dark band, a second streak, black at both sides | the studio band as its surround | not made | a rod drawn from it beside a wire of `ref_03`: same streak, dark band and second streak |
| The 16 rods (live) | polished coloured metal: the reflection itself carries the hue, glint included, as on the film's rose gold (still 04). No white core. Closed rings, no joint | ρ(1 + P²) thick, ρ = 0.04 to start; bright in two opposite places, black between | the rod picture | board shows lines of one tone | a rod is round, not striped, and none touches its neighbour |
| Shadow at a crossing (live) | none | short, soft, on the lower rod, away from the light, only where one crosses | none | board shows an even black edge | over and under read at arm's length, and no ring is cut into dashes |
| Base sphere, Ø170 | clear smoked glass over black: far wall, wire with its stones, near wall; one thin polished seat ring | one curved window reflection high on one side, a lit far edge; the seat bright on the light's side and dark opposite | none | board shows a flat black disc | a ball with depth, not a hole |
| 16 stones on the wire | small set stones in the ring colours: `Part::dome`, `mat::jewel` with glow 0 | each a dome with one tiny glint; behind the glass they are dimmer | none | board shows flat dots | a dot and its ring share one hue and one side |

LIBRARY GAP: the plan camera looks straight down, and `Part::rotated` turns only on the screen. Build the seat as `Part::mesh` with its points turned 65° about the long axis. `mat::spun` takes its circles from the part's own x and y, so on turned points the grain leaves the ring: until `Part` has a tilt, give the ledge `mat::machined_alu` at .34. Exposure, knee and `img::box_down` are steps 1 and 7 of `film-grade-hardware`.

## Motion plan

**One ring in closed form** (checked against the fibre formula, plain and tilted, error under 1e-14). For a base point at polar angle a and longitude p, with e(p) = (cos p, sin p, 0) and z up: centre tan(a/2)·e(p + 90°), radius 1/cos(a/2), axes e(p + 90°) and cos(a/2)·e(p) + sin(a/2)·z. At a point P the rod is ρ(1 + P²) thick. Under ρ = 0.06 no two rods touch between idle and shift, at any tilt; in the start-up sweep rods of 0.04 part at θ = 24°.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Latitude θ | rpm | 40° + 70° x the share from idle to shift, clamped; the token spring `ribbon` (0.070 s, damping 0.9); holds at 110° through the limiter's bounce | rings recomputed | proposal |
| Tilt | lateral and longitudinal g | `common::gball::felt_force`, then toward the push minus 90°, in one turn; 25° per g up to the cap for the present θ (size against gain is open, `TASK.md`); token spring `gBall` (0.168 s, 0.9) | rings recomputed | proposal |
| Base sphere | the same θ and tilt | the ring's own two values of the frame, no spring of its own; seen from the torus's eye, turned 90° about its pole | wire and stones | proposal |
| Upshift | gear change | every ring slides 22.5° to the next place on the token spring `slow` (0.363 s, 0.9), within 1% after 296 ms and at most 2.5° a frame. The brief's `snap` is over in 108 ms. Back on a downshift; none into neutral | same rings, new phase; the hue stays with the place | proposal |
| Zoom | θ only | H ÷ (R sin E + r), with E the eye's height and H the half height the board settles; half width tan(45° + θ/4) | scale | proposal |
| Light on a rod | the rod's direction | at each step the normals from direction and eye, the colour from the rod picture; brightest where the rod stands square to the light | strips along the rod | proposal |
| Ring light | throttle | brightness with the token spring `light` (0.150 s, 1.0) | tint of the rod picture | proposal |
| Streak on the rings | lateral g | the shared `VirtualLight`: −135°, up to 25° at 1.5 g | the rod picture turned by that angle; three blended keys would show two glints | proposal |
| Tach | rpm | same θ spring, never past the data; numerals fixed, outside the ellipse | `PathRibbon` | proposal |
| Closing line | rpm, then the shift point | over the last fifth of the way from idle to the shift it climbs both upper sides; at the shift it is whole on the first frame, no spring; none with `no_shift_cue` | `PathRibbon`, half the tach's width | proposal |
| Limiter | `on_limiter`, `limiter_held` | the piece under the gear on `Strobe::LIMITER` from `on_limiter`; 2 Hz breath with reduced flash. Eight rings are dark while `limiter_held` (the kit holds it 0.5 s, PR 183): no timer of your own. Take dark rings out of the draw order with their shadows, or they cut the lit ones in 64 places or more | kit | proposal |
| Depth under g | lateral and longitudinal g | the brief's 4 px per g between the near and the far half, token `parallax`: a shear of the whole picture, so each ring stays an ellipse | projection | proposal |
| Start-up | the first race start the dash sees | θ from 0°, where all 16 rings lie on one circle, to the live value in 0.6 s (`RESEARCH.md` section 3); gear, speed and tach are live from the first frame | rings recomputed | proposal |
| At idle | nothing | the figure stands still, apart from the revs' own change | | rule |

## Reuse

- `common`: `HeroGear`, `TabularSpeed`, `gball::felt_force`, `VirtualLight`, `ShiftLights` for its latch only, `LogoZone`. The tach is `ribbon::PathRibbon::squircle_rim` with n = 2, which is an exact ellipse, from 180° to 0°.
- `assets/clusters/liquid_glass/studio_env.png` as the first surround, and `assets/clusters/kinetic_liquid_metal/prebuild/computed/chrome_matcap.png` as the stand-in for the rod picture until the render exists.
- FaradayMandala's branch `claude/project-thread-hqrmcu` has the end-segment strobe on a ring (`draw_strobe` in `mod.rs`) and a white-hot band. Its gate was withdrawn on 2026-12-22 over the limiter hold: copy both after its new GATE YES.
- Rods with today's kit: `Shape::Line` tapers from `width_a` to `width_b`. 16 rings x 48 steps x 3 strips and a shadow are 3,072 of 16,384 instances. A solid colour takes no paint slot, a gradient one of 2,048: only the 768 pieces of the hard streak may have one. Measure the CPU time first: the dash has 0.3 ms.
- The board's generator holds the projection in code form. Its tilt, zoom, colours, steps and sphere are wrong until `TASK.md` item 1 is done.

## Commands

Run each through its lane (shared rules). `visual-review.exe` also lies in `%USERPROFILE%\Documents\Dash_Tools\bin\` and needs no build.

```
cargo test -p fh6-clusters hopf_fibration
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters hopf_fibration build --set hopf_fibration
cargo run --release -p preview-export -- --cluster HopfFibration --out D:\FH6\dashes\hopf_fibration\renders\<date>_<label>
cargo run --release -p visual-review -- render-svg <round 3 folder>\hf_01_idle_thin.svg --guide
cargo run --release -p visual-review -- flash <render folder>\HopfFibration\sequence --frames 30-41
```

## Gaps

- The kit has no max blend: draw far to near in chunks of two segments, the shadow first, then the light. Chunks of eight put the wrong ring on top at up to 12 of 282 crossings (research, with equal steps of ξ: count again with equal steps on the circle).
- The kit's mesh pass would sort by depth at each pixel. It uploads a mesh once, looks up no picture by the normal (its `Matcap` is a formula with one light) and draws one sample per pixel, so thin rods get steps. If the lines fail at 3x or on CPU time, ask the coordinator for these three.
- The 0.2 ms GPU figure in the research is an estimate.
