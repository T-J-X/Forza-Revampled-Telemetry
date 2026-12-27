# Skyline R34 MFD: research note

Written 2026-11-28 by the SkylineR34Mfd dash thread (build #12), before the Penpot board. **Cited** means read from the named source that day. **Recalled** means from memory, not yet confirmed. **Our reading** is a conclusion drawn for this dash. Nothing here is a layout: the design is made on the Penpot board `07 · SkylineR34Mfd`.

The game car is the 2000 Nissan Skyline GT-R V-Spec II (BNR34). Target `inspired`: the MFD and the meters keep their named parts, and every departure is listed in section 6.

## 1. Sources read

| Key | Source | Date read |
|---|---|---|
| JAL | Jalopnik, "The R34 GT-R's Multifunction Display Was Secretly Its Coolest Feature" (2020-11-16) https://jalopnik.com/the-r34-gt-rs-multifunction-display-was-secretly-its-co-1845687935 | 2026-11-28 |
| EVO | evo, "Nissan R34 Skyline GT-R multifunction display: Art of Speed" https://cdn2.evo.co.uk/nissan/gt-r/203810/nissan-r34-skyline-gt-r-multifunction-display-art-of-speed | 2026-11-28 (web check) |
| TR1 | Toprank, "How to use the R34 Nissan Skyline GT-R MFD: Part 1" (2020-11-27) https://toprankglobal.jp/news/92 | 2026-11-28 |
| TR2 | Toprank news 60 (2019-10-05), MFD screen failure and repair https://toprankglobal.jp/news/60 | 2026-11-28 |
| GUS | GTR USA blog, "R34 MFD self-diagnosis" (2023-05) https://www.gtrusablog.com/2023/05/r34-mfd-multi-function-display-self.html | 2026-11-28 |
| SAU | SAU forums: 223920 (MFD info, page 2), 429651 (V-spec MFD lost intake and exhaust temperatures), 41240 (MFD unit) https://sau.com.au/forums/topic/223920-r34-gtr-mfd-info/page/2 | 2026-11-28 |
| PMF | pedromiguelferreira.github.io, "Nissan Skyline R34 GT-R" https://pedromiguelferreira.github.io/nissan-skyline-r34-gt-r | 2026-11-28 |
| SCN | Supercar Nostalgia, "Nissan R34 Skyline GT-R: a historical and technical appraisal" (2021-06-14) https://supercarnostalgia.com/blog/nissan-r34-skyline-gt-r | 2026-11-28 |
| SPH | Speedhunters, R34 MFD screen replacement https://www.speedhunters.com/?p=385340 | 2026-11-28 |
| TG | Top Gear, Skyline R34 interior (2019-04-19) https://www.topgear.com/car-reviews/nissan/skyline-r34/interior | 2026-11-28 |
| PH / GIZ | PistonHeads (2007-10-19) and Gizmodo (2007-10-23) on the R35's display | 2026-11-28 |
| NZP | NizmoPartsPlug, R34 V-Spec II Nür 300 km/h speedometer (seller page) | 2026-11-28 |
| NIS | Nismo reproduction meters: Philkotse (2022-08-25), The Drive (2022-08-31), Japanese Nostalgic Car, paultan.org | 2026-11-28 |
| JBS | jbskyline.net, BNR34 engine figures https://www.jbskyline.net/r34/gtr/index2.php | 2026-11-28 (web check) |
| WEB | The catalog's web check, `/mnt/project-files/dash-research/webcheck/SkylineR34Mfd.md`, and the planning notes `nismo-skyline-clusters.json` | 2026-11-28 |

Photos: 34 reference photos were downloaded on the person's PC on 2026-11-28 (the container's proxy refuses these image hosts) into the Drive masters folder `skyline_r34_mfd\references\`, with `VISUAL_NOTES.md` (sampled colours) beside them. Small crops are in the project files at `skyline_r34_mfd/references/`. Section 8 is drawn from them; **Seen** marks a fact read off a photo.

## 2. The MFD

| # | Fact | Source |
|---|---|---|
| M1 | A 5.8-inch full-colour LCD mounted on top of the centre of the dashboard, "crowning the dashboard". | Cited: JAL, EVO |
| M2 | Controls: Display, Return, Menu and Mode buttons and a four-way joystick with a centre select. | Cited: JAL, TR1, PMF |
| M3 | Three information displays, stepped with MODE; MENU then SELECT chooses what each shows; DISP sets the display. | Cited: TR1 |
| M4 | The main page shows up to seven readouts as bar meters with their numbers. | Cited: JAL |
| M5 | A single-readout page draws a line graph of the previous 30 seconds. | Cited: JAL; EVO ("30-second increments") |
| M6 | A separate dial shows the front and rear power split (the ATTESA E-TS torque split). | Cited: JAL ("a dial showing how much power goes to the front wheels"); EVO ("torque split") |
| M7 | Readouts: boost, throttle opening, injector duty, oil temperature, water temperature; the V-spec adds intake and exhaust (EGT) temperatures. | Cited: SAU 223920 ("5 rows" on the standard car), JAL, EVO. Conflict: PMF says seven on the standard car plus two on the V-spec; SAU 429651 says both have the temperature rows and need a sensor. **Our reading:** the V-Spec II in the game has seven rows. |
| M8 | RED ZONE mode: the driver sets a threshold for boost, injector, oil temperature, water temperature and (V-spec) exhaust temperature; past it the bar turns red. It only monitors. | Cited: TR1, JAL |
| M9 | SHIFT UP mode: "the red LED of shift indicator" in the MFD housing flashes at an rpm the driver sets with the joystick (Toprank's example: 5,000 rpm). | Cited: TR1, JAL |
| M10 | Start-up: the GT-R logo shows at ignition-on and the readouts appear when it clears. A failing screen shows the logo "like burning". | Cited: TR1, TR2 |
| M11 | Boost scale: 1.2 bar on the stock unit, 2.0 bar on the Nismo V2 unit. Temperatures in °C; self-diagnosis minimums "Exhaust is 400c and Intake will be 5c". | Cited: PMF, GUS, SAU 429651 |
| M12 | Some readings show no number until the engine reaches temperature. | Cited: WEB (Toprank) |
| M13 | Data could be offloaded over a serial cable to a laptop; evo says the extremes of a drive were stored. | Cited: JAL, EVO. GUS ties data logging to the Nismo unit. |
| M14 | Nismo's final MFD version adds a lap timer and G-sensors (and an oil-temperature scale of 70 to 150 °C). | Cited: EVO, GUS |
| M15 | Hardware: Sharp screen on early cars, Toshiba from Series 2; early ("zenki") panels have a satin finish and get red spots at the edges; screen deterioration is a very common fault. | Cited: SCN, SPH, TR1 |
| M16 | A TV button exists; on a car without the tuner it shows a no-tuner message. | Cited: SPH |
| M17 | Top Gear (2019): "Nowadays, it looks like a cheap computer game." | Cited: TG |
| M18 | Polyphony Digital designed the R35's display (2007), not the R34's. The maker of the R34 screens' graphics is not established. | Cited: PH, GIZ; WEB |

The MFD's colours, type and page layouts were not in any text source; they are in section 8, seen on photos.

## 3. The stock meters

| # | Fact | Source |
|---|---|---|
| C1 | "A combined 10,000rpm rev counter / oil pressure gauge was flanked by a 180mph / 300kph speedometer. Smaller read outs for water temperature and fuel were located in each corner." The binnacle surround is brushed aluminium to match the centre console. | Cited: SCN |
| C2 | The Nür and M-Spec Nür speedometer reads to 300 km/h; the seller calls the standard JDM one 180 km/h. | Cited: NZP (seller page). Conflict with C1's 300 km/h for the standard car; **Our reading:** 180 km/h on the JDM standard car, 300 on the Nür. |
| C3 | The engine's redline is 8,000 rpm; 280 PS at 6,800 rpm. | Cited: JBS |
| C4 | Black faces, white italic numerals and ticks, orange-red needles (about #E0552E), black hub caps; the tachometer's ticks turn red-orange from 8 with a red band 8 to 10 on the outer edge. | Seen (section 8.10) |
| C5 | No boost gauge in the stock cluster: four dials, small water temperature left, tachometer centre-left, speedometer (0 to 180 km/h) centre-right, small fuel right, on a silver panel. Boost lives on the MFD. | Seen (section 8.10); corrects the recalled layout in the first brief |
| C6 | Nismo reproduction meters (2022): BNR34 black face with orange numerals and orange lighting, or white face with black numerals and orange lighting; 320 km/h speedometer and 11,000 rpm tachometer in two stages. The single-turbo R34's version is matte black to 300 km/h and 10,000 rpm. | Cited: NIS |

**Our reading:** the dial scale follows `EngineMaxRpm` (house rule), and the stock 10,000 rpm face with its oil-pressure sub-dial is the period reference. The Nismo orange lighting is a strong second palette ("Nismo night") for the palette roles.

## 4. What the game sends

From `docs/TELEMETRY_USAGE_MATRIX.md`: rpm, max and idle rpm, gear, speed, throttle, brake, clutch, handbrake, steer, G on three axes, velocity, yaw rate, orientation, tyre slip angle ×4, suspension travel ×4 (normalised and metres), car ordinal, drivetrain, power and boost. There is no fuel, no temperature, no oil pressure, no torque per axle and no lap data.

## 5. Dropped parts and the ideas that replace them

Each real part the telemetry cannot drive is dropped (never drawn with fake data) and its space goes to one of these, all driven by the game. These are ideas for the board, not a layout; the board picks.

| Real part (source) | Why dropped | Ideas for its space (telemetry) |
|---|---|---|
| Front torque split dial (M6) | No torque per axle | **ATTESA E-TS, modelled.** The real system sends torque forward (0:100 up to 50:50) as the rear wheels slip more than the fronts. A small model fed by rear-minus-front slip angle, longitudinal G and throttle draws a split dial that moves like the real one in a slide. Labelled as modelled in the README. A row in "Real geometry and maths" if the board keeps it. |
| Injector duty row (M7) | Not sent | **Load:** power as a share of the highest power seen in this car this session, the closest honest stand-in; or clutch, the R34's manual-gearbox signature. |
| Oil and water temperature rows (M7) | Not sent | **Chassis page:** four suspension-travel bars in the MFD's own bar style (front left to rear right), with red zones near bump stop; or tyre slip bars per corner. |
| Intake and exhaust temperatures, V-spec (M7) | Not sent | **Nismo G page (M14):** a friction circle of lateral and longitudinal G with a fading trace, the Nismo MFD's own addition. |
| Oil pressure sub-dial in the tachometer (C1) | Not sent | **Boost sub-dial** in the same place, to 1.2 bar like the stock MFD (M11), with its red zone; or a throttle and brake pair. |
| Water temperature and fuel corner gauges (C1) | Not sent | **Steer and yaw:** a small steering angle and yaw-rate pair; or a peak-hold boost and speed memory, as the MFD stored a drive's extremes (M13). |
| Warm-up blanking (M12) | No temperatures | After `race_on`, each readout shows "- - -" until its first real reading arrives, then fills in turn: the real car's warm-up behaviour, driven by the race start. |
| TV, navigation (M16) | Not sent | Nothing in the tiles. Space goes to the friction circle or the chassis page. |
| Single red shift LED (M9) | Replaced, house rule | The catalog's 12-lamp row (a departure); the real red LED can be kept as its final, centre lamp. |
| Lap timer (M14) | No lap data | Dropped; the line graph's 30 s history carries the "drive record" idea. |

Ideas for the empty space round the tiles, from the car: a Wangan or Bayshore night horizon behind the tiles that brightens with speed; the line graph's boost history drawn as a mountain ridge (the "Godzilla" spine) that scrolls; the GT-R boot logo at the race start (M10) as the signature start-up, burning in and clearing as the readouts appear.

## 6. Departures from the real car (for the handover)

- The gear window: the real car has no gear readout (WEB).
- The 12-lamp row in place of one red shift LED in the MFD housing (M9).
- The MFD leaves the dash top and its pages float round the tachometer as tiles (the brief's twist).
- Every dropped readout in section 5 and its replacement.
- The tachometer scale follows `EngineMaxRpm`, not a fixed 10,000 rpm.
- Red zones use the `warning` role, not the MFD's own red, so the dial's red needle and band stay inside the red budget.
- The line graph keeps the real 30 s (M5); the brief's 600 samples means 20 Hz.

## 7. Still needed

- A photo of the F-TORQUE gauge page itself (only its SELECT tile is seen). The board designs the modelled ATTESA dial in the MFD's own dial style (8.4).
- Speedhunters' MFD photos (the PC could not reach speedhunters.com).
- The BNR34 owner's manual pages for the MFD and the meters (the Scribd copy "BNR34 Skyline GTR Multi Function Display", 5 pages, would not render as text).

## 8. Seen on the photos (2026-11-28)

From the photos in the Drive folder; colours were sampled from photos of an LCD and are approximate. The full notes, with every sampled value, are `VISUAL_NOTES.md` in that folder.

**8.1 Panel.** Sharp 5.8-inch, 400 × 234 px (caption of a replacement-screen kit). Soft, anti-aliased low-resolution graphics. Background very dark navy-black (#050507 on a straight close-up of the original screen; #18191A to #2A2934 in room light). Fine diagonal streaks on every photo, most likely screen wear.

**8.2 Type and chrome.** Bold italic wide sans throughout (Eurostile / Helvetica Bold Oblique character); captions in caps; numerals strongly slanted with smaller units (kg/cm², mmHg, %, ℃); missing data "- - -". Thin white 1 px cell outlines. Selection: a gold rounded outline (#E3C69C, up to #FFEF99). Buttons and tiles: light cyan rounded rectangles with a vertical gradient (#C7E9FE to #CBF3FD), white bold italic text.

**8.3 Seven-row page.** Rows BOOST, THROTTLE, INJECTOR, OIL-TEMP, W-TEMP, EXH-TEMP, INT-TEMP (5 rows without the V-spec's last two), each a white-outlined box, pitch 0.13 of the screen height. Columns: caption 0.03 to 0.24, a white line pictogram 0.24 to 0.36 (turbo snail, throttle butterfly, injector spray, oil can and thermometer, coolant, exhaust, intercooler), bar 0.36 to 0.69, value 0.69 to 0.96 right-aligned. Bars: flat solid green fill from the left (about #30D072, highlight #52E78B), no segments or ticks; the BOOST bar has a white zero line a quarter in, vacuum left of it.

**8.4 Round dials (twin page and history page).** 270° sweep from 6 o'clock clockwise to 3 o'clock; the lower-right quadrant is cut from the ring and holds the sensor pictogram and a quarter-sector PEAK box (teal #1DA1AD to navy #105687 gradient, peak value in white italic above "PEAK"). Ring: thick bevelled grey band (#B9B8B5, highlight #E9EBEA) with white block ticks, red ticks in the red zone. Hub: a large flat pale-grey disc, a third of the radius. Needle: thin salmon-red line (#E48670 to #F08F7C); the boost dial also shows a white second needle. A flat green "locus" pie slice (#30D072) covers the span the value has swept, switchable on the DISPLAY page (ゾーンOFF). Boost scale −6 to −2 ×100 mmHg, then 0 to 1.2 kg/cm², 0 at 9 o'clock.

**8.5 History page.** Left half a line graph: y-axis 70 to 150 (oil) with a tick at each label, 9 horizontal and 4 vertical thin grid lines, x labels "30 20 10 0 sec", time running right to left (now at the right); a thin green trace. Right half one round dial as 8.4.

**8.6 RED ZONE page.** Five rows: a cyan caption button with its pictogram, an empty white-outlined bar with a red threshold marker, the threshold value ("1.20kg/cm²", "100.0%", "130℃", "119℃", "970℃"); END and RESET buttons.

**8.7 SHIFT UP page.** A ring dial without ticks, 5 to 10 ×1000 r/min over 270°, a green sector up to the set point (about 8,000 in the photo); a cyan pill with ▲ 回転数 ▼ and lower-case "up" and "down". The housing's REV. LED (red) is the shift-up light.

**8.8 MENU and SELECT.** MENU: three cyan tiles SELECT, RED ZONE, SHIFT UP (the SHIFT UP tile shows the gate "1 3 5 / 2 4 6 R"). SELECT: a 4 × 2 grid of cyan tiles with grey bevelled circle pictograms: BOOST, OIL-TEMP, F-TORQUE, VOLT / THROTTLE, INJECTOR, EXH-TEMP, INT-TEMP. Twin pages pair two of them (boost + oil temp; F-torque + oil temp; injector + exhaust temp). VOLT confirms the battery-voltage reading the web check left open.

**8.9 Start logo and housing.** The GT-R emblem centred on dark navy: silver-lavender "GT" over a larger deep-red "R" (#71252A) with a light outline. (An orange version on one photo is a failing screen, not a design state.) The pod is charcoal (#1B1C20): screen in the left 70% behind a deep bezel step; on the right the "REV." LED, a TV button, "PUSH ENTER/RESET" and a chrome-ringed joystick; DISP, RETURN, MENU and MODE rocker buttons below.

**8.10 Stock meters.** Four dials on a silver panel: small water temperature (left), tachometer 0 to 10 ×1000 r/min with red-orange ticks and a red outer band from 8 and an oil-pressure sub-dial (0 4 8 kg/cm²) in the bottom of its face, speedometer 0 to 180 km/h with an LCD odometer window, small fuel (right). Matte black faces, white italic numerals, orange-red needles, black hub caps.

**8.11 Nismo meters.** Same layout; tachometer 0 to 11 with a red band from about 9.2; speedometer 0 to 320 km/h; "nismo" wordmark over the tach hub and the red GT-R "R" over the speedo hub. Black face with yellow numerals (#FEFB60), or white face with black upright numerals and red needles.

**Our reading for the board.** The MFD's language (navy-black glass, white hairline cells, green flat fills, bevelled grey rings with a cut-away PEAK quadrant, salmon needles, cyan tiles with gold selection, bold italic type) is distinctive and owner-recognisable; the tiles take it directly, redrawn crisp at 4K with a faint 400 × 234 pixel grid as texture. The tachometer takes the stock face (black, white italic numerals, orange-red needle, oil-pressure sub-dial position reused for boost). The PEAK box is the MFD's own "stored extremes" and becomes the peak tick of the signature moment. The MFD's red zone ticks give the house `warning` its place.

## 9. ATTESA E-TS Pro, for the modelled torque-split idea (2026-11-28)

Sources: Wikipedia "ATTESA"; DSPORT, "ATTESA Explained" pages 2 and 3 (2018); Haltech, "Nissan ATTESA Control"; Full-Race ETS-Pro install guide. None is a Nissan service manual; no OEM control law, response time or MFD gauge scale is published in them.

| # | Fact | Source |
|---|---|---|
| A1 | Front share runs from 0:100 under acceleration to at most 50:50. | Cited: Wikipedia, Haltech |
| A2 | R33 and R34 hold a base pressure of about 25 to 30 psi through a failsafe solenoid, "about 10-percent" front bias, which also lets the clutch reach peak pressure faster. | Cited: DSPORT p.2 |
| A3 | Mechanism: a chain-driven multi-plate wet clutch in the transfer case, ATF at 0 to about 300 psi from an on/off pump, a PWM duty solenoid at 200 Hz; front torque follows actuator pressure. | Cited: Wikipedia, DSPORT p.3, Haltech |
| A4 | Inputs: wheel speeds from the ABS sensors (front torque when a rear wheel turns 5% or more faster than the fronts), a three-axis G sensor under the console (lateral and longitudinal), throttle, engine speed, reverse and brake. More wheelspin means more front torque. | Cited: Wikipedia, DSPORT p.2 |
| A5 | The harder the car is cornered, the less the front wheels are engaged (factory oversteer bias); the G sensors reduce output in braking and turning; the handbrake sets the target to zero. | Cited: Wikipedia; Full-Race (aftermarket Auto mode); Haltech |
| A6 | The R34 samples the rear wheel speeds 1,000 times a second (R33: 100). | Cited: Wikipedia, DSPORT p.2 |
| A7 | Tuner controllers structure it as a base duty table plus corrections from wheel slip, G and steering angle (8 × 8 tables). | Cited: Haltech |

**Our reading, a model the game can drive.** The game sends no wheel speeds, only slip angles per tyre, G, throttle, brake, handbrake and speed (section 4). A faithful, honest model: front share `f = clamp(0.10 + k_s·max(0, s_r − s_f) + k_a·max(0, a_long)·throttle − k_y·|a_lat|, 0, 0.5)`, forced to 0 with the handbrake, where `s_r` and `s_f` are the mean rear and front slip angles (rear stepping out is the R34's typical cue for torque forward), then a first-order lag to stand in for the clutch's pressure ramp. The gains are ours (no OEM values exist) and are listed as such; the model, the 0.10 floor, the 0.5 ceiling, the handbrake rule and the lateral-G reduction come from A1, A2, A4 and A5, and unit tests can assert them without a GPU. Display as "F-TORQUE" in the MFD's own dial style (8.4), 0 to 50 %, since no photo shows the real page.

## 10. Type and library, matched to the photos (2026-11-28)

- **The MFD's type** (8.2) is a wide bold oblique sans. The repo's OFL pack has no italic face, but the kit has a synthetic slant (`fh6-kit/src/text.rs`, horizontal shear, "about 0.2 = italic"). The nearest match is Saira (variable, width axis to 125) at Bold with that slant; Saira Condensed 800 stays the gear and speed face from the brief, slanted the same way so the whole dash shares the MFD's italic. Michroma and Orbitron are too geometric and have no oblique.
- **The stock meter numerals** (8.10) are a fairly wide italic sans: the same Saira with slant, at a lighter weight.
- **Pre-built library parts that fit what the photos show:** `spun_aluminium` (the brushed-aluminium binnacle panel of the stock meters, SCN, 8.10); the Blender rings and bezels (the tachometer ring; `tach_ring_440` is already built for this dash); `shift_led_32_off` (the lamp row's unlit caps, and the REV. LED of the MFD housing, 8.9); `lcd_backlight_mura` (built for this dash; the tiles' backlight). The MFD's diagonal wear streaks (8.1) are a possible extra texture, faint, if the board keeps them; the pixel grid stays procedural (400 × 234 cells per tile-screen, 8.1).

## 11. ATTESA model study (2026-11-28)

`/mnt/project-files/skyline_r34_mfd/research/attesa_model_study.png` runs the section 9 model (gains `k_s` 0.03 per degree of rear-minus-front slip, `k_a` 0.15, `k_y` 0.12 per g, lag 80 ms) over a 14 s sample drive. Findings:

- Drift: 47% at 22° rear and 6° front slip, under the 50% ceiling; it falls back to the 10% floor within about a second of the exit. Reads like the real system's "torque forward when the rear steps out".
- Launch: 31%. That is too high: Wikipedia gives 0:100 under clean acceleration, and only wheelspin should send torque forward. **Our reading:** `k_a` should be small (about 0.05) or apply only with rear slip; the code's unit tests assert the clean-pull case stays near the floor.
- Braking and the lateral-G term pull the share to the floor, as A5 says; the handbrake drops it to zero at once (A5).
- **Edge:** the review states and the sequence leave the per-tyre slip angles at zero, even in `04_drift_braking` (27° body slip from velocity). Fed only by tyre slip, the dial would sit on the floor in the drift review frame. The model needs `car_slip_angle_deg()` (from velocity, already in `fh6-core`) as a fallback cue for rear slip when the tyre values are all zero.

## 12. Telemetry mapping, units and scales (2026-11-28)

| Part | Input | Mapping and units (sources) |
|---|---|---|
| Boost (bar, dial, line graph) | `boost_psi` | kg/cm² = psi × 0.07031; vacuum in mmHg = psi × 51.715. The real scale is −600 mmHg to 1.2 kg/cm², 0 at 9 o'clock (8.4). The review states give −2 psi at idle (−103 mmHg), 5.6 psi in mid cruise (0.39 kg/cm²) and 16 psi on the limiter (1.12 kg/cm²): the whole range sits inside the real scale. Clamp past 1.2 and let the red zone catch it; a Nismo 2.0 scale is an option for tuned cars (M11). |
| Throttle bar | `accel` (0 to 255) | percent, 0.0% to 100.0% as on the real page ("3%", "0.0%"). |
| Load bar (replaces injector duty) | `power_watts` | percent of the highest power seen with this `car_ordinal` this session; resets on a new car. |
| Tachometer, lamp row | rpm, idle, max | scale from `engine_max_rpm` (house rule); real stock face 0 to 10 ×1000 r/min with red from 8 (8.10). |
| Speed | `speed_ms` | km/h or mph from the config; the stock JDM speedometer stops at 180 km/h (8.10), the digits do not. |
| Gear | `gear` | 0 = R, 11+ = N (as `gear_string`). |
| F-TORQUE (modelled) | tyre slip ×4, velocity (slip fallback), `acceleration_z`, `acceleration_x`, `accel`, `brake`, `hand_brake` | 0 to 50 %, section 9 and 11. |
| G page (Nismo) | `acceleration_x`, `acceleration_z` | g = m/s² ÷ 9.80665; ring at 1.0 g, trace over the last 2 s. |
| Chassis page | `normalized_suspension_travel_*` | 0 to 1 per corner; red zone near 1 (bump stop). |
| PEAK boxes | each value | stored extremes since `race_on`, as the real MFD stored a drive's extremes (M13, 8.4). |

## 13. How the real parts move (2026-11-28)

- **MFD refresh.** No source gives the real update rate. **Our reading** from the 2000-era hardware: a few updates a second for numbers and a smooth needle. For readability at 4K: needles and bars on springs every frame, numbers held for about 0.1 s with display hysteresis (TeslaAdas lesson), the line graph sampled at 30 Hz (900 points over 30 s, M5) or 20 Hz if the budget needs it.
- **Start-up.** The GT-R logo first, then the readouts (M10); temperatures blank until warm (M12). Here: logo at `race_on`, then each readout fills in turn, "- - -" until its first value.
- **Needles.** The real meters are stepper-driven analogue needles with no visible overshoot; the dial uses the kit's `needle` spring (feed-forward, critically damped) and the house sweep on the first race start only.
- **Red zone.** The real bar turns red past its mark and stays red while over it (M8); nothing flashes. Matches the brief's steady signature.
- **Shift light.** One red LED flashing at the set rpm (M9). The lamp row strobes only on the limiter (house flash rules, the outer lamps steady per the BoschDdu lesson).
- **Night dimming.** The real MFD has a night mode that dims every element to grey-violet on #1E1F2A (8.7). Possible tie-in: the overlay's own dim setting, if one exists; otherwise leave it out.

## 14. Edge cases to design for (2026-11-28)

1. Reverse and neutral in the gear window ("R", "N").
2. `engine_max_rpm` far from the R34's 8,000 (a 6,000 rpm diesel or a 12,000 rpm race engine): the dial scale and the stock "red from 8" become a fraction of max.
3. Cars with no turbo: `boost_psi` sits at a small vacuum or zero. The boost bar then reads only vacuum; consider swapping the boost row for load automatically when no boost has been seen this session.
4. Boost above 1.2 kg/cm² on tuned cars: clamp the bar, the PEAK box keeps the real number.
5. Rear- and front-drive cars (`drivetrain_type`): ATTESA does not exist on them. F-TORQUE shows the car's fixed split (0% or 100% front) or hides, never the model.
6. A new car (`car_ordinal` changes): reset PEAK boxes, load's power peak and the line-graph history.
7. Paused or menu (`is_race_on` = 0): freeze needles and history; on the next race start, play the logo once.
8. Tyre slip all zero (review states, some game modes): the velocity fallback in section 11.
9. Very low speed: `car_slip_angle` is noisy below 3 m/s (the helper already fades it); the model must not fire at a standstill.
10. The limiter's 8640/8690 rpm bounce in the review sequence: peak-hold the lamp row and dial band above the shift point (BoschDdu lesson).

## 15. The full 88-field packet changes the drop list (2026-11-28, main 60c99c9)

The decoder now reads every FH6 field (`docs/TELEMETRY_USAGE_MATRIX.md`): per-tyre slip ratio, combined slip, wheel rotation speed and tyre temperature, torque, cylinders, fuel and race progress (laps, lap times, position, distance). Offsets and units are still to be confirmed by the real-game check C. Revised against sections 4, 5 and 9:

| Part | Before | Now |
|---|---|---|
| F-TORQUE (M6) | modelled from slip angles | **Driven by the real ATTESA cue:** front torque when a rear wheel turns 5% or more faster than the fronts (A4), from `wheel_speed` (rear mean over front mean minus 1), with `tyre_slip_ratio` as a cross-check. The 10% floor, 50% ceiling, lateral-G reduction and handbrake rule stay (A1, A2, A5). The velocity fallback of section 11 is still needed for the review states, which leave wheel speeds at zero. |
| Fuel corner dial (8.10) | dropped | **Drivable** from `fuel` (0 to 1 is the expected range, to confirm in check C). The stock meters' small fuel dial (F at top, E at bottom) comes back in its real form. |
| Water temperature corner dial (8.10) and the MFD's OIL-TEMP, W-TEMP rows | dropped | Still not sent. `tyre_temp` is the closest honest heat reading: the temperature rows become **TYRE-TEMP F / R** (mean of each axle), in °C on the real 70 to 150 scale of the oil-temperature page (8.5), which a road tyre spans well. Labelled as tyres, never as oil or water. |
| Injector duty (M7) | load from power | `torque` is now sent: load = torque ÷ the highest torque seen with this car (closer to the real injector duty's meaning than power is), or a TORQUE row in N·m. |
| Lap timer of the Nismo MFD (M14) | dropped | **Drivable** from `race_progress`: current, last and best lap. Shown only when `lap_number` or the lap times are non-zero (free roam has none). |
| Exhaust and intake temperatures (M7) | dropped | Still not sent; the Nismo G page stays as their replacement. |

New edge cases: wheel speeds are zero or equal when stationary or airborne (the 5% rule must ignore speeds under about 3 m/s and wheels off the ground, using `suspension` travel near zero as the cue); `fuel` is constant when the game's fuel use is off; tyre temperatures in the game may be in °F (check C).

## 16. Second photo hunt: F-TORQUE, night meters, Nismo pages (2026-11-28)

23 more photos in the Drive folder `references\more\`; crops in the project files (`ref_ftorque_twin.jpg`, `ref_night_meters.jpg`).

**16.1 The F-TORQUE dial is seen.** It is a TWIN-page dial in the same template as the others (8.4): 270° from 6 o'clock, the cut-away lower-right quadrant with a front-axle pictogram and the teal PEAK box. **It reads torque, not a share:** unit "[×10N·m]", labels 0, 2, 4, 6, 8, 10, 15, 20, 25, 30, 40, 50 (0 to 500 N·m) on a **non-linear scale**: measured clockwise from 6 o'clock, 0 = 0°, 2 ≈ 28°, 4 ≈ 71°, 6 ≈ 105°, 8 ≈ 131°, 10 ≈ 154°, 15 ≈ 174° (12 o'clock), 20 ≈ 197°, 25 ≈ 219°, 30 ≈ 237°, 40 ≈ 255°, 50 ≈ 272°: about 15° per 10 N·m up to 100 N·m, then about 3° per 10 N·m. Ring band about 0.23 R, hub about 0.26 R.
**Our reading:** draw it as the real dial, in N·m: front torque = the modelled front share (sections 9, 15) × the engine `torque`. Whether the real gauge measures at the engine or at the front axle is not established; engine-side keeps it in the dial's range for an RB26 (about 390 N·m × 0.5). The scale's breakpoints are a lookup table the unit tests assert. This replaces "0 to 50 %" in sections 9 and 12.

**16.2 The second needle is a peak-hold needle.** On both the boost and F-TORQUE dials a white needle points at the value in the PEAK box (0.12 and 1.2 in the crop; 7.3 in a second shot); the red needle is the live value. This corrects 8.4 and gives the signature moment a real behaviour: the white needle stays at the peak after the red one falls.

**16.3 Late (kouki) units** show boost in "[×100 kPa]" from −0.5 to 1.2; the early units use kg/cm² and mmHg (8.4). The V-Spec II in the game is a late car: **kPa is the authentic unit for this dash**, kg/cm² an option.

**16.4 Stock meters at night** (incandescent bulbs): the faces go fully black (#060304); numerals and ticks a neutral, slightly cool, dim white (#ACB1B7 at the brightest); captions dimmer (#6C6064); red-zone ticks 8 to 10 deep red (#900D1D); needles glow deep crimson (#9B0B24, temperature needle #D4242E); the odometer LCD is backlit pale lavender-white (#D9CAE4) with low-contrast grey-violet digits; warning lamps red. On a black OLED this night look is the natural default: it fits the house's true-black rule and the red budget (needles and red ticks only).

**16.5 Nismo MFD pages** (clean screenshots): start-up with the GT-R badge, "nismo" and its red dot; a G page on a ±10 m/s² grid with a red target ring and a yellow dot; a lap page with LAP and BEST in `--'--"--`, a table of laps 1 to 5, START LAP and STOP buttons; an OIL-PRESS row; a −0.5 to 2.0 ×100 kPa boost dial. The G and lap pages are now drivable (section 15) in their real form.

