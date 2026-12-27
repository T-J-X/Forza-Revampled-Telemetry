# Lightpainter: skills, Blender plan and motion plan

What to load at each step still ahead, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board R3.1, its corrections | `fh6-visual-review`, `driver-glance-and-motion-audit`, `fh6-hmi-design-rules`, the `penpot` MCP on one writer | photo R01 above each view at one scale, then the five "send it back" lines of [AGENTS.md](AGENTS.md), measured |
| Asphalt and stone tiles | `kit-and-prebuild-reuse-gate`, `comfyui-hero-textures` | both in one ComfyUI session; look for a picture in the tile (A11): the grain prompt once drew an insect on grass |
| Viewfinder plate | `film-grade-hardware`, `blender-hero-assets` | the table below; bar: the black-titanium still of the film |
| Code | `rust-best-practices`, `instrument-motion` | the ring, the road strip, the rail, the pen head |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | held limiter over 21 frames or more, top gear, hood on a white bonnet, burn-in of the viewfinder |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | run by orch-apple-vision |

## Blender plan

The trail is light on a surface, so it is made of tiles and tables, not of a mesh. The hardware is the viewfinder. R3 draws it new: the plates of 2026-12-16 show R2's 5 px brackets and 3 px rail, which are gone. Sizes are R3's, for cockpit, hood and compact. Layers run from the bottom up. R3 passed R0 on 2026-12-22, so the Blender masters may start; the ComfyUI tiles wait (TASK.md item 3).

| Layer | Material and finish | Light and edge | Build with | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Hillside spill | rock and turf, 5 m wide | a tenth of the road's light, gone to `#000000` at its outer edge | computed strip | board | no edge, no grey veil |
| Asphalt | old mountain asphalt from straight above: mottled grain, two polished wheel tracks, a lengthwise joint, cracks across the lane, square repairs; neutral grey, no painted line, no light in it | lit in code only | ComfyUI, `sdxl::Job` with `tiled` and `upscale`, then made neutral like the grain. Master 4,096 px for 13 m, runtime 1,024 px, three times the nearest scale (26 px per metre, hood) | stand-in on the board | beside the near hairpin of R01 at the same scale |
| Painted edge | worn white line, 12 cm wide, 0.34 m in from the edge | about 2 times the asphalt beside it (R01: 0.33 on 0.14, 0.80 on 0.42) | a strip of its own, because the road's width follows the speed | board | thin, broken in places, never a neon rim |
| Lit road strips | asphalt and painted edge under two lamps 0.66 m high, summed from 26 m to 4 m before each point, so the grain throws its shadow forward along the road | one strip per bend class, the beam to the outside; one set towards the lens, one away | Blender, on the tiles above; the code picks the strip by curvature and heading | asked in R0, with the assets | outer edge about 6 times the inner kerb in the tightest bend (R01) |
| Guard stones | rough masonry blocks, 8.5 m long, 0.95 m high, 1.5 m apart | lit from the road side, top less, back almost black | the second tile of the same session | stand-in on the board | joints read on the nearest stones |
| Lamp lines | no mesh: a core of 0.125 m in a halo of 0.55 m, 0.72 m either side of the centre, 0.66 m above the road (R3) | each channel clips by itself: white core, gold edge; tail lines dim amber, a third of the head lamps' light at most ([TASK.md](TASK.md), item 1); stop lamp at (1, 0.08, 0.04), only on the brake | `cross_section()` in the recipe, computed again for these lines | made for R2's wide body | the red core burns to orange |
| Pen head star | no mesh: the pattern of a nine-sided aperture | rays that fade out before the sprite's edge | `star()` in the recipe; 256 px covers R3's largest star, 224 px across | made, not filed | rays do not break up; one star per lamp |
| Corner brackets | black titanium, arms 46 x 9, 40 x 8, 92 x 11 px (compact on an 80 px corner) | a rolled outer edge, a ledge, a dark inner wall; a lit lip of 1 to 2 px that peaks at 0.35 or less | `Part::mesh` with `Mesh.mats`: body `machined_alu` [.085, .086, .096] at .36, lip `polished` [.24, .24, .265] at .15 | to render | beside `03-black-titanium-G04621.png`: the lip reads without zoom |
| Exposure rule | the same titanium, 1,034 x 28, 1,228 x 26, 714 x 42 px, ends rounded by 5 px | faces crowned by 1 to 2 px, so that the light fades along them | one mesh with every cut-out in it | to render | a machined bar, not an even grey strip |
| Channel and window | a slot 11, 10, 17 px high from −3 to 0; a window 20, 18, 29 px high from 0 to the limiter | lip, ledge, land and a black wall (film step 4), walls `matte` [.012, .012, .014]; the floor stays black, its light is live | in the same mesh | to render | four tones from lip to wall at 3x |
| Third-stop marks | ten marks 2.5 px wide (compact 4), engraved in the lower land and filled with pale paint, as on a lens barrel | paint at 0.15, a dark wall round it | in the same mesh; the figures −3 to 0 are live text | to render | square ends, on the live scale's places |
| End cap | two chevrons cut through the metal | the channel's edge again | in the same mesh | to render | black when unlit; the pair at most 42 px |
| Dark-frame grain | sensor noise, at most 2%, only where there is light | none | `grain()`, computed 1,024 px tile | made, not filed | no pattern, no picture in it |

