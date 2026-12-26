# BugattiTourbillon: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v2.9d | `automotive-hardware-parity` (AHP3, AHP5, AHP11), `instrument-motion` (gears reference, section 1, for each mesh), `penpot` MCP on one writer | What stands where from references 02 and 04 at 5x; tooth shape, bevels and hands from 11; how the arms join from 03. Every compare sheet in both orders, at true 1:1 and at one exposure |
| Textures | `comfyui-hero-textures` | The aluminium skin needs one, the sub-dial frost, and it is made again: one plain SDXL job and the 4x upscale, without asset-forge's seam step, the 1024 px base kept beside it for A12 (Project Lead, 2026-12-22). Stone, ice and carbon are only for the later skins |
| Plate and sprites | `film-grade-hardware`, `blender-hero-assets` | The table below, all of it in one render. The film's stills are the bar |
| Code | `rust-best-practices`, `instrument-motion` | `draw.rs`, `train.rs`, `zone.rs`, `art.rs` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blind read of the code render, held limiter, hands against the cross |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs` on the branch: Cycles at 256 samples, three light keys blended by lateral G, highlights rolled off to 0.75. The rows run from the driver inward, as the parts lie in reference 14, then the housing. Item numbers are those of [TASK.md](TASK.md).

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Hub | polished stepped collet with a dark bore and a steel pin: 14, 7.5 and 3 px radius (`Part::lathe`) | one line of light on each step | none | `hub_cap` has collar, bore and pin, but small and without a step: 11.5, 5 and 3.4 px: item 1 | the bore is dark and the pin stands in it |
| Speed hand | steel frame, white inlay at 0.74, an opening where it crosses the rev ring, 0.45 to 0.575 R | polished edge, a shadow of its own that follows the G light | none | solid with a hairline (`baton_hand`): item 1 | the rev figure under it shows through |
| Rev hand and the small hands | open steel frame from 0.14 to 0.45 R, then a solid white tip; the small ones steel with a white inlay and a turned cap | as above, the shadow shorter the lower the hand lies | none | built; the rev hand's opening ends at 0.32: item 1 | edges crisp at 3x |
| Speed ring | dished black ring; its figures and long ticks are the tops of light guides that stand through slots | a side wall and a contact shadow on each figure | none | built | a figure has a side, not only a face |
| Rev ring and tabs | steel brushed along the circle; tabs brushed along their length, six-lobe star screws | polished inner bezel, a 1 px fold line on each tab | none | built, and the heat runs under the tabs; its join between 0 and 4 is item 3 | the grain follows the ring, the fold shows |
| Cross, both dials | dark satin steel, faces 0.10 to 0.12, grain fanning out from the hub; rim and arms are one plate, with a wall behind each window's edge | thin polished bevel; every window ends flat with round corners | none | the windows run to a point (`x_windows`): item 1 | hands read over it at 4.5:1 |
| Cocks | the cross's own steel, a polished boss round each stone | bevelled legs, a shadow on the wheel below | none | centre built (`jewel_bracket`), at nearly three times the cross's tone; right dial has none: item 1 | no cock brighter than the cross |
| Rubies | clear stone in a dark seat, red to magenta inside one stone (hue 350 to 315), a bright steel pivot in its middle | one small glint, a lit far edge | none | one flat hue, 347, on the render of 2026-12-16: item 3 | a stone with depth, not a red dot |
| Side wheels and hub wheels | grey steel; side wheel 30 teeth to 30 px, hub wheel about 32 teeth to 32 px, 4 to 5 px deep in mesh (`toothed_rim`) | the same light all round (`ring_rig`), contact shadow | none | a third side wheel to remove, both hub wheels missing: item 1 | the light stays still while the teeth move |
| Right dial's wheels | four spokes, about 50 fine teeth (49 to 53 by fits on references 02 and 11), 24 px to the tip, 0.30 of the radius from the hub; the cross covers part of each | as above | none | 18 teeth, 18 px, whole: item 1 | a fine edge, not a cog |
| Arms in the ring | five, with straight-grained tops, polished flanks and pinions of ten and twelve leaves (reference 03) | a wide polished bevel, a shadow on what lies below | none | traced on reference 02 (`Part::extrude`, `rack_steel`), in pieces: items 1 and 3 | brightest tenth at least 1.3 times the median |
| Sub-dial faces | black frosted paint, plain | the same in all three keys, only a soft sheen moves | frost master, 4096 px; it came BACK on A12 | built; the new frost is item 3 | no weave, no shards, no pattern that comes and goes |
| Housing | milled aluminium, brushed flats, median 0.30 | polished chamfer all round; the reflection breaks up along the grain | none | retraced on reference 02, its light fitted to the photo (`CABIN`); metals in test: item 3 | beside `02-natural-aluminium-G04351.png`: ragged ridge edges, black at the horizon |
| Four cut-outs | true holes with milled walls | a lit wall on the light's side, black inside | none | retraced: item 2 | the wall has a visible depth, not a line |
| Lettering | cut 1/250 and CRAFTED BY TJX, raised 99 – ∞ | light in the cut's far wall | none | built | reads as metal at 3x |

**Cover sprites.** The plate is one picture, so a wheel drawn over it lies on top of the cross. Render each cross with all its cocks once more as a sprite of its own (`x_frame` and `jewel_bracket`, in place of `brackets`) and draw it over the wheels. Then the hub's wheels and the right dial's larger ones run under the cross, as on the car, and `LEVEL_BRACKETS` is no longer needed.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev hand | rpm with its rate | the token needle spring; no lead for 0.15 s after a gear change; at rest on the limiter's peak; held between its last place and the data. Computed for the review's pull: 0 rpm over instead of 241, worst error after the upshift 44 | sprite, 3 light keys | built but for the hold to the data: item 6 |
| Speed hand | speed | the same spring, held to the data as well | sprite | built but for the hold to the data: item 6 |
| Boost, fuel, tyre, power and torque hands | packet values | the token default spring; power smoothed over 0.10 s | sprites | built |
| Wheel at 12 o'clock | the rev hand's angle x -32/30 | 30 teeth: blur from 3 degrees a frame, limit 6 (half a tooth). On the 10,000 rpm scale that is 6,250 and 12,500 rpm/s at 60 frames | sprite under the cover; six-copy tooth blur | turns 0.297 with the hand: item 6 |
| Wheel at 6 o'clock | the speed hand's angle x -32/30 | blur from 3.9 mph a frame, limit 7.7 | the same sprite | follows the revs: item 6 |
| Hub's two wheels | their hand, one for one; the speed hand's lies deeper | a tooth faces a gap: at rest the side wheel stands 6 degrees turned (`mesh_rest_deg`, `mesh_phase` in the gears reference) | sprite of 32 teeth, seen only at the windows' inner ends | missing: items 1 and 6 |
| Right dial's wheels | the power hand's angle x -38/50 | 50 teeth: blur from 1.8 degrees a frame, limit 3.6. The 38 of the hidden hub wheel are computed from the wheels' size and distance (35 to 42) | sprite under the cover, same blur | 18 teeth, 0.3 with the hand: items 1 and 6 |
| The two long arms | right one the revs, left one the speed (our reading) | 1 degree for 6.3 of the hand, 42 in all; teeth 2.3 degrees apart (fitted on reference 11) | in the plate; two sprites about their pivots if they are to move | stand still: open question |
| Sector, lever and short arm | not known | none until the film shows it | in the plate | stand still |
| Heated ring | revs against the shift point | tempered steel, straw to blue, up to the hand | kit | built |
| Limiter | the flashing 28 px read `on_limiter`; ring and gear read `limiter_held`, the kit's 0.5 s hold (PR 183) | ring steady red, 28 px of the line at 10 Hz, gear at 2 Hz | kit | built, all on `on_limiter`: item 8 |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `ShiftLights` (its latch only), `VirtualLight`, `label` for the logo row.
- `toothed_rim` in the recipe makes every wheel here: only its radii and tooth count change. `visual-review unwrap` counts the teeth and shows whether a rim runs true round its pivot (IM4, IM6).
- PaganiHorologerie's branch (`claude/laughing-goldwasser-e3ac26`) has the tooth blur (`Spin` in `porthole.rs`) and a hand held to the data (`Needle` in `needles.rs`). `approach` in `common/tach.rs` does the same and is private: copy it with its test. Its light rig, `ring_rig`, is in this recipe already.
- The seven skins' plates and ComfyUI masters are in `D:\FH6\dashes\bugatti_tourbillon\skins\` and `D:\FH6\dashes\bugatti_tourbillon\masters\comfyui\`. The obsidian and glacier ice there carry the seam step's shards: make them again before use (Project Lead, 2026-12-22).

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters bugatti_tourbillon
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon
cargo run --release -p preview-export -- --cluster BugattiTourbillon --out D:\FH6\dashes\bugatti_tourbillon\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\BugattiTourbillon\sequence --frames 30-41
```

## Gaps

- No cover glass over the dials yet: `fh6_kit::OpticalGlass` is the way, and its cost has to fit the 0.5 ms budget.
- The hood view does not exist, by design.
- The kit has no gear train, and the hero library no toothed arm, pinion or cock. Write them in this folder and this recipe, and name them in the handover, so that the coordinator can lift them out.
