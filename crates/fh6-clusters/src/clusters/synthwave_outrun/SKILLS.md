# SynthwaveOutrun: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board R4 | `fh6-hmi-design-rules`, `automotive-hardware-parity`, `instrument-motion`, `penpot` MCP on one writer | Every height on the 4 px lines, the limiter pair, the shroud with its bow, the compact box. Beside references 01 and 19 at 1:1; reference 16 for the recess only |
| Phosphor and plastic textures | `comfyui-hero-textures` | `hero::sdxl::Job`: grain of settled phosphor powder; fine stipple of moulded ABS for the front face. Raw material only, no word for a screen in the prompt |
| Shroud, front face, glass | `film-grade-hardware`, `blender-hero-assets` | One `hero::Scene`, the table below |
| Mask tiles | none | `mask_tile()` in the recipe, computed on the CPU; set it beside reference 06 at 3x |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs` draws, `scene.rs` holds the maths, `RevStaging` and the options |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | 3x tiles for moiré, `stretch` for light outside the housing, `static` for the shroud, both views |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-retro |

## R4i checks, 22 December

- In `boards/r4_codex`, `proof4i/request.md` holds the complete R0 evidence with 32 Penpot exports and all the command results. `r4i/ground.txt` checks both opaque housings over the Alpine and Legacy at 73%. Test the assembled cases the same way.
- Give each lower grid line one return from the point where it crosses the bowed picture. Check the position in the material proof with `ref4i/walls.png` and the measured contact list. The limiter and its reflection stay separate. Only the warm white warning moves.
- For a static-light measurement keep all eight states and add the seven readings from `sweep4iB.cjs`. The source check confirms the distance and lap strings for every reading. A test with several gears and a single retained mileage can misclassify the numbers as fixed print.
- The R4i lettering reflects the earlier 0.295 instruction. Use the pearl original at 0.47 on new proofs. The light of a car badge remains separate. See board 406.

### Approved drive and masks

The supplied pearl uses its own colour. On the compact limiter, the 14 px rule is steady at 85 percent of the linear light of #fffbed. Full drive and 90 percent both lost the shift lead at 526 px. At 85 percent the shift leads with 7491.57 against 7462.07 for the lit limiter and the dark warning still leaves a visible horizon. The full layouts keep the 8 px rule. The cap is exactly two 38 × 10 bars on 14 px centres.

Use the 526 px check with its fixed nine-pixel surround. Retain both the original scaled-window failures (4.3 and 4.2) and the equal-surround readings (5.1 and 5.2) for the lap. Check these boxes again on the live lettering.

## R4M and R4N checks, 23 December

- Use lens4M/mount.png for the glass, lens4M/corner.png for the two rim profiles, lens4M/grid.png for the return on each road line and lens4M/rise.png for the skyline going behind the sunset. These are geometry checks. Inspect the first Blender proof at its own size with the film before choosing a material.
- Run sun4n.cjs in the R4 board folder to draw the last two rev steps and both warning phases. It holds gear 5, 133 mph, trip distance and lap time still. On each group run the board preflight with `--before` set to the 13-slat frame. Keep that frame in the evidence. The earlier approach at 126 mph changes other pixels.
- See ref4n/gain.png for the before and after pearl levels and check4n for the four measurements. On the 526 px opening the warning pips form one region, 18 by 11 pixels. Check the same step in the live sequence with the factory red palettes.

| Board | Pixels changing by at least 1.5 to 1 | Pearl contrast at a glance |
|---|---:|---:|
| Cockpit | 34,080 | 4.9 |
| Hood | 23,840 | 4.9 |
| Compact | 53,360 | 5.3 |
| Compact at 526 px | 9,040 | 3.8 |

## R4L checks, 23 December

The shroud is separate from the curved seat. Use the paired sources in r4k and rim4L. Run pairFit4L.cjs, pairVerify4L.py and verify361.py against the Penpot exports. Keep the reports from type_distance and type_axes. The latter avoids including a live digit when checking a fixed letter. The 0.195 tests lost contrast on both the 526 px opening and the full hood. Message 360 approves the original colours.

| Fixed ink at Real | Cockpit and bonnet | Compact after merge |
|---|---|---|
| Speed unit | #ffc478 | #c8904f |
| Odometer | #cba36d | #b88f5d |
| Lap | #b8b6c2 | #9f9eaa |

For road motion, trace each four-pixel sample to the inside of the curved aperture. Break the line when it leaves. Extreme steering can produce an exit, an entry and another exit. Pass each crossing once to the return pass when the hardware is ready. At half a road period per displayed frame, use the phase-independent mean. Test at 30, 60 and 120 Hz and with reverse travel.

## Blender plan

The previous flat assets remain live until the curved tube passes review. The new recipe lives in `synthwave_outrun/tube.rs`. It uses one assembly per outline and separates the illumination of the dome, cheeks and sill.

Use the shared `Rig::film` centred on the same eye as the camera. The first study runs at 40 samples and production at 320, at twice the target size. Compare nine corners with the same light and different roughness. Judge the first render beside the film at 1:1 before setting the finish. The coil and yoke are behind the opaque shroud.

| Part, from the back to the front | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| 1. Phosphor screen | red, green and blue stripes behind slots, drawn live | lit only where the beam lands | grain, 3 to 5% on lit areas (ComfyUI); two computed tiles of 12 x 12 px, one for the bright parts, one for the dim | two bands calculated at 0.88 and 0.25 drive with the 6 px stagger from 06. The older tile stays in service until the plate review | white ink breaks into red, green and blue at 3x and is white at 1:1; the lines show in the sun and the small type and have all but closed in the gear |
| 2. Faceplate: 0 in the middle, -80 at the sides, -11 at top and bottom | polished black glass, `mat::piano_black().rough(0.03)`, the cap of a ball of 3092 px (hood 3755): `Part::lathe` with the arc as its `Profile`, out to 750 px. `Part::dome` steps 243 px at this size, too coarse | one `Light::strip` as a window behind the driver; the ball bends its image | none | spherical section in the recipe. The old live plate still has the pillow shape | you can trace the window's four edges |
| 3. Seam at the glass, 4 px wide | light trap, `mat::matte([0.002, 0.002, 0.002]).set("spec", 0.0)` | none | none | built for the trial | a black line between wall and picture |
| 4. Shroud, from the glass up to +60 | smooth black ABS, `mat::matte([0.019, 0.019, 0.021]).rough(0.17)`; four walls that lean in 20 degrees, one `Part::mesh`, 25 px wide in the middle of the top, 47 at the sides, 50 in the corners | black by itself; it mirrors the picture (part 5) | none | bowed returns in the trial | front edge, slope and seam on all four sides; the picture's edge bows 25 px |
| 5. The picture's light on the shroud | three `mat::emissive` panels in place of the picture: red for the sun, green for the ends of the horizon, blue for the foot of the gear | the `emission` pass, all lamps off; one mask per colour channel, with the panels themselves cut out | none | three channels in the trial | each wall shows what stands next to it, upside down, softer with distance |
| 6. Front lip, at +60 | the same ABS rolled over 4 px, `rough(0.167)` | one thin highlight that dies out at the corners | none | built, one line all round | no even outline |
| 7. Front face, 1440 × 560 | stippled black ABS, 20 px wide with a rounded edge | let the highlights fall away along the roll | ABS | film study pending |
| 8. Hood, 1760 × 400 | the same bow and wall construction with 16 px rise | one soft reflected source clear of the digits | ABS | R0 passed for shape, hardware pending |

The sun, grid, ridge and type are light from the tube: they are drawn in code and need no render. Draw the shroud over the picture, so that its bowed edge cuts it: `Painter::clip` takes only a rounded rectangle.

## Production inspection on 23 December

Start at masters/v42/full294/PLATE-REVIEW-20261223.md. Check masters.sha256 against the 30 master records. Check set.sha256 against the 38 pictures and ledger in ready. In profiles200.log follow the roll and seat along the true opening. A circular sweep would miss the roll. Follow the single window across all weights in stability.log.

For brightness use the 15 pictures per cut in wall, motion246 and sweep247. The independent trace in oklab_zones.py groups common strokes by the six readout boxes in the glance test. Keep the 0.002 visibility threshold, OKLab distance below 2 on the scale of 100, and the first state as anchor. Match the static report count before interpreting the peaks. Repeat with the complete motion sequence after integration.

## Motion plan

From `mod.rs` and `scene.rs` on the branch, unless marked "proposal". A beam has no inertia: light switches on its own frame. Only what the housing reflects moves like a thing.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Sun slats | idle to `shift_rpm` | engage on the frame of each threshold and release 120 rpm below it | 14 slats, cockpit pitch 12 px, hood pitch 12 then 8 px | geometry, drive and boundaries under unit test |
| Slat ends | shared rev stages | latched with their slats | white, green and red in groups of 7, 3 and 4 | the slats replace the crown |
| Limiter | shared signal and style | use the kit clock, including the hold | two 38 × 10 bands with 4 px of dark gap, 38 × 24 extent | R0 follow-up in 217, keep out of the reflections |
| Horizon | shift and limiter | steady on both | 4 px at y 0, white from −4 through +4 across the sun on the full layouts on the limiter | R4g approved |
| Grid scroll | integrated longitudinal speed | 4 m spacing, share brightness over the adjacent scans | trace each boundary crossing once into the side or lower wall | static contact test on 24 frames |
| Grid scroll at speed | the same | proposal: over 60 m/s a line moves more than a quarter of its pitch per frame at 60 Hz, so fade the near lines into a smear before 120 m/s, where they would seem to run backwards | wider, dimmer lines | open |
| Grid curve | yaw rate over speed | smoothed with 0.15 s, clamp 0.035 per metre, held at 40 m ahead | lane lines, one step per scan line as in Out Run | built as smooth strokes; the yaw rate is not verified in the game |
| Ridge | the car's own height | a sample every 5 m, 120 samples | polyline; proposal: it runs on behind the sun | built; it ends in a cliff 30 px beside the sun, on board R3 too |
| Upshift | gear | a 2 px streak runs out at 4000 px/s for 0.175 s. Proposal: the new gear is whole on its first frame. A 60 Hz tube paints a picture in 16.7 ms (B4) and these 207 px in under 7, so the 33 ms repaint is slower than any tube | line | built with the repaint; check frame 42 of the sequence |
| Chrome highlight | lateral G | the shared virtual light; the bands slide up to a quarter of the cap height | gradient | built |
| Window in the glass | lateral G | proposal: the shared virtual light, up to 25 degrees on a critical spring of 0.15 s ([TOKENS.md](../../../../../docs/design/TOKENS.md), `light`). A ball is the same all round, so turning the plate about its middle is exact: 105 px of travel at 240 px out | `Painter::rotate_about`, clipped to the screen, `BlendMode::Add` | open; today it stands still |
| Light on the shroud | sun, horizon and gear | proposal: their levels on the same frame, times the masks of part 5; never the part that strobes, which must stay inside its 38 × 24 px envelope | three tints on four strips, a quarter of the plate's pixels, `BlendMode::Add` | open |
| Housing light | lateral G | crossfade of the two keys | image blend | built |
| Boot | race start | grid in 0.4 s, sun by 0.8 s; gear and speed live from the first frame | clip | built |
| Standby | parked for 30 s | down to 40% over 2 s | opacity | built |

C7 and B4 are rows of [RESEARCH.md](RESEARCH.md), section 1.

Run `cargo test --locked -p fh6-clusters --lib synthwave_outrun::tube::tests` for the two R4 test views. After an explicit off packet, leave zero or one live slat on the scheduled rise. From two onward, draw at least the live count while the grid warms up. The schedule may reveal dim rows beyond that count. On a release to idle the schedule takes over again. Keep the no-cue tips dark. Compare the sun commands on the first frame, after a second zero-time update and at each step through 0.8 s. Check the actual light and return separately in motion.

## Reuse

- `common`: `HeroGear`, `TabularSpeed`, `VirtualLight`, `logo_zone`, `bezel::on_screen`. `housing.rs` for the Housing row.
- `spot_width` and `beam_profile` in the dash's own `scene.rs`: both mask tiles take their dark rows from them.
- `img::box_down` for the runtime copies; the kit's bloom layer for the gear, the speed and the lit slats only.
- Not `common::seg7`: its scanlines and digits are `RetroCyber`'s.

## Commands

Run each through its lane (shared rules).

```
cargo test -p asset-forge synthwave_outrun
cargo run --release -p asset-forge -- --masters synthwave_outrun build --set synthwave_outrun --only mask-proof
cargo run --release -p asset-forge -- --masters synthwave_outrun build --set synthwave_outrun --only stock
cargo test -p fh6-clusters synthwave_outrun
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters synthwave_outrun build --set synthwave_outrun
cargo run --release -p preview-export -- --cluster SynthwaveOutrun --out D:\FH6\dashes\synthwave_outrun\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\SynthwaveOutrun\sequence --frames 30-41
```

## Gaps

- The kit has no phosphor screen: no colour-stripe slot mask and no beam whose width grows with brightness (the library-gap lines are in RESEARCH.md; nobody has built them). Without it: draw the dim layer, then its mask, then the bright layer, then its own mask inside the boxes of the gear, the speed and the sun.
- The hero library has no cap of a ball, and its `emission` pass does not split its lamps: give each panel one pure colour and read the channels (`film-grade-hardware`, step 6).
- Use the cap in the recipe for the actual runtime copy. Check p95 at 0.20 and highlights at 0.35. Keep the material and its falloff in the master.
- The OSD has no rows for a dash's own `config.extra` keys, so the six options are set in `config.json` only.

### Cabinet and lettering, 23 December

- Keep the first ten film sheets from d081cebe as negative controls. Use a cut from photo 01 for the lit wall, 16 for the shape of the recess and the film for edge light. Use `--only case-views` and `--only case-rims` to compare the three mouldings with the same lenses. The production names are cabinet, visor and small with a second set ending in _rim.
- Run `--only case-light` before the full pass. The emission pass has the sun in red, the cheeks in green and the foot of the gear in blue. The tube and the glass stay in place. Hidden emitters must leave no directly visible number. Only the returned light is used. Check a half-covered edge against a linear box average.
- In the design folder, native420.cjs reads measured outlines and shift4p/streak.png shows five instants and the held state. The number uses the draft shared ink spacing. Each unit stands between one fifth and three tenths of the speed height from the number. Verify again in the kit with the final Saira loader. The upshift streak stops before the speed, and the held limiter suppresses it.

### Measuring the curved lip, 23 December

- The 4.4 px seat follows the normals at all 2,048 stations. The fascia follows the outer contour. Measure them separately. The script in masters/v42/full171/profiles200.py samples every degree, with four samples per pixel across the roll. For each angle take the brightest point in each physical band over black. Compare the 36 means of ten angles. Keep the outer satin edge separate from the inner gloss. A circular probe would wander into the face.
- Check the black seat with and without the outer moulding. It has roughness 0.27 and a 0.18 specular setting. The wider two views use key 6.35, rim 1.85 and a 0.72 kick. Keep their southern strip at 1.62 and side strips at 0.32 and 0.35. The compact rig keeps its closer set. The upper, right, lower and left strip azimuths are −70°, −8°, 75° and 200° respectively. The same studio applies to both compact cuts. Only these four lamps changed from full273, and the key still sweeps 1.25° each way. The 320 sample tests are in s208_*. Each view also needs a single reflection at all 33 mixes and all three thresholds.
- Use the production conversion for every daylight plate. Rerender the three linear lamp returns after a surface change. The lamp maps come from the emission pass and stay at native exposure. Their 16-bit values carry coverage once.

### Corners and picture returns, 23 December

Use the 2,048 stations of the mould to end the picture reflections at the turn into the rolled lip. For each pair of stations, measure the width along the mould section. The end lies at width minus 20 px minus four times the local roll scale. The scale is the clear width divided by 13 and bounded to 0.52–1.0. Match the two heights in screen coordinates, including the hood offset. Clip the reflected layer at this boundary. Keep the signal under the original curved glass mask. The retained proof is `boards/r4_codex/plate243.cjs`, with its 15-state extension in `plate246.cjs` and `plate247.cjs`.

The 320-sample captures stay at their original exposure. Only the daylight copies gain 1.2 stops. Keep linear values through 0.12 and the shared exponential shoulder, with a local upper limit of 0.196 for this black moulding. The shoulder alone left four corners with too many pixels at peak. Check the material before judging the exposure. The inner ABS wall now has specular level 0.22. The daylight and lamp scenes must agree on roughness and reflectivity. The emissive pass converts the cool wall colour to its neutral luminance, 0.0191444, so each source can supply its own colour. The three additive maps are measured at capture exposure. Evaluate the full plate, the surrounding 100 × 80 section and the nearest 32 × 32 section at its brightest pixel. The two sections are local diagnostics. The per-key and per-highlight limits remain those in the film skill.

The four warning poses deliberately hold fifth and 133 mph. Keep the other four states and the seven varying counters from `sweep4iB.cjs` for the fixed-light test. Log every hot area that remains and check it against the speed and gear masks.
