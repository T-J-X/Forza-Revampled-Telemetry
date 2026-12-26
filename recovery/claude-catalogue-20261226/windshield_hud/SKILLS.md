# WindshieldHud: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Blade p4 | `film-grade-hardware`, `blender-hero-assets` | The plan below, with its change before the next render, for the panes of both views |
| The picture in the glass | `comfyui-hero-textures` | Made on 2026-12-22, seed 18407: a dusk sky over a tree line, which the glass mirrors in two car windows. It is this dash's ComfyUI asset. Hold it against its 1024 px picture at 1:1: the tiles and panoramas that asset-forge made since 2026-11-27 are damaged, with shards where the upscaler met leftover noise (Project Lead, 2026-12-22 10:17 UTC) |
| Shared code, two pull requests | `rust-best-practices`, `rust-testing` | What goes in each is in the coordinator's rows of 2026-12-22, 06:30, 07:02 and 08:36 UTC (`D:\FH6\orchestrators\mail\WindshieldHud.md`) |
| R4.3 on the Penpot page | `penpot` MCP on one writer, `fh6-visual-review` | With the points of TASK.md item 4. `render-svg`, `glance --over` and `cvd` measure a board on the CPU before anyone reviews it |
| Backdrops | `comfyui-hero-textures` | Only where a real FH6 frame is missing; review pictures, never shipped |
| Code | `rust-best-practices`, `instrument-motion` | `tape.rs` and `ahead.rs` are written; left are rungs by distance, level, trail, depth, the smoke, blade and the drawing |
| Verify | `fh6-visual-review` with `--anchor hud`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Glance test over five backdrops, premultiplied edges |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | Run by orch-apple-vision |

## Blender plan

Recipe `tools/asset-forge/src/recipes/windshield_hud.rs`, the p4 version in the worktree, read on 2026-12-22 at 07:43 UTC: its own bpy in `PLATE`, Cycles at 384 samples, seed 18403. A slab of crown glass, n 1.52, 13 mm thick, leans 30 degrees towards an eye 1.5 m away, with a wedge of 0.6 mrad, polished arrises of 1.7 mm and a ground wall. Three light keys stand 417, 268 (at rest) and 119 px left of the centre. The outline is given on the picture plane, 1340 px wide at the top, so lean and thickness change without moving it on screen. One px on screen is 1.34 mm. It renders 5760 x 2240 and averages down to 2880 x 1120, twice the screen size. The windows in the glass are no longer baked: the dash draws them.

Change this before the next render: **`THICK` from 0.013 to 0.026, and a wall that gets thinner towards the ends** ([TASK.md](TASK.md), item 1). With one thickness all along, as the recipe has it, the ground wall is 6.3 px on screen at the crown's centre and 6.9 at the corners, in place of 3.2 and 3.5 (computed). Front line, land, dark line and rear line need about 6 px together. Leave the lean at 30.

A look test needs one key at `SUPERSAMPLE` 1: a twelfth of the rays of the full build. Asset check reads two caps on every key: 0.35 at the peak, 0.20 at the 95th percentile of the highlights. Look test 3 passes the first (0.276, 0.267, 0.274) and misses the second (0.219, 0.206, 0.218).

