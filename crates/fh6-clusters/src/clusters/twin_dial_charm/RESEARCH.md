# TwinDialCharm: research (step 1)

Written 2026-12-15 by the dash's thread (`Build TwinDialCharm dash`). Every fact carries a tag:
- **Cited** gives its URL.
- **Computed** shows the maths.
- **Our reading** is our interpretation.

Sources the fetch tools could not reach: bringatrailer.com (blocked) and manuals.autorepairshq.com (refused). Some facts below come from a search engine's excerpt of a page and are marked "(excerpt)". The working survey is `D:\FH6\dashes\twin_dial_charm\research\scout_2026-12-15.md`, and the photo URLs are in `D:\FH6\dashes\twin_dial_charm\references\SOURCES.md`.

## 0. Decision in one paragraph

TwinDialCharm is **TJX's twin-gauge layout built as a late-1980s German GT instrument cluster**, after the BMW E34 M5 "high" cluster of 1989–95, which the E32 7 Series shares.
- **Layout:** one shallow hooded binnacle. A speedometer on the left and a tachometer on the right, each a black transmitted-light film face with white print that glows BMW orange-red, with red M5 needles. A small fuel gauge sits outboard left and a small temperature gauge outboard right: TJX's "side arcs".
- **Centre page:** a dot-matrix check-control LCD in the same orange-red, enlarged into TJX's centre page.
- **Gear:** a gear field lit inside the tachometer face, after the Porsche 928 S4/GTS, the secondary reference. This is a departure: TJX's reference shows the gear on a PRNDS strip (§1 R2, R6).
- **Rev device:** the tachometer's own printed caution and red zones, lit from behind (§4), plus a period upshift arrow lamp at the gear field. The arrow's job changes from economy hint to shift point (§4.1, a departure).
- **Charm:** hangs in the notch between the two dial cowls, where a mirror charm hangs in a real cabin (§6).

It is TJX's reference "made much better": the same named parts, built as one real period instrument instead of a flat blue-cyan widget set.

## 1. TJX's reference, read part by part

`D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp`, 1400×1256, two states, nav above and menu below.

| # | Reference part | What it is (Our reading) | Kept as |
|---|---|---|---|
| R1 | Left round gauge, 0–280, digital "120 MPH" in its centre, a lane-and-car graphic in its lower part | speedometer with a digital speed | speedometer (left) with the digital speed in an LCD window under the hub |
| R2 | Right round gauge, 0–8 ×1000 rpm, big "4" over "RPM x 1000" in its centre; the cyan sweep ends at 4 | tachometer with a digital rpm readout (the "4" is rpm, not gear) | tachometer (right). The digital rpm is dropped, because the needle carries the rpm. The gear field moves into this face (928 S4 P2, departure) |
| R3 | Centre page: turn arrow and street text over a street map; or a menu list (Phone, Car Settings, Media, Navigation, Internet) | infotainment page | centre check-control LCD: TRAIL page (our own driven trail only) or COMPUTER page (honest on-board-computer list, §5) |
| R4 | Outboard thin arc, left: H..C with coolant icon | temperature | outboard left small gauge: FUEL (§5 says why the sides swap) |
| R5 | Outboard thin arc, right: H..C with fuel icon | fuel (the icon), though the scale is printed H..C | outboard right small gauge: TYRE TEMP C..H |
| R6 | P R N D S strip under the centre page, D lit | the reference's gear display | moved: the gear is a lit LCD digit in the tachometer's gear field. Reasons: a PRNDS strip shows an automatic the player may not drive (FH6 sends gears 0–10); the gear then sits where the rev zone ends (RL20); and the 928 lit its selector position in the tachometer's display field (P2) |
| R7 | Top telltale row (turn arrows, lamps, ABS, belt) | telltales | dropped: the packet carries none of them (no fake lamps, CATALOG.md honesty rule) |
| R8 | Cyan sweeps from 0 to the needle on both gauges | live sweep | dropped: period dials have a needle, not a filled sweep |

Departures and reasons:
- R4 and R5 swap sides. On the E34, fuel is outboard left and coolant outboard right (§2 C3). The reference prints H..C on both arcs, so its own labels are unclear.
- R6, R7 and R8 are dropped for the reasons in the table.

## 2. The real hardware

### 2.1 Primary: BMW E34 M5 "high" cluster (1989–95), E32 7 Series family

