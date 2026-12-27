# PorscheAnalog: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Rework board | `automotive-hardware-parity`, `kit-and-prebuild-reuse-gate`, `penpot` MCP on one writer | Place the rings, marks and needle of the centre dial at the radii of the Blender plan. Compare sheets with R1, R2 and R3 in both orders. R2 is shot from below: its mouth stands 0.03 R above its floor. So lay floor parts over the hub and bezel parts over the mouth. Our driver looks down, and our mouth sits 6 px low |
| ComfyUI plates | `comfyui-hero-textures` | One dusk sky for the reflections (`pa_sdxl_dusk`, prompt in `DIRECTION.md` 8.2). Name only the sky in the prompt: build 1 asked for a dial and got a dial |
| Blender plates | `film-grade-hardware`, `blender-hero-assets` | The table below, lit as one cluster. Rings: `Part::lathe` on a `Profile` with `round` points. Bars: `Part::extrude` on `Outline::rrect`. What glows: `Passes { emission: true, .. }` |
| Code | `rust-best-practices`, `instrument-motion` | `mod.rs`, `tubes.rs`, `hardware.rs`, `readout.rs`, `scale.rs`; new `shift.rs` (the steps of the shift display) and `geom.rs` (the recipe's numbers equal the dash's), `DIRECTION.md` 9.1 |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Held shift, held limiter, blind read of gear and speed in the smaller bays |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel | Run by orch-retro |

## Blender plan

The still parts in layer order, from the floor to the glass. Radii are R2's, measured on 2026-12-22, then ours in px at R 232; `DIRECTION.md` sections 3 and 8 hold the rest. A private axial section has been rendered at one key. The table records the production plate plan. The four side tubes repeat the rings at their own radii (`DIRECTION.md` 2.4). This dial is one metal and five blacks, so what tells the parts apart is finish: keep each real finish, lower the exposure by 3 stops, stand four large soft lights round the cluster (`Light::soft`), and render all still parts of a layer in one scene at their true heights.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Centre well and two bays, to 0.56 R (130 px) | black glass, sunk 9 px (`mat::piano_black`, clamped to 0) | none of its own | none | planned | reads as an opening, not as a drawn circle |
| Well lip, 0.56 to 0.58 R (130 to 134 px) | gloss black chamfer, 3 px | on R2 two arcs, right (10° to 35°) and left (160° to 215°), dark between; the direction has one | none | planned | two short bright arcs, never a closed ring |
| Turned band, 0.58 to 0.75 R (134 to 174 px) | grooved black, not metal: `mat::matte`, real grooves 4 px apart (R2: about 2 px), level 0.012 to 0.016 | no wedge: R2 stays within about 2 to 1 round the ring | none | planned; `main` is one flat value | grooves show, and the band is three times lighter than the track |
| Inner satin slope, 0.755 to 0.81 R (175 to 188 px) | smooth satin black, roughness 0.32, climbing outwards | near 0.006 at the top, its gleam at most 0.35 on the light's side; it turns with G | none | new, not in the direction | brightest 10° at least 7 times the darkest |
| Tick track, 0.815 to 0.87 R (189 to 202 px) | matte black strip, 0.004 (`mat::matte`) | none of its own | none; the old paint grain goes | planned | the darkest ring, black beside the lit bars |
| Thousand-bars, 0.772 to 0.87 R (179 to 202 px), 7 px wide | cream light pipes standing 2.7 px proud across slope and track (`mat::lume`, 0.50) | rounded lit edge; the inner end hangs over the slope | none | planned | a solid bar with a side, as in R2 |
| Joint and gloss foot, 0.87 to 0.905 R (202 to 210 px) | a dark gap of 2 px, then gloss black, coat roughness 0.05 or less | one short twin of each mark, at 0.12 to 0.30 of its light | none | new; the direction's soft scallop up to the lip goes | the twins are crisp and end at 210 px |
| Tube wall, 0.905 to 0.955 R (210 to 221 px) | satin black like the inner slope, 135 px deep | gleams on the same side as the inner slope, black at the top | none | planned; `main` has no wall | two gleams side by side, the black track between them |
| Tube lip, 221 to 232 px | satin black lacquer, roughness 0.32, crowned, 11 px wide | rolled edge, a dark ledge, then the wall; one soft band that ends on the part | none | planned; `main` has a thin glossy ring | the lip has a top, an inner edge and a shadow below it |
| Shift display beside the rev counter | the car's own, from a named photo; caps in `mat::led_cap` | dark unlit; lit, a hot core and a soft edge | none | new: it replaces the eleven lenses of the direction (Lead · Design, 2026-12-22) | beside the photo at one size |
| Hub, 0.082 R (19 px) | spun aluminium cone, roughness 0.22 (`mat::spun(metal::ALUMINIUM)`), on a matte black collar a little wider than it | a split highlight, two opposite wedges; R2 also mirrors the lit tail in the cone | none | planned; `main` has a black dome | bright, dark, bright, dark, over a black ring |
| Needle (kit, not Blender), white from 19 to 169 px, pin to 179 px where the bars begin | white lit body, 10 px narrowing to 6 px, two thirds white face, one third grey facet; clear pin; smoked tail block | even light from cone to end, as R2 shows: no brighter tip, no dim root | none | planned; `main` has an orange blade | the white ends on the band, before the slope |
| G bowl | dark gunmetal, engraved rings (`mat::spun(metal::GUNMETAL)`) | a lit bead that throws light on the bowl | none | planned; `main` has thin drawn circles | the rings are cut into metal |
| Crystals on the three large tubes | clear acrylic: `OpticalGlass::new(&Dispersion::PMMA)`, in the kit | a veil of dusk, at most 0.045 | the dusk sky | planned | nothing at rest, a pale veil in a corner |

