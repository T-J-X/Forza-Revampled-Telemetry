# AmgMbuxSupersport: skills, Blender plan and motion plan

What to load at each step of the rework, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v6 | `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `driver-glance-and-motion-audit`, `penpot` MCP on one writer | The first frame in the GT 63 photo's own state, with the values of "Who you are" in [AGENTS.md](AGENTS.md). `visual-review render-svg` and `glance` give the PNG and the blur gate on the CPU |
| Dot masks | none; Rust in the recipe | `Img::from_fn`, then `img::save_png` |
| Hills | `comfyui-hero-textures` | Only if the present panorama has no ridge that takes a lit line: seed 4908 in the recipe |
| Rim, floor, lip and ring | `film-grade-hardware` (FG1 to FG12), `blender-hero-assets` | One `Scene`, the table below |
| Code | `rust-best-practices`, `instrument-motion` (IM1 to IM12) | `mod.rs`, `geom.rs` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blur gate on every label, held shift against held limiter, banding in the near-black blue |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/amg_mbux_supersport.rs`: Cycles at 256 samples, three light keys. The masters are 2880 x 1120, neutral grey, tinted in code. The status column is what the render of 2026-12-08 shows.

The real page is a picture, so most of it is light. Render only what has an edge you can see at 1:1: rim, floor joints, lip and ring. Dots and ribs are 1 to 5 px wide; a modelled hole of that size shows no wall, so a mask and the kit draw them. The layers, from the far end to the viewer:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Hills | flat shapes, two ridges a side, seen through the wall | a lit blue ridge line, brightest at the rim, sinking to the horizon; black below | `hills_left.png`, `hills_right.png`; `HILLS_RECT` ends at 596 px, widen it to 720 | inside the rim only, almost invisible | the ridge reads at 960x540 on both sides of the rim |
| Ground outside the rim | black, with dots | dots under 0.02 that fall to black at 720 px | the floor's mask | missing | no edge against the glass |
| Wall | dark glass: black in the plate, no panel, no brushing | in code: a smooth blue glow that is gone about 65 px inside the rim, and the fire's orange through the dots | `dots_wall.png`, a mask from the recipe | wrong: lit `mat::anodised` panels, a seam at 12 o'clock | under 0.006 between the dots ahead of the fire |
| Ribs | light, not hardware | hairlines, live from the scale | none | wrong: 13 `mat::brushed` ribs, over the crown too | each on its short tick |
| Floor | long strips of gloss over black, `mat::piano_black()`; a centre joint and four a side (counted on the photo's left half) | each joint a dark groove with one lit edge; brightest at the viewer, black at the far end; the front edge bends down into a blade past each rim | `dots_floor.png`, finer than the wall's | flat blue gradient in code over `mat::anodised`, three joints a side | the grooves have a wall, and the fire's foot shows in the gloss |
| Front lip | the strips' cut ends: a `mat::polished` edge over a `mat::matte` face | two hairlines 5 to 7 px apart with a dark face between them | none | missing | the lip has a thickness at 3x |
| Rim | a polished tube: `Part::mesh` with one `Mesh.mats` slot for each band (`mat::polished`, `mat::brushed`, `mat::matte`) | from the inside out: a lit edge of 3 to 5 px, a dim body, a dark ledge, a hairline about 18 px outside the lit edge (0.44, 0.03 and 0.24 on the SL 55); gone at the tip; base 0.30, highlights 0.75 through a knee ([TASK.md](TASK.md), item 1) | none | two hard teal bands in code over one `Part::extrude` bevel | four tones at 3x, under 0.01 at the tip |
| Gear opening | a black well behind a polished ring, `Part::bezel`. No photo has a ring here: it is ours, for the shift cue (RL20) | the ring lit blue from the tunnel, the inside black | none | reads as brown rings | black inside, blue on the ring |
| Arc rails | two dark rails, `mat::anodised` at 0.08 | one hairline; the photos show little more than the ticks | none | built | the rail is quieter than its ticks |
| Fire light on the metal | no part of its own: one more light pass with the fire at the scale's end, for rim, lip and ring | orange on the side that faces the fire, blended in as the walls come near | none | missing | the walls light the tunnel they stand in |
| Glass pane | dead-front black glass, made by orch-scrim, not in this recipe | nothing falls on live data | none | see TASK.md | no seam |

**Draw order in code.** The fire's light on the walls as gradients; `dots_wall.png` once over it with `BlendMode::Multiply`; with `BlendMode::Add` the blue glow and the hills; the ribs; the rim plate; the floor with its mask and the fire's tail; front and lines in the `LayerOptions::bloom()` layer; last the scale, the numbers, the gear and the speed. This replaces `draw_wall_dots` and `dot_rows`. The wall's mask stands still, so no dot crawls on the limiter; the floor's dots carry the speed. Not proven: the GPU time of that wide multiply. Measure it in the first build against today's 0.28 to 0.37 ms.

## Motion plan

A constant marked (guess) has no source: replace it from the owner films (TASK.md, "While you wait").

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Fire walls | rpm with its rate | token `needle` spring with 0.01 s of lead, reset when it crosses the data; dips under 120 rpm inside the gate are held for 0.1 s | kit | built |
| Ribs, scale line and numbers | the walls' one value | none, because light has no inertia: a rib turns from blue to orange and a number from blue-grey to white as the front reaches it (GT 63, CLE 53), and back 120 rpm lower (token hysteresis). All passed numbers stand at one level, 0 and 1 too ([TASK.md](TASK.md), item 1) | kit: `Shape::arc`, `Painter::number` | numbers built, but passed ones fade inwards; ribs to board, then build |
| Tail, warm strip and ribs on the floor | the walls' one value (IM2) | none of their own | kit | to board, then build |
| Red gate | `shift_rpm`, `on_limiter`, `no_shift_cue` | on at once, off 120 rpm lower | kit | built |
| White mouths (the ring round the gear, the frame's rim) and the near-white gear | the red gate's state | on and off with the gate; steady | kit | built |
| Limiter: red mouths and the red band | `limiter_held` | on at once, held 0.5 s through a bounce; steady | kit | built |
| The limiter's cell, one a side | `limiter_light_on(limiter_style)` with its own `StrobeClock` | 10 Hz strobe, 2 Hz breath or steady; the first frame is lit | kit, outside the bloom layer | built |
| Ripple along the lines | throttle, revs | phase speed 0.25 + 1.6 x rev share (guess). On the car each press of the pedal makes the flames flare ([evo on the C 63](https://www.evo.co.uk/mercedes/c63/205529/mercedes-amg-c63-s-e-performance-2023-review)); ours bursts from 1 to 0 in 0.4 s when the throttle rises faster than 4 a second (guess) | kit, 28 samples | built, at half the real thickness |
| Orange glow in the tunnel | throttle | `Smoothed`, 0.15 s. On the car a rev-match blip stays orange-red for about half a second (`RESEARCH.md`, "Driving frames") | kit | built; its fade is shorter than the car's |
| Sparks | throttle, lateral G | 24 at most, 6 + 40 x throttle a second, life 0.35 to 0.70 s (guess); none with reduced flash | kit | built |
| Torque and power arcs | power, power over revs | token `ribbon` spring; peaks held 0.15 s; figures held by 3 kW and 3 N·m | kit | built; the power arc steps 1 px a frame on the limiter |
| Gear change | gear | rings 0.18 s up, flare 0.12 s down; neighbour gears roll 0.1 s, show 0.3 s, fade 0.15 s (proposals; the real strip is in "Driving frames") | kit | built; rings to start from the lit portal |
| Joints and dots of the floor | speed | they carry it by distance driven, in place of the lane dashes, which go ([TASK.md](TASK.md), item 1) | kit | to board, then build; the code still has the dashes |
| Horizon and hills | lateral and long G; throttle x rev share | rolls and lifts; their light eases over 0.4 s | sprites | built |
| Light on rim, floor and ring | lateral G | `VirtualLight` between the keys -160, -135 and -110 degrees | plate, 3 keys | built |
| Limiter flare on the red ends | `sig.limiter_held` (PR 183): on with the limiter and for 0.5 s after it | one steady rise in 0.12 s with `LimiterCue`, as `retro_cyber` has it (proposal) | kit | to board, then build |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `common::shift::LimiterCue`, `label` for the logo row.
- `prebuild/` holds `fire_jet_band` and `horizon_haze`, both in use. Four other files there are not used.
- A second tunnel render of 2026-12-10 is in `D:\FH6\dashes\amg_mbux_supersport\masters\night-forge-2026-12-10\`: same recipe, same seam, no Asset check on record. Do not ship it.
- AmgMbuxSuperscreen has its own tunnel and its own halftone: share the rim recipe and the mask function, not the look.

## Commands

Run each through its lane (shared rules). `visual-review.exe` in `%USERPROFILE%\Documents\Dash_Tools\bin\` needs none.

```
cargo test -p fh6-clusters amg_mbux_supersport
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters amg_mbux_supersport build --set amg_mbux_supersport
cargo run --release -p preview-export -- --cluster AmgMbuxSupersport --out D:\FH6\dashes\amg_mbux_supersport\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\AmgMbuxSupersport\held_sequence --frames 45-71
```

## Gaps

- The near-black blue shows bands. A dither in the kit's last pass would help every dark dash: ask the coordinator.
- No light pass split by lamp in the hero library, which the fire light needs. The Bugatti recipe on its branch has one.
- The knee for baked highlights, `img::cap_highlights`, is in commit `2e3b1a14` and not on `main`. The rim needs it.
- `visual-review` cannot straighten a photo taken from the side, so photo and render are compared by ratios, not laid over each other.
- Gear 10, the G-force page and the engine page were never rendered for review.
