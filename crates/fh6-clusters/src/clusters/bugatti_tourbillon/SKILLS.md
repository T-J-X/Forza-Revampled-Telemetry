# BugattiTourbillon: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board | `automotive-hardware-parity` (AHP3, AHP5, AHP11), `instrument-motion` (gears reference, section 1, for each mesh), `penpot` MCP on one writer | What stands where from references 02 and 04 at 5x; tooth shape, bevels and hands from 11; how the arms join from 03. Every compare sheet in both orders, at true 1:1 and at one exposure |
| Textures | `comfyui-hero-textures` | The brushing of the right dial's cross, one straight sheet without the seam repaint (`make_patch`), bent round the hub in Blender. The sunray and the turned rings are Blender's own. Stone, ice and carbon are for the later skins. Two notes from Asset check (2026-12-22): use this master for this cross only, because at 1:1 the 4x upscaler has drawn cross marks into it (none reach the plate); and if the cross is ever rendered again, start the picture where its two ends match, because they meet at 12 o'clock as one slightly stronger line |
| Plate and sprites | `film-grade-hardware`, `blender-hero-assets` | The table below, all of it in one render. The film's stills are the bar |
| Code | `rust-best-practices`, `instrument-motion` | `draw.rs`, `train.rs`, `zone.rs`, `art.rs` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blind read of the code render, held limiter, hands against the cross |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs` on the branch: Cycles at 256 samples, three light keys blended by lateral G, highlights rolled off to 0.75. The rows run from the driver inward, as the parts lie in reference 14, then the housing.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Hub | polished stepped collet with a dark bore and a steel pin (`Part::lathe`) | one line of light on each step | none | `hub_cap`; smaller and darker on the small dials | the bore is dark and the pin stands in it |
| Speed hand | steel frame, white inlay at 0.74, an opening where it crosses the rev ring, 0.45 to 0.575 R | polished edge, a shadow of its own that follows the G light | none | `hand_speed` | the rev figure under it shows through |
| Rev hand and the small hands | open steel frame from 0.14 to 0.45 R, then a solid white tip; the small ones steel with a white inlay and a turned cap | as above, the shadow shorter the lower the hand lies | none | `hand_rpm`, `hand_power`, `hand_torque`, `hand_sub` | edges crisp at 3x |
| Speed ring | dished black ring; its figures and long ticks are the tops of light guides that stand through slots | a side wall and a contact shadow on each figure | none | in the plate, the figures raised in code | a figure has a side, not only a face |
| Rev ring and tabs | steel turned along the circle; each tab one plain bar, brushed along its length, six-lobe star screws | lit by place (`REV_STEEL`, `POWER_STEEL`: the steel's share every 3 degrees), polished inner bezel | none | in the plate; the heat runs under the tabs; a figure that lands on an upper tab is cut into it, filled black (`draw::setting`) | dark under every figure, bright at the foot, no hard edge between them |
| Cross, both dials | dark satin steel, faces 0.10 to 0.12, grain fanning out from the hub; rim and arms are one plate, with a wall behind each window's edge; the right one's rim ends in a black groove and a thin polished ring | thin polished bevel; every window ends flat with round corners | the right one: brushing from the hub outwards, ComfyUI seed 25122 (`bugatti_tourbillon_brushing`) | in the plate, and once more as a cover (`bridge`, `bridge_right`) | hands read over it at 4.5:1 |
| Cocks | the cross's own steel, a polished boss round each stone | bevelled legs, a shadow on the wheel below | none | in both covers | no cock brighter than the cross |
| Rubies | clear stone in a dark seat, red to magenta inside one stone (hue 350 to 315), a bright steel pivot in its middle | one small glint; the stone lit unevenly, crimson at the left and nearly black at the lower right (`RUBY_SHADE`) | none | drawn in code (`ruby`) | a stone with depth, not a red dot and not an even ring |
| Side wheels and hub wheels | grey steel; side wheel 30 teeth to 30 px, hub wheel about 32 teeth to 32 px, 4 to 5 px deep in mesh (`toothed_rim`) | the same light all round (`ring_rig`), contact shadow | none | `wheel_centre`, with six-copy tooth blur | the light stays still while the teeth move |
| Right dial's wheels | four spokes, about 50 fine teeth (49 to 53 by fits on references 02 and 11), 24 px to the tip, 0.30 of the radius from the hub; the cross covers part of each | as above | none | `wheel_right`, 52 teeth | a fine edge, not a cog |
| Arms in the ring | five, with straight-grained tops, polished flanks and pinions of ten and twelve leaves (reference 03) | a wide polished bevel, a shadow on what lies below | none | the two long ones `arm_left` and `arm_right`; the other three in the plate | brightest tenth at least 1.3 times the median |
| Sub-dial faces | black, brushed in a sunray as on references 04, 07 and 11; body 0.05 or darker | one soft pair of rays from the key light | none | in the plate: a brushed disc in a turned ring | a sunray beside those references; no weave, no shards |
| Housing | milled aluminium, brushed flats, median 0.30 | polished chamfer all round; the reflection breaks up along the grain | none | in the plate; traced on reference 02, its light fitted to the photo (`CABIN`) | beside `02-natural-aluminium-G04351.png`: ragged ridge edges, black at the horizon |
| Four cut-outs | true holes; the upper two a polished edge over a milled wall, the lower two one polished chamfer | one slope all round, polish 0.28; black inside | none | in the plate | one line of light turns every corner without a knot or a gap |
| Lettering | cut 1/250 and CRAFTED BY TJX, raised 99 – ∞ | light in the cut's far wall | none | built | reads as metal at 3x |

**Cover sprites.** The plate is one picture, so a wheel drawn over it would lie on top of the cross. Each cross with all its cocks is therefore rendered once more as a sprite of its own and drawn over the wheels and the long arms, which run under it as on the car.

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev hand | rpm with its rate | the token needle spring; no lead for 0.15 s after a gear change; at rest on the limiter's peak; held between its last place and the data. Computed for the review's pull: 0 rpm over instead of 241, worst error after the upshift 44 | sprite, 3 light keys | built |
| Speed hand | speed | the same spring, held to the data as well | sprite | built |
| Boost, fuel, tyre, power and torque hands | packet values | the token default spring; power smoothed over 0.10 s | sprites | built |
| Wheel at 12 o'clock | the rev hand's angle x -32/30; in a bounce off the limiter all the revs' wheels rest at its peak (`light_deg`) | 30 teeth: blur from 3 degrees a frame, limit 6 (half a tooth). On the 10,000 rpm scale that is 6,250 and 12,500 rpm/s at 60 frames | sprite under the cover; six-copy tooth blur | built |
| Wheel at 6 o'clock | the speed hand's angle x -32/30 | blur from 3.9 mph a frame, limit 7.7 | the same sprite | built |
| Hub's two wheels | their hand, one for one; the speed hand's lies deeper | a tooth faces a gap: at rest the side wheel stands 6 degrees turned (`mesh_rest_deg`, `mesh_phase` in the gears reference) | sprite of 32 teeth, seen only at the windows' inner ends | built |
| Right dial's wheels | the power hand's angle x -39/52 | 52 teeth: blur from 1.7 degrees a frame, limit 3.5. The 39 of the hidden hub wheel are computed from the wheels' size and distance (35 to 42) | sprite under the cover, same blur | built |
| The two long arms | right one the revs, left one the speed (a reading, no photo proves it) | 1 degree for 6.3 of the hand, 42 in all; teeth 2.3 degrees apart (fitted on reference 11); still at a steady speed | two sprites of their own about their pivots, not in the plate | built |
| Sector, lever and short arm | not known | none until the film shows it | in the plate | stand still |
| Heated ring | revs against the shift point | tempered steel, straw to blue, up to the hand; on the limiter up to `light_rpm()` | kit | built |
| The ring's white line and its figures | the revs | the line from 0 up to the hand, under the heat; a figure lights up once the hand has passed it (levels in [AGENTS.md](AGENTS.md), The rev limiter) | kit | built |
| Limiter | the flashing 28 px read `limiter_light_on`; ring, line and gear read `limiter_held`, the kit's 0.5 s hold | ring steady red, 28 px of the line at 10 Hz (dark between two bounces), gear at 2 Hz | kit | built |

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

- No cover glass over the dials: reference 02 shows no reflection, and one would lie over the figures.
- The hood view does not exist, by design.
- The kit has no gear train, and the hero library no toothed arm, pinion or cock. Write them in this folder and this recipe, and name them in the handover, so that the coordinator can lift them out.
