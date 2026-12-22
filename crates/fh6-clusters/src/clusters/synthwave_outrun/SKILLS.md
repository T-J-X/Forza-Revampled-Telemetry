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

## Blender plan

The recipe `synthwave_outrun.rs` on the branch renders a flat plate whose walls go straight down, under one key, and a faceplate of a shape no tube has. A camera that looks straight down sees only a wall that leans. Asset check has no verdict on these plates on file.

Write it again as one `hero::Scene` on `Frame::envelope(&frame::COCKPIT).scaled(2.0)`, 256 samples, each part at its height in px over the middle of the glass. Light: `Rig::hero` with four `Light::soft` at 30 degrees, and the two keys (`l160`, `l110`) as now. Start at exposure 0, not at the film's -3 stops: black plastic returns about 4% of the light, bright metal over 50%. Then a soft knee from 0.12 to 0.35. Test light at 1:1 beside the film before approving a look. R4f uses a 60 px recess, walls at 20 degrees and an 8 px face. The 24 px top arch at the ends is a layout measurement. The rim band, lugs, coil and yoke of a real tube sit behind the shroud, so do not model them.

| Part, from the back to the front | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| 1. Phosphor screen | red, green and blue stripes behind slots, drawn live | lit only where the beam lands | grain, 3 to 5% on lit areas (ComfyUI); two computed tiles of 12 x 12 px, one for the bright parts, one for the dim | two bands calculated at 0.88 and 0.25 drive with the 6 px stagger from 06. The older tile stays in service until the plate review | white ink breaks into red, green and blue at 3x and is white at 1:1; the lines show in the sun and the small type and have all but closed in the gear |
| 2. Faceplate: 0 in the middle, -80 at the sides, -11 at top and bottom | polished black glass, `mat::piano_black().rough(0.03)`, the cap of a ball of 3092 px (hood 3755): `Part::lathe` with the arc as its `Profile`, out to 750 px. `Part::dome` steps 243 px at this size, too coarse | one `Light::strip` as a window behind the driver; the ball bends its image | none | built as a pillow at roughness 0.24: a smear of 500 x 80 px without an edge, drawn at 0.4 | you can trace the window's four edges |
| 3. Seam at the glass, 4 px wide | light trap, `mat::matte([0.002, 0.002, 0.002]).set("spec", 0.0)` | none | none | missing | a black line between wall and picture |
| 4. Shroud, from the glass up to +60 | smooth black ABS, `mat::matte([0.012, 0.012, 0.014]).rough(0.22)`; four walls that lean in 20 degrees, one `Part::mesh`, 25 px wide in the middle of the top, 47 at the sides, 50 in the corners | black by itself; it mirrors the picture (part 5) | none | built as a 20 px rounded bar | front edge, slope and seam on all four sides; the picture's edge bows 25 px |
| 5. The picture's light on the shroud | three `mat::emissive` panels in place of the picture: red for the sun, green for the ends of the horizon, blue for the foot of the gear | the `emission` pass, all lamps off; one mask per colour channel, with the panels themselves cut out | none | missing | each wall shows what stands next to it, upside down, softer with distance |
| 6. Front lip, at +60 | the same ABS rolled over 4 px, `rough(0.15)` | one thin highlight that dies out at the corners | none | built, one line all round | no even outline |
| 7. Front face, out to 1440 x 560, radius 28 | moulded ABS, `mat::matte([0.016, 0.017, 0.020]).rough(0.5)`; 8 px wide in R4f, 20 px in the trial | a broad sheen from the soft lights | fine stipple (ComfyUI), strongest at the lip | built without a texture you can see | the stipple breaks up the sheen; the finish differs from the smooth walls |
| 8. Hood bezel | flat black frame, 8 px at the top, no shroud | a thin lit top edge | none | drawn in code | reads as a frame in daylight |

The sun, grid, ridge and type are light from the tube: they are drawn in code and need no render. Draw the shroud over the picture, so that its bowed edge cuts it: `Painter::clip` takes only a rounded rectangle.

## Motion plan

From `mod.rs` and `scene.rs` on the branch, unless marked "proposal". A beam has no inertia: light switches on its own frame. Only what the housing reflects moves like a thing.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Sun's slats | rpm between idle and `shift_rpm` | on at each slat's own rpm on that frame, off 120 rpm under (token `hysteresisRpm`) | R4f uses 14 pitches of 3 in the cockpit, 1 line lit in the lower half and 2 in the upper. On the hood use 4 pitches of 3, then 10 of 2, all 1 line lit. At shift the last three flare white gold. | built at free heights; the drive level is changed in the open files |
| Crown cells | rpm from the first rev stage to `shift_rpm` | the same latch | R4f moves the white, green and red stages to the slat ends in a 7, 3, 4 split | previous crown in code until R0 |
| Limiter | `on_limiter` | 10 Hz, 3 frames on, 3 off (token `limiterStrobe`); a 2 Hz breath with reduced flash | one part of 38 px, no glow | today all 16 cells, item 1 |
| Horizon | limiter | one scan line whose dark rows fill as its drive goes 0.35, 0.7, 1 (C7); steady, no halo | a bar from y -40 to -36 | built centred on y -40, half of it in a dark row; fog on the limiter |
| Grid scroll | `velocity_z`, integrated | a line every 4 m; a parked car's grid is still. Proposal: each line shared between its two nearest scan lines, the shares adding up to 1 | up to 32 lines, two rows each | built at free heights, so a line fades as it crosses the dark rows |
| Grid scroll at speed | the same | proposal: over 60 m/s a line moves more than a quarter of its pitch per frame at 60 Hz, so fade the near lines into a smear before 120 m/s, where they would seem to run backwards | wider, dimmer lines | open |
| Grid curve | yaw rate over speed | smoothed with 0.15 s, clamp 0.035 per metre, held at 40 m ahead | lane lines, one step per scan line as in Out Run | built as smooth strokes; the yaw rate is not verified in the game |
| Ridge | the car's own height | a sample every 5 m, 120 samples | polyline; proposal: it runs on behind the sun | built; it ends in a cliff 30 px beside the sun, on board R3 too |
| Upshift | gear | a 2 px streak runs out at 4000 px/s for 0.175 s. Proposal: the new gear is whole on its first frame. A 60 Hz tube paints a picture in 16.7 ms (B4) and these 207 px in under 7, so the 33 ms repaint is slower than any tube | line | built with the repaint; check frame 42 of the sequence |
| Chrome highlight | lateral G | the shared virtual light; the bands slide up to a quarter of the cap height | gradient | built |
| Window in the glass | lateral G | proposal: the shared virtual light, up to 25 degrees on a critical spring of 0.15 s ([TOKENS.md](../../../../../docs/design/TOKENS.md), `light`). A ball is the same all round, so turning the plate about its middle is exact: 105 px of travel at 240 px out | `Painter::rotate_about`, clipped to the screen, `BlendMode::Add` | open; today it stands still |
| Light on the shroud | sun, horizon and gear | proposal: their levels on the same frame, times the masks of part 5; never the part that strobes, which must stay inside its 42 px | three tints on four strips, a quarter of the plate's pixels, `BlendMode::Add` | open |
| Housing light | lateral G | crossfade of the two keys | image blend | built |
| Boot | race start | grid in 0.4 s, sun by 0.8 s; gear and speed live from the first frame | clip | built |
| Standby | parked for 30 s | down to 40% over 2 s | opacity | built |

C7 and B4 are rows of [RESEARCH.md](RESEARCH.md), section 1.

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
