# TreadSeismograph: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Soot | `comfyui-hero-textures` | An even powder and nothing else: Blender makes the bands and the brown. Vet at 1:1 for smoke clouds, hatching and the tile's seam |
| Steel and glass | `film-grade-hardware`, `blender-hero-assets` | The table below. Compare with references 02 and 06, as stage 4 does, and with film stills 02 and 03 |
| Board R3 | `penpot` MCP on one writer, `optical-oled-physics-audit` | Drawn first with `board_r3.mjs`, then imported: passed plates, compact layout, housing |
| Code | `rust-best-practices`, `instrument-motion` | The logic stands in four files with no `Painter`; the drawing waits for the plates |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Kerb strike on the front and then the rear record, four moving carriages, moving paper in the flash audit, far band, puddle lens at 1:1 |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3D) | Requests go through orch-apple-vision |

## Blender plan

Check the four render borders as well as the image dimensions. Blender multiplies each stored border by the frame size and truncates to a whole pixel. The recipe advances an edge by one float step only if it would land short. The front left cockpit pen at rest must occupy [548,828) × [1828,2148) in the 5760 × 2240 master frame, measured from the top left. Compare the native 70 × 80 crop after grading. Never stretch a short render.

One lit Cycles scene holds every part in the board's own perspective: focal length 820 px, eye 1.2 m high, front pens at 3.0 m (hood 900 px, 0.9 m, 3.15 m in the current recipe). Each part that moves is a plate of its own. The recipe holds round 3 for the masters: 4x, 256 samples, up to three light keys (0, 24 and -24 degrees). The rows run from the paper up; sizes are cockpit px at the front pens, from `body.py`.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Soot | an even coat of lamp black; only its grain is used | none, flat-lit | `texture::make_texture`, 4096 px, seeds 630103 and 630104 | seeds 630101 and 630102 rejected: smoke clouds and hatching. The new two were never rendered | an even powder: no cloud, hatching or seam |
| Paper strip | `smoked`: dense and thin soot mixed by three widths of streak along the belt (34, 7 and 1.6 px), under a thin coat of shellac | bare margin of uneven width, cut edge, a notch every 10 m; no curl and no shadow outside it | the soot's grain, fixed to the paper | bands as on the photo; hue too grey; margin an even 0.9 px line; the grain is from rejected seed 630101 and lies on the strips as dark patches | beside the crop of reference 04: same bands, same hue |
| Paper on the drum | the same sheet in one piece, 22 px across | one line of light along the drum, then dark | the same | reads as paper on a roller; the lit line has p95 0.16 | p95 at most 0.20 on all three keys |
| Barrel and flanges | turned steel shoulders; blackened flanges of 26 px with a rounded, polished rim; a straw-coloured axle on the outer side | one highlight round the rim, dark far side | turning marks (`turned`) | new, as on the Weston drum | a turned part, not a capsule |
| End face, inner side | blackened web 1.7 px deep, hub boss with its nut, five holes with a bright lip | lips and rim only | none | both versions are in the recipe, not rendered. Spun, the holes blur into an even ring, half dark (they fill 52% of their circle) | parked: five holes. Driving: a ring |
| Uprights | machined link with an eye round the rod and one round the axle, a pocket, two clamp screws | chamfer bright on the light's side only | fine bead | new: something carries the drums now | it holds rod and axle |
| Bridge rod | ground steel, 7 px thick, polished ends | one long line on top, dark below | faint grinding | reads well | a round rod |
| Pen carriage | black motor box 30 x 18 px, brushed covers, two screws, a turned collar where the rod enters | polished edge on one side | bead on the box, brushing on the covers only | one plate per pen, apart from the rod | it slides with no seam in the rod |
| Arm and needle | turned boss, tapered ground needle, dark collar, bare point | a line of light along it | none | replaces the ink nib of rounds 1 and 2 | the trace starts at the point |
| Rpm rail and stylus | ground rail 4 px thick, black saddle with a brushed cover, turned needle | as the carriage | as the carriage | nine plates, one every 64 px of rail | the needle shows on black |
| Glass head | clear glass (index 1.52), 15 x 30 px, hood 15 x 26, round the stylus tip; the violet lies inside it | its rim and one glint | none | `body.py` names a polished collar in a comment but models none; Lead · Design asked for the rim | the rim shows on black, dark and lit |
| Limiter stop | steel block 12 x 40 px (hood 12 x 32) with a milled window; clear lens over a black well | polished steps down into the window | none | new | a lens also when dark; lit area 8 x 34 px (hood 8 x 26) |
| Contact shadows | live (`Painter::shadow`), under carriages, arms and rod | away from the light, softer with height: 1.28 px for each px of height | none | none yet. Proposal | the rod floats over the paper. Drawn before the trace, because no shadow falls on live data |

- `Frame::persp` of the hero library knows a lens and a tilt, not a horizon and an eye height. The scene brings its own camera; keep it in the recipe as a Rust string constant.
- The recipe rolls the hardware highlights off from `KNEE` 0.04 towards `TOP` 0.30, or `RAIL_TOP` 0.195 for the rpm rail. At 1:1 each studio key and spinning flange needs a pixel with mean alpha above 0.5. The static caps on those pixels are p95 0.20 and peak 0.35. Check the two additive lamps in each view separately. The older 0.12 and 0.35 roll-off in `look.py` belongs to look development.
- Run `cargo test --locked -p asset-forge recipes::tread_seismograph::tests` for the offline checks. A missing measurement names the master. Inspect its visible layers, camera crop and alpha before trying again. A measurable patch alone cannot prove the whole part is present.
- A half shadow takes paper at 0.017 (round 3) from step 35 to 23 of 255, but the board's 0.006 only from 18 to 10. That is the second reason to keep the paper of round 3.