| # | Fact | Tag |
|---|---|---|
| C1 | "all E32 models have exactly the same instrument clusters as the E34 models"; a "High" specification with Check Control and a "Low" one without it | Cited: https://www.exx.se/maintenance/instrument_cluster_e34/index.shtml |
| C2 | M5: "speedometer is graded to 300 km/h, the tachometer to 8000 rpm, fuel gauge graded to 90 liter, oil temperature gauge instead of the econometer, needles red instead of white" | Cited: same page |
| C3 | Layout seen on a US E34 M5 cluster photo: small fuel gauge outboard left (partly behind the wheel rim), speedometer left (mph, red needle), tachometer right with a red zone printed at the top of the scale, small coolant gauge outboard right with a red end, and a lower band holding the red LCD odometer, a row of service-interval LEDs and telltales | Cited: https://www.exx.se/maintenance/instrument_cluster_e34/e34_m5_gauges_us.jpg (viewed 2026-12-15). The E30 family has the same order, "the gas/diesel gauge, the speedo …, tachometer …, and the coolant gauge" (excerpt): https://www.billswebspace.com/e30techCommonClusterComplications.pdf |
| C4 | At night (an E32/E34 Gen I cluster): the odometer LCD reads in orange-red segments; the service-interval row has green LEDs, a yellow and a red one, with "OILSERVICE" and "INSPECTION" printed at its ends; the telltales are red or amber | Cited: https://www.exx.se/maintenance/instrument_cluster_e34/299960km.jpg (viewed 2026-12-15) |
| C5 | The Check Control display is a *matrix* display, with its electronics in the cluster | Cited (excerpt): BMW training ST052, https://archive.org/download/BMWTechnicalTrainingDocuments/ST052%20Body%20Electronics%20II/02b_Instrument%20Cluster%20Electronics.pdf |
| C6 | BMW instrument light is red-orange, "a wavelength of 605 nanometers", used since the 1970s | Cited: https://www.bmwblog.com/2017/02/28/ever-wonder-bmws-gauge-cluster-lights-always-red/ |
| C7 | The cluster is lit by 12 V 1.2 W wedge bulbs; the main faces by three bulbs; the display has its own faint bulbs | Cited (excerpt): https://www.bimmerworld.com/Lighting/Bulbs/BMW-Bulb-1-2W-62111368299-E30-E34-E30-M3-E34-M5.html ; https://bimmersport.co.nz/topic/27823-dash-cluster-in-detail |
| C8 | The display backlight is on in daylight and its level changes with the headlights | Cited: https://www.bmw-syndikat.de/bmwsyndikatforum/topic_p396932_BMW_E34_Tacho_CheckControl_Display_dunkel_5er_BMW_-_E34.html |
| C9 | Self-test (Gen II/III): "light up all light bulbs, move the meter needles and display some text including the chassis number"; all LCD segments on, the big needles to mid-scale, the small needles from zero to the end and back within 5 s | Cited: exx.se (above); the 5 s and mid-scale from a 1994 740iL manual (excerpt) |
| C10 | Service-interval row on the E30: 5 green, 1 yellow, 1 red LED; green light with the ignition and go out at engine start | Cited: https://www.e30zone.net/e30wiki/index.php/Instruments |
| C11 | The M5 has no factory shift lamp; an SI-row rev ladder exists only as an aftermarket kit (E30) | Our reading of the sources; kit: Cited (excerpt) https://www.e30zone.net/forum/viewtopic.php?p=2992252 |
| C12 | The faces are clear plastic behind black print, lit from behind (transmitted light) | Cited (excerpt, model not stated): https://g42.bimmerpost.com/forums/showthread.php?p=22704698 ; Our reading for the E34 |

Still open, each with how it is closed:
- **Where the M5's red zone starts.** Not needed: the rev-limiter law places our red zone at the car's live `shift_rpm` (RL15), never at a printed numeral.
- **Bulb caps or filter film.** Our reading is a filter film. It does not change the look we draw.
- **A lit-at-night M5 close-up and a start-up video.** None found. We are not animating a start-up (§4.4), so this blocks nothing.

### 2.2 Secondary: Porsche 928 S4 / GT / GTS (1987–95)

| # | Fact | Tag |
|---|---|---|
| P1 | 1987 S4 legend: left combination instrument, speedometer, central warning light, tachometer, right combination instrument | Cited: https://members.rennlist.com/pirtle/87man05.htm |
| P2 | The gear position "lights up in the display field of the tachometer"; the maximum rpm is "the red mark at the end of the scale" | Cited: https://members.rennlist.com/pirtle/87man06.htm |
| P3 | 1994 GTS: an "information system display" in the cluster with red lettering; priority I symbols flash, II and III do not | Cited: https://www.manualslib.com/manual/1336471/Porsche-928-Gts-1994.html?page=38 and page=43 |
| P4 | A 1984 928 owner's upshift light shows at part throttle ("less than wide open it says UPSHIFT"): an economy hint, not a high-rpm shift cue. On the 944 the system is CASIS, computer-assisted shift indication from engine speed and throttle. Where the lamp sits and what colour it is: not confirmed from a photo | Cited: https://rennlist.com/forums/928-forum/35577-shift-light-always-on.html ; Cited (excerpt): https://rennlist.com/forums/924-931-944-951-968-forum/466129-arrow-light-on-tachometer-2.html |