| Part, front to back | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Engraved marks | four corner marks and two short lines of text in the front face | 0.28 at most (target v2); they light with the violet edge | none: live kit layer, not baked | on the look test 3 sheet with "543 nm", which is green and goes. R4.3 engraves "n 1.52 · λ 484 nm", the wavelength of its own blue (Lead · Design's answer on R4.2) | sharp at 3x, every word true of this glass |
| Front line | the polished front arris, roughness 0.03 | 1 px, bright on the lit side, dark on the other | none | look test 3: melted into the wall | a line of its own at 3x |
| Ground wall | the same glass ground matt: roughness 0.32, scatter 0.06, a faint grey-green | gathers a strip of light that follows the outline; pale, under the front line | none | look test 3: one grey line of 3 to 4 px in all | a band beside the Iskra photo, not a line |
| Dark line and rear line | the rear arris, seen past the wall | a thin dark gap, then a line dimmer than the front one | none | missing in look test 3 | two bright lines with a dark one between |
| Faces | clear, no tint, alpha 0.02 at most; magnesium fluoride on the back | nothing on them but the reflection | none | look test 3: clear and black, right | median 0 over black |
| Mirrored windows | a door window and a quarter light, leaning with the roof line | soft edges; brightest sky 0.058, fading towards the horizon | the ComfyUI dusk sky, beside its own mirror image so that it repeats: `combiner_world`, 2912 x 720 | a live kit layer since look test 4, as Lead · Design approved with R4.2 | no cloud band or tree line that reads as a second horizon |
| Grazing band | the brighter reflection in the 37 px below the crown | a gradient that ends inside the glass, with a slow tint from the coat | none | p3: a flat stripe; look test 3: fades | no visible lower border |
| Film glint | dropped from the recipe on 2026-12-22 | if it comes back: white, one border cool, the other warm, a few px apart | none | look test 2: a rainbow of 78 by 10 px along the arc | the colours change up and down |
| Side and bottom edges | the same cut edge; corners of 8 px at the top, 16 px at the bottom | one level for each side, set by the key | none | in the recipe | the side away from the light is darker |
| Violet edge light | light held inside the glass, leaving at the edge | on the front line and the engraved marks only | none: live kit layer | look test 3: beside the edge, not on it; the new outline is meant to fix that | on the front line at 3x, no violet on the face |

## Motion plan

Rows marked `tape.rs` or `ahead.rs` are written in the worktree with their tests. The others are proposals from the board, the brief or RESEARCH.md.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev tape | rpm | the raw rpm on its frame, no spring: light has no mass (`instrument-motion`). A half is 0 at idle, 0.92 at the shift rpm and 1 on the limiter; a lit rung lets go 100 rpm under it | two halves as `Shape::Polyline`, rungs as short strokes | `tape.rs` |
| Shift and limiter | `shift_rpm`, `on_limiter`, `limiter_held` | exact frame, 120 rpm release; every rev cue reads the one stage. Only the diamond flashes: 10 Hz, lit on its first frame, 2 Hz breath with reduced flash. The closed tape, the bracket and the half edge stay for the kit's 0.5 s | stroke weight, corner marks, bracket, diamond | the flash is in `tape.rs`; the hold and the drawing are left |
| Blade edge light | the same stage | the whole edge: full on the shift frame, half on the limiter; the engraved marks take the same level | live stroke round the glass with `Painter::glow` | approved on R4.3 |
| Gear change | `gear` | the new numeral is whole on its first frame, 24 px out and from 1.12, on the token fast spring; the old one goes at once | strokes | proposal |
| Depth: glass, near, far | felt lateral G | critical spring, 12 rad/s; 12 px per g divided by the distance in metres: blade at 1.5 m 8, near band at 3 m 4, far plane at 10 m 1.2, horizon 0 | position | proposal; the blade is new here |
| Light on crown and rim | lateral G | the shared virtual light picks and crossfades the three keys | `Painter::image` with `combiner_plate_l`, centre, `_r` | p3 files exist, p4 to come |
| Windows in the glass | lateral G, heading | they move with the same light. A mirror turns the world round: in a right-hand bend the road ahead slides left and the mirrored sky slides right | `Painter::image` with `combiner_world` | approved with R4.2; the recipe makes the strip |
| Road ahead | yaw rate over speed, speed floored at 3 m/s | exact arc, 3 s long, fading from 1.5 s; gone within 120 ms below 3 m/s | strokes through `Camera25`, fitted to the board | `ahead.rs`; the sign of yaw needs the real game |
| Road rungs | distance driven, speed times `dt` | fixed to the ground, one every 20 m: rung n lies 20 n metres ahead, less the distance driven modulo 20. At 100 m/s and 60 Hz they move a twelfth of a pitch a frame, well under the half pitch of IM5. On the board's camera 20 m is 18 px at the near end and 4 px at 150 m, so they fade with the road | short strokes across the road | proposal; `ahead.rs` has five that stand still (`RUNGS_M`) |
| Road's level | `input.telemetry.roll` | minus the roll about the vanishing point, on the frame, no spring; level if the value is not finite | `Painter::rotate_about` | in the brief, not in `ahead.rs` yet; the sign needs the real game |
| Trail | world position | 120 nodes, one each 2 m | strokes, brake steps in colour | proposal; needs PR 176 |
| Stop bar | speed and deceleration | v² / 2a from 0.1 g, capped at 2 g: 141.9 m from 52.75 m/s at 1 g | bar across the road | `ahead.rs`; the drawing is left |
| Slip arrow | local velocity | above 5 m/s | thin arrow at the chevron | `ahead.rs`; the drawing is left |

## Reuse

- `ahead.rs` stands on `fh6_kit::perspective::Camera25` and `common::adas_road::curvature`; rungs and roll go there too. Not `RoadCurve::project_line`: it is a parabola and goes 62 m to the side where the true arc goes 36 (curvature 0.05, 50 m of road). Not `AdasRoad`, which is TeslaAdas's scene.
- The smoke of the pane: one vertical gradient in the pane's own shape, black at 55, 70, 80 and 84%, drawn before the readouts. Look for the gradient in the kit first; `assets/glass/blue_noise_128.png` against banding. The `Pool` pads are out.
- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `logo_zone`.
- From PR 176: `fh6_core::trail` with a brake value for each node, and `keyline_text` in `common/label.rs`, here for the tape only. Both are on `main` since 2026-12-22. The trail's invented touge road must never feed a live frame.

## Commands

Run each through its lane (shared rules), from the branch's worktree. The last three are CPU only and need no lane with the ready `%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe`.

```
cargo test -p fh6-clusters windshield_hud
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud
cargo run --release -p preview-export -- --cluster WindshieldHud --out D:\FH6\dashes\windshield_hud\renders\<date>_<label>
visual-review flash <render folder>\WindshieldHud\held_sequence --frames 45-71
visual-review render-svg <board>.svg --background none --out <board>.png
visual-review glance <board>.png --zone gear:X,Y,W,H:7 --zone speed:X,Y,W,H:4.5 --over <backdrop>.png
```

## Gaps

- Not on `main` yet: a raised view in the kit's `Layout` (pull request 2), a brake value and an allocation-free read in `fh6_core::trail` (PR 176), a position in the review stills (SimInputTrace's run-up).
- The hero library has no leaning pane with polished arrises and a ground wall: `mat::glass` has one finish, and `Part::extrude` one bevel and one material. This recipe builds one in its own bpy; it is worth moving to `tools/asset-forge/src/hero/` when p4 has passed.
- No library set of cockpit backdrops at 3840 x 2160 (noon, overcast, sunset, night street, tunnel exit).
- No free photo of a production AR-HUD was found; the maker pictures are linked in `SOURCES.md`.
