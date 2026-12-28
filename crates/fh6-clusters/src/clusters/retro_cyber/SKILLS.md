# RetroCyber: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| The sheet for Lead · Design | `automotive-hardware-parity`, `driver-glance-and-motion-audit` | Item 1 of [TASK.md](TASK.md): the photo, R2.5 and the changed board at one scale |
| Plates v3 | `film-grade-hardware`, `blender-hero-assets`, `optical-oled-physics-audit` | Fixes and moulding in one render, checked on every light key |
| Code to the board in force | `rust-best-practices`, `instrument-motion` | `mod.rs` on the branch, one file; shared `common/seg7.rs` |
| Look at the code render | `fh6-visual-review`, `automotive-hardware-parity` | Both views beside the board in force and beside `bench_lhd.jpg` at the same size |
| Verify | `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Four tube colours, both views, held shift and held limiter |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by orch-retro |

## Blender plan

Only the moulding and its lip are a Blender render; the kit draws the rest live. The rows follow the real meter from the eye to the back.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Moulding round the lens | black grained plastic in the car; here anodised graphite, 21 px wide (hood 17), passed at R0 | a rolled shoulder, bright above and dark below, a ledge, a bright land, a black wall down to the lens | a fine moulded grain, none today | v2 BACK on a cut corner; the recipe now splits every chord to 0.1 px, not rendered yet. The profile is still one round bevel; shoulder, ledge, land and wall have their yes ([TASK.md](TASK.md), item 1). `Part::extrude` takes one bevel and one material, so build it with `Part::mesh` and a material per band: `mat::anodised`, `mat::leather` for the grain, `mat::matte` for the wall | it has a top, a step and a wall, and its light changes along the length |
| Inner lip | polished gunmetal (`mat::polished`), 5 px, roughness 0.2 | a thin line that fades away from the key | none | v2 BACK: glints at 1.0; `knee` in the recipe now stops them at 0.34, not rendered yet. Asset check passed the metal | the line starts and ends; at most 0.35 on each key |
| Smoked front | three layers in the car, one a tinted VFD filter; here one sheet of PMMA | its rounded edge bends the light (`OpticalGlass`, `Dispersion::PMMA`); on the flat face one soft band that ends before the digits | none | in the branch's code: smoke in the colours, glass on the edge alone, a band of 0.005 | the band is seen in a still, black stays `#000000` elsewhere |
| White print | matt white ink on the front: labels, numerals, figures, pictograms, never a unit | crisp, no halo; it floats in front of the light | none | in code at 0.25 (`PRINT_LUMINANCE`); "MPH" and "G" are lit phosphor | no glow round a letter |
| Black mask | a black sheet with a window for each tube | none | none | nothing to draw: `#000000` | no tube frame, pin or trace shows |
| VFD glass packages | four glass boxes: oil with turbo, fuel, centre, temperature; the temperature one is set at an angle to match the fuel gauge | a faint edge where each package ends | none | proposal: not on the board; the real windows show black on black | only seen on the stretched view, never as an outline |
| Filaments | oxide-coated tungsten wires under tension, in front of the grid | dark hairs over lit parts only | none | in code: three per window at 20, 50 and 80% (the real count is not known) | at most one wire crosses a row of blocks |
| Control grid | a fine metal mesh over the segments; a real one's wires cover about 10% (the chat's note in `mod.rs`) | dark over lit parts only | `assets/scifi/vfd_hex_mesh.png` | in code; strength 0.22 (was 0.42) | mesh cells show, no moiré at 4K |
| Lit phosphor | powder on glass, one even colour up to a crisp edge: blue-green zinc oxide for readings, yellow-green for scales, red-orange for the red zone | no halo of its own; a tight one comes from the front | `phosphor_grain.png`, computed, tiled at 512 px | v2 BACK: digital noise. The new plate is in the recipe: grain of one drawn px, sd/mean 0.03 (was 0.211), dark and bright tails alike. A flat fill passes too | mesh cells, no speckle |
| Unlit segments | dark teal at 4%, nearly gone, as the powder is behind the smoked front of `bench_lhd.jpg`; never cream | none; the smoke dims them twice | same grain | in code at 7% (`GHOST_LEVEL`), to change | they read as segments, not dirt |

## Motion plan