What we take from it:
- **The gear field inside the tachometer (P2).** The 928 lit the selector position there, which reads as an automatic's. Ours shows the engaged gear number: a departure, not a copy.
- **The upshift arrow lamp (P4), with its job changed.** The real lamp is an economy hint at part throttle. Ours lights at the car's shift point.
  - Departure recorded under RL21. Our reading of TJX's golden rule ("if retro or bespoke we keep wit that") is that it lets us keep the period device and time it to the dash's shift stage.
  - TJX has not ruled on this exact change, so Lead · Design decides it at R0.

### 2.3 Rejected candidates (short)

| Candidate | Why it lost | Source |
|---|---|---|
| BMW E31 8 Series | its check-control unit sits in the console, not between the dials | Cited: https://www.e31.net/inside.html |
| Honda NSX NA1 | tachometer on the left, nothing between the dials | Cited: https://hondanews.com/en-US/releases/release-681a1c3f47a93c352073d5004c34c9c7-1997-nsx-nsx-t-interior |
| Ferrari 348 | small gauges between the dials, fuel on the console | Cited: https://supercarnostalgia.com/blog/ferrari-348-tb-348-ts |
| Mercedes W124 500E | three dials, speedometer in the middle | Cited: https://mbworld.org/forums/e-class-w124/922424-instrument-cluster-repair-write-up.html |
| Audi Ur-quattro 20V, Toyota Supra A70 digital | all-digital, no round dials | Cited: https://audifans.com/mirror/www.isham-research.co.uk/quattro/orange_dashboard/p04.html ; https://www.supramania.com/threads/the-lhd-digidash-bible.193179/ |

## 3. What to beat: the five goldens and the siblings

Contact sheet: `D:\FH6\dashes\twin_dial_charm\research\goldens_and_siblings_sheet.png` (PorscheAnalog 03, RetroCyber 03, LiquidGlass 02, BoschDdu 03, Gt7HoodPro hood 03, HakosukaS20 golden and board r4, AmgMbuxClassic board v3.2).

**Five goldens: what each sets and what we take** (Our reading):

| Golden | Sets the bar for | We take |
|---|---|---|
| PorscheAnalog | rendered hardware depth, metal bezels, lume | the dial cowls, bezels and crystal are Blender hardware, not SVG gradients |
| RetroCyber | a period light source drawn as that technology really looks (VFD phosphor, filaments, scanlines) | the LCD is drawn as a transflective twisted-nematic matrix: a visible pixel grid, dark off-pixels, a polariser tint and no phosphor bloom, so it never reads as RetroCyber's VFD |
| BoschDdu | tabular discipline and lens light | the digital speed and gear are tabular, fixed-width figures |
| Gt7HoodPro | a hood view without a box, dark until alert | the hood layout is frameless, with the shift device dark until build-up |
| LiquidGlass | true-black separation | only the cowl interiors and LCD read as surfaces; everything else is OLED black |

**Siblings it must not be mistaken for:**

| Sibling | Its look | How TwinDialCharm differs |
|---|---|---|
| HakosukaS20 (board r4) | 1969–72 Skyline; two dials in deep separate tubes on a bare panel; four small satellite gauges; a boxed "N" between the dials; white and orange print | one shallow common hood; BMW orange-red transmitted light everywhere (no white-lit print); red needles; an LCD dot-matrix page between the dials; no boxed gear |
| AmgMbuxClassic (board v3.2) | the *same* TJX reference rebuilt as 2020s MBUX: white-lit rings on navy, a red light-line needle, a vector trail page | differs in shape, not only colour (see below); also period film faces and needles, no lit rings or sweep, the trail drawn in LCD pixels, orange-red not white |
| PorscheAnalog | five overlapping round dials | two big dials and two small ones in one hood |
| RetroCyber | cyan VFD bar tachometer in a chamfered box | round needle dials; an LCD, not a VFD |
| orch-retro's draft r1 (2026-12-15, `boards\r1\`) | 1983 European GT, amber VFD centre with the gear, charm on a centre hook | kept: era, spectacle cowl, side gauges. Changed: VFD → LCD (RetroCyber owns VFD); gear moved into the tachometer (TJX's R2 and the 928); amber → BMW 605 nm orange-red; the charm hangs in a declared lane that clears every glance zone (§6) |

