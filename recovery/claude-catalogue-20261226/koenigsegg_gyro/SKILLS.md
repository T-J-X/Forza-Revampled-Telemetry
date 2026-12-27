# KoenigseggGyro: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Twill | `comfyui-hero-textures`, `film-grade-hardware` | No new SDXL run: the master of seed 52011, its levels stretched, laid with 8 px tows |
| Recess, frame, lip, ring, glass, G-meter | `film-grade-hardware` (FG1 to FG12), `blender-hero-assets` | The table below; the bar is `03-black-titanium-G04621.png` beside photos 02 and 03 |
| Compact layout | `automotive-hardware-parity`, `fh6-hmi-design-rules` | Board v5c has R0. Code from `geom_compact.json` in `D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\compact\`: the display at 1.37 times without its frame, the chevrons beside the gear |
| Movers and their tests | `instrument-motion` (IM1 and up), `rust-testing` | One file with no `Painter`, tested at 60, 120 and 144 Hz |
| Direction check | `fh6-visual-review`, the cold reviewer, `design:design-critique` | Against the freeze list for v5b, in both orders |
| Verify | `instrument-motion`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | A steering sweep from lock to lock, a held limiter, the live bench |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-hypercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`. On the branch since `a5e34522` (2026-12-22 08:44 UTC) in its version for v5b: four sprites (frame, ring, meter, pendulum), each cropped to its part and rendered at twice its size; one studio for all, its lights falling off toward their edges; exposure -3 stops, light rolled off from 0.28 to 0.72; `--only look` renders each sprite once in the rest light. Keep all of that. The first look test (08:03 UTC) had the right shapes and too little light. In the second (09:17 UTC) the G-meter reads as an instrument, but the crown is too grey, the carbon reads as sticks and the side reflections are too narrow.

Deepest part first. "Recipe" means: in that new version, no full plate of it rendered or checked yet. "To do" means: not in it.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Recess floor | gloss carbon: `mat::forged` with its `direction` map under a clear `coat` | the diagonals swap light and dark as the light swings; one sharp glint in the coat; dark under the ledge | ComfyUI twill, seed 52011, 8 px tows (`TOW_PX`) | recipe; the version of 2026-12-16 on the hub read as matt grey planks | each visible tow is 16 x 8 px and each row starts one tow further on; a chequerboard is a plain weave |
| Case, legs and flanks | the recipe's black chrome, or real chrome, `mat::polished(metal::CHROME)`, both at roughness about 0.10: asked of Lead · Design; flanks 48 px wide | a long reflection down each flank, left and right different; no closed foot, no post | none | recipe, in `black_chrome()`; look 3 should show both | flank and ring read as one metal in one light, as on photo 03 |
| Crown | the same metal, bowed at radius 1800 px, 61 px high in the middle and 28 at the corners | one bright strip that crosses the face and ends on it | none | recipe | you can name the light in the metal; on 2026-12-16 it was one flat grey |
| Lip | the same metal, 11 px, four sloped sides that meet in a mitre | four tones; a bright spark at each mitre; the strip light of the glass goes on in it, bent | none | recipe; in its light simulation all four sides look the same | the four sides can be told apart |
| Step to the glass | matt black, 1.6 px | none: it is the line that sets the glass below the lip | none | recipe | unbroken all round |
| Lit screen | `mat::emissive` shapes for band, tiles and cells, in the scene only; the live screen covers them | tints lip and ring violet where its light falls | none | to do | violet in the polished bands, none on the crown |
| Cover glass | a `mat::piano_black()` plane rendered alone, added over the screen with `BlendMode::Add` | one broad strip, corner to corner, as on photo 02 | none | to do | off the gear, speed and rpm digits; the glance numbers do not drop |
| Hub ring | the same chrome, `Part::lathe`: bead, step, broad band, lip, then the airbag's leather; each band its own roughness | bands of light that break along the curve; its contact shadow in its own alpha, because the frame moves under it | none | recipe | the nearest part; no step or bead along the curve |
| G-meter arm and case | dark, deep, seen to the right and below; it stands still behind the frame | an edge light only | none | recipe | beside photo 02 |
| G-meter ring | polished and smooth, two halves that meet in a dark step at 3 and at 9 o'clock; the lower half deeper, a ridge at 6 | a wide bright band above, a dark well inside | none | recipe, as one turned ring: the halves are to do | beside photo 02 at 5x |
| G-meter face | satin lime, dished | a soft sheen | none | recipe | a green dial, p95 at most 0.20 on all three keys |
| Bar, needle and cap | a polished bar across the whole face, 0.13 of its diameter wide; a black hair line at right angles, its small heads at 0.65 to 0.88 of the radius | upper half bright, lower half dark; five renders with the room turned back (`TURNS`), so the light stays put | none | recipe; its heads stand at 0.79 to 0.99: to do | the highlight stays on the light's side when the bar hangs at 45 degrees |

**Not in Blender: the name in the crown.** It is the driver's own, so the kit writes it, inside the frame's rotation: cap 20 px at y -228, dark letters with a thin bright edge on the side away from the light. Baked letters would show one name to everybody.

## Motion plan

