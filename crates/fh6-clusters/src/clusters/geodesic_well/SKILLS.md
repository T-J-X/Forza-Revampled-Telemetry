# GeodesicWell: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Ring, clips, lens and ball | `film-grade-hardware`, `blender-hero-assets` | One scene makes them all, under one studio. FG2, FG9, FG10 and FG11 decide. Compare with film stills 03 and 06. ComfyUI has no part: nothing here is an organic surface |
| R2.6 on the Penpot page | `penpot` MCP on one writer, `optical-oled-physics-audit` | After Lead · Design has answered: all three views as 1:1 pictures, ids into [README.md](README.md). Drafts are drawn on the CPU first |
| Code | `rust-best-practices`, `instrument-motion` | `field.rs`, `hoop.rs`, `mirror.rs`, `motion.rs` and `wire.rs` are written and tested, in files with no `Painter`; the drawing is left |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Parallax pair, tear against labels, and a flash audit of a moving run: stills hide it when a bright line streams past ([RESEARCH.md](RESEARCH.md) 12.2) |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | Requests go through orch-apple-vision |

## Blender plan

Since board R2.6 the ring is an object: a turned steel hoop with a glass light tube in its groove. The board's own tracer (`D:\FH6\dashes\geodesic_well\boards\R2_round2\R2.6\sources\`) has every shape, metal value and lamp below; the recipe follows it. Lengths are floor units; k is the tube's radius divided by 7.4.

