# AmgMbuxTrackPace: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md). Photo numbers are the files in the references folder ([AGENTS.md](AGENTS.md), "Where things are").

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v3.3 | `fh6-hmi-design-rules`, `automotive-hardware-parity`, the `penpot` MCP on one writer | Everything in item 1 of [TASK.md](TASK.md) at once. Measure with `visual-review glance`, `static` and `probe` before you ask |
| Textures | `comfyui-hero-textures` | Floor glass and map glass. The recipe is written; nothing has been made |
| Plates | `film-grade-hardware`, `blender-hero-assets` | The table below in one Blender job. This dash is glass, so depth comes from edges and reflections |
| Code | `rust-best-practices`, `instrument-motion`, `kit-and-prebuild-reuse-gate` | `mod.rs` is a scaffold today. The G scale, the timers and the trail go in files without a `Painter`, each with its tests |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Every view; build-up stages 1 and 2 without colour |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar |

## Blender plan

Recipe `tools/asset-forge/src/recipes/amg_mbux_track_pace.rs` on the branch: 192 samples, three light keys at -125, -90 and -55 degrees, 2 px per screen px, clear film. "Written" means that the part is in the recipe. The parts stand in the order of their layers, the lowest first.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Road slab, one for each view | one sheet of smoked glass, as wide as [TASK.md](TASK.md), item 1, asks, with four lanes a side, three rev cells to a lane, and a middle strip under the pill; dots printed on its back face, front face cut square | 0.20 at the front edge, a hundredth of it at the far end; each groove is 6 % of a lane wide, about 7 px at the front, dark between two bright edges; the front face is 4 px high with a bright line on top (photo 12) | ComfyUI `amg_tp_floor_glass`, seed 22161, restyle of a computed dot screen at denoise 0.35; dots about 6 px apart at the front edge (the photo's 26 to a lane would be under 5 px apart on ours) | the texture is written; the slab is not in the recipe | the dots shrink toward the far end and lie under a glossy face; the front face shows |
| Glass walls | clear sapphire wedge, 7 px thick at its frame, 100 px wide toward the road | two thin edges 13 px apart with a dark band between; bevel 1.2 px; the glow falls to a third in 67 px toward the road (photo 12) | none | written, but 70 px wide and on the G-meter's side; the right wall is the mirror of the left | thickness you can see, beside photo 12 |
| Map face | dark smoked glass with faint polish haze | one soft sheen | ComfyUI `amg_tp_map_glass`, seed 22162 | written | glass at 3x, no pattern |
| Dome seat | polished dark metal ring, radius 102, with a fine bright inner lip at 97 | a thin line of light that breaks round the ring | none | written in one file with the dome: split it off | the ring stands above the face, with a contact shadow |
| G-meter dome | clear sapphire (index 1.768), radius 100, rise 0.22 of the radius, on a flat base | each strip shows near the rim and once more, smaller, in the flat base; a bright refracted edge on the far side | none | written as an open shell without a base | a lens over the face, not a painted crescent |

The G-meter's face under the dome is the kit's: 120 radial lines, 3 degrees apart, from the 0.5 g ring to the rim, lit from below (photo 12: 0.07 at the foot, under 0.01 at the sides). The board has 60 bent lines and an even light.

Before the render, in the recipe:
- **Save glass as light, not with alpha.** With the clear film, sapphire has an alpha of about 0.08 face on (Fresnel at index 1.768 is 7.7 %). A PNG with straight alpha cuts every glint there to that value, however strong the lamp (computed, not rendered yet). That gives the painted grey crescent. Render the glass alone over a black card as RGB and draw it with `BlendMode::Add`. Render the seat alone with alpha and draw it first. `mat_led` in `hero/bpy.rs` notes the same loss.
- **Bake the road's perspective** with `persp_cam` (`recipes/mod.rs`), and test that the slab's four corners land within 1 px of the board's. Then the kit needs no perspective quad.
- It measures no brightness. Add the static caps (p95 at most 0.20, highlights at most 0.35) on every light key, with the knee that MclarenSlimDisplay's recipe has (`knee_static`, commit `33e18007`).
- It lights the glass with one square lamp and a dim studio. Clear glass shows only what it mirrors: add long soft strips that end on the part, and give the seat its real metal's colour with the exposure lowered.

## Motion plan

There is no code. Every row is a proposal; the springs are named in `data/design_tokens.json`. "Guess" marks a constant that no source gives.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| G dot | `gball::felt_force` of `g_lat` and `g_long` | up under braking, away from the turn; r = R x (g / 1.5)^0.75, stopped at the rim; `Signals` already smooths 60 ms, so add no spring (`instrument-motion` section 1) | kit, under the dome | proposal |
| Held maxima | the same, for each axis | a peak counts after 150 ms (guess); white until the first peak, then red and held with no fade; reset on a car change | figure and red mark, on the dot's scale | proposal |
| Horizon cells | `rpm` against `shift_rpm` | on at the crossing frame, off 120 rpm lower | kit cells; their light runs down the lane on the same frame | proposal |
| Shift state | `shift_rpm`, off with `no_shift_cue` | exact frame, no spring | kit | proposal |
| Centre pill | `on_limiter` | 10 Hz, 3 frames on and 3 off; with reduced flash a 2 Hz breath, 40% deep | kit | proposal |
| Road sheen | distance from `speed` | the lanes run along the road, so they stand still; one soft band travels with the distance driven and stops with the car (guess: no video of the real road was timed) | kit band over the slab | proposal |
| Road rails | a timed lap, the delta | on the timers only a short piece at the far end is lit (photos 12 and 13, parked); on a running lap the whole rail is white (photos 04 and 09), fades where it runs under a side page, and leans to `go` or `warning` with the delta on a ramp of 0.5 s (guess), never a flash | kit lines with a low glow | proposal, new on v3.3 |
| Predicted line | `steer`, `speed` | `default` spring on the curvature | kit ribbon | proposal |
| Gear | `gear` | whole on its first frame, 24 px out at 1.12 scale, then `fast` (0.168 s) | `common::hero_gear` | proposal |
| Gear's image on the road | the gear's own value, same frame | starts a fifth of the numeral's height under its foot and is gone within 0.4 of it (figure 01, photo 04) | a copy flipped with `Painter::transform`; test it first | proposal, new on v3.3 |
| Lap time | `current_lap` | one decimal, changed on the tenth's own edge | text | proposal |
| Delta | lap time at the same place on the reference | new value at 10 Hz, the logger's rate (RESEARCH 1.5), held by `Hysteresis` 0.05 s; zero keeps the last sign | text and arrow | proposal |
| Finished lap | the line | `common::lap` holds it for 5 s, the brief says 2 s; neither comes from the real car | text | open question |
| Timers | packet timestamp, `wrapping_sub` | crossings interpolated between packets | text | proposal |
| Trail | `g_lat`, `speed` | heading rate 9.81 x `g_lat` / speed (MoTeC manual), held under 3 m/s; in a drift use the G across the direction of travel, not across the car; then one step of speed x dt | kit polyline, at most 240 points | proposal |
| Light on the glass | `g_lat` | -135 degrees and up to 25 more at 1.5 g, critically damped over 0.150 s | dome and wall plates, cross-fade of the three keys | proposal |

## Reuse

- `common::gball`: take `felt_force` only. Its `GBall` has a straight scale and no held maxima.
- `common::lap`: `LapTracker` compares by distance in 8 m steps; `lap_text` takes the number of decimals. `gap_text` prints hundredths and drops the sign at zero, so write the delta with `common::race::format_fixed` and your own held sign.
- `common::hero_gear`, `common::speed`, `common::label::logo_zone`.
- The map: two fixed buffers of 4,096 points, thinned to 240 points when a lap closes. No allocation in a frame.
- `fh6_kit::OpticalGlass` can draw a live lens; compare its cost with the baked dome first.

## Commands

Run each cargo line through its lane (shared rules). `visual-review` needs none.

```
visual-review probe <render.png> --region X,Y,W,H
visual-review glance <render.png> --anchor cockpit --zone gear:X,Y,W,H:7
cargo test -p fh6-clusters amg_mbux_track_pace
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters amg_mbux_track_pace build --set amg_mbux_track_pace --only textures
cargo run --release -p asset-forge -- --masters amg_mbux_track_pace build --set amg_mbux_track_pace --only blender
cargo run --release -p preview-export -- --cluster AmgMbuxTrackPace --out D:\FH6\dashes\amg_mbux_track_pace\renders\<date>_<label>
```

## Gaps

- The kit draws images in upright boxes only. The road's plate carries its own perspective, so nothing shared is asked for.
- `scrim::Wash` takes only the palette's primary colour, so the wash cannot turn green or red with the delta. The road's rails do that work instead.
- `common::lap` cannot compare two laps by place. Every dash with a live delta shares that error.
