# Gt7HoodPro research: Gran Turismo 7's Bonnet View meter

The November 2026 manual and packet study established the parts. The updated dimensions below come from the 22 December measurements in [AGENTS.md](AGENTS.md) and [TASK.md](TASK.md). The still numbers refer to the sibling's `gt7_cockpit_pro/research/references/ref_01` through `ref_09`. The [28 December check](#original-stills-checked-on-28-december-2026) found and measured the originals. The timing question stays open. Use the manual links below for provenance and keep the private pictures out of Git and distribution.

## What this dash recreates

**The compact meter that Gran Turismo 7 shows in its Bonnet View**, the view our hood camera matches. GT7 has four racing views: Cockpit, Normal (bumper), Bonnet and Chase ([GT7 manual, "Racing Views"](https://www.gran-turismo.com/gb/gt7/manual/race/03)). The meter changes with the view:

- In the **Normal View** GT7 draws its full meter: a round speedometer on the left, a round tachometer on the right, a trapezoid centre pod and the multi-function display under it ([GT7 manual, "The Race Screen"](https://www.gran-turismo.com/gb/gt7/manual/race/02), items 13 to 23). TJX assigned that meter to `Gt7ModularTripod` (CATALOG row 14, TJX override of 2026-11-23), so this dash does not copy it.
- The **Bonnet View** picture shows one low band over the car, with a translucent pod beneath the strip ([Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03)). The Cockpit and Chase pictures also use the compact band, as [the cockpit study](../gt7_cockpit_pro/RESEARCH.md) records in §1.1.

The manual's own wording for the parts (race screen, items 13 to 23) names what each piece does; the Bonnet View picture shows how they are arranged when the meter is compact.

## What makes it recognisable

Measured in the Bonnet View picture of the manual (1920x1080) at 2.56x in the browser, then doubled to 4K and written relative to the screen's centre line, which is our hood anchor's x (1920). y grows downwards.

### Layout (left to right)
1. **Tyre diagram**, far left, about 210 × 214 px centred about 1130 px left of the screen centre. Still 03 shows two arcs and a capsule between four white pills of 36 × 83 px. GT7 also indicates compound, heat and wear (race screen item 20).
2. **Small round gauge with a box under it**: a thin semicircle scale (about 164 px across) with a fuel pump icon in it, and under it a translucent grey rounded box holding the odometer, "000007.7" in light digits (about 190x38 px). The fuel meter shows only in races with fuel use (item 15).
3. **Driver-assist telltales**: circled icons in a 2x2 grid (about 60 px circles). White means on, grey off, red engaged (items 22 and 23). The same grid sits on the right of the band.
4. **Brake bar**, left of the rev bar, and **throttle bar**, right of the gear: slim vertical bars inside a thin outline bracket that fill white with the pedal. Red shows how much ABS or traction control takes away (items 16 and 19).
5. **Rev bar** on the centre line. The ends lie 27 px below the crest over 788 px in stills 03 and 09. About 80 upright marks, within one, repeat across the bow in 03 and 06. The strip stays dark before the alert (point 10).
6. **Steering dot**: a small red dot just above the rev bar's centre that slides left and right with the steering (item 13).
7. **Speed | gear block** under the rev bar: the speed in light, squared digits (cap about 54 px at 4K), right-aligned to a thin vertical divider on the centre line, with the unit ("mph" or "km/h") small under it; the gear in a bold squared digit (cap about 80 px) right of the divider (item 14).
8. **Suggested gear**: a red rounded box (about 86x70 px) right of the gear with a gear number in it, and the transmission tag ("AT" or "MT") under it. The packet decode calls this the assist's suggested gear to downshift to, with 15 meaning no suggestion, when the box is hidden ([PDTools `SimulatorPacket.cs`](https://github.com/Nenkai/PDTools/blob/master/PDTools.SimulatorInterface/SimulatorPacket.cs), `SuggestedGear`). In the race screen picture it reads 2 while the car is in 4th and the braking suggestion is shown. Still 07 puts black ink on the red face, measured at 5.1:1. The December review measured about 3:1 for the built white digit on the pink face after bloom. Check the v4 black digit and chevron outside bloom at 4.5:1 on each key.
9. **Multi-function display**, far right of the screen, outside the band: a paged panel with a title, an arrow and page dots (item 17).

### The rev bar and the shift indicator
10. The manual says the shift indicator **lights up as the revs get close to the red zone** (item 13). In the Bonnet View picture, near the top of second gear, **the whole lit run is red-pink**, not just its end. The first build read this as a white run from idle that changes colour all at once at the alert point. **Corrected 2026-11-28** from the Normal View pictures researched for `Gt7ModularTripod` ([its RESEARCH.md](../gt7_modular_tripod/RESEARCH.md), point 20, pictures 1 to 6 of the manual's race pages): the same strip is **dark until the alert range**, then lights red-pink from its left end. Pictures 1 and 2 (tach fill white, below the alert) show an unlit strip; pictures 3, 4 and 6 (tach fill red) show it lit red over 57%, about 45% and about 35%. The Bonnet View picture is one taken inside the alert, so it fits the same reading. **Our reading:** the lit length is the share of the way from `MinAlertRPM` to `MaxAlertRPM` (point 11).
11. The packet carries a **minimum and maximum rpm for the rev alert** and a flag for **"rev limiter blink alert active"** (the decode's words: "Minimum RPM to which the rev limiter shows an alert", "Maximum RPM to the rev limiter alert", "Rev Limiting is active"). **Our reading:** the indicator lights between the two and blinks at the limiter ([`SimulatorPacket.cs`](https://github.com/Nenkai/PDTools/blob/master/PDTools.SimulatorInterface/SimulatorPacket.cs): `MinAlertRPM`, `MaxAlertRPM`, `SimulatorFlags.RevLimiterBlinkAlertActive`).

### Colour, light and type
12. **Monochrome white and grey with red accents**, sampled from the picture (a JPEG over the scene, so approximate): lit ticks red-pink about `#C84F70` (the Normal View pictures give about `#E0405A`), unlit ticks about `#333132`, the suggested-gear box pure red about `#E8090E`, digits warm white about `#F9F6F1`. The later measurements give RGB (208, 57, 77) in 07 and (193, 74, 101) including gaps in 03. The lit run has no white core. In 07 the road already keeps its colour 20 px above the run.
13. **Squared digits with rounded corners**, lighter for speed and heavier for gear. The 22 December lettering pass drew wide strokes from the measured proportions (`common/wide_digits.rs`).
14. **Smoked pod** beneath the strip in 02 and 03. In 03 the grey trapezoid takes the white bonnet from 229 to 168, raising the reading from 1.3:1 to 2.4:1. Decision 84 permits this one backing. Render a darker v4 pod without keylines and check 7:1 for gear and 4.5:1 for other live figures over black and white.

### Behaviour
15. The braking suggestion turns the meter red with blinking text before corners (item 11).
16. Blind-spot semicircles light either side of the speed and gear when cars are alongside (item 14).
17. The handbrake telltale lights while the handbrake is on (item 15; the packet has a handbrake flag).

## What the four stills establish

The values below reproduce the still readings from item 1 of [the task at the signed base](https://github.com/T-J-X/Forza-Revampled-Telemetry/blob/7b2a3ed17bd0dea6d0adc4d1c1d36061eab7819e/crates/fh6-clusters/src/clusters/gt7_hood_pro/TASK.md#L23). Only the last two columns are calculated. For lit fraction `f` and rpm ratio `r = rpm / red-zone start`, a linear run ending exactly at that red line would begin at `(r − f) / (1 − f)`. A dark strip only bounds the start.

| Still | rpm | Red-zone start | Lit | r | Conditional start |
|---|---:|---:|---:|---:|---:|
| 08 | 4,889 | 6,726 | 0% | 0.727 | ≥0.727 |
| 06 | 6,178 | 6,711 | 58% | 0.921 | 0.811 |
| 07 | 6,556 | 7,040 | 58% | 0.931 | 0.836 |
| 09 | 7,074 | 7,480 | 64% | 0.946 | 0.849 |

Decision 86 sets **0.86 of the shift point** for v4 across all three GT7 dashboards. A pull at 3,000 rpm/s ending at an 8,000 rpm shift gives `8000 × (1 − start) / 3000`, or 373 ms at 0.86 and 187 ms at 0.93. GT7's full point and limiter timing still need a timed Normal View pull. The packet and these stills cannot establish either.

### Original stills checked on 28 December 2026

All nine JPEGs in the private Cockpit reference folder matched the names, sizes and SHA-256 digests in `FETCHED.md` from 28 November. Use the row numbers for 05 and 09 in `SOURCES.md`, where the proposed filenames differ. The four Normal View crops are 1920 × 800. Fit the dial to the nine major marks from 0 to 8,000. At radius 166–171 px, read the end of the live rim and the beginning of the red sector on opposite sides of the gap.

| Still | Display | Estimated rpm | Estimated red start | Strip fill |
|---|---|---:|---:|---:|
| 08 | Radar | 4,858 | 6,711 | dark |
| 06 | TCS | 6,153 | 6,707 | 58.0% |
| 07 | Torque Distribution | 6,532 | 7,081 | 58.9% |
| 09 | Session Best | 7,053 | 7,536 | 63.8% |

The estimates differ from the 22 December readings by up to 56 rpm. Changing the centre by a pixel and the edge thresholds by 20% moved this fit by at most 15 rpm. Neither reading is telemetry. Fill agrees within one tick, about 1.25 percentage points. Keep Decision 86 separate from the image estimates.

- **Bow and ticks.** The fitted drop is 3.56% of the 394 px chord in 03 Bonnet and 3.50% of the 569 px chord in 09. Those frames and 06–08 show about 79 periods. The near-vertical columns drift less than 0.24 px across the outer fifths. Retain 80 upright lenses and the 26 px bow over 760 on the v4 board.
- **Pod and digit.** In 03, rows 1014–1019, white bonnet and adjacent smoked pod average 229.7 and 168.3 in grey. Pure white gives just 1.25:1 and 2.37:1 against them. Check the whole trapezoid in 02, 03 and 05. In 07 the black suggestion digit on red gives 5.05:1. Test our gear at 7:1 and other live labels at 4.5:1 over the white bonnet and over black.
- **Tyres and boost.** The four white pills in 03 measure 19–20 × 43–44 px at the rim minima and roughly 14 × 39 px at half contrast. This brackets the intended 36 × 83 at 4K. The inset in 06–09 puts 0 left, 1 at the top, 2 right and −1 at the bottom with fine vacuum marks.

### F7 steering and tyre load

On 28 December the existing straight rail moved correctly in the cloud CPU probe. Over six 4K states at left lock, centre and right lock, steering changed only the 736 × 44 crop at (1552, 1644). The dot centred near x 1580, 1920 and 2260 at y 1666. The shared review packets still have zero steer.

For a moving check, use the 04 drift packet and change only steer. Settle for 30 steps at −127. At 60 Hz keep frame 0 there, hold +127 for frames 1–18, then use the nearest integer to `127 × cos(π × (frame − 18) / 36)` through frame 90. Step the same driver once per frame. Start x at 1580 and approach `1920 + 340 × steer / 127` with the 30 ms time constant. Weight pixel centres in the crop by blue minus red where that difference exceeds 16 and green minus red exceeds 12 on the 8-bit premultiplied layer.

Across all 91 frames the maximum horizontal error against that model was 0.014 px rounded up. The first step across the rail reached 95% of the 680 px travel in six frames (100 ms). The shared drift fixture, real packet timing and the v4 bow still need separate checks.

Mean luminance at the centre of each current 22 × 58 tyre lens after the 960 × 540 glance filter:

| Ground and state | Front left | Front right | Rear left | Rear right |
|---|---:|---:|---:|---:|
| Black, 02 cruise | 0.186 | 0.152 | 0.198 | 0.163 |
| Black, 04 braking | 0.158 | 0.281 | 0.077 | 0.205 |
| White, 02 cruise | 0.272 | 0.252 | 0.283 | 0.262 |
| White, 04 braking | 0.244 | 0.381 | 0.163 | 0.304 |

Use the ten glance pixel centres within each 8 × 20 native rectangle, including the top and left edges only. Centres are at x 1072 and 1178, y 1722 and 1834. The front right brightens and rear left dims most. Front left changes by only 0.028 on either ground. The two states also differ in plate lighting. Judge load transfer again under matched light with the proposed 36 × 83 pills. These measurements cannot establish driver recognition.

### F9 contrast over black and white

On 28 December 2026 we checked hood states 01–04 of the F25 candidate (E) with the 95-lens strip and outlined figures. The table gives glance contrast ratios at 960 × 540 rounded to two decimals. Gear needs 7:1 and the other readings need 4.5:1.

| Reading | Black | White |
|---|---:|---:|
| Gear | 9.30–15.16 | 2.67–3.31 |
| Speed | 8.44–10.98 | 1.68–2.37 |
| mph | 2.39–2.40 | 4.42–4.45 |
| BOOST | 1.81–1.82 | 3.44 |
| BRK | 2.08 | 4.22 |
| THR | 2.11–2.12 | 3.68 |
| Trip digits | 2.23–2.26 | 1.69–1.70 |
| mi | 1.58–1.59 | 1.69–1.73 |
| Suggested 6 in 03 | 1.80 | 1.59 |

Use `preview-export --cluster Gt7HoodPro --stills --layers`. Run `visual-review glance hood_02_mid_cruise_premul.png --zone gear:1963,1760,122,104:7 --zone speed:1700,1760,166,74:4.5 --over '#FFFFFF'` and repeat over `'#000000'`. For each state, fit the box to visible strokes at 4K and add 8 px per side for gear and speed, 4 for the others. The [glance tool](../../../../../tools/visual-review/src/glance.rs) composites in encoded space, averages 4 × 4 blocks in linear light, blurs at σ 1.5 and compares the 95th and 5th luminance percentiles. Its display rounds down to tenths.

At 4K on white, median luminance of the gear stroke against its dark outline 2–3 px away gives 16.59–17.29:1. At glance size, gear and speed fail on white even with margins of 4 or 12 px. Widening BRK to 6 px admits more white ground and lifts it to 4.92:1. Keep the 4 px label margin for the next comparison. Test the v4 smoked pod and side labels separately.

### Normal View timing

Timed full pull with a held limiter, 27 December 2026, **none found with verifiable frame times**. The bounded search checked public descriptions and official stills. The bumper-camera chapters for [Monza](https://www.youtube.com/watch?v=ZzDzhVTZcOc&t=498s) (08:18–10:08), [Daytona](https://www.youtube.com/watch?v=mssPmGVoNc8&t=444s) (07:24–09:15) and [Catalunya](https://www.youtube.com/watch?v=52jFtnYU_G8&t=531s) are leads from Mistah_MCA’s chapter lists. The recording frames could not be checked. Chapter boundaries say nothing about the limiter interval.

The [Normal View](https://www.gran-turismo.com/images/c/i1iYlkuZCwBxdz.jpg) has the numbered tachometer. In the official [Course Map](https://www.gran-turismo.com/images/c/i1IOPyUMsWrxNdH.jpg) still at 136 km/h the lilac strip retains a dark end. [Weather Radar](https://www.gran-turismo.com/images/c/i1TvIh5E3rdNSdB.jpg) at 138 km/h shows cyan across the width. [Fuel Map](https://www.gran-turismo.com/images/c/i18p98urOj1X4b.jpg) at 206 km/h shows a dark strip with a red tachometer band. These are separate scenes. The screenshots support the visible states only. Preserve the shared project limiter timing and the 0.86 board decision.

### V4 geometry and trigger checks

[The test study](motion_tests.rs) injects 0.86 into a test palette and gives the real `RevBar` 80 lenses. With a 0.97 shift fraction, synthetic cuts of 4,500, 9,500, 20,000 and 12,000 rpm yield starts at 3,753.9, 7,924.9, 16,684 and 10,010.4 rpm respectively. Halfway lights 38 of 76. The final four stay dark until the limiter. A suppressed shift cue leaves only the limiter. Keep the live start unchanged until the three dashboards adopt one shared constant.

For the proposed 760 px chord, model a circular bow of 26 px sag with `R = (380² + 26²) / 52` and downward offset `x² / (R + √(R² − x²))` from the crest. Pitch 9.5 leaves a 3.5 px wall beside each upright 6 × 26 lens. The final four span 34.5 × 29.72 px. Including both sides of the current glow (`2 × 3.13 × 1.1`) gives 41.386 × 36.61 px. This bounds the candidate geometry only. Board v4, matched plate and rail geometry, and a rendered 42 px flash check remain open.

## How the signed dash maps the features

| # | Real Bonnet View meter | This dash | Data |
|---|---|---|---|
| 1 | Tyre diagram, heat and wear | Forged-carbon car chip with four tyre lenses lit by **tyre load** (white only) | load from verified acceleration (weight transfer) |
| 2 | Fuel semicircle and odometer box | Boost on the fuel arc and trip in the box. The [MFD TCS still](https://www.gran-turismo.com/images/c/i1p3rCOIZ7S1hG.jpg) gives the right-hand dial's ×100 kPa scale. Stills 06–09 put −1, 0, 1, 2 at 6, 9, 12, 3 o'clock, with a fine comb below zero and plain pressure ring. Use this dial on v4. | boost in psi converted to bar, trip integrated from speed |
| 3 | Assist telltales, 2x2 | Two lamps where verified data exists: **slide** (left, amber: body slip over 8° at 8 m/s and more) and **rev limiter** (right, red: 98.5% of the limiter), grey when off | velocity (slip); rpm |
| 4 | Brake and throttle bars, red for ABS or TC | Same bars in black-glass slots, white fill only | verified brake and throttle |
| 5 | Bowed strip, dark below the alert | 95 straight smoked lenses, 91 for the run and four for the limiter. No thousand marks or tinted zone. | rpm, shift point |
| 6 | Steering dot (red) | Same dot, in the palette's primary colour | verified steer |
| 7 | Speed, divider, gear | Same block: the tabular speed (with display hysteresis) right-aligned to the divider on the centre line, the gear right of it | verified speed and gear |
| 8 | Suggested downshift | At shift the red tile names the next gear for forward gears 1–9 when cues are enabled. It folds away on the upshift. | rpm, gear, shift point, cue suppression |
| 9 | Multi-function display | Not in the band (outside the hood envelope; paging is `Gt7ModularTripod`'s) | none |
| 10, 11 | Dark until the alert, then red from the left | The run starts at the greater of the palette warning point (normally 0.93 × shift) and 1.02 × idle. It reaches full at shift. At the limiter the run holds pale pink and the last four lenses strobe at 10 Hz, breathe at 2 Hz or stay lit. | rpm, shift point, idle, kit latch and hold |
| 12 | White, grey, red | The live build uses a white core in the red run before the limiter. The v4 target keeps the run flat and reserves white for the last four at the limiter. | palette roles |
| 13 | Squared digits | Wide stroke figures for speed, gear and tile. Inter 600 for trip and labels. A user display font can replace the numerals. | fonts |
| 14 | Smoked pod | Keylines still protect bright figures. The pod replacement needs board approval and a check over white. | none |

## Deliberate changes and why

- **Parts GT7's band does not have (added in the build, 2026-11-28):** a chevron over the suggested gear's digit (it says "shift up", since the box here is an upshift prompt); a steering rail with end stops under the dot (GT7 shows the dot alone, with a small grey centre mark, `gt7_modular_tripod/RESEARCH.md` point 12: here the rail's notch is that mark); `BRK` and `THR` labels under the pedal slots (GT7's brackets carry three ticks and no label, the sibling note's point 16: the labels replace the ticks).
- **The suggested-gear box hides when there is no suggestion.** GT7 keeps it as a dark empty slot (`gt7_modular_tripod/RESEARCH.md` point 11, picture 3). Here it shows only at the shift point and is otherwise gone, so the band has no dark box in cruise; a dark slot would be the GT7-true alternative.
- **The strip lights in the fixed `warning` red, not the brand's shift colour** (2026-11-28). GT7's strip is red whatever the car; the first build lit the alert in the palette's `shift` colour, which is violet in the Modern Digital default and a brand colour in factory palettes, so the cold reviewer saw the bar "turned violet". A user's shift colour still drives every other dash.
- **Suggested gear is an upshift prompt.** GT7's comes from its driving-line assist, which FH6 does not send. The box keeps its look and meaning ("this is the gear to select") and is derived honestly: at the car's shift point it names the next gear. No transmission tag under it, because the telemetry does not say manual or automatic. It names nothing in neutral, reverse, 10th or a known top gear, and stays away after a gear change until the revs drop below the shift point.
- **The steering dot is not red.** It shows all the time, and the tokens keep red for the redline, braking and alarms (`colorRoles.budget`), so it takes the palette's primary colour.
- **Telltales: slide and limiter only.** GT7's grid shows assists, which FH6 does not send. The golden packets carry the clutch and handbrake only at zero, so they are not verified (AGENTS.md directive 1) and get no lamp. Body slip comes from verified velocity and the limiter from rpm, so those two are the lamps, one on each side of the band.
- **No red in the pedal bars, no tyre heat or wear, no fuel, no braking suggestion, no blind-spot lights.** None of that is in the verified telemetry (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`, telemetry honesty). Each slot is either dropped or shows the nearest verified quantity, and the table above names it.
- **No tyre compound initials.** There is no compound data.
- **The band is narrower.** GT7's band is about 1916 px wide at 4K without the multi-function display; the hood envelope is 1760 px, so the side groups sit closer to the centre, the telltales are single lamps, and the trip box shows up to three digits and tenths with its unit and no leading zeros, where GT7's odometer shows six digits and a tenth.
- **The car's logo or custom name** sits at the right end of the band, where GT7 shows the multi-function display's title (project rule: each dash uses the brand logos).
- **View assignment.** `catalog.rs` lists Bonnet Line as hood only. A scaled fit does not qualify a second view.
- **2027 production finish.** GT7 draws flat graphics. Here the static parts are one Blender plate lit by the cluster's virtual light (three azimuths cross-faded with lateral G): the black-glass light bar on a polished black-chrome plinth with 95 smoked LED lenses, the forged-carbon car chip (a ComfyUI texture rendered into it) with its canopy and tyre lenses, the boost gauge's polished gunmetal scale, the black-glass pedal slots, the telltale rings, the black-glass trip window, and the red enamel suggested-gear tile as its own sprite.

## Benchmarks

The 27 December review covered all 28 stored crops in [DESIGN_BAR §1](../../../../../docs/DESIGN_BAR.md) at signed base `7b2a3ed1`. Each row names the cruise file. The same prefixes were checked with `01_idle`, `03_redline_strobe` and `04_drift_braking`, including the `LiquidGlass_hood` and `RetroCyber_hood` sets. The 768 × 329 and 928 × 248 crops show the signed controls on black. V4 needs new full-size frames on both grounds.

| Image under `tests/golden/images/` | Observation and use |
|---|---|
| `LiquidGlass_02_mid_cruise.png` | The cyan rod has a continuous edge in both views, with room between the lamps and the glass. Keep the bow edge distinct from the apertures at idle. |
| `PorscheAnalog_02_mid_cruise.png` | The orange needle clears the isolated white gear even with the rim lit. Keep the gear separate from the tile during hand-over. |
| `BoschDdu_02_mid_cruise.png` | The gear in the beam dominates the small side figures even when the braking columns light up. Check the hood's dim BRK and THR separately at glance size. |
| `Gt7HoodPro_hood_02_mid_cruise.png` | The straight bar is dark above 118 and 4. At redline the pink glow reaches the speed's keyline and the tile's white chevron crowds 6. Check both gaps on v4. |
| `RetroCyber_02_mid_cruise.png` | Cyan cells remain distinct above the white gear even where they are tallest at redline. Check the gaps between GT7's brightest lenses in both colour and greyscale. |

## Siblings

In [the catalogue](../../catalog.rs), `Gt7HoodPro` sets the Modern Digital pattern for a low hood band. `Gt7CockpitPro` stacks the same language around a taller arch, with two limiter lenses to the hood's four. `Gt7ModularTripod` belongs to Race Dash and keeps the Normal View's two round dials and centre pod. Coordinate the shared start and wide lettering across these three while preserving their separate silhouettes.

The other Modern Digital rows are AmgMbuxClassic, AmgMbuxSuperscreen, AmgMbuxSupersport, AmgMbuxTrackPace, GtrNismoMfd, ZNismoSport, MclarenSlimDisplay, RevueltoCorsa, ApertureNine, GlyphDotMatrix, AeroSmokeTunnel and DriftGlass. For the sibling check, look for the complete Bonnet View combination of upright alert lenses, steering rail, paired vertical pedal slots, tyre diagram, speed divider and adjacent gear prompt. The family alone gives no reason to add a frame, arc tach or continuous rev fill.

## Prebuild

There is no separate prebuild for this dash. The [asset ledger](../../../../../assets/clusters/gt7_hood_pro/ASSETS.md) records three full hardware plates (`plate_0.png` through `plate_2.png`, 1760 × 240) and three tile sprites (`suggest_0.png` through `suggest_2.png`, 110 × 102), keyed at −135°, −160° and −110°. The existing 95-lens band shares one plate with the car and instruments. Its forged carbon is baked from the recorded SDXL master, seed 73101. The proposed photographic material still needs provenance and review. Reuse the hero parts and shared GT7 lettering. Moving the lenses requires matched geometry and a fresh plate. The coordinator still needs to record the no-prebuild decision in `program/phases/07-cluster-factory/PREBUILD.md`.

## Reference pictures

The manual loads its pictures by script. Use these original links for the reference check.

| What | Picture | Page |
|---|---|---|
| Bonnet View band (this dash's target) | https://www.gran-turismo.com/images/c/i1vStJCga1tqJuB.jpg | [Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03) |
| Race screen, items numbered | https://www.gran-turismo.com/images/c/i16HBxihYqSTHO.jpeg | [The Race Screen](https://www.gran-turismo.com/gb/gt7/manual/race/02) |
| Normal View, strip dark below the alert | https://www.gran-turismo.com/images/c/i1iYlkuZCwBxdz.jpg | [Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03) |
| MFD TCS page, strip lit red 57% | https://www.gran-turismo.com/images/c/i1p3rCOIZ7S1hG.jpg | [The Multi-Function Display](https://www.gran-turismo.com/gb/gt7/manual/race/04) |

## Gaps (not verified)

- The dark-until-alert strip itself is read from the manual's still pictures (the sibling note labels it "our reading, step 1 confirms with a video"); a GT7 race or pull video would confirm it.

- JPEG colours and counts are estimates. Compare v4 with the original marks, black digit and boost scale at the same size before signing off the board.
- The blink rate at the limiter is not documented; the dash uses the project's limiter strobe (`data/design_tokens.json`, `motion.limiterStrobe`).
- FH6 provides neither GT7 alert endpoint. The 0.93 token is the shipped warning stage. The 0.86 board choice uses the shift point, which may differ from the red line.
- GT7's typeface is proprietary and unnamed.
- A known top gear or a profile override sets `no_shift_cue` in `fh6-kit/src/cluster.rs`. An unknown top gear below 10 can still prompt. A real limiter remains visible in either case.
- `LOAD_PER_G = 0.35` is a display estimate. `tyre_load` starts at 0.5, adds 0.35 times the signed lateral and longitudinal components of felt force, then clamps to 0–1. It estimates transfer visually without measured per-wheel loads or a car-specific mass model.
- The old local `LIM_ON` has given way to the kit's `LIMITER_IN_PCT` (0.985), `LIMITER_OUT_PCT` (0.975) and `MIN_LIMITER_RPM` (1,000). These project thresholds govern the limiter latch independently of the shift point and the strip's start.
- The slide lamp's thresholds (8° on, 5° off, above 8 m/s) are set from the review states, not from a real car's stability-control lamp.
