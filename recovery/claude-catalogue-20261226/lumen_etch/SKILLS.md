# LumenEtch: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v1r4 | `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate`, `design:design-critique`; drafts with `visual-review render-svg`, the final through the `penpot` MCP on one writer | Sheets, slot, rev states and compact box in one round. Check with `glance` (gear 7:1, speed 4.5:1, sill 3:1) and `probe` |
| Glass study for R0 | `rust-best-practices`, `optical-oled-physics-audit` | One gear stack of `OpticalGlass` sheets in PMMA, rendered with the kit |
| Engraving texture | `comfyui-hero-textures`, `kit-and-prebuild-reuse-gate` | The prompt and seed 620001 are in `kits.rs` on the branch. A [500 dpi laser raster](https://www.epiloglaser.com/en-uk/resources/sample-club/laser-cut-engraved-acrylic-led-sign/) is 0.16 px a line on this screen: enlarge the texture until one melt pit covers 3 to 6 px, or it turns into flat grey |
| Stacks and sill | `film-grade-hardware`, `blender-hero-assets` | The table below. FG1 compares the lacquer with film still 03 (almost black, one thin line on the edge, one soft pool), the acrylic with references 01, 09 and 17 |
| Code | `superpowers:test-driven-development`, `rust-best-practices`, `instrument-motion` | `stack.rs` and `sill.rs` first, both without a `Painter`, then `mod.rs`. Snap the 6 px score to whole px at every user scale, or it beats |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | The gear's top half at the blur gate; shimmer on the scored lines; the strobe's box |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-liquid-glass |

## Blender plan

Nothing is rendered yet and the recipe is empty. All rows are proposals, from the back layer to the front. 1 px is 0.317 mm on the 55-inch panel, so a 1.5 mm sheet is 4.7 px thick.

**Camera.** `Frame::rect(-720.0, -1750.0, 1440.0, 1990.0).scaled(2.0).persp(47.3, 0.0)`, cropped to the envelope. Its centre is the driver's eye height, 755 px above the anchor; its distance is 1,892 px (0.60 m). The front sheet lies at z 0 and keeps its pixels (`hero/frame.rs`), and each sheet 10 px deeper climbs 3 px. In the library's usual ortho frame twelve sheets look like one.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Backing of each stack | flat black: `mat::matte` with `spec` 0; [US 2,751,584](https://patents.google.com/patent/US2751584A/en) names black felt | mirrors nothing | none | to do | black between the sheets, no grey card |
| Sill base | black lacquer: `mat::piano_black` at roughness .40 under its coat at .05 | front lip rolled over 7 px, a ledge, a bright land, a dark wall down into the slot | none | to do | a slot with depth, not a line; one light you can name in the lacquer |
| Slot | a reflecting floor (US 6,481,131), flat black walls | light leaks where a sheet ends: on reference 01 the base reads 0.37 at the slot's end, 0.07 in front | none | to do | a pool of light at both ends |
| 38 LEDs in the slot, 19 a side | square 5 mm packages, 15.8 px on a 30 px pitch; `mat::led_cap` over a die | a hot spot in the lowest 17 px of the sheet, spill on the slot wall | none | to do | separate points, as in reference 09 |
| Rails | a black channel round each sheet's foot, as US 3,382,495 holds its plates | hides the foot, keeps light from the next sheet | none | to do | only the fed sheet lights up |
| Two tach sheets, 570 x 52, from x 30 to 600 on each side | clear acrylic: `mat::glass` with `ior` 1.4905; lower edge polished, so that the LEDs stay separate | band scored on the rear face, 3 px lines on a 6 px pitch, 44 px high | frost on the lines | to do | a band at the glance, cut lines at 1:1 |
| Strobe pane, 40 x 42, in place of the middle LED pair | the same, side walls polished, 10 px of black on each side | its own LED | the same | to do | its light stays in the pane, no pool on the base |
| Gear stack, 12 sheets | the same: `Part::extrude`, 4.7 px thick, 0.5 px bevel, 10 px apart, air between | each top edge one thin line, 3 px above the one in front; the fed sheet's two side edges lit, thin, at most 0.35 | none in the clear part | to do | twelve edges counted beside reference 17 |
| Speed stacks, 3 x 10 sheets | as the gear, cells 100 px apart | the top edges also step 2 px toward the gear | none in the clear part | to do | the digit reads before the edges |
| Tyre plan and name plate | one thin sheet each, own light | as the gear, dimmer | none in the clear part | to do | the Porsche wordmark readable at 1:1 |
| Every engraving | a V-cut with rough, broken walls in the rear face (US 2,751,584 scribes it with a diamond) | lit: `graded_etch`, the cut line brightest, upright lines inside. Unlit: at most 2.5% of that | cast-acrylic frost, 4096 px | live in the kit, not baked: font, name and logo can change | scored plastic beside reference 01, not a flat fill |

- One scene holds all still parts, so that the base mirrors the lit slot. Left out on purpose: the black cap that closes a Lixie, because our top edges carry the depth and the shift line.
- **Render the light once.** Light adds up. Render one LED in a sill five LEDs wide as a white `emission` pass; the kit adds that sprite 38 times, 30 px apart, with `BlendMode::Add` in the palette's colour. The same run gives the strobe pane and the fed sheet's top and side edges. No layer per LED or per sheet is needed.
- **Cycles will not carry light up a sheet.** A ray at 30 degrees meets the faces 31 times on its way up the 250 px window; the library stops at 16 bounces, 8 of them reflections (`hero/bpy.rs`, `gpu_cycles`). So nothing in the plate is lit through the acrylic. The recipe computes the LED-into-acrylic angle table (256 x 1), and the sprite's hot spot follows it.

## Motion plan

No code exists. Constants come from RESEARCH.md sections 0 and 4 or from the motion skill; every row is a proposal.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Sill light | rpm between idle and shift point | no spring: light has no inertia. 19 LED pairs close on the gear, 366 rpm each on an 800 to 7,760 rpm car. The front pair is lit by its share of the step, so the front slides and needs no hysteresis; it blurs over 1.14 x height | LED sprite, added per LED | proposal |
| Shift | `shift_rpm`, `no_shift_cue` | full and steady on its own frame | the same sprites, and the gear's top edge | proposal |
| Limiter | `on_limiter` | `Strobe::LIMITER`: 10 Hz, lit first, in the 40 px pane only; the dark half keeps a fifth. `Strobe::breath`, 2 Hz, with reduced flash | the pane's sprite | proposal |
| Gear | `gear` | the new sheet at 70% on its first frame, 100% within 50 ms; the old one at its unlit level on that same frame (DGM5) | live glyph, state from `HeroGear` | proposal |
| Speed digits | `speed_ms` | whole digit at once, hysteresis 0.6 | live glyphs | proposal |
| LED level | `throttle` | 85 to 100% | multiplies all sheets | proposal |
| Depth under G | `g_lat`, `g_long` | the driver's head moves, not the glass: the rearmost edge shifts 2 px per g, 6 px at most, the others by their depth; critically damped at 12 rad/s (token `parallax`). Lit numerals stay put | edge sprites | proposal |
| Light over the edges | `g_lat` | `VirtualLight`: -135 degrees, up to 25 more at 1.5 g, 0.150 s | kit glass | proposal |
| Show | first `race_on` | light climbs the sheets in 200 ms; gear and speed readable from the first frame; a plain fade with reduced flash | sprites and glyphs | proposal |
| Idle | nothing | still: an LED sign does not breathe | none | proposal |

## Reuse

- `fh6_kit::optics`: `Dispersion::PMMA`, `uniform_etch` (the sill, reach 64 px), `graded_etch` (the numerals), `graded_etch_top_escape`, `led_mixing_distance`, `opposite_edge_exit`, `normal_reflectance`.
- `fh6_kit::OpticalGlass` in one `LayerOptions::glass(0.0)` layer; `common::VirtualLight`; `HeroGear` for its state; `TabularSpeed`; `ShiftLights::update_split` for its timing only; `label` for the logo zone; `glass_plate::dimming_pad` behind each stack.
- The studio map of [liquid_glass](../liquid_glass/README.md), and `assets/glass/blue_noise_128.png` for grain.
- HyperbolicTiles' computed `etched_glass_grain`: put it on one FG1 sheet with the ComfyUI texture, before a second run.

## Commands

The first two need no lane: start them from the root of a checkout, with the exe in `%USERPROFILE%\Documents\Dash_Tools\bin\`. Run the others through their lane (shared rules).

```
visual-review.exe render-svg v1r4_02.svg --guide --dash lumen_etch
visual-review.exe glance <frame>.png --anchor cockpit --zone gear:-170,-195,340,250:7 --zone speed:-540,-140,300,130:4.5 --zone sill:-600,100,1200,128:3
cargo test -p fh6-clusters lumen_etch
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters lumen_etch build --set lumen_etch
cargo run --release -p preview-export -- --cluster LumenEtch --out D:\FH6\dashes\lumen_etch\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\LumenEtch\held_sequence --frames 45-71
```

## Gaps

- The kit lacks the fan function: the share of light above a run of lit LEDs (RESEARCH.md 0.2, finding 4). It goes into optics.md first.
- The kit has no look-down projection for a stack and no loss through the sheets in front. Both are a few lines in the dash's own `stack.rs`.
- `common::tyre_slip` uses Celsius and physical slip edges; the game sends other units. Shared code, for the coordinator.
