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

## Recovered category research (historical, PR #89)

Source commit: `b23a14e8d3d4bb9053d5009686cd090cbb5cefb6`, original research blob: `ec49d575e5095aaaac7134b37d3aeca499c60b71`. The earlier category research below contains useful photographic observations, citations, calculations and prebuild evidence missing from this rewritten page. It records the earlier design only; current TASK, AGENTS, spec and later recorded review decisions govern. Earlier action items, board choices, approvals, and statements that an older section wins are not reinstated. No visual sign-off or fresh validation is implied.

````markdown
## 11. Step 1 check (orch-supercar, 2026-12-08)

Labels as above. **Cited** here means read on the page named on 2026-12-08. **Seen (ref N)** means looked at by eye in `D:\FH6\dashes\lfa_v10_nurburgring\research\references\ref_NN_*` today. Hex values are estimates from camera photos, so they carry the camera's tint.

**What this pass could not do.** The owner's manual PDF and the manualslib pages refused the fetch (403 and 410), so every "manual" fact below is still the 2026-11-28 summary, not a re-read. Video is not downloaded, so there are no frame-stepped timings. Both stay open in 11.7.

### 11.1 Facts re-checked

| Fact | Old status | New status | Source |
|---|---|---|---|
| R1 LCD plus colour TFT plus motor-drive ring, one dial | Cited | Holds in part. HotCars says the cluster "had various themes for the different drive modes" and that the wheel display switch "would instantly shift the tachometer to the side and open up a side menu". (Earlier wording "moves around depending on the driving mode" is not on the page; ring-follows-drive-mode is Our reading.) | [HotCars interior](https://www.hotcars.com/lexus-lfa-interior-every-gearhead-dream/) |
| R2 the ring is a motor-driven part | Cited | **Contested.** One slideshow says the meter is "only graphic, and has no physically moving parts". Car Design News, a Yazaki show report and an owner say the metal ring moves. Photos 2 and 3 show the ring as a solid 3D object with its own glare, not a drawn one. Keep "physical ring", note the dissent. | [ClubLexus slideshow](https://www.clublexus.com/how-tos/slideshows/10-coolest-unknown-features-of-the-lfa-533942) against the R2 sources |
| R3 ring slides right, menu on the left | Cited | Holds; evo says "the big dial smoothly, electrically eases across the display area when you call up the main menu", and HotCars agrees in substance. Distance and timing still open. | [evo](https://www.evo.co.uk/lexus/lfa/202607/lexus-lfa-rev-counter-art-of-speed) |
| R4 ring finish "satin silver to light champagne" | Cited | **Corrected.** In every lit photo the ring body is dark gunmetal to bronze (about #5A5250 in ref 1, darker still in ref 3 and ref 15) with bright specular lips on both edges. Only the 12 marks are white. The press shot (ref 13) shows chrome-bright outer lips on a dark body. Not silver, not champagne. | Seen (refs 1, 3, 13, 15) |
| R4 ring width 0.07 to 0.11 of the outer radius | Cited | **Widened to about 0.10 to 0.14.** Ref 13: outer radius about 224 px, inner edge of the metal about 202 px (0.10). Ref 15 left: about 287 px and 246 px (0.14, the dark gap included). The prebuilt 24 px at Ø480 (0.10) is the thin end. | Computed from refs 13 and 15 (pixel readings by eye, plus or minus 3 px) |
| R4 the 12 marks are lit slots | Our reading | **Better supported.** They are white and equally bright in AUTO (ref 3, ref 13) and in SPORT (ref 1) while the ring body stays dark, and the dark-display photo shows them as notches. Still no close-up that proves cut slots against printed marks. | Seen; unconfirmed |
| R5 AUTO face: black, blue glow from the rim, 0 at the bottom, 6 at the top, 300° | Cited | Holds. Extra: the face is a radial gradient, near-black centre to a blue-white rim glow (about #3C4DA8 at the rim, #05060F at the centre); a fine dotted minute track runs round the rim; every 1,000 rpm has a bright dot tick on the numeral circle. | Seen (refs 3, 13, 15) |
| R6 SPORT face: white, 8 at 12, 0 to 4 compressed | Cited | Holds. Also: printed numerals are 0, 2, 4, 5, 6, 7, 8, 9, 10, with small ticks at each 500. Seen again in the red-bath still (ref 14). | Seen (refs 1, 14) |
| R11 Rev Indicator values in photo 2: green 6000, amber 7600 | Cited | **Corrected.** The menu in ref 2 reads **8000** under the green ring and **7600** under the amber ring (7600 is the selected box). "6000" is not on the photo. Which of the two numbers belongs to which stage is not settled by the picture. | Seen (ref 2) |
| R12 red bath: the whole band turns red | Cited | **Now seen in a photo.** Ref 14: SPORT at 171 km/h, the whole white annulus is a solid red, about #CC1418 to #D8222A, with white numerals and ticks, and the black disc stays black. In AUTO the red is an outer arc only (refs 3, 15). | Seen (ref 14) |
| R13 cold red zone, 4,400 to 9,000 | Cited | Holds, and the creep is visible. Ref 3 (70 F, cold): red from 4.4. Ref 15 left (73 F): red wedge from about 8.4. Ref 15 right (82 F): red wedge from about 9.0. | Seen (refs 3, 15) |
| (new) yellow outer arc in ref 15 left | none | A yellow band follows the outer rim from about 6.3 to 10 over the red wedge. Not explained by any source. Our reading: a Rev Indicator stage (amber) or the warm-up marker. Open. | Seen (ref 15) |
| R8 centre stack | Cited | Extended. The trip block in AUTO is "RANGE 36 km / 364 km" (ref 13) or "Avg 6.5 MPG / 397 miles" (ref 15); "TRIP A 0.0 km / 0 km" in SPORT (ref 1). Under the speed in SPORT sits a thin **yellow-green line** with a small sun-like icon (ref 14, "Speed Ind"). The stopwatch carries "Start" and "Reset" arrows (ref 14). The gear row is "R N 1": the active item is large and white, the others small and dim, so in neutral N is large and R and 1 are small. A small top-view car icon with a door-open orange tick sits right of the gear. | Seen (refs 13, 14, 15) |
| R9 needle colours Blue, Red, White | Cited | Seen again: blue (ref 1), light blue (ref 2), orange-red (refs 3, 13), orange-yellow (ref 15 left). The needle is a thin tapered line with a soft glow. | Seen |
| R10, R11, R12 manual lines (Rev Peak 0.5 s, stages, red ring) | Cited via summary | Not re-read (PDF refused). Carried. | manual OM77021U |
| R16 0.6 s idle to 9,000 and Polyphony Digital | Cited | Holds: evo says the V10 can "go from idle to 9000rpm in 0.6sec" and the display had "design and programming help" from Polyphony Digital (not "chief engineer's team worked with"). | [evo](https://www.evo.co.uk/lexus/lfa/202607/lexus-lfa-rev-counter-art-of-speed) |
| R17, R18 Nürburgring Package leaves the meter unchanged | Cited | **Unconfirmed** at the linked page. Openers confirms only: in SPORT the 8,000 mark sits at 12 o'clock, and 9,000 rpm is the redline. It does not say the N package leaves the meter unchanged, and the Lexus Enthusiast N-package page does not mention the meter either. "Unchanged" is Our reading (no source shows a different meter). | [Openers](https://openers.jp/en/car/16340) |
| In SPORT "the tach doesn't show the lower numbers" | none | Agrees with R6 (only 0, 2, 4 printed below 5). | [ClubLexus slideshow](https://www.clublexus.com/how-tos/slideshows/10-coolest-unknown-features-of-the-lfa-533942) |
| Newer LFA | none | A new LFA concept (Goodwood 2026 show per the linked page; the 2025 Commons interior photo is not on that page, unconfirmed) exists. Not the target: this dash is the 2010 to 2012 car. | [Lexus UK magazine](https://mag.lexus.co.uk/reinventing-the-speedo) |
| Brief claims: attack-mode rotation, four ghosts above 180°/s, 16-LED shelf, 363 ms, 92% | invented | Still no source anywhere. Nothing new supports them. | section 9 |

### 11.2 Reference photos

Folder `D:\FH6\dashes\lfa_v10_nurburgring\research\references\`, hashes in its `SOURCES.md`. 15 image files.

| File | What it shows |
|---|---|
| ref_01_sport_white_face_129 | SPORT white face, blue needle, red sector 9 to 10, both wings. Best geometry. Show-case glass reflections across it. |
| ref_02_auto_face_rev_indicator | AUTO face, ring slid right, Rev Indicator menu with 8000 and 7600, light-blue needle |
| ref_03_auto_face_main_menu | AUTO face, main menu, red outer arc from 4.4, orange needle, stopwatch, warning lamps; 5184 px, sharpest and best lit |
| ref_04, ref_05 | crops of 1 and 2 |
| ref_06, ref_07 | N-package interior press (small; meter not legible) |
| ref_10, ref_11, ref_12, ref_17, ref_20 | cabin and binnacle hood, display off (ref 17 is CC0) |
| ref_13_auto_face_press_evo | Press-quality AUTO face, ring centred, whole cluster, with wheel and paddles. The best shot of the ring as an object. |
| ref_14_sport_face_rpm_automotiveaddicts | SPORT face in the full red bath, speed-indicator line, stopwatch. 575 px video still. |
| ref_15_adaptive_tach_clublexus | Two owner videos side by side: AUTO in MPH, the creeping red zone, the yellow arc, the thick gunmetal ring and full wing outlines |

Six of them (1, 2, 3, 13, 14, 15) show the display lit and legible.

### 11.3 What the photos show

- **Layout.** One big round dial, the ring Ø about 0.70 to 0.72 of the full display width (refs 13, 15: 448 of 640 px, 575 of 800 px). The wings are two shallow D-shaped panels that hug the ring on both sides, each with a bar arc along its curved side. Computed from refs 13 and 15.
- **The disc.** A black disc inside the scale, radius about 0.60 of the ring's outer radius. Numerals sit at about 0.68, the white annulus (SPORT) fills 0.60 to about 0.93, the ring body is outside that. From the 2026-11-28 fit on ref 1, matched again here.
- **Type.** Numerals: upright, regular weight, wide round sans, a geometric humanist look with a single-storey 3 and open 6 and 9 (refs 1, 3). Speed: the same face, larger, regular weight. Gear: the same face in bold. Labels (km/h, SPORT, TRIP A): small, medium weight, upper and lower case for units ("km/h", "r/min") and capitals for mode words (SPORT, AUTO, PARK BRAKE). Mode word: white type in SPORT, an inverted white pill with dark type in AUTO. Menu: sentence case ("Rev Ind", "Lap Timer").
- **Colours (estimates).** AUTO face centre #05060F, rim glow #3C4DA8 to #6C7CD0. Numerals and ticks #F2F4FA. SPORT face #F6F7FA, numerals #1B1B1D. Red sector in SPORT #F2501A (ref 1); red bath #CC1418 (ref 14). AUTO red arc #F0401A, bright core #FF6A2A. Needles: blue #2B6BFF, orange-red #FF4A1A, white-blue #CFE4FF. Wing arcs: fill #AEC4F0 on a dark-navy track. Menu highlight #A8B4F0. Ring body #5A5250 with white lips. Warning lamps are orange or red (ref 3), and the speed-indicator line is yellow-green #D8E040 (ref 14).
- **Line weights (at ring Ø 520).** Major ticks about 3 px, minor ticks 1.5 px, dotted rim track 1 px dots. Needle about 3 px at the tip, 5 px at the root. Rule under the speed about 2 px. Wing arc bars about 14 px.
- **States.** NORMAL and WET were not found in any photo. The ring finish does not change by mode.
- **Glow.** Soft but small. The AUTO face has a wide blue edge glow; the numerals have none; the red arc has a thin hot core with a soft outer edge (ref 3).

### 11.4 Five-golden inspection

Looked at on 2026-12-08, from `tests/golden/images/`. The first four are the 4K frames' cockpit crops as the harness stores them.

- **LiquidGlass_02_mid_cruise.** Take: one hero zone with a calm, uncluttered black field. Do not copy: floating glass pills and domes, the blue ribbon. The LFA has no glass objects; its one physical part is the metal ring.
- **PorscheAnalog_02_mid_cruise.** Take: how a hardware dial with a tick ring and a numeral circle reads at a glance, and the premium dark bezel finish. Do not copy: five separate round gauges across the width, the hub cap and orange needle, the hub gear plate. The LFA is one dial in one ring with no hub.
- **BoschDdu_02_mid_cruise.** Take: dense numbers made clear by hard grouping and one cool-blue accent. Do not copy: the boxed rectangular housing, the LED row on top, the panel columns.
- **RetroCyber_02_mid_cruise.** Take: how a sharp black cavity makes light read bright, and a big simple gear numeral. Do not copy: seven-segment glyphs, scanlines, a chevron arc, the cyan-on-black monochrome. The LFA is soft, round and full colour.
- **Gt7HoodPro_hood_02_mid_cruise.** Take: very sparse, wide, low placement; one clean gear numeral beside the speed. Do not copy: the frameless flat strip. The LFA is a round dial.
- **Sibling checks.** `Gt3RsApogee` (board v4, `02_mid_cruise_crop.png`): a dark hubless dial with a gold craft on the rim, a big gear numeral filling the dial, a docking strip. The LFA is told apart by its white mass (SPORT) or its blue-black glowing face (AUTO), its two D-shaped wings, a metal ring with 12 white marks and its stack of speed, rule and gear in a black disc. Not a craft on the rim, no dock, no attitude ball.

### 11.5 Kit & Prebuild Reuse Gate

- `KPR1`: yes. `git show origin/main:assets/clusters/lfa_v10_nurburgring/prebuild/manifest.json` (fetched 2026-12-08) and the worktree copy hold two items: swatch `spun_titanium` (4096², with normal and rough/metal/height maps) and sprite `titanium_ring_480` (three keys, 496 px, 24 px wide, no face). Drive `lfa_v10_nurburgring/prebuild/` not opened from here. Looked at `prebuild/sheet.png`: the ring is a thin **polished-chrome** band and the swatch is warm grey **spun metal**.
- `KPR2`: yes. Kit mapping: `TickRing`, `SegmentedBar` (tick marks, arcs, ring slots), `OpticalGlass` (flat clear cover, one reflection), `Brushed` and `Gradient` paints (ring, faces), `Spring` and `Hysteresis` (needle, bands), `anim::Tween` (face crossfade), `StrobeClock` (limiter strobe on the ring's marks), `noise` (none needed), `Pool` (legibility backing for the stopwatch), `CarLogo`/`LogoIndex` (start-up and shut-down mark), `Color`/`Oklch` (face gradients). No fluid, no particles, no mesh.
- `KPR3`: partly. Reusable: `common/speed.rs` (`TabularSpeed`), `common/hero_gear.rs` (`HeroGear`), `common/label.rs` (`micro_label`, `logo_zone`, `metric`), `common/tyre_slip.rs` (`TyreSlipQuad` for the corner figure), `common/bezel.rs` (`over_clear`, `level_alpha`), `housing.rs` (`default_for`, `shown`), `review.rs` (the four states and the sequence). **Not reusable as it stands: `common/needle_dial.rs`.** It has two scales only, a 270° symmetric sweep and the Porsche track layout. The LFA needs a 300° AUTO scale and a two-slope SPORT scale (section 4.1). Its `Afterimage::Lfa` draws four ghosts above 180°/s, which is the invention of section 9; the real ghost is one needle held for about 0.5 s. Its default `LimiterCue::RedWash` ramps from 92%, which is also invented. Smallest fix: add a third `DialMode` and a second `Afterimage` variant to the shared file (a shared-code request for the coordinator), or keep the scale maths private in this dash.
- `KPR4`: yes. Reuse `tools/asset-forge/src/hero/` (`Part::ring`, `Mat`, `Rig`, `Scene`) for the new ring; no hand-written bpy. No shared prebuild fits (the chrome and liquid-glass plates are not this finish).
- `KPR5`: needed. Two departures. (1) The ring with 12 through-slots in the real dark-gunmetal finish at a width of about 0.12R (the old LIBRARY GAP, now with a corrected finish; the prebuilt ring is thin polished chrome). (2) A SPORT-face white annulus that stays under the 0.20 relative-luminance static cap (11.6, open ruling 1). Both are written up here; no new optical effect is proposed, so `docs/specs/optics.md` is not touched.
- `KPR6`, `KPR7`: NOT ASSESSED (no code yet).
- `KPR8`: NOT ASSESSED for new assets. The existing `titanium_ring_480` sprite is the wrong finish for this car (chrome, 24 px) and should not ship as the ring; `spun_titanium` is a swatch that may still do as the ring's grain if the finish is darkened. Both need a 1:1 look at build time.
- `KPR9`: NOT ASSESSED. Prompt rule for any ComfyUI step: raw material only ("dark bronze anodised aluminium, fine radial machining"), never "dial" or "gauge".
- Findings:
  - `assets/clusters/lfa_v10_nurburgring/prebuild/sprites/titanium_ring_480_*.png`: wrong finish (bright chrome, thin). Smallest fix: re-render with a gunmetal material and 29 px band, 12 slots cut (the asset note in section 8).
  - `crates/fh6-clusters/src/common/needle_dial.rs`: `Afterimage::Lfa` and the 92% red wash encode the brief's inventions. Smallest fix: leave them for other dashes; this dash does not use them.

### 11.6 Three directions and a recommendation

All three keep the real meter as the base: one round dial in one dark metal ring, two faces, the ring sliding for the OSD. They differ in the idea laid on top. None is a craft on a rim, a dock, a lap ribbon or a twin-dial row.

**A. "Two faces, one ring" (recommended).** The meter as the car has it. AUTO (black face, blue rim glow, red outer arc) is the cruise face; SPORT (the white annulus, 8 at the top) is the pull face; the user can pin either. A learned peak-power rpm sets the SPORT top numeral. The ring's 12 marks are the shift strip: the five on the right arc light outside-in with the Rev Indicator stages, then strobe at the limiter. The Rev Peak ghost holds 0.5 s after an upshift. The red bath is a steady fill, held to the house limit. Driving job: read the needle against the numerals and the gear at one glance, then shift on the marks. Told apart: the white mass and the ring's 12 white marks.

**B. "Face follows intent".** Same parts as A, but the face crossfades by itself over 250 ms: AUTO below 60% throttle or 55% of max rpm, NORMAL between, SPORT when the driver is hard on it for 0.4 s, numerals growing bolder by stages as the real car does by mode. Wings dim in SPORT. Driving job: the dash gives up detail and leans on the big numerals when the driver is busy. A research idea of ours, not found on the car. Risk: a face change in a corner; keep it off while steering input is above 40% and add a setting that pins a face.

**C. "Shift memory".** A, plus the last three upshift peaks kept as three thin tick marks on the band for 10 s each, so the driver sees whether the shifts land on the same rpm. The Rev Peak ghost becomes a short history instead of one hold. Driving job: shift consistency on a lap. Our idea; the real car holds one ghost only. Risk: clutter on the band; it fades fast and can be switched off.

**Recommendation.** A, because the target is the real LFA meter and the owner rejected a build that was "nothing like the real life version". Take B's crossfade as the way the mode setting changes face, and keep C as an off-by-default option. Gear rank-1 and the house limits shape the details below.

**Proposed zone table (cockpit view).** Envelope 1440 x 560 from (1200, 1515), anchor (1920, 1835). Ring centre C = (1920, 1795) so the ring (Ø 520, R 260) spans y 1535 to 2055 inside the envelope. Offsets are from C in local 4K px; the board and the real car's proportions win where they differ. The whole display is about 770 px wide, so the slide and the OSD menu fit in the envelope.

| Rank | Part | Size | Position (offset from C) | Notes |
|---|---|---|---|---|
| 1 | Gear (bold, wide round sans) | cap 84, width about 70 | centre (0, +25), spans y -17 to +67 | the real car makes speed and gear nearly equal; house rank 1 makes the gear bigger. R N row small and dim at its sides (cap 20, x ±70) |
| 2 | Speed, tabular | cap 56 | centre (0, -75), spans y -103 to -47 | unit "km/h" or "MPH" cap 13 at y -35; rule 2 px, 220 wide, at y -22 |
| 3 | Rev scale and needle | R 260; numerals at 0.68R (177), cap 28; annulus 0.60R to 0.93R (156 to 242); ticks 1,000 major, 500 minor | centred on C | AUTO 300° (0 at the bottom); SPORT with 8 at the top (section 4.1). Thin tapered needle, from r 65 (AUTO) or r 156 (SPORT) to r 236, 3 to 5 px wide, soft glow |
| 3 | Red zone and bath | outer 0.74R to 0.93R in SPORT (ref 1); full annulus in the bath (ref 14) | on the scale | steady fill; counted in the red-area budget and held to 30% alpha unless the coordinator rules otherwise |
| 3 | Ring | Ø 520, band about 31 px (0.12R); 12 white marks, each 4 x 16 px, at 30° | on C | dark gunmetal, white specular lips; slides +120 px right with the OSD (about 0.23 of Ø) |
| 3 | Shift strip (ring marks) | the 5 marks on the right arc | on the ring, 12 to 4 o'clock | the only strobing part |
| 4 | Left wing: front-tyre temperature arc (top), fuel arc (bottom) | arc radius 300, stroke 14, each about 55° | top-left 10 to 9 o'clock, bottom-left 8 to 7 o'clock | tick labels cap 13; real car shows coolant here (section 5 replaces it) |
| 4 | Right wing: rear-tyre temperature arc (top), torque arc (bottom) | same | mirrored on the right | |
| 4 | Outside slot (left) and clock (right) | cap 26 | (-345, 0) and (+345, 0) | lap number or P-rpm on the left; local time on the right |
| 4 | Mode word, trip or stopwatch line | mode pill 72 x 20, trip line cap 16 | (0, +82) and (0, +116) | the black disc is 156 px in radius, so the trip line's chord at y +116 is about 210 px wide |
| 4 | Car icon with four-corner tyre figure | 60 x 110 | (+90, +25) | the real top-view icon; tyre steps drawn on it |
| 5 | Logo zone | 64 x 64 | (0, +135) inside the disc, AUTO only; start-up and shut-down centred at C | square emblem, mono white |

Unmistakable against `Gt3RsApogee` at thumbnail size: **one large mass of light (the white annulus, or the blue-black face with a red arc), a metal ring that is visibly offset from the wings when the OSD is open, and two D-shaped side wings.** Apogee is a dark dial with a craft on the rim and a docking strip; it has no ring and no wings.

**Open ruling 1 (needs the coordinator).** A real SPORT face is a large white area, about 107,000 px² at R 260 (1.3% of a 4K frame). The static-pixel cap in `DESIGN_BAR.md` section 4 is 0.20 relative luminance, which makes the "white" a mid grey (about #7B7B7B on screen). Options: (a) cap the white at 0.20 and let black numerals carry it (contrast about 5.6 to 1); (b) let the white run brighter but only while the SPORT face is live, with the idle dimmer and pixel orbit; (c) keep the white mass but make it a dimmed "paper" level that rises to bright on throttle only. Recommend (a) in the build, (c) as the tested alternative, and ask TJX if neither reads as the real car.

### 11.7 What the build thread can skip, and what is still open

**Can skip (settled by this pass):**
- Re-searching what the real meter is: hardware, ring, two faces, red bath, Rev Indicator, Rev Peak, cold red zone. Section 1 and 11.1 stand.
- The geometry fit: scales (4.1), disc 0.60, numerals 0.68, annulus to 0.93, ring Ø about 0.71 of display width, ring band 0.10 to 0.14R.
- The brief's attack mode, four ghosts, LED shelf, 363 ms, 92%: not on the car. Do not build them.
- Colours, type case and weights, line weights: 11.3.
- The five-golden and sibling notes (11.4), and the reuse gate (11.5).
- The first zone table (11.6): start the board from it.
- Photo hunting: 15 files are in the references folder with hashes.

**Still open:**
1. **Start-up timing, menu-slide timing and distance, AUTO to SPORT transition.** Needs a 30 fps owner video frame-stepped; video is not downloaded from here. The 0.23 of Ø slide is Computed from two photos only.
2. **Manual p. 58 to 72 wording** (Rev Peak 0.5 s, stages, needle colours): the PDF was refused. A person can open the PDF on the PC and read p. 71 and p. 70.
3. **Which number goes with which Rev Indicator stage** (8000 and 7600 in ref 2) and what the yellow outer arc in ref 15 means.
4. **NORMAL and WET face looks:** no photo found.
5. **Cut slots against printed marks** on the ring: no close-up.
6. **The idle rpm** of the LFA: not sourced.
7. **Whether the ring is moved by a motor:** sources disagree (R2). The build draws it as a physical ring either way; this only changes how heavy the shadows and parallax are.
8. **Open ruling 1** above (white face against the 0.20 cap), and the shared-code request on `needle_dial.rs` (11.5).
9. **Asset gap, corrected:** the 480 px ring with 12 slots in dark gunmetal at 0.12R, 3 keys plus slot mask. The old `satin_champagne_aluminium` swatch is no longer wanted (R4 correction).

### 11.9 Citation check (2026-12-08)

Every link in 11.1 was reopened. Photo-based rows labelled "Seen" were not part of this check (no link); the manual rows stay carried from the summary.

Corrections:
- R1 (HotCars): the quoted "moves around depending on the driving mode" is not on the page. Page says themes differ per drive mode and the switch shifts the tach aside and opens a side menu. Quote replaced; ring-follows-mode is Our reading. Label Cited kept for the side-menu part only.
- R3 (evo): wording was a paraphrase; real sentence now quoted. Holds.
- R16 (evo): "chief engineer's team worked with Polyphony Digital" not on page; page says "design and programming help" from Polyphony. 0.6 s figure present. Fixed.
- R17, R18 (Openers): Cited -> Unconfirmed for "N package leaves the meter unchanged" (page and the Lexus Enthusiast N-package page are silent); SPORT 8,000 at 12 and 9,000 redline confirmed.
- Newer LFA (Lexus UK): Goodwood 2026 concept confirmed; the 2025 Commons photo is not on that page, marked unconfirmed.

Confirmed unchanged: R2 (ClubLexus "only graphic, and has no physically moving parts" present), the ClubLexus lower-numbers row ("doesn't bother to show lower numbers"), R3 and R16 in substance. 3 rows confirmed as written, 2 confirmed in substance with the quote fixed, 3 corrected or relabelled (R1, R17/R18, newer LFA).
````
