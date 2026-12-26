# SuminagashiMarble: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Ink on the CPU | `fh6-visual-review` for the blind read | Both maps at gears 1, 4, 8 and 10, one 4K PNG each; nothing to queue for |
| Board round 2 | `kit-and-prebuild-reuse-gate`, `fh6-hmi-design-rules`, `penpot` MCP on one writer | Place the ink as one PNG with `import_image`; gear, speed and force are live Penpot text. A large SVG hangs the writers |
| Board check | `fh6-visual-review`, `driver-glance-and-motion-audit` | A blurred thumbnail beside the newest CymaticResonanceField, FaradayMandala, VisionPetals and KaleidoscopeMirror pictures |
| Lacquer, stone, water | `comfyui-hero-textures` | One bespoke river-stone surface; lacquer and water have computed masters. Three ComfyUI sheets of 2026-11-28 lie in `D:\FH6\dashes\suminagashi_marble\masters\google-drive\comfyui\`; Asset check has no row for them |
| Tray and stone | `film-grade-hardware`, `blender-hero-assets` | The table below. One assembly, one lamp, one shadow |
| Code | `rust-best-practices`, `instrument-motion` | The marbling maths in a file without the painter, tested alone |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit` | Held shift, held limiter, 1.5 g on both axes, gear 10, idle |

## Blender plan

Recipe `tools/asset-forge/src/recipes/suminagashi_marble.rs`: registered, still empty. One lit scene for tray, stone and water, seen straight from above, three light keys, a master of at least 2x reduced with `box_down`. One lamp with a shape you can name, found again in the lip, the stone and the water. Parts from the outside in; sizes and roughness are start values.

