# AmgMbuxSuperscreen: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v7 | `automotive-hardware-parity`, `kit-and-prebuild-reuse-gate`, `penpot` MCP on one writer | Lay the W214 photo at 1.0225 times its size, its point (792.5, 465.5) on the tunnel centre (0, -36): it is then at our scale. Trace the resting light from it and the lit walls from the GLC photo. One R0 takes the states, the limiter in its three styles, the compact box, the new type and the five rings |
| Asphalt | `comfyui-hero-textures` | One 4096 px tile: finer grain, no speckle at the tube's bottom (F23). Dots are computed, never generated |
| Light plates | `optical-oled-physics-audit` for the caps | [plates.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_superscreen/plates.rs): bands, walls, haze, disc, dish. It runs on the CPU, so it needs no GPU lane |
| Blender plates | `film-grade-hardware`, `blender-hero-assets` | Ribs, road and dome in one `Scene` of the hero library, `Frame::envelope(&COCKPIT).scaled(2.0)`, then `img::box_down`. Render the swing keys: today one light of two is rendered (F17) |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` (walls, front ring, limiter), `geom.rs` (band, scales, compact layout), `hardware.rs` (plates) |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift, held limiter, gear 10, a 20,000 rpm car, an EV, rain |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run by orch-supercar, with issue 99 as the list |

## Blender plan

Recipe [amg_mbux_superscreen.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_superscreen.rs) and `plates.rs`. This is a screen, so most parts are light, computed by `plates.rs`; only the ribs, the road and the dome are hardware for Blender. The Blender code is written by hand, outside the hero library (F29), and its crescent (84 px, 48 degrees) no longer matches `geom.rs` (76 px, 60 degrees): the measured band replaces both. Add no bezel and no metal ring round a dial.

The rows run from the far end towards the driver. R is the crescents' outer radius, 300 px on ours; brightness is linear, 0 to 1; sizes and levels come from the W214 and GLC photos ([AGENTS.md](AGENTS.md), "Where things are"). "The line" is the hard horizon line.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Sky | dusk clouds on black, kept by TJX's word | under the static cap; ends on the line, at the height of the tube's centre (ours lies 22 px higher), black under it | `sky.png`, 2048 x 448, ComfyUI seed 1410 | on `main` | no ghost at the wrap seam, nothing brown under the line |
| Far disc | a smooth grey-white glow, no dots | the brightest still part, inside the static caps; a thin ring at 0.17 R, gone by 0.28 R, cut by the line | none | missing: black wedges stand there | a glow behind the road's end |
| Dark walls | near-black tube out to 243 px | 0.004 under the line, 0.024 over it | dots in rows down the tube, one angle step for all rows (`wall_screen`) | `walls_dim.png` ends at 202 px, each row with its own step | one row of dots can be followed to the far end |
| Ribs, five, at the radii in [AGENTS.md](AGENTS.md) | satin graphite: `mat::machined_alu` at [.085, .086, .096], roughness .36, exposure -3 stops | `Part::lathe` with a rounded `Profile`, 2 to 3 px wide, bright on one side and black on the other | none | in `assembly_0.png` (1616 x 976), even grey hairlines: item 2 | one bright end per rib, moving with lateral G |
| Lit walls, front ring | red light on the same dots, a hot ring about 7 px wide on the fill's edge | half as bright about 50 px behind the ring and about 40 px ahead of it; the red crosses the line and dies under the speed's line | the wall's dots | `walls_lit.png`: even, no ring, stops on a brown band | the ring at least twice as bright as the wall 20 px behind it |
| Crescents | flat translucent red, 57 px wide between two concentric arcs, no stripe | full from 8 to 32 degrees below the middle, a step to half just under the line, half at 10 above, gone by 20 to 30 above; a 5 px edge line outside, a thinner one inside | a faint diagonal dot screen about 6 px apart, mirrored left to right | four plates (`crescent_*.png`), a glossy lune read as inflated plastic: item 1 | flat, the edge the brightest line, the dots only just there |
| Scale haze | a violet-grey veil from the crescents out past the scales | over the line only, gone by 25 degrees above; under the static cap | none | missing (F9) | it stops on the same line as the sky |
| Scale band | an 8 px band at 1.27 R with a bright inner edge, hairlines at 1.05 and 1.33 R | one short mark at 0; the live fill runs on the band; the figures at one constant level, at most 0.70 ([TASK.md](TASK.md), item 1) | none, kit | a hairline with 21 ticks | smooth between the numerals |
| Road floor | near-black wet asphalt, base roughness broken up, about 0.006 | two thin edge lines, white at the far corners and red towards the driver; a thin line across, 0.23 R below the centre | asphalt, one ComfyUI master at 4096 px | in `assembly_0.png`, a flat grey wedge | black at the far end, grain only near the driver |
| Speed's line | a thin white light at each side of the speed, 2 to 3 px high | 0.23 R above the centre, out to 0.63 R, open in the middle for the unit; at the level of the scale figures | none, kit | missing: left out in v6 because it crosses the clouds | the R0 of board v7 confirms it |
| G-Force dome | clear glass over a red dish: `OpticalGlass` live, or `Part::dome` with `mat::glass` | one curved glint that follows the light; the grid bends near the rim | none | `lens_0.png` (352 px) only reflects; its glint is a grey pill | the crosshair bends at the rim |
| Engine dial | the same dark glass and red-lit rim top as G-Force | rim lit from above | none | flat vector disc: item 2 | both dials look like one material |

Masters: none at 4K on D:. The new renders go to `D:\FH6\dashes\amg_mbux_superscreen\masters\`.

## Motion plan

Tokens are in `data/design_tokens.json`, the other built values are constants in `mod.rs`, `weather.rs` and `rain.rs`; the rain's physics has its sources in [RESEARCH.md](RESEARCH.md), "Rain from real physics". The upshift ring, the cloud drift, the tilt and the throttle range are this dash's own choices: no source shows how the real display does them.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev walls | rpm with its rate | token ribbon spring with feed-forward, 60 rpm of hold; a wall is fully lit before the next starts | kit masks over two plates | built; new map in item 3 |
| Front ring | the walls' own fill value | on the fill's edge, with no spring of its own (0.39 R at 0 rpm and 0.55 R at 1,400 rpm on the real cars); at most 0.50 in cruise (RL18, note of 2026-12-22), hot from the shift point, at rest on the limiter | `Shape::ring` clipped by the road | not built: board v7 |
| Rings against each other | lateral G | proposal: near ribs 4 px per g, middle 2, far end 0; critically damped, 12 rad/s (token `parallax`) | the rib plate cut in three: measure the GPU first | not built. KIT GAP: the token is not bound; pattern `SHEAR_PERIOD` in [vision_spatial_glass](../vision_spatial_glass/) |
| Near walls and road glow | the fill | heat from 0.80 to 0.97 of the fill, road glow from 0.80 | kit | built; anchor both to the shift point |
| Upshift ring | an upshift | one ring runs out in 0.32 s at 0.9; off with reduced flash | kit | built |
| Crescents | throttle | 0.8 to 1.0 of full light, 0.25 s time constant | plate opacity | built, keep |
| Clouds | speed | 0.5 px per metre driven | scrolled plate, wraps | built |
| Tunnel tilt | lateral G | 5 degrees per g, at most 0.14 rad | plate turn | built |
| Lane dashes | speed | a dash each 10 m, 0.42 of it painted | kit, in perspective | built |
| G dot | lateral and longitudinal G | two 60 ms filters, then the token gBall spring; three trail dots at 0.05 s | kit | built; one filter to drop: `Signals` already smooths G over 60 ms |
| Highlights on ribs and dome | lateral G | proposal: three light keys cross-faded by `VirtualLight`, on the token light spring | plates | one key only (F17) |
| Rain | wheel-in-puddle flags or the OSD | 140 drops, fall 6.5 m/s; on over 0.35, off under 0.15; road dries in 90 s | kit | built |
| Digits | speed, rpm, torque, power, boost | hold on the raw value: 0.6, 100, 4, 3 and 0.3 psi; the tall thousands digit changes whole, on its frame | text | built |
| Limiter | `on_limiter` and the driver's style | one piece of 42 px or less, dark at the shift point: 10 Hz strobe, lit on its first frame, 2 Hz breath, or steady; the gear stays steady (general rule D of 2026-12-22). What else changes reads `sig.limiter_held` (PR 183) | `Strobe::LIMITER`, `Strobe::breath`; `FrameInput::limiter_style` comes with `claude/limiter-style` | the wrong parts strobe: item 3 |
| Return from a pause | a gap over 0.09 s | every spring jumps to its value | code | built |

## Reuse

- `fh6_kit::OpticalGlass` for the G-Force dome and the engine dial's glass: it bends what is under it. GPU today is 0.40 ms at the median, 0.43 at p99, so measure the two domes before the board counts on them.
- `common::VirtualLight` and the three-key cross-fade of [amg_mbux_supersport](../amg_mbux_supersport/) or `porsche_analog`.
- Saira is in the font pack as a variable font, weights 100 to 900 (`assets/fonts/fonts.json`): at 450 the face of speed, rpm and scale figures.
- `housing.rs` for the default-off housing. The compact box comes from `COMPACT-BOX.md`.
- The prebuild folder of the dash's assets holds computed rain, halftone and road maps; `rain_streaks.png` is there and never loaded (F30).

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters amg_mbux_superscreen
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters amg_mbux_superscreen build --set amg_mbux_superscreen
cargo run --release -p asset-forge -- build --set amg_mbux_superscreen --only plates
cargo run --release -p preview-export -- --cluster AmgMbuxSuperscreen --out D:\FH6\dashes\amg_mbux_superscreen\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\AmgMbuxSuperscreen\held_sequence --frames 45-71
```

## Gaps

- No driving video of the real Sporty style. Two photos show the lit ring further out at 1,400 rpm than at 0, on two different cars; how it moves in between is not recorded.
- The GLC photo is 280 px wide, so its sizes hold to about 1 part in 80.
- The hero library on `main` has no knee for highlights, which the brightness check asks for: `img::cap_highlights` is in commit `2e3b1a14` only.
- The black glass pane for the wheel delete is Orchestrator · Scrim & dash fit's; its state was not checked for this page.
- The hood view does not exist, by design.