## Motion plan

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Rev needle | rpm with its rate | token `needle`: 0.070 s, ζ 0.75, feed-forward; no lead for 0.15 s after a gear change; never past the data (`common/tach.rs`, `approach`) | live: `Shape::needle`, with `Shape::line` for facet and pin; on `main` a sprite at 8 light angles | on `main`; the last rule, the pin and the lit tail are to add |
| Needle fan | a step of more than 3° in one frame, which is the family's 180°/s (tokens `motion.afterimage`); the review upshift is 26° | one frame, from the old angle to the new, at most a tenth of the needle's light and at most 0.08, falling to 0, never across gear or speed. That stays under the 0.10 at which the flash audit counts a change. None with reduced flash. The library's four ghosts (`Afterimage::Lfa` in `common/needle_dial.rs`) would stand 26° apart and read as five needles | `Shape::arc` with `Gradient::conic` | new, approved; on the board's frame strip |
| Needle shadow | the needle's own value, the light's angle | 19 px away from the light for 16 px of height, σ 3.5 px, 40 % (`DIRECTION.md` 4.3) | live, before the marks | planned |
| Rev needle on the limiter | the bouncing rpm | holds the peak 0.1 s, then sinks 400 rpm/s; band 200 rpm (`readout.rs`) | same | on `main`; move it from `max_rpm` to `limiter_rpm`. It holds the hand only: it starts before the shift on cars under about 6,670 rpm, so no lamp may follow it |
| Track scale | the car's shift rpm | critically damped spring, period 0.9 s | kit; the gleam on the black rings does not turn with it | on `main` |
| Shift display | `shift_rpm`, raw rpm | stages at 0.75 to 1.00, 120 rpm release; after an upshift its last step stays dark until the rpm is under 0.95 | kit light on its caps | rewrite: raw rpm, no blank of the whole row on an upshift |
| Limiter | `on_limiter` only | 10 Hz, one part (`StrobeClock`, `Strobe::LIMITER`); a 2 Hz breath with reduced flash (`Strobe::breath`) | kit | rewrite: `main` strobes three lenses from the shift point |
| Red on the hub cone | the display's step, from 0.95 of the shift rpm | `common::shift::LimiterCue`, 50 ms up, twice as fast down, steady through the strobe (`DIRECTION.md` 4.4) | emission sprite on the cone, tinted | planned; replaces the orange halo |
| Gear and "+" | raw gear; the display's last step | the new gear whole on its first frame (`HeroGear`); "+" on the shift frame, gone on the gear's frame | kit | on `main`; the glossy ball goes |
| Tube mouths against floors | lateral G | proposal: 4, 3 and 2 px per g by tube, clamped at 1.5 g, on a critically damped spring at 12 rad/s (the `parallax` token, not bound in the kit) | two layers per tube | planned |
| Light swing | lateral G | `VirtualLight`: -135° plus up to 25° at 1.5 g, 0.150 s, critically damped | turn each tube's plate by that angle: the gleam moves on slope, wall, lip and cone, and the band stays even; on `main` three light angles per tube, blended | on `main`, to change |
| Speed, power and boost needles | packet values | speed on the `needle` spring without feed-forward; power and boost `Smoothed`, 0.10 s; speed digits raw through `Hysteresis` 0.6 | live, a full needle from each hub | on `main` as rim pointers, with digits at 5 Hz: drop both |
| G bead | lateral and longitudinal G | token spring, clamped at 1.5 g (`GBall`) | kit | on `main` |
| Greeting and start-up | parked in neutral; the first race start | the greeting fades in 200 ms while the G content is at full ink from the first moving frame. No needle sweep: no source says that the 992.1 has one | text, kit | on `main` with one shared fade, to change |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `VirtualLight`, `GBall`, `ShiftLights::update_split`; `fh6_kit::logo::draw` for the logo zone; `fh6_kit::OpticalGlass` for the three crystals; `TickRing` for the 100 rpm ticks. `NeedleDial` does not fit: its sweep is fixed at 270°, and this dash needs 240°, 230° and 228°.
- `readout.rs`: the limiter hold that other dashes copy. Keep it.
- Film still 02: the grooved black rings round its dials, beside polished rims, are the film's nearest part to our band and slopes. Put them on the FG1 sheet with R2.
- `porsche_analog_tach_lightpipes.blend` in the study folder: lenses cut into the ring. It is a light test, not the look: there the lit blocks sit on top of the ring.
- Not again: the dial grain master (seed 70701). The direction drops it for the wrong material and a visible seam (8.3).