In the branch's code (`mod.rs` at `517ecea6`, board R2.3), not rendered yet. A tube has no inertia: zinc oxide goes dark in 1 to 10 µs ([phosphor table](https://en.wikipedia.org/wiki/Phosphor), P24). So light switches; only values are held.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Tach bars | rpm | whole bars switch on the frame: 100 rpm each, 200 above a 12,000 scale, 250 above 24,000 | kit | built |
| Tach on the limiter | the bouncing rpm | holds the peak 0.1 s, then sinks 400 rpm/s; band 200 rpm; a gear change ends it | kit | built |
| Red segments | `shift_rpm`, rpm | all but the last light together on the shift's frame, 250 rpm a segment whatever the bars do; the last stays dark until the limiter; off with `no_shift_cue` | kit | built, but the last lights with the others: to change |
| Limiter tip | `on_limiter`, `limiter_held` | the driver's style (`input.limiter_style`): Strobe, 10 Hz, half on, opens lit, on `on_limiter`; Breath, 2 Hz, and Steady on `limiter_held`, 0.5 s longer, like all else that changes on the limiter. Steady is the strobe's lit frame, held | kit | built; flash audit not run |
| Speed | speed | 0.6 step hold; segments switch, no fade | `common/seg7.rs` | built |
| Gear | gear | switches on the frame, no morph | seg7 | built |
| G readout | lateral G | refreshed at 5 Hz with a hold | seg7 | built |
| Side gauges | throttle, brake, slip, power, boost | whole segments; the power scale changes range only under 10% throttle | kit | built |
| Print over the light | felt G | the print shifts by at most 2 px, at 1.5 g, smoothed over 0.08 s; the lit cells stand still, and mesh and wires stay with them, a few mm behind the print in the car | kit | the code does the reverse (`PARALLAX`): mesh 1 px, wires 3 px, print 0 |
| Light on lens and moulding | lateral G | `VirtualLight`; two keys blended; the lens band slides 24 px at full G | two sprites and glass | built |
| Sector boot | the first race start | filaments warm 0.15 s, then 8 sectors of 40 ms, 0.52 s in all; gear and speed live at once. The 50 ms decay is a house value, a real tube has none | kit | built; in no review sequence yet |

## Reuse

- `common::seg7` (digits, ghosts), `SpeedReadout`, `VirtualLight`; `fh6_kit::logo::draw` for the logo zone; `OpticalGlass` with `Dispersion::PMMA`. Leave `draw_scanlines` to the CRT dashes: a VFD has no scan lines.
- `Geom::cue_poly` shows how to draw a bowed run as one polygon. The band's halo is drawn in pieces of about 52 px (`HALO_PIECE`), not bar by bar: that is how a band of up to 121 bars stays cheap.
- The computed powder in the recipe (`powder_source`, seed 61906) serves any other VFD or CRT dash. The strobe tip that never goes dark is a pattern for segment displays.

## R2.6 sheet

Use the private `RetroCyber-R2.6-review.png` (SHA-256 `b1bfee0e46ed7755ee2e45a0aa06c81ac91e02b77ec34443dbd9b6fa8599b4e9`). The top rows show the bench, original R2.5 and proposed R2.6 at one source pixel per pixel. The 4× details compare matched Inkscape draws. Use the project SVG reader as a second check on the lamps. It omitted the embedded car mark here.

Keep the [R2.5 generator](../../../../../recovery/claude-catalogue-20261226/retro_cyber/boards/gen/rc_board_r25.mjs) unchanged. Check the private `rc_board_r26.mjs` with `node rc_board_r26.mjs --check <assets>`. Use an absolute path to the checkout’s assets. Draw with `node rc_board_r26.mjs <new-directory> <assets>`. Compare `s04a_print_base` and `s04b_print_full` with identical readings. The front print moves 2 px left and the lit fields stay fixed.

For each view compare `s06a_shift`, `s06b_limit_on`, `s06c_limit_off` and `s06d_steady`. Keep the board’s 8,439 rpm setting for registration. The automatic setting with a known 8,700 rpm limiter is 8,449.5 rpm on this source. The 8,500 rpm shift still assumes rising revs.

For a spatial check, use the [archived flash method](../../../../../recovery/claude-catalogue-20261226/amg_one_f1/boards/v8/src/strobebox.py). Select on/off pixels changing by more than 12 codes in any RGB channel. Join groups by 9 × 9 dilation and measure the original pixels in the tip group. R2.5 measured 17 × 38 px in cockpit and 23 × 34 px on hood. R2.6 measured 20 × 38 and 24 × 33 in Inkscape, 17 × 39 and 24 × 34 in the project reader. Repeat on the target renderer and check the full moving sequence.

The separate `rc_board_r26_separated.mjs` study confines the glow to the historic window using 0.8 px horizontal and 1.5 px vertical blur. On both readers, even a one-code change fits in 13 × 38 px and 17 × 32 px respectively. No centre on the preceding segment changes. Relative to the first R2.6 study, it retains 94.6–95.7% of the local positive luminance change and 34–44% of the change outside the tip in the same sample window. Check that loss at glance size before choosing the diffuser. The main sheet shows the original R2.6.

## Commands

The usual Cargo tests exercise the active dashboard. Follow [DEVELOPMENT.md](DEVELOPMENT.md) for the isolated recipe checks. The build and export commands below apply after the review gates in [TASK.md](TASK.md).

```
cargo test -p fh6-clusters retro_cyber
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters retro_cyber build --set retro_cyber
cargo run --release -p preview-export -- --cluster RetroCyber --out D:\FH6\dashes\retro_cyber\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\RetroCyber\held_sequence --frames 45-71
```

Render once with a Porsche (`--car 3667`), and once with `--car 460` (the 1992 Supra) for finding F34.

## Gaps

- The hold of a bouncing rpm lives twice: `PeakHold` here and `LimiterHold` in `porsche_analog/readout.rs`. A shared one in `common/` would serve every dash with a bar or needle.
- No moulded-plastic grain with a wide rolled shoulder in the hero library, and no part with a shoulder, ledge, land and wall for an outline that is not round.
- No shared part for a bowed band of close bars in one draw: `common/tach.rs` has an arc, a straight bar and chevrons.
