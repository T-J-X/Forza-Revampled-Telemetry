# Gt7ModularTripod: research note

Build #40, catalog row 14, category Motorsport, Target `recreation`, family Race Dash, views cockpit and hood. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on 2026-11-28 from the source linked. **Computed** means worked out here from cited or measured inputs, with the numbers shown. **Our reading** is a conclusion or proposal for this dash, open to the direction check. Measurements were taken in the PC's browser from the GT7 manual's 1920 x 1080 Normal View JPEG shown at natural size, where one screenshot pixel was 1.28 picture pixels, so 2.56 px at 4K; every size carries about ±5 px of error at 4K and hues are JPEG estimates. The MFD page pictures are 1920 x 800 crops shown about 1.43 times larger than the Normal View, so only their proportions are used.

**The three GT7 dashes, kept apart.** `Gt7HoodPro` (finished) is GT7's compact Bonnet View band: one low row, straight 95-LED bar, no dials, no MFD. `Gt7CockpitPro` (pre-researched) re-composes that band round a tall arch for the cockpit and leaves out "the round dials and paged MFD", which "belong to `Gt7ModularTripod`" (its section 1.3, D3). This dash is the third and largest: **the full meter GT7 draws only in its Normal View**, two detached round dials either side of the trapezoid pod, with the D-pad-paged Multi-Function Display under the pod. The local reference `mockups/references/gt7_multifunction_meter.webp` does not exist in this container (searched); the manual's own pictures stand in for it and match the catalog's description point for point.

## 1. The real display: feature inventory

