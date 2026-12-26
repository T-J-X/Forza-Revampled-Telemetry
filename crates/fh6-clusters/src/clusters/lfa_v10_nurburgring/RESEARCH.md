# LfaV10Nurburgring: research note

Build #47, catalog row 10, category Supercar, Target `recreation`, family Classic Analog, view cockpit only, a rebuild. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

**Labels.** **Cited** means the fact was read on the named page on 2026-11-28 (link given; the owner's manual was read through a fetch summary, so its quotes are marked "manual, via summary" and step 1 re-reads the PDF pages named). **Cited (photo N)** means it was seen by eye in reference photo N of section 2, opened in the PC browser today. **Computed** means worked out with `python3`, inputs and numbers shown. **Our reading** is a conclusion or idea for this dash, open to the direction check. "Unconfirmed" says what no source settled and what step 1 must check.

**The headline.** The real LFA meter is better documented than the brief assumed, and several brief items are inventions. Real: a motor-driven physical ring over an LCD plus colour TFT, a scale that changes with the drive mode (AUTO linear with 6 at the top, SPORT white face with 8 at the top and a compressed low range), a one-shot "Rev Peak" afterimage that holds about 0.5 s, a user-set two-stage green then amber "Rev Indicator" band, a red band in the red zone, a stopwatch, and the ring sliding to the RIGHT when the menu opens. Invented: the throttle-triggered "attack mode" rotation, the four motion ghosts above 180°/s, the 16-LED shelf, the 363 ms figure and the 92% threshold. Section 9 lists what to keep.

## 1. The real display

### 1.1 Feature inventory (LFA 2010 to 2012, standard and Nürburgring Package)

| # | Feature | Label and source |
|---|---|---|
| R1 | **Hardware:** "The compact, hooded instrument panel combines an LCD display panel with a colour Thin Film Transistor (TFT) and a motor-drive movable ring. It features a single circular dial with a central tachometer with an LCD needle." | Cited: [Lexus GB press release, 21 Oct 2009, full text](https://lexusenthusiast.com/2009/10/21/full-lexus-lfa-press-release/) |
| R2 | **The ring is a real moving part.** "a physical silver bezel, that not only sat atop a hi-def screen but also moved across to suit the graphics underneath, depending on the mode selected." A forum owner adds "The ring is actually motor-driven". The display maker was Yazaki: the Tokyo show demo was on Yazaki's booth, and a translated show report describes two overlapping LCDs and a "tachometer bezel that moving from side to side". | Cited: [Car Design News](https://www.cardesignnews.com/cars/lexus-lfa-dials-2010/506171); [ClubLexus thread](https://clublexus.com/forums/lfa-model-2012/463002-this-is-something-cool-that-the-lf-a-has-that-ferrari-doesnt-have.html); [Kaizen Factor, May 2010](https://kaizen-factor.com/the-lfas-cluster-including-the-nuts-and-bolts); video title "YAZAKIブース" ([YouTube 51U1KiNUlTo](https://www.youtube.com/watch?v=51U1KiNUlTo)) |
| R3 | **Ring slides RIGHT, menu opens on the LEFT.** Pressing the wheel pad right: "the ring moves with the display to the right of the screen in order to accommodate the menu" (manual p. 66); "slides to the right once the menu options are selected". Photo 3 shows it: menu panel at left (Menu, Speed Ind, Rev Ind, Status, Lap Timer, Brightness, Settings), coolant and fuel arcs beside the ring, ring right of centre. **The brief says left: that is wrong.** | Cited: [owner's manual OM77021U](https://assets.sia.toyota.com/publications/en/om-s/OM77021U/pdf/11LFA_OM77021U_101207.pdf) (manual, via summary); Kaizen Factor; Cited (photo 3) |
| R4 | **The ring itself:** satin silver to light champagne metal, a narrow band (about 0.07 to 0.11 of the outer radius across the photos), with **12 short white marks at 30° spacing** like a clock bezel. With the display off (photo 9) the ring shows the 12 marks as notches. A small **red mark** sits on the ring at the scale end in both modes (at +120° in AUTO, at +60° in SPORT), so the marks are likely slots lit by the TFT behind, not paint. | Cited (photos 1, 2, 3, 9). Our reading on the slots; unconfirmed: step 1 checks a close owner photo |
| R5 | **AUTO face (the start-up face):** black face with a blue luminous glow rising from the rim, white upright numerals 0 to 10 (×1000 r/min), **linear, 30° per 1,000 rpm, 0 at 6 o'clock, 6 at 12 o'clock, 10 at about 4 o'clock (+120°), a 300° sweep**. Fine dot ticks round the rim. "Legibility of the speedometer is emphasized" in AUTO, and "the auto mode meter display appears when the engine is started". | Cited (photos 2, 3), angles Computed in 4.1; Cited: manual p. 58 (via summary) |
| R6 | **SPORT face:** "the dial face changes from black to white"; black numerals on a white annulus; **8 (8,000 rpm) at 12 o'clock**, 9 at +31°, 10 at +62°; **0 to 4 compressed to about 15° per 1,000 rpm** (only 0, 2, 4 printed), 30° per 1,000 above 4. The manual: in SPORT "The area where the engine is making peak power (approximately 8,000 rpm) is emphasized". The red sector fills the outer part of the band from 9 to 10. evo's "red line moves to the top" is loose: 8, not 9, stands at 12. | Cited: [evo, Art of Speed, 2020](https://www.evo.co.uk/lexus/lfa/202607/lexus-lfa-rev-counter-art-of-speed); manual p. 58; Cited (photo 1), angles Computed in 4.1 |
| R7 | **NORMAL and WET faces:** NORMAL emphasises "the rpm marks and the tachometer red zone", WET "the tachometer red zone". evo: from Auto via Normal to Sport the numbers "by stages, become bigger and bolder". No photo of either was found. | Cited: manual p. 58; evo. Unconfirmed look |
| R8 | **Centre stack inside the ring:** speed (large white digits) over a small unit label ("km/h" in blue or "MPH"), a thin horizontal rule, the gear (large bold white; in neutral a row "R N D" with N large and R, D dim blue), the mode word (SPORT in white type, AUTO in an inverted white pill), then a trip or stopwatch line ("TRIP A 0.0 km", or "0:00:00.00" with the lap timer on), and a small top-view car icon for door warnings. | Cited (photos 1, 2, 3) |
| R9 | **The needle:** a thin straight tapered line, no hub. In AUTO it runs from about r 0.25 to the rim; in SPORT from the black disc edge (about r 0.6) outward. "One of three colors can be chosen for the tachometer needle": Blue, Red or White. Photos show blue (photo 1), white-blue (photo 2) and orange-red (photo 3). | Cited: manual pp. 59, 72 (via summary); Cited (photos 1 to 3) |
| R10 | **Rev Peak afterimage (the real "ghost"):** after an upshift or a lift, an afterimage of the needle stays at the highest rpm reached for about 0.5 s; it can be switched off; its colour is the opposite of the needle (blue needle, red ghost; red needle, blue ghost; white needle, blue ghost). | Cited: manual p. 71 (via summary); step 1 re-reads p. 71 for the exact wording |
| R11 | **Rev Indicator (the real shift light):** "When the engine reaches a set speed, a green or amber ring will appear within the tachometer"; settable "between 4,000 and 9,000 rpm"; not available in AUTO. Photo 2 shows the menu with two stages: green at 6,000 and amber at 7,600 r/min. | Cited: manual p. 70; Cited (photo 2) |
| R12 | **Red band ("red bath"):** "When the engine speed enters the red zone, a red ring will appear within the tachometer display area" (manual p. 70); press kit: "the display area turns red to prime the driver for an up-shift. It can also be programmed to turn yellow or green". In the booth video the whole white band turns orange-red (camera colour about (232, 82, 36)) while the black centre stays black. Syndicated feature: "As it approaches redline, the gauge flashes red". | Cited: manual; press release; Cited (photo 8, video frames); [Yahoo Autos feature, Feb 2023](https://autos.yahoo.com/lexus-lfas-10-part-harmony-201300722.html) |
| R13 | **Variable red zone:** "To protect the engine when the coolant temperature is low, the tachometer red zone display changes from between 4,400 to 9,000 rpm." Photo 3 (70 °F, just started) shows the red arc from about 4.4 to 10. | Cited: manual p. 59; Cited (photo 3) |
| R14 | **Side wings:** four bar arcs: coolant temperature top left (40 to 130 °C), fuel bottom left (E to 1/1), oil temperature top right (40 to 160 °C), oil pressure bottom right (0 to 8 ×100 kPa); outside temperature "28 °C" left, clock "1:00" right. Start-up: "four digital dials ... radiating out from the centre of the rev counter to take up their positions on either side of the central dial." | Cited: manual p. 57 callout list; press release; Cited (photos 1, 2) |
| R15 | **Menu tree:** Speed Ind, Rev Ind, Status (Trip Info, Oil Level, Oil Maintenance, Tire Pressure, Lap Timer, Brightness), Settings (Needle, Rev Peak, Clock, Shortcut, Units, Temp, Language). Lap Timer shows a lap list, fastest lap and total time. | Cited: manual pp. 67, 72 (via summary) |
| R16 | **Why digital:** "no conventional rev counter would be able to live with the unloaded V10's ability to go from idle to 9000rpm in 0.6sec"; "the engine builds revs too fast for an analog sweep to keep up". Graphics with "design and programming help" from Polyphony Digital. | Cited: evo; Yahoo Autos feature |
| R17 | **Engine and scale facts:** 4.8 l V10, 9,000 rpm red line, 480 Nm; Nürburgring Package 420 kW (571 PS) at 8,700 rpm, 480 Nm at 7,000 rpm, maximum engine speed 9,000 rpm, gear-limit speeds 83, 123, 167, 218, 277 km/h in 1st to 5th; shift time 0.15 s (0.2 s standard). | Cited: press release; [N-package supplement OM77029U](https://assets.sia.toyota.com/publications/en/om-s/OM77029U/pdf/LFA_OM77029U.pdf) pp. 49, 50 (via summary); [Lexus Enthusiast, N-package details](https://lexusenthusiast.com/2011/02/22/full-lexus-lfa-nurburgring-package-details/) |
| R18 | **What the Nürburgring Package changes on the meter: nothing found.** The supplement covers only changed items and has no instrument section ("items unchanged from the standard model" stay in the owner's manual). The package changes aero, suspension, wheels, 10 PS, 0.15 s shifts, and interiors in Black and Red, Black and Purple, or all Black with carbon and Alcantara. Photo 6 shows the same white-face meter. | Cited: supplement (via summary); Lexus Enthusiast; Cited (photo 6). Our reading: the name adds context and palette, not a different meter |

### 1.2 Better target?
None better. The LFA meter is itself the target and is fully documented by the manual and photos. **Our reading:** recreate the SPORT white face as the default (the iconic one, and the one the "Nürburgring" name implies), keep AUTO as a selectable face, and drop the invented attack-mode rotation (section 9).

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | SPORT white face, 129 km/h, 3rd, blue needle near 7,000, red sector 9 to 10, both wings, ring ticks; straight-on, best for geometry | https://upload.wikimedia.org/wikipedia/commons/f/f7/Lexus_LFA_speedometer_view_01.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_speedometer_view_01.jpg) (CC BY 2.0) |
| 2 | AUTO face, menu "Rev Indicator" with green 6000 and amber 7600, ring slid right, white needle | https://upload.wikimedia.org/wikipedia/commons/1/18/Lexus_LFA_speedometer_view_02.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_speedometer_view_02.jpg) (CC BY 2.0) |
| 3 | AUTO face, main menu open on the left, cold red zone from 4.4, orange needle at 0, "0:00:00.00" stopwatch, warning lamps; sharp 5184 px | https://upload.wikimedia.org/wikipedia/commons/7/79/Lexus_LFA_speedometer_151.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_speedometer_151.jpg) (CC BY 2.0) |
| 4 | Crop of photo 1 | https://upload.wikimedia.org/wikipedia/commons/c/c6/Lexus_LFA_speedometer_01.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_speedometer_01.jpg) |
| 5 | Crop of photo 2 | https://upload.wikimedia.org/wikipedia/commons/5/56/Lexus_LFA_speedometer_02.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_speedometer_02.jpg) |
| 6 | Nürburgring Package interior (press), meter visible small | https://lexusenthusiast.com/images/weblog/11-02-22-lexus-lfa-nurburgring-interior.jpg | [Lexus Enthusiast](https://lexusenthusiast.com/2011/02/22/full-lexus-lfa-nurburgring-package-details/) |
| 7 | N-package interior press set (thumbnails; step 1 finds full size): LFA_031 to LFA_036_INT_2011_GMS | https://lexusenthusiast.com/images/weblog/LFA_031_INT_2011_GMS-400x200.jpg (and _032 to _036) | same page |
| 8 | Booth demo video: SPORT face at t = 14 s, red band at t = 43 s, AUTO at t = 58.6 s | frame grabs at those times | [YouTube 51U1KiNUlTo](https://www.youtube.com/watch?v=51U1KiNUlTo) (Yazaki booth, Tokyo 2009) |
| 9 | Same video at t = 60.5 s: display dark, bare ring with its 12 notches, small centre logo | frame grab | same |
| 10 | Cockpit with the hooded binnacle behind the wheel (red interior) | https://upload.wikimedia.org/wikipedia/commons/6/66/Lexus_LFA_Interior_%2813019245404%29.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_Interior_(13019245404).jpg) |
| 11 | Bare-chassis show car, binnacle hood from the side (not opened today) | https://upload.wikimedia.org/wikipedia/commons/5/57/Lexus_LFA_interior.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_interior.jpg) |
| 12 | Interior, 2010 (not opened today) | https://upload.wikimedia.org/wikipedia/commons/f/ff/Lexus_LFA_interior_%284275610758%29.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lexus_LFA_interior_(4275610758).jpg) |
| 13 | Tokyo 2009 display-case gallery of the meter | page gallery | [Jalopnik first look](https://jalopnik.com/lexus-lfa-all-digital-tach-speedo-first-look-5387089/) |

Drive `references` folder (with `SOURCES.md`): https://drive.google.com/drive/folders/1JYsJl8tuZbHnsDfay3TR6Me8idOUESN3 (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\lfa_v10_nurburgring\references\`). No image bytes were saved from here; the PC fetches every URL above.

## 3. How the real thing behaves, with motion notes

| State | What the real meter does | Label |
|---|---|---|
| Start-up | The AUTO face appears; the four side gauges radiate out from the tach centre to their places either side. Timing unknown. | Cited: press release; manual p. 58. Step 1 times it from an owner video at 30 fps or better |
| Idle | Needle at idle; centre shows speed 0, gear row with N lit or the gear number; mode word or pill under it. | Cited (photos 2, 3) |
| Cold engine | Red zone starts at 4,400 and creeps to 9,000 as coolant warms. | Cited: manual p. 59 |
| Cruise | Needle tracks rpm with no visible lag ("lightning-fast", Jalopnik). Nothing else moves. | Cited: Jalopnik; Our reading |
| Rise through the Rev Indicator stages | At the first set rpm a green ring (band) appears, at the second an amber one (two stages in photo 2). | Cited: manual p. 70; photo 2 |
| Red zone | The whole band turns red. In the video the red appeared, dropped for one frame (about 67 ms at the video's ~15 fps), then held steady at constant area for about 0.63 s until the rpm fell. Whether that drop is a designed blink or the rpm dithering at the threshold is unconfirmed. | Computed from canvas sampling of video frames 42.9 to 43.7 s; Cited: Yahoo feature ("flashes red") |
| Gear change / lift | The needle drops; the Rev Peak afterimage holds at the peak rpm for about 0.5 s in the opposite colour, then goes. Fade shape unknown. | Cited: manual p. 71 |
| Mode change | The face changes AUTO, NORMAL, SPORT, WET: numerals bolder by stages, SPORT turns the face white and re-lays the scale (8 at top). In the video the AUTO to SPORT change near t = 13 s shows one bright transitional frame; the transition itself is unconfirmed. | Cited: evo; video |
| Menu | Ring and dial slide right by motor ("smoothly, electrically eases across", evo); the menu fills the left. From photos 1 and 2 (consecutive frames by one photographer at the same scale, ring Ø 345 and 347 px) the ring centre moved about 79 px, **about 0.23 of the ring diameter**. | Cited: evo, manual; Computed from photos, unconfirmed because the camera may have moved |
| Braking, drift, reverse | Nothing special: gear shows R; no G display. | Our reading |
| Shut-down | Video t = 60.5 s: display dark, ring visible, a small logo and a vertical line at the centre. | Cited (photo 9); sequence unconfirmed |

## 4. The maths

The dash has no row in "Real geometry and maths". It does have two modelled figures the tests can assert: the two real scales and the needle.

### 4.1 The two real scales (Computed)
Numeral centres were read off photo 1 (800 px view) and a circle fitted by least squares: centre (409.9, 309.3), numeral radius 117.7 px (all nine within ±1.7 px). Angles from 12 o'clock, clockwise: 0 at −178.6°, 2 at −147.9°, 4 at −118.8°, 5 at −88.9°, 6 at −57.9°, 7 at −28.2°, 8 at +2.5°, 9 at +31.5°, 10 at +61.8°. So SPORT is 15°/1,000 below 4,000 and 30°/1,000 above, 240° in all. AUTO (photo 3): 0 at 180°, 3 at −90°, 6 at 0°, 9 at +90°, 10 at +120°, 30°/1,000, 300° in all. Proportions from photo 1: numerals at 0.68 of the ring's outer radius, black centre disc at about 0.60, white band outer edge at about 0.93.

**Generalised for any car (Our reading, the tests assert these):**
- Scale end E = ceil(1.1 × max_rpm ÷ 1000) × 1000. 9,000 gives 10,000 (the real car); 7,000 gives 8,000; 12,000 gives 14,000; 4,500 gives 5,000.
- AUTO: θ = 180° + 300° × rpm ÷ E (0 at the bottom, E at +120°).
- SPORT: top T = floor(P ÷ 1000) × 1000 where P is the peak-power rpm (real: P 8,700, T 8,000, matching the manual's "approximately 8,000"); knee K = T ÷ 2; high rate r = 120° ÷ (T − K); low rate r ÷ 2. Then 0 sits at 180°, K at 240° (−120°), T at 0°, E at (E − T) × r. For the real car: K 4,000, r 30°/1,000, E at +60° (matches photo 1 within 2°). For a 7,000 rpm car with P 6,200: T 6,000, E 8,000 at +80°. Clamp E at ≤ +120°.
- P comes from the verified `power` field, learned live as the rpm of the highest power seen (MODEL until a full pull has been seen; fallback T = floor(0.89 × max_rpm ÷ 1000) × 1000).

### 4.2 The fast needle and the afterimage (Computed)
- Real rate: idle about 1,000 (assumed; LFA idle unconfirmed) to 9,000 in 0.6 s = 13,333 rpm/s. On AUTO that is 400°/s; on SPORT 195° in 0.6 s = 325°/s. At 60 Hz telemetry that is 222 rpm, or 6.7° on AUTO, per frame.
- A spring without feed-forward lags 2ζ/ω at a constant rate. The family `needle` spring (T 0.07, ζ 0.75) lags 105 ms, about 1,400 rpm at the LFA's rate: too slow for "the needle that keeps up". With the feed-forward from `Signals::rpm_rate` the constant-rate lag goes to zero. Recommend ω 60 rad/s, ζ 0.9 with feed-forward: 30 ms lag if the feed-forward is lost, settling a step in about 0.1 s.
- **Catalog numbers checked.** 363 ms is not an LFA figure: it is a critically damped settle (2%) for ω = 16.1 rad/s and applies only to the invented rotation. 180°/s has no source; on a 270° sweep it is crossed at 6,000 rpm/s, so it would fire on every LFA blip. 92% has no source: the real red band starts at the red zone (9,000 of a 10,000 scale, 90% of the scale, 100% of max_rpm).
- **Real afterimage spec:** on an upshift (gear up) or when rpm falls more than 300 rpm below its running peak, freeze a ghost needle at the peak; hold 0.5 s; fade over 150 ms (fade length is Our reading); colour = the needle colour's opposite preset (blue to red, red to blue, white to blue), mapped to palette roles. One ghost only.

## 5. Telemetry mapping

The brief's line "The lap and tyre-temperature fields are not yet decoded by fh6-core" is out of date: since main 60c99c9 the decoder reads all 88 fields, and lap times, lap number, tyre temperatures, fuel, torque and distance are decoded, offset confirmed at check C.


| Visual part | Input | Status | Transform |
|---|---|---|---|
| Needle | `rpm`, `rpm_rate` | verified | scale of 4.1, spring ω 60, ζ 0.9, feed-forward |
| Scale end, red zone | `max_rpm` | verified | E rule of 4.1; red zone from max_rpm to E |
| SPORT top numeral | `power` vs `rpm` | verified, learned | peak-power rpm, floor to 1,000; MODEL until learned |
| Rev Indicator stages (green, amber band) | `rpm`, `shift_rpm` | verified | stage 1 at 0.85 × shift_rpm, stage 2 at 0.95 (tokens may set), steady fills |
| Red band | `rpm` ≥ red zone | verified | steady ramp to ≤ 30% alpha (house rule) |
| Cold red zone (start of session) | `timestamp`, `rpm` | derived, MODEL | red zone opens from 0.49 × max_rpm to max_rpm over the first minutes of driving, labelled MODEL; off by default |
| Rev Peak ghost | `rpm`, `gear` | verified | 4.2 |
| Speed and unit | `speed`, unit | verified | km/h or MPH |
| Gear and R N D row | `gear` | verified | number in gear; N row in neutral; R |
| Stopwatch line "0:00:00.00" | `current_lap` | decoded, offset confirmed at check C | H:MM:SS.cc; fallback: timer from `timestamp` while `speed` > 0 |
| Lap list (menu side) | `best_lap`, `last_lap`, `lap_number` | decoded, offset confirmed at check C | shown in the wing slot, see below |
| Fuel arc | `fuel` | decoded, offset confirmed at check C | 0 to 1 bar, amber below 0.15 |
| Trip distance | `distance_traveled` | decoded, offset confirmed at check C | km or mi; fallback ∫ speed dt |
| Park brake lamp | `handbrake` | decoded, offset confirmed at check C | lamp on > 0.5 |
| Parallax and light | `g_lat` | verified | ring 2 px, wings 4 px |

### What the game cannot send
- **Coolant temperature arc** (top left). **Replacement A (recommended):** front tyre temperatures, mean of FL and FR, on the same arc and scale shape, decoded, offset confirmed at check C (units likely °F: step 1 checks against a known cold start). B: engine load = power ÷ learned peak power.
- **Oil temperature arc** (top right). **A (recommended):** rear tyre temperatures (RL, RR mean). B: torque ÷ learned peak torque (`torque`, decoded; fallback power × 60 ÷ (2π rpm)).
- **Oil pressure arc** (bottom right). **A (recommended):** torque arc, as above, which suits an engine famous for its 90% torque plateau. B: boost for turbo cars, hidden when the car never shows boost.
- **Outside temperature** (left) and **clock** (right). Settled on 2026-12-22 (`readouts.rs`): in an event the lap and the race position; in free roam the average speed and the time driven. The line under the gear is the lap timer in an event and "TRIP A" with the distance in free roam, the two pages of photos 14 and 1. The PC's clock is out: a cluster never reads the wall clock (closing checklist, line 19), the game sends no time of day, and render code may not ask Windows for it.
- **Tire Pressure page** (Status menu). **A (recommended):** a four-corner tyre-temperature figure on the real meter's own top-view car icon (R8), four discrete steps with a 150 ms crossfade plus a numeric step so colour is never the only cue. B: per-wheel slip ratio on the same icon.
- **Oil level, oil maintenance, door and seat-belt lamps, master warning, trip fuel consumption and range.** Dropped. Their space goes to the stopwatch line and the icon above. No fake warnings.
- **Drive-mode selector (AUTO, NORMAL, SPORT, WET).** The game has no mode. **A (recommended):** a user face setting (`config.extra`, default SPORT) shown in the mode pill. B: the pill reads WET automatically while `puddle` reports a wheel in water (decoded), as a playful nod; the face does not change.

## 6. Edge cases
- **max_rpm 0 or tiny:** hold the last good scale; below 1,500 draw the AUTO scale to 8,000 and hide the red zone.
- **Idle near max:** the knee rule still holds; if T ≤ K + 1,000 fall back to AUTO.
- **12,000+ rpm:** E 14,000 gives 21.4°/1,000 on AUTO: label every 2,000 above 10 if numerals collide (step 1 measures). **Diesels (4,500):** E 5,000 at 60°/1,000: label every 500 with minor ticks.
- **EVs** (one gear, no idle, odd rpm): AUTO face only; no SPORT top until power peak is learned; gear shows D.
- **Reverse, neutral, gear above 10:** R shows in the R N D row; N row in neutral; gears over 10 show the number with no row.
- **Units:** km/h or MPH label under speed (real car does both); power not shown.
- **Limiter bounce of about 50 rpm a frame:** red band uses hysteresis (on at red zone, off 150 rpm below); speed digits are not affected.
- **Spikes and crashes:** clamp needle rate to 1,000°/s; the ghost ignores drops while `race_on` toggles.
- **Airborne:** rpm flares; the ghost logic still holds, nothing special.
- **Stale or paused stream:** the app hides the dash; a resume shows no start-up sequence (only the first race start does).
- **Palette extremes and random palettes:** needle, ghost, stage colours and band are palette roles; the red band uses `warning`/red role only.
- **Font swap:** numerals stay upright (never rotated), as on the real face, so any font works.
- **Reduced-flash mode:** strip breathes at 2 Hz; the red band ramps, never blinks.
- **Colour vision:** stages also show as a growing arc length of the band (stage 1 a quarter, stage 2 half, red full), so colour is not the only cue.

## 7. Signature moments
The real car has no LED strip: its shift cue is the band colour. The house rule lets only the shift strip strobe, so the strip must exist.
- **Limiter A (recommended): the ring's 12 lit slots are the strip.** The five slots on the right arc (from 12 to 4 o'clock) light outside-in as the band stages advance, and only they strobe at the limiter (10 Hz, 50% duty; 2 Hz breath in gentle mode). The band itself goes green, amber, red as a steady ramp. Faithful to R4 and R11, and the strobe area is tiny. Needs the slotted ring (LIBRARY GAP below).
- **Limiter B:** the brief's straight shelf of slim bars above the ring (AiM/Bosch). Clear, but it is an addition the real car never had; if kept, make it thin and dark-glass so it reads as an option, not as LFA.
- **Gear change A (recommended): the real Rev Peak ghost.** The needle snaps down on the spring, the opposite-colour ghost holds the peak 0.5 s and fades; the gear numeral swaps with a 60 ms crossfade. This is the LFA's own moment.
- **Gear change B:** the band's colour resets from red to the stage of the new rpm with a 120 ms crossfade while the ghost holds: the band visibly "breathes out" on each upshift.
- **Menu moment (OSD open):** the ring slides RIGHT on the 12 rad/s spring by about 0.23 of its diameter (110 px for Ø480), the side wings follow, and the OSD takes the left, as R3.

## 8. What it needs from the 4K library
Kit on the PR #18 branch (`kits.rs`, `assets/clusters/lfa_v10_nurburgring/prebuild/manifest.json`):
- Swatch `spun_titanium` (Blender disc, 4096², with normal and rough/metal/height): the ring's circular grain and its tangential anisotropy.
- Sprite `titanium_ring_480` (Blender, 496 px at 1:1, three keys: rest −135°, swing −160° and −110°): the floating 480 px ring, 24 px wide (r_in 216), no face or pivot. The 24 px width (0.10 of radius) agrees with the photos (0.07 to 0.11); keep it.
- Shared parts it can reuse: the car-logo set for the start-up and shut-down logo (photo 9), the family's sapphire cover glass is not used (the LFA has a flat clear cover; the kit's `OpticalGlass` computes reflections).

Still needed:
LIBRARY GAP: the 480 px ring with 12 through-slots at 30° (each about 3 × 14 px at Ø480; Our reading from photos 1 and 3, step 1 measures), as a sprite in the same three keys plus a separate slot alpha mask, so the TFT light (white ticks, the red end mark, the strobing strip of section 7) shows through the metal. Blender, re-render of `titanium_ring_480` with the slots cut. Layout-independent: the diameter is fixed by the brief.
LIBRARY GAP: the ring finish as the real car has it, satin silver to light champagne (photos 1 to 3 do not show strong circular grain): a second material swatch `satin_champagne_aluminium` 4096² disc, Blender, so the board can pick the true finish against `spun_titanium`.

## 9. Departures and open questions for the board
1. **Attack mode (throttle-triggered rotation, 363 ms) is an invention.** The real car changes face by drive mode. Recommend: drop the rotation; ship the two real faces (SPORT default, AUTO) as a setting, with an optional auto-switch to SPORT on the brief's 0.4 s intent rule done as a 250 ms crossfade, never a rotation. TJS wants the actual hardware, and a rotating scale misreads for a third of a second.
2. **Four motion ghosts above 180°/s are an invention.** Replace with the real single Rev Peak ghost (4.2).
3. **Red bath at 92% to 30% alpha:** the effect is real (a full red band) but the real band is opaque and starts at the red zone. Keep it as a steady ramp to ≤ 30% alpha from the red zone (house rule wins), with the one-frame blink left out. Add the real green and amber stages, same rule.
4. **OSD glide direction:** the brief says 160 px left; the real ring moves right by about 0.23 of its diameter. Recommend right, about 110 px.
5. **Lap wing and tyre quad:** half real. The real car has a stopwatch and a Status menu with tyre pressure. Recommend: stopwatch in the centre stack as the real car places it, lap list and tyre temperatures in the side-wing arcs and the car icon (section 5), not as separate glowing wings.
6. **Typography:** the real numerals are upright, regular-width, wide-aperture sans; the gear is a bold regular-width sans, not condensed. The brief's Saira Condensed 800 gear and Barlow Semi Condensed numerals are condensed. Step 1 compares Saira (regular width) and Titillium Web against photo 3 at full size; the font stays swappable.
7. **Needle style:** the brief's wedge from R 0.72 with a white edge is not the real line needle. Recommend the thin tapered line from r 0.25 (AUTO) or the disc edge (SPORT), colour presets Blue, Red, White as palette roles.
8. **LED shelf** (16 bars, 26 × 760) is not on the car: section 7 option A replaces it with the ring's slots.
9. **Rank 5 crest "low inside the ring":** the real centre has no crest; put the logo zone in the start-up and shut-down only, or low in the black disc in AUTO as an option.
10. **Open:** NORMAL and WET face looks, the start-up timing, the slide timing and whether the ring slots are cut or printed: step 1 needs a good owner video (frame-step at 30 fps).
11. **Sibling distinction:** `ValkyrieLmp1` is a wheel OLED with an 11,100 rpm blue tach and ten blue LEDs; `PaganiHorologerie` is twin analogue dials with skeleton portholes in fluted aluminium. This dash is one central round TFT dial in a single moving metal ring with a white SPORT face: at thumbnail size the white annulus and the sliding ring are unique in the category and the family.

## 11. Measured on the photos (2026-12-22, for board v4)

**Computed** from photo 1 (SPORT), photo 13b (`ref_13`, the evo press photo: straight on, the best for proportions) and photo 15 (`ref_15`, two owner cars). Lengths are in RO, the ring's outer radius (1.00). At this dash's RO of 270 px, 0.01 RO is 2.7 px.

### 11.1 The ring, from the outside in
| Part | Radii | What it is |
|---|---|---|
| Outer bevel | 1.00 to 0.926 | A cone falling outward, satin with a fine sandy grain. |
| Crest | 0.926 | Where the two bevels meet: one crisp edge, no flat land and no dark gap (`ref_13` unrolled at 4x, confirmed on photo 2). |
| Inner bevel | 0.926 to 0.895 | A smooth satin slope facing the display. |
| Barrel | 0.893 to 0.850 | Six pale concentric steps going down to the glass, luminance 0.10 to 0.17, parted by thin low-contrast lines at about 0.07. The lit face mirrors in it. |
| Glass edge | 0.845 | A thin glossy lip, then the display. |

- **The light (`ref_13`, luminance by clock position, 0 = 12 o'clock):** one bright window at the left explains all of it. The outer bevel is near black except from 255 to 300 degrees, where it is 0.58 to 0.99 with hard edges. The inner bevel answers on the opposite side: 0.79 at 125 degrees and 0.17 to 0.58 from 75 to 155, else 0.01 to 0.06. The steps stay at 0.04 to 0.10, with humps to 0.34 at 105 to 135 and to 0.21 at 275 to 345.
- **The 12 marks are round-ended light pipes in raised metal lugs**, not printed ticks. A pipe runs from 0.909 to 0.978 and is 0.016 wide. It starts on the inner bevel and crosses the crest. Its lug is 0.040 wide, stands proud of the rim by about 0.016 and has a bright top and a dark side.
- **Which pipes are lit:** white from the scale's start to its end, red at the scale's end (2 o'clock in SPORT, 4 o'clock in AUTO), dark beyond it. In `ref_13` the 5 o'clock pipe is dark because the scale ends at 4 o'clock.
- The black line and thin white band outside the white face in photo 1 are the face mirrored in the barrel, seen from the lower left. They are not drawn on the display.

This replaces "a narrow band with 12 through-slots" in R4 and section 8.

### 11.2 SPORT face (photo 1)
- Disc 0.574, with a blue glow at its edge that fades inwards over 0.087. Numerals centred at 0.667, cap 0.094, stroke 0.147 of the cap.
- Majors 0.841 to 0.755; half ticks 0.821 to 0.760, blue-grey; a fine tick every 100 rpm, 0.777 to 0.766.
- The red sector fills the whole annulus from 9 to 10 and pales towards the disc.
- **The needle is long** (this corrects R9): it starts under the gear at 0.10, fades out of navy, is widest at the disc's edge and ends in a point at 0.766. It passes behind the speed.
- Centre stack, from the dial's centre downwards: speed -0.40 to -0.23, unit -0.20 to -0.16, rule -0.13 (half-width 0.276), gear -0.09 to +0.09, SPORT +0.11 to +0.16, two trip rows down to +0.37.
- **Red bath (photo 14):** the whole annulus turns red; the numerals and ticks stay black, with white halos.

### 11.3 AUTO face (`ref_13`)
- A flat steel-blue annulus, rgb (52, 95, 124), with a hard outer edge at 0.763 and a soft inner edge from 0.65 to 0.53. Fine ticks stand just outside it in the black band.
- The red band sits outside the ticks, 0.795 to 0.84. The green and amber Rev Indicator bands use the same track (photo 15, left).

### 11.4 Side gauges (`ref_13`)
- The outer line is the ring's own outline slid sideways by 0.39. It has horizontal hooks at its ends and, at the top, a red shoulder that turns in to the last label.
- The fill is a bar 0.048 wide with horizontal ends, just inside that line. Labels with short dash ticks, and the icon, sit between the bar and the ring.
- Label cap 0.048 for the end values and 0.037 for the ones between; the middle reading is 0.066.
- Brightness: the outline is dim (luminance 0.02 to 0.10) and its red shoulder dimmer still (0.04 to 0.06); the bars and the lettering carry the light. Nothing dark stands behind the empty part of a bar.
- The fuel pump is a solid sign with a window, its hose on the right and an arrow to the filler side.

### 11.5 Type
Every family of the pack was laid over the photos' own glyphs and ranked by overlap (0 to 1). All three choices are OFL.
- **Thin set, Saira 500:** the speed (overlap 0.85, first of all families) and the numerals of the white and the red face (stem 0.14 to 0.16 of the cap on photo 14; Saira 500 has 0.164). Labels and the stopwatch take Saira 600, for the glance size.
- **Bold set, Inter Tight 700:** the gear, the R N D row and AUTO's numerals. Geist 800 comes first (0.85) and Inter Tight 800 next (0.83), but the kit loads Geist only up to 600, and the photos' bloom thickens the strokes.
- **SPORT, Saira Semi Condensed 700:** cap 14.9 px and 59.5 px wide on the board; it is as bright as the gear.
- The lettering is blue-white on SPORT (photo 1) and white on AUTO (`ref_13`, photo 3).

### 11.6 The red face (`ref_14`)
- A flat, deep red: sRGB (187, 0, 1), luminance 0.11. No gradient and no orange.
- Black numerals with the thin set's stem, each in a white edge as wide as the stem (0.16 of the cap on every side). The numbered ticks have the same edge, the half ticks a pink one, and there are no 100 rpm ticks. With this edge the numerals pass at the glance size (2.9 to 5.0:1); with the thin edge of the first drawing they did not.
- The needle turns red there and vanishes over the face. Ours stays blue.

### 11.7 The ring's marks at rest
On photos 1 and 3 and on `ref_13` the pipes are lit white from the scale's start to its end, red at its end and dark past it. They are the brightest thing on the ring in every light.

## 12. Housing in the wheel delete
TJX, 2026-12-16: "each scrim and dash fit is custom for each dash we make". An OEM cluster keeps its own finish (Lead · Design, 2026-12-16), so the housing is the LFA's own binnacle.

- **What the car has** (photos 10, 17 and 20): a small, tight, rounded hood wrapped in dark grey leather. Inside it is a deep, unlit black well, and the meter seems to float in it. There is no trim ring, bezel or carbon round the glass.
- **Ours:** a flat black-glass panel in the binnacle's opening, `#000000` where nothing is lit, under the hood's own lip. The one metal part is the moving ring. The factory dials are covered completely, on every car.
- **Not used:** a carbon blanking plate or fasteners. The LFA has none here, and a second hardware object would compete with the ring.
- The housing draws only when `housing::shown` says so. The panel, its fit per car and its runtime are Orchestrator · Scrim & dash fit's; the compact layout for the 1200 x 540 box is this dash's.

## 10. Sources
**Maker material and manuals**
- Lexus GB press release, 21 Oct 2009 (full text): https://lexusenthusiast.com/2009/10/21/full-lexus-lfa-press-release/
- Toyota global release, 21 Oct 2009: https://global.toyota/en/detail/308263
- LFA owner's manual OM77021U (2011): https://assets.sia.toyota.com/publications/en/om-s/OM77021U/pdf/11LFA_OM77021U_101207.pdf
- LFA Nürburgring Package supplement OM77029U: https://assets.sia.toyota.com/publications/en/om-s/OM77029U/pdf/LFA_OM77029U.pdf
- Nürburgring Package details (Lexus Europe release quoted): https://lexusenthusiast.com/2011/02/22/full-lexus-lfa-nurburgring-package-details/
- Lexus USA newsroom, 2012 LFA Nürburgring Package (headline only loaded): https://pressroom.lexus.com/lexus-introduces-2012-lfa-nurburgring-package/

**Reviews and features**
- evo, "Lexus LFA rev counter: Art of Speed", 2020: https://www.evo.co.uk/lexus/lfa/202607/lexus-lfa-rev-counter-art-of-speed
- Car Design News, "Lexus LFA Dials (2010)": https://www.cardesignnews.com/cars/lexus-lfa-dials-2010/506171
- Jalopnik, first look, Oct 2009: https://jalopnik.com/lexus-lfa-all-digital-tach-speedo-first-look-5387089/
- "The Lexus LFA's 10-Part Harmony", Yahoo Autos syndication, Feb 2023 (publisher to confirm at step 1): https://autos.yahoo.com/lexus-lfas-10-part-harmony-201300722.html
- Kaizen Factor, "The LFA's cluster including the nuts and bolts", May 2010 (Yazaki, Gazoo/Response translation): https://kaizen-factor.com/the-lfas-cluster-including-the-nuts-and-bolts

**Owners and video**
- ClubLexus thread on the moving ring: https://clublexus.com/forums/lfa-model-2012/463002-this-is-something-cool-that-the-lf-a-has-that-ferrari-doesnt-have.html
- Yazaki booth meter demo, Tokyo 2009: https://www.youtube.com/watch?v=51U1KiNUlTo
- ClubLexus gauge video threads (leads for step 1): https://www.clublexus.com/forums/lfa-model-2012/593293-lexus-lfa-gauge-cluster-video-vip-auto-salon.html and https://www.caradvice.com.au/105751/video-lexus-lfa-launch-control-tachometer-close-up/

- Car Design News meter photo, 3000 x 2001, AUTO face (viewed in the browser on 2026-12-22, not saved; its ring is almost black, so it shows the marks but not the metal): on the Car Design News page above
- `ref_13`, evo press photo, and `ref_14`, `ref_15`: rows in the FH6 drive's `SOURCES.md`

**Photos:** Wikimedia Commons files listed in section 2 (CC BY 2.0 and CC BY-SA).

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, Supercar row, Flash and telemetry), `CLUSTER_PROMPT.md`, `docs/design/families/classic-analog.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, PR #18 branch `origin/claude/project-thread-ib67x9` (PREBUILD.md, kits.rs, manifest), sibling notes `valkyrie_lmp1` (branch rck9qi) and `pagani_horologerie/RESEARCH.md`.