## 17. Direction from TJX (2026-11-28 10:53)

On the night meters and the real MFD dials (16.1, 16.4): "Yes these old school ones that look realistic is what I'm looking for." The board leads with the real stock meters at night (black faces, cool-white numerals, crimson needles, deep red zone) and the real MFD dial template, drawn realistically at 4K, with the twist (floating MFD tiles) and the filled-in parts kept in that period look.

TJX, 10:55: "Yes and you can change for example needle color etc." The realistic look is customisable through the palette roles and OSD options. Real presets from the photos: **Stock night** (black face, cool-white numerals, crimson needles; 16.4), **Stock day** (black face, white numerals, orange-red needles; 8.10), **Nismo black** (yellow numerals, orange lighting; 8.11) and **Nismo white** (white face, black numerals, red needles; 8.11), plus free choice of needle colour, numeral and backlight colour, and face colour within the house luminance rules.

## 18. Five-golden benchmark inspection (2026-11-29, before the board)

Read from `tests/golden/images/` on main 72cb519 (`docs/DESIGN_BAR.md` §1):

- **PorscheAnalog** (`_02_mid_cruise`): the bar for this dash's hardware. Each dial is its own Blender-rendered bezel with a real chamfer catching one studio light; numerals are printed, needles have a hub cap with a shadow. Take: the plate drawn at full strength, the light swing with lateral G, white printed numerals. Leave: its five-dial row and its gear disc inside the tach (ours is an LCD window in the oil-pressure slot, the R34's own place).
- **RetroCyber** (`_03_redline_strobe`): period display physics: a black cavity, emissive segments with a ghost grid, scanlines. Take: an emissive LCD that reads as a lit panel, not a flat fill; the ghost of unlit cells. Leave: the chamfered housing and the VFD cyan; ours is a backlit transflective LCD (MFD) and backlit film (meters).
- **BoschDdu**: strict grid and LED lens caps in hardware order. Take: lamp row caps from the library, filling outside-in, outer lamps steady on the limiter.
- **Gt7HoodPro**: dark-until-alert shift strip, black keylines for legibility. Take: the lamp row stays fully dark below its first threshold.
- **LiquidGlass**: true-black separation between detached parts. Take: no slab behind the parts; only the MFD tiles keep their real charcoal pod bezel.