At thumbnail size, what tells it apart from AmgMbuxClassic is **shape first**, colour second:
1. **One joined hood.** A wide stadium-shaped cowl joins both dials into one silhouette. AmgMbuxClassic floats two separate rings on black.
2. **Quarter gauges.** The side gauges are quarter-fan gauges with their own pivots and needles, outboard-low at the cowl's corners. AmgMbuxClassic draws thin arcs hugging the dials.
3. **A pixel page.** The centre page is a bezelled LCD with a visible pixel grid. AmgMbuxClassic draws a vector line.
4. **Physical needles.** Needles with hub caps over printed faces. AmgMbuxClassic has a lit sweep and a light-line needle.

Every backlight choice keeps all four. The choices are only period colours (§7), so no choice turns it white.

## 4. The rev device (rev-limiter law, RL1–RL22)

### 4.1 Form (RL1, golden rule)
The tachometer carries the revs with its own period parts and nothing else:
- **The needle.** Red M5 needle (C2).
- **The zones.** A printed film track at the outer edge of the scale (C3, C6, C12):
  - an orange caution zone from 0.75 × `shift_rpm` to `shift_rpm`
  - a red zone from `shift_rpm` to `limiter_rpm` (RL15)
  - neither is ever painted at a fixed numeral

  A caution zone before the red is period print. Owners of a 1990 928 describe an "orange tick at 6600" before the red (Cited, excerpt: https://rennlist.com/forums/928-forum/384311-what-causes-digital-instrument-panel-to-do-this-pics-2.html).
- **The upshift arrow lamp.** It sits inside the gear field, left of the gear digit (P4, with its job changed).
- **No added row.** The SI LED row (C10) stays a service-row ornament and never becomes a rev ladder. It is a straight row of dots, and C11 says it was never factory.

**Lit zones (Our reading, a departure under RL21).** No source shows a printed zone lit from behind in steps. We give the track its own lamps behind the film, the way the faces are lit (C12). That is how the period's light source makes the stages. Lead · Design rules on it at R0.

**Track size (Computed):**
- On the review car (limiter 8,700, shift 8,440) the track runs from 6,330 to 8,700 rpm.
- On a 0–9,000 scale over 270° that is 2,370 / 9,000 × 270 = 71° of arc.
- At r ≈ 200 px that is 248 px long, a large area at the glance (RL12).
- Its thickness is 26 px, under the 42 px limit (RL13).

### 4.2 Stages (RL4–RL7, RL20)

| State | When (Signals) | Red zone | Upshift arrow | Gear field | Needle |
|---|---|---|---|---|---|
| Rest / cruise | below stage 1 | printed, unlit, ≤ 0.20 luminance (RL18) | unlit lens, ≤ 0.20 | lit LCD digit | lit by spill |
| Build-up | from 0.75, 0.85, 0.93 × `shift_rpm` | the caution zone's three segments light in turn (dim orange, orange, red-orange); live red-orange only from step 3 (RL18); the red zone stays unlit | unlit | unchanged | unchanged |
| Shift | `rpm ≥ shift_rpm` (released 120 rpm under it) | the caution zone stays lit and the red zone lights steady red, the brightest the track gets before the limiter (RL11) | lit steady: the steady cue at the gear (RL20) | unchanged | unchanged |
| Limiter | `on_limiter` | the whole track strobes at 10 Hz between white-hot (the lamps overdriven) and unlit, lit on its first frame | stays lit steady | 2 Hz `HeroGear` pulse (RL20: the strobe is not beside the gear, so the gear pulses) | unchanged |

- **Reduced flash (RL14):** the band breathes at 2 Hz, 40% depth.
- **No shift cue (RL17):** in top gear, or when Signals gives none, the arrow and the band show nothing past build-up.
- **Shift and limiter differ by more than hue (RL19):**
  - shift: the arrow's shape plus a steady band
  - limiter: a strobing band plus the gear's pulse
- **RL13, red flash:** the strobe is white-hot against unlit, never saturated red against dark, so it is not a red flash. Its area is the 26 px track, about 71° long. The flash audit measures both clauses on the build.
- **RL20, gear and revs as one instrument (Computed):**
  - The track ends at `limiter_rpm`, at −135 + 8,700 / 9,000 × 270 = 126° (about 4 o'clock).
  - The gear field sits in the tachometer's lower face under the hub, so the track's end points into the gear field's upper-right corner, about 60 px from it.
  - The arrow lamp is the steady cue at the gear. On the limiter, the gear digit's 2 Hz pulse is the gear's part.

### 4.3 Scales across cars (RL15, RL16)
- **Tachometer.** The scale end rounds up the limiter to the next 1,000 rpm. Numerals print every 1,000 rpm below 10,000 and every 2,000 above, through `common::needle_dial::DialScale`. The red band starts at `shift_rpm` and its far edge sits at `limiter_rpm`.
- **Tests.** Unit tests at the RL15 limiters: 4,500, 7,000, 7,050, 8,700, 9,500, 12,000, 18,000 and 20,500.
- **Speedometer.** A fixed period dial: 0–320 km/h, or 0–200 mph by `Signals::unit`. Above the end, the needle rests on its stop pin, a real period behaviour. The LCD window still shows the true speed.
- **Speedometer maths (Computed):** the M5 dial ends at 300 km/h (C2), and FH6 cars pass 400 km/h. 320 km/h is chosen because 320 / 20 = 16 major steps reads like the period dial, and 200 mph ≈ 322 km/h, so the two units have the same span.

### 4.4 Start-up
The E34 self-test (C9) is a workshop mode, not a key-on sweep. The dash does not play it in the game, because the needles show live values from the first frame (directive 9).

### 4.5 Departures ruled at R0 (Lead · Design, 2026-12-15)

Lead · Design passed board r2 at R0 (`D:\FH6\dashes\twin_dial_charm\boards\r2_review_orch-reviewers\FINDINGS.md`) and asked for both departures to be logged here:

| Departure | Ruling | Why it stays retro |
|---|---|---|
| The printed caution zone is lit from behind in three steps (§4.1, "Our reading") | RL21: yes, ruled. It is the smallest change that lets the car's own device show the stages, and it keeps to the retro rule. TJX was not asked, and no session answers for TJX. | The period's light source lights the zones, through the zone's own backlit film (C12) |
| The 928 upshift arrow in the gear field, re-timed from an economy hint to the shift point (§4.1) | RL21: yes. It is a cited period device (SAE 852340; the 1990 Firebird ECM shift light) and is in the reference era. | A lamp the era had, in the place the 928 put its gear field |

Carried to code: the RL13 flash audit on the held limiter. The whole track strobes from 0.75 × shift up (about 71°), so the worst 10° field must be under 25 %. If it is not, only the red sector (shift to limiter) strobes, and the caution zone holds steady.

## 5. Telemetry: what drives each part (97% rule)

The packet fields come from `crates/fh6-core/src/telemetry.rs`. Which fields are verified comes from CATALOG.md, "Decoded telemetry only".
- **Verified today:** rpm (current, idle, max), speed, gear, throttle, brake, steer, acceleration, velocity, power, boost and the timestamp.
- **Decoded but not verified against the real game:** fuel, tyre temperatures and world position.

| Part | Field | Verified? | Rule |
|---|---|---|---|
| Speedometer needle and LCD speed | `speed_ms` → `Signals::speed` in `Signals::unit` | yes | LCD tabular, with hysteresis |
| Tachometer needle, red band, arrow | `rpm`, `shift_rpm`, `limiter_rpm`, `on_limiter` (Signals) | yes | §4 |
| Gear field | `gear` (Signals) | yes | N and R through the shared gear glyph table, no `String` |
| Left small gauge: FUEL | `fuel` (offset 288), 0..1 | **no** (check C) | Shown when the game simulates fuel, as in `BoschDdu` (`FUEL_FULL = 0.995`). **Fallback** (fuel ≥ 0.995, or not changing): the gauge becomes a BOOST/VAC gauge, a real period turbo instrument, from `boost_psi` (verified). The printed face switches with it, so the fuel needle never parks at F as a static part (OOP10). |
| Right small gauge: TYRE TEMP | `tire_temp_fl/fr/rl/rr` (offsets 268–280), the mean of four, °F → °C | **no** (unit and offset are check C; `BoschDdu` assumes °F as `TYRE_TEMP_IN_F`) | Printed C..H with a tyre symbol. C = 40 °C, mid = 85 °C, H = 120 °C, following the tokens' thermal steps (70, 100, 112 °C). **Fallback** when the game sends no tyre temperatures (all four ≤ 0): the gauge becomes a THROTTLE gauge, 0–100% from `accel` (verified). It is a measured value, not a model, so it needs no `MODEL` label (CATALOG.md). |
| Centre TRAIL page | `position_x`, `position_z` → our own ring of 120 points | **no** (world position, check C) | Draws only where the car has driven; no map, no street names, no turn arrows. Says "TRAIL" and the distance driven (Computed from integrated `speed_ms × dt`). **Fallback** when the position looks wrong (all zero, or unchanged for 2 s while `speed_ms` > 5): the page shows COMPUTER instead and says "NO POSITION" on its first line |
| Centre COMPUTER page | integrated distance (trip), mean speed (trip ÷ time driven), stopwatch (timestamp), power (`power_watts`), boost | trip and mean speed derived from verified fields; labelled as computed | the honest stand-in for the reference's menu (R3); the period E31/E32 on-board computer listed functions of this kind (Cited: https://www.e31.net/bordcomputer_e.html) |
| Charm swing | `acceleration_x`, `acceleration_z` (`Signals::g_lat`, `g_long`) | yes for the fields; the cabin **sign** of `acceleration_x` is unverified | the shared charm reads the sign from a config constant until a real lap checks it (CHARM-SPEC §4) |

The SI LED row, odometer and telltales are not driven:
- The SI row is drawn as unlit hardware at ≤ 0.20.
- The odometer becomes the trip line of the speed window.
- Telltales are dropped (§1 R7).

## 6. The charm: how it hangs (this dash's part of CHARM-SPEC)

The shared charm is Lead · Design's (`D:\FH6\orchestrators\reviewers\charm\CHARM-SPEC.md`, board PASSED 2026-12-15). This dash decides only where and how it hangs.

**Why not the default lanes (Computed):**
- **Board r2 geometry:**
  - dial faces of radius 222 with 16 px bezels, centred at x 1480 and 2360, y 1795
  - so the speedometer spans x 1242..1718 and the tachometer 2122..2598
  - a 316-wide centre page between them
  - quarter gauges of radius 112 pivoting at (1228, 2048) and (2612, 2048), in the cowl's lower outer corners. Each sits 358 px from its dial's centre, so its arc (358 − 112 = 246) clears the 238 px bezel.
- **The corner lanes collide.** The default lanes (340 × 420 at x 1200..1540 and 2300..2640, y 1515..1935) overlap the speedometer's and tachometer's upper outer quarter. So this dash has no free corner.

**Proposed lane: "Centre notch"**:
- **Where:** the V between the two dial lobes of the cowl, above the centre page. This is where a real charm hangs: from the mirror, centred above the binnacle.
- **Hook:** (1920, 1527), on the cowl's top edge. The cowl's lobes have radius 268 about y 1795, so 1795 − 268 = 1527.
- **Cord:** 130 px.
- **Charm:** C5 brand fob, 44 px wide and 96 px tall with its ring. C4 piston on its ball chain fits the same box. Both sit inside CH6's 64–110 px.
- **Swept hull (Computed):**
  - Under acceleration the charm reads 4% larger (CHARM-SPEC §4), so its height is 96 × 1.04 = 100 px.
  - At rest its bottom is at 1527 + 130 + 100 = 1757.
  - At the ±28° clamp the far edge reaches (130 + 100) × sin 28° + 44 / 2 = 108 + 22 = 130 px in x.
  - Hull: x 1790..2050, y 1523..1757.
  - Lane box with the 24 px margin: x 1766..2074, y 1499..1781.
  - The centre page's bezel starts at y 1790, so it clears the box by 9 px.
- **Size (CH6, Computed):**
  - charm area 44 × 96 = 4,224 px² against the envelope's 1,440 × 560 = 806,400 px², which is 0.52% (under 2%)
  - against the lane's 308 × 282 = 86,856 px², it is 4.9% (under 25%)
- **What it must never cover (CH2):**
  - gear field and arrow: inside the tachometer, below its hub, x ≥ 2190
  - digital speed: inside the speedometer, x ≤ 1650
  - red band: on the tachometer's outer ring, x ≥ 2140 at the band's lowest point
  - centre page: starts at y 1771, below the lane box

  Every one of these sits outside the lane box. The board measures each one.
- **CH2 at the Full clamp ±28° (board r2.1, Computed, 2026-12-16):** this was Lead · Design's R0 condition. `hull_check.py` sweeps the cord and the C5 box (44 × 96 × 1.04) from −28° to +28° in 0.5° steps, then measures each zone's distance to the convex hull.
  - Hull: x 1792..2048, y 1527..1758.
  - CH2 glance zones: the rev device's zone track with its strobe glow is 462 px away, the gear field and arrow 288 px, the digital speed 281 px, the tyre warning needle 541 px, and the SI lamp row 286 px.
  - Reported, not glance zones: the dial faces are 83 px away and the centre LCD 42 px.
  - Every distance is more than 24 px, so CH2 holds at ±28° and the dash declares no 18° clamp.
  - Plate: `D:\FH6\dashes\twin_dial_charm\boards\r2_1\png\hull_28.png` with `hull_28.txt`.
- **Charm tilt (board r2.1):** board r2 turned the fob against its cord at a swing (it rotated by −θ). r2.1 turns it with the cord (+θ). The code must do the same: the sprite's down axis lies along the cord.
- **Rest pose:** hanging straight down from the hook, in front of the cowl's dark notch between the two lobes. The charm's top is at y 1657 and its bottom at 1757. It is never in front of a lit face.
- **Swing:** the shared spring, with ω = 2π · 1.1 Hz, ζ 0.18 (Full) or 0.30 (Calm, default), clamp ±28° or ±18°. No dash-specific damping.
- **Limits:** under braking the charm swings away and reads 6% smaller (CHARM-SPEC §4), so its bottom rises. No limit beyond the shared ones.
- **Style:** 3D (rendered sprite), because this is a Classic Analog dash with rendered hardware (CH10). So the hood view shows no charm (CHARM-SPEC §2).
- **Charms offered:**
  - C5, brand fob: a leather key fob with the driven car's brand roundel. It is what a European GT owner of the period hangs.
  - C4, titanium piston.
- **Cord:** never red or amber (CH3). The cord is satin steel, and the charm sits under 60% of the gear's luminance.
- **Asks to Lead · Design** (the dash cannot decide either):
  1. Add TwinDialCharm to `FIT-LIST.md`: Retro, yes, 3D, C5 and C4.
  2. Accept a third lane kind, `CharmLane::CentreNotch { hook, cord, charm_max }`. The shared spec lists only L and R corner lanes.

## 7. Feature inventory (frozen 2026-12-15)

Every element, its rank and its telemetry. Rank follows `fh6-hmi-design-rules`: 1 is read first. Nothing is added after this freeze without going back to the board (DASH-PIPELINE, the review loop).

| # | Element | Rank | Telemetry | View |
|---|---|---|---|---|
| F1 | Tachometer: film face, white print lit orange-red, 1,000 rpm numerals, red M5 needle, hub cap | 2 | rpm, limiter | cockpit, hood |
| F2 | Tachometer zone track (26 px film at the scale's outer edge, §4.1): orange caution zone 0.75 × `shift_rpm` → `shift_rpm` lit in three steps, red zone `shift_rpm` → `limiter_rpm` steady at shift, whole track white-hot ↔ unlit at 10 Hz on the limiter | 1 (at shift) | shift_rpm, limiter_rpm, on_limiter | cockpit, hood |
| F3 | Gear field: an LCD window in the lower tachometer face, gear digit with the 2 Hz pulse on the limiter | 1 | gear | cockpit, hood |
| F4 | Upshift arrow lamp inside the gear field, left of the gear digit, steady from shift | 1 (at shift) | shift_rpm | cockpit, hood |
| F5 | Speedometer: film face, 0–320 km/h or 0–200 mph, red needle, stop pin | 3 | speed | cockpit, hood |
| F6 | Speed LCD window in the lower speedometer face: tabular speed, unit, trip line | 1 | speed, integrated distance | cockpit, hood |
| F7 | Centre check-control LCD (orange-red dot matrix): TRAIL page or COMPUTER page | 4 | position (TRAIL, with the NO POSITION fallback); trip, mean speed, stopwatch, power, boost (COMPUTER) | cockpit; hood: a short 1-line strip |
| F8 | Outboard-low left quarter gauge (own pivot, 90° sweep, its own needle): FUEL, with BOOST/VAC fallback | 4 | fuel, boost | cockpit, hood |
| F9 | Outboard-low right quarter gauge: TYRE TEMP, with THROTTLE fallback | 4 | tyre temps, accel | cockpit, hood |
| F10 | Service-interval LED row and OILSERVICE / INSPECTION print, unlit | 5 (ornament) | none, always unlit at ≤ 0.20 | cockpit |
| F11 | One shallow hood (cowl) in grained black ABS, a lip highlight, flat anti-glare glass over both dials | static | none (static ≤ 0.20) | cockpit; hood: no cowl, dials and glass only |
| F12 | The charm, centre-notch lane, 3D C5 or C4 | none | g_lat, g_long | cockpit only |
| F13 | Logo zone: the car's brand dial or the custom name, in the speedometer face where the M5 prints its badge | 5 | car ordinal, config | cockpit, hood |

**Retro OSD keys** (DESIGN_BAR §3), listed again in `spec.md`:

| Key | Default | Choices |
|---|---|---|
| `TwinDialCharmNeedle` | M5 red | M5 red, E34 white, Porsche orange |
| `TwinDialCharmBacklight` | BMW 605 nm orange-red (C6) | BMW orange-red; Audi orange (the Ur-quattro's "orange digital dashboard", Cited: https://audifans.com/mirror/www.isham-research.co.uk/quattro/orange_dashboard/p04.html); Porsche 928 red (the information display's "red lettering", P3) |
| `TwinDialCharmFace` | black film | black film, dark grey anthracite |
| `TwinDialCharmCentre` | TRAIL | TRAIL, COMPUTER |
| `TwinDialCharmComputer` | AVG SPEED | the COMPUTER page's one function: TRIP, AVG SPEED, TIMER, POWER, BOOST |

## 8. Reuse gate (kit-and-prebuild-reuse-gate, KPR1–KPR5)

- **`KPR1`: yes.**
  - `assets/clusters/twin_dial_charm/` does not exist.
  - `program/phases/07-cluster-factory/PREBUILD.md` names no prebuild for this dash.
  - `D:\FH6\dashes\twin_dial_charm\masters\` is empty.
  - No prebuild kit applies.
- **`KPR2`: yes.**

  | Need | Existing kit part |
  |---|---|
  | crystal over the faces | `OpticalGlass` (`crates/fh6-kit/src/paint.rs`) as flat anti-glare glass, n_d 1.52 |
  | the ring light on the bezels | `RingLight` (`paint.rs`), `softbox` (`crates/fh6-kit/src/shaders/shape.wgsl`) |
  | the needle and the gear field's 2 Hz pulse | `Spring`, `Hysteresis`, `Strobe` / `StrobeClock` (`crates/fh6-kit/src/anim.rs`) |
  | the LCD pixel grid | `sd_bar` instances (`shape.wgsl`) |
  | the LCD digits | `sd_seven` (`shape.wgsl`) through `common::seg7` |
  | numerals and labels | the MTSDF text path (`crates/fh6-kit/src/text.rs`) |
  | the brand logo | `CarLogo` (`crates/fh6-kit/src/logo.rs`) |

  Nothing new is needed in the kit.
- **`KPR3`: yes.**
  - `common::needle_dial` (`crates/fh6-clusters/src/common/needle_dial.rs`) covers both dials (`NeedleDial`, `DialConfig`, `DialScale`, `LimiterCue::None`, because §4 replaces the face wash).
  - `common::seg7` covers the gear and speed windows (`Seg7Number`, `Emission::Matte`, because an LCD has no glow).
  - Also reused: `common::hero_gear::HeroGear` (its `pulse()` on the limiter), `common::speed::TabularSpeed`, `common::label` (`micro_label`, `logo_zone`), `common::bezel` (`over_clear`, `level_alpha`) and `housing.rs`.
  - `review.rs` states and sequence.
  - The shared charm once the coordinator merges it.
  - Not reused: `common::shift::draw_strip` (RL1).
  - Finding: `fh6_core::trail::WorldMapTrailBuffer::get_history_nodes` returns a new `Vec` every call, which allocates per frame. Its `populate_procedural_touge` fills the trail with a synthetic road. The dash uses neither: it iterates the ring in place through a new non-allocating iterator, a request to the coordinator at build time, or a private 120-point ring.
- **`KPR4` (pre-cloud):** NOT ASSESSED until step 3. The plan reuses the `hero/` library: `Rig`, `Mat`'s machined, satin and piano-black materials and `Part`'s bezels.
- **`KPR5`: yes.** The departures are:
  - the LCD pixel-matrix look: drawn from kit parts, no new optic
  - the centre-notch charm lane: §6, a shared-spec change asked of Lead · Design

## 9. Open items, and who closes them

| Item | Owner | Blocks |
|---|---|---|
| Fuel, tyre temperature, world position and the `acceleration_x` sign checked in the real game (check C) | coordinator, at the real-game check | the build's defaults, not the board |
| FIT-LIST row and the centre-notch lane | Lead · Design | the charm on the board passing R0 |
| TJX's yes to keep local copies of the reference photos (asked through the desk, 2026-12-15) | TJX desk | the board's "real" column shows the URL until then |
| A lit-at-night E34 M5 close-up; the M5's red-zone start and US dial maximum; a photo of the 928 arrow's place and colour; the S4 manual page on the gear field | this thread, if time allows before R0 | none: the dash's zones follow `shift_rpm`, and the arrow and gear field are recorded departures |
| The step-1 gate (research-scout-lead, 2026-12-15) raised 9 findings: P4, R2/R6, width budget, RL20/RL13, sibling shape, charm hull, backlight sources, spec.md, fallbacks | this thread | fixed in this revision (§0, §1, §2.2, §3, §4, §5, §6, §7); spec.md updated |
