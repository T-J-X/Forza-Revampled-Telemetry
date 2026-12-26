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
| Sand | dry quartz, each grain its own brightness and glint | grains on the key's side slightly brighter; a 1 to 2 px dark contact on the plate | sand macro b, 896 px, passed Asset check 2026-12-16 | file committed; the code does not read it | round grains at least 2 px high, not dashes and not an outline |

Sand positions are always the model's, never a texture's.

**Light it once, balance it on the CPU** (measured on the masters, computed from `hero/rig.rs`, 2026-12-22):

1. `Scene::swing` turns every lamp and the studio image with the key, so the recipe cannot lower two keys alone. On -160° the strip `kick` comes 25° beside the plate's mirror line: alone it gives a p95 of 1.2. No lamp gives a median over .01 there, so the silver over the whole face is the studio image. On -110° the key itself is mirrored.
2. Render two scenes per view with `passes.swing` off. The studio: `sky`, `sky2`, `rim`, `kick` and `hdri_rot` at their rest places, and one soft box more for the front chamfer: azimuth 90°, 76° up, 1.6 x 1.6, power .14 x `RIG_POWER`. The rig leaves that chamfer at .003 and a stronger sky does not reach it; the box lifts it to .2 to .8 from 75° to 105°, a gleam 290 px long, and adds .001 to the sand's ring (computed). The keys: all three at once, pure red, green and blue by `Light::tint`, with `hdri` 0. The metals are near neutral, so each channel holds one key; take their tint back from the studio scene. The Bugatti recipe parts its lamps the same way (`digital_scene`, commit `ec65a6fa`).
3. Compose the three runtime plates in linear light in the recipe. Nut, chamfer and lip take both groups in full. On the face each group gets a weight per key that changes softly with the radius, solved from the limits in the table. Inside 0.55 R the rest key has .045 (cockpit) and .056 (hood) today: match the two swing keys to it. The studio needs a weight too, because alone it gives the ring a p95 of .018 in the cockpit. Then `img::cap_highlights` with knee .20 and cap .35. Let the recipe measure the face and stop above a limit. A missed limit then costs a minute of CPU, not a render.
4. Lip: `SMOKE` of .16 to .19 lets less than a fifth of the light through one wall. Start at .45 and pick from three values on a 1024 px crop of the front rim. Build it with `Part::lathe` and a `Profile::round` of 2 px on top. The blotches are the square ends of soft boxes in a mirror-smooth wall: give the lip nine soft lamps 30° up, power .08 x `RIG_POWER`, one every 30° without the three behind the far rim, which the face mirrors (together p95 .002 on the sand's ring, computed).

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Lip cells | rpm over idle to limiter; `limiter_held` | up at once; down by decay, 25 ms; snap to the target under 1e-4; half their light while the limiter is held | kit polygons | built, to fix: `animating()` asks whether the level is between 0 and 1, so it stays true at any steady rpm. Compare the level with its target |
| Ring light on the face | the lit cells of the far arm | no motion of its own: the cell's level times .27 (cockpit) or .39 (hood) at the far rim, gone 24 px nearer; at most .03 where sand lies | kit gradient, clipped to the face | proposal, board r1.3 |
| Shift ring | `shift_rpm`, `no_shift_cue` | steady, released 120 rpm lower | kit, shift token | built in the pale `shift_lamp`; the board wants the saturated token |
| Limiter jewel | `on_limiter` | 10 Hz, lit on frame 1; 2 Hz breath with reduced flash | kit, 28 px, no bloom | to build; the code strobes the whole ring, the worktree 4 cells an arm |
| Sand warmth | `limiter_held` (PR 183) | linear, 0.25 s each way, 80% toward shift at equal luminance | tint | built on `on_limiter`: change it |
| Mode change | rpm band, 120 rpm hysteresis | 0.3 s. Proposal: old figure out over the first 0.12 s, new one in after it, so that two never stand at half light | two images | built as one cross-fade |
| Throw | `gear` | a grain leaves at the plate's own speed: height 34 px × W², time 0.12 s × \|W\|, W the new mode at its place; a grain on a new nodal line stays | circles, a pool of 600 | built with one height for all; lands on the old mode, because the rpm has not dropped yet on that frame |
| Landing | the throw | two hops, 8 px in 0.06 s, then 2 px in 0.03 s, none past rest: restitution 0.5, a guess. 2 mm glass balls on brass give [0.76 to 0.80](https://pmc.ncbi.nlm.nih.gov/articles/PMC7079616/); for sand on aluminium no value was found | the same pool | proposal |
| Figure angle | `g_lat`, latched | 20° at 1 g, in steps of 10° once the maps are baked upright | one map per step | built as one affine |
| Light on the plate | `g_lat` | `VirtualLight`: 25° at 1.5 g, 0.150 s, critically damped | cross-fade of three keys | built, waits for the plates |
| Gear, speed | `gear`, `speed` | `HeroGear`; hysteresis 0.6 | kit | built |

At idle nothing moves. A rebuilt or re-shown dash snaps: no throw is replayed.

**How a figure settles** (`settle()` in `sand.rs`, simulated 2026-12-22 with its own walk and 14,000 grains):

1. **Drive.** A line of width w needs Γ = 2 ÷ (w × the slope of W across it). Take w = 0.028 R; at 0.015 R the figures with rings and spokes, (1,1), (2,1) and (2,2), read only 2.2 to 2.6:1. (2,0) 36, (3,0) 24, (4,0) 18, (5,0) 14, (6,0) 12; (0,1) 31, (0,2) 26, (1,1) 73, (2,1) 36, (2,2) 46. The drive stays fixed while the figure forms; the grains then lie densest on the line itself, not at its edges.
2. **Sow** only where the plate throws, outside the radius at which Γ|W| reaches 1: (2,0) 0.15 R, (3,0) 0.29, (4,0) 0.40, (5,0) 0.48, (6,0) 0.55; ring figures everywhere.
3. **Sow again** each grain that stops more than 0.027 R off its nodal line. At most three rounds leave under 3% off it.
4. **Splat upright:** tilt the position, keep the dot round (σ about 0.85 px), at 1:1 in screen px. On a plate at .004 the lines then read 3.0:1 ((1,1)) to 3.9:1 ((2,0)) at the glance, as a median; the hood is within .2 of that. (2,2) needs 28,000 grains for 3.0:1 and has 2.6 with 14,000. The weakest quarter of a figure, the front and back of a ring or the inner end of a spoke, reads 2.2:1 or more.

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`; `fh6_kit::StrobeClock` for the jewel; the kit's logo code.
- Live grains are ruled out by the kit's instance limit (`RESEARCH.md` section 13): the sand is baked at load, one image per figure. Upright grains need one per view and angle step too: 84 MB of RGBA8 for five steps, 52 MB for three, against 29 MB today. Time the load, then choose.
- `D:\FH6\dashes\cymatic_resonance_field\masters\prebuild-worktree\` holds an older anodised swatch and grain maps; origin not recorded, so do not ship them.

## Commands

Run each through its lane (shared rules). Boxes on the sand's ring for `probe`: 140,314,360,100 and 1040,106,280,90 on the cockpit master, 131,219,322,80 on the hood's.

```
cargo test -p fh6-clusters cymatic
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field
cargo run --release -p preview-export -- --cluster CymaticResonanceField --out D:\FH6\dashes\cymatic_resonance_field\renders\<date>_<label>
cargo run --release -p visual-review -- probe <plate.png> --straight --region X,Y,W,H
cargo run --release -p visual-review -- flash <render folder>\CymaticResonanceField\held_sequence --frames 45-71
```

## Gaps

- Shared hero library: the tilted orthographic camera (`Frame::ortho_tilt`, `hero/frame.rs` and `hero/bpy.rs`) is only in the worktree. No light groups, and no lamp that stands still while the key swings. `Rig::hero` is made for a camera straight above: its `rim` (14° up) and `kick` (18°) stand where a plate tilted 76° to 80° mirrors.
- No highlight knee in the library on `main`: `img::cap_highlights` is in commit 2e3b1a14.
- Kit: no image can be made after load, because `upload_rgba8` needs the device and `update` gets none.
- `RESEARCH.md` has no section "Housing in the wheel delete"; its section 17 says the plate floats on black.