Sibling check (`DGM11`): `PorscheAnalog` is the other rendered-dial Retro dash (German, white-on-black, dauphine needle, five dials); `HakosukaS20` (1971, mechanical tubes and drums); `GtrNismoMfd` (R35's Polyphony-designed screen, six custom slots); `ZNismoSport` (12.3-inch screen plus three pods). This dash alone has the R34 night face with the oil-pressure-slot window, the MFD's navy LCD tiles with green bars and the cut-away PEAK quadrant dial, so it cannot be mistaken for them at thumbnail size.

## 19. Kit and prebuild reuse gate (`KPR1`–`KPR5`, 2026-11-29, before the board)

- `KPR1`: yes. `assets/clusters/skyline_r34_mfd/prebuild/manifest.json` and Drive `skyline_r34_mfd/prebuild/`: `tach_ring_440` (three Blender key sprites, 456 px at 1:1), `lcd_backlight_mura` and `diagonal_wear_streaks` (4096 masters). Also on Drive: `comfyui/hero_lcd_backlight_mura_seam_00001_.png` and `hero_prebuild_skyline_r34_mfd_tach_ring_440/` (beauty ×3, emission).
- `KPR2`: yes. Kit mapping: dial ring and hub chamfer light → `shape.wgsl` `studio`/`softbox` through `common::bezel` (`Bezel`, `lit_rim`, `chamfer_level`, `over_clear`); LCD panels → `paint::ImagePaint` over the mura texture, the pixel grid procedural; needles and peak needle → kit `Spring` (`needle` token) and `Shape` polygons; digits → MSDF text (Saira, synthetic slant 0.2) held by `anim::Hysteresis`; limiter → `anim::StrobeClock`/`Strobe` on the strip's own clock; light swing → `common::VirtualLight`; line graph → `common::ribbon::PathRibbon` (chunks of 8); colour → palette roles and `Color::intensity` for dimming. No fluid, particles, mesh or glass optics needed (the meter lens is a plain acrylic reflection, `docs/specs/optics.md` Fresnel only).
- `KPR3`: yes. `common::needle_dial` (`DialScale` for the rpm → angle map, `NeedleDial` for the needle spring), `common::shift` (`ShiftLights`, `PodStyle`, `draw_pod`, `LimiterCue`), `common::bezel`, `common::label` (`logo_zone`, `micro_label`), `common::VirtualLight`, `housing::shown` (this dash has no housing slab: `default_for` stays as the registry sets it), `review::STATES` and `sequence_frame`. The MFD tile, the PEAK-quadrant dial and the F-TORQUE non-linear scale are new and private to this module (nothing in `common/` draws them).
- `KPR4`: planned for steps 3 and 4: the recipe uses `hero::Scene` over `Frame::envelope(&frame::COCKPIT)` with `Part::ring`/`face`/`bezel`/`extrude` and `mat::` plastics; `tach_ring_440` is reused, not re-rendered.
- `KPR5`: departures to justify: the MFD pod housing (rounded-rect charcoal plastic bezel with the deep screen step, 8.9) and the gear/speed LCD window frames are new Blender parts built from `Part::extrude` and `Part::bezel` (no existing part has the R34 pod's step); no new optical effect.

## 20. As built and board v4.1 (2026-12-16)

**Inputs the dash reads** (all in the synthetic golden packets, so cleared by the 97% rule): rpm, max rpm, gear, speed, throttle, brake, acceleration (G), velocity (body slip for the F-TORQUE model), drivetrain type, power (engine torque = P ÷ ω) and boost. Shift and limiter come from the shared Signals (`shift_rpm`, the limiter state).

**Not read** (each was a real readout; the replacement in brackets): fuel (the stock fuel dial is dropped in v4; fuel is in the full packet but not in the golden packets, so it is not cleared), injector duty (torque load, % of this car's peak torque), oil, water, cabin, intake and exhaust temperatures and oil pressure (not shown; the oil-pressure slot holds the gear window), the real front-axle torque (F-TORQUE is a labelled MODEL, section 9 and 11; its body-slip input comes from velocity, a verified field, and the review states must set `drivetrain_type` 2 to show it), tyre temperatures (not cleared), the lap timer (not shown).

**Departures** (replacing section 6 where they differ):
- No lamp row: the R34's own REV. LED (M9) in the MFD housing is the shift light (REV-LIMITER-SPEC section 4); at the shift it is joined by a steady amber rim on the gear window (RL20), and on the limiter it is overdriven white-hot.
- The gear window in the oil-pressure slot (the real car has no gear readout).
- The odometer LCD window shows the speed (the odometer is not sent).
- The MFD sits beside the binnacle in its own housing, not on the centre console; the bar page shows 3 rows (BOOST, THROTTLE, TORQUE) without the pictograms (no room at this screen width).
- F-TORQUE prints 0, 4, 10, 20 and 40 of the real 12 labels.
- The tachometer's scale follows the car (end a thousand past the limiter's thousand) and its red print follows the live zone, shift rpm to limiter.
- Printed ink is held at or under 0.20 relative luminance (the OLED static cap), so the stock cool-white numerals read grey; live data stays brighter.

**Correction to section 9 (source A5):** the handbrake rule (front share forced to 0 with the handbrake) comes from an aftermarket controller, not the R34's own ATTESA E-TS Pro; the model does not use it.

**Texture vetting (2026-11-29, recorded here):** the SDXL dial print and pod plastic failed 1:1 twice (v1: reptile scales and dune ridges; v2: fabric folds, sand patches, seam crosses); v3 (paint-macro wording) passed on the sprites. The v3 dial-print master came back orange (the "orange peel" wording); only its luminance reaches Blender. Both are re-vetted by Tools · Asset check with the v4 plates.

## 21. The real meters, measured (2026-12-22)

Read off `references\more\stock_cluster_straight_on_lit_qest.jpg` with the scripts in `boards\v4.2\measure\`. R is the radius of a dial's hole, 302 px (rev counter) and 306 px (speedometer) in the photo. Angles run clockwise from 3 o'clock, y downwards. The two close-ups were taken at an angle: they serve for light and parts, not for proportions.

**The rev scale bends.** The camera's roll of 1.22 degrees is taken off.

| r/min | 0 | 500 | 1,000 | 1,500 | 2,000 | 2,500 | 3,000 | 4,000 | 5,000 | 6,000 | 7,000 | 8,000 | 9,000 | 10,000 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Photo | 144.7 | 147.3 | 154.9 | 162.5 | 170.1 | 177.7 | 185.3 | 215.4 | 245.4 | 275.2 | 304.9 | 334.5 | 364.2 | 394.2 |
| Ours | 145 | 147.5 | 155 | 162.5 | 170 | 177.5 | 185 | 215 | 245 | 275 | 305 | 335 | 365 | 395 |

- The first 500 take 2.5 degrees, so the tick at 500 stands against the one at 0. Every further 500 up to 3,000 take 7.5, and from there every 1,000 take 30: 250 degrees in all. One short tick at each 500 up to 3,000, four in each 1,000 above.
- The even 27 degrees per 1,000 over 270 that the code had until this date were a misreading.
- **For other cars (our rule, not the car's):** the scale ends a thousand past the limiter's thousand, and the bend sits at 0.3 of that end, rounded to a whole thousand. The R34's 10,000 gives 3,000. All cars get the same 250 degrees.

**The two dials, in R**

| Part | The car |
|---|---|
| Holes | one size, centres 2.38 apart, no ring; a gloss black wall 0.03 wide |
| Rev ticks | long 0.82 to 0.96, 0.037 wide; short from 0.87, 0.020 wide |
| Rev numerals | centres at 0.73 to 0.76; 0.157 high and 0.115 wide with their glow; 0, 1 and 2 at 0.64 of that |
| "x1000r/min" | 0.31 above the centre |
| Speed ticks, km/h | long from 0.82, short from 0.845. As photographed, roll not taken off: 0 at 145.4, 10 at 152.4, 20 at 167.1, 40 at 193.9, 100 at 282.9, 140 at 342.2, 180 at 396.4 |
| Speed numerals | 0.141 high and 0.107 wide with their glow; unit label 0.295 above the centre |
| Odometer | window 0.883 x 0.187, centre 0.67 below the dial's; black frame with pointed ends, top 0.53 below, points 0.58 to each side at 0.71, bottom at 0.95 |
| Oil dial's cut | top 0.52 below the centre, points 0.57 to each side at 0.65, bottom at 0.95 |
| Face screws, cap | 0.29 to each side; cap radius 0.13 |
| Needle | from 0.23 behind the centre to 0.85 |
| Panel | arches up to 1.10 above the centres; floor of the lamp bay 0.85 above, 0.47 to each side of the middle; the column's arch up to 0.90 below |
| Lit print by night | #ACB1B7, luminance 0.44: the brightest print in `night_stock_meters_bulbs_kanibari.jpg` |
| MFD, shares of the housing's width | key strip 0.44, joystick ring 0.16 to 0.19, screen about 0.6; read by hand off two photos |
| Nismo meters | black surround, red band from 9 to 11, scale to 11 |

**The UK's mile face.** 0 at 143.8 degrees, 10 mph at 148.8, 20 at 161.8, then about 12.8 per 10 mph to 200 at 394.5: the first 10 mph take half a step. Read off a replica maker's artwork ([xtuners](https://xtuners.com/R34-GTR-Vspec-200-MPH)); no photo of an original dial was found. [Autocar](https://www.autocar.co.uk/car-news/used-cars-used-car-buying-guides/used-car-buying-guide-nissan-skyline-gt-r-r34) confirms an mph speedometer for the UK cars; an older text says 180 mph ([Supercar Nostalgia](https://supercarnostalgia.com/blog/nissan-r34-skyline-gt-r)).

**What board v4.2 does differently on purpose**
- The gear stands in the oil dial's cut, whose top is raised to 0.275 R below the centre. The speed stands in the odometer's window, made 0.80 x 0.285 R. The real car shows neither.
- Red ticks run from the shift point to the limiter only, and a white mark stands at the limiter. The car's red runs from 8,000 to the end.
- The scale follows the car, as above. The mile face stays at 200.
- The MFD stands beside the meters, and its screen takes 0.68 of the housing's width so that the figures can be read. The brand stands in the lamp bay.
- Past a red mark the car's whole bar turns red. Ours turns red from the mark on, and the caption inverts, the figure turns pale red and a triangle stands beside it.
- The Nismo faces change the colours, not the scale. The water and fuel dials are left out.

R0 said yes on 2026-12-22 to the print at one constant 0.45 and to the strobe on the limiter mark; both replace section 20. The 200 mph face stands after a replica maker's artwork; no photo of an original was found.

## 22. Housing in the wheel delete (2026-12-22)

**What it is.** The dash has a case of its own, so it needs no pane of black glass: an OEM cluster keeps its own finish (Lead · Design, 2026-12-16).
- The meters: the brushed aluminium panel in its black shroud, under the lip of the hood. On board v4.2 974 x 514 px at 4K, x -254 to 719 and y -319 to 194 from the anchor.
- The MFD: its charcoal housing at the left, 452 x 265 px, x -720 to -269 and y -179 to 85. There are 14 px of black between the two.
- Both stay inside the cockpit envelope of 1440 x 560.

**What it stands on.** The scrim's plate covers the factory dials on every car. On a carbon finish the case gets a dark gap of 2 px round its outline and a soft shadow below it, as Bosch DDU, Valkyrie LMP1 and Retro Cyber do ([SCRIM_FIT.md](../../../../../docs/design/SCRIM_FIT.md), section 2c). This dash has two outlines, so the scrim needs both; since 2026-12-23 it stands on black in one outline round the two (`spec.md`).

**On and off.** The driver can turn a housing off in the OSD. With it off, panel, shroud, hood and the MFD's housing with its keys and joystick go; the dials, the screen, the REV. LED and the logo stay and float on black. On is the default.

**Not in the code yet:** the arm in `housing::default_for`, `housing::shown` in `update`, and the entry for `Stand` on the scrim's side. All three come with the code for v4.2.