## Reproduce the R1 section

Use the branch under [TASK.md](TASK.md) and run from the root in the build lane. The scoped library tests exercise the proposed inputs. The Forge exporter is opt-in and emits a scene description to stdout.

```
cargo test --locked -p fh6-clusters --lib porsche_analog
cargo test --locked -p asset-forge porsche_analog
cargo test --locked -p asset-forge porsche_analog::board_r1::export_section -- --ignored --nocapture
```

Extract only the single JSON object with 12 parts, one rig and `out` set to `.`. Keep it as `hero_pa_r1_section.json` in a new private study directory. Use the matching Forge binary there. Check first with `asset-forge --lane local hero-scene hero_pa_r1_section.json section --level normal --check`. For an authorised render, take the lane and run the same command without `--check`. Record the backend, studio and exact source hashes. A local lane name alone says nothing about the device.

The CPU study used Blender 5.3.0, Cycles and OpenImageDenoise, seed 0, 48 samples at 960 × 960 and exposure −1.5. Inspect the graded 480 × 480 view at 100%. Measure on the raw 16-bit Standard image before grading. The section uses the rig in [board_r1.rs](../../../../../tools/asset-forge/src/recipes/porsche_analog/board_r1.rs). Keep it separate from the full plate plan above.

## Commands

```
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters porsche_analog build --set porsche_analog
cargo run --release -p preview-export -- --cluster PorscheAnalog --out D:\FH6\dashes\porsche_analog\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\PorscheAnalog\held_sequence --frames 45-71
cargo run --release -p visual-review -- unwrap <R2 or our dial crop> --center <x,y> --radius <in,out> --ppd 4
```

## Gaps

- No shared tube with a separate floor and mouth. This dash would be the first to build one; HakosukaS20 and SkylineR34Mfd have deep wells too.
- No kit paint that blends two sprites without lifting their edges (asked for in `HANDOVER.md`).
- No wide, bold, plain grotesque for dial figures among the bundled dashboard fonts. No new font comes: item 1 of [TASK.md](TASK.md) names the three faces to compare.
- The [type comparison](RESEARCH.md) covers three treatments. The face still needs a design decision beside R2 at one size.
- No needle in the kit with a clear pin or a lit tail (`Shape::needle` is one taper). The ghost trail belongs to `NeedleDial` alone and leaves separate blades, not a filled fan.