**Cited**, for the views: GT7 shows "all the information that can be shown in Normal view" in its race screen picture, and "the details shown will vary depending on the current view" ([The Race Screen](https://www.gran-turismo.com/gb/gt7/manual/race/02)). The Cockpit, Bonnet and Chase pictures show only the compact band ([Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03); `gt7_cockpit_pro/RESEARCH.md` 1.1). So this meter is GT7's Normal View meter.

Positions are at 4K relative to the screen's centre line (the pod's divider), y down from the top of the pod. Pictures are numbered as in section 2.

### Geometry and layout
1. **Two detached round dials, no panel behind them.** Speedometer left, tachometer right, the scene visible through both (pictures 1 to 6). **Computed** (picture 2): outer diameter about 190 screenshot px, so **486 px at 4K**; centres at x **-632** and **+635** (symmetric within error, call it ±634); centres **351 px below the pod's top edge**.
2. **Sweep and gap.** **Computed** (picture 2): the "0" and the end numeral sit 42° either side of straight down (dx 57, dy 63 screenshot px from the centre), so the open gap at the bottom is **84°** and the sweep **276°**, starting lower left and running clockwise.
3. **The dials have no needle: the scale ring fills.** **Our reading from pictures 2 and 3** (step 1 confirms with a video): each dial's outer ring is a dark translucent band, and a thick white band fills it from zero to the current value. In picture 2 the speed fill ends at 10:30 for 67 mph on a 0 to 200 scale (67/200 x 276° = 92° from the start, which is the 10:30 position, **Computed**); in picture 3 the speed fill stops at 128 of 280 km/h and the dark band continues to 280. This corrects the catalog's "thin white scale": the scale is thin, the fill is a thick band about 15 px at 4K over a track about 5 px (**Computed**, 6 and 2 screenshot px).
4. **Speedometer face.** Light numerals inside the ring: picture 2 (a Gr.3 car, mph) reads 0 to 200 every 20 (11 numerals, 27.6° apart); pictures 1 and 3 (km/h) read 0 to 280 every 40 (8 numerals, 39.4° apart); minor ticks between. Unit label (`mph` or `km/h`) above centre. **Cited:** the packet carries `CalculatedMaxSpeed`, "possible max speed achievable using the current transmission settings" ([PDTools `SimulatorPacket.cs`](https://github.com/Nenkai/PDTools/blob/master/PDTools.SimulatorInterface/SimulatorPacket.cs)); **Our reading:** GT7 sets each car's speedo end from it, which is why the two cars differ.
5. **Inset fuel semicircle and odometer box** in the speedometer's lower half: a white semicircle E to F with the pump icon at its centre, and under it a dark rounded box with six digits and a tenth in light figures (`082,882.3`, `000007.5`). A circled handbrake icon sits right of the dial's centre, grey when off. **Cited:** "The fuel meter is displayed for races with fuel consumption activated. The odometer shows how far you've driven in each car. The handbrake indicator lights up when the handbrake is in use."
6. **Tachometer face.** Numerals every 1000 rpm with `x1000rpm` (0 to 8 in pictures 1, 3, 4; 0 to 10 in picture 2), a **red band on the outer ring from the red zone to the end** (9 to 10 in picture 2, 7 to 8 in pictures 1 and 5), a headlight icon left of centre. **Cited:** "The light indicator lights up when the car's lights are on. The boost gauge displays the boost pressure for turbo or superchargers."
7. **Inset boost sub-gauge** in the tach's lower half: a small ring -1, 0, 1, 2 with `x100 kPa` and a turbo icon (pictures 1, 3, 4). It is **absent** in picture 2 (an unboosted Gr.3 car). **Cited:** the packet flag `HasTurbo` and "TurboBoost ... 2.0 = 1 x 100kPa" (PDTools). **Our reading:** the sub-gauge shows only on boosted cars.
8. **The trapezoid pod.** **Computed** (picture 2): **806 px** wide at the top, **172 px** tall, short vertical sides, then chamfers to a bottom edge about **678 px** wide; translucent mid-grey. Inside each end, faint concentric half-rings are the **blindside indicators**, which light red on the side a car is close (Cited, item 14; picture 5 shows the left one lit).
9. **The tick strip** sits on the pod's top edge as a gentle arc of about 100 dense vertical ticks (`gt7_cockpit_pro/RESEARCH.md` K4: chord 803, sagitta 22, radius 3711). Unlit ticks dark grey.
10. **Speed | gear block** in the pod: thin squared speed digits right-aligned to a thin divider on the centre line, unit under them; bold squared gear right of it. **Computed** (picture 2): speed cap **46 px**, gear cap **82 px** (the hood note measured 54 and 80 in the Bonnet View: the same within error, so GT7 keeps the readout size across views).
11. **Suggested-gear box** right of the gear with the transmission tag (`AT`, `MT`) under it: **87 x 72 px** (Computed). Red with a white digit when a gear is suggested (pictures 2, 4, 6); **a dark empty slot when none is** (picture 3, new: the slot never disappears, it goes dark).
12. **Steering dot** above the strip's centre (red), with a small grey centre mark (Cited, item 13; picture 2).
13. **Faint grey arrows** just outside the pod's lower corners, pointing outwards (pictures 2 to 6). **Unconfirmed:** the manual does not name them; step 1 checks a video (they may belong to the blindside indicator).
14. **The MFD** under the pod: a title in light caps (`Track Map`, `TCS`, `Radar`, `Session Best`) between two round dark buttons with white ◀ ▶ triangles; buttons **558 px** apart and the title **225 px** below the pod's top (Computed); a translucent dark field below with the page content; a row of page dots at the bottom, pitch **69 px**, the current dot white and the rest dark grey (Computed, picture 2). **Cited:** "You can switch between the different features by pressing the left and right directional buttons", and up and down adjust the value on TCS, torque distribution, brake balance and fuel map ([The Multi-Function Display](https://www.gran-turismo.com/gb/gt7/manual/race/04)).
15. **The MFD pages and their own accent colours.** Cited pages: TCS, Front/Rear Torque Distribution, Brake Balance (needs a brake controller), Fuel Map (with laps-left estimate), Track Map, Radar, Weather Radar, Session Best / Car Record. The page count changes with the car: five dots in pictures 1 and 3, six in 2, eight in 4 (Computed by counting). **New:** each adjustable page has its own accent: TCS a **blue** arc LOW to HIGH with a big squared level digit and ▲ ▼ buttons (picture 3); torque distribution a **yellow** arc with `35:65` FRONT / REAR (picture 4); Radar is white rings and a crosshair with cars as pills, the player's car red (picture 5); Session Best is a 6-row table with `LAST`, `BEST` on a green tag, `OPT`, red plus and blue minus deltas (picture 6). A GTPlanet thread of April 2026 lists the same pages and calls the MFD a "floating pageable informational display, inside most cars" ([GTPlanet](https://www.gtplanet.net/forum/threads/suggestion-request-qol-changes-improvements-to-gt7-psvr2-mfd-hud.437093/)).
16. **Brake and throttle bars** flank the MFD: slim vertical bars in a thin bracket with three ticks, white fill with the pedal; **Cited:** red shows ABS reduction on the brake bar and traction-control reduction on the throttle bar (items 16 and 19).
17. **Telltale rows** under each dial: three circled icons, left ABS, auto-drive brakes, auto-drive steering; right TCS, ASM, countersteer. White on, grey off, **solid red disc engaged** (Cited, items 22 and 23; picture 2 shows the right three engaged).
18. **Tyre diagram** far left (car outline, four tyre pills, compound initials front and rear) with the **surface water bar** in a bracket beside it (Cited, items 20 and 21; picture 3).
19. **Extent.** **Computed:** the two dials span **1756 px** at 4K (±878), 46% of the screen width; from the steering dot to the telltale row the meter is **724 px** tall. The tyre block adds about 140 px on the left.

### Colour behaviour
20. **Monochrome white and grey; red for alerts; one accent per MFD page.** **New (Our reading from pictures 1 to 6, step 1 confirms with a video):** the tick strip is **dark until the alert range**, then lights red-pink from its left end, and **the tach's fill turns red at the same moment**. Picture 2 (tach fill white to about 8.7 of 10, red band from 9) and picture 1 show an unlit strip; pictures 3, 4 and 6 (tach fill red) show the strip lit red over 57%, about 45% and about 35%. **Cited:** the packet sends `MinAlertRPM` and `MaxAlertRPM`, "minimum rpm to which the rev limiter shows an alert" and its maximum, and the flag `RevLimiterBlinkAlertActive` (PDTools). **Our reading:** the strip's lit length is the fraction of the way from `MinAlertRPM` to `MaxAlertRPM`. This differs from `Gt7HoodPro`, whose strip shows a white run from idle and turns red at the warning stage; the hood note took its reading from one Bonnet View picture already in the alert.
21. **Braking suggestion turns the pod red** (Cited, item 11: "the meter panel will turn red"; picture 5 shows the whole pod tinted red).
22. Sampled hues (JPEG estimates): strip and tach alert red about `#E0405A`, TCS accent blue about `#2E8BDA`, torque accent yellow about `#E4D23A`, BEST tag green about `#2EA043`, panels grey at roughly 40% over the scene.

### Typography
23. Squared, rounded-corner digits throughout (thin for speed, odometer and MFD values, bold for gear and the TCS level), light grotesque numerals on the dials. GT7's face is proprietary; the finished `Gt7HoodPro` uses Michroma (speed), Orbitron 600 (gear) and Titillium Web 600 (labels) as the nearest open faces.

## 2. Reference photos
| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Race screen, items 1 to 25 numbered: both dials, pod, MFD "Course Map", bars, telltales | https://www.gran-turismo.com/images/c/i16HBxihYqSTHO.jpeg | [The Race Screen](https://www.gran-turismo.com/gb/gt7/manual/race/02) |
| 2 | Normal View, the main measuring picture: mph dial, 0 to 10 tach, Track Map, red box `1` AT | https://www.gran-turismo.com/images/c/i1iYlkuZCwBxdz.jpg | [Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03) |
| 3 | MFD TCS page; strip lit red 57%, tach fill red, empty suggested-gear slot | https://www.gran-turismo.com/images/c/i1p3rCOIZ7S1hG.jpg | [The Multi-Function Display](https://www.gran-turismo.com/gb/gt7/manual/race/04) |
| 4 | MFD Torque Distribution page (yellow), eight page dots | https://www.gran-turismo.com/images/c/i1DCktyPUHTylSH.jpg | same |
| 5 | MFD Radar page; pod tinted red; left blindside lit | https://www.gran-turismo.com/images/c/i1xA6ggV8CaXd.jpg | same |
| 6 | MFD Session Best page | https://www.gran-turismo.com/images/c/i1ZQd1qp86FXz8E.jpg | same |
| 7 | Bonnet View band (Gt7HoodPro's target, for telling apart) | https://www.gran-turismo.com/images/c/i1vStJCga1tqJuB.jpg | [Racing Views](https://www.gran-turismo.com/gb/gt7/manual/race/03) |
| 8 | Cockpit View band (Gt7CockpitPro's reference) | https://www.gran-turismo.com/images/c/i1FGJ2FCkZaqlEE.jpg | same |
| 9 | Chase View band | https://www.gran-turismo.com/images/c/i1eOkILgEsxJw.jpg | same |
| 10 | The other five MFD page pictures (Brake Balance, Fuel Map, Track Map, Weather Radar, Session Best layout) | URLs not captured; pictures 3, 4, 5, 7, 8 on the page | [The Multi-Function Display](https://www.gran-turismo.com/gb/gt7/manual/race/04) |

The pictures are copyrighted and stay out of git. Drive `references` folder (holds `SOURCES.md`; the PC fetches the listed URLs): https://drive.google.com/drive/folders/1Px635W_CTbj-ij0kmPILJ1u_CcurElB7

## 3. How the real thing behaves, with motion notes
| State | GT7 | Source | For this dash (Our reading) |
|---|---|---|---|
| Start-up | Not documented | unconfirmed (step 1: a race-start video) | rings draw on first (track, then numerals), fills sweep 0 to max and back once inside `bootMax` 1000 ms, MFD fades in on its last page |
| Idle | Fills short; strip dark; suggested slot dark | pictures | strip fully dark at idle, the cleanest GT7 cue |
| Cruise | Speed and rpm fills grow; nothing else moves | pictures 1, 2 | fills on a critically damped spring (τ about 70 ms, as the hood dash's ribbon); numerals and rings static |
| Pull to the limiter | From `MinAlertRPM` the strip lights red from the left and the tach fill turns red | packet; pictures 3, 4, 6 | strip lit fraction = alert progress; tach fill takes `shift` at the same instant |
| Limiter | `RevLimiterBlinkAlertActive` flag; blink rate undocumented | packet | only the strip strobes (10 Hz, 50%); tach fill holds steady `shift` |
| Gear change | Suggested box goes dark when no suggestion; gear digit changes | pictures 2, 3 | gear swaps in one frame; strip drops dark as revs fall below the alert start |
| Braking | Pod turns red, red text blinks; brake bar shows ABS cut in red | items 11, 16 | pod tint from `normalized_ai_brake_difference`, steady, never blinking |
| Drift / lateral G | Countersteer and ASM telltales go solid red | items 22, 23; picture 2 | SLIDE telltale from body slip β |
| Reverse / neutral | Not pictured | unconfirmed | `R` in `warning`, `N` at full ink, as the hood dash |
| MFD page change | Left/right buttons step pages; dots move | manual race/04 | page content cross-slides 1 page width on the `default` spring (237 ms); the title and dots change on the same frame; never auto-pages during the limiter |
| Shut-down / pause | Packet flags `Paused`, `LoadingOrProcessing` | packet | the host hides the dash on a stale stream |

## 4. The maths
No row in "Real geometry and maths". Values for the unit tests (all **Computed**):
- **Dial angle:** θ(v) = θ0 + 276° x clamp(v / v_end, 0, 1), θ0 = 222° clockwise from 12 o'clock (gap 84° centred on 6 o'clock). 67 mph on 200 → 92.5° past θ0.
- **Numeral pitch:** 276° / n: 200 mph by 20 → 27.6°; 280 km/h by 40 → 39.4°; 320 km/h by 40 → 34.5°; tach 10 → 27.6°, 8 → 34.5°.
- **Ring arc length** at the fill's mid-radius 235.5 px: 2π x 235.5 x 276/360 = **1134 px**.
- **Speedo end without `CalculatedMaxSpeed`:** v_top = max over learned gears of (speed/rpm)_g x max_rpm (the catalog's live `[f32; 10]` table), end = step x ceil(1.05 v_top / step), step 40 km/h or 20 mph. Example: 0.0095 m/s per rpm x 8000 = 76 m/s = 273.6 km/h → **320 km/h**, 170.0 mph → **180 mph**. Until a gear is learned, use a table by `car_class` (MODEL, decoded, offset confirmed at check C); the end never shrinks for the same `car_ordinal`.
- **Tach end** = ceil(max_rpm / 1000) x 1000; red band from `shift_rpm` (0.97 x max_rpm) to the end.
- **Alert progress** (GT7's `MinAlertRPM` to `MaxAlertRPM`): lo = 0.93 x shift_rpm, hi = shift_rpm, f = clamp((rpm - lo)/(hi - lo), 0, 1). Max 8000 → shift 7760, lo 7216.8: 7000 → 0, 7300 → 0.153, 7500 → 0.521, 7760 → 1.
- **Boost sub-gauge:** ×100 kPa = psi x 6.894757 / 100; 14.7 psi → 1.014; the gauge's -1 to 2 spans -14.50 to 29.01 psi.
- **Units:** 1 m/s = 2.236936 mph = 3.6 km/h. Torque fallback 300 kW at 7000 rpm → 409.3 N·m. β = atan2(v_x, v_z).
- **Fit:** the meter is 1756 x 724. Cockpit envelope 1440 x 560: uniform scale min(0.820, 0.773) = **0.773** (gear cap 63 px). Hood envelope 1760 x 400: uniform scale **0.552** (gear cap 45 px), too small, so the hood needs a re-arranged layout (section 9, Q3).

## 5. Telemetry mapping
| Visual part | Input | Status | Transform |
|---|---|---|---|
| Speed fill, numerals, end | `speed`, learned gear table | verified, derived | section 4; tabular digits with hysteresis |
| Speed digits, unit | `speed`, Signals `unit` | verified | m/s → mph or km/h |
| Tach fill, numerals, red band | `rpm`, `max_rpm`, `shift_rpm` | verified | fill white below lo, `shift` from lo |
| Tick strip lit length, strobe | `rpm`, `shift_rpm` | verified | f from section 4; strobe at the shift point |
| Gear | `gear` | verified | `R`, `N`, 1 to 10+ |
| Suggested-gear box | `gear`, `rpm` | derived | gear + 1 at the shift point (as the hood dash), dark slot otherwise |
| Steering dot | `steer` | verified | −127..127 → ±rail |
| Brake, throttle bars | `brake`, `throttle` | verified | 0..1 fill |
| Red share of the bars | `tyre_slip_ratio` x4, `drivetrain` | decoded, offset confirmed at check C | MODEL: front lock under brake, driven-wheel spin under throttle |
| Boost sub-gauge | `boost` | verified | ×100 kPa; shown once the car has ever exceeded +0.1 bar this session |
| Fuel semicircle | `fuel` | decoded, offset confirmed at check C | 0..1 → E..F; hidden while it never changes (free roam often sends 1) |
| Odometer box | `race_progress` (distance) | decoded, offset confirmed at check C | metres → km or miles, 1 decimal; fallback ∫ speed dt |
| Handbrake icon | `handbrake` | decoded, offset confirmed at check C | lit above 0.1 |
| Pod red tint | `driving_line` (AI brake difference) | decoded, offset confirmed at check C | steady tint while it says brake |
| Tyre pills, frames | `tyre_combined_slip`, `tyre_temp` x4 | decoded, offset confirmed at check C | pills by slip, frames redden off-band; fallback load from G |
| Surface water bar | `puddle` x4 | decoded, offset confirmed at check C | mean of four wheels |
| Telltales | see below | mixed | section 5 replacements |
| MFD pages | see below | mixed | section 5 replacements |

**What the game cannot send** (★ recommended). Lights, assists, other cars, the map, weather and the driver's in-race settings are absent from the 88 fields.
- **Blindside half-rings** (other cars). ★ **Kerb half-rings:** the side's rings light while that side's wheels are on a rumble strip (`rumble_strip`, decoded, offset confirmed at check C), keeping position and "something beside you". Second: rings fill with lateral G on the outside of the turn.
- **Headlight icon.** ★ **Drivetrain glyph** (FWD, RWD, AWD from `drivetrain`, decoded) in its place, lit when the driven axle slips. Second: cylinder count (`cylinders`) as a static label.
- **Six assist telltales.** ★ **Grip telltales in GT7's three-circle rows:** left LOCK (front slip ratio under brake), HBK (handbrake), KERB; right SPIN (driven slip under throttle), SLIDE (β over 8°), LIM (limiter); grey quiet, white armed, solid red disc when engaged, as GT7. LOCK and SPIN are MODEL. Second: fewer circles, two per side.
- **MFD Track Map.** ★ **TRAIL page:** the last 60 s of `position` x/z (decoded, offset confirmed at check C) drawn as GT7's course line, car-centred and heading-up with GT7's crosshair, the car a red arrow. It is a trace of where the car has been, not a map, so it does not tread on `AmgMbuxTrackPace`. Second: a G trace.
- **MFD Radar.** ★ **G-G page in the radar's own rings:** rings at 0.5, 1.0 and 1.5 g with the crosshair, the felt-force dot (−acceleration) as the red car pill, a 500 ms trail. Verified data.
- **MFD TCS (blue arc).** ★ **SLIP page:** the same blue arc LOW to HIGH showing driven-axle slip ratio, the big squared digit the peak of the last 2 s ×10 (MODEL). Second: body slip β in degrees.
- **MFD Torque Distribution (yellow arc).** ★ **POWER page:** the same yellow arc for power as a share of the session peak, `412 kW : 520 N·m` in GT7's `35:65` style (`power` verified, `torque` decoded with the formula fallback, unit from `power_unit`).
- **MFD Brake Balance.** ★ **BRAKE page:** an observed lock-bias slider, which axle reaches slip −0.15 first under braking (MODEL), labelled as observed, never as a setting.
- **MFD Fuel Map and laps estimate.** ★ **FUEL page:** fuel level and fuel per km from `fuel` and distance (derived, MODEL once it has 1 km of data); no laps-left estimate the game does not give. Hidden when fuel never changes.
- **MFD Weather Radar.** ★ **SURFACE page:** four wheel cells for puddle, surface rumble and kerb (decoded, offset confirmed at check C).
- **MFD Session Best.** ★ **LAP page in GT7's table:** current, last and best lap, lap number and position (`race_progress`, decoded, offset confirmed at check C); shown only when lap number > 0. Second (free roam): 0 to 100 km/h and 100 to 0 timers from speed and timestamp in the same LAST/BEST rows.
- **Paging input.** GT7 pages with the D-pad; FH6 sends no button presses. ★ An app key or wheel button, if `AppConfig` gets one, else `config.extra` key `Gt7ModularTripodPage` sets the page and events may jump to one (LOCK at heavy braking jumps to BRAKE once per 5 s). Open question Q2.

## 6. Edge cases
- **Max rpm 0 or under 1000:** tach shows ring and numerals 0 to 8 dark, no fill, no alert, strip dark, no suggestion.
- **Idle near max:** f uses lo = 0.93 x shift, so the strip lights only near the top; if idle ≥ lo, hold the strip dark until rpm rises 2% above idle.
- **12,000+ rpm:** 12 to 20 numerals at 23° to 13.8°; above 12 show every 2000. **Diesels at 4,500:** 5 numerals at 55°, fine.
- **EVs:** no idle, one gear; tach still follows max_rpm; no boost sub-gauge; suggestion off if `cylinders` reads 0 (that 0 means electric is unconfirmed, step 1 checks).
- **Reverse, neutral, gear above 10:** as the hood dash; speed fill uses |v|.
- **mph, km/h, hp, kW:** speedo numerals and end recomputed when the unit changes; POWER page follows `power_unit`.
- **Limiter bounce (about 50 rpm a frame):** 120 rpm hysteresis on the alert start and the suggestion; the tach fill stays red through the bounce.
- **Spikes, crashes, airborne:** G-G dot clamped at 2 g; trail paused while airborne (four wheels near full droop).
- **Stale or paused stream:** the host hides the dash; the MFD remembers its page.
- **Palette extremes and random palettes:** page accents come from `accent` and `secondary`, so a palette with near-equal hues still separates them by lightness; the alert stays `shift`, red stays `warning`.
- **Font swap:** the user's display font replaces speed, gear and MFD numerals; dial numerals keep their light role so the rings do not crowd.
- **Cockpit and hood:** both listed; see section 4 fit and Q3.
- **Reduced flash:** strip breathes at 2 Hz; pod tint and telltales never flash (GT7 blinks its brake text and nitro; this dash does not).
- **Colour-only cues:** telltales carry letters; alert also shows by the strip lighting at all (dark to lit), not only by hue; kerb rings by side.

## 7. Signature moments
**Limiter / shift strobe** (only the shift strip strobes, 10 Hz at 50%, 2 Hz breath in gentle mode):
1. ★ **GT7's dark-to-red strip:** the strip is dark all the way to the alert start, then fills red from the left as the revs climb (f from section 4) while the tach's fill turns `shift`; at the shift point the strip strobes. It is GT7's own behaviour (point 20) and unlike either sibling, whose strips run white from idle.
2. **Mirror fill:** the strip fills from both ends to the centre over the alert range, as the Race Dash family's outside-in fill, landing over the gear at the shift point. Family-true, less GT7.
3. **Ring wipe:** at the shift point the tach's red band sweeps once from the red zone start to the end (150 ms), then the strip strobes. Ties the dial to the strip.

**Gear change:**
1. ★ **Slot hand-off:** the red suggested box empties into a dark slot as the new gear lands, the gear digit swaps in one frame, and the strip drops dark (revs fall under the alert start), so the whole meter goes calm in one beat.
2. **Fill settle:** the tach fill falls to the new rpm on a slightly underdamped spring (ζ 0.8) so the drop reads as a physical sweep.
3. **Dot step:** the page dots tick once at a gear change on the POWER page only, showing the new gear's power share. Small and optional.

## 8. What it needs from the 4K library
- **Kit made for this dash:** none. **Cited:** PREBUILD.md on the PR #18 branch says "Gt7ModularTripod (translucent panels, thin lines) has no hardware", and `kits.rs` has no entry.
- **Shared parts to reuse (on main, `assets/clusters/gt7_hood_pro/`):** the red enamel suggested-gear tile `suggest_0..2.png` (110 x 102 at three azimuths; GT7's box here is 87 x 72, so scale 0.79 or re-render); the hood recipe's materials (black glass, black chrome, smoked LED lens) in `tools/asset-forge/src/recipes/gt7_hood_pro.rs`; the forged-carbon master (seed 73101) only if the tyre diagram gets a car chip. The plate (1760 x 240) is layout-bound and not reusable.
- **Race Dash rule:** materials serve realism only (anti-glare matrix, lens caps, carbon); GT7 has no housing, so the material work lands on the translucent panels, the dial rings and the strip.
- **Layout-dependent (not gaps):** the pod's glass slab at its board size, the MFD field, the bars' brackets.

LIBRARY GAP: a seamless 4096 px smoked anti-glare micro-matrix texture for GT7's translucent pod and MFD panels, so they read as tinted display glass at glance scale and not as flat grey; ComfyUI SDXL, then sampled into a Blender glass swatch.

LIBRARY GAP: a dial ring sprite at Ø486 px 4K (2 px per px master), a satin dark track 5 px wide with a fine machined outer lip, three light azimuths (−110°, −135°, −160°), so both dials and the 1134 px fill track are rendered hardware under the vector fill; Blender hero.

LIBRARY GAP: a circled telltale icon set (LOCK, SPIN, SLIDE, HBK, KERB, LIM, drivetrain FWD/RWD/AWD, handbrake, fuel pump, turbo) drawn in GT7's thin-ring style, SVG to the kit's icon atlas with on, off and engaged states; Penpot.

LIBRARY GAP: one smoked LED lens cap sprite (24 x 32 px, three azimuths) for the tick strip, the same gap `Gt7CockpitPro` lists; one sprite serves both; Blender with the hood recipe's lens material.

## 9. Departures and open questions for the board
1. **No needle.** GT7 fills the ring (point 3); the catalog says "thin white scale". Keep GT7's fill; the board confirms after step 1's video check.
2. **Paging input.** FH6 has no D-pad events. Choose between an app key or wheel button (needs an `AppConfig` field, a coordinator ask), a fixed page from `config.extra`, or event jumps. Recommendation: config page plus event jumps, rate-limited.
3. **Hood layout.** Uniform scale gives a 45 px gear. Proposal: in the hood view the dials shrink to about Ø365 and rise level with the pod, the MFD sits under the pod (pod 200 + MFD 160 = 360 px of 400), the tyre block drops. The catalog's old "satellites at ±700 px" note is from the dropped capsule concept and should not be used.
4. **Strip behaviour differs from `Gt7HoodPro`.** This dash keeps GT7's dark-until-alert strip (point 20). The hood dash should hear of the finding; whether it changes is the lead's call.
5. **Accent colours.** GT7 uses a different accent per page (blue, yellow, green tag). The family wants one accent: map adjustable pages to `accent`, the BEST tag to `secondary`, and keep red for alerts. The Race Dash `shift` default is purple (`#B27CFF`), GT7's alert is red-pink: the board picks per palette.
6. **No housing.** The family language says "a machined housing carries a top LED bar"; TJX's override says no backing panel. The override wins; the strip's lens caps and the panel glass carry the materials.
7. **Arrows at the pod corners** (point 13) unconfirmed: draw nothing until step 1 identifies them.
8. **Tyre block:** keep (decoded tyre temps and slip, with fallbacks) or drop for width in the cockpit envelope.
9. **Customisable without losing the look** (TJS, "you can change for example needle color etc."): ring fill colour → `ink` (default warm white `#F9F6F1`); alert colour of strip and tach → `shift` (default GT7 red-pink `#E0405A`); page accents → `accent` and `secondary` (defaults blue `#2E8BDA`, green `#2EA043`); suggested box → `warning` (default `#E8090E`); panel opacity → `config.extra` `Gt7ModularTripodPanel` (default 0.40); numerals → the user's display font (default Michroma and Orbitron as the hood dash); speed unit and power unit → `AppConfig`; start page → `Gt7ModularTripodPage` (default TRAIL, GT7's Track Map slot).
10. **Catalog corrections for the lead:** the brief's "thin white scale" should read "thin scale with a thick white fill band, no needle"; "red arc from the shift zone" is right, and the whole tach fill also turns red in the alert range; the old "Hood [4]: satellites move to ±700 px at 6° yaw" line belongs to the dropped concept.

## 10. Sources
**Polyphony Digital, GT7 online manual (read in the PC's browser)**
- The Race Screen: https://www.gran-turismo.com/gb/gt7/manual/race/02
- The Multi-Function Display: https://www.gran-turismo.com/gb/gt7/manual/race/04
- Racing Views: https://www.gran-turismo.com/gb/gt7/manual/race/03
- Display Settings (no meter options found): https://www.gran-turismo.com/gb/gt7/manual/drivingoption/05
- Pictures: the nine image URLs in section 2

**GT7 packet decode**
- PDTools `SimulatorPacket.cs` (read from GitHub raw): https://github.com/Nenkai/PDTools/blob/master/PDTools.SimulatorInterface/SimulatorPacket.cs

**Community**
- GTPlanet, MFD pages and the floating MFD, April 2026: https://www.gtplanet.net/forum/threads/suggestion-request-qol-changes-improvements-to-gt7-psvr2-mfd-hud.437093/

**Repo**
- `crates/fh6-clusters/src/clusters/gt7_hood_pro/` (RESEARCH.md, HANDOVER.md), `gt7_cockpit_pro/RESEARCH.md`, `assets/clusters/gt7_hood_pro/ASSETS.md`, `docs/design/families/race-dash.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/tokens.rs` (envelopes), PR #18 branch `program/phases/07-cluster-factory/PREBUILD.md` and `tools/asset-forge/src/prebuild/kits.rs`.

## 11. Step 1 finished ahead (orch-motorsport, 2026-12-01)

Done ahead of the dash's own thread so it can start at Penpot, assets and code. Labels as above: **Cited** (read on 2026-12-01 from the source named), **Computed** (measured or worked out here, numbers shown), **Our reading** (a proposal, open to the direction check). Nothing outside this section changed; where this section and sections 1 to 9 differ, this section wins.

### 11.1 How the facts were checked
- The GT7 manual pages are drawn by script, so a plain fetch returns an empty shell. Their text and picture list come from the page's own content API: `https://www.gran-turismo.com/gb/gt7/api/manual/?u=/race/02` (and `/race/03`, `/race/04`). Read on 2026-12-01.
- PDTools `SimulatorPacket.cs` was read again from GitHub raw on 2026-12-01.
- Measurements were taken by sampling pixels of the 1920 x 1080 Normal View picture (ref_02) and the 1920 x 800 MFD pictures (ref_03, ref_04, ref_10, ref_12), not from a browser screenshot. The MFD pictures show the meter 1.436 times larger than the Normal View (pod width 570 px against 397 px), so 1 px there is 1.393 px at 4K; 1 px of ref_02 is 2 px at 4K. Edges were taken at half brightness. Every 4K size below carries about ±4 px unless it says otherwise.

### 11.2 Checks and corrections
| Point | Was | Now | Label |
|---|---|---|---|
| Normal View is the full meter | as section 1 | confirmed: the manual says its race screen picture shows everything Normal view can show | Cited, race/02 |
| Braking suggestion | pod turns red | confirmed: red text blinks and "the meter panel will turn red" | Cited, race/02 item 11 |
| Item 13 (steering dot and strip) | strip not named by the manual | the manual names the tick strip the **shift indicator**: it sits below the steering dot and lights when the revs get close to the red zone. This is the source for "dark until the alert" | Cited, race/02 item 13 |
| Item 12 | not listed | a time-trial delta above the strip, blue with a minus when faster, red with a plus when slower. Not part of this dash (no lap context in free roam) | Cited, race/02 |
| Blindside half-rings | as section 1 | confirmed: red semicircles either side, lit by how close other cars are | Cited, race/02 item 14 |
| Brake and throttle bars | as section 1 | confirmed: white bar for pressure or throttle, red for the share ABS or traction control takes away | Cited, items 16 and 19 |
| Tyre block | car outline, pills, initials | more: the four tyre frames redden as the tyres heat, and the tyre icons turn from white to red as they wear | Cited, item 20 |
| Telltales | as section 1 | confirmed: left ABS, auto-drive brakes, auto-drive steering; right traction control, stability management, countersteer; grey off, white on, red engaged | Cited, items 22 and 23 |
| Suggested-gear box | "gear + 1 at the shift point (as the hood dash)" (section 5) | **wrong.** PDTools documents `SuggestedGear` as the gear to **downshift** to, with 15 meaning none. Every picture agrees: gear 2 box 1 (ref_02), 4 box 2 (ref_01, ref_05), 5 box 4 (ref_04), 3 box 2 (ref_12); box dark when none (ref_03, ref_10). The box is a braking downshift hint, not a shift light | Cited (PDTools), Computed (pictures) |
| Dial sweep | 276°, gap 84° (from the numerals) | **270° ±3°, gap 90°**, from the ends of the ring itself: both ring ends sit 44.6° either side of straight down in ref_02 (dx ±81.5, dy 82.5 px from the centre). The 67 mph fill end lands at 315.5° clockwise from 12 o'clock, which a 270° scale predicts (315.2°). This is the kit's symmetric 270° face (0 at 7:30, full at 4:30) | Computed |
| Dial size and centres | Ø486, centres ±634, 351 px below the pod top | **Ø481 ±5**, centres **±627 ±4** from the pod's divider, **378 px** below the strip's top at its centre (352 below the strip's ends; both sources agree once the reference line is named) | Computed (ref_02 and ref_03 agree within 2 px) |
| Fill band and track | fill 15 px over a 5 px track | fill **12 to 13 px**, its outer edge on the ring's outer edge. The unfilled rest is **the same width** in dark translucent grey with a thin light scale line (about 2 px) near its inner edge, so the ring reads as one band that is white up to the value and dark after it | Computed (ref_02 left edge 528.5 to 535 px; ref_03 339 to 347 px) |
| Tick strip count | about 100 | **about 80** (pitch 4.95 px in ref_02 and 7.1 px in ref_03 over 397 and 570 px: 81 ±2) | Computed |
| Tick strip shape | arc on the pod's top edge | confirmed, and the ticks keep **one length** along the arc (both their tops and bottoms curve); sagitta 25 px at 4K | Computed |
| Strip colours | red only | **two colours.** Red `#E63152` over 57 to 59% (ref_03, ref_04); light lilac-pink `#E6A6E2` over about 86% (ref_10) and 97% (ref_12). The tach fill is red in all four. Our reading: the run turns lilac as it nears full (GT7's "shift now" stage, or one phase of the limiter blink). The thread confirms with a video before the board | Computed, Our reading |
| Tach alert colours | strip red, fill red | the tach fill in the alert is a light coral red (about `#F17478` over the scene); the red zone band at the end stays a deeper red over it (ref_03, ref_10, ref_12) | Computed (JPEG) |
| MFD page dots | five, six, eight | five (ref_03, ref_05, ref_12), six (ref_02, ref_10), **seven** (ref_04, not eight) | Computed |
| MFD title wording | Track Map | both "Track Map" (ref_02) and "Course Map" (ref_01, ref_12) appear | Computed |
| Brake Balance page accent | not seen | a crimson arc FRONT to REAR with a white marker at its centre and a big outlined value box (ref_10). So the adjustable pages use blue (TCS), yellow (torque) and crimson (brake) | Computed |
| Fuel map page | as section 5 | adds a laps-left estimate under the meter; needs a fully customisable computer | Cited, race/04 |
| Weather radar page | as section 5 | six rain colours from light blue to pink; up and down zoom | Cited, race/04 |
| Corner arrows (section 1 point 13) | unconfirmed | still not named in the manual's item list. Draw nothing | Cited (absence) |
| `drivetrain` status (section 5) | decoded | **verified**: AGENTS.md directive 1 lists drivetrain among the fields the golden packets cover | Cited, AGENTS.md |
| PDTools fields | as section 1 | confirmed word for word: `MinAlertRPM`, `MaxAlertRPM`, `CalculatedMaxSpeed`, `TurboBoost` (2.0 = 1 x 100 kPa), flags `HasTurbo`, `RevLimiterBlinkAlertActive`, `HandBrakeActive`, `LightsActive` | Cited |

Better sources: none found. A web search on 2026-12-01 turned up no official or press picture of the Normal View meter above 1920 px. The manual's pictures stay the reference. Only a 4K PS5 capture would be sharper, and that needs TJX.

### 11.3 Photos added
Row 10 of `SOURCES.md` was a page. Its five picture URLs came from the content API, and the pictures were saved with curl into the references folder on D:. Hashes are in `FETCHED.md`, pass 3.
- `ref_10_mfd_page_brake_balance.jpg` (`i1z17KrHkvJPe8c`, 268121 bytes)
- `ref_11_mfd_page_fuel_map.jpg` (`i18p98urOj1X4b`, 235229 bytes)
- `ref_12_mfd_page_track_map.jpg` (`i1IOPyUMsWrxNdH`, 300412 bytes)
- `ref_13_mfd_page_weather_radar.jpg` (`i1TvIh5E3rdNSdB`, 255309 bytes)
- `ref_14_mfd_page_session_best_car_record.jpg` (`i1TfTSwn7LjFiG`, 255691 bytes)

They are copyrighted and stay out of git. `SOURCES.md` was not edited. The coordinator may add rows 10a to 10e with these URLs.

### 11.4 The real meter measured (4K, Computed)
Frame: x = 0 on the pod's divider (the screen's centre line), y = 0 at the top of the tick strip at its centre, y down. Sizes are 4K px.

| Part | Position | Size |
|---|---|---|
| Steering dot | (0, -21), slides left and right; a small grey centre mark at (0, -21) | dot Ø10 |
| Tick strip | arc from x -397 to +397; top y 0 at the centre and 25 at the ends | about 80 ticks, pitch 9.9, tick 5.5 wide and 26 long |
| Pod | top edge follows the strip, x ±397; short vertical sides from y 25 to 111; chamfers to a flat bottom at y 190, x ±306 | 794 top, 613 bottom, 190 tall at the centre |
| Blindside half-rings | inside each pod end, centred near (±330, 110) | 3 concentric arcs, outer Ø about 90 |
| Speed digits | right edge x -36, cap from y 72 to 121 | cap 50 |
| Unit label (`km/h`, `mph`) | centred x -75, y 160 | cap 16 |
| Divider | x 0, y 46 to 174 | 2 wide |
| Gear | x +36 to +145, cap from y 69 to 152 | cap 83 |
| Suggested-gear box | x +174 to +259, y 66 to 133 | 85 x 67, corner radius about 8 |
| `MT` / `AT` tag | centred (+217, 159) | cap 16 |
| Dials | centres (±627, 378) | outer Ø481; band 12.5; numerals cap 16 ±3 on a circle of radius about 194; unit line at (dial x, 250), 128 above the centre |
| Fuel semicircle (speedo) | centre (-627, 434), opening down; E and F at its ends | outer Ø160, band 6 |
| Odometer box | centred x -627, y 488 to 529 | 188 x 41, digits cap 22 |
| Handbrake icon (speedo) | (-539, 313) | dark disc Ø50, icon about 40 |
| Light icon (tach) | (+539, 313) | icon about 40 |
| Boost sub-gauge (tach) | centre (+627, 430) | ring Ø160, 270°, -1 to 2, `x100 kPa` lower right |
| MFD buttons | (±275, 236) | Ø40, white triangles |
| MFD title | centred (0, 236) | cap 26 |
| MFD page field | x ±215, y 290 to 640; no panel behind it in ref_02, the page floats on the scene | 430 x 350 |
| Page dots | y 670, centred on x 0 | pitch 68; current Ø16 white, others Ø10 dark grey |
| Brake bracket and bar | bracket x -372 to -318, y 289 to 474 with ticks at top, middle and bottom; bar inside | bracket 54 x 185; bar 24 x 144 |
| Throttle bracket and bar | mirror, x +318 to +372 | same |
| Bar icons | under each bar at y 498 | about Ø30 |
| Telltales | y 648; x = dial centre - 88, 0, + 88 | Ø60 rings |
| Tyre block | car outline centred (-1053, 572); pill columns at x -1137 and -969; fronts y 482 to 556, rears 588 to 662; initials at y 472 and 674 | car 90 x 148; pills 26 x 74 |
| Water bar | bracket x -1272 to -1218, y 482 to 664; icon at (-1298, 572) | bracket 54 x 182 |
| Extent | x -1298 to +867, y -26 to +684 | 2165 x 710 with the tyre block; 1734 x 710 without it |

### 11.5 Five-golden inspection (Read at golden size, findings and yes/no)
| Golden | What this dash must match or beat | Match planned |
|---|---|---|
| `Gt7HoodPro_hood_01` to `04` | Match its tabular speed and gear pair with the thin divider and the unit under the speed, and its true-black off pixels. Do **not** copy its faults: the 95-lens bar reads as one dark slab until the limiter (here the 80 unlit ticks must read as distinct grey ticks at low contrast, then light red and lilac); its car chip is a dark mottled carbon shape (here GT7's light outline car with white tyre pills, drawn as vectors); its BOOST arc has no scale (here the sub-gauge carries -1, 0, 1, 2 and `x100 kPa`); its suggestion tile shows an upshift (here the box is GT7's downshift hint, 11.2) | yes |
| `BoschDdu_02_mid_cruise` | Match its strict grid, tabular figures that never jitter, and short caps labels over the data. Beat it on restraint: no glow round the gear, no blue bloom; GT7 is white and grey with red only for alerts | yes |
| `LiquidGlass_02_mid_cruise` | Match how its rev ribbon keeps the unlit track visible as quiet geometry, so the scale reads before it fills. Nothing else carries over (GT7 has no glass optics) | yes |
| `PorscheAnalog_02_mid_cruise` | Match its numeral legibility on round dials: its numerals are about twice GT7's 16 px. GT7's own 16 px numerals at a 0.79 scale are 13 px, too small at the glance distance, so the board enlarges them (11.7). Its look is not a target: TJX rejected the merged PorscheAnalog on 2026-12-01 | yes, for legibility only |
| `RetroCyber_02_mid_cruise` | Match its unlit segments shown at low contrast, so the strip and the dial bands show their full range at idle | yes |

### 11.6 Honest MFD pages
Verified fields (AGENTS.md directive 1, the 20 golden packets): race flag, timestamp, the three rpms, acceleration, velocity, car ordinal, drivetrain, speed, power, boost, throttle, brake, gear, steer. Every other field is decoded but unverified until checked against the real game, so it needs a fallback from verified fields.

| GT7 slot (accent) | Our page | Primary data | Status | Fallback |
|---|---|---|---|---|
| Course Map (white line) | TRAIL: last 60 s of path, car-centred, heading up, GT7's crosshair, car a red arrow | `position` x/z | unverified | dead reckoning from verified fields only: heading rate ω = g_lat / v (v > 3 m/s), step = speed x dt |
| Radar (white rings) | G-G: rings at 0.5, 1.0, 1.5 g, felt-force dot as the red pill, 500 ms trail | `g_lat`, `g_long` | verified | none needed (`common::gball::GBall` holds the maths) |
| Torque Distribution (yellow arc) | POWER: arc for power as a share of the session peak, `kW : N·m` in GT7's `35:65` style | `power`, `boost`; `torque` | power and boost verified; torque unverified | torque = power / ω_engine from verified rpm (guard rpm > 500) |
| TCS (blue arc) | SLIP: arc LOW to HIGH for body slip β, the big digit the 2 s peak in degrees | `velocity` x/z | verified | none; driven-wheel slip ratio (unverified) may replace β only after check C |
| Session Best (table) | TIMERS in free roam: 0-100 km/h and 100-0 km/h, LAST and BEST rows; LAP table only when `lap_number` > 0 and changes | `speed`, `timestamp`; lap fields | timers verified; lap fields unverified | timers are the default; never a `---` row (DESIGN_BAR §4) |
| Brake Balance (crimson) | not shown | no data | none | none: the game sends no bias |
| Fuel Map | FUEL, hidden by default | `fuel`, distance | unverified | hidden while `fuel` never changes or is at least 0.995 |
| Weather Radar | not shown | no data | none | none |

Five pages by default, which is GT7's smallest count (five dots). Paging stays open question 9.2.

Other parts with unverified data and their fallbacks: handbrake icon (`handbrake`, unverified; off when unsure); fuel semicircle and odometer (`fuel`, `distance_traveled`, unverified; odometer falls back to ∫ speed dt per car ordinal); tyre frames and pills (`tyre_temp`, `tyre_combined_slip`, unverified; the cockpit and hood layouts below drop the tyre block); red share of the bars (`tyre_slip_ratio`, unverified; fallback none, bars stay white); pod red tint (`driving_line`, unverified; fallback none, the pod stays grey); kerb half-rings (`rumble_strip`, unverified; fallback lateral G on the outside ring). The suggested-gear box: our reading is a downshift hint from verified fields only: while braking over 0.3, show the lowest gear whose rpm after the shift stays under 0.9 x shift rpm, from the learned speed-to-rpm table (section 4); dark otherwise.

### 11.7 Board spec numbers
Both layouts keep GT7's arrangement and proportions. Coordinates are envelope pixels from the top-left. Type sizes are GT7's times the scale, except where a size is raised for legibility (marked "raised"; the board can drop it back).

**Cockpit envelope 1440 x 560.** Scale s = 0.79 (fits the 1734 x 704 meter without the tyre block, y -26 to 678, into 1440 x 560: 1370 x 556). Envelope x = 720 + 0.79 x, y = 0.79 (y + 26). The tyre block and water bar are left out: they do not fit, and their data is unverified.

| Part | Position | Size |
|---|---|---|
| Steering dot | (720, 4) | Ø8 |
| Tick strip | x 406 to 1034; top y 21 at the centre, 40 at the ends | 80 ticks, pitch 7.9, 4.3 x 20.5 |
| Pod | top x 406 to 1034; sides y 40 to 108; bottom y 171, x 478 to 962 | 628 x 150 |
| Speed | right edge x 692, baseline y 116 | cap 40 |
| Gear | x 748 to 835, baseline y 141 | cap 66 |
| Suggested box | x 857 to 925, y 73 to 126 | 68 x 53 |
| Unit and `MT` tags | y 147, centres x 661 and 891 | cap 16 (raised from 13) |
| Divider | x 720, y 57 to 158 | 2 |
| Dials | centres (225, 319) and (1215, 319); numeral circle radius 153; unit line y 218 | Ø380, band 10, numerals cap 20 (raised from 13), unit line cap 14 |
| Fuel semicircle, odometer | centre (225, 363); box x 151 to 299, y 406 to 438 | Ø126; 148 x 32, digits cap 18 |
| Boost sub-gauge | centre (1215, 360) | Ø126 |
| Handbrake / drivetrain icons | (295, 268) and (1145, 268) | Ø36 |
| MFD buttons and title | (503, 207), (937, 207); title at (720, 207) | Ø32; title cap 21 |
| MFD page field | x 550 to 890, y 250 to 526 | 340 x 276 |
| Page dots | y 550, centred x 720 | pitch 54; Ø13 current, Ø8 others |
| Brake / throttle brackets | x 426 to 469 and 971 to 1014, y 249 to 395 | 43 x 146; bars 19 x 114 |
| Telltales | y 532; x 155, 225, 295 and 1145, 1215, 1285 | Ø47 |
| Logo zone | speedometer face between its unit line (y 218) and the fuel arc (top y 300), centred (225, 262) | 100 x 30 |

**Hood envelope 1760 x 400.** A uniform scale would be 0.55 (gear cap 46), too small. Re-arranged instead (Our reading): the pod at full GT7 size, the dials beside it, and a compact one-row MFD under the pod. Centre x 880.

| Part | Position | Size |
|---|---|---|
| Steering dot | (880, 5) | Ø10 |
| Tick strip | x 483 to 1277; top y 26 at the centre, 51 at the ends | 80 ticks, pitch 9.9, 5.5 x 26 |
| Pod | top x 483 to 1277; sides y 51 to 137; bottom y 216, x 574 to 1186 | 794 x 190 |
| Speed | right edge x 844, baseline y 147 | cap 50 |
| Gear | x 916 to 1025, baseline y 178 | cap 83 |
| Suggested box | x 1054 to 1139, y 92 to 159 | 85 x 67 |
| Unit and `MT` tags | y 186, centres x 805 and 1097 | cap 16 |
| Dials | centres (273, 200) and (1487, 200); numeral circle radius 145; unit line y 104 | Ø360, band 10, numerals cap 18 (raised from 12) |
| Fuel semicircle, odometer | centre (273, 242); box x 203 to 343, y 282 to 313 | Ø120; 140 x 31 |
| Boost sub-gauge | centre (1487, 239) | Ø120 |
| MFD buttons and title | (605, 240), (1155, 240); title at (880, 240) | Ø40; cap 24 |
| MFD page strip | x 650 to 1110, y 262 to 372; each page drawn in a short form (a flat arc, a small G-G, the trail line) | 460 x 110 |
| Page dots | y 388, centred x 880 | pitch 68; Ø16 and Ø10 |
| Brake / throttle brackets | x 590 to 632 and 1128 to 1170, y 262 to 382 | 42 x 120; bars 20 x 100 |
| Telltales | columns at x 46 and 1714, y 140, 200, 260 | Ø48 |
| Handbrake / drivetrain icons | (339, 152) and (1421, 152) | Ø32 |
| Logo zone | speedometer face between its unit line (y 104) and the fuel arc (top y 182), centred (273, 143) | 90 x 30 |

Checks: no part leaves either envelope; the closest edges are the cockpit dials (x 35 and 1405, y 509) and the hood telltales (x 22 and 1738). A 4-digit power figure (`1000 kW : 1500 N·m`) fits the cockpit field at cap 21 (about 300 px wide in Michroma). Gear `10` fits the 109 px gear box at cap 83 in Orbitron 600 only if the two digits are set tight; the board checks it.

### 11.8 Kit and prebuild reuse gate
- `KPR1`: yes. There is no `assets/clusters/gt7_modular_tripod/` folder, so no prebuild manifest; section 8 already records that PREBUILD.md lists no kit for this dash.
- `KPR2`: yes. Mapping: dial bands and the boost and fuel rings are `fh6_kit::shape` arcs (`arc(center, radius, thickness, start, sweep, cap)`) at the kit's symmetric 270° (`common::ribbon::arch_270`); dial ticks `shape::TickRing`; the 80-tick strip `shape::SegmentedBar` bent on the arc, or a `TickRing` slice of radius 3711; fill motion `anim::Spring`; alert and suggestion thresholds `anim::Hysteresis`; limiter strobe `anim::StrobeClock` / `Strobe` with the reduced-flash breath; legibility under the dials `pool` (`MAX_POOLS` 6); pod and MFD panels as flat translucent fills, so no optics; logo `logo::CarLogo`. No fluid, particles or mesh.
- `KPR3`: yes. Reuse `common::gball::GBall` and `felt_force` (G-G page; its rings 0.5, 1.0, 1.5 g match), `common::label::{micro_label, logo_zone, metric}`, `common::speed::TabularSpeed`, `common::hero_gear::HeroGear` or `GearGlyph`, `common::race::{draw_fixed, DataTile}` for the timer rows, `common::race::{tc_condition, abs_condition}` for the grip telltales, `review.rs` states and sequence. `common::needle_dial::NeedleDial` does **not** fit (it draws a needle and a sapphire face; GT7 has neither); reuse only its `DialScale` ideas. `housing.rs`: GT7 has no housing, so `has_housing` false. The hood dash's `gt7_hood_pro/geom.rs` holds the strip and pod maths: lift what is shared into `common/` instead of copying (a coordinator ask, since another dash owns it).
- `KPR4`: yes for the plan. Shared on main: `assets/clusters/gt7_hood_pro/suggest_0..2.png` (red enamel tile, 110 x 102; GT7's box here is 85 x 67, so re-render at that size with the same recipe material rather than stretch), the hood recipe's materials in `tools/asset-forge/src/recipes/gt7_hood_pro.rs`, and the hero library (`hero/mat.rs`, `rig.rs`, `part.rs`). The hood plate is layout-bound: not reusable.
- `KPR5`: yes. The four LIBRARY GAP lines of section 8 stand, with two changes: the dial ring sprite is Ø481 with a 12.5 px band (not Ø486 and 5 px); the LED lens cap sprite is 5.5 x 26 px (80 of them, not about 100).
- `KPR6`, `KPR7`: NOT ASSESSED (closing checks).
- `KPR8`: NOT ASSESSED (no asset built yet). The hood dash's `suggest_*.png` were not re-inspected at 1:1 here.
- `KPR9`: NOT ASSESSED. The smoked anti-glare matrix prompt must name only the material, never a dial or gauge.

### 11.9 What the build thread can skip
- Fetching references: all 14 manual pictures are on D:, with hashes.
- Reading the manual's text again: section 11.2 holds every item that matters, checked against the content API.
- Measuring the Normal View meter: section 11.4.
- The five-golden inspection and the reuse gate's pre-Penpot lines (11.5, 11.8).
- Choosing the MFD pages and fallbacks (11.6).
- First board numbers for both envelopes (11.7).

### 11.10 What it still must do
- Watch one GT7 Normal View video (race start, a pull to the limiter, a heavy braking zone) to confirm three readings: when the strip turns lilac, whether it blinks at the limiter and how fast, and the start-up sweep. Until then, red from the alert start and lilac at the shift point.
- Ask the coordinator about paging input (open question 2) and about lifting the strip and pod maths from `gt7_hood_pro` into `common/`.
- Tell the `Gt7HoodPro` lead two findings: GT7's box is a downshift hint, and the strip has a lilac stage.
- Draw the Penpot board from 11.7 and check the raised type sizes, gear `10`, a 4-digit power figure and a square emblem in the logo zone.
- Build the assets (re-rendered suggest tile, ring sprite, lens cap, telltale icon set, anti-glare matrix), vet them at 1:1, then code, goldens on WSL lavapipe, dash gates, the closing review and the six-lead panel.
- Update this dash's row of `docs/TELEMETRY_USAGE_MATRIX.md` in the same commit as the code.
