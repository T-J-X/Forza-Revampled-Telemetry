# GlyphDotMatrix: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Save the open work | `rust-best-practices` | Nine files saved at f828add4 |
| Board r8 | `fh6-hmi-design-rules`, `automotive-hardware-parity`, `driver-glance-and-motion-audit`, `fh6-visual-review` | Every visible change in one round. `ref_26` and `ref_34`, straightened, stand beside it; `glance` on each state |
| Plates | `film-grade-hardware`, `blender-hero-assets`; `comfyui-hero-textures` only if a grain comes back | The table below, all three parts in one run. `ref_26` is the bar for the lit package, `ref_34` for the unlit one |
| Code | `rust-best-practices`, `instrument-motion` | `geom.rs` and its tests first, then `die`, `lens` and `draw_filter` |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Blind read of 3, N and 8; colour-vision views of the bar's end; held shift and held limiter |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3B) | Run with orch-retro |

## Blender plan

Recipe on the branch, with its own Blender code: Cycles at 128 samples, seed 2101, two light keys (l160, l110), 2 px per screen px, 8-bit files. The gear stands in a world of 0.9 and its neighbours in 0.35. For the next set: one world and one exposure for all parts; four large soft lights round each part (`area_light` at azimuth -90, 0, 90 and 180, 30° up); 256 samples; 16-bit files; a knee that ends at 0.35. The parts run from back to front. On the speed package 21.24 px are 1 mm.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Speed: ceramic floor | fired alumina, plum-grey, matte, roughness .42 to .62 | paler than the frame, darker at its foot | ceramic grain, seed 2102 | rendered at 0.008, too dark | the floor is brighter than the frame |
| Speed: gold print | thick-film gold in the colour of real gold, roughness .4; today .42 .30 .14. One trace under each row out to its driver; five or six pads of 5 x 9 px under each character, five above each driver | each pad catches the key; 6 to 7 times the floor | none | pads only, five above and five below every character; hardly visible | pads and traces counted against `ref_26` |
| Speed: 140 dice | bare chips, 9.5 px on 12 x 14 px, smooth top with a metal pad in the middle | four dark cut sides, a thin lit edge | none | 11.5 px on 14 x 14 px, no pad | square, with a pad, rows apart |
| Speed: gold wires | round wire, 1 px. One a column, stitched from die to die through all seven rows to its pad; seven short ones on each side of a driver | one hot point on each arch | none | stubs that end at the first die | a thread runs down every column |
| Speed: 2 driver dice | silicon, mirror-flat with a fine grey metal pattern, 24 x 72 px, between characters 1 and 2, 3 and 4 | mirrors one soft light; 1.6 times the floor | the pattern, made in the recipe | a plain slab of 20 x 98 px, as dark as the floor | found at once on the unlit plate |
| Speed: frame | black glass seal on the ceramic wall, about 16 px wide, inside corners rounded | the darkest part, with one thin bright line at the lid's edge | none | 5 px wide, paler than the floor | a black frame round a paler floor |
| Speed: lid | clear flat glass, IOR 1.5, polished edge | one soft window reflection over the blank first character, gone before the digits | none | rendered; no reflection | you can name the light in it |
| Gear: bezel, 216 x 288 | moulded black plastic, smoother than the module | rolled lip, ledge in shade, dark wall down to the module. The brightest part is 7 times the darkest; today 1.6 | epoxy grain, seed 2103, finer scale | v2 saved at f828add4. A flat grey tile with a thin even edge | it stands up; the light side and the dark side differ |
| Gear: module, 150 x 210 | black epoxy, matte and flat | a shadow line where it sits in the bezel | epoxy grain | missing: one piece with the housing | two parts, not one |
| Gear: 35 discs | white diffused epoxy, 24 px, flush, smoother than the face | a hairline joint, no light of their own | none | sunk in 27 px wells, so each has a dark ring | pale flat discs; no ring, no glint |
| Bar: 8 modules of 8 x 3, and the brake row | as the gear's module and discs, 14 px on 18 px. Joints are hairlines, half-way between two dots | one bezel round all of them | epoxy grain | saved at f828add4; grey tiles with dark joints | one strip built of modules |
| Filter sheet | smoked polycarbonate; louvre level, or none | one reflection per window | SDXL, seed 2104 | built; `draw_filter` runs the slats on the diagonal | seen only at a raking key |

Over the plate the kit draws the light:

- **Lit die:** a square in the LED colour, a dark pad of 3 px in its middle, a glow that reaches the next die of its row and stops before the next row.
- **Lit disc:** a hot centre, colour to the edge, a soft spill on the black face.
- **Order:** all glows of a character first, then all its dots. Today `die()` paints glow and die together, so each next glow covers the die before it: the right side falls from 0.63 to 0.39, and only the last die of a row is whole. `lens()` with its halo on (the gear) has the same fault over 2.4 px.

## Motion plan

From the code on the branch, except where a row says proposal. The part lights a column and darkens it again inside 2 ms (AN 1016, `ref_18`, p. 3), so every dot is full on its first frame and dark on the next.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Bar fill | rpm, idle to limiter | `light_rpm`, whole columns; moves on after 1.0 column (0.6 at `558c6e3b`), so a 30 rpm wobble no longer flickers the head | kit | saved at f828add4 |
| Brake row under the bar | brake | whole columns, left to right, amber at 0.8; raw value | kit | built |
| Red zone and gear rim | rpm over the live shift point | full on its first frame; 120 rpm hysteresis | kit, bloom on the rim | built |
| Limiter element | `limiter_light_on` for the current style | 10 Hz with an ember at 0.5, 2 Hz breath, or steady full light | kit | all three covered by tests. R7 gave 608 px in 38 × 20. R8 proposes one 36 × 18 px white-to-dark area. Verify the physical build in all modes |
| Gear glyph | gear | new glyph whole on its first frame; rows rise from 0.6 to 1.0 top to bottom in 0.05 s (brief). A row-cathode module is lit row by row, so the direction is right (RESEARCH 1.2, E1) | kit | built |
| Speed digits | speed | hysteresis 0.6; the digit changes whole, as the part redraws within 10 ms | kit | built |
| Dimmed dots (bar body 0.55, past the peak 0.35) | rpm and the learned peak | linear light at one hue, as an LED dims by its on-time | kit, `Color::intensity` | built |
| Dyno bins | power at 0.95 throttle or more, per car | keeps the highest value; spikes over 1.5 times the peak dropped after 8 bins; no torque under 300 rpm | kit | built |
| Operating point | rpm and power | raw | kit, 0.45 | built |
| Boost column | boost | 9 dots to 22 psi; hidden until 0.5 psi has been seen | kit | built |
| Light on the housings | lateral G, held to 3 g | `VirtualLight`; keys cross-faded from -160 to -110 degrees | sprites | built |
| Reflection in the lid and the gear's window | the same light | moves with the housings' light, never over a digit | in the two key renders | proposal; it replaces a glint on each lens, because the discs are flat |
| Start-up | none | no warm-up: gear and speed are live on the first frame | none | on purpose; the code has no boot |

## Reuse

- `common::VirtualLight`, `common::label` for the logo zone, `common::ShiftLights` for its latch, `fh6_kit::Hysteresis`.
- `dyno.rs` is a tested file without a `Painter`. Another dash that learns a curve can start from it.
- The recipe's helpers `slab`, `drill`, `disc` and `wires` build most of the table. New: a stitched wire over several dice, and the driver's pattern.
- The epoxy and ceramic grains are in `D:\FH6\dashes\glyph_dot_matrix\masters\comfyui\`.

## Commands

For R7 use the archived render script. R8 uses `boards/r8_codex/board250.mjs` with the 60 packets in `sequence.ndjson`. Keep the artwork at 3840 × 2160. Render the SVG with visual-review, then place the pearl asset with `attach231.ps1` at 49% opacity. Keep each functional group in its existing Penpot layer. The state files, print zones and optics are in `proof250`. The independent exports and `review/summarise.py` are in `penpot215/optics250`. Inspect every label, including each scale numeral on both spans. The 900 weight and the 10 px clearance after POWER belong together.

```
cargo test -p fh6-clusters glyph_dot_matrix
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters glyph_dot_matrix build --set glyph_dot_matrix
cargo run --release -p preview-export -- --cluster GlyphDotMatrix --out D:\FH6\dashes\glyph_dot_matrix\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\GlyphDotMatrix\held_sequence --frames 45-71
```

## Gaps

- The kit has no LED dot: neither a moulded disc with a hot centre nor a bare die with a dark pad and light along its row. This dash draws both.
- The hero library has no bright surround, bare die, stitched wire, thick-film gold or fired ceramic. The recipe models its own. `img::cap_highlights`, the knee, is not on `main` (commit `2e3b1a14`).
- No photo on file shows a yellow die unlit. The green part's dice are red-brown (`ref_23`), the red part's blue-grey (`ref_34`).
