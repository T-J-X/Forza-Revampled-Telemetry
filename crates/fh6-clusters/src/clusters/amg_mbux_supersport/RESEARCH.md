# AmgMbuxSupersport research: the AMG-only Supersport menu of second-generation MBUX

Step 1 of `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`. Started 2026-11-28. Text sources first (press releases and MBUSA owner's-manual supplements), then photographs and owner-video frame grabs of the real display. Every point names its source. Where no source says something, it is listed under Gaps and not guessed. No design is made here: the layout is drawn in Penpot (step 2) from what this file records.

Status: **text sources and the photo pass done** (30 photos, 21 of them second-generation, gathered on the PC into `mockups/references/AmgMbuxSupersport/`, git-ignored, and mirrored to the Drive masters folder `amg_mbux_supersport/references/` with a `sources.md` naming each photo's page). They are third-party photographs, for study only: never committed, shipped or traced. **Driving frames done** (third pass, 2026-11-29, owner videos; "Driving frames" below): the walls following rpm, a rev-match blip, the arcs filling under load and the three-gear strip on a change. **Still open:** the limiter and the red end in motion, and the ripple's timing (no frame found).

## Deliberate changes (read first)

The catalog's AMG rules ask every AMG `RESEARCH.md` to open with these (`program/phases/07-cluster-factory/CATALOG.md`, "The five AMG dashes").

1. **No flashing area outside the shift strip.** The real cars flash display segments (the RACE START segments "flicker rapidly", CLE and C-Class supplements). This dash has no shift strip (change 8). On the limiter one small cell a side flashes (change 15). No other light does; the lane dashes run past with the road speed, and the flash audit counts them as two small areas. Nothing large flashes; reduced flash also freezes the ribbon's travel and stops the sparks.
2. **Deltas by role, with a sign.** Supersport shows no lap delta. Any faster or slower cue uses the `go` and `warning` roles with a sign and a direction, never colour alone.
3. **No maker's marks.** The logo zone shows the driven car's logo or the custom name. No AMG, Mercedes or star mark is drawn, and no asset carries one.
4. **Palette roles, not literal colours.** The dash has no palette of its own: it draws every colour from the frame's palette (`input.palette`, `p.palette()`) and its roles, so the palette mode the driver picks applies. Its default is its catalog family's, Modern Digital (`Family::ModernDigital` in `catalog.rs`; `paletteModes.familyDefaults.modernDigital` in `data/design_tokens.json`, primary `#00D2FF`; `ClusterTheme::AmgMbuxSupersport`'s default primary in `crates/fh6-core/src/theme.rs` is the same (0, 210, 255)). The AMG family's shift colour (white) comes from the tokens' `amgMbux` entry, for change 15. TJS's red default for the AMG dashes (2026-11-28 06:24, "Red, like the real display") is for the dashes whose real display is red; this one's is blue (change 9), so red appears only in the `warning` role: the scale's red end and the limiter's picture. In the game the driver's colour mode decides (default `AutoBrand`, the car's brand): with a red brand the tunnel itself is red. The real display's yellow manual `M` is drawn in the palette's primary, not a literal yellow.
5. **A swappable font.** The maker’s face is unidentified. Since 2026-12-22 the defaults are Saira 600 for the gear and words, Saira 500 for speed, Saira Condensed 500 for scale figures and Saira Semi Condensed 600 for live side values. A replacement display face changes the numerals. See `mod.rs`, `Faces`, and `HISTORY.md`, Modern lettering.
6. **No housing slab.** The real 12.3-inch screen sits in a cowl or visor (SL: "integrated into a three-dimensional visor", NVIDIA; "recessed and surrounded by a shroud", DriveLife). The dash draws no screen rectangle or bezel: the display's parts float on OLED black, "what MBUX is but better" (TJS, 2026-11-28 07:07, all MBUX dashes). Build note: every translucent part drawn over the overlay's clear pixels uses `bezel::over_clear(level)` (main 9c2eb1c); `bezel::on_screen` is only right over an opaque body and comes out about 2.5 times too dim here. Any part that sits on the switchable housing uses `bezel::level_alpha(level, housing::shown(...))`.
7. **What the telemetry cannot drive is dropped, and its space gets a bold idea of our own.** Temperatures, set-up, consumption, trip, audio, navigation and the status rows have no telemetry, so they go. The centre pages kept are the ones the packet can drive: gear, G-force, engine data (power, torque, boost). The freed space is filled with a telemetry-driven idea drawn on the Penpot board (TJS, 2026-11-28 08:18: "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter"; `CLUSTER_PROMPT.md`, "The bar", 09940b2). Candidate ideas, for the board to decide, are under "Ideas for the board" below.

8. **No upshift strip** (TJS, 2026-11-28 09:52: "We don't need the top rev limiter"). The shift cue: the fire walls enter the scale's red end, which burns steady, and the tunnel's two mouths and the gear turn white (change 15). The catalog brief's 12-cell bar is dropped.
9. **Electric blue default** (`docs/DESIGN_BAR.md` §2, CATALOG "The five AMG dashes"): this is the one AMG dash whose default accent is not red. It draws in the frame's palette (change 4), whose default for this dash is the Modern Digital family's (`paletteModes.familyDefaults.modernDigital`, primary `#00D2FF`), the blue the real Comfort/Sport colourway shows; the fire is the `caution` → `warning` roles, the red gate the `warning` role.
10. **The red gate is always lit.** In `gt63_c192_supersport_idle_01.jpg` the red end is visible while the fire is at 4,000 rpm. The rendered gate uses 0.8 of its own light at rest. That coefficient multiplies the gate colour. Screen luminance is measured separately. The live shift point brings full light immediately. It stays on at exactly 120 rpm below the point and releases below that, per `gate_state` and `RevStages::DEFAULT_HYSTERESIS_RPM`. A held limiter retains the warning. With no shift cue only the limiter can turn it on fully. This supersedes the 100 and 150 rpm figures in the #110 re-check (F32). The GT 63 line is about 3.5 px thick. Red runs to the last tick. When the gap is at most 12 px the line reaches the last tick without a separate shift tick. Under 5 px only that last tick remains (Lead · Design, 2026-12-22, 19:15 and 20:06 UTC, `geom::red_end`). The limiter cells still sit at the actual limiter (change 15).
11. **The G-force centre page is reduced** (a gap for now). The real page has four axis values round the target, the total in g below it and red maxima that hold until reset (second pass, items 5 and 6; "Behaviour the manuals document"). The dash's `gforce` page (`draw_g_target`) draws only the rings at 0.5, 1.0 and 1.5 g, the two axes and the live dot: no values, no total, no maxima. No render of the page exists yet.
12. **The end follows the car.** The running `RevScale` rounds up to a full thousand, so 8,700 reads 0 1 2 4 6 9 (F18). The v6 study retains that end whenever it is within 500 rpm of the cut. Where it exceeds the allowance, the study uses the previous half-thousand. The example at 7,050 then ends at 7.5. See “Scale across car specs” for the live red interval, label clearance and fallback. The fractional label still needs a board read at R0.
13. **Asset-pipeline departures** (design sign-off F36, F37, F39): no ComfyUI output feeds the Blender tunnel (its materials are the hero library's procedural `mat::*`; the ComfyUI work is the hills, drawn in 2D); the Blender AO pass is kept with the masters only (the beauty plates carry their occlusion), and the prebuilt `blue_perforated_panel` is not used (the dot screens are the kit's `SegmentedBar`); the tunnel masters are rendered at 2x the 1:1 envelope (2880x1120), which covers the runtime size but is under the 4K the asset rule asks for: a 4K re-render is listed as open.
14. **The arc tops start from a guess** (closing panel): until the car has held a peak, the torque and power arcs top out at 600 from a guess of 400 kW and 700 N·m (`GUESS_POWER_W`, `GUESS_TORQUE_NM`), then at the clean top above the highest level the car has held for 0.15 s; the real display scales to the car's published figures, which the packet does not carry.
15. **The shift point and the limiter have a picture each** (Lead · Design's ruling of 2026-12-22, on TJX's golden rule of 2026-12-09: "if built in like mbux we use that but better"). At the shift the ring round the gear, the frame's rim and the gear burn white, steady: white is the AMG family's shift colour (`data/design_tokens.json`). On the limiter both turn red, the slot between the walls and the rim fills with red dots, and one cell a side flashes white at the limiter mark. All of it is ours: no source shows the real display at a shift point or on its limiter. (Until the change panel this line called the white the real display's. The white arc in `glc63se_x254_supersport_red_6400rpm_launch_yt_01.jpg` is the front of the rev fill, see 12 below.)

## What this dash recreates

**The AMG-only "Supersport" menu of the second-generation MBUX driver display**: the 12.3-inch landscape screen of the Mercedes-AMG GT (C192, 2024 on), SL (R232, 2022 on), C 43 / C 63 S E Performance (W206), S 63 E Performance and the W214-step CLE 53 / E 53.

- **The menu exists on these cars.** DriveLife lists the SL 63's eight menus as "Understated, Sport, Classic, Navigation, Assistance, Service, Supersport and Track Pace" ([DriveLife, 2023 SL63 review](https://www.drivelife.co.nz/2024/04/2023-mercedes-amg-sl63-4matic-car-review/)). The CLE 53 supplement lists Classic, Understated, Service, Supersport and TRACK PACE ([MBUSA, MY24 AMG CLE Coupe supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf)).
- **The legend, combustion cars** (CLE 53, p. 26): 1 Current torque, 2 Center display content (example: gear display), 3 Current power output ([MBUSA, CLE supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf)).
- **The legend, plug-in hybrids** (C 63 S E Performance, pp. 35–36): 1 Current torque and recuperation display, 2 Center display content (example: selected gear and electric drive support display), 3 Current power and recuperation display ([MBUSA, MY24 AMG C Sedan supplement](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf)).
- **Centre content is chosen from a vertical menu.** "The AMG-specific Supersport style offers the option of displaying various contents via a vertical menu structure" (Mercedes press, recorded with its link in `/mnt/project-files/dash-research/amg-display-styles.json`). That file is a project-files source of the Claude project, not in git and not on the PC, so it cannot be opened from the repo; every later mention of `amg-display-styles.json` means this file. The supplements list: transmission position / gear display, temperatures (transmission oil, engine oil, coolant; hybrids: battery and motor), engine data (current power output and current torque), set-up (drive, AMG DYNAMICS, suspension, sound), G-force, trip and total distance, From Start / From Reset, consumption, audio, navigation (CLE and C-Class supplements).
- **The rev counter on the 2024 AMG GT runs inside-to-outside.** "A new heads-up-display mirrors the instrument screen, both with an interesting inside-to-outside style rev counter" ([MBWorld, refreshed AMG GT tech details](https://mbworld.org/?p=52580)). The photographs confirm it ("What the photographs show", item 3).
- **Flames that answer the throttle.** On the C 63 S E Performance, testers preferred the "Supersport design", with "little orange flames" that react to throttle input; others chose Classic for its "more easily readable trad rev counter and larger gear indicator" ([evo, C 63 S E Performance review](https://www.evo.co.uk/mercedes/c63/205529/mercedes-amg-c63-s-e-performance-2023-review)). So the real Supersport has a throttle-driven fire element, is less of a plain rev counter than Classic, and sets the gear smaller. The photographs show them: the flames are the two fire walls that stand on the rev scales (item 4).
- **Head-up display pairing.** The HUD has "unique Race and Supersport settings" focused on vehicle and engine speed ([carsales, C 63 S E Performance launch review](https://www.carsales.com.au/editorial/details/mercedes-amg-c-63-s-e-performance-2023-review-138799)).
- **The screen hardware.** SL: "a fully digital 12.3-inch high-resolution instrument cluster, which is integrated into a three-dimensional visor" ([NVIDIA blog, AMG SL MBUX](https://blogs.nvidia.com/blog/mercedes-amg-sl-mbux-intelligent-performance)). S-Class step: 2400 × 900 px (`amg-display-styles.json`).

### The first-generation Supersport, for lineage

Mercedes describes the first-generation Supersport (A 45 / CLA 45, 2019; AMG GT 4-Door, 2018) as "a central, round rev counter" with "additional information presented in the form of bars to the left and right of the rev counter", drawn "with a three-dimensional perspective" so that they "reach far into the background to an artificial horizon" ([A 45 / CLA 45 release, Automotive World](https://www.automotiveworld.com/news/the-new-mercedes-amg-a-45-4matic-and-cla-45-4matic-the-super-sportscars-in-the-compact-class-2/)). In manual mode "a prominent prompt to change up a gear ('shift light')" appears, and the gear shows a yellow `M` (same family of releases, in `amg-display-styles.json`; that file is not in the repo or on the PC, so the quote is unverified here: design sign-off F35). The catalog brief's "wings to an artificial horizon" comes from this text. The second generation drops the round dial and keeps the depth: the bars became a whole tunnel with the horizon at its end.

## What the photographs show (second generation)

Studied at full size from the reference set (file names from `sources.md`, each with its page there). The second-generation Supersport is **not** a round dial: it is a perspective tunnel. It comes in two colourways, chosen by the drive program.

### The blue colourway (Comfort, Sport; the press and review photos)
From `gt63_c192_supersport_idle_01.jpg` (AMG GT 63, [Car and Driver gallery](https://www.caranddriver.com/photos/g45781348/2024-mercedes-amg-gt-63-drive-gallery/)), `cle53_c236_supersport_idle_01.jpg` (CLE 53, [cforcars](https://cforcars.com/news/introducing-the-mercedes-amg-cle-53-coupe/)) and `gt63_c192_supersport_gforce_page_01.jpg` (AMG GT 63, [MotorWeek](https://motorweek.org/road-tests/track-tests/2024-mercedes-amg-gt-63-coupe/)).

1. **A tunnel seen from inside.** Concentric arched ribs recede to a vanishing point a little above the screen's centre. The walls carry a fine dotted halftone; a dark horizon band with faint hill silhouettes sits at the vanishing point.
2. **A lit floor.** Long joints converge on the horizon of a deep blue dotted floor. The GT 63 and CLE 53 show continuous lines. Remove the scrolling lane dashes from v6, and carry speed in the floor joints and dots (Lead · Design, 2026-12-22, ruling 152).
3. **Two mirrored scales run outwards.** All three blue views read 0 1 2 4 6 8 in thousands of rpm. The GT 63 and SL 55 V8s turn red at 7,000 rpm. The CLE 53 turns red near 6,400, before its 7 tick. Both scales carry the unit under the outer end. This is MBWorld’s “inside-to-outside style rev counter”.
4. **Both lines are white-hot at the wall.** On the GT 63 the upper line ripples inward to 0 and the floor edge fades near 1. The lower line has its own white crossing at the fire front. The earlier description of a faint echo missed that crossing. See `gt63_c192_supersport_idle_01.jpg`, left scale at 3×, and TJX’s board v3 notes.
5. **The fire walls are the needle.** On each scale stands a glowing orange-to-red wall, a cross-section of the tunnel lit like flame (evo's "little orange flames"), with a bright yellow-white rim on its leading edge and a halftone glow behind. The wall stands at the current rpm, so as revs rise the two walls travel out from the vanishing point towards the viewer, back to front. At idle on the CLE 53 they stand just inside 1; the GT 63 photo shows them near 4.
5. **Torque and power are thin outer arcs.** Outside the tunnel, a tall thin arc on each side: torque on the left ("Nm", 0 to 800 on the GT 63, 0 to 600 on the CLE 53), power on the right ("kW", 0 to 430 or 330). Each has a small live value in orange or red near its top ("0") and a short lit bar segment at its zero. The hybrids label the right side POWER and CHARGE.
6. **Speed at the top centre.** A light, slanted numeral ("0", about 6% of the screen height) with "km/h" or "mph" under it, between two thin horizontal lines, flanked by assistance icons.
7. **A bottom band** with the maker's logo in the middle, fuel and range left, outside and coolant temperature right, the time, telltales and the R N D P stack at the far right.
8. **Correction (2026-12-01, the Supercar orchestrator from the AmgMbuxTrackPace research):** the photos this line was read from (the GT 63, GT 63 S E and GLC 63 S E "G-force page" stills) show the **TRACK PACE** style, not a Supersport page: the MBUSA manual's TRACK PACE figure and an SL 55 frame labelled "TRACK PACE" confirm it. Those outer panels belong to the AmgMbuxTrackPace dash, so Supersport does not draw them; its own G-force option is the centre target only (deliberate change 11). As read at the time: the page turns both outer areas into panels: a G-Force target with rings at 0.5, 1.0 and 1.5 g, a red dot and red maxima on the left; speed, gas-pedal % and brake-pedal % on the right. The tunnel and its fire walls stay in the middle.

### The red colourway (Sport+, Race)
From `sl55_r232_supersport_sportplus_red_idle_730rpm_01.jpg` (SL 55, [CarBuzz](https://carbuzz.com/reviews/driven-2022-mercedes-amg-sl-55-proves-that-you-dont-need-the-63/)), `sl63_r232_supersport_sportplus_red_1500rpm_01.jpg` (SL 63, [mercedesblog](https://mercedesblog.com/mercedes-amg-sl-63-4matic-test-drive-gt-or-sports-car-or-both/)) and `glc63se_x254_supersport_red_6400rpm_launch_yt_01.jpg` (GLC 63 S E, [YouTube launch video](https://www.youtube.com/watch?v=MzRyBQHS-SI), a frame with a timing overlay).

9. **Red crescent rings round a lit sun.** The tunnel becomes nested red crescents, "( )", thick at 9 and 3 o'clock, with a bright white-violet glowing disc at the horizon and a dark mountain horizon line. The walls keep the dotted halftone.
10. **A large rpm readout** in the floor ("730", "1500", "6400", light slanted figures with "rpm" or "1/min" under it), larger than the speed.
11. **Torque and power as thin vertical arcs** close to the tunnel, with a glowing white dot at the live value ("0 lb ft", "0 HP"). Under load they fill with a red bar and a live value at the top (the 6400 rpm frame: about 118 and 79 against scales to 945 and 345).
12. **At high revs the red floods outwards**: in the 6400 rpm frame the crescents are brighter and wider. The white arc at their inner rim is the rev front: it is as white at 730 rpm (SL 55, S-Class) as at 6,400 and stands further out the higher the revs, at 0.49 and 0.79 of the tunnel's half width. So nothing in the photos turns white at high revs. Whether any of it flashes is not visible in a still (gap 4).
13. **Side lists**: temperatures (engine oil, transmission oil, coolant, and on hybrids battery and motor) on the left; the drive-program stack (Race, D, Pro or Master, Sport+, Powerful, ESP) on the right.

### What carries across both
- No round dial, no needle: the rpm is shown by where the light stands in depth (blue) or by how much red floods the rings (red), plus a figure.
- Thin, light, slanted numerals; small grey labels; one warm hue (orange-red) for live engine state on a cool ground (blue or black).
- Dotted halftone on every lit surface, and a horizon with a glow at the vanishing point.
- The real screen sits in a visor with a bezel; our dash drops it (change 6).

## Board v3 notes (TJS, 2026-11-28 09:52; to draw after LIBRARY DONE)

TJS on board v2: "We don't need the top rev limiter but we're getting close look back at the Mercedes ripple and give some space depth the mph and number I front of the gear".

1. **No upshift strip.** The 12-cell strip above the speed goes. The shift cue is the fire jet entering the red gate and the gate glowing steady. With no strip, nothing on this dash strobed until 2026-12-22; since then one small cell a side does, on the limiter only (change 15). Logged as a deliberate change in the handover.
2. **The real ripple, studied at 2x** (`gt63_c192_supersport_idle_01.jpg`, the left scale from 0 to 4). It is not a jagged zig-zag, as v2 drew it. It is a liquid plasma ribbon: a white-yellow core about as thick as a numeral stroke, with soft orange edges, whose thickness swells and pinches in smooth, uneven bulges (blob-like, a few per scale segment), slightly wavy in height by a pixel or two, brightest and thickest at the wall and tapering to a hairline at 0. The floor-edge flame under it is the same ribbon, fainter and calmer. The jet's dot volume lies mostly between the two ribbons (below the scale line), densest and brightest next to the line and the wall; above the line the dots are much fainter. The wall itself is a smooth, saturated orange arc with a soft glow, not a white stroke; it whitens only where the ribbon meets it.
   - Elevated: the bulges travel outward from the mesh like pulses in a hose (speed from rpm, size from throttle), and a burst of bulges runs out on a sharp throttle stab.
3. **Space and depth for the speed and the gear.** Both float in front of the tunnel as objects in their own layer: a soft dark shadow cast onto the tunnel behind them (offset down and toward the vanishing point), a faint blue rim light from the tunnel on their lower edges, and a parallax shift against the tunnel under lateral and longitudinal g (a few pixels; the tunnel moves, the figures hold), so they read as standing in the space between the driver and the mesh. The speed sits nearer (larger, bold) and the gear further in, at the mesh.

## Telling it apart from AmgMbuxSuperscreen

Its sibling's v4 board (Penpot, 2026-11-28; `amg_mbux_superscreen/board_v4/states_v4.png` in the project files) is a red-on-black sky tunnel: two tall red halftone crescents, grey round rings that light back to front, a road floor, a round G-Force widget left and a round boost gauge right, grey scale bands with numerals. At thumbnail size Supersport must read differently. What the real Supersport gives us that the sibling lacks:

- **Horizontal, mirrored rev scales** crossing the tunnel at the horizon, numbered outwards, instead of round rings.
- **Two orange fire walls** that travel along those scales, warm amber and yellow-white instead of a red fill.
- **A wide, lit lane floor** (blue in the real default colourway) instead of a dark road.
- **Thin outer torque and power arcs** instead of heavy grey bands, and no side widgets in the default page (the G-Force page replaces the outer arcs only when chosen).

**TJS chose the blue colourway on 2026-11-28 at 08:56** ("The top blue is what we're after", on the reference sheet whose top row is the AMG GT 63 and CLE 53 blue photos). So the board's lead is the real default colourway: a cool, dark-blue tunnel with fire walls, which no sibling uses. The red Sport+ look (crescents round a horizon sun, big rpm figure) is close to the sibling's red; if the dash carries it at all, it is the second look the driver picks, with the sun as its own mark. This weighs against the red default of the AMG dashes (TJS chose red for the Sporty style on 2026-11-28, and the family note allows red "where the real display is red"): Supersport's real default is blue with orange, so this dash keeps its catalog family's default, Modern Digital's blue (changes 4 and 9).

## Behaviour the manuals document

- **Refused shift.** "If the engine speed is too high or too low, you will not be able to change gear using the steering wheel paddle shifters", and segments "light up red on the driver's display" (CLE p. 13; C-Class p. 21).
- **Red area.** "Shift up before the engine speed reaches the red area in the tachometer" (CLE p. 13; C-Class p. 21). The fuel supply is cut "when the red mark on the rev counter (overrevving range) is reached" ([Mercedes online manual, A-Class family](https://moba.i.mercedes-benz.com/baix/cars/118.3_mbux-high_2021_b/en_GB/page/ID_87d5596c493762d8354ae365689e58e4-eb9741d4571e5e22354ae365157ca12b-en-GB.html); the page answered 404 on 2026-12-22, as did its sister editions, so the sentence is as noted in November). On this dash the red starts at the shift point instead (change 10).
- **Upshift bar.** "If you activate manual gearshifting, the upshift bar will appear on the multifunction or head-up display", and "the transmission position (manual) and the current gear will appear on the transmission position display" ([Mercedes online manual, car code 257.3, the CLS; until 2026-12-22 misnamed the AMG GT 4-Door here, which is X290](https://moba.i.mercedes-benz.com/baix/cars/257.3_audio_2020_b/en_GB/page/ID_87d5596c493762d8354ae365689e58e4-7f8789aee8f0bf57ac190d2b518cb50b-en-GB.html); 404 on 2026-12-22). In the C-Class edition the first sentence starts "Vehicles with an instrument display (standard):", so the bar may belong to cars without this display.
- **RACE START.** "The segments on the driver display will flicker rapidly" (CLE p. 18). This dash does not flash them (change 1).
- **G-meter maxima** stay as red marks until reset (TRACK PACE and first-generation G-meter; `amg-display-styles.json`).
- **Head-up display Supersport context** (CLE p. 28): over-rev protection, current speed, selected gear with gearshift options for manual shifting, current engine speed.

## Telemetry check (what the packet can drive)

Verified fields per `CATALOG.md` ("Flash and telemetry"): rpm (current, idle, max), speed, gear, throttle, brake, steer, acceleration, local velocity, power, boost, timestamp.

| Real element | Packet source | Note |
|---|---|---|
| Current torque | power and rpm (the model below) | always the value derived from power, labelled MODEL. The packet's `torque` (decoded in 985485a) is not read: no golden packet carries it and `telemetry.rs` says the page states no unit, so it is unverified |
| Current power output | power, in `signals.power_unit` | verified |
| Recuperation part of each scale | none | combustion layout only; no negative part |
| Rev counter, red area, upshift bar | rpm, idle, max | the scale comes from the driven car's max rpm |
| Gear display and `M` | gear | `M` always on (TJS drives manual) |
| Refused-shift red segments | not sent | left out, or inferred only if a later field allows it |
| G-force page | acceleration | verified |
| Engine data page | power, derived torque, boost | verified (boost) |
| Temperatures, set-up, trip, consumption, audio, navigation | none | left out (change 7) |

## Real behaviour study (second pass, 2026-11-28 10:45)

Read from four more stills in the Drive reference folder (GT 63 G-force page, SL 55 G-force centre, GT 63 S E drive-program menu, SL 63 idle). Pixel positions are measured on the photos, so they are approximate.

1. **The walls never sit at the vanishing point while the engine runs.** At idle (parked, about 700 rpm) both walls stand just inside the `1` tick, about 0.7 to 0.9 on the ×1000 scale. The thin bright front rim is a crisp arc; behind it a dotted orange fan reaches back to the mesh, and a flat orange glow runs along the scale line from the mesh to the wall.
2. **Spacing changes after 2,000 rpm.** On the SL 55, 0 to 1 and 1 to 2 each occupy about 55 px. Each 2,000 rpm interval above 2 takes about 80 px. This gives a stretch of 1.4 for the first 2,000. Short ticks bisect successive labelled intervals, at 0.5, 1.5, 3, 5 and 7 on the scale to 8. The three interior ribs stand directly over 1.5, 3 and 5. The 7 position on the V8s is occupied by the red gate.
3. **The red start depends on the engine.** The GT 63 and SL 55 begin at the 7 mark of 8. On the CLE 53, interpolating the inner edge of the red line between 6 and 8 gives about 6,410 on the left and 6,400 on the right. The separate 7 tick cannot identify that edge. A still establishes the printed extent only. It does not establish the engine’s cut or limiter behaviour.
4. **Torque and power arcs** (SL 55): thin vertical arcs outside the tunnel. Each arc's top value is the car's rated peak (516 lb ft and 469 hp: the SL 55's real ratings), the live value is an orange numeral that sits about half way up, the unit sits at the bottom. The arc's own fill rises from 0. The units follow the car's region settings (lb ft and HP in the US, Nm and kW in Europe). The plug-in hybrid adds an inner `CHARGE` scale (0 to 300 Nm, 0 to 150 kW) for recuperation; dropped (no telemetry).
5. **The wings can hold panels instead of arcs** (TRACK PACE, not Supersport: see the correction under item 8 above). The GT 63 G-force page puts a "G-Force" panel in the left wing (polar target, red dot, peak values in red on each axis, the total in g at the bottom) and a three-row panel in the right wing (Speed, Gas Pedal, Brake Pedal, each a label and a value). The panels are flat translucent slabs with a soft blue top edge, angled to follow the tunnel wall.
6. **Centre content sits on the vanishing point.** The G-force centre (SL 55) is a small polar target with rings at 0.5, 1.0 and 1.5 g, four axis values round it and the total below, labelled "G-Force". The drive-program pop-up (GT 63 S E) is a 2×3 grid of mode tiles labelled `Setup`. Trip data (SL 63) is two numbers either side of a short line with the unit. A column of nine small dots on the right edge marks the page in the vertical menu, with the current one in pink.
7. **Speed is a thin italic numeral** with a small unit below and two long hairlines either side that fade at their ends. TJS asked for it much bolder (09:12); the line pair stays and becomes the shelf the bold numeral stands on.
8. **The floor** is a bright halftone plane with lane lines converging on the vanishing point, brightest at the front edge, which is a curved cyan line. Low dark blue hills sit behind the scales in both wings.
9. **The fire colour shifts with the drive program**: redder in the SL 63 idle still (Race flag shown), oranger in the GT 63 S E still (Sport+). We keep one blue colourway, so the flame's heat follows load instead (see the motion notes).

## Motion notes (what moves, what drives it)

Real timing is still a gap until the video frames come back; these are the behaviours the dash will have, each tied to a signal. Durations are proposals for the board.

| Element | Moves with | Behaviour |
|---|---|---|
| Fire walls (both) | `signals.rpm` through the scale map below | Stand at the current rpm, mirrored. Critically damped spring, about 60 ms, fed forward by `signals.rpm_rate` so they do not lag a fast pull. |
| Plasma ribbon on the scale line | rpm and throttle | Smooth swelling blobs travel outward from the mesh to the wall; travel speed from rpm, blob height from throttle, thickest at the wall, a hairline at 0. White-yellow core, orange edge. |
| Second ribbon on the floor edge | Same wall position and throttle | White at the crossing, then shorter than the upper line. The previous 40% proposal is superseded by the GT 63 reading. `mod.rs` still passes 0.45 to the lower ribbon. |
| Jets from the mesh | rpm fraction | The dotted fan behind each wall brightens and lengthens as rpm rises; above the red start the jets burn hotter (core towards yellow-white). On the limiter, while the throttle is above half, the walls and the jets rest where the engine's bounce peaks (`Signals::light_rpm`: they are light, not a hard pointer), so they never flash (change 1); the figures go on telling the truth. |
| Sparks | throttle, `signals.g_lat` | Rate follows throttle, drift follows lateral g. On an upshift they are drawn back into the mesh with the jet. |
| Upshift | `signals.gear` rises | The walls fall back to the new rpm on the spring (no snap); the rings rush past once (about 180 ms) and the new gear arrives from the horizon. |
| Downshift | gear falls | Walls jump forward on the spring with a short flare at the rim (about 120 ms), no rush. |
| Torque and power arcs | `telemetry.power_watts`, rpm | Fill rises with the live value; a hold tick marks the session peak and decays only on a car change. |
| Horizon | g_lat, g_long | Rolls with lateral g, lifts and drops with longitudinal g, capped at a few degrees and pixels. |
| Hills and clouds | throttle × rpm fraction | Lit from behind by load; calm at a cruise, bright through a pull. |
| Speed and gear | g (parallax) | Float in front with a shadow and a blue rim light; 0 to 4 px parallax from g. |

## Telemetry mapping (exact fields)

The dash gets `FrameInput` (`crates/fh6-kit/src/cluster.rs:355`): the raw packet `telemetry: &FH6TelemetryData` and the smoothed `signals: &Signals` (`cluster.rs:197`). The packet decoder already makes every float finite and bounded, but values can still be 0 (see the edge cases).

| Element | Source | Formula |
|---|---|---|
| Wall position | `signals.rpm` and the car scale | The running scale uses `max_rpm`. The v6 study uses the actual cut and normalises the same stretch at its end. The held limiter peak still comes from the signed driver. |
| Scale end and labels | `signals.limiter_rpm` for v6 | Use a whole thousand within 500 rpm, otherwise use the intervening 500 tick. The detailed study below is test-only. |
| Red bar and cell | `signals.shift_rpm`, `signals.limiter_rpm` | Live shift to the last tick under the Supersport RL15 exception. Keep the cell at the actual limiter. For a missing shift see the fallback below. |
| Ribbon speed and height | `signals.rpm_fraction`, `signals.throttle` | speed ∝ rpm_fraction; height ∝ throttle (0..=1). |
| Speed | `signals.speed`, `signals.unit` | Rounded to a whole number with 0.6 hysteresis; unit text from `unit`. |
| Gear | `signals.gear` | `Gear::label()`: `R`, `N`, `1` to `10`. Raw 0 is reverse, 11 and up are neutral. `M` beside it always. |
| Power | `telemetry.power_watts` | `/ 745.7` for HP (mechanical horsepower) or `/ 1000` for kW, from `signals.power_unit`. |
| Torque | `telemetry.power_watts`, `signals.rpm`, `signals.idle_rpm` | Always derived from power and labelled MODEL: `τ = P · 60 / (2π · n)` N·m with `n = max(rpm, min(idle_rpm, max_rpm), 500)` (`geom.rs`, `torque_from_power`); × 0.737562 for lb ft when power is in HP. The packet's `telemetry.torque` (decoded in 985485a) is not read: no golden packet carries it, `telemetry.rs` says the page states no unit (Forza Motorsport sends N·m), and no record of the real-game capture that would confirm it (`docs/PROGRESS.md`, check C) was found. |
| Arc tops | session peaks | Held maximum of power and torque since the last `car_ordinal` change, rounded up to a clean step; starts at a guess of 400 kW and 700 Nm. |
| G (horizon and centre page) | `signals.g_lat`, `signals.g_long` | Already smoothed (60 ms). Total = `hypot(g_lat, g_long)`. |
| Sparks drift | `signals.g_lat` | Sideways drift ∝ g_lat. |
| Load light on the hills | throttle, rpm_fraction | `throttle · rpm_fraction`, eased over 400 ms. |
| Fuel (fills the dropped bottom band's left gauge, optional) | `telemetry.fuel` (0..=1, to confirm in check C) | A thin segmented bar like the real one; only if the board keeps a bottom band. |
| Shown at all | `signals.race_on` | The host hides the dash when `race_on` is 0 (AGENTS.md directive 9). The dash itself spawns no sparks then (it draws off-race only in the OSD's dyno preview). |

**Sources for the constants and the torque model (DGM10).**

- 1 hp (550 ft·lbf/s, the mechanical horsepower) = 7.456 999 E+02 W, so 745.7 W: NIST Guide to the SI (SP 811), Appendix B.9, "Power" ([nist.gov](https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors/nist-guide-si-appendix-b9)).
- 1 lbf·ft = 1.355 818 E+00 N·m, so 1 N·m = 1 / 1.355818 = 0.737562 lb·ft: the same table, "Moment of force or torque" (same link). The code rounds it to 0.73756.
- Rotational power P = τ·ω (OpenStax University Physics Volume 1, section 10.8, equation 10.31: [openstax.org](https://openstax.org/books/university-physics-volume-1/pages/10-8-work-and-power-for-rotational-motion)). With ω = 2π·n / 60 for n in rpm, τ = P·60 / (2π·n).

**The scale map.** With `e = end` in thousands and `k = 1.4` (the measured stretch), the 0 to 2,000 band takes `k` units, every later 2,000 takes 1 unit:

- `rpm ≤ 2000`: `u = k · rpm / 2000`
- above: `u = k + (rpm − 2000) / 2000`
- normalised `s = u / (k + (e·1000 − 2000) / 2000)`, then `x = mesh_x + s · (front_x − mesh_x)` along the scale line.

For an end of 2 or less (rare) the map is linear.

## Edge cases (behaviour decided now)

| Case | What the dash does |
|---|---|
| `engine_max_rpm` is 0 or tiny | `signals.max_rpm` is 1, so the scale would collapse. If `max_rpm < 1500`, draw the scale with an end of 8 and park the walls at 0; no NaN. |
| `idle_rpm > max_rpm` (corrupt) | Use idle only as the torque floor; clamp it to `max_rpm`. |
| rpm above the limiter (to 1.1×) | Walls stop at the scale end; the extra 10% only heats the jets. |
| rpm below idle, or 0 (engine off, stall) | Walls ease back to the mesh; the ribbon becomes a hairline; jets dark. |
| Reverse | Gear shows `R`. The running lane dashes move with absolute speed. Board v6 drops those dashes and uses the motion of joints and dots. |
| Neutral | Gear `N`; walls follow rpm as normal (a free rev is shown). |
| Gear change mid-spring | The upshift rush only plays once per change; a second change within 250 ms restarts it, no stacking. |
| `power_watts ≤ 0` (engine braking, coasting) | Power and torque show 0; arcs empty; peaks untouched. |
| Power spike on a load jump | Peaks take a value only after it holds for 150 ms. |
| Car change (`car_ordinal` changes) | Peaks reset, scale rebuilt from the new `max_rpm`, walls glide to the new position. |
| Unit change (mph/km/h, HP/kW) live | Text swaps on the next frame; no animation. |
| Speed over 999 | Clamp the display to 999. |
| `race_on` false (menus, pause) | The host hides the dash within one frame (AGENTS.md directive 9). Only the OSD's dyno preview draws it then, and the dash spawns no sparks. |
| Very high max rpm (EV, 18,000+) | The label step rises to 4 (or 5 at an end above 20) so labels never collide. |
| Frame drop (large `dt`) | Springs step with `dt` clamped to 50 ms. |
| Reduced flash on | The ribbon stands still and the sparks stop. The limiter's cells follow the driver's limiter light: strobe, breath or steady. |

## Ideas for the board

- **The burning, rippling fuse, made better** (TJS, 2026-11-28 09:22-09:23: "Can you see that almost fire spark it has on the line", "Rippling", "Intergaetr it and make it better"). The real line crackles; ours ripples as a travelling wave from the mesh out to the wall (wave speed and height from rpm), spits sparks whose rate follows throttle and whose drift follows lateral g, glows hotter (orange to yellow-white) as load rises, and leaves a short cooling afterglow when revs fall. On an upshift the sparks are sucked back into the mesh with the jet.

Leads for step 2, each driven by verified telemetry. None is a design yet; the board chooses and draws.

- **The tunnel is the rev counter, back to front.** This is the real display's own idea (the fire walls travel from the vanishing point to the viewer as rpm rises) and TJS's image at 08:18. Ours can go further: real depth for the walls (Blender), the front of the tunnel reaching the viewer exactly at the shift rpm, and the red segment as a gate the walls pass through.
- **Subtle clouds on the horizon** (the real one has faint hills and a glow there), lit by load (throttle × rpm), so the sky behind the wings is calm at a cruise and bright through a pull.
- **The dyno in the wings** (catalog brief): torque rises, peaks and falls while power keeps climbing, each leaving a hold tick at its maximum. Both are real curves from `power` and `rpm`.
- **G-force as the horizon's tilt and pitch**: lateral acceleration rolls the horizon line, longitudinal moves it, so the G page lives in the whole scene and not only in a small widget.
- **Gear change as a pass through the tunnel**: on an upshift the rings rush past and the new gear arrives from the horizon.

## Driving frames (third pass, 2026-11-29)

Frame grabs from owner videos, read in the built-in browser (the cluster is about 300 px tall in a 1080p frame, so small text and the dots are not readable; readings marked "about" are uncertain):

- [GT 63 PRO C192, 1080p POV in manual mode](https://www.youtube.com/watch?v=Bb456sb9Hck):
  - **The walls follow rpm, back to front:** far out and tall at 1:45.6 (106 km/h, 4th), back near the vanishing point at 1:46.7 (88 km/h).
  - **The floor stays blue while driving.** The tunnel round tall walls fills with an orange glow.
  - **A rev-match blip (2:29.0–2:29.5)** swells the walls and turns the inside of the tunnel orange-red for about half a second.
  - **The gear is a large orange numeral at the tunnel's centre, under the speed.** Around a shift, a three-gear strip shows small–big–small ("4 5 6", "3 4 5", "2 3 4" at 1:36–1:37) and rolls to the new gear with a bloom on the numeral (3:59.6).
- [GT 63 C192 launch, split-screen short](https://www.youtube.com/watch?v=kIPnCrZpRJE):
  - **The torque and power arcs fill red-orange under load (0:15–0:18).** A small live value moves with the fill (about 352, then 431 on the right). The scale tops read about 800 and 430.
  - At full throttle the walls are tall orange crescents, and the floor and side walls behind them stay blue.
- **Not found:** the limiter and the red end in motion, and the ripple's timing. The dash keeps its decisions from changes 1 and 8 (nothing large flashes; the gate burns steady), and its limiter picture is its own (change 15).

What board v4 and the code take from this: the gear is a large numeral in the fire colour (the `caution` role), the three-gear strip rolls on a change, the arcs fill in the fire colour with the live value riding the fill's end (down to the lowest angle at which four digits still fit in the envelope), and an orange glow fills the tunnel in proportion to the walls' height and the throttle.

## Five-golden benchmark inspection (2026-11-29, before board v4)

The `02_mid_cruise` golden of each shipped benchmark (`tests/golden/images/`), read for what Supersport takes:

| Benchmark | What it teaches | What Supersport takes |
|---|---|---|
| `LiquidGlass` | dark-field rims, light under the glass, a big white gear that carries the frame | gear and speed stay pure white and large enough to carry the frame; the tunnel is light under them, never over them |
| `PorscheAnalog` | rendered hardware with real bevels and specular, a lit needle hub | the tunnel ribs and floor are a Blender plate with real depth, not flat vector arcs |
| `BoschDdu` | strict tabular grid, one accent, thin precise labels | tabular speed and torque/power figures, one accent (electric blue) plus the fire, thin grey micro-labels |
| `Gt7HoodPro` | dark until the alert, keylines instead of boxes | keep numbers free of boxes. The GT 63 red gate stays visible at 0.8, goes full on entry and releases below the 120 rpm margin (change 10). |
| `RetroCyber` | a real period cavity with phosphor and scanlines | the dotted halftone is the screen's own texture: it belongs on every lit surface, the way the scanlines belong to the VFD |

## Kit & Prebuild Reuse Gate (pre-Penpot, 2026-11-29)

- `KPR1`: yes. `assets/clusters/amg_mbux_supersport/prebuild/manifest.json` and Drive `amg_mbux_supersport/prebuild/` read. Six items: `fire_jet_band` (+ `_flow`), `flame_front_loop`, `fuse_line`, `fuse_sparks`, `horizon_haze`, `blue_perforated_panel` (master only).
- `KPR2`: yes. The kit's parts as the code uses them (`mod.rs`, updated 2026-11-30 to match the code; the pre-Penpot plan had named `ImageWrap`, `Polyline`, `noise::fbm2`, `particles::Emitter`, `Tween` and the `fuse_sparks` sprites, and none of them is used):
  - tunnel: the Blender relief (`ImagePaint` with `Relight`: one picture holds the three key lights, mixed by `common::VirtualLight`, and the shade towards the vanishing point) with radial `Gradient`s for the light inside it, or a procedural tunnel (`Shape::arc` ribs and gradients) when the plate is missing;
  - the shift point and the limiter (2026-12-22): `Palette::family` for the family's white, `StrobeClock` and `Strobe::LIMITER` for the cells, `Signals::light_rpm` for the filling, and the dash's own `draw_mouths` and `draw_limiter`;
  - fire walls: tapered crescents drawn with the same chain of `Shape::Line`s as the ribbon (`band`, below), with gradients;
  - torque/power arcs: `Shape::arc` with gradients;
  - jets: `Shape::Polygon` wedges from the mesh to the walls with a linear `Gradient`, the `fire_jet_band` glow as an `ImagePaint` at low strength, and the halftone as rows of dots, each row a `SegmentedBar` (`Shape::Bar`) between the wedge's rays (`Geom::wedge_row`);
  - the plasma ribbon on the scale line: a chain of tapered `Shape::Line`s (`band` in `mod.rs`), its half-width from a sum of sines that travels outwards;
  - sparks: a fixed pool of 24 in the dash with its own xorshift generator, drawn as primitives;
  - floor: a `Shape::Polygon` with lane lines to the vanishing point, the dashes scrolling with the distance driven;
  - motion: `Spring::update_tracking` for the walls, `Spring` for the arc fills, `Smoothed` for load and heat, `Hysteresis` for speed, power, torque and boost; plain timers for the upshift rush, the downshift flare and the gear strip;
  - bloom: one `LayerOptions::bloom()` layer for the fire walls, the ribbons and the gear; the speed is drawn after it, crisp;
  - logo: `common::label::logo_zone`;
  - no optical glass (the real display has none), no fluid, no mesh pass.
- `KPR3`: yes. `housing::default_for` is already `Some(false)` for this dash; the dash reads `housing::shown` (through `bezel::level_alpha`) and has no slab to draw, so the toggle shows nothing extra (deliberate change 6). Also used: `common::VirtualLight` (the plate crossfade by light azimuth) and `common::label::logo_zone`. `review::sequence_frame` drives the motion check in `preview-export`, not the dash. Not used, and why: `common::speed::TabularSpeed` (the speed is a `Hysteresis` of 0.6 drawn with `Painter::number`), `common::label::micro_label` (the labels are plain `TextStyle` text), `HeroGear` (the gear here rolls in a three-gear strip, a different motion), `ShiftLights` (no strip, change 8), `TachArc` (the rev counter is two depth scales, not an arc), `GBall` (G shows as the horizon's roll and pitch, and on the `gforce` page as its own target).
- `KPR4`: done. The Blender tunnel relief is built in `tools/asset-forge/src/recipes/amg_mbux_supersport.rs` from the hero library (`Scene`, `Frame::envelope(&frame::COCKPIT)`, `mat`, `Part`, `Passes`): anodised wall panels and floor, brushed ribs, a polished rim and lane rails, rendered neutral grey at three key azimuths for the dash to tint, and packed into one picture (`tunnel.png`: red holds the light swung left, green at rest, blue swung right; since 2026-12-22, until then three files); no hand-rolled bpy. The `blue_perforated_panel` master is not used as a material. ComfyUI makes one panorama through the `sdxl_plate.json` graph (the hills). The recipe also writes `tunnel_ao.png` from the scene's AO pass and the ledger lists it, but the dash does not load it, so it is unused today.
- `KPR5`: departures, each justified:
  - **`fuse_line` rejected** (1:1 at 2x, `mockups/AmgMbuxSupersport/review/kpr/fuse_line_2x.png`): a thin line with a crackling jitter. The real rev line is a smooth plasma ribbon that swells and pinches (board v3 notes, item 2), so the ribbon is procedural (fbm-driven half-width), not this strip.
  - **`flame_front_loop` rejected** (sheet): jagged vertical strips. The real wall is a smooth, saturated arc that whitens only where the ribbon meets it; a gradient arc draws it exactly and animates by rpm.
  - **`fire_jet_band` kept** (1:1, `fire_jet_band_edge.png`): a soft, smooth core with faint wisps, no seams. It is the glow body under the dotted jet, at low strength.
  - **`fuse_sparks` passed at 1:1 but not used** (2x, straight alpha, `sparks_2x.png`: clean tapered streaks, no fringes). The sparks are drawn as primitives in the dash instead, cheaper than a sprite atlas and as clean at their 2–4 px size (HANDOVER.md).
  - **`horizon_haze` kept**: smooth fog band, faded edges, periodic by construction. It is the fog at the tunnel's end.
- `KPR8`: yes for the prebuild items above (1:1 crops in `mockups/AmgMbuxSupersport/review/kpr/`). **Open** for the bespoke ComfyUI and Blender outputs: no written 1:1 vetting result exists yet. What exists is in `mockups/AmgMbuxSupersport/review/assets/` (`hills_raw.png`, `hills_split.png`, `hills_left_3x.png`, `tunnel_0.png`). For the packed `tunnel.png` see `HANDOVER.md`, "Change panel: car-aware revs".
- `KPR9`: done. The SDXL prompt (`HILLS_PROMPT` in the recipe) describes only the raw subject, low layered mountain ridges at blue hour, with no dial, gauge or display words, and the negative prompt excludes text, numbers and logos.

### Bespoke assets (steps 3 and 4; planned, then built as KPR4 records)

- **ComfyUI:** a 4K panorama of low, distant mountain ridges at blue hour (raw landscape only). The recipe screens it into the display's dotted halftone and keeps only the ridges, for the hills that sit behind both rev scales (photo items 1 and 8 of the second pass). Lit live by load, as "Ideas for the board" proposes. It is the hills, not a sky of clouds: dusk clouds belong to `AmgMbuxSuperscreen` (DESIGN_BAR §2).
- **Blender:** the tunnel as real 3D. Arched ribs receding to the vanishing point and a floor plane with lane rails are rendered from a camera matched to the cockpit envelope, as beauty at three key azimuths. As built (KPR4), the materials are anodised and brushed metal rendered neutral grey for the dash to tint, not the blue perforated panel, and there is no emission pass (`emission: false` in the recipe). This is the static hardware plate; everything live (walls, jets, ribbon, scales, figures, floor dashes) is drawn on top.

## Sibling uniqueness (DGM11)

| Sibling | Its look | How Supersport differs |
|---|---|---|
| `AmgMbuxSuperscreen` | red sky tunnel, red halftone crescents, grey round rings lit back to front, dusk clouds, a G widget and a boost gauge | blue tunnel, horizontal mirrored rev scales with orange fire walls, a lit lane floor, hills instead of clouds, thin outer torque/power arcs. On the limiter the slot beside our rim fills with red dots, which comes nearest to its red crescents; there it is a band along the frame, not the tunnel |

**Shared with Superscreen (closing panel, 2026-12-01):** the merged `AmgMbuxSuperscreen` also shows torque and power on scales, so "torque and power arcs" alone do not tell the two apart; what does is the blue lane tunnel, the horizontal mirrored rev scales with the fire walls on them, and the arcs' place outside the tunnel at the screen's edges.
| `AmgMbuxClassic` | two tube dials with light needles | no dial and no needle: the rpm is a position in depth |
| `AmgMbuxTrackPace` | G-meter, a large gear, a timing column, the driven-line map | no timing, no map; G shows only as the horizon's roll and pitch |
| `AmgOneF1` | a floating screen under an arc of wheel-rim shift lights | no row of shift lights (change 8): the tunnel's own two mouths turn white, then red (change 15) |
| `RevueltoCorsa` (Supercar, Modern Digital) | inspired by the Lamborghini Revuelto: the gear in a forged-carbon hexagon, a Y-shaped shift strip that burns inward to the crown, a hexagonal rev track round the gear, slanted wing panels (CATALOG.md, build #56) | no hexagon, no Y and no strip: the rpm is the fire walls' depth in a perspective tunnel; the outer arcs are thin and curved, not slanted panels |
| `MclarenSlimDisplay` (Supercar, Modern Digital) | inspired by the McLaren folding driver display: a floating slab in a thin housing with a straight 12-cell shift strip and a horizontal rev bar, folding to a slim strip in the hood view (CATALOG.md, build #65) | no slab, housing or strip (changes 6 and 8), cockpit only, and no bar: the rev scales run through a tunnel in depth |
| `AeroSmokeTunnel` (Psychedelic, Modern Digital) | a top-down wind tunnel: smoke streamlines of potential flow round a car silhouette, swung by slip angle, under a crown ribbon tach (CATALOG.md, build #59) | its "tunnel" is a flat plan view of airflow; Supersport's is a first-person perspective tunnel with fire walls, and nothing in it is a streamline |

**A shared idea, not a unique one.** The horizon rolled by lateral g is not Supersport's alone: `tjx-verdicts.md` (`.claude/skills/fh6-visual-review/references/`) credits `VisionSpatialGlass` with "a dim sky and horizon tilted by lateral G", and `AmgMbuxSuperscreen`'s board v4 with a horizon that "tilts with G". Both also fill a rev tunnel back to front. What stays Supersport's own is the blue lit-floor tunnel with orange fire walls on mirrored horizontal rev scales, the plasma ribbon and the three-gear strip.

## Scale across car specs (DGM11 pre-flight)

### Board v6 study, 2026-12-26

The running `geom::RevScale` still ends at the next whole thousand based on `max_rpm`. At 7,050 that gives 8,000, or 950 rpm beyond the limiter. [board_v6.rs](board_v6.rs) tests the following proposal before a board pass. It leaves the production renderer, the approved shift and limiter behaviour and the current goldens alone.

- Use the live limiter, independent of the higher packet maximum. Keep the next whole thousand if the surplus is at most 500 rpm. Otherwise finish 500 rpm earlier. The true limiter cell stays at the cut. The scale’s red interval starts at the live shift and continues to the end under the Supersport exception (Lead · Design, 2026-12-22, rulings 149 and 281).
- Keep the 1.4 stretch and existing label steps. Space the first two thousands separately up to a scale of 20, then omit 1 above that. From 2, step by 2 through an end of 12, by 4 through 20 and by 5 above. Keep a gap before the endpoint of at least 0.7 of a step or 1,500 rpm, whichever is greater, for the regular marks from 2 onwards.
- Put one short tick halfway along the line between adjacent numbers. If the interval crosses the change of pitch at 2,000 rpm, bisect the visible distance. That choice is a study assumption for very low cuts. The three photographed scales have a 2 label, so they cannot settle it. Use each interior midpoint as a rib centre too, excluding the first and last intervals. At an end of 8, that gives ticks at 0.5, 1.5, 3, 5 and 7 and ribs at 1.5, 3 and 5. A coincident red tick owns its position. Colour changes follow one wall position and hold through a 120 rpm drop. The gate has its own signed logic in `gate_state`.
- Use the GT 63 measured caps of 13, 16, 23, 28, 34 and 43 local 4K pixels at 0, 1, 2, 4, 6 and 8. Interpolate by distance along the stretched line for other engines. These are cap heights. Glyph fit, including a fractional endpoint, the compact layout and the blur gate are still open.

The example column uses 97% of each cut except for P1, where the GT 63 fixes the shift. The red interval runs from that example to the end, in rpm. The separate missing-shift column uses the smaller of 87.5% of the end and 97% of the cut. The idle fraction is calculated from the stretched map. P1 uses the measured V8 shift position and a 7,500 test cut, which the photograph alone cannot establish.

| Study case | Cut | End | Labels in thousands | Example red interval | Missing shift | Idle rpm and fraction |
|---|---|---|---|---|---|---|
| Bend, half end | 2,050 | 2,500 | 0 1 2.5 | 1,988.5–2,500 | 1,988.5 | 750 → 0.32 |
| Bend, whole end | 2,500 | 3,000 | 0 1 3 | 2,425–3,000 | 2,425 | 750 → 0.28 |
| Low diesel | 4,500 | 5,000 | 0 1 2 5 | 4,365–5,000 | 4,365 | 750 → 0.18 |
| Low rev | 5,000 | 5,000 | 0 1 2 5 | 4,850–5,000 | 4,375 | 800 → 0.19 |
| Whole thousand | 7,000 | 7,000 | 0 1 2 4 7 | 6,790–7,000 | 6,125 | 750 → 0.13 |
| Just above | 7,050 | 7,500 | 0 1 2 4 6 7.5 | 6,838.5–7,500 | 6,562.5 | 750 → 0.13 |
| P1, GT 63 pose | 7,500 | 8,000 | 0 1 2 4 6 8 | 7,000–8,000 | 7,000 | 4,000 → 0.55 fire position |
| Scale to 8 | 8,000 | 8,000 | 0 1 2 4 6 8 | 7,760–8,000 | 7,000 | 750 → 0.12 |
| Flat-plane V8 | 8,700 | 9,000 | 0 1 2 4 6 9 | 8,439–9,000 | 7,875 | 900 → 0.13 |
| High-rev V10 | 9,500 | 10,000 | 0 1 2 4 6 8 10 | 9,215–10,000 | 8,750 | 900 → 0.12 |
| Rotary | 12,000 | 12,000 | 0 1 2 4 6 8 10 12 | 11,640–12,000 | 10,500 | 1,000 → 0.11 |
| V12 | 13,500 | 14,000 | 0 1 2 6 10 14 | 13,095–14,000 | 12,250 | 1,000 → 0.09 |
| F1 V10 | 18,000 | 18,000 | 0 1 2 6 10 14 18 | 17,460–18,000 | 15,750 | 1,000 → 0.07 |
| EV | 20,000 | 20,000 | 0 1 2 6 10 14 20 | 19,400–20,000 | 17,500 | 0 → 0 |
| High-limit test | 21,000 | 21,000 | 0 2 7 12 17 21 | 20,370–21,000 | 18,375 | 0 → 0 |
| High-rev EV | 22,000 | 22,000 | 0 2 7 12 17 22 | 21,340–22,000 | 19,250 | 0 → 0 |
| Outside the study range or nonfinite | absent | 8,000 | 0 1 2 4 6 8 | no live marker | 7,000 | parked at 0 |

The valid study range is 1,500–30,000 rpm, following the current grid bounds. EV examples exercise scale spacing only. `no_shift_cue` still suppresses a shift call in top gear or on a verified single-speed car. The test module covers all twelve valid car rows from the old table, two low cuts across the bend, a separate 21,000 case, the photo poses and broken input. It checks the endpoint bound and midpoint placement at every integer in the study range. Do not update the shipping `geom.rs` expectations before stage 4.

**F8 still needs an ink check.** At the last tick there is at most 27.08 px to the inner rim horizontally. The rim radius is 588 less its half-width of 2.5, and the tick sits at 560 × cos(4.3°). At a 43 px cap in `SairaCondensed-Medium.ttf`, the glyphs in 7.5, 10.5 and 20.5 add up to 50.50, 64.00 and 74.13 px before adding any space (ink bounds scaled by 43/688). A line centred on the tick will run through the rim for the last two. At a 25,400 rpm cut the end is 25.5, with 22 before it. Even sliding the label inwards leaves at most 53.47 px on the tighter side between the 22 and the inner rim for 72.13 px of bare glyphs. Check this case and the integer 24 at the current `Figures::Set` spacing. The existing painter takes a whole number. Set the end labels on both sides of the board and check the rim, the neighbouring number and the blur gate before choosing how to draw the fractions.

## Frozen feature inventory for v6 · #110 F14, F32 and F33

Frozen on 2026-12-26 before drawing v6. The baseline named **re-check** is the December 8 review of `41900f12` recorded under #110. The December 22 rulings and signed controls take precedence over its old targets. The **golden** readings use the original 768 × 329 `tests/golden/images/AmgMbuxSupersport_02_mid_cruise.png` on `7b2a3ed1`, decoded from sRGB with Rec.709 luminance. These are local samples of the current image at its stored size. Neither that image nor the re-check grants R0. The v6 column fixes the next comparison before new art is judged.

| Feature | Recorded observation | Compare on v6 |
|---|---|---|
| Camera and scale | The frontal SL 55 gives about 55 px per first thousand and 80 per later pair. The earlier 4K review measured 104 vs 74 px for the corresponding 2,000 bands. | Mirror both walls from one centre. P1 uses a cockpit anchor of (1920,1835), vanishing point (1920,1815), scale ray 4.3° and radius 195 to 560. |
| Printed red and marker | All three photographs end at 8. On the GT 63 and SL 55, the red starts at 7. On the CLE 53, both halves put it near 6.4. | Check P1 at speed zero and fire 4,000. Expected radii are 394.09 for the fire, 518.52 for shift, 539.26 for the limiter cell and 560 for the last tick. |
| Gate and gear | Re-check f24→25 recorded gate 0.053→0.173 and gear 0.664→0.810 at blur. Rest multiplier 0.8. | Keep change 15. Gate onset follows actual shift, release below shift minus 120. Use the white mouths and gear at shift and the red held band with only two white cells on the limiter. |
| Fire and both lines | The GT 63 left front measured at half linear light and scaled by 0.84 is 3.36–4.20 px wide above and 13.44 below. Re-check wall peak 0.954, crossing 1.000, gear 0.900. | Taper the upper wire to dark. Keep the wide white foot and both hot crossings, with no wall brighter than the gear. |
| Dots, ribs and crown | GT 63 dark glass median 0.00192, crown 0. The golden crown median is 0.00638 at (292,49) over 44 × 26. The plate still carries 13 fixed ribs. | Between dots at most 0.006 ahead of the fire. Crown median at most 0.002. Narrow pitch from 13 to 4 px. Move ribs onto the interior short ticks. |
| Rim, hills and opening | GT 63 rim side peak 0.532. Re-check shows a top cut near y1536 and a brown opening. The golden pocket at (297,92), 55 × 55, has median 0.00407 and no fully black pixel. | Fade from 20° to black by 35°. Review the proposed 0.30 rim base and 0.75 knee with the GT 63 reference. Keep ground and hills to ±720, black at the edge. |
| Floor and lip | #110 F14 first reported C 0.062 h228°. Re-check recorded C 0.109 h237° and luminance 0.153 against v5’s C 0.121 h247° and 0.202. Golden centre median 0.161 at (324,217), 120 × 30. | Restore the blue depth, continuous joints, dotted road and reflection under the front. Drop the running lane dashes under ruling 152. Preserve the projecting lip. |
| Figures and print | Re-check blur ratios were 2.1 for mph, 2.2 for M, 1.9 for lb ft, 1.6–1.7 for MODEL, 1.5–1.6 for x1000/min and 1.7–3.4 for scale figures. The face later changed to Saira. | Hold passed numbers at one level. Verify 2.5:1 for fixed print, 4.5:1 live and 7:1 gear with the current faces. Check slants, shelf length and the 9↔10 change. |
| Side arcs, pages and fit | Re-check track `#04203C`, value `#FAC8B2` and fill `#76410E`. Numeric torque remains MODEL. The full layout was too small on the Subaru at 0.71. | Check live side values, G and engine pages, torque from power, TJX’s white pearl, seam and right-arc clearance. Check the 1200 × 540 compact fit over GT-R and Subaru in its own review after merge. |

The photographic readings use `gt63_c192_supersport_idle_01.jpg`, `sl55_r232_supersport_gforce_centre_blue_01.jpg` and `cle53_c236_supersport_idle_01.jpg`. Camera angles and exposures differ. Use proportions and local cuts, without claiming calibrated colours or timing from a still. The proposed half-thousand label, extrapolated rib positions and number heights on other engines await board evidence. Complete the four states on both engines before requesting full-size R0. Follow the [shared compact and logo rules](../AGENTS.md) for the later compact board.

## Gaps (not guessed)

1. **Motion while driving (blue colourway): partly closed** by the third pass ("Driving frames"): the walls follow rpm back to front, and a rev-match blip fills the tunnel orange-red for about half a second. Still open: how fast the walls travel and whether they flicker (the 1080p frames are too small to time them), and the red end and the limiter in motion (no frame found). The dash keeps changes 1 and 8.
2. **A gear change: closed** by the third pass. The gear is a large orange numeral at the tunnel's centre, under the speed; around a shift a three-gear strip shows small–big–small and rolls to the new gear with a bloom on the numeral.
3. **The scale on other engines.** GT 63, SL 55 and CLE 53 all end at 8. The V8s show red from 7 and the CLE 53 near 6.4. The labels and caps for other engines are board predictions.
4. **The red colourway at the limiter**: whether the crescents pulse. The dash does not flash them (change 1).
5. **The typeface** (not documented anywhere opened).
6. **The G-force page's values, total and maxima** are not drawn yet (deliberate change 11).

## Sources still to open

- Press galleries for the AMG GT C192, SL R232 and C 63 S E Performance (Mercedes media), and reviews with interior photos ([CarExpert](https://www.carexpert.com.au/car-reviews/2025-mercedes-amg-e53-hybrid-review), [carsales C 63](https://www.carsales.com.au/editorial/details/mercedes-amg-c-63-s-e-performance-2023-review-138799), [Digital Trends C 63](https://www.digitaltrends.com/cars/2025-mercedes-amg-c63-s-e-performance-plug-in-hybrid-review/), [evo C 63](https://www.evo.co.uk/mercedes/c63/205529/mercedes-amg-c63-s-e-performance-2023-review), [vehiclesizes AMG GT cluster photo](https://www.vehiclesizes.com/cars/mercedes-benz/amg-gt/amg-gt-c192-coupe-2024/images/41546-digital-instrument-cluster-touchscreen-quilted-leather)).
- Owner videos for driving frames: [SL 55 display options](https://www.youtube.com/watch?v=w-lHb2vPOv8), [GLC 63 S E launch](https://www.youtube.com/watch?v=MzRyBQHS-SI), [S-Class 3D mode](https://www.youtube.com/watch?v=qgIbDSRLuX0) (a sister style).
- Shared notes from `AmgMbuxSuperscreen` (`amg_mbux_superscreen/RESEARCH.md`, "Shared AMG MBUX notes", on its branch until it merges): read; palette, type and motion timing are taken from there.
