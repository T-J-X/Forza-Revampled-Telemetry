# CymaticResonanceField: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). R is the plate's radius: 560 px in the cockpit, 500 px in the hood.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Plates | `film-grade-hardware`, `blender-hero-assets` | The table below. Two light groups per view, balanced on the CPU |
| Board r1.3 | `penpot-uiux-design`, `fh6-hmi-design-rules`, `fh6-visual-review` | Every visible change since r1.2 on one board (`TASK.md` item 2) |
| Sand macro | `comfyui-hero-textures` | Done: candidate b, seed 280202. Optional: divide by a 128 px blur, its top half is 7% brighter |
| Code | `rust-best-practices`, `instrument-motion` | `lip.rs`, `plate.rs`, `sand.rs`, `mod.rs`. Write each mover's test before you draw it |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Glance on the sand itself; held shift against held limiter; mapping on the diesel, V12, rotary and EV of `RESEARCH.md` section 14 |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-psychedelic |

## Blender plan

Recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`; the version that made the plates is only in the worktree. Cycles, 192 samples, tilted orthographic camera (`Frame::ortho_tilt`) at 2 px per 4K px, 16-bit masters. The parts stand in the order of their layers, the lowest first; 1 px is 0.50 mm.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Plate wall | aluminium, 8 px (4 mm), bead-blasted, anodised black | shows only through the front glass; light enough to stand off the gap | bead | rendered; lost behind the lip | a dark grey band under the chamfer, in front |
| Rim chamfer | bare aluminium, 45°, 6 px, polished at .15 | in front it mirrors what stands 76° up on the driver's side, where the rig has no lamp: give it a box (step 2). It gleams on the light's side and goes dark opposite, brightest at least 7 times the darkest | none | rendered; hardly shows | one bright line inside the glass |
| Plate face | black anodised aluminium, lapped in rings (`mat::spun`, roughness .30) | a faint fan of sheen round the nut, inside 0.55 R; the sand's ring stays dark; the same exposure in all three keys | rings, no image | rendered; the -160° and -110° keys go silver | black metal in every key; linear luminance at most .004 (median) and .013 (p95) from 0.60 to 0.97 R, .05 (p95) inside 0.55 R |
| Air gap | 6 px of nothing between rim and lip | black | none | modelled | an unbroken dark line, at 3 and 9 o'clock too |
| Glass lip | smoked glass 4 px thick, 16 px high on screen (13 in the hood); top edge ground and fire-polished | a thin bright top edge all round; the cells sit behind its face | none | rendered; reads as black plastic with broken blotches at the upper left | you see the plate's wall and chamfer through it; the top line does not break |
| Washer | polished steel, 14 to 34 px radius, 2 px high | contact shadow on the plate | none | rendered | a part of its own under the nut |
| Centre nut and cap | knurled steel body, 52 px across, polished top; domed chrome cap | one named reflection on the cap | none | rendered; reads as real metal | knurls distinct, no sand drawn over it |
| Sand | dry quartz, each grain its own brightness and glint | grains on the key's side slightly brighter; a 1 to 2 px dark contact on the plate | sand macro b, 896 px, passed Asset check 2026-12-16; it gives the spread of brightness | two sheets computed by the recipe (`sand_cockpit.png`, `sand_hood.png`), not yet checked | round grains at least 2 px high, not dashes and not an outline |

Sand positions are always the model's, never a texture's.

**Light it once, balance it on the CPU** (measured on the masters, computed from `hero/rig.rs`, 2026-12-22):

1. `Scene::swing` turns every lamp and the studio image with the key, so the recipe cannot lower two keys alone. On -160° the strip `kick` comes 25° beside the plate's mirror line: alone it gives a p95 of 1.2. No lamp gives a median over .01 there, so the silver over the whole face is the studio image. On -110° the key itself is mirrored.
2. So each lamp group is a render of its own (`Lamps` in the recipe): what stands still, the key at its three places, the lamps for the edges, the lit light guides. Each is drawn twice, with the lapped face and with the face black; the difference is the light the face gives back. All of them 3 stops under, so that no glint clips. A frame takes 6 s on the 3070, a view 13 frames.
3. `compose.rs` joins them in linear light. Nut, chamfer and lip take every group in full. The face's light gets a weight that falls from the nut (0.15 R) to the sand (0.60 R), solved for each group from the limits in the table; then the knee (.20 towards .34), dither and 8 bit. The recipe measures the finished file and stops above a limit. A missed limit costs a minute of CPU, not a render.
4. The lamps for the edges stand where the edges mirror them (`mirrored()`): a 45° chamfer shows the driver a line of the room from the horizon behind the plate over the zenith to 76° up in front; upright glass shows what lies 14° (cockpit) or 10° (hood) under the plate. Lamps side by side along both lines, their power falling 10 to 1 from the front left to the right, give an unbroken edge without the square ends of single boxes. A strip 8° up behind the plate draws the far rim.
5. The light guides are rendered too, lit white: the cells in one render, the limiter's jewel in another, because the jewel stands over the ends of the last two cells, which close to the normal 12 px gap at the seam (board r1.2). The recipe writes them as `cells_<view>.png` and `jewel_<view>.png`, white over black, for the cluster to add in the colour of the state. Their image on the sand's ring stays at or under .03 (p95).

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Lip cells | rpm over idle to limiter; `limiter_held` | up at once; down by decay, 25 ms; snap to the target under 1e-4; half their light while the limiter is held | kit polygons | built 2026-12-22, tested at 60, 120 and 144 Hz |
| Ring light on the face | the lit cells of the far arm | no motion of its own: the cell's level times .27 (cockpit) or .39 (hood) at the far rim, gone 24 px nearer; at most .03 where sand lies | kit gradient, clipped to the face | proposal, board r1.3 |
| Shift ring | `shift_rpm`, `no_shift_cue` | steady, released 120 rpm lower | kit, shift token of the family | built 2026-12-22 |
| Limiter jewel | `on_limiter` | 10 Hz, lit on frame 1; 2 Hz breath with reduced flash | kit, 28 px, no bloom | built 2026-12-22 in all three limiter styles |
| Sand warmth | `limiter_held` (PR 183) | linear, 0.25 s each way, 80% toward shift at equal luminance | tint | built on the held limiter |
| Mode change | rpm band, 120 rpm hysteresis; (2,2) while the limiter is held | 0.3 s. Proposal: old figure out over the first 0.12 s, new one in after it, so that two never stand at half light | two images | built as one cross-fade |
| Throw | `gear` | a grain leaves at the plate's own speed: height 34 px × W², time 0.12 s × \|W\|, W the new mode at its place; a grain on a new nodal line stays | circles, a pool of 600 | built with one height for all; lands on the old mode, because the rpm has not dropped yet on that frame |
| Landing | the throw | two hops, 8 px in 0.06 s, then 2 px in 0.03 s, none past rest: restitution 0.5, a guess. 2 mm glass balls on brass give [0.76 to 0.80](https://pmc.ncbi.nlm.nih.gov/articles/PMC7079616/); for sand on aluminium no value was found | the same pool | proposal |
| Figure angle | `g_lat`, latched | 20° at 1 g, in steps of 10° | one picture per step, mirrored for the other side | built 2026-12-22 |
| Light on the plate | `g_lat` | `VirtualLight`: 25° at 1.5 g, 0.150 s, critically damped | cross-fade of three keys | built, waits for the plates |
| Gear, speed | `gear`, `speed` | `HeroGear`; hysteresis 0.6 | kit | built |

At idle nothing moves. A rebuilt or re-shown dash snaps: no throw is replayed.

**How a figure settles** (the recipe's `sand.rs`, 14,000 grains, built and measured 2026-12-22):

1. **Drive.** A line of width w needs Γ = 2 ÷ (w × the slope of W across it). Take w = 0.028 R; at 0.015 R the figures with rings and spokes, (1,1), (2,1) and (2,2), read only 2.2 to 2.6:1. (2,0) 36, (3,0) 24, (4,0) 18, (5,0) 14, (6,0) 12; (0,1) 31, (0,2) 26, (1,1) 73, (2,1) 36, (2,2) 46. While the figure forms the drive rises to twice that, as a demonstrator turns it up: at a fixed drive the grains of a spoke lie as dense at the two edges of the strip as on the line, and at 1:1 the spoke reads as two lines. With the rise they lie 1.5 to 4 times as dense on the line.
2. **Sow** only where the plate throws, outside the radius at which Γ|W| reaches 1: (2,0) 0.15 R, (3,0) 0.29, (4,0) 0.40, (5,0) 0.48, (6,0) 0.55; ring figures everywhere.
3. **Sow again** each grain that stops more than 0.014 R off its nodal line, half the widest bar. The still strip widens towards the centre, and with 0.027 R the inner end of every spoke forked in two; now it thins out to single grains. Twelve rounds leave none off it.
4. **Splat upright:** tilt the position, keep the dot round (σ about 0.85 px), at 1:1 in screen px. On a plate at .004 the lines then read 3.0:1 ((1,1)) to 3.9:1 ((2,0)) at the glance, as a median; the hood is within .2 of that. (2,2) needs 28,000 grains for 3.0:1 and has 2.6 with 14,000. The weakest quarter of a figure, the front and back of a ring or the inner end of a spoke, reads 2.2:1 or more.

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`; `fh6_kit::StrobeClock` for the jewel; the kit's logo code.
- Live grains are ruled out by the kit's instance limit (`RESEARCH.md` section 13), and pictures made at load get new ids each time the dash is built, which `dash_gates` refuses. So the recipe writes one sheet per view (26 pictures at 1:1: eight figures at 0°, 10° and 20°, two of rings alone; 3384 x 2520 and 3024 x 1638 px, 54 MB in memory) and `grains.bin`, the places of the 600 grains of each figure that fly. A lean to the left is the mirrored picture.
- `D:\FH6\dashes\cymatic_resonance_field\masters\prebuild-worktree\` holds an older anodised swatch and grain maps; origin not recorded, so do not ship them.

## Commands

Run each through its lane (shared rules). Boxes on the sand's ring for `probe`: 140,314,360,100 and 1040,106,280,90 on the cockpit master, 131,219,322,80 on the hood's.

```
cargo test -p fh6-clusters cymatic
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field
cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field --only sand_figures
cargo run --release -p preview-export -- --cluster CymaticResonanceField --out D:\FH6\dashes\cymatic_resonance_field\renders\<date>_<label>
cargo run --release -p visual-review -- probe <plate.png> --straight --region X,Y,W,H
cargo run --release -p visual-review -- flash <render folder>\CymaticResonanceField\held_sequence --frames 45-71
```

## Gaps

- Shared hero library: no light groups (this recipe renders them as scenes of their own), and no lamp that stands still while the key swings. `Rig::hero` is made for a camera straight above: its `rim` (14° up) and `kick` (18°) stand where a plate tilted 76° to 80° mirrors.
- Kit: no image can be made after load, because `upload_rgba8` needs the device and `update` gets none.
- `RESEARCH.md` has no section "Housing in the wheel delete"; its section 17 says the plate floats on black.
