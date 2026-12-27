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

The second set finished on 23 December at 02:12 UTC. Its 14 runtime files including the grain table and ledger, 36 master files and 72 scene files and logs were copied with SHA-256 verification under review/codex-20261223/intake. The grouped lamp passes for both views are present. Check the joined plate on all three keys before commissioning another Blender run. The older single-scene plates under hero_cymatic_resonance_field_plate are historical.

After the shared lettering merge test the right-hand cell at 0, 74, 118 and 152. Keep the midpoint of the final digit fixed when the other digits change. The unit uses the driver's speed setting. For the logo on the preview use the kit's own TJX image and verify the hood actually loads its current metal plate.

Recipe [cymatic_resonance_field.rs](../../../../../tools/asset-forge/src/recipes/cymatic_resonance_field.rs). Cycles, 192 samples, tilted orthographic camera (`Frame::ortho_tilt`) at 2 px per 4K px, 16-bit masters. The parts stand in the order of their layers, the lowest first; 1 px is 0.50 mm.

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
| Sand warmth | `limiter_held` (PR 183) | linear, 0.25 s each way, 80% toward shift at equal luminance; the ring's light on the outer third of each bar | tint (`tint.rs`) | built on the held limiter |
| Mode change | rpm band, held 3 % past its border (60 rpm at least); (2,2) the moment the limiter comes, out of a band change too | at most one every 0.35 s, so no place on the plate lights up more than three times a second; 0.27 to 0.29 s in four or five hops of 0.055 to 0.075 s under the throw's gravity, the first ones the longest; the old picture is out after 0.115 s, the new one comes in from 0.19 s, so that two never show | 2,400 streaks and two settled pictures | built 2026-12-22 (`flight.rs`); out of a band change, and the 0.35 s, since 2026-12-23 |
| Throw | `gear` | each grain its own height and time under one gravity: 34 px at most, 0.080 to 0.125 s, away within 0.008 s; the figure it lands on may change for 0.06 s, because the revs still fall | 2,400 streaks, each as long as its way in 1/120 s | built 2026-12-22 (`flight.rs`) |
| Landing | the throw | none: a grain stops where it lands, as on board r1.3. The settled picture comes in from 0.085 to 0.133 s | the settled picture | built |
| Figure angle | `g_lat`, latched | 20° at 1 g, in steps of 10° | one picture per step, mirrored for the other side | built 2026-12-22 |
| A grain's light in the air | its speed | the sand's own colour at 0.27 of a still grain's light, less when its streak is longer than 9.5 px (`streak_light`), give or take 10 %. That keeps each grain under a luminance of 0.095, for a step of 0.10 is a flash (WCAG 2.3.1). In the ring's orange it would be a red flash | solid streaks, 2.1 px wide, under the settled pictures, so light never adds up where streaks cross | built 2026-12-23 |
| Light on the plate | `g_lat` | `VirtualLight`: 25° at 1.5 g, 0.150 s, critically damped; the hood's pane follows it by three fifths | cross-fade of three keys; the pane's edge | built, waits for the plates |
| Gear, speed | `gear`, `speed` | `HeroGear`; hysteresis 0.6 | kit | built |

At idle nothing moves. A rebuilt or re-shown dash snaps: no throw is replayed.

