# GeodesicWell: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Studio plate | `comfyui-hero-textures` | One panorama for the ball to mirror: black room, thin strip lights, nothing else |
| Ball and jewel | `film-grade-hardware`, `blender-hero-assets` | One run makes both. FG2, FG9, FG10 and FG11 decide. Compare with film stills 03 and 06 |
| R2.4 on the Penpot page | `penpot` MCP on one writer, `optical-oled-physics-audit` | The passed ball and jewel in place, every kit part of the table below, the housing, the three rulings of item 2 in [TASK.md](TASK.md) |
| Code | `rust-best-practices`, `instrument-motion` | `field.rs` and `motion.rs` are written; the loop in the ball and the three rulings of item 2 are left, in files with no `Painter`, tests first |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Parallax pair, tear against labels, flash audit of the moving lattice |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | Requests go through orch-apple-vision |

## Blender plan

The layers from the floor up. Blender makes the ball and the jewel in one scene (`BALL` in the recipe, 13 passes): Cycles, 4096 px masters, 256 samples, orthographic at the angle each view sees them from (ball 21.6 degrees in the cockpit and 13.7 in the hood, jewel 28.9 and 21.8; the hood's computed for its eye at 296 units). The kit draws the rest. R is the ball's radius. "Proposal" means no board or review has asked for it yet.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Studio plate | black room, three thin strip softboxes, one large side softbox, contrast raised by gamma 1.8 | below the horizon its mirror image in a black glass table: all of it at a graze, 7% at 30 degrees down, none from 72 | SDXL, enlarged to 4096 x 2048, seed 145211 | version 1 was a bright room with ceiling trusses; the new prompt is not rendered | no wall, beam, floor or window anywhere in the ball |
| Lattice | printed line of light, drawn by the kit; 2 px near the driver, fainter with distance (M1) | lit from the rim: 1 / (1 + (d / h)²), d the distance to the rim, h 72 units to start with; one brightness where two lines cross | `assets/glass/blue_noise_128.png` against banding | R2.3 lights the threads next to the rim; the falloff is a proposal | brightest beside the rim, no dots at the crossings |
| Rim groove | a channel pressed into the sheet, drawn by the kit | near wall dark, far wall lit by the arms; lattice lines break at its lip | none | two flat lines on the board. Proposal | the channel has a depth when the arms are dark |
| Arms of light | a lamp lying in the groove, in the stage colour, 9 px near to 5 px far | hot along the far wall of the groove, soft toward the near wall | none | a stroke with a 2 px white line down its middle on the board. Proposal | a lamp in a channel, not a stroke on top of the floor |
| Limiter jewel, four parts | steel seat, roughness 0.09; smoked glass cabochon, index 1.52; satin cup, roughness 0.38; white die | dark: the plate and the ball's lamps, at three light keys, knee 0.12 to 0.35. Lit: its own die only, so the light stands inside the glass and spills on the seat | none | in the recipe since 2026-12-22, not rendered | a stone set into the rim, also when it is dark |
| Contact shade | the lattice under the ball made fainter by the kit; no black shape | dimmed by 1 / (1 + (r / R)²)^1.5: all at the contact, 35% at 1 R, 9% at 2 R, on the floor plane | none | a black ellipse on a black floor on the board. Proposal | you can point to where the ball touches |
| Steel ball, world layer, one per view | polished stainless, colour [0.672, 0.637, 0.585], roughness 0.05; no scratch, seam, grain or mark | the plate alone, knee 0.05 to 0.10: a dark lower half | studio plate | preview 1 not used; this version not rendered | beside `06-white-ceramic-G05692.png`: dark, with a thin lit edge |
| Steel ball, lamp layer, one for both views | the same steel | key softbox 38 degrees up with a thin strip beside it, a dim bank overhead, a cool and a warm lamp behind for the two edges; knee 0.12 to 0.25, so both layers together stay at or under 0.35 | none | not rendered | you can name each light, and none is a flat patch |
| Rim and lattice in the ball | live, drawn by the kit in the stage colour | a closed loop: near point 0.20 R under the centre, sides 0.74 R out level with it, then up along the outline to the top. True width half a pixel: draw 2 px in the true place | reference only: `well_cockpit.exr`, `well_hood.exr` | on the board an arc 0.48 R under the centre, 4 px wide | lit as far as the arms; it closes at the shift |
| Torn edge | cut ends of single lines beside true black, drawn by the kit | amber on each end, fading along its line; no lip, no zigzag | none | single cut ends that glow on R2.2 (yes, Lead · Design) | you can count the cut lines |
| Housing | frameless pane over the covered factory dials (a HUD) | no edge light on live data; unlit parts `#000000` | none | not drawn; TASK.md item 2 | nothing of the factory dash shows |

## Motion plan

The sheet and the movers are written and tested (`field.rs`, `motion.rs`); nothing is drawn. A constant with no source in brackets is from the board; "proposal" is not settled. k is the rim radius divided by 150.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Dent, rim and jewel, one value | `felt_force(g_lat, g_long)` | token `gBall`: 0.168 s, damping 0.9; half a rim radius per g at most; to the side eased: the arms close at most 60 px beside the gear's centre, about 45 at 1 g, and more G tilts the ring ([TASK.md](TASK.md), item 2) | lattice points displaced; the rim by its angle | the spring is written in `motion.rs`; the limits and the tilt are new |
| Depth of the dent | size of the same G | 48k + 16k per g, at most 64k, same spring | with the lattice | written in `motion.rs` |
| Ball | the dent's value | it lies at the lowest point of the dent and goes with it ([TASK.md](TASK.md), item 2); it shows no roll | sprite, its foot on the sheet | new: on R2.4 it stands still |
| Light on the ball and the jewel | `g_lat` | the one dash light: up to 25 degrees at 1.5 g, critically damped, 0.150 s (token `light`) | ball: the lamp layer turned about its centre (`Painter::rotate_about`), added with `BlendMode::Add`; jewel: cross-fade of its three keys | planned |
| Arms on the rim | rpm with its rate | token `ribbon`: 0.070 s, damping 0.9, feed-forward, never past the data (proposal); shift and limiter switch on their own frame | polyline by angle on the floor, 9 px near to 5 px far | written in `motion.rs` |
| Loop in the ball | the arms' angle and the dent's value | no spring of its own. A rim point shows where the ball's normal lies halfway between the way to the eye and the way to that point | polyline inside the ball's circle | left: TASK.md item 3 |
| Lattice flow | speed and yaw rate | true ground speed; the cell is (speed + 8 m/s) / 10 metres, so that fewer than 10 lines pass a second; a line keeps its light only while fewer than 1.5 to 2.5 of its kind do | polylines of at most 8 segments a chunk; the same lines in the ball | written; the drawing is left |
| Beta mark at the ball | local velocity | hidden under 5 m/s, amber over 6 degrees | kit chevron on the floor | planned |
| Tear | combined slip over 1.0 on any wheel; without it, beta over 6 degrees | opens on its own frame, lets go under a slip of 0.9 or 5 degrees, then heals on token `fast`: 0.168 s, damping 0.9 | rim gap, black rift, single cut ends pulled back, the next lines crowded at the tip | written in `motion.rs`, without a shortest time |
| Limiter jewel | `on_limiter`; cup, rim and halo `limiter_held` | 10 Hz, half on, lit on its first frame; 2 Hz breath 40% deep with reduced flash | the lit layer added over the dark one | written in `motion.rs` |
| Gear and speed | `gear`, `speed` | gear whole on its first frame; speed held by 0.6 | `HeroGear`, `TabularSpeed` | planned |
| Upshift ripple | gear change | 4 units high, from the ball to the rim in 200 ms (RESEARCH), 220 units long: eight frames at 60 Hz. The 60 units of RESEARCH fitted a rim of 150; at 330 they pass a line in 2.2 frames and only flicker (computed) | lattice only; left out with reduced flash | 200 ms written; the width is a proposal |
| Start-up | first race start | the lattice grows outward from the ball in 600 ms; gear and speed live from frame 1 | alpha by radius | written in `motion.rs` |
| Jump or crash | tyres off the ground; G step over 3 g in a frame | relax on token `slow`; hold 200 ms (RESEARCH) | with the dent | written in `motion.rs` |

- **The tear can flash.** On the board it is 604 x 116 px with 7.5k px at 0.10 or more, and nothing taller than the 42 px strip may flash (`instrument-motion` section 5). Slip that hovers round the limit would open and close it many times a second. `motion.rs` opens at 1.0 and lets go at 0.9; add a shortest time of 0.35 s (proposal).
- The lit cup is a large bright mark, blue at the shift and red on the limiter. Since R2.4 it is an even bowl of light. A change counts as a flash from 0.10 in linear light: measure it in `held_sequence` 12-41 before you raise it.
- After a gap of 0.09 s or more every part snaps to the live value.

## Reuse

- `fh6_kit::perspective::Camera25` (pitch 0), `Shape::Polyline`, `Hysteresis`, `StrobeClock`.
- `common::gball::felt_force`, `common::adas_road::curvature` (the function only, never its road), `HeroGear`, `TabularSpeed`, `ShiftLights` (its latch only), `VirtualLight`, the shared logo code.
- Camera, depth law and masks: the script in R2.4's `sources\` folder, where the hood's eye is still at 240 units.

## Commands

Run each through its lane (shared rules). `GEODESIC_WELL_PREVIEW=1` before the forge command gives a 512 px, 64-sample preview. `GEODESIC_WELL_STAGE=render` stops after the GPU work: run the command again without it, outside the local lane, for the knees and sprites.

```
cargo test -p fh6-clusters geodesic_well
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- build --set geodesic_well
cargo run --release -p preview-export -- --cluster GeodesicWell --out D:\FH6\dashes\geodesic_well\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\GeodesicWell\held_sequence --frames 45-71
```

## Gaps

- No shared paint for a lattice: about 512 polyline chunks are planned, and translucent strokes add up where they cross (`BlendMode` has no "brighter of the two"). Until there is one, end each rail 1 px short of the line it crosses. If the chunks cost over 0.3 ms of CPU, ask the coordinator for a paint that draws both directions in one go.
- No hidden-line step in the kit. With the hood's eye at 296 units none is needed ([TASK.md](TASK.md), item 2).
- No highlight knee in the hero library on `main`; this recipe carries its own (`Knee`).
- Tyre slip, yaw rate and lap fields are decoded but not checked in the real game. What a combined slip of 1.0 means is not confirmed.
