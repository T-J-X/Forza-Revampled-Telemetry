# RetroCyber research: the Toyota Supra A70 "Panoramic Digital Meter"

Step 1 of `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`. Researched on 2026-11-27 and 2026-11-28 from Toyota's own catalogue and press release, owner teardowns and forum threads, and photos of working clusters (marked as such). Corrected on 2026-12-22 for the rework of issue #102: two more photos of lit meters were found, and all four were enlarged and measured. That showed several points of the first version to be wrong (they are listed under "What the first version had wrong"). Every point names its source. Where no source says something, the gap is listed at the end rather than guessed.

## What this dash recreates

**The Toyota Supra of the A70 generation (1986 to 1993): its optional "Panoramic Digital Meter", a full-width vacuum-fluorescent (VFD) instrument panel.** The catalog row asks for a Sci-Fi VFD dash; the A70's meter is the best-documented production VFD cluster of the 1980s, its car is in Forza Horizon 6 (the 1992 Toyota Supra 2.0 GT, ordinal 460 in `data/fh6_car_ordinals.json`), and it is the period cluster the plan names for the retro dashes ("period clusters such as the Skyline for retro", plan doc).

- Toyota's 1986 launch release names it: "an easy-to-read Panoramic Digital Meter" ([Toyota global newsroom, 1986](https://global.toyota/detail/7776580)).
- The Japanese launch catalogue describes **large VFD tubes in five colours (yellow, blue, red, green and orange)**, a **horizontal tachometer** ("水平基調のタコメーター") and large speed numerals ([Gazoo, Supra A70 catalogue PDF](https://gazoo.com/pages/contents/article/old_cars/190228/SUPRA70_Web_GAZOO_catalog.pdf)). Read on 2026-11-28; on 2026-12-16 the page returned HTTP 403 to the review panel's scout, so this point rests on that first read (issue #102, F32).
- The option and its later swap into other A70s are documented by owners ([I Heart Japanese Cars, "Supra Mk III digital gauge swap"](https://iheartjapanesecars.blogspot.com/2016/04/toyota-supra-mk-iii-digital-gauge-swap.html); [Supramania, "The LHD digidash bible"](https://www.supramania.com/threads/the-lhd-digidash-bible.193179/); [Wikipedia, Toyota Supra](https://en.wikipedia.org/wiki/Toyota_Supra)).

The runner-up was the Toyota Soarer Z20 "Space Vision Meter", a VFD seen through a half mirror so it floats ([Motor-Fan](https://motor-fan.jp/article/287448/); [Motor-Fan](https://motor-fan.jp/article/1673698/)). It is less documented and its Z20 car is not in FH6, so it was not chosen.

## The photos

| Name here | What it shows | Source |
|---|---|---|
| **bench** | A working LHD (km/h) meter on a bench, lit, from the front, reading 215 km/h | [YouTube, "Supra MA70 LHD Digital Dash Swap over 180km/h", thumbnail at full size](https://www.youtube.com/watch?v=pdmxq5RCrNY); `bench_lhd.jpg` in the packet |
| **JDM** | A right-hand-drive automatic car's meter in its dash, in the dark, engine off | A Reddit photo, `i.redd.it/bj6o3veaq3gz.jpg`, seen through Bing's preview; `jdm_dash.jpg` in the packet |
| **car A** | An LHD meter in a car on the move, daylight, 68 km/h and 3,100 rpm | [YouTube, "Driving with the LHD digital supra dash"](https://www.youtube.com/watch?v=PLTx3eNLb5g), thumbnail; viewed only |
| **car B** | An LHD meter in a car, daylight, close to the front, 18 km/h and 1,100 rpm | [YouTube, "Toyota Supra MK3 Digidash lhd"](https://www.youtube.com/watch?v=Y5iVTB8vkxM), thumbnail; viewed only |

The packet is `D:\FH6\dashes\retro_cyber\research\references\`, with `SOURCES.md` naming where each photo came from, its use here and its licence status. They are for reference only: none is shipped, traced or redrawn. A colour read off a photo carries that camera's exposure, so brightness is compared only within one photo.

A fifth photo shows a real tube up close: ["Vacuum Fluorescent Digit", Wikimedia Commons, CC BY-SA 4.0](https://commons.wikimedia.org/wiki/File:Vacuum_Fluorescent_Digit.jpg), viewed only. Its lit cells are one even colour to a crisp edge, under thin dark hexagonal grid wires about 5 % as wide as a cell of the grid.

## What makes it recognisable

### Layout
1. **One long, very low panel, about 6 to 1**, filling the binnacle from side to side behind one dark smoked lens. Its upper edge steps up over the middle. Behind the lens, separate VFD windows on black; the lens's lower part carries the white printed labels over one thin white rule. Between the temperature and the oil gauge the rule steps up by 1.5 label heights, in a short slanted line (bench).
2. **Left to right on the LHD meter:** **fuel** (F and E, a pump icon); the **centre** with the tach across the top and the speed below; a narrow **temperature** gauge (H and C); **oil pressure** and **turbo boost** as two slanted gauges (bench). The JDM meter has turbo at the left end next to its TEMS display (JDM; Supramania, "The LHD digidash bible").
3. **The manual car has no gear indicator** (bench, cars A and B show none; no source states it). **The automatic's sits right of the speed**: a row of small selector letters, L 2 D N R P, dim until chosen, the chosen one lit blue-green, under an amber transmission mark (JDM; the letters are at the limit of the photo).

### The tachometer
4. **Horizontal, bowed, a scale arc over a band of bars over a baseline.** Each bar stands on the rpm it shows, **ten per 1,000 rpm** (counted on car B: eleven lit at 1,100 rpm), its width about 0.7 of the pitch; the bar on 0 is lit at rest (bench). Ticks hang from the arc every 500 rpm down to the bars' tops, those at whole thousands thick. Of the height from the arc to the baseline, a tick takes 37 %, a black gap 6 %, the bars 44 % and the gap to the baseline 13 % (car B). The baseline has small ticks of its own, upward, every 500 rpm (bench, car B). The whole band grows to the right: its height from arc to baseline 1.18 times (bench) to 1.3 times (car B, at an angle) from one end to the other.
5. **Numerals 0 to 8 above the arc, following it**, upright; "TACH x1000r/min" printed over the arc's left end (bench).
6. **The red zone is the arc itself in red**: from 6,500 rpm, with red ticks, thick at 7 and 8, to 8,000, where it ends in a tick. Its numerals 7 and 8 are white like the others, and the baseline under it stays lime (bench, car B).

### Speed and readouts
7. **The speed is the largest figure**: three seven-segment digits with "km/h" to the right in the same colour and "SPEED" printed under it (bench; catalogue "large speed numerals"). The JDM meter reads to 399 km/h (I Heart Japanese Cars, the gauge swap post). A digit is **0.70 of its height wide**, the next one starts **0.95** of its height further, its strokes are **0.11** thick, and it leans **8.5°** (fitted; bench: 0.71, 0.94, 0.13 with the camera's bloom, 9.9°; car B's 8: 0.69, stroke 0.10, 7.1°).
8. **A small trip readout left of the speed** ("0.9 km", labelled TWIN TRIP) in the same digits, and a small lime mode box at its left (bench, cars A and B).

### The side gauges
9. **All four gauges share one form:** two leaning lines with ticks between them, short ones on one line and long ones (about 30 % of the width) on the other, thick at the ends; the live cells stand between the ticks, about 54 % of the width. Fuel has ten cells (car B). **All four lean about 15°**, three to the right and temperature to the left. The bench photo is taken at an angle, but the print is upright on the real part, so the lean of the letters beside a gauge is the camera's and is taken off:

   | Gauge | Its two lines on the photo | The letters beside it | On the real part |
   |---|---|---|---|
   | Fuel | 5.8°, 7.2° | −6.3° (FUEL, F) | 12.7° |
   | Temperature | −9.0°, −7.6° | 7.0° (TEMP, C) | −15.0° |
   | Oil | 23.8°, 24.4° | 9.0° (OIL, 8, 0) | 16.1° |
   | Turbo | 25.3°, 25.7° | 9.5° (TURBO) | 17.3° |
10. **Temperature is the others' mirror image:** its long ticks are on its left line, its cells stand at its right one, and its H and C are at its left. Its live mark is a single bar that moves (bench, car B).
11. **Oil and turbo** have small scale figures at their right (8, 4 and 0 kg/cm² for oil; +3.5, 0 and −2 ×100 mmHg for boost), the units printed over them smaller than the figures, and their icons and names below (bench).

### Colour, light and glass
12. **Two tube colours and white print.** Everything live (bars, gauge cells, speed, trip) and the units are one **blue-green**. Every scale, tick and gauge frame is **lime**. The numerals and labels are white print. The red zone is red. The transmission mark, part of the TEMS graphic and the warning marks are amber (JDM).

| Part | bench | car A | car B |
|---|---|---|---|
| Lit cell, bar | `#C4FADB` (blown out) | `#2FAE81` (hue 159°) | `#52B58E` (hue 156°) |
| Speed | `#B3F3E7` (blown out) | `#41CA9B` (hue 159°) | `#47C696` (hue 157°) |
| Scale arc, frames | `#94D370` to `#A3E56B` (hue 92 to 99°) | | `#55693B` (hue 86°) |
| Red zone | `#CF6D67` | | `#863844` |
| Numerals, labels | `#DAEDD0`, `#DBE0E2` | | `#EBEEF4` |

   On the bench the frames' relative luminance is 0.54 to 0.65 against the speed's 0.80, so they are about 0.7 to 0.8 as bright as the speed. In the dark (JDM) the lime frames are the brightest thing on the panel, and the print is dim.
13. **The panel is glass-fronted VFD packages behind a lens of three layers** (I Heart Japanese Cars, the gauge swap post) **with a tinted "VFD filter acrylic"** (Supramania): off segments stay faintly visible as dark ghosts through the filter, and the lens shows the room's reflections across its whole width. It is one clear sheet: nothing behind it is bent, at its edge or elsewhere (bench).
14. **Printed labels in a bold grotesque close to Helvetica, with small pictograms** (fuel pump, thermometer, oil can, turbo). Width over cap height: SPEED 4.4, TWIN TRIP 7.3, the tach legend 12.2 (bench). The print is upright: on the bench photo its lean goes evenly from −7° at the left end over 0° under the tach to 9° at the right, which is the camera's perspective.

### Behaviour
15. **The panel lights segment by segment from black** when the ignition comes on; VFD segments switch, they do not fade like bulbs (owner videos of the swap; general VFD behaviour).

### What the first version had wrong
Until 2026-12-22 this note, the build on `main` and boards R1 to R2.1 took the lime scales for the live bars. So they had yellow-green bars of one height or rising to the right, four per 1,000 rpm, grey printed frames, red numerals, and labels under the rule in a lighter face. The photos of the two cars, where the band is lit, settled it. Board R2.2 corrected the colours and proportions and R2.3 the digits. R2.4 brought the scale figures to a readable size. R2.5 corrected the side gauges: until then the pedals leaned 7° and slip 8°, slip was drawn like the others and not mirrored, and the rule stepped up before it and by less than half as much. Lead · Design passed the first three on 2026-12-22; R2.5 waits for its answer.

## How the dash matches each feature

"Drawn" is the dash's own value, cockpit / hood, from the tables in `mod.rs` and its unit tests; the values measured on the finished render are in `HANDOVER.md`.

| # | Real meter | Drawn | Match |
|---|---|---|---|
| 1 | One long low panel, 6:1, stepped, behind a smoked lens; labels over a white rule that steps up once | One PMMA lens, 1396 × 508 / 1724 × 352 px (2.7:1 / 4.9:1), with the A70's step; the same rule, 1.5 label heights up after the slip gauge | yes; the proportion is change A |
| 2 | Fuel, centre (tach over speed), temperature, oil and turbo | Pedals, centre (tach over speed), slip, power and boost | layout yes; contents change B |
| 3 | No gear on the manual; the automatic's selector letters right of the speed, under an amber mark | One amber gear digit, right of the speed | change C |
| 4 | 10 bars per 1,000 rpm, 0.7 of the pitch, centred on their rpm, the first lit at rest | 10 per 1,000 rpm to 12,000 rpm (change I), 0.68 of the pitch, centred, the first lit at rest | yes |
| 4 | Arc to baseline: tick 37 %, gap 6 %, bars 44 %, gap 13 % | At the middle: 27, 4, 61, 8 % / 25, 5, 61, 9 % | the bars are taller: change J |
| 4 | The band grows 1.18 to 1.3 times to the right | 1.24 times | yes |
| 4 | Ticks every 500 rpm, thick at the thousands; the baseline's own ticks | The same | yes |
| 5 | White numerals 0 to 8 over the arc; the legend over its left end | The same, to the car's own limiter (change I) | yes |
| 6 | The arc's red part with red ticks and white numerals | The same, from the car's shift point, with a thick red mark on its limiter | yes; the live cue is change D |
| 7 | Digits 0.70 wide, 0.95 pitch, 0.11 stroke, 8.5° | 0.70, 0.95, 0.11, 8.5°, in the speed, the gear and the G readout; ghost 8s | yes |
| 7 | "km/h" in the speed's colour, "SPEED" under it | The user's unit, dim blue-green; "SPEED" | yes |
| 8 | The trip readout left of the speed | Lateral G in the same place, "G-LOAD" under it; no mode box | change B |
| 9 | Fuel: two lines leaning 12.7° right, short and long ticks, ten cells 54 % wide | Throttle and brake: the same form, 15.1°, ten cells 57 % wide, long ticks 26 % | form yes; contents change B |
| 10 | Temperature: the mirror image, 15.0° left; H and C at its left; one moving bar | Slip: the mirror image, 15.1° left; its 0 at the left of its foot, its 45° over it; filled from the foot | form yes; change B |
| 11 | Oil and turbo lean 16.1° and 17.3° right; figures at their right, smaller units over them | Power and boost: 15.1° right; the scale's end over them (figure 18 px, unit 14 px) and boost's 0 at its right | form yes; change B |
| 12 | Blue-green cells, hue 156 to 159°; lime frames, hue 86 to 99°, 0.7 to 0.8 as bright as the speed; white print; red zone; amber | Cells and digits hue 161°; frames hue 84°, luminance 0.50 against the speed's 0.74 (0.68); print 0.25; red zone `#A82616`; gear `#FFD07F` | yes |
| 13 | Glass-fronted tubes behind a tinted filter: ghosts, reflections, nothing bent | 7 % ghosts; grid mesh and filaments over lit cells only; a PMMA lens with one soft reflection, and nothing lit under its rounded edge | yes |
| 13 | A tube's cells: even to a crisp edge, thin grid wires | Even cells with 3 % powder grain, the shared hex mesh at the strength that takes a real grid's 10 % of the light | yes |
| 14 | A bold grotesque: 4.4, 7.3 and 12.2 caps wide; pictograms | Inter 700: 4.46, 7.21 and 12.07; drawn pictograms | yes, the closest open face |
| 15 | Segments switch on from black at ignition | A sector boot, left to right, segments switching, never fading | yes |

## Deliberate changes and why

- **A. Proportion.** The real panel is about 6:1; the cockpit envelope is 1440 × 560 (2.6:1). The dash keeps the A70's order and its long low windows but stacks them taller so that the speed, gear and tach reach the sizes the tokens and ISO 15008 ask for. The hood view (1760 × 400) is closer to the real proportion.
- **B. Contents of the side gauges.** Forza's telemetry carries no fuel level, coolant temperature, oil pressure or trip distance. The windows show verified fields instead, in the same shapes: throttle and brake (the fuel gauge's form, twice), body slip angle (the temperature gauge; `Signals::slip_deg`), engine power (the oil gauge, from `power_watts`) and lateral G (the trip readout). Boost stays boost (`boost_psi`), with its vacuum part under a 0 mark. The trip's mode box is left out: it would show nothing. A scale's end stands over its gauge and not beside its top: in both views the tach ends where the `H` would stand, and the boost gauge where the oil gauge's `8` would.
- **C. A gear digit.** The rank order puts the gear first. The A70 shows a gear only on the automatic, as small letters right of the speed under an amber transmission mark. The dash puts one large seven-segment digit in that place, in that amber (Lead · Design, board R1: "Call 3, gear colour: yes. Amber is the A70's own ECT/TEMS phosphor").
- **D. The red zone is the shift light and the limiter.** The A70 has no shift light. TJX's rule is to keep the real display's own device ("we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that", 2026-12-09, and "i want for that the rev limiter to be integated so much better than it is"), so the arc's red part does it. It starts at the car's shift point and is cut into even segments of about 250 rpm up to the limiter, 28 px tall in the cockpit and 22 px in the hood. At the shift point, on one frame and all steady: the segments light hot red, the lit band steps from 0.50 to the full light of its cells (0.82), the tach's lime scale from 0.50 to 0.80, and the gear's halo doubles. On the limiter only the last segment flashes, unfiltered white to dim red and never dark, 10 Hz, at most 42 px with its halo (Lead · Design, board R1, call 2); the one before it dims, the others hold, and the band falls to 65 % so that the flash leads. The flash follows the driver's limiter light setting (strobe, breath or steady). Everything on the limiter but the flash holds for the kit's half second, so that an engine bouncing off its limiter never flashes a large area. In the top gear, or for a car with no shift cue, only the limiter shows (RL17).
- **E. The amber gear and the OSD's tube colours.** The dash's colours are the real meter's (row 12). The OSD key `RetroCyberPhosphor` swaps the tubes as a filter would: `a70`, `lime` (lime bars and gauges), `amber` or `ice`. Every choice keeps the gear at 7:1 or more, and the red cue and the white flash never change.
- **F. The 2027 step.** A production 2027 VFD revival: bare cells on black with the powder grain of their phosphor (a computed plate, after two SDXL attempts drew artefacts), the control-grid mesh and the filament wires over the lit cells only, in a graphite moulding rendered in Blender, behind a PMMA lens computed by the kit's optics (`docs/specs/optics.md`), lit by one studio light that swings with lateral G. The lens's smoke is in the colours: every colour named here is the one seen through it. Whole tach bars switch as on the A70, and the next bar is dimmed by its grid duty to the rpm between two bars (modern VFD drivers set brightness per grid by duty), so the tach moves on every frame the rpm moves, never with a fade in time. On the limiter the tach holds the peak of the bounce, as a damped gauge does, so that the dimmed next bar does not flicker at the cut's 30 Hz; a gear change, a larger drop or a lift releases it at once. The cells glow with local halos and no bloom pass, which keeps the dash inside the GPU budget.
- **G. Window edges.** On the A70 the windows are separate VFD packages whose edges show only as black on black through the smoked lens. Drawn outlines read as UI cards (cold reviewer, direction check of 2026-11-28), so the dash draws none.
- **H. Tenth gear and up.** One cell cannot show 10, so from tenth the gear shows two cells at 67 % (cockpit) and 80 % (hood) of its cap.
- **I. The scale follows the car.** The A70's ends at 8,000 rpm. Here it ends at the first numeral at least 250 rpm over the car's limiter. A scale that ends by 12,000 rpm is the A70's own: ten bars and one numeral per 1,000 rpm. One that ends by 24,000 has a bar per 200 rpm and a numeral per 2,000; one that ends by 30,000 a bar per 250 and a numeral per 5,000.
- **J. Taller bars.** The bars take 61 % of the height between arc and baseline, the real ones 44 %. The dash's tach is 75 px tall in the cockpit and 56 px in the hood; at the real share the bars would be 33 and 25 px, and the lit band would lose over a quarter of its light, which carries the revs in the corner of the eye. The ticks and gaps give up the height.
- **K. Bright frames, dim print.** The house rule holds static parts at or under 0.20 relative luminance (RL18, DESIGN_BAR). This dash departs from it by Lead · Design's rulings. For the frames, 2026-12-22 07:58 UTC: "take the bright ones, 0.50. This is a recreation, and a part that copies a photo may be as bright as the photo (rule A of the 83 rulings), one constant level". For the print, 08:14 UTC: "the print goes from 0.195 to 0.25", because GEAR read 2.2:1 at a glance against the 2.5:1 asked; it "is still half as bright as the frames, as on the night photo". The driver's Face light setting (`Dark`) takes both to 0.195.
- **L. The digits' second image is left out.** In daylight each real digit has a fainter lime copy a few pixels to its lower right (bench, car B): a reflection inside the tube's glass. Drawn, it would read as a printing error and soften the speed.

Asked for and left out: finding F19 of issue #102 wanted a lit part under the lens's edge, so that a render shows the glass bending it. The bench photo shows one clear sheet that bends nothing (point 13), and Lead · Design ruled on 2026-12-22, 10:22 UTC: "yes, leave it out".

## The five goldens (DESIGN_BAR §1, inspected 2026-12-16)

Read at 1:1 before board R1 (`tests/golden/images/<Theme>[_hood]_<state>.png`, all four states):

- **`LiquidGlass`:** true-black separation between separate objects, and optical glass with crisp rims. Taken: the lens's edge is the kit's optical glass (PMMA), its face nearly black.
- **`PorscheAnalog`:** a Blender-rendered housing that reads as metal at arm's length. Taken: the graphite moulding is a Blender render lit by the hero rig, crossfaded by lateral G between two key lights.
- **`BoschDdu`:** a strict grid and a clean hierarchy. Taken: the windows sit on one printed rule with their labels over it, and the rank order is gear, speed, tach, side gauges, print.
- **`Gt7HoodPro`:** dark until alert. Taken: the red cue is unlit until the shift point, and only one small segment ever strobes.
- **`RetroCyber`** (this dash's first build): what the sign-off rejected (issue #102): cyan and magenta UI colours, a separate row of six pods for the shift light, a wedge of bars of rising height, a G readout that read as outlines under the mesh. Each is replaced above (D, E) or in the match table.

## Sibling uniqueness (Retro category)

| Dash | Display technology | How RetroCyber differs |
|---|---|---|
| `PorscheAnalog` | analogue five-dial cluster | no dials, no needles: one VFD panel |
| `SkylineR34Mfd` | R34 analogue tach and LCD multi-function display | VFD phosphor and grid, not LCD pixels; a horizontal bar tach |
| `HakosukaS20` | 1970s twin-tube analogue dials | segment display, no dials |
| `GlyphDotMatrix` | modern LED dot-matrix glyphs | VFD segments and grid mesh, period A70 layout |
| `GtrNismoMfd` | R35 GT-R multi-function LCD | a 1986 VFD panel, no screen pages |
| `SynthwaveOutrun` | invented synthwave sun and CRT | a real period instrument, no invented scene |
| `ZNismoSport` | Z analogue three-pod cluster | no pods, no needles |
| `TwinDialCharm` | twin analogue dials with a G-charm | segment display, no dials |

## Reuse inventory (`kit-and-prebuild-reuse-gate`)

- **fh6-kit:** `OpticalGlass` and `Dispersion::PMMA` (the lens's edge), `Shape::Blob` (the stepped outline), `Signals::limiter_held`, `LimiterStyle`, `Strobe::LIMITER` and `StrobeClock` (the limiter's flash and its hold), `SEVEN_SEG_DIGITS` (the G readout), `ImagePaint` repeat (grain and mesh), `logo::draw` (the logo zone).
- **common/:** `seg7` (the gear, speed and G cells, scanlines), `bezel::on_screen` and `lit_rim` (the fallback surround), `SpeedReadout`, `VirtualLight`.
- **Assets:** `assets/clusters/retro_cyber/phosphor_grain.png` (computed in the recipe), `assets/scifi/vfd_hex_mesh.png` (the shared Sci-Fi mesh tile), `assets/logos/<brand>_dial.png` (the car's brand; on a Toyota its emblem alone), Inter from `assets/fonts/` (the print).
- **asset-forge hero library:** the surround is `Part::extrude` of the stepped outline with the polished-lip material and the hero rig (`tools/asset-forge/src/recipes/retro_cyber.rs`); the phosphor plate is a computed powder (CPU).
- **Pre-build:** nothing; the surround's shape is the layout and the phosphor plate is the recipe's own (`PREBUILD.md`, "Dashes with nothing to pre-build").

## Gaps (not verified)
- The JDM meter's left end (turbo, TEMS) is known from one angled photo; the dash follows the LHD meter.
- No source gives the VFD's phosphor wavelengths; the colours are read off the photos.
- No photo shows a real meter past 3,100 rpm, so how the last lit bars look in the red zone is not known; the dash keeps them blue-green.
- The lens's layer stack is from one owner teardown only.