The layers from the floor up. Blender renders the ring, its clips, the lens and the ball in one scene (`SCENE` in `geodesic_well/scene.rs`): Cycles, masters at least 3840 px wide, up to 256 samples, from the dash's own eye point, over a black sheet that hides what the dash's sheet hides. Each view has its ring at a few leans, because one picture moved onto the live ring stays within 0.6 px of its line but its tube gets too thin or too thick (0.82 to 1.08 of the true one with the nearest lean, 0.89 to 1.24 with one lean in the hood; computed). The kit draws the rest. R is the ball's radius. "Proposal" means no board or review has asked for it yet.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Studio | the board's five lamps and its soft fill as one computed picture round the scene, turned as a whole for the three light keys | exposure 0.42 (the board: 0.48); key 45 degrees left and 38 up | none | in the recipe | you can name every light in the ball |
| Floor | thin steel wires, drawn live by the kit: 2 to 2.6 px, nearly black (0.007 linear) where they mirror nothing | each wire mirrors a lamp where the lamp's direction and the eye's, both measured along the wire, cancel out; the key swings with lateral G, so the gleam moves; at most 0.22. Near the ring the tube's light: 1 / (1 + (d / 62)²). It fades out at all four edges | none | board R2.6; Lead · Design chooses between wires and flat lines | a crossing is at most 1.2 times its wires; the figures keep their contrast |
| Hoop | turned dark steel. Lip: flat at 8.6k over the ring's plane, 8.8k to 11.2k from its circle, polished, roughness 0.10. Flanks: satin, roughness 0.30, falling 33 degrees, outward to 26.5 (hood 24.5), inward to 21.5 (hood 20). Groove 8.8k half wide, its floor at 3.2k | the film's way: real metal values, exposure 0.48. Key 38 degrees up at the left, a low strip behind (the lip's gleam), a dim bank overhead, a soft fill for the hoop alone, so that no part of it is a black wire | none | in the recipe; first small renders in `renders\look0_ring\` | beside the film at its own size: steel all the way round, with light that changes along it |
| Light tube | clear glass, radius 7.4 (hood 8.8, compact 9.0), centre 1.15 radii up; a core of 0.40 radius carries the light | lit from the near point to the revs on both arms; in cruise at most 0.50 of the screen's light, 0.85 at the end of the build-up, full from the shift on; it throws its light on the groove and the flanks | none | in the recipe: its light is a white picture of its own, which the kit tints and shows as far as the revs go | a lamp in glass, not a stroke |
| Clips and red glass | steel clips over the tube, one every 1000 rpm (500 in a car that ends under 6000, 2000 above 12,000); red glass from the shift point to the limiter | as the hoop | none | clips in the recipe, alone on their picture, one every ten degrees: the dash sets the nearest on each mark of the car's scale. The red glass is the tube's own light in red, dim | the scale can be counted in cruise |
| Limiter jewel, four parts | steel seat, roughness 0.09; smoked glass dome 27 by 17, index 1.50; satin cup that reflects 9%, roughness 0.38; white die | dark: the lamps in the dome and a thin lit top edge, at three light keys, knee 0.12 to 0.35. Lit: its own die only, so the light stands inside the glass and spills on the seat | none | in the recipe, in the ring's own picture | a stone set into the rim, also when it is dark |
| Contact shade | the wires under the ball made fainter by the kit; no black shape | dimmed by 1 / (1 + (r / R)²)^1.5: all at the contact, 35% at 1 R, 9% at 2 R, on the floor plane | none | board R2.6 | you can point to where the ball touches |
| Steel ball, one per view | polished steel, colour [0.672, 0.637, 0.585], roughness 0.045; no scratch, seam, grain or mark | the same studio at the three light keys, knee 0.12 to 0.35: a dark lower half, lamps you can name, a thin lit edge | none | in the recipe | beside `06-white-ceramic-G05692.png`: dark, with a thin lit edge |
| Ring and wires in the ball | live, drawn by the kit in the stage colour, from `mirror.rs` | a closed loop: near point 0.20 R under the centre (hood 0.12), sides 0.74 R out level with it, then up along the outline to the top. True width half a pixel: draw 2 px in the true place | reference only: `ball_<view>_lit.exr` | the maths is written and tested; traced on board R2.6 | lit as far as the arms; it closes at the shift |
| Torn edge | cut ends of single wires beside true black, each with three short fibres that hang into the hole, drawn by the kit | amber on each end, fading along its line; no lip, no zigzag | none | board R2.6 | you can count the cut wires |
| Ground | a HUD without a frame. On the carbon plate: the black glass pane of `docs/design/SCRIM_FIT.md` 2c. Over a car display that is only dimmed: OLED black over the car's whole display, with an end that fades out over 95 px | no edge light on live data; unlit parts `#000000` | none | board R2.6, over the two test cars of `reviewers\dimmed` | no numeral, hand or lit part of the car's display can be read |

## Motion plan

The movers live in `field.rs` (the sheet, the ring, the ball), `hoop.rs` (the rendered ring on the live one), `mirror.rs` (what the ball shows), `wire.rs` (the gleam of the floor's wires) and `motion.rs` (time), with no painter and no clock of their own; each has one value a frame, and every part that belongs to it reads that value. "Code" means written and tested; nothing is drawn yet. k is the rim radius divided by 150.

| What moves | Driven by | Model and constants (source) | Drawn how | Status |
|---|---|---|---|---|
| Dent, ring and jewel, one value | `felt_force(g_lat, g_long)` | Critically damped, 0.2 s: 95 % of the way in 0.15 s, no overshoot, and a 1 g kerb at 10 Hz moves the ring less than a wire's width (Lead · Design, 2026-12-22 23:32: "about 150 ms without overshoot"). Ahead and back half a rim radius per g at first, easing toward the view's limit. To the side the ring's far point stands 45 px beside the gear at 1 g, never past 60 (no. 146) | the wires displaced; the ring's two nearest pictures, moved by one affine map | Code |
| Lean of the ring | the same value | 6 degrees per g at first, easing toward 12 to the side and toward the view's limit ahead and back: 4.7 at 1 g, 6.7 at 1.65 g (Lead · Design, yes). A choice to be read at a glance, more than most cars lean ([RESEARCH.md](RESEARCH.md) 12.3) | a stiff circle in the leaning plane | Code |
| Depth of the dent | size of the same G | 48k + 16k per g, at most 64k, same spring | with the wires | Code |
| Ball | the dent's value | It lies at the lowest point of the leaning dent and goes with it (no. 144); it shows no roll | sprite, its foot on the sheet | Code |
| Light on the ball, the jewel, the hoop and the wires | `g_lat` | The one dash light: up to 25 degrees at 1.5 g, critically damped, 0.150 s (token `light`) | ball, ring and clips: cross-fade of their three keys; wires: brightness per piece (`wire.rs`, the same lamps) | Code; the drawing is left |
| Arms of light in the tube | raw `rpm` | None: a lit scale follows the raw revs (`instrument-motion` section 1). Shift and limiter switch on their own frame; both let go in 25 ms | the tube's light in the stage colour, as a stroke along the ring that takes its paint from the lit picture | Code |
| Loop in the ball | the arms' angle and the dent's value | No spring of its own. A ring point shows where the ball's normal lies halfway between the way to the eye and the way to that point | polyline inside the ball's circle | Code (`mirror.rs`) |
| Floor flow | speed and drift angle | True ground speed; the cell is (speed + 8 m/s) / 10 metres, so that fewer than 10 wires pass a second. A family of wires keeps its light and its gleam while fewer than 1.5 of its kind pass a second and has lost them at 2.5 (RESEARCH.md 12.2) | pieces of about 60 px; the same wires in the ball | Code; the drawing is left |
| Beta mark at the ball | local velocity | Hidden under 5 m/s; comes in between 4 and 8 degrees | kit chevron on the floor | Code (angle) |
| Tear | combined slip over 1.0 on any wheel; without it, beta over 6 degrees | Opens on token `snap` to at least 0.45 of its length, lets go under a slip of 0.9 or 5 degrees, but stays open for at least 0.35 s, then heals on token `fast` | gap in the ring, black rift, single cut ends with fibres | Code |
| Limiter jewel | `on_limiter`; bowl, tube and halo `limiter_held` | 10 Hz, half on, lit on its first frame; 2 Hz breath 40% deep with reduced flash; simply lit in Steady | the lit layer added over the dark one | Code |
| Gear and speed | `gear`, `speed` | Gear whole on its first frame; speed held by 0.6. A leading 1 stands 0.11 of the figure's size closer: it stays from 100 to 199, so nothing jumps | `HeroGear`; `TabularSpeed` has no closer 1 yet | planned |
| Upshift ripple | gear change, upshifts only | 4 units high, from the ball to the ring in 200 ms (RESEARCH), 220 units long: eight frames at 60 Hz (proposal; 60 units pass a line in 2.2 frames and only flicker) | wires only; left out with reduced flash | Code (shape) |
| Start-up | first race start the dash sees | The floor grows outward from the ball in 600 ms; the light runs round the tube and back in 0.35 and 0.30 s (token `ignitionSweep`); gear and speed live from frame 1 | alpha by radius | Code |
| Jump or crash | tyres off the ground; G step over 3 g in a frame | Relax on token `slow`; hold 200 ms (RESEARCH) | with the dent | Code |

- **The tear can flash.** On board R2.4 it was 604 x 116 px with 7.5k px at 0.10 or more, and nothing taller than the 42 px strip may flash (`instrument-motion` section 5). Slip that hovers round the limit would open and close it many times a second: hence the two thresholds and the shortest time of 0.35 s (`TEAR_HOLD_S`), with its own test.
- The lit bowl is a large bright mark, blue at the shift and red on the limiter; it is an even bowl of light and stands still. A change counts as a flash from 0.10 in linear light: measure it in `held_sequence` 12-41 before you raise it.
- After a gap of 0.09 s or more every part snaps to the live value.

## Reuse

- `fh6_kit::perspective::Camera25` (pitch 0), `Shape::Polyline`, `Hysteresis`, `StrobeClock`.
- `common::gball::felt_force`, `common::adas_road::curvature` (the function only, never its road), `HeroGear`, `TabularSpeed`, `ShiftLights` (its latch only), `VirtualLight`, the shared logo code.
- Camera, depth law, masks, the ring's shape and every lamp: the programs in R2.6's `sources\` folder (`views.js`, `hw.js`, `gwtrace.rs`, `gen_r26.js`).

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
- No hidden-line step in the kit. With the hood's eye at 296 units none is needed (no. 145): `field.rs` tests that nothing folds up to 3 g.
- The ring is one picture for each lean, moved by one affine map (least squares over 72 points of the tube's middle, height 0.7 of its radius). `Painter::transform` works for pictures and for a stroke with a picture as its paint, so no new kit part is needed. `ImagePaint::relight` could mix the three keys in one fill, but holds them as grey: the lamps would lose their slight tints.
- No highlight knee in the hero library on `main`; this recipe carries its own (`Knee`).
- Tyre slip, yaw rate and lap fields are decoded but not checked in the real game. What a combined slip of 1.0 means is not confirmed.