| Part | Material and finish | Light and edge | Texture and builder | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Tray lip | black urushi, the glossy last coat ([rō-iro](https://projects.mcah.columbia.edu/jaanus/node/360)) over a duller one: base roughness 0.40, clear coat 0.05 | the wide glow and the sharp glint of one lamp together; a rounded crown, then an inner ledge in shade | `piano_black()` with `.rough(0.40)`, `.set("coat_rough", 0.05)`, `.named("urushi")`, on one `Part::mesh` swept round the tray; `urushi_lacquer` (seed 420001) for the brush drag | not built | a deep lip with a wet edge, not a brown outline |
| Tray corners | the same, R about 90 | the glint runs round the corner without a break | the same mesh | not built | clear of the scrim at the lower corners |
| Inner wall | the same; it leans outward, as on photo 01 | lit under the ledge, black at the water, about 18 px wide from above | the same mesh, its own slot in `mats` | missing | four tones from lip to water |
| Water | black and clear; straight on it reflects 2% of the lamp, the lacquer's coat 4% (indices 1.333 and 1.5) | one soft reflection that slides with lateral g; black at the far edge | `Mat::new("dielectric", "still_water")`, black, roughness 0.02, `.set("spec", 0.25)`; the `still_water_sheen` height (420002) as ripples in the mesh | not built | a surface over the ink, never an even grey card: below 0.05 outside the reflection, and the reflection within its cap (TASK.md, item 3) |
| Gear stone | river pebble, near-black, honed; the crown dry at 0.35, the shoulder wet and darker at 0.08 | a broad dull light on its shoulder; a low dome, never a disc | `Part::mesh` from the same outline as the first ring; river-stone master, still to be made | missing | a stone at 1:1 and at 960x540, and the gear at 7:1 on it |
| Water's edge on the stone | the meniscus. Water climbs over about 2.7 mm, √(γ / ρg): 11 px, if the stone is a 50 mm pebble of 200 px | a curved band, bright on the lamp's side only; its lit pass is separate, for shift and limiter | a fillet in the water's mesh; the lit pass is `emission.png` of a second scene, drawn with `BlendMode::Add` | missing | the flashing piece stays in 42 px |
| Shade of lip and stone | none | it falls on the older rings and the clear water too, never on the growing drop or a figure (TASK.md, item 3) | `ao.png` over the ink with `BlendMode::Multiply`; a cast shadow needs a second render | gap | ink darkens as it runs under the lip |

Draw order: black water, live ink, shade, the water's reflection with `BlendMode::Add` (black water holds nothing else, so cut it out of the beauty render), lip and stone, lit passes, figures. Shade and reflection may lie on the older rings and the clear water, but stay off the growing drop and the figures (TASK.md, item 3). The ink is never in the plate.

## Motion plan

All live constants here are a proposal until the code has them.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Growing drop | rpm from the gear's entry to `shift_rpm` | raw fraction, area linear in rpm; the span is at least 300 rpm; its light climbs with the area | kit, computed bands | to build |
| Older rings | the drop's area and the gear | the exact drop map on the drop's own frame; no spring of their own | kit | to build |
| Ring areas on a gear change | gear | the token `snap` spring, 0.102 s, damping 1: a real drop needs about 0.11 s to 2 cm (newer RESEARCH.md, check 8, computed). Not `fluidSlosh`: ink does not overshoot | kit | to build |
| Bamboo stir on an upshift | gear change | the pre-research's option: a vortex of about 6 degrees over 0.4 s, back to rest. Advice: leave it out, water does not unwind | one more map per point | R0 decides |
| Comb, or breath | `g_lat`, then `g_long`, already smoothed in `Signals` | z = cap·tanh(60·g / cap) px, cap 65 with the lip at 100 px, 54 at 130; s rounded over 30 px if R0 says yes; no second filter | kit | to build |
| Newest ring's light | throttle | smoothed over 0.10 s, inside its brightness cap | kit | to build |
| Reflection on lacquer, stone and water | `g_lat` | `VirtualLight` between the three keys; in the water it slides over the older ink | sprites | after the plates |
| Shift edge and lip | `shift_rpm`, `no_shift_cue` | on and off on the exact frame | kit over the plate's lit pass | to build |
| Dark gap in the lit edge | `limiter_held` (on `main` since 2026-12-22) | opens on the first limiter frame, closes 0.5 s after the last one or on an upshift; no timer of your own | kit | to build |
| Flashing piece in the gap | `on_limiter` | 10 Hz, 3 frames on and 3 off at 60 Hz; a 2 Hz breath with reduced flash | kit | to build |
| Force number | √(g_lat² + g_long²) | one decimal, `Hysteresis` 0.05 | text | to build |

Steady revs and no force: nothing moves and `animating()` is false.

**The tray map** (a proposal for round 2, worked out 2026-12-22). The plain drop map is a source on an endless sheet. This is the same source in a tray closed on the left, above and below, and open to the right. For each px² of ink that comes in, a point p = x + iy moves by dp/dA:

```
conj(dp/dA) = (coth a + 1) / (4H),   a = π (p − p0) / (2H)
```

Here y counts from the tray's middle line, H = 170 is half its height, and p0 is the source, at x = −150. The left wall is 428 px from it and changes nothing at that distance. Step a few hundred points from the stone's outline with RK4, 300 px² a step, and store the line after each step. The edge at area A = (f + k)·π·r² is then a blend of two stored lines.

- With the lip at 100 px, 7 px off round, and r = 50 px: areas exact to 0.001%, ten rings from x = −282 to +194, the last one 23 px wide downstream, no line nearer than 28 px to the upper or lower wall.
- Strokes that keep these walls: x + q·cos(πy / H), forward in the middle and back along the sides; then y + q·(1 − y² / H²), with the distance in x from the source divided by 1 − 2qy / H². Both keep area. At 45 px each the ink reaches +279, so the speed's centre moves from +300 to about +400. With r = 60 px it reaches past +400, through the speed.
- Its price: behind, above and below the stone, lines come as near as 1.6 px, and 79% of the tenth ring's length is under 12 px from the ninth. They must be drawn there as one tone, and the 12 px rule then holds only downstream.

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `logo_zone`, and `Strobe::LIMITER` with a `StrobeClock` for the flashing piece.
- `Shape::Polygon` fills a band between two edges with the even-odd rule, in pieces of at most 8 segments a side: the shader tests every edge for every pixel of the bounds, and one line of 128 segments over 1240 px cost about 0.36 ms of GPU (`common/ribbon.rs`). Add a point where an edge crosses a stroke's axis, unless its corner is rounded.
- FaradayMandala's branch (PR 25) for a rim that carries the revs and the 42 px strobe after its lamp row was removed.
- The prebuild kit in [assets/clusters/suminagashi_marble/prebuild/](../../../../../assets/clusters/suminagashi_marble/prebuild/README.md).

## Commands

Run each through its lane (shared rules). Build `preview-export` on its own: beside `--bin FH6_WheelDash` it is skipped (orch-abstract, 2026-12-22).

```
cargo test -p fh6-clusters suminagashi_marble
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters suminagashi_marble build --set suminagashi_marble
cargo run --release -p preview-export -- --cluster SuminagashiMarble --out D:\FH6\dashes\suminagashi_marble\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\SuminagashiMarble\sequence --frames 30-41
```

## Gaps

- The kit fills polygons with a hard edge. A band with a soft edge of 2 to 3 px needs nested bands, or a paint that reads one number per pixel, the ink area inside that pixel's line: it would draw either map, the soft edge and the merge under 12 px in one pass. Ask the coordinator before the code step, with its GPU cost.
- The hero library's `dielectric` takes no texture, normal map or index. The lacquer's brush drag and the wet stone need a builder of your own in the recipe.
- `Part::extrude` has one bevel and one material, and `Part::dome` is round: lip, ledge, wall and pebble are meshes of your own.
