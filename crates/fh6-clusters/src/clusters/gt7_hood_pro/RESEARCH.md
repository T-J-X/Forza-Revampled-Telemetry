# Gt7HoodPro research: Gran Turismo 7's Bonnet View meter

Step 1 of `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`. Researched on 2026-11-28 from Polyphony Digital's own online manual (the race screen and the racing views, read in a browser because the pages are drawn by script) and from the community's decode of GT7's telemetry packet, which names the meter's data. Every point below names its source. The reference screenshots are copyrighted: they stay out of git (`mockups/references/` is ignored) and the links below point at the originals.

## What this dash recreates

**The compact meter that Gran Turismo 7 shows in its Bonnet View**, the view our hood camera matches. GT7 has four racing views: Cockpit, Normal (bumper), Bonnet and Chase ([GT7 manual, "Racing Views"](https://www.gran-turismo.com/gb/gt7/manual/race/03)). The meter changes with the view:

- In the **Normal and Chase views** GT7 draws its full meter: a round speedometer on the left, a round tachometer on the right, a trapezoid centre pod and the multi-function display under it ([GT7 manual, "The Race Screen"](https://www.gran-turismo.com/gb/gt7/manual/race/02), items 13 to 23). TJX assigned that meter to `Gt7ModularTripod` (CATALOG row 14, TJX override of 2026-11-23), so this dash does not copy it.
- In the **Bonnet View** the same information shrinks into **one low band across the bottom of the screen**, floating over the bonnet with no backing panel ([Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03), the Bonnet View picture). That band is this dash.

The manual's own wording for the parts (race screen, items 13 to 23) names what each piece does; the Bonnet View picture shows how they are arranged when the meter is compact.

## What makes it recognisable

Measured in the Bonnet View picture of the manual (1920x1080) at 2.56x in the browser, then doubled to 4K and written relative to the screen's centre line, which is our hood anchor's x (1920). y grows downwards.

### Layout (left to right)
1. **Tyre diagram**, far left: a small grey car outline with four white tyre pills at its corners and the tyre compound's initials above and below. About 210x214 px at 4K, centred about 1130 px left of the centre line. The tyre frames redden with heat and the pills turn from white to red with wear (race screen item 20).
2. **Small round gauge with a box under it**: a thin semicircle scale (about 164 px across) with a fuel pump icon in it, and under it a translucent grey rounded box holding the odometer, "000007.7" in light digits (about 190x38 px). The fuel meter shows only in races with fuel use (item 15).
3. **Driver-assist telltales**: circled icons in a 2x2 grid (about 60 px circles). White means on, grey off, red engaged (items 22 and 23). The same grid sits on the right of the band.
4. **Brake bar**, left of the rev bar, and **throttle bar**, right of the gear: slim vertical bars inside a thin outline bracket that fill white with the pedal. Red shows how much ABS or traction control takes away (items 16 and 19).
5. **Rev bar**, centred on the screen: a straight horizontal bar of dense vertical ticks, about 800x30 px at 4K (roughly 100 ticks). Unlit ticks are dark grey on a darker strip. **Corrected 2026-11-28 (point 10):** the bar is not a tach. It stays dark until the rev alert and then lights red from the left end across the alert range.
6. **Steering dot**: a small red dot just above the rev bar's centre that slides left and right with the steering (item 13).
7. **Speed | gear block** under the rev bar: the speed in light, squared digits (cap about 54 px at 4K), right-aligned to a thin vertical divider on the centre line, with the unit ("mph" or "km/h") small under it; the gear in a bold squared digit (cap about 80 px) right of the divider (item 14).
8. **Suggested gear**: a red rounded box (about 86x70 px) right of the gear with a gear number in it, and the transmission tag ("AT" or "MT") under it. The packet decode calls this the assist's suggested gear to downshift to, with 15 meaning no suggestion, when the box is hidden ([PDTools `SimulatorPacket.cs`](https://github.com/Nenkai/PDTools/blob/master/PDTools.SimulatorInterface/SimulatorPacket.cs), `SuggestedGear`). In the race screen picture it reads 2 while the car is in 4th and the braking suggestion is shown.
9. **Multi-function display**, far right of the screen, outside the band: a paged panel with a title, an arrow and page dots (item 17).

### The rev bar and the shift indicator
10. The manual says the shift indicator **lights up as the revs get close to the red zone** (item 13). In the Bonnet View picture, near the top of second gear, **the whole lit run is red-pink**, not just its end. The first build read this as a white run from idle that changes colour all at once at the alert point. **Corrected 2026-11-28** from the Normal View pictures researched for `Gt7ModularTripod` ([its RESEARCH.md](../gt7_modular_tripod/RESEARCH.md), point 20, pictures 1 to 6 of the manual's race pages): the same strip is **dark until the alert range**, then lights red-pink from its left end. Pictures 1 and 2 (tach fill white, below the alert) show an unlit strip; pictures 3, 4 and 6 (tach fill red) show it lit red over 57%, about 45% and about 35%. The Bonnet View picture is one taken inside the alert, so it fits the same reading. **Our reading:** the lit length is the share of the way from `MinAlertRPM` to `MaxAlertRPM` (point 11).
11. The packet carries a **minimum and maximum rpm for the rev alert** and a flag for **"rev limiter blink alert active"** (the decode's words: "Minimum RPM to which the rev limiter shows an alert", "Maximum RPM to the rev limiter alert", "Rev Limiting is active"). **Our reading:** the indicator lights between the two and blinks at the limiter ([`SimulatorPacket.cs`](https://github.com/Nenkai/PDTools/blob/master/PDTools.SimulatorInterface/SimulatorPacket.cs): `MinAlertRPM`, `MaxAlertRPM`, `SimulatorFlags.RevLimiterBlinkAlertActive`).

### Colour, light and type
12. **Monochrome white and grey with red accents**, sampled from the picture (a JPEG over the scene, so approximate): lit ticks red-pink about `#C84F70` (the Normal View pictures give about `#E0405A`), unlit ticks about `#333132`, the suggested-gear box pure red about `#E8090E`, digits warm white about `#F9F6F1`.
13. **Squared digits with rounded corners**: thin for the speed, bold for the gear. GT7's face is its own; the pack's Orbitron (OFL) is the nearest squared face.
14. **No panel behind the band.** The white digits sit straight on the scene with a faint dark edge; the rev bar has its own dark strip.

### Behaviour
15. The braking suggestion turns the meter red with blinking text before corners (item 11).
16. Blind-spot semicircles light either side of the speed and gear when cars are alongside (item 14).
17. The handbrake telltale lights while the handbrake is on (item 15; the packet has a handbrake flag).

## How the dash matches each feature

| # | Real Bonnet View meter | This dash | Data |
|---|---|---|---|
| 1 | Tyre diagram, heat and wear | Forged-carbon car chip with four tyre lenses lit by **tyre load** (white only) | load from verified acceleration (weight transfer) |
| 2 | Fuel semicircle and odometer box | **Boost** semicircle (x100 kPa, -1 to 2, like GT7's boost gauge) labelled `BOOST`, and a **trip** box (up to 999.9 with the unit, no leading zeros, e.g. `0.0 mi`) | verified boost; trip integrated from verified speed |
| 3 | Assist telltales, 2x2 | Two lamps where verified data exists: **slide** (left, amber: body slip over 8° at 8 m/s and more) and **rev limiter** (right, red: 98.5% of the limiter), grey when off | velocity (slip); rpm |
| 4 | Brake and throttle bars, red for ABS or TC | Same bars in black-glass slots, white fill only | verified brake and throttle |
| 5 | Rev bar of dense ticks, dark below the alert | Same bar: 95 LEDs behind smoked lenses in a black-glass light bar, dark (the plate's unlit lenses only) below the alert. No thousand-rpm marks and no tinted alert zone: GT7's strip has neither | rpm, shift point |
| 6 | Steering dot (red) | Same dot, in the palette's primary colour | verified steer |
| 7 | Speed, divider, gear | Same block: the tabular speed (with display hysteresis) right-aligned to the divider on the centre line, the gear right of it | verified speed and gear |
| 8 | Suggested gear box (downshift) | Same red box, showing **gear + 1 at the shift point** (gears 1 to 9), hidden otherwise; it pops up, and folds away into the gear when the driver takes it | rpm, gear, shift point |
| 9 | Multi-function display | Not in the band (outside the hood envelope; paging is `Gt7ModularTripod`'s) | none |
| 10, 11 | Dark until the alert, then red from the left; blink at the limiter | From the warning stage (93% of the shift point, GT7's `MinAlertRPM` analogue) the run lights red from the left, its length f = clamp((rpm − 0.93 × shift) / (0.07 × shift), 0, 1) of the bar, so it is full at the shift point (GT7's `MaxAlertRPM` analogue); there it holds, its last four lenses dark. On the limiter the bar turns the pale pink of point 12 and holds, and those four lenses strobe white-hot at 10 Hz, starting lit (since 2026-12-22; GT7 may blink its whole bar, and the 42 px box of the rev-limiter law is a deliberate departure). The alert never starts below 2% above idle. The box never strobes (the tokens keep the strobe on the shift strip) | rpm, shift point, idle |
| 12 | White, grey, red | `ink` for digits, the fixed `warning` red for the lit LEDs (body at 78%, head at full, a white hot core that reads red-pink, as GT7's) and for the box, the plate's smoked lenses for unlit LEDs, static parts held at the tokens' cap | palette roles |
| 13 | Squared digits | Michroma (speed and trip: wide squared digits with a plain zero), Orbitron 600 (gear and the box's digit), Titillium Web 600 (units and labels); a user display font replaces the numerals | fonts |
| 14 | No panel | No panel and no box behind anything: a black keyline round every glyph, the divider and the logo keeps them readable over bright road and sky, as GT7's digits carry a dark edge | none |

## Deliberate changes and why

- **Parts GT7's band does not have (added in the build, 2026-11-28):** a chevron over the suggested gear's digit (it says "shift up", since the box here is an upshift prompt); a steering rail with end stops under the dot (GT7 shows the dot alone, with a small grey centre mark, `gt7_modular_tripod/RESEARCH.md` point 12: here the rail's notch is that mark); `BRK` and `THR` labels under the pedal slots (GT7's brackets carry three ticks and no label, the sibling note's point 16: the labels replace the ticks).
- **The suggested-gear box hides when there is no suggestion.** GT7 keeps it as a dark empty slot (`gt7_modular_tripod/RESEARCH.md` point 11, picture 3). Here it shows only at the shift point and is otherwise gone, so the band has no dark box in cruise; a dark slot would be the GT7-true alternative.
- **The strip lights in the fixed `warning` red, not the brand's shift colour** (2026-11-28). GT7's strip is red whatever the car; the first build lit the alert in the palette's `shift` colour, which is violet in the Modern Digital default and a brand colour in factory palettes, so the cold reviewer saw the bar "turned violet". A user's shift colour still drives every other dash.
- **Suggested gear is an upshift prompt.** GT7's comes from its driving-line assist, which FH6 does not send. The box keeps its look and meaning ("this is the gear to select") and is derived honestly: at the car's shift point it names the next gear. No transmission tag under it, because the telemetry does not say manual or automatic. It names nothing in neutral, reverse or 10th, and stays away after a gear change until the revs drop below the shift point.
- **The steering dot is not red.** It shows all the time, and the tokens keep red for the redline, braking and alarms (`colorRoles.budget`), so it takes the palette's primary colour.
- **Telltales: slide and limiter only.** GT7's grid shows assists, which FH6 does not send. The golden packets carry the clutch and handbrake only at zero, so they are not verified (AGENTS.md directive 1) and get no lamp. Body slip comes from verified velocity and the limiter from rpm, so those two are the lamps, one on each side of the band.
- **No red in the pedal bars, no tyre heat or wear, no fuel, no braking suggestion, no blind-spot lights.** None of that is in the verified telemetry (`program/phases/07-cluster-factory/CLUSTER_PROMPT.md`, telemetry honesty). Each slot is either dropped or shows the nearest verified quantity, and the table above names it.
- **No tyre compound initials.** There is no compound data.
- **The band is narrower.** GT7's band is about 1916 px wide at 4K without the multi-function display; the hood envelope is 1760 px, so the side groups sit closer to the centre, the telltales are single lamps, and the trip box shows up to three digits and tenths with its unit and no leading zeros, where GT7's odometer shows six digits and a tenth.
- **The car's logo or custom name** sits at the right end of the band, where GT7 shows the multi-function display's title (project rule: each dash uses the brand logos).
- **The cockpit and chase views** draw the same band scaled into the cockpit envelope; the dash is made for the hood view.
- **2027 production finish.** GT7 draws flat graphics. Here the static parts are one Blender plate lit by the cluster's virtual light (three azimuths cross-faded with lateral G): the black-glass light bar on a polished black-chrome plinth with 95 smoked LED lenses, the forged-carbon car chip (a ComfyUI texture rendered into it) with its canopy and tyre lenses, the boost gauge's polished gunmetal scale, the black-glass pedal slots, the telltale rings, the black-glass trip window, and the red enamel suggested-gear tile as its own sprite. The layout, colours, type and behaviour stay GT7's.

## Reference pictures

The manual pages draw their pictures by script, so here are the pictures' own addresses (copyrighted, kept out of git; the Drive folder `gt7_hood_pro\references\` holds `SOURCES.md`, and the PC fetches them, since the container's proxy refuses gran-turismo.com):

| What | Picture | Page |
|---|---|---|
| Bonnet View band (this dash's target) | https://www.gran-turismo.com/images/c/i1vStJCga1tqJuB.jpg | [Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03) |
| Race screen, items numbered | https://www.gran-turismo.com/images/c/i16HBxihYqSTHO.jpeg | [The Race Screen](https://www.gran-turismo.com/gb/gt7/manual/race/02) |
| Normal View, strip dark below the alert | https://www.gran-turismo.com/images/c/i1iYlkuZCwBxdz.jpg | [Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03) |
| MFD TCS page, strip lit red 57% | https://www.gran-turismo.com/images/c/i1p3rCOIZ7S1hG.jpg | [The Multi-Function Display](https://www.gran-turismo.com/gb/gt7/manual/race/04) |

## Gaps (not verified)

- The dark-until-alert strip itself is read from the manual's still pictures (the sibling note labels it "our reading, step 1 confirms with a video"); a GT7 race or pull video would confirm it.

- Colours and tick count come from one soft 1080p JPEG; the hues are estimates.
- The blink rate at the limiter is not documented; the dash uses the project's limiter strobe (`data/design_tokens.json`, `motion.limiterStrobe`).
- The alert range's ends: GT7 sends `MinAlertRPM` and `MaxAlertRPM` per car, and FH6 sends neither, so the dash takes 93% of the shift point to the shift point (the tokens' warning stage). The real range may be wider; a race-start or pull video would settle it.
- GT7's typeface is proprietary and unnamed.
- FH6 does not send the number of gears, so in a car's top gear below 10th the box still names the next gear at the shift point.
- The slide lamp's thresholds (8° on, 5° off, above 8 m/s) are set from the review states, not from a real car's stability-control lamp.