Light for the viewfinder: `Rig::hero` and four `Light::soft` at 30° round the plate, the metal at its real value and `rig.exposure` lowered until the lands hold 0.20. The recipe of 2026-12-16 did the reverse: `brushed([0.050, 0.050, 0.056])` under `power(0.55)`, with the one bevel of `Part::extrude`. Render at `scaled(2.0)` with `swing: true`, cut edges at 0.35 px, then `img::box_down`. The request also lists a gear numeral atlas with the lamp's gold edge: render it in the same session.

## Motion plan

The shutter stays open: a point is exposed once, keeps its light, and leaves only by distance. So nothing on the trail follows today's pedals. The first code is on the branch with its tests (`trail.rs`, `odometer.rs`, `stops.rs`, `film.rs`, `lens.rs`); nothing is drawn yet. Constants come from board R3.1, from R2.1 where R3 says nothing, and from [RESEARCH.md](RESEARCH.md); spring names are tokens in `data/design_tokens.json`.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Trail grows | `Signals::position` | a point per 2 m driven, no spring; ring of 1,024, cut at 2,048 m of arc length; the newest 24 m of road fade in, the lamps do not (R3) | oldest first, one tapered `Shape::Line` per segment, in road metres under its own `Affine` | board |
| What a point keeps | speed, throttle, brake, slip, gear, heading | written once. `slip_deg` is already smoothed over 80 ms: add nothing | `ImagePaint` with `ImageWrap::Repeat`, tint in 32 steps | to build |
| Light on the road | heading against the lens, curvature | towards it 2.6 to 3.4 times away from it (R01). Beam 4 to 26 m ahead, off the path by curvature x distance² / 2 (R3) | the lit road strips; two neighbours cross-faded | board; the first factor is missing |
| Width | speed | 0.28 s x speed, 4.4 to 13 m, then perspective | `width_a`, `width_b` | board |
| Brightness | throttle, speed | 0.75 stop from lifted to full (R3), on top of at most one stop from fast to slow; the head of the trail stays the brightest place ([TASK.md](TASK.md), item 1) | tint | the throttle is on the board, the speed is new |
| Fade | distance driven | to nothing at 2,048 m; R3 loses 1.75 stops on the way and the rest over the last 14% | opacity | board |
| Brake light | brake | stop lamp +2.32 stops over the tail lamp, full on its first point, added to the light that is there | stop rows of the lamp table | board |
| Axle split | slip angle | 6 x 2.7 m x sin(slip), nearest 200 m, hidden below 5 m/s | two strips and a hatch | board |
| Camera | the car's place and speed | a lens that keeps pace (passed with R3): lamps pinned, yaw on a critically damped spring of 1.4 s, 46 to 100 m away by speed with a 0.8 s ease, still at idle; the last stretch of road never leaves the picture. Every point is projected again, none is changed | turn the points by the camera's azimuth, then `perspective::Camera25`, which has pitch but no yaw | `lens.rs` |
| Rail cursor and light | rpm with its rate, in stops | `ribbon` spring (0.070 s, ζ 0.9) with feed-forward; none for 0.15 s after a gear change; rests on the peak of a limiter bounce; never past the data | kit, in the plate's channel; the cursor crosses the metal and throws a live shadow | board |
| Star | stops | no spring. Length 32 px at rest, 48 to 92 in the build-up, 112 at the shift (R3); on the limiter it shrinks back to the lamp. Its angle never changes | `Painter::image`, one per lamp, `BlendMode::Add` | board |
| Shift and limiter looks | `shift_rpm`, `limiter_held` | exact frame, steady; on the limiter the road falls to 60% | kit | board |
| Chevrons | `on_limiter` | 10 Hz strobe, lit on its first frame; 2 Hz breath at 40% with reduced flash | kit, in the plate's cut-outs | board |
| Light on the hardware | lateral G | three baked keys, blended with the `light` spring | the new plates, `_0` to `_2` | to render |

## Reuse

- `perspective::Camera25`, `common::HeroGear`, `TabularSpeed`, `LogoZone`, `VirtualLight`; kit `Hysteresis`, `StrobeClock`.
- `r3_live.py` holds a 9 km road (pass, B-road, highway), `r3_scene.py` the drive over it (speed, brake, gears), `r3_road.py` the light: port them, do not invent them again.
- The star, grain and cross-section tables are computed in the dash's recipe with 11 tests: keep them there.
- ArNavWayfinder needs a longer path memory too. Make the ring's length a parameter so that it can become shared code; do not wait for that.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters lightpainter
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters lightpainter build --set lightpainter
cargo run --release -p preview-export -- --cluster Lightpainter --out D:\FH6\dashes\lightpainter\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\Lightpainter\held_sequence --frames 45-71
```

## Gaps

- The kit has no textured strip that follows a path. A segment under its own `Affine` works with today's kit, but only a repeat of the last paint is shared, so two alternating tiles cost two of the 2,048 paints per segment. Count this first.
- The kit has no blend mode that keeps the brighter of two layers. R3's asphalt is opaque and drawn oldest first, so a newer road covers an older one without it. Only the lamp lines want it, at their joints; without it they use the normal blend with opacity held at 110.
- No shared path memory with height, arc length and driver inputs.
- `asset-forge` has no stone material, `Part::extrude` has one bevel and one material, and the highlight knee `img::cap_highlights` is only in commit 2e3b1a14.
- The masters of 2026-12-16 belong to R2, and two sets there are named `beauty_0.png`. The uncommitted recipe gives each view its own name from the next render on.