**How a figure settles** (the recipe's `sand.rs`, 20,000 grains by default, 26,000 on (6,0) and 49,000 on (2,2), measured 23 December):

1. **Drive.** A line of width w needs Γ = 2 ÷ (w × the slope of W across it), and Γ doubles while the figure forms, as a demonstrator turns it up: at a fixed drive a spoke is as dense at its two edges as on its line. Spokes alone end 0.010 R wide at the rim: (2,0) 50, (3,0) 34, (4,0) 25, (5,0) 20, (6,0) 17. The others: (0,1) 31, (0,2) 26, (1,1) 73, (2,1) 36, (2,2) 46.
2. **Sow** only where the plate throws. A grain that reaches the lip bounces off it; held there, the grains made a blob at the end of every bar.
3. **A bar is a spindle** (`Shape::reach`), measured on photo 02 (14 spokes): it runs from 0.67 to 0.97 R, is widest, 0.028 R, at 0.8 R, and 0.011 R wide at 0.94 R. In the model that is where the still strip has grown to 0.028 R, and the bar has run out where the strip is half as wide again. A grain that stops outside its bar is sown again, up to 16 times; none is left over. The middle is bare to 0.19 R in (2,0) and to 0.61 R in (6,0).
4. **Heap** (`Heap`): each grain is a ball 2 px across that rolls off those before it until it lies in a hollow. The ridges are 4 to 7 grains high. At this tilt a ridge from left to right shows more height than width, so a flat stripe looks painted on.
5. **Light** (`LAMPS`): the plate's own key, the strip across from it, the one on the right, and a soft box over the driver, with the sand's own shadow, and a facet of its own on each grain. Without the soft box a ridge from left to right turns its dark side to the driver (1.6:1 at the glance; 1.9 with it); the black plate mirrors that box away from the eye. `LIGHT` 0.425 keeps the p95 of the lit px under 0.667 of the cluster's 0.30, which is the cap of 0.20 linear; a test holds it.

6. **Settled grains and flight.** Keep the seeded first 2,400 positions of every figure in order. On (6,0) and (2,2), compare four independent descents for each additional grain. Favour the less crowded valid contact. This keeps the fine tips of the bars from disappearing at a low viewing angle. The moving grains still use the original binary table.
7. **Reflection.** Project each sphere and its image in the plate with independent depth tests. Attenuate the lower hemisphere at the contact, weight by the viewing angle and soften the reflected image alone. Check the edge of the nut in both views. On a full ring the tint reaches its maximum at 0.95 R. The six intervals start at 0.83 R and span 0.02 R apiece, leaving room at the hood camera's grazing angle.

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`; `fh6_kit::StrobeClock` for the jewel; the kit's logo code.
- Live grains are ruled out by the kit's instance limit (`RESEARCH.md` section 13), and pictures made at load get new ids each time the dash is built, which `dash_gates` refuses. So the recipe writes one sheet per view (26 pictures at 1:1: eight figures at 0°, 10° and 20°, two of rings alone; 3384 x 2520 and 3024 x 1638 px, 54 MB in memory) and `grains.bin`, the places of the 2,400 grains of each figure that fly. A second sheet per view, `sand_ring_<view>.png`, holds the light of the lit ring on the sand of the shift and the limiter (six pictures, 2 rows of 3), to add over the sand in the ring's colour; board r1.3 decides how much. A lean to the left is the mirrored picture.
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

## Isolated sheet comparison

The two full Forge commands above are historical production routes. Keep them away from the working checkout during qualification. For the CPU check run `cargo test --locked -p asset-forge cymatic_resonance_field` and `cargo build --locked --release -p asset-forge` in the build lane. Add `--offline` with a populated Cargo cache.

1. Use one writer in a new private directory outside any checkout. Give it a separate, absolute `FH6_MASTERS_DIR` under that scratch directory. Put a verified copy of seed 280202 at `$FH6_MASTERS_DIR/cymatic_resonance_field/comfyui/cymatic_resonance_field_sand_macro_b_base1024.png`. SHA-256 must be `59fc6c8ab42c033fab7c13b2897f3c1941a03991d39ea0784e951676cd75ab3c`. A matching recipe fingerprint alone proves no image identity.
2. From that directory run the absolute release binary with `--masters cymatic_resonance_field build --set cymatic_resonance_field --only sand_figures`. This comparison uses the existing macro without launching ComfyUI or Blender. Record SHA-256 for both sheets in both output roots and for the flight table under `assets/clusters/cymatic_resonance_field/`.
3. In a second isolated run prefill that output folder with a copy of the signed table. Expect a mismatch at offset 620 for these inputs. Check every existing file before and after. Keep both sets for diagnosis. Use stable, separate paths with no links to originals. The guard checks selected files before creating missing ones. A late write error can leave partial new output. Review it in place and start the next trial in a fresh folder.
4. Keep the December 23 intake and balance settings with the scene records. The signed rig uses 2× at 192 samples. The recovered 5×, 320-sample job adds an Edges pass. Verify an unchanged join against all three keys in each view before using either set for a new study.

## Checking the assembled lip

Follow the projected outside radius in one-degree steps. Include the height of the front wall and the curved top. Measure the maximum over those surfaces in linear light, average ten adjacent angles, and compare upper left to lower right on each of the three keys. Keep the face weights fixed across this check. A peak on the near left is a failed light direction even if two sampled points pass. For every pixel on the lip, apply the lamp flag on the direct pass and the difference between lapped and black passes. Leave the face balance intact within the lip.

## Measuring the settled figures

Use the assembled 4K output in both views. Locate crests from the matching sheet's alpha, independent of the light on the finished plate. At 960 × 540 with the glance blur, pair each crest with nearby bare plate and take the median contrast ratio for that figure and view. Record each of the twenty results separately and also inspect left and right lean. Compare the flight table byte for byte before moving on to the throw. Test neutral with the shared review constant, and reverse with zero.

## Gaps

- Shared hero library: no light groups (this recipe renders them as scenes of their own), and no lamp that stands still while the key swings. `Rig::hero` is made for a camera straight above: its `rim` (14° up) and `kick` (18°) stand where a plate tilted 76° to 80° mirrors.
- Kit: no image can be made after load, because `upload_rgba8` needs the device and `update` gets none.
- `RESEARCH.md` has no section "Housing in the wheel delete"; its section 17 says the plate floats on black.
