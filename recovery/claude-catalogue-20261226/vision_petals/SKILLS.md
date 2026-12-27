# VisionPetals: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Render the pushed head | `fh6-visual-review` | The exes come from GitHub (Commands). 1:1 crops of one petal and of two |
| Studio strips and lens proof | `film-grade-hardware`, `blender-hero-assets` | The Blender plan below. Optical rules: [optics.md](../../../../../docs/specs/optics.md) |
| Board v4 | `penpot` MCP on one writer, `fh6-hmi-design-rules` | One row for all that can be seen, the lens proof and the Watch beside it |
| The glass in code | `rust-best-practices`, `optical-oled-physics-audit` | `mod.rs` on the branch: `draw_pool`, `draw_lines`, `draw_glass`, `COCKPIT`, `LENS_KEY_SHARE`; and `lines.rs` |
| The limiter in code | `instrument-motion` | Built: `RevInstrument`, `draw_corolla`, `CROWN_DEG`, `CROWN_GLOW`. `with_own_shift` gives the family's violet only to a brand that flashes white or red; from the next board on `Palette::with_family_shift()` gives it to every car (shared rules, section 4) |
| Direction check | `fh6-visual-review`, `optical-oled-physics-audit` | 3x crops of every overlap beside the lens proof |
| Verify | `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift, held limiter, ten petals, a low and a high revving car |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by Orchestrator · Abstract |

## Blender plan

The kit computes the live glass, so Blender makes two things: the light it mirrors, and the proof of what the stack should look like. The proof holds the parts below in one `Scene`, each at its true height.

| Part, from the seat up | Material and finish | Light and edge | Build with | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Seat with the ring scale | black plate, a 2 px line for every 1000 rpm at 0.18, the blue pool under the open flower | lit from below, no edge of its own | emitting rings and disc in the recipe; live: `draw_pool`, the rings by `lines.rs` | both built (`3b630388`); not rendered yet | the rings are whole and unbent on the black |
| Petals: lowest, middle, top | bare polished sapphire, n 1.768, flat polished underside; no coating, so each face keeps its 7.7% | three levels with a real gap; a 3 px polished bevel at 43 degrees, which mirrors the middle of the horizon ring | `Part::lathe` with the kit's dome formula, `mat::sapphire()` with its film off; live: `Piece::dome`, and `Piece::arc` for the bevel | five tries: 3 and 4 have shards and slivers, 5 fuses the petals; no order and no bevel yet | each ring once under each lens; the top rim runs through, the lower one jumps and dims at it |
| Core seat | matt black, opaque, r 70 | its edge lies under the gear lens | live: `draw_glass` | opaque since `3b630388`; not rendered yet | nothing behind the numeral |
| Gear lens | the same sapphire, r 80, 24 px on 8: 1.05 times | the same bevel, a third of the key light | live: `draw_gear`, a glass layer of its own | built, no bevel | no glint on a stroke of the numeral |
| Corolla | a groove in black glass, r 234, 10 px wide | a hairline on its outer lip | live: `draw_corolla` | built | dark at rest |
| Speed dome and G seat | the same sapphire: 14 px on 6 at r 112 (1.01 times), 26 on 8 at r 78 (1.07 times) | one thin rim; one soft window that ends on the glass, 0.35 at most | live: `draw_glass`, with the clear glass of the gear lens | built; the highlight stands still at 1.00 | a dome with a lit edge, not a black disc |
| Studio environment | black room, two soft strips, a horizon ring 9 degrees high, dusk plate v4 (seed 51203) at about 1% of the key | warm key upper left, 40 degrees up; cool strip lower right, 25 degrees up; peak radiance 9.85 | the recipe: `PANELS`, `CAP_FADE_DEG` | built, `11386831`; its PASS was withdrawn on 2026-12-22 (seam damage in the sky). Soft strip ends are in the recipe since `3b630388`; plate and map are made again with the seam fix (on `main`) | no glint ends in a straight cut; no line on a grazing rim |

- **One size, two lenses.** `Part::crystal` has a crown shaped like a parabola: 28 px on 10 enlarge 1.08 times there, and 1.04 times in the kit, whose dome is an ellipse. Lathe the proof from the kit's formula (optics.md section 2), or it proves another lens.
- **Render both cuts side by side:** 28 px on 10 (1.04 times) and 58.5 px with no base (1.14). The studio is dark within 44 degrees of the viewer (`VIEWER_CLEAR`), so only a face tilted over 22 degrees mirrors it: the outer 17 px of a petal in the first cut, the outer 43 px in the second.
- **The mesh:** each dome a closed solid, smooth and finely divided, 1536 samples as in try 2, fireflies clamped, and never a voxel union.
- **What to hold it against:** the film's still `06-white-ceramic-G05692.png` gives the finish of one clear dome, a thin rim and one soft window, but not the level: its rim stands at 0.005. A photo of real lenses that overlap on a printed scale is still missing (TASK.md, "While you wait").

## Motion plan

Constants marked "code" are in `mod.rs` at `3b1bd728`; "ruled" is Lead · Design's answer of 2026-12-22; "proposal" is not built.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Petals open | rpm between idle and the shift point | ribbon spring (0.070 s, damping 0.9) with feed-forward, 60 rpm of backlash (code) | kit domes | built |
| Flower turns | the same opening | one pitch, 360 / N degrees, times d / R, anticlockwise (code) | kit domes | built; the Watch's own turn is not measured |
| The print under a petal | the petal's place | its image slides against the petal by the magnification less one: 4 px of the 110 at 1.04 times, 15 px at 1.14 (computed) | `lines.rs` for the rings, the kit's refraction for the pool; the scale itself never moves | built, the pool at 1.04 times; not rendered yet |
| A petal joins or folds | gear change of one step | `snap` spring (0.102 s, damping 1) on the pitch; the new petal leaves petal 0, a dropped one folds back into it; more than one gear jumps (code) | kit domes | built |
| Order of the petals | the petal's number | even petals over odd ones, and in each group the lower number on top (`above` in `lines.rs`); a gear change never turns two petals round | the stretch of a bevel under a higher petal is an arc of its own, bent and at 0.845 of the light; a glass layer for each group only if that is not enough | the rings follow it (`3b630388`); the bevels are to build |
| Flower leans | lateral G | even petals 2 px and odd ones 4 px per g on the G spring, held at 1.5 g (code); by group of the order instead, 2, 3 and 4 px (proposal) | position only; the numeral stays still | built by number |
| Pool of light | throttle | 0.8 + 0.2 x throttle on the `fast` spring (code) | kit gradient | built; reads as flat teal |
| G marker | lateral and long G | G spring (0.168 s, damping 0.9), stops on the 1 g ring; the value holds within 0.06 g (code). Its sign is a ball's, not a bubble's, and stays | kit | built as a bubble; to be drawn as a ball (TASK.md, item 3) |
| Studio light | lateral and long G | swings 25 degrees at 1.5 g; the key leans 6 degrees per g (code, `VirtualLight`) | the glass's own reflection | built |
| Corolla: build-up and shift | `ShiftLights::update_split` | the arc follows the revs; the whole ring lights on the exact frame and lets go 120 rpm under the shift point (code) | kit arcs | built |
| Corolla: broken ring | `limiter_held` | steady in the shift violet, 0.5 s past the last limiter frame, ended at once by a gear change (ruled; PR 183) | kit arcs | built (`3b630388`) |
| Limiter piece | `on_limiter` in Strobe, `limiter_held` in Breath and Steady | 10 Hz, half on, lit on its first frame; a 2 Hz breath with reduced flash, simply lit in Steady. White-hot, 8 degrees at the crown: 33 px, and 4 px of glow at each end at most (ruled) | kit arc | built (`3b630388`; Breath and Steady in `b835fc5d`) |
| Gear numeral | gear | whole on its frame, no pulse on the limiter (ruled): `HeroGear::update(gear, 0.0, dt)` | kit text | built, without the pulse since `3b630388` |
| Digits | speed | hold with hysteresis 0.6 (tokens) | kit text | fixed at `83cfb422`; no render of it yet |
| After a pause or a view change | a gap of 0.09 s or more | every spring starts at its target | none | proposal: the code clamps the step at 0.25 s and does not jump |

## Reuse

- `common::HeroGear` (without its limiter pulse), `ShiftLights::update_split`, `VirtualLight`, `label` for the logo zone.
- `fh6_kit::optics`: `Profile::magnifier` cuts a dome for a magnification; `contact_magnification` and `view_through` say where the print must appear, for the tests.
- `lines.rs`: one ring under a flower of lenses, bent once by the lens on top and dimmed by every lens over it, solved on the CPU with its width and its share of light. Offer it to `common/` after the merge: other glass dashes print scales under lenses too.
- FaradayMandala's `draw_strobe` (PR 25): a ring that holds steady while one end piece strobes inside 42 px.
- `fh6_kit::OpticalGlass`; the note "Stacked floating pieces" in optics.md is on this branch only.

## Commands

Run each through its lane (shared rules). The exes are the ones GitHub built for your pushed head.

```
bash ~/Documents/Dash_Tools/bin/gh-check.sh --exes C:/fh6-targets/vision_petals/gh
<exes>\preview-export.exe --cluster VisionPetals --out D:\FH6\dashes\vision_petals\renders\<date>_<label>
<exes>\preview-export.exe --cluster VisionPetals --max-rpm 4500 --out <render folder>
<exes>\asset-forge.exe --masters vision_petals build --set vision_petals
<exes>\visual-review.exe flash <render folder>\VisionPetals\held_sequence --frames 45-71
cargo run -p mock-udp -- --scenario sim_diesel_governed --sim-script pull
cargo test -p fh6-clusters vision_petals
```

## Gaps

- The kit's glass layer adds its pieces up. `lines.rs` takes the rings out of that sum, but a crescent under a higher petal still stands at full light. A layer in which a later piece covers an earlier one would mend both.
- Every dome of the kit ends in an upright wall. A lens with a finite edge angle does not exist there; the bevel covers it.
- No ready rig in asset-forge renders clear domes over a lit scale. The five lens tests are scratch scripts; other glass dashes need the same rig.
- No tool holds a chosen gear: `preview-export` has the four states. Ten petals come from the live bench with the ten-speed car of `mock-udp`.