"Built" and "to do" describe the build of board v4. Since `17022a6a` (2026-12-22) the branch also has `motion.rs` with these movers and their tests; it does not hold the light on the frame.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Frame, pointers, corner gauges | steering | x 0.1, 4 degrees at most; critically damped at 12 rad/s (`FRAME_SPRING`, from the brief) | `Painter::rotate_about` the screen's centre | built for v4; no review state steers |
| Round zone, hub ring | nothing | no spring and no correction: they are never inside the frame's rotation | kit; the ring is a sprite over the frame | zone built, ring to do |
| Light on the frame | lateral G, less the tilt | the windows turn 3 degrees (`SLIDE`) for 25 of light: blend at `0.12 x light angle - tilt`, held at 3 degrees; a test at -4 and +4 settles the sign | the three renders, added by weight | to do: it gets the plate's weights |
| Light on ring, G-meter and glass | lateral G, smoothed | `VirtualLight`, token `light`, up to 25 degrees | the same, by the plain angle | built for the plate |
| Bar, needle and their shadow | lateral G | minus atan of the G, 70 degrees at most; period 0.5 s, damping 0.6, so one overshoot of 9.5% (`PENDULUM_SPRING`). Both are our own values: no source on the car | five renders, faded between neighbours as in `porsche_analog/hardware.rs`, a kit shadow under them; the sign from `common::charm::ACCEL_X_CABIN_SIGN` | built as a line |
| Rev, throttle and brake cells | the raw value | no spring: light has no mass. The leading cell fills in part, so a bounce of 50 rpm moves its edge 1.4 px and nothing blinks. On the limiter the ring's lit cells drop to 0.50, by `limiter_held` | kit | the drop is built; to do: whole cells today |
| Rpm digits | rpm | held within 60 rpm (`RPM_HOLD`) and on the limiter | text | built |
| Arrows | rpm against `shift_rpm`, then `on_limiter` | fill from 0.92 of the shift point; then the heads only, 10 Hz, lit first, a fifth of the light in the dark half | kit | the dark half is built; to do: today the whole arrow strobes, not its head alone |
| Chevrons | the shift cue | lit on the exact frame, gone in a 25 ms decay (token `shiftLights`); never in top gear | kit | to do |
| Noses' rim | `limiter_held` | steady at 0.6 of the lime; no breath since Lead · Design's answer of 2026-12-22 08:26 UTC | kit | built; check its level on the first render |
| Speed | speed | hysteresis 0.6 | text | built |
| Gear | gear | `HeroGear`: whole on its first frame, token `fast` | text | built |
| POWER and BOOST | power, boost | `Smoothed` 0.10 s, seven cells a side against the car's own peak; the peak starts again when `car_ordinal` changes | kit | eased (`Gauge` in `motion.rs`); check that a strong car's peak does not stay for the next car |

## Reuse

- `common::{HeroGear, VirtualLight}` and `common::label::{logo_zone, LogoVariant}`, in use. A wordmark's zone is at most 220 x 44 px there; the board draws 224.
- `porsche_analog/hardware.rs` for the fade between renders of a turning part; `valkyrie_lmp1/mod.rs` for `POWER_TAU` and the reset on a new car.
- `D:\FH6\dashes\koenigsegg_gyro\masters\comfyui\hero_koenigsegg_gyro_hub_twill_seam_00001_.png` is the twill master: stretch its levels before you make a new one.
- `img::cap_highlights` came with the branch (`tools/asset-forge/src/img.rs`); it is not on `main`.
- **The fade at the floor** is level also when the frame leans, so it cannot be baked into the frame's sprite: at 4 degrees it would sit 26 px off at the flanks. Set the upright `Painter::clip` before the rotation. No blend mode of the kit fades to clear, so draw the last 27 px above y 285 in strips of 3 px, each with less opacity.
- **GPU.** Build 1 used 0.473 of the 0.5 ms, with 1.67 million px of sprites for each light and without ring, recess and glass. The four new sprites have 0.59 million. Measure again before you add the glass.

## Commands

Run each through its lane (shared rules). `camera_sync` steers from lock to lock at 0.64 Hz with 2.5 g; `bmw_m4_cs` gives 3 degrees of tilt.

```
cargo test -p fh6-clusters koenigsegg_gyro
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro
cargo run --release -p preview-export -- --cluster KoenigseggGyro --out D:\FH6\dashes\koenigsegg_gyro\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\KoenigseggGyro\sequence --frames 30-41
cargo run -p mock-udp -- --scenario camera_sync --port 8000 --duration 30
```

## Gaps

- The review states never steer (`crates/fh6-clusters/src/review.rs`): ask the coordinator for one that does. Until then the tilt shows only live, with `mock-udp` and `tools/stand-in-game`.
- **Face light** (Real, Dim, Dark), a term of the R0, is not on `main` yet. It is written on `claude/face-light`, with its helper in `common/face_light.rs` ([TASK.md](TASK.md), item 1).
- KIT GAP: `Painter::clip` cuts only upright rectangles, so nothing can be clipped inside the turned frame. End the lime arcs at x -176.6 and 176.6 with strips of the ground colour.
- LIBRARY GAP: `Part::extrude` has one bevel and one material, so the lip and the crown are meshes made by hand; there is no pass for a shadow alone.
- Roll and pitch are 0 in the golden packets, so nothing on this dash uses them.