## Motion plan

The logic is written (`record.rs`, `motion.rs` and `ground.rs`, branch head `9f8976e4`); nothing is drawn. A constant with no source in brackets is from those files; "proposal" is not settled; "computed" comes from the board's camera.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Paper, notches, bands and grain, one value | distance driven | one bin per 0.5 m; still under 0.3 m/s and in reverse | ring buffers of 256 bins; the soot in slices, each with its own `Painter::transform` | value written |
| Paper at speed | the same | 109 px a frame beside the pen at 60 m/s (computed). The grain fades out from 0.3 to 3.0 m/s; the bands stay, because they run along the travel | grain by its alpha; the trace smeared over one 60 Hz frame, sharp under 1.5 px (proposal, from the tape on VernierLoupe's branch) | value written |
| Far record | the same | from bin 38 on (hood 34) a bin is under 1 px deep (computed) | near part as `Shape::Polyline`, then one `Shape::Polygon` between low and high of each row | proposal |
| Drums | the same | radius 0.04 m, so 237 turns a second at 60 m/s. From 1.5 m/s on, five holes seem to stand or run backwards at 60 frames a second (computed) | cross-fade from the still to the spun end face, 0.3 to 1.5 m/s; the highlight stands still | value written, plate missing |
| Four pens | suspension travel less its 3 s average | the raw value, peak held inside a bin; full swing at 0.25 of the stroke, 40 px (hood 32). No spring, because the trace is the reading | one plate per pen, moved along the rod with its shadow | value written |
| Teeth | kerb flag and rumble | one tooth per bin, left and right in turn: 0.55 plus 0.45 of the rumble on a kerb, 0.35 of it on a rough surface | in the trace | value written |
| Slide | normalised slip angle, full at 1.5 | the trace smears sideways | wider, fainter line | value written |
| Wheelspin, lock-up | normalised slip over 1 with throttle, or with brake, over 0.1 | amber band, full width at slip 3; red dashes where the pen skips | in the trace; the band as one solid mark without a middle line ([TASK.md](TASK.md), item 2) | value written |
| Puddle | puddle flag per wheel | the lens lies where the wheel met water and runs off with the paper | `OpticalGlass`, index 1.333, `Profile` with `thickness` = `bevel` and `exponent` 2 | value written |
| Airborne | all travel under 0.02 | the pens leave the paper until the car lands | gap in the trace | value written |
| Gear change | `gear` | one lift moves all four pens on the same frame, as the clock does for the minute mark (RESEARCH, B3): up in 16 ms, held 55 ms, down in 35 ms | plate raised, its shadow moved off | value written |
| Rpm stylus | rpm with its rate | 0.070 s, damping 0.75, fed forward, never past the data. It locks on the notch at the shift and runs on to the stop while `limiter_held` | plate on the rail | value written |
| Rpm trace | time | 46 points in 1.5 s, up 72 px (hood 40, board R2), one width from end to end; only its tone fades | `Shape::Polyline` | value written |
| Stop lens | `Signals::limiter_light_on(style)` | Strobe uses `on_limiter`: 10 Hz, half on, lit on its first frame, 20% in the dark half; dies to a third in 25 ms. Breath is 2 Hz and 40% deep, and Steady stays lit; both use the held limiter state. | lens plate and one light, no glow | value written; fresh tests and visual check required |
| Sway of the paper | `g_lat` | 0.10 m per g, 0.15 m at most, 12 rad/s, critically damped | camera offset | value written |
| Light on the steel | `g_lat` | the one dash light, same spring | cross-fade of the three keys | planned |

- Marks that cross the screen count as flashes. The 10 m notches pass more than 3 times a second above 30 m/s, so keep their step under 0.10 in luminance. The red lock-up dashes need the same check before they go to code.
- Four black boxes of 30 x 18 px now move up to 40 px where a thin arm swung. Judge them at wheel hop (11.9 Hz) in the 60-frame sequence, beside speed and gear.
- After a gap of 0.09 s or more every part snaps to the live value.

## Reuse

- `fh6_kit::perspective::Camera25`, `Shape::Polyline`, `Shape::Polygon`, `OpticalGlass`, `Painter::shadow`, `Hysteresis`, `StrobeClock`; `HeroGear`, `TabularSpeed`, `VirtualLight`, the shared logo code.
- The per-wheel fields come from `FrameInput.telemetry`; `Signals` does not carry them.

## Commands

Run each through its lane (shared rules). `--only soot` or `--only plates` after the forge command renders one half.

```
cargo test -p fh6-clusters tread_seismograph
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters tread_seismograph build --set tread_seismograph
cargo run --release -p preview-export -- --cluster TreadSeismograph --out D:\FH6\dashes\tread_seismograph\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\TreadSeismograph\held_sequence --frames 45-71
```

## Gaps

- KIT GAP: no image fill in perspective. `ImagePaint` maps to an upright rectangle and `Painter::transform` is affine, so lay the soot in slices, each sheared to its piece of the strip; otherwise the bands do not run along the paper.
- LIBRARY GAP: no turned metal for a part that lies along the screen, no smoked paper and no camera with a horizon; `body.py` has all three. No highlight knee on `main`, and no pass that holds only a part's shadow.
- The review packets carry no wheels, so all four records would render flat. `road::fill` on the branch adds them; its call belongs in `review.rs`, which the coordinator owns (TASK.md, item 4).
- All per-wheel fields are decoded but not checked in the real game; the unit of tyre temperature is unknown.
