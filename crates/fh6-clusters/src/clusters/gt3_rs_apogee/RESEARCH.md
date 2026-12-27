# GT3 RS Apogee: research note

Build #20, catalog row 54, category Supercar, Target `inspired`, family Classic Analog, view cockpit. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used below. **Cited**: read on 2026-11-28 in the source linked (most Porsche and spaceflight quotes were opened by the earlier web notes in `/mnt/project-files/dash-research/porsche-gt3rs-and-space-instruments.json` and re-checked by `verify_porsche-gt3rs-and-space-instruments.json`; where only the verify pass saw a page, the note says so). **Computed**: worked out here with `python3 -I` and numpy from the inputs shown. **Our reading**: a conclusion or proposal for this dash, open to the direction check. Anything marked *unconfirmed* is a job for step 1. The shared web-fetch budget ran out for most of this session, so several pages are cited from the verified earlier notes rather than re-opened.

## 1. The real display: parts kept, measured, and the departures

The real target is the **992.1 Porsche 911 GT3 RS** (world premiere August 2022), which is the game car `2023 Porsche 911 GT3 RS` (ordinal 3781; `data/car_profiles.json` gives it `CockpitAnchorY` 1830, `OemDashBinnacleOffsetY` 2, `OemDashWidthScale` 0.98). The 992.2 GT3 RS was still a prototype on 2026-11-28: Porsche's newsroom 911 page lists no such car, and evo (10 June 2026) only forecasts "a fully digital instrument panel" and "a Taycan-style curved display" for it (**Cited**, [newsroom 911 page](https://newsroom.porsche.com/en/products/911.html), [evo test-mule report](https://www.evo.co.uk/porsche/911-gt3-rs/207050/this-9922-porsche-911-gt3-rs-test-mule-might-be-hiding-a-secret); search titles of the same day still show only prototype and "about to get even better" stories). Step 1 re-checks whether a 992.2 GT3 RS has been shown; if it has, its cluster is the better real target for the turned scale.

### 1.1 What an owner recognises (feature inventory)

| # | Feature of the real car | Source | Kept as |
|---|---|---|---|
| K1 | **One physical rev counter in the middle**, "Seven-inch high-resolution screens flank the analogue tachometer". | **Cited**, [GT3 RS press kit (PCNA PDF)](https://newsroom.porsche.com/dam/jcr:46a23375-e7ee-4507-a577-d9761b784d33/992%20911%20GT3%20RS%20Press%20Kit%201.pdf) | The Ø500 rev counter in the middle with a detached part each side (attitude ball left, transfer plot right), standing where the two 7-inch screens stand. |
| K2 | **5,000 rpm at 12 o'clock** on the RS dial: "It's no coincidence that the 5000rpm marker is located at 12 o'clock on the rev counter. That's about where things get going." evo calls the cluster "a part-digital dash" and its driver's note praises the "ultra-simple dash display". | **Cited**, [evo GT3 RS review, updated 26 Nov 2025](https://www.evo.co.uk/porsche/911/gt3-rs) (re-read in the browser 2026-11-28) | Not kept: the dash turns the scale (K9). The classic position is an option (section 9). |
| K3 | **Scale to 10 with about 24° per 1,000 rpm**, a 240° sweep; 0 near 8 o'clock and 10 near 4 o'clock with 5 at 12. Porsche's GT3 document says the markings "run up to 10,000 rpm". | **Cited** for 0 to 10 and 24° ([PorscheAnalog RESEARCH.md item 4](../porsche_analog/RESEARCH.md)); "up to 10,000 rpm" in a Porsche PDF whose file is named for the GT3 RS but whose figures (375 kW at 8,400 rpm, six-speed manual) are the 992.1 GT3's, [PAG-911-GT3-RS-EN.pdf](https://newsroom.porsche.com/dam/jcr:fe2fb6d3-d0e3-44d8-8f2d-d82a66674718/PAG-911-GT3-RS-EN.pdf); end positions **Computed**: ±5 × 24° = ±120° from 12. No photo of the RS dial face was opened, so its numerals, needle colour and lettering are *unconfirmed*. | The 240° sweep and the whole-thousand numerals, scaled to the driven car. |
| K4 | **9,000 rpm limit, rated power at 8,500 rpm** (386 kW, 525 PS; the US kit says 517 hp). | **Cited**, press kit; the kW figure is in the verify pass | Real-car figures only. The dash's scale comes from the driven car's `max_rpm` (CATALOG, Flash and telemetry). |
| K5 | **Red zone starts at the maximum permissible engine speed**. | **Cited**, [911 Turbo / GT3 RS quick start guide](https://contentful-assets.porsche.com/u1ih0u5p8hpf/78zUvSYKKVeAm5ec7uOwKX/e9722f362f934da2e0b02318f76e671a/Porsche_MY25_911turbo_GT3RS_QSG.pdf) (cover says model year 2023) | Red band from `max_rpm` to the scale top. See open question 1: the brief's "red zone ends at 12 o'clock" runs against this. |
| K6 | **A digital window for speed, selector position and the engaged gear** (callout C "Digital Speedometer", next to B "Tachometer"). | **Cited**, quick start guide | Gear (rank 1) and tabular speed (rank 2) in the dial centre, the "planet". |
| K7 | **Shift assistant: two yellow bars beside the rev counter that fill as revs rise and flash blue at the best shift speed**; also "a motorsport-derived shift light". | **Cited**, press kit; [GT3 RS world premiere release](https://newsroom.porsche.com/en/2022/products/porsche-911-gt3-rs-world-premiere-29177.html); PAG PDF above. Bar shape, segment count, start rpm and flash rate are *unconfirmed* in every source found. | Two thin yellow bars beside the dial that fill with the revs and stay steady (departure D3). The flash goes to the docking-light strip. |
| K8 | **Track Screen**: one button strips both side screens to tyre pressure, oil pressure, oil temperature, water temperature and fuel level (the 992.2 GT3 adds tyre temperature). An owner reports the choice is stored with the drive mode. | **Cited**, press kit; premiere release; [992.2 GT3 cockpit kit](https://newsroom.porsche.com/en/press-kits/911-GT3/Cockpit-and-interior.html); [Rennlist owner thread](https://rennlist.com/forums/992-gt3-and-gt2rs-forum/1428063-gt3rs-suspension-programming-gt3-update.html) (caveat from the verify pass: that thread is RS software on a GT3) | The idea kept: side parts carry only what a driver needs at speed. Fuel and tyre temperature are decoded and can stay; tyre pressure, oil and water are absent from the packet and get replacements (section 5). |
| K9 | **The turned scale (992.2)**: "Depending on the display mode, the 9,000-rpm rev limit can be found in the traditional position or at the 12 o'clock mark." The rev counter is "especially easy to read thanks to its distinctive colour scheme". | **Cited**, 992.2 GT3 cockpit kit (wording from the verify pass) | The dash's founding idea: the top of the climb at 12 o'clock, the apogee. |
| K10 | **Four rotary controls and a DRS button on the wheel**; pressing a control opens its page as a graphic in the cluster. PASM top left, red ring (rebound and compression, front and rear, -4 to +4, default 0); PTV Plus lower left, blue (Coast and Power, -4 to +4); Drive Mode top right (Normal, Sport, Track); ESC/TC lower right, yellow ring (ESC On, Dynamic, Off; TC 4 to 7, 1 to 7, 0). Adjustments need Track mode. Jalopnik counts eight steps where Porsche's range gives nine. | **Cited**, press kit; [Jalopnik first drive](https://jalopnik.com/2023-porsche-911-gt3-rs-first-drive-992-generation-1849616412); [Jalopnik features explained](https://jalopnik.com/2023-porsche-911-gt3-rs-performance-features-explained-1849612711); [Rennlist how-to](https://www.rennlist.com/how-tos/slideshows/6-electronic-features-that-make-the-992-gt3-rs-extra-special-927999); evo | The four-corner arrangement and the "page appears when used" behaviour, rebuilt as event pages (section 5, idea R6). |
| K11 | **DRS**: opens by button, or by itself "among other things" above 62 mph (100 km/h) with more than 95 % accelerator travel; Jalopnik adds revs above 5,500 rpm and an exit above 0.9 g cornering; a second press or braking closes it; the wing flattens in about 0.3 s ("three-tenths of a second", evo); the swan-neck wing has "an operating range of 34 degrees, from low drag to full airbrake deployment" (evo). **Airbrake**: under heavy braking from high speed both wings go to maximum. Low downforce is the default. | **Cited**, press kit; Jalopnik features page; evo | Not in the packet. Replaced by a labelled MODEL "low-drag window" (section 5, R7). |
| K12 | **Yellow top-centre marking on the wheel**, "a visual indication of how far from center". | **Cited**, press kit | A yellow 12 o'clock index on the rev-counter ring, the apogee mark (Our reading). |
| K13 | Accent colours: red, yellow or blue inserts (Top Gear); "GT3 RS" script on headrests and sills; black leather, Race-Tex, satin carbon. | **Cited**, [Top Gear interior](https://topgear.com/car-reviews/porsche/911-gt3-rs/interior); press kit | Palette roles only; the crest comes from the logo zone. No literal colour in `draw()`. |
| K14 | Downforce 409 kg at 200 km/h and 860 kg at 285 km/h; the upper wing edge is higher than the roof. | **Cited**, premiere release | Not drawn as data (section 5, R8 is optional and MODEL). |

### 1.2 From spaceflight (the "out of this world" half)

| # | Feature | Source |
|---|---|---|
| S1 | The Apollo **FDAI** shows attitude "by rotating a ball", black on one side only (the "8-ball"), with **red circular regions at the poles** for gimbal lock, **three yellow needles** that say how to manoeuvre, and three short rate pointers on outer scales. "ROLL RATE", "PITCH RATE" and "YAW RATE" are printed in white beside the rate scales; the LM dial has red bands left and right; the LM unit is octagonal, the CM unit round; lighting is electroluminescent and an "OFF" flag shows loss of power. | **Cited**, [Shirriff, Inside the Apollo FDAI](https://www.righto.com/2025/06/inside-apollo-fdai.html) (re-opened 2026-11-28 for its photo list); [SPACE1 FDAI](https://space1.com/Artifacts/Apollo_Artifacts/FDAI/fdai.html); [NASSP CSM FDAI](https://nassp.space/index.php/CSM_FDAI) |
| S2 | The ball's graduations (line spacing, numerals), the colour of the non-black half and the edge on which each needle sits are **not** in any opened source. A related page speaks of a red roll warning zone "between the 255 and 285 degree index lines". | **Cited** absence; [SPACE1 Shuttle ADI](https://space1.com/Artifacts/Space_Shuttle_Artifacts/Controls_-_Displays/Space_Shuttle_ADI/space_shuttle_adi.html). Step 1 studies the photos in the Drive folder before the ball's texture is made. |
| S3 | Crew Dragon's docking page: a central reticle, a **green diamond** target over the docking adapter, ROLL, PITCH, YAW, RANGE and RATE readouts; docking succeeds when every green number is below 0.2. | **Cited**, [SpaceX ISS docking simulator](https://iss-sim.spacex.com) (via the earlier notes) |
| S4 | Orbits: a ground track is a sine-like trace; an orbit diagram's craft moves fastest at perigee and slowest at apogee. | **Cited**, [FAA, Describing Orbits](https://www.faa.gov/sites/faa.gov/files/about/office_org/headquarters_offices/avs/III.4.1.4_Describing_Orbits.pdf) |
| S5 | A Hohmann transfer is the half ellipse tangent to two circular orbits, one burn at each tangent point. | Textbook result; **Computed** checks in section 4. A source page is still to be opened (*unconfirmed* citation): [Wikipedia, Hohmann transfer orbit](https://en.wikipedia.com/wiki/Hohmann_Orbit), [ASU MMAE 441 lecture 20](https://control.asu.edu/Classes/MMAE441/Spacecraft/441Lecture20.pdf). |

### 1.3 Told apart from `PorscheAnalog` (finished) and the Supercar siblings

`PorscheAnalog` already owns: five overlapping tubes, a hub cap and lacquer needle, a turned scale with each car's shift rpm at 12, eleven smoked lenses in the bezel within 65° of 12, a "+" beside the gear, a G tube with a felt-force plot, power and boost tubes, Barlow for every figure, and a Heritage option ([its RESEARCH.md](../porsche_analog/RESEARCH.md)). **Our reading** of what keeps Apogee apart: no tubes and no hub; the needle is a craft on the rim; shift light is a straight docking strip above the dial, not lenses in the bezel; the G display is a 3D ball, not a plot; the right part is an orbit diagram, not a gauge; type is Saira Condensed with B612 Mono micro-labels; materials are flight hardware (titanium, gold foil, ceramic tile), not watch finishes. Against `AmgMbuxSupersport` (one round rev counter between torque and power wings) the side parts here are round instruments with physical depth, not flat wings.

### 1.4 Departures (each kept for the handover)

- **D1** No five tubes and no hub: the car's two side screens become two instruments, and the dash does not repeat `PorscheAnalog`.
- **D2** The needle is a small craft riding the rim of a hubless ring.
- **D3** The shift-assistant bars stay steady yellow; the car flashes them blue. House rule: only the shift strip strobes.
- **D4** A straight strip of 12 docking lights above the dial carries the shift stages and the limiter strobe; the car has no such strip.
- **D5** Tyre pressure, oil pressure and temperature, water temperature, the wheel-dial pages, DRS and aero status, the clock and outside temperature are dropped (absent from the 88 fields) and replaced (section 5); fuel, tyre temperature and the lap timer are kept from decoded fields.
- **D6** Type is Saira Condensed and B612 Mono, not a Porsche face; the user's font swap replaces them.
- **D7** Colours come from palette roles; the yellow of the bars and the 12 o'clock index is a role (proposal: `caution` or `accent`, open question 4).

## 2. Reference photos

The image bytes could not be fetched (the shared fetch budget was exhausted and the cloud shell's curl is blocked). Rows 1 to 5 are direct image URLs that the PC fetches into the Drive folder later; the rest are pages, with the figure to take named in `SOURCES.md`.

| # | What it shows | URL | Saved to Drive |
|---|---|---|---|
| 1 | Apollo LM panel with its two octagonal FDAIs | https://static.righto.com/images/fdai/lm-panel.jpg | no |
| 2 | An Apollo FDAI with the case removed: ball, needles | https://static.righto.com/images/fdai/fdai-opened.jpg | no |
| 3 | FDAI dial close-up with traces of the red paint round the markings | https://static.righto.com/images/fdai/repaint.jpg | no |
| 4 | FDAI interior with the amplifier boards out (ball mechanism) | https://static.righto.com/images/fdai/fdai-opened2.jpg | no |
| 5 | Inside the ball, labelled parts | https://static.righto.com/images/fdai/ball-labeled.jpg | no |
| 6 | GT3 RS premiere gallery: cockpit, rev counter, wheel | https://newsroom.porsche.com/en/2022/products/porsche-911-gt3-rs-world-premiere-29177.html | no |
| 7 | 992.1 rev counter press close-up (dial geometry method) | https://newsroom.porsche.com/en/2019/products/porsche-911-rev-counter-analogue-eight-generations-992-timeless-machine-valencia-16966.html | no |
| 8 | 992.2 GT3 cockpit: turned rev counter, Track Screen, shift flash | https://newsroom.porsche.com/en/press-kits/911-GT3/Cockpit-and-interior.html | no |
| 9 | Owner photos of the RS cluster pages (damping, PTV+, ESC/TC, Aero line) | https://rennlist.com/forums/992-gt3-and-gt2rs-forum/1428063-gt3rs-suspension-programming-gt3-update.html | no |
| 10 | Owner photos of 992 clusters in use | https://rennlist.com/forums/992/1409631-whats-your-instrument-cluster-looks-like-3.html | no |
| 11 | GT3 RS interior and wheel dials in a review | https://www.carexpert.com.au/porsche/911/2024/gt3-rs/interior | no |
| 12 | Crew Dragon docking interface (reticle, green diamond) | https://iss-sim.spacex.com | no |
| 13 | Orbit figures 4.1.4-2 to 4.1.4-26 (elements, ground tracks) | https://www.faa.gov/sites/faa.gov/files/about/office_org/headquarters_offices/avs/III.4.1.4_Describing_Orbits.pdf | no |

Drive `references` folder: https://drive.google.com/drive/folders/16naZFxXDjTUBi4VoWu70HszTcB5IiYIR (`FH6 WheelDash v2 - 4K Masters\gt3_rs_apogee\references\`, holds `SOURCES.md`; no image files yet).

## 3. How the real thing behaves, with motion notes

| State | The real car (with source) | Motion note for the dash (Our reading, token values from `data/design_tokens.json`) |
|---|---|---|
| Start-up, greeting | The 992 greets by driver profile ("Hallo FAHRER 1", **Cited** in PorscheAnalog item 16). A needle sweep on the GT3 RS is *unconfirmed*. | Family sweep 350 ms up, 300 ms down on the first race start only; the craft flies once round the rim, the ball rights itself on `gBall`. |
| Idle | Needle at idle; side screens static. | Craft at the idle angle; the transfer ellipse is drawn faint with the craft at perigee; nothing else moves (the ball holds level at 0 G). |
| Cruise | Track Screen values static unless they change. | Craft on `needle` spring (T 0.07, ζ 0.75, settles to 2 % in 63 ms, **Computed**); star-field drift only with speed. |
| Pull to the limiter | Yellow bars fill with the revs (**Cited**). DRS may open above 100 km/h at > 95 % throttle (**Cited**). | Bars fill; docking lights fill outside-in on the tokens' stages (0.75 `go`, 0.85 `caution`, 0.93 `warning`, 1.00 `shift`, hysteresis 120 rpm); the craft climbs the ellipse and dims toward apogee by vis-viva. |
| Shift point and limiter | Bars flash blue at the best shift speed (**Cited**); the limiter cuts at 9,000 (**Cited**). | Only the docking strip strobes, 10 Hz at 50 % (3 on / 3 off at 60 fps), release ≤ 50 ms; the apogee marker holds steady `shift`. |
| Gear change | PDK; the digital window updates the gear (**Cited**). Timing of the digit change *unconfirmed*. | Outgoing gear 50 ms, scale to 0.92 with fade; incoming from 1.12, slide 24 px, on `fast`. The ellipse-closing animation is section 7. |
| Braking | DRS closes on braking; airbrake sets both wings to maximum under heavy braking from high speed (**Cited**). | Ball pitches nose-down with `g_long` on `gBall`; retro-burn idea R7b. |
| Drift, lateral G | ESC/TC intervene by setting (**Cited** ranges); DRS exits above 0.9 g (Jalopnik). | Ball rolls with `g_lat`; prograde marker slides by β; the nose marker stays centred. |
| Reverse, neutral | Selector position shown in the window (**Cited**). | R or N in the centre; the plot shows the gear-1 circle alone and no ellipse; in R the craft parks at the idle angle and the ball keeps working. |
| Shut-down | *Unconfirmed*. | Paused or stale stream: the app hides the dash, so no shut-down animation is drawn. |

## 4. The maths

The catalog row ("Kepler orbits") is checked and holds. Constants and the computed values the unit tests can assert:

- **Ellipse from its focus** (the planet at the gear's centre): r(θ) = a(1 − e²) ÷ (1 + e cos θ), a = (r₁ + r₂) ÷ 2, e = (r₂ − r₁) ÷ (r₂ + r₁). **Computed** with r₁ = 100, r₂ = 140: e = 1/6, r(0) = 100.000, r(π) = 140.000, r(π/2) = 116.667, which equals the semi-latus rectum 2r₁r₂ ÷ (r₁ + r₂). Semi-minor axis b = √(r₁r₂) = 118.322. With r₁ = 60, r₂ = 120: e = 1/3, r(π/2) = 80.
- **Vis-viva**: v ∝ √(2/r − 1/a). **Computed**: v(r₁) ÷ v(r₂) = r₂ ÷ r₁ exactly (1.4 for 100 and 140; 2.0 for 60 and 120), the catalog's test, and also what angular momentum conservation gives (r₁v₁ = r₂v₂). Normalised brightness along the 100/140 arc at θ = 0, π/4, π/2, 3π/4, π: 1.0000, 0.9635, 0.8690, 0.7628, 0.7143.
- **The orbit radii are the learned speed per rpm** k_n = speed ÷ rpm in gear n. Then r₂ ÷ r₁ = k_{n+1} ÷ k_n = q, the gear step, and **the rpm drop on the upshift is exactly 1/q**, so the ellipse's perigee-to-apogee speed ratio equals the rpm ratio across the shift (**Computed**, Our reading: this is the physical reason the metaphor works). Eccentricity e = (q − 1) ÷ (q + 1): **Computed** for q = 1.15, 1.20, 1.30, 1.40, 1.58: e = 0.0698, 0.0909, 0.1304, 0.1667, 0.2248. Drawn with the next orbit at 140 px, the gap between the two circles is 18.3, 23.3, 32.3, 40.0 and 51.4 px. The GT3 RS's own seven ratios were not found in an opened source (*unconfirmed*; step 1 reads Porsche's technical data). evo says the RS has "shortened ratios and final drive" against the GT3 (**Cited**, evo review); auto motor und sport's test data give 386 kW at 8,500 rpm and a 7-speed dual-clutch box but no ratios ([ams Supertest data](https://www.auto-motor-und-sport.de/test/porsche-911-992-gt3-rs-supertest-nordschleife-schnellster-porsche/technische-daten/)). In the game the ratios are whatever the driven car's tune sets, so the dash learns them live anyway.
- **Correction to the brief's true anomaly.** The brief sets θ = π × (rpm − idle) ÷ (shift − idle). After an upshift the engine lands at shift ÷ q, not at idle, so the craft would restart high on the new ellipse. **Computed** with a 9,000 rpm limit, the default shift point 0.97 (8,730 rpm), idle 900: landing rpm 7,591, 7,275, 6,715, 6,236 and 5,525 for the five q above, which puts the craft at θ = 0.855π, 0.814π, 0.743π, 0.681π and 0.591π the moment the new ellipse opens. **Recommended fix:** θ = π × (rpm − r_entry,n) ÷ (shift − r_entry,n), with r_entry,1 = idle and r_entry,n = shift × k_{n−1} ÷ k_n once both are learned, clamped to [0, π]. It is still exact and monotonic in rpm, every pull starts at perigee and ends at apogee, and the extra test is "θ = 0 at the learned landing rpm". The catalog row stands; the brief's Telemetry line needs this change (the lead reports it).
- **The `fast` spring cannot make 300 ms.** **Computed** from `SpringSpec::omega` = 2π ÷ T: `fast` (T 0.168, ζ 0.9) settles to 2 % in 0.126 s with 0.15 % overshoot; `default` 0.177 s; `expressive` 0.192 s; `slow` (T 0.363) 0.272 s. The brief's "300 ms on the `fast` spring" is one or the other: either 300 ms on `slow`, or about 130 ms on `fast` (section 7 recommends the second, so the plot keeps pace with the gear glyph, which also uses `fast`).
- **Turned scale.** With a fixed 240° sweep, the scale top T (first whole thousand at least 500 above the limiter, as PorscheAnalog change G) and the shift rpm at 12, the angle clockwise from 12 is 240° × (rpm − shift) ÷ T. **Computed** for 9,000 / 8,730 / T = 10,000 (24° per 1,000): 0 rpm at −209.5° (about 5 o'clock), idle 900 at −187.9°, 5,000 at −89.5° (9 o'clock), the limiter at +6.5° and the top at +30.5° (1 o'clock). Since shift ÷ T is about 0.87 for most cars, the zero lands near 5 o'clock on almost every car, which matches the 992.2's turned Carrera GTS dial where 0 sits near 5 o'clock (PorscheAnalog item 10).

## 5. Telemetry mapping

Telemetry truth as of main `60c99c9` (2026-11-28 10:51): the decoder reads all 88 FH6 Data Out fields. **Verified** means long-verified against the golden packets (rpm, speed, gear, throttle, brake, steer, acceleration, local velocity, power, boost, timestamp). **Decoded, offset confirmed at check C** means the field is read (`crates/fh6-core/src/telemetry.rs`) but its offset is still to be confirmed in the real game; each such row names a cheap fallback from verified fields.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Rim craft (the needle) | `rpm`, `max_rpm`, `shift_rpm` (`Signals`) | verified | Angle from section 4 on the `needle` spring with `rpm_rate` feed-forward. |
| Red band, scale numerals | `max_rpm` | verified | Red from `max_rpm` to the top; numerals every 1,000 (2,000 above 12,000). |
| Docking lights (12, outside-in) | `shift_fraction` | verified | Tokens' stages and 120 rpm hysteresis; strobe at the limiter only. |
| Two yellow assist bars | `rpm`, learned `r_entry` | verified + derived | Fill = (rpm − r_entry,n) ÷ (shift − r_entry,n), the same fraction as θ ÷ π. |
| Gear numeral, active orbit | `gear` | verified | R, N, 1 to 10. |
| Tabular speed | `speed`, `unit` | verified | Integer, tabular figures, unit label in B612 Mono. |
| Orbit radii, "speed at shift" | k_n = `speed_ms` ÷ `rpm`, learned into `[f32; 10]` | derived | Learn only with clutch 0, throttle > 0.2, \|β\| < 3°, rpm steady; speed at shift = k_n × shift_rpm in the user's unit. |
| Craft on the ellipse, arc brightness | `rpm`, k table | derived | θ from section 4; brightness by vis-viva. |
| Attitude ball pitch and roll | `g_long`, `g_lat` | verified (acceleration) | Felt force on `gBall` (T 0.168, ζ 0.9); proposal 1 g = 30° of tilt, clamped at 60°. Option for the board: true body `pitch` and `roll` (decoded, check C), which on a flat circuit stay within a few degrees, so felt force stays the recommended driver. |
| **Three FDAI rate pointers** (ROLL RATE, PITCH RATE, YAW RATE on outer scales, as S1) | `angular_velocity_z`, `angular_velocity_x`, `angular_velocity_y` | decoded, check C (`yaw_rate` is already in `Signals`) | Full scale switchable like the Apollo 5 or 25 °/s switch (S1); proposal ±60 °/s for yaw, ±25 °/s for roll and pitch. Fallback for yaw: a_lat ÷ v (steady-state turn), labelled MODEL. This is the dash's most faithful FDAI part. |
| Prograde marker on the ball | `slip_deg` (β = atan2(v_x, v_z), faded below 3 m/s) | derived from verified velocity | Marker at azimuth β on the ball's equator, x = R sin β; the nose marker stays fixed. |
| Plume behind the craft | `throttle` | verified | Length and brightness; rank 4 luminance cap. |
| Retro-burn flare (R7b) | `brake`, `speed` | verified | Forward-pointing plume while braking above 150 km/h. |
| Mission elapsed time | `current_race_time` | decoded, check C | T+ mm:ss.s; fallback: timer from `race_on` and the timestamp. |
| Lap timer (the Chrono stopwatch's place) | `current_lap`, `last_lap`, `best_lap`, `lap_number` | decoded, check C | Current lap and the delta to best with a sign and `go` or `warning` role; hidden when the game reports no laps (free roam). |
| Tyre temperatures (Track Screen, 992.2 GT3) | `tire_temp_fl/fr/rl/rr` | decoded, check C | Four corner readouts or four ticks on the ball's cage; unit as the game sends it (step 1 confirms °F or °C). |
| Fuel level (Track Screen) | `fuel` (0 to 1) | decoded, check C | A "propellant" bar beside the plot; hidden when the event has no fuel use (constant 1). |
| Load-quadrant thrusters (R2) | `tire_combined_slip_*`, fallback felt force | decoded, check C | Four RCS pods round the ball brighten with each wheel's combined slip; fallback: sign and size of `g_lat` and `g_long`. |
| Torque on the orbit (optional) | `torque`, fallback power × 60 ÷ (2π rpm) | decoded, check C | Only if the board wants a power readout (open question 6). |
| Engine type for edge cases | `num_cylinders`, `drivetrain_type` | decoded, check C | 0 cylinders marks an EV (section 6). |
| Crest | `car_ordinal` → logo | decoded | Logo zone, rank 5. |

### What the game cannot send

Only what is absent from the 88 fields. Each gets a replacement the telemetry drives.

1. **Tyre pressure** (Track Screen). **R2a (recommended) Pressure slot becomes tyre temperature** (decoded), the item the 992.2 GT3 Track Screen added itself (K8). Second: the load-quadrant thrusters (R2).
2. **Oil pressure, oil temperature, water temperature.** **R3 (recommended) Heat-shield glow:** the ceramic-tile side parts warm at their leading edge with braking deceleration (|g_long| while `brake` > 0) and cool on a fixed time constant, labelled MODEL. Second: **burn timer**, seconds at full throttle in the current pull.
3. **Clock and outside temperature** (Speed & Assist). **R1 (recommended) Mission elapsed time** from `current_race_time`. Second: a **0 to 100 km/h (or 0 to 60 mph) launch timer** from speed and the timestamp.
4. **Assistance systems, ADAS, navigation.** **R5 (recommended) Star-field drift:** the faint star plate behind the parts streams by speed through a small parallax, the dash's "clouds and horizon". Second: nothing; the space stays black.
5. **The four wheel-dial pages (PASM, PTV+, Drive Mode, ESC/TC).** **R6 (recommended) Event pages:** as the car shows a page when a dial is turned, a small page opens for 2 s when an event happens: a drift page (peak β) when \|β\| > 10°, a launch page (0 to 100 time), a braking page (peak decel G), a lap page (lap time and delta). Second: four rank-5 corner readouts of session peaks.
6. **DRS and aero state ("Aero : Low").** **R7 (recommended) Low-drag window, MODEL:** a small "LOW DRAG" cue when the published conditions are met (speed > 100 km/h, throttle > 95 %, rpm > 5,500, \|g_lat\| < 0.9), worded as conditions met, never as the wing's state. **R7b** retro-burn flare for the airbrake condition (hard braking from high speed).
7. **Fuel range estimate.** **R4 (recommended) Δv to shift:** speed at shift minus current speed, the "propellant" left in this gear, exact once k_n is learned ("Δv 23 km/h"). The fuel bar itself is decoded and shown as above.
8. **Selector P, warnings and telltales.** R and N come from `gear`; no P, no telltales.
9. **Downforce (K14), optional.** **R8 MODEL** aero load scaled from Porsche's 409 kg at 200 km/h as 409 × (v ÷ 200)², only on the GT3 RS (ordinal 3781). **Computed**: it predicts 830.5 kg at 285 km/h against Porsche's 860 kg (ratio 2.031 against 2.103), because the active aero adds load. Not recommended for the first board.

## 6. Edge cases

- **`max_rpm` 0 or tiny:** `Signals` floors it at 1; below 1,500 the dash draws the ring without numerals, no ellipse, and the docking lights off.
- **Idle near max:** if shift − idle < 500 rpm, θ and the bars use the whole range from 0; the plot shows circles only.
- **12,000+ rpm engines:** numerals every 2,000; the sweep stays 240°. **Diesels (about 4,500):** top 5,000, numerals every 1,000, the same angles because shift ÷ top is similar.
- **EVs (one gear, no idle, odd rpm):** detected by `num_cylinders` = 0 (decoded, check C) or by a single learned gear; one orbit, no next gear, so no transfer ellipse: the craft circles the gear-1 orbit by rpm and the plot reads "SINGLE STAGE".
- **Reverse and neutral:** section 3.
- **Gear above 10:** `Gear::from_raw` maps it to N; the k table holds 10.
- **Unlearned gears:** the next orbit is a dashed circle labelled "–" until k_{n+1} is measured; nothing is guessed.
- **mph and km/h, hp and kW:** speed, Δv, speed at shift and the launch timer follow `unit`; no power readout is planned (open question 6).
- **Limiter bounce (about 50 rpm a frame):** the craft holds on its spring; docking-light hysteresis 120 rpm; digits refresh at 5 Hz.
- **Spikes and crashes:** the ball clamps at 60° tilt and the `gBall` spring rides out a single-frame spike; peaks ignore samples over 6 g.
- **Airborne:** G near zero, the ball levels; k_n is not learned (wheel speed is meaningless).
- **Stale or paused stream:** the app hides the dash.
- **Decoded fields not yet confirmed at check C:** every row so marked in section 5 falls back to its verified-field fallback, or hides, if its value is NaN, out of range (tyre temperature outside 0 to 400, fuel outside 0 to 1, rates over 10 rad/s) or frozen while the car moves.
- **No laps, no fuel use:** lap timer and fuel bar hide when `lap_number` and `current_lap` stay 0 or `fuel` stays at 1; their slots fall back to mission elapsed time and Δv to shift.
- **Palettes:** the ball's black half is true black, its light half capped at rank-4 luminance; a random palette with the shift role near the docking-light `go` colour still changes stage by position (outside-in), not by colour alone.
- **Font swap:** the gear and speed take the user's display font; B612 Mono micro-labels stay mono.
- **Cockpit only:** no hood variant listed.
- **Reduced-flash mode:** the docking strip breathes at 2 Hz (sine, 40 % depth).
- **Colour-vision:** stages read by how many lights are lit; the prograde marker differs from the nose marker by shape (circle with three ticks against a fixed wing bar), not colour.

## 7. Signature moments

**Limiter strobe (only the docking strip strobes):**
- **A (recommended) Docking capture.** The 12 lights fill outside-in like an approach, the last two at the centre lock in `shift` at the shift point, and at the limiter the whole strip strobes at 10 Hz, 50 % duty; the apogee marker stays steady `shift`. The tokens' default `shift` hue (#978DFC, a lifted violet-blue) is the nearest role to the car's blue flash.
- **B** Centre-pair strobe only (two lights), the rest held steady: calmer, still inside the 42 px strip rule.
- Gentle mode: 2 Hz sine breath at 40 % depth for either.

**Gear change (the transfer burn):**
- **A (recommended) Circularise and open.** On the upshift the ellipse closes into the next gear's circle on `fast` (about 130 ms, matching the gear glyph), the old inner circle fades, and the next ellipse opens outward from the new circle; with the θ fix of section 4 the craft is at perigee as it opens.
- **B** Two-burn flash: one-frame plume flare at 60 % (the tokens' `rimFlash`) at the apogee burn, and a second at perigee when the craft re-enters, the two Hohmann burns.
- **C** Downshift as the inverse transfer: the ellipse opens inward and the craft drops from apogee to the lower circle.

## 8. What it needs from the 4K library

The pre-build kit (PR #18 branch `claude/project-thread-ib67x9`, `assets/clusters/gt3_rs_apogee/prebuild/manifest.json`):
- `rev_counter_ring_500`: the Ø500 machined titanium ring, no hub, 22 px width proposed; three keys (rest, ±25° G swing). Step 1 confirms the width.
- `docking_light_off` and `docking_light_on`: 30 px caps for the 760 × 30 strip.
- `mli_foil_crinkle_height`: 4096² seamless height map for the gold-foil dial backing (the dash shades it with metal GOLD).
- `star_field_tile`: 4096² seamless faint stars, the reflection environment and the R5 drift plate.
- `heat_shield_tile_coating`: computed ceramic coating master for the side parts (the tile grid is geometry).
- Deferred by the kit: the attitude ball and its cage.

Shared parts it can reuse: `polished_steel_matcap` (PaganiHorologerie) for fasteners and the cage pivots; `chrome_matcap` (KineticLiquidMetal) for bright metal; `spun_titanium` swatch (LfaV10Nurburgring) for the ring's grain if re-rendered. Fonts are TTF in `assets/fonts/` and MSDF glyphs are generated at load (`fh6-kit/src/text.rs`), so no atlas is needed.

LIBRARY GAP: attitude ball sphere, Ø260 at 4K, about 2,000 triangles as glTF for the kit's mesh pass plus an equirectangular 4096 × 2048 albedo (black hemisphere, light-grey hemisphere at rank-4 luminance, graduation lines and red pole caps settled from photos 1 to 3) and a sprite fallback at three tilts; Blender.
LIBRARY GAP: gimbal cage for the ball, two thin titanium rings with pivots round a Ø260 ball (outer about Ø300, proposed), sprite keys at rest and ±25°; Blender.
LIBRARY GAP: the rim craft, about 36 px (proposed) small craft with an engine bell, at the rest key and two swing keys, for the hubless ring; Blender.
LIBRARY GAP: gold matcap and Fresnel table computed from gold's optical constants (as `chrome_matcap` was from chromium's), so the foil backing reads as gold, not yellow paint; asset-forge `prebuild/liquid.rs` route (CPU, exact).
LIBRARY GAP: safety-wired fastener sprite (the brief's flight-hardware ring), about 18 px, rest and swing keys; Blender.

## 9. Departures and open questions for the board

1. **Where the red zone sits.** The brief says the red zone ends at 12 o'clock; the car's red zone starts at the maximum permissible speed (K5) and the turned 992.2 dial starts its red band at 12 (PorscheAnalog item 10). With shift at 12, the limiter lands only +6.5° past 12 on a 9,000 rpm car (section 4). Proposal: shift at 12 (apogee), red from the limiter clockwise beyond it.
2. **θ mapping:** adopt the landing-rpm θ of section 4, or keep the brief's idle-based θ and accept a craft that restarts high on each new ellipse.
3. **Gear-change spring:** `fast` (about 130 ms) or a true 300 ms on `slow`.
4. **Yellow role** for the assist bars and the 12 o'clock index: `caution` or a family `accent`; must stay 25° of hue from `warning`.
5. **Classic face option** with 5,000 at 12 (K2), as the 992.1 RS; it breaks the apogee idea, so offer it only as an option or not at all.
6. **Power or boost:** the brief has none; the right part could show power on the orbit if the board wants it.
7. **R8 aero load:** keep off the first board.
8. **The transfer plot must not read as navigation:** no ground, no map lines, no lat/long, as the brief's risk line says.
9. **Rate pointers.** The brief's Telemetry line says packet pitch, roll and yaw are not used; with all 88 fields decoded (main `60c99c9`) the three FDAI rate pointers can run on the angular velocities once check C confirms them. Proposal: add them, with the a_lat ÷ v yaw fallback; the brief's line needs updating (the lead reports it).

## 10. Sources

**Porsche:** [GT3 RS press kit (PCNA PDF)](https://newsroom.porsche.com/dam/jcr:46a23375-e7ee-4507-a577-d9761b784d33/992%20911%20GT3%20RS%20Press%20Kit%201.pdf) · [GT3 RS world premiere](https://newsroom.porsche.com/en/2022/products/porsche-911-gt3-rs-world-premiere-29177.html) · [911 Turbo / GT3 RS quick start guide](https://contentful-assets.porsche.com/u1ih0u5p8hpf/78zUvSYKKVeAm5ec7uOwKX/e9722f362f934da2e0b02318f76e671a/Porsche_MY25_911turbo_GT3RS_QSG.pdf) · [PAG-911-GT3-RS-EN.pdf (992.1 GT3 figures)](https://newsroom.porsche.com/dam/jcr:fe2fb6d3-d0e3-44d8-8f2d-d82a66674718/PAG-911-GT3-RS-EN.pdf) · [992.2 GT3 cockpit and interior](https://newsroom.porsche.com/en/press-kits/911-GT3/Cockpit-and-interior.html) · [Newsroom 911 page](https://newsroom.porsche.com/en/products/911.html) · [What's the clock? (992 rev counter)](https://newsroom.porsche.com/en/2019/products/porsche-911-rev-counter-analogue-eight-generations-992-timeless-machine-valencia-16966.html)

**Reviews and owners:** [evo GT3 RS review (26 Nov 2025)](https://www.evo.co.uk/porsche/911/gt3-rs) · [ams Supertest technical data](https://www.auto-motor-und-sport.de/test/porsche-911-992-gt3-rs-supertest-nordschleife-schnellster-porsche/technische-daten/) · [evo GT3 RS interior and tech](https://www.evo.co.uk/porsche/911/gt3-rs/interior-and-tech) · [evo 992.2 GT3 RS test mule](https://www.evo.co.uk/porsche/911-gt3-rs/207050/this-9922-porsche-911-gt3-rs-test-mule-might-be-hiding-a-secret) · [evo 992.2 GT3 RS update](https://www.evo.co.uk/porsche/911-gt3-rs/207050/the-porsche-911-gt3-rs-is-about-to-get-even-better-updated-9922-version) · [Jalopnik first drive](https://jalopnik.com/2023-porsche-911-gt3-rs-first-drive-992-generation-1849616412) · [Jalopnik features explained](https://jalopnik.com/2023-porsche-911-gt3-rs-performance-features-explained-1849612711) · [Rennlist electronic features](https://www.rennlist.com/how-tos/slideshows/6-electronic-features-that-make-the-992-gt3-rs-extra-special-927999) · [Rennlist RS cluster software thread](https://rennlist.com/forums/992-gt3-and-gt2rs-forum/1428063-gt3rs-suspension-programming-gt3-update.html) · [Rennlist cluster photos](https://rennlist.com/forums/992/1409631-whats-your-instrument-cluster-looks-like-3.html) · [Top Gear interior](https://topgear.com/car-reviews/porsche/911-gt3-rs/interior) · [CarExpert interior](https://www.carexpert.com.au/porsche/911/2024/gt3-rs/interior)

**Spaceflight and orbits:** [Shirriff, Inside the Apollo FDAI](https://www.righto.com/2025/06/inside-apollo-fdai.html) · [SPACE1 FDAI](https://space1.com/Artifacts/Apollo_Artifacts/FDAI/fdai.html) · [SPACE1 Shuttle ADI](https://space1.com/Artifacts/Space_Shuttle_Artifacts/Controls_-_Displays/Space_Shuttle_ADI/space_shuttle_adi.html) · [NASSP CSM FDAI](https://nassp.space/index.php/CSM_FDAI) · [SpaceX docking simulator](https://iss-sim.spacex.com) · [FAA, Describing Orbits](https://www.faa.gov/sites/faa.gov/files/about/office_org/headquarters_offices/avs/III.4.1.4_Describing_Orbits.pdf) · [Wikipedia, Hohmann transfer orbit](https://en.wikipedia.com/wiki/Hohmann_Orbit) (not opened) · [ASU MMAE 441 lecture 20](https://control.asu.edu/Classes/MMAE441/Spacecraft/441Lecture20.pdf) (not opened)

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row) · `crates/fh6-clusters/src/clusters/porsche_analog/RESEARCH.md` · `docs/design/families/classic-analog.md` · `data/design_tokens.json` · `crates/fh6-kit/src/cluster.rs` (`Signals`) · `crates/fh6-kit/src/anim.rs` (springs) · PR #18 `PREBUILD.md`, `kits.rs`, `assets/clusters/gt3_rs_apogee/prebuild/manifest.json`

## 11. The 992.2 direction (TJX, 2026-12-15): references, figures and departures

TJX moved the dash to the 992.2 fully digital cluster and asked for every version ("i want all"): `rs26` (2026 GT3 RS, the yellow ring), `std26` (992.2 GT3, ref 07) and `my27` (the 2027 layout). Board v9.2 is in `D:\FH6\dashes\gt3_rs_apogee\boards\v9\`. Sections 1 to 10 above describe the 992.1 direction and stand as history.

### 11.1 References

| Version | Source | Status |
|---|---|---|
| rs26 | TJX's photo of a 2026 GT3 RS interior, `references\12_tjx_2026-12-15_gt3rs_2026_yellow_dial.png` (800x600), and his close-up of the same cluster sent in chat (yellow ring with black numerals, GT3 RS script, white needle, digital km/h; left aero page with the car, right G-Force) | The close-up is not on disk yet: it arrived in chat only |
| std26 | `references\07_gt3_992_2_cockpit_shift_bars_press.jpg` (Porsche press, 992.2 GT3): scale 0 to 10, red 9 to 10 wedge, yellow needle, speed in the middle, the gear in a yellow box right of the speed, the range line under it, a segmented arc outside the scale (the shift assistant, RL21) | **Cited** (photo) |
| my27 | TJX's 2026-vs-2027 comparison photo sent in chat (a GTS dial: ticks outside the rim, numerals inside, model script and "1/min x 1000", red block at the top of the scale, long needle, speed under the hub) | Not on disk yet; my27 is a **concept** from that photo until the file is saved |

### 11.2 Figures

- Scale 0 to 10,000 rpm, 24° per 1,000 (240° sweep) with a red wedge from 9 to 10 (K3; ref 07). Board v9.0 and v9.1 used 0 to 9 and are corrected in v9.2.
- Limit 9,000 rpm (K4), shift point 8,730 (0.97 of the limit; REV-LIMITER-SPEC 5.2 for ordinal 3781). Board v9.0 and v9.1 used 8,700 / 8,439 from the v7 board; corrected in v9.2. In code both come from the driven car (`max_rpm`, the learned or default shift point), never constants.
- Stages 0.75 / 0.85 / 0.93 of the shift point: 6,548, 7,421 and 8,119 rpm on this car.
- Power full scale 386 kW is this car's rated power (K4); in code it comes from the car database.

### 11.3 The rev limiter in the 992.2 form

The shift-assist arc of ref 07 is the dash's one rev device, outside the tach's scale in all three versions: 14 segments from stage 1 to the shift point fill with the revs (yellow to stage 2, amber to stage 3, orange to shift), and the last segment, the shift→limit sector, goes dim red from stage 3, steady red at shift, white-hot (on) and red-dark (off) on the limiter. The needle sweep keeps one colour. Gear cue at shift: the bar under the gear (rs26, my27) or under the gear box (std26).

### 11.4 Departures (logged)

| # | The real car | The board | Why |
|---|---|---|---|
| D11 | rs26: a closed full-yellow ring at rest | The ring is closed, mustard `#8C7A17` (0.196) at rest and lit RS yellow `#F2D31B` above 1,250 rpm with the revs | Static cap 0.20 on OLED; Lead · Design ruled the dim-at-rest ring yes (2026-12-15) |
| D12 | The GT3 RS wordmark (GT3 solid, RS outlined, Porsche lettering) | GT3 solid and RS outlined in Titillium Web italic | Porsche Next and the wordmark are not OFL |
| D13 | rs26 left dial: Aerodynamics / Low Downforce with the car in profile, on a speed scale | The car page: four tyre temperatures, throttle and brake arcs, no speed scale | The packet has no aero setting; speed is shown once |
| D14 | std26: the range line ("480 km") under the speed | Dropped | Range is not in the packet; fuel shows once, on the outer left dial |
| D15 | Side screens (oil, water, tyre pressure) | Fuel %, power kW, G-force with lap time, the car page | Not in the packet (section 5) |
| D16 | rs26 static numerals: black on the yellow ring | Black on mustard at rest; the "2" reads 2.4:1 at 960x540 against 2.5:1 | The ring cannot be brighter at rest (cap 0.20); the lit ring is 9:1 and more |

## 12. The newest GT3 RS with the Manthey Kit (TJX, 2026-12-15: "the most modern 2026 gt3 rs ... the one you can get with a mantai kit thats the dash i want")

Research pass 2026-12-15 (web; Porsche Newsroom first).

- **The car is the 992.1 GT3 RS.** On 19 May 2026 the Porsche Newsroom still lists the "992.1 911 GT3 RS with Manthey Kit" ([Road Atlanta release](https://newsroom.porsche.com/en/2026/products/porsche-911-models-with-manthey-kit-set-benchmark-lap-times-in-road-atlanta-42490.html)); evo (26 Nov 2025) calls the 992.2 RS "upcoming" ([evo](https://www.evo.co.uk/porsche/911/gt3-rs/interior-and-tech)). The 992.2 RS is only in spy shots, expected mid-2027 as a 2028 model (*unconfirmed*: [Carscoops, Jun 2026](https://www.carscoops.com/2026/06/porsche-911-gt3-rs-facelift/), [Motor.es](https://www.motor.es/noticias/porsche-911-gt3-rs-facelift-2028-fotos-espia-nurburgring-2026114683.html)). So the dash TJX wants has the **analogue rev counter in the middle and two 7-inch screens beside it**, not the 992.2 GT3's 12.6-inch curved display.
- **Manthey Kit (992.1 RS)**: global release 22 Nov 2024 ([Newsroom](https://newsroom.porsche.com/en/2024/products/porsche-911-gt3-rs-with-manthey-kit-37927.html)): front lip, arch Gurneys, dive planes, carbon rear-window panel with shark fin and six roof fins, split DRS wing with larger end plates, wider diffuser, carbon aerodiscs; "more than 1,000 kg" downforce at 285 km/h; springs about +30 % front and +15 % rear, semi-active dampers with separate compression and rebound set from the wheel's rotary controls in Track mode. US $116,160 ([Newsroom US](https://newsroom.porsche.com/en_US/2025/products/porsche-911-gt3-rs-with-manthey-kit-38403.html)). Nordschleife 6:45.389 (Bergmeister, Cup 2 R), about four seconds under the stock RS's 6:49.328 ([Manthey](https://www.manthey-racing.com/645389-minutes-porsche-911-gt3-rs-manthey-kit-sets-official-lap-time-nordschleife)). **No cockpit or cluster change is published** for the kit: the only cabin items are Manthey door sills and projectors.
- **The cluster**: analogue rev counter with gearshift indicators left and right of it ([2022 premiere](https://newsroom.porsche.com/en/2022/products/porsche-911-gt3-rs-world-premiere-29177.html)); the four rotary controls and DRS show "graphics in the instrument cluster" when used; the Track Screen button strips both side screens to essentials (992.1 GT3: tyre pressure and temperature, oil pressure and temperature, fuel, water; rev counter "up to 10,000", [Porsche Club GB](https://www.porscheclubgb.com/News-and-Events/News/2021/February/The-new-Porsche-992-GT3-revealed)). Coloured tach faces exist: a red face on a 992.1 RS test car ([carenthusiast](https://www.carenthusiast.com/reviews/article/13788/-/2024-Porsche-911/Driven:+GT3+RS+(992.1).html)); Racing Yellow tach and chrono are reported by owners (Rennlist, *owner forum*). Shift lights in Track mode "ascending yellow to flashing blue" (Rennlist, *owner forum*).
- **TJX's photo** (`references\12_...`) and his close-up confirm the rest: a Racing Yellow rev-counter face with black numerals and the GT3 RS script, white needle, digital km/h in the dial; the left screen shows the "Aerodynamics / Low Downforce" page with the car in profile beside a round speedometer; the right screen a round G-Force page.
- **Consequence for the board**: section 11's 992.2 versions do not match the car TJX wants. The 992.1 hardware work (board v8, the Blender turned dial, needle and hub in `tools/asset-forge/src/recipes/gt3_rs_apogee.rs`) is the right base again, now with the Racing Yellow face and the two screens' round-dial pages.

### 12.1 Board v10 against the 992.1 RS references (departures)

References: `references\02_gt3rs_992_1_dial_aero_page_evo.jpg` (evo, the RS's rev counter with the "Aerodynamics / Low Downforce" speedometer page on the left screen and the Performance page on the right) and `references\12_tjx_2026-12-15_gt3rs_2026_yellow_dial.png` (TJX, the same counter with a Racing Yellow numeral ring and black numerals; the left screen shows the car page, the right a range dial). Board v10 is in `D:\FH6\dashes\gt3_rs_apogee\boards\v10\`. Departures D11 to D16 of section 11 are replaced by these:

| # | The real car | Board v10 | Why |
|---|---|---|---|
| D11 | The Racing Yellow numeral ring is printed, always fully yellow | Mustard `#8C7A17` at rest, lit RS yellow from 1,250 rpm up to the revs | Static cap 0.20 on OLED; Lead · Design ruled the dim-at-rest ring yes (2026-12-15) |
| D12 | The GT3RS script wordmark (italic, GT3 solid, RS outlined), Porsche lettering | "GT3 RS" in upright Titillium Web Black (900), both solid in static grey, no inline (board v10.2 on) | Porsche's lettering is not OFL; the Titillium Web faces the board uses (600, 700, 900) have no italic and no 800, and the repo ships no italic face; an outlined RS reads 2.0–2.3:1 at the glance, solid Black reads 2.8:1 |
| D13 | Left screen: the speedometer (0–350 km/h, yellow pointer) with the "Aerodynamics / Low Downforce" page and the car in profile inside it; trip lines under it | The same speedometer and pointer, with the car top-down and its four tyre temperatures inside; "Fuel %" under it | The game sends no aero setting; tyre temperatures and fuel are in the packet |
| D14 | Right screen: Performance / Power page (ref 02) or range (photo 12) | The G-Force page (TJX's close-up), total g and lap time under it | G and lap are in the packet; range is not |
| D15 | Gearshift indicators left and right of the counter (Porsche, 2022) | The rev limiter is the counter's own yellow tick track: lit from stage 1, long lit ticks from stage 2 (the sector stays print red until stage 3, RL18), amber from stage 3, white-hot at the shift, the shift→limit sector red with an ink core at the shift, thick white-hot ticks (on) and red-dark (off) on the limiter | Lead · Design (board v8.1/v8.2): one rev device built into the dial; no bars beside it (golden rule) |
| D16 | Yellow needle (standard dial, ref 02) | White needle | TJX's close-up of the yellow-ring car shows a white needle |
| D17 | PRND letters, tell-tales and the speed-limit sign in the face and screens | The game's gear in the digital window; no tell-tales or signs | Not in the packet |
| D18 | The speed is the window's hero, with a small vertical PRND column right of it (ref 02) | The gear (96 px) right of the speed (60 px), where the real car stacks PRND | The hero gear comes first for the manual-gearbox driver (root AGENTS.md, Agent 1); the speed stays the window's second figure |
| D19 | No gear cue: the shift indicators sit left and right of the counter (D15) | At the shift and on the limiter the gear turns bright RS yellow (`#FFE45C`) with a short bar under it | REV-LIMITER-SPEC RL20 gear cue, kept inside the window so the dial still has one rev device |
| D20 | The 1,000 rpm batons are always white | Grey (`#74777C`) until the revs pass them, then white | Static cap 0.20 on OLED: eleven white batons that never change go over it; the lit batons also follow the revs |
| D21 | "1/min × 1000" in small light print at the bezel's foot | The same words in Titillium Web Black 34 px in the open foot of the tick track | 2.5:1 at the 960×540 glance (2.6:1 measured glyph-tight) |
| D22 | The screens' ground is near black with a soft grey glow; no drawn edge | A dark navy gradient (`#04070D`–`#0B1322`) with a 2 px glass edge | Shows the two angled screens as lit LCD glass against the OLED-black pillar; the edge is the screen glass's border, kept under the static cap |
| D23 | The speedometer's "km/h" runs along the scale past 350, rotated | "km/h" upright inside the dial under the car, between 0 and 350; each tyre figure carries a degree sign ("98°"), with no "Tyres °C" label | Upright text reads at a glance; "km/h" on the bottom row read as "12 % km/h" with Fuel; a "Tyres °C" or "°C" label over the car sat in the 100–250 numeral band and read as the scale's unit, and on the car it fell under 2.5:1 (R0 v10.1 item 7, R0 v10.2 item 3, Lead · Design nit) |

Matched to the reference in board v10.2: the digital window's top edge is straight (ref 02), and the hub is r22 on a 268 bezel (0.082; ref about 0.084) with a 22 px tail that stops 15 px above the window.

**Tyre temperature unit (pending check C).** `fh6-core` (`telemetry.rs`, `TireTemp*` at 268–280) leaves the unit open: the page states none, and Forza titles have sent Fahrenheit. The board shows each figure with a degree sign and colours the bars at 75 / 100 / 110 °C. The code reads the packet, converts with (t − 32) × 5/9 if check C on the real game finds Fahrenheit, and applies the bands after conversion; until check C the figures and the bands depend on that check.

**Lap and fuel with nothing to show (board v10.2).** With no lap running (free roam, lap time 0) the lap slot shows "No lap" in static grey. While the game holds fuel at 1 (free roam, fuel ≥ 0.995) the fuel row is hidden. Section 6's fallbacks (mission elapsed time, Δv) belong to the superseded spaceflight direction and do not apply.

## Recovered category research (historical, PR #89)

Source commit: `b23a14e8d3d4bb9053d5009686cd090cbb5cefb6`, original research blob: `be19ff6ad15599c9d63a2067c57c50800c2c9853`. The earlier category research below contains useful photographic observations, citations, calculations and prebuild evidence missing from this rewritten page. It records the earlier design only; current TASK, AGENTS, spec and later recorded review decisions govern. Earlier action items, board choices, approvals, and statements that an older section wins are not reinstated. No visual sign-off or fresh validation is implied.

````markdown
## 11. Step 1 check (orch-supercar, 2026-12-01)

Done ahead of the build thread by the Supercar orchestrator's step-1 pass, so the thread can start at the Penpot board. Sections 1 to 10 above are untouched; where this section differs from them, this section wins. Labels as above: **Cited** means read on 2026-12-01 at the link given, **Computed** gives its inputs, **Our reading** is a conclusion from the photos or the sources. Reference photos are in `D:\FH6\dashes\gt3_rs_apogee\research\references\` (the drive layout of 2026-12-01; the Drive folder of section 2 is the off-site mirror), with `SOURCES.md` beside them.

### 11.1 Facts re-checked

| Fact | Old status (2026-11-28) | New status (2026-12-01) | Source |
|---|---|---|---|
| Has the 992.2 GT3 RS been shown? | Prototype only | **Still not shown.** Porsche's 911 newsroom page lists 2026 items up to 25 November (911 GT3 Tribute to 911 GT1, GT3 Bergsport, GT3 S/C, a GT3 Nürburgring edition) and no GT3 RS premiere. Press pieces of April and June 2026 forecast an August or second-half 2026 reveal that has not come. The target stays the 992.1 car. | **Cited**, [newsroom 911 page](https://newsroom.porsche.com/en/products/911.html); [51gt3 reveal forecast](https://51gt3.com/en/article/102083/porsche-911-gt3-rs-facelift-992-2-scheduled-for-unveiling-in-august-2026) (forecast only) |
| K2: 5,000 rpm at 12 o'clock on the RS dial | Cited (evo text) | **Confirmed by photos** 01, 02, 03: 5 stands at 12. | Photos 01 to 03 |
| K3: scale 0 to 10, 24° per 1,000 rpm, 240° sweep | Cited via PorscheAnalog; the RS face *unconfirmed* | **Confirmed.** In photo 01 the 0 bar sits near 8 o'clock, 10 near 4 o'clock, and the 1 and 9 bars just below the horizontal, as ±96° from 12 predicts (**Computed**: 4 × 24°). The face is described in 11.3. | Photo 01 |
| K4: 386 kW (525 PS) at 8,500 rpm, 9,000 rpm limit | Cited (press kit, verify pass) | **Cited** from Porsche's technical data sheet: 386 kW at 8,500 1/min, 465 Nm at 6,300 1/min, maximum engine speed 9,000 1/min, top speed 296 km/h. | [GT3 RS technical data, MY P 08/2022](https://newsroom.porsche.com/dam/jcr:1d390f77-93c3-49c0-89c7-634f5f02b26a/S22_3515_en.pdf) |
| GT3 RS gear ratios | *Unconfirmed* | **Cited**: 1st 3.75, 2nd 2.38, 3rd 1.72, 4th 1.34, 5th 1.11, 6th 0.96, 7th 0.84, reverse 3.42, rear axle 4.27. The seven gear ratios are the 992 GT3 PDK's; the RS is shorter through its final drive (the GT3 Touring PDK sheet gives 4.19, seen only as a search snippet, not opened). Worked numbers in 11.1a. | Technical data sheet above |
| K7: shift assistant bars, shape and count | *Unconfirmed* in every source | **Partly resolved.** The 992.2 GT3 press image (photo 07) shows the bars on the curved display: two segmented arcs outside the scale ring, about seven segments each, left from about 8 to 10 o'clock and right from about 2 to 4 o'clock, grey when unlit (**Our reading**, 3870 px image). The 992.1 RS premiere page says the "gearshift indicators to the left and right of the analogue tachometer" are taken from the GT3. No photo of the 992.1 bars lit was found. One owner describes the 992 track display as tiles going grey → yellow → red past 6,000 rpm with a flashing blue end (forum, anecdotal). | **Cited**, [RS premiere page](https://newsroom.porsche.com/en/2022/products/porsche-911-gt3-rs-world-premiere-29177.html); photo 07; [Rennlist owner post](https://rennlist.com/forums/992/1258312-gear-shift-assist-not-working-2.html) |
| K9: turned scale on the 992.2 | Cited from the verify pass | **Cited, re-read**: "Depending on the display mode, the 9,000-rpm rev limit can be found in the traditional position or at the 12 o'clock mark." The 2026 911 GT3 S/C kit adds that the 9,000 rpm limit "is positioned at the 12 o'clock mark" and that "shift lights" give the moment to change up. Photo 09 shows a turned face (Carrera GTS): 0 near 5 o'clock, red band across 12. | [992.2 GT3 cockpit kit](https://newsroom.porsche.com/en/press-kits/911-GT3/Cockpit-and-interior.html); [GT3 S/C interior kit](https://newsroom.porsche.com/en/press-kits/911-GT3-s-c/Interior.html); photo 09 |
| K8: Track Screen content | Cited | **Confirmed for the 992.2 GT3** by photo 08 (tyre pressure and temperature round a top-view car; coolant 95 °C, oil 93 °C, oil pressure). The 992.1 RS list (tyre pressure, oil pressure and temperature, water temperature, fuel) was not re-opened. | Photo 08 |
| K10: wheel dials | Cited; colours from text | **Confirmed by photo 04**: PASM red ring, PTV+ blue ring, ESC/TC yellow ring, Drive Mode white dashed ring. Jalopnik, re-read, gives "eight different phases" for PASM and "eight steps" for PTV+ (Porsche's −4 to +4 is nine; the gap stays as noted). Photos 01 and 03 show the damping pages these dials open. | **Cited**, [Jalopnik features](https://jalopnik.com/2023-porsche-911-gt3-rs-performance-features-explained-1849612711); photos 01, 03, 04 |
| K11: DRS conditions | Cited | **Cited, re-read**: above 62 mph, revs above 5,500 rpm, accelerator nearly flat; out above 0.9 g of cornering; a wheel button too. Photo 02 shows the state as words on the speedometer page: "Aerodynamics / Low Downforce". | Jalopnik above; photo 02 |
| K5 and K12: red zone and yellow wheel marker | Cited | **Confirmed by photos**: the 9 and 10 bars are red with a solid red outer arc and red fine ticks between them (01, 02); the yellow 12 o'clock band is on the wheel (03, 04, 05). | Photos 01 to 05 |
| S1: FDAI rate scales and needles | Cited (article) | **Extended from the LM Systems Handbook drawing 10.4.3** (photo 10): pitch, yaw and roll rate meters ±20 °/s; three error pointers ±5° (roll the upper vertical, pitch the horizontal, yaw the lower vertical). The LM panel (ref_01) prints ROLL RATE above, PITCH RATE at the right and YAW RATE below each ball, with a RATE SCALE switch marked 25°/SEC and 5°/SEC; the article also gives 25 or 5 °/s. The drawing and the switch disagree (±20 against 25); the dash's scale is our own choice anyway. | **Cited**, [righto.com FDAI article](https://www.righto.com/2025/06/inside-apollo-fdai.html) and its images; photo 10, ref_01 |
| S2: ball graduations and colours | Not in any source | **Our reading** from photo 10 (drawing inset), ref_01 and ref_02: numerals every 30° written in tens (0, 3, 33 for 0°, 30°, 330°), meridians and parallels as fine lines, short ticks between; in the level attitude the upper half is light (sky) and the lower half black. The ref_02 unit probably carries Shuttle hemispheres (the article says so), so its markings are not taken as Apollo's. Red pole patches show at the ball's left edge in ref_01. The exact line spacing between numerals stays open. | Photo 10, ref_01, ref_02; article |
| S3: Crew Dragon docking screen | Cited via earlier notes | **Cited, re-read**: "Green numbers are corrections necessary to reach the ISS"; "Blue numbers are the rates"; docking succeeds "when all numbers are below 0.2"; the target is "the Green Diamond that is overlayed on top of the Docking Adapter". Photo 11 shows the look (11.3). | [SpaceX docking simulator](https://iss-sim.spacex.com/); photo 11 |
| S5: Hohmann transfer citation | *Unconfirmed* (not opened) | **Cited**: "an elliptical transfer orbit that is tangential to both the initial and target orbits", one burn at each apsis; vis-viva v² = μ(2/r − 1/a). The section 4 maths stands. | [Wikipedia, Hohmann transfer orbit](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) |
| Told apart from `PorscheAnalog` | Our reading | **Correction.** `PorscheAnalog`'s golden (`tests/golden/images/PorscheAnalog_02_mid_cruise.png`) already shows the turned scale with the shift rpm at 12 as its default face (its `DialMode::Track`). So the turned scale is shared and cannot be what tells Apogee apart. What does: no tubes and no hub, the craft on a hubless ring, the docking strip, the attitude ball, the transfer plot, the flight-hardware materials and the 992.1 RS face details of 11.3 (yellow 100-rpm ticks, charcoal numeral band, lemon-yellow pointer, navy speed window), which `PorscheAnalog` does not draw. | Golden image; section 1.3 |

#### 11.1a The real car's numbers (Computed)

Inputs: the ratios above, rear axle 4.27, rear tyre 335/30 ZR 21 (diameter 21 × 25.4 + 2 × 0.30 × 335 = 734.4 mm, rolling circumference 2.3072 m, no tyre growth or slip), shift at the 9,000 rpm limit, idle 900 rpm.

| Gear | Speed at 9,000 rpm | Step to next q | e = (q − 1) ÷ (q + 1) | Landing rpm after the upshift | Old θ at landing (idle-based) | Gap between circles at r₂ = 140 px |
|---|---|---|---|---|---|---|
| 1 | 77.8 km/h | 1.5756 | 0.2235 | 5,712 | 0.594π | 51.1 px |
| 2 | 122.6 km/h | 1.3837 | 0.1610 | 6,504 | 0.692π | 38.8 px |
| 3 | 169.6 km/h | 1.2836 | 0.1242 | 7,012 | 0.755π | 30.9 px |
| 4 | 217.7 km/h | 1.2072 | 0.0939 | 7,455 | 0.809π | 24.0 px |
| 5 | 262.9 km/h | 1.1563 | 0.0725 | 7,784 | 0.850π | 18.9 px |
| 6 | 303.9 km/h | 1.1429 | 0.0667 | 7,875 | 0.861π | 17.5 px |
| 7 | 347.4 km/h (not reached) | none | none | none | none | none |

What this changes (**Our reading**): the landing-rpm θ of section 4 is confirmed with the real car (the idle-based θ would restart at 0.59π to 0.86π). The top two steps leave only 17 to 19 px between the circles at r₂ = 140 px, so the plot needs r₂ of at least 140 px or a drawn gap floor. The top speed of 296 km/h is reached in 7th at about 7,670 rpm (296 ÷ 347.4 × 9,000), so in top gear the craft never reaches apogee: the plot shows the 7th circle alone, as section 6 already does for the last learned gear.

### 11.2 Reference photos

Files in `D:\FH6\dashes\gt3_rs_apogee\research\references\` (URLs, licence notes and sha256 in `SOURCES.md`). Five or more show a display lit and legible (01, 02, 03, 07, 08, 09, 11).

| File | What it shows |
|---|---|
| `01_gt3rs_992_1_rev_counter_lit_press.jpg` | Porsche press image, 4000 px: the 992.1 GT3 RS cluster lit and straight on, the best view of the dial face; damping pages on both screens |
| `02_gt3rs_992_1_dial_aero_page_evo.jpg` | Magazine photo: the RS dial at an angle; "Aerodynamics / Low Downforce" over a 0 to 350 km/h speedometer; torque-curve page |
| `03_gt3rs_992_1_cluster_damping_pages_ae.jpg` | Magazine photo through the wheel in daylight: damping pages, the yellow wheel marker |
| `04_gt3rs_992_1_cockpit_wheel_dials_ae.jpg` | The four wheel dials and their ring colours; aero and torque pages |
| `05_gt3rs_992_1_cockpit_press.jpg` | Press image, driver's view: five tubes with car-silhouette and GT3RS logo pages |
| `06_gt3rs_992_1_console_badge_press.jpg` | Press image: the yellow-gold GT3RS script badge |
| `07_gt3_992_2_cockpit_shift_bars_press.jpg` | Press image, 992.2 GT3: segmented shift-assist arcs (unlit), gear in a yellow box, filled red sector, Track Screen |
| `08_gt3_992_2_track_screen_model_page.jpg` | Porsche model page, 992.2 GT3 Track Screen close-up |
| `09_carrera_gts_992_2_turned_scale_model_page.jpg` | Porsche model page: the turned face (0 near 5 o'clock, red at 12) |
| `10_apollo_lm_handbook_fdai_drawing.jpg` | NASA LM Systems Handbook FDAI drawing with rate and error ranges and an artwork inset |
| `11_crew_dragon_docking_sim_interface.jpg` | SpaceX docking simulator screen |
| `ref_01` to `ref_05` (2026-11-28) | Apollo LM panel; FDAI front with the case off; ball and ring close-up; three-quarter view; gimbal mechanism |

### 11.3 What the photos show

Colours are estimated from the photos (5 × 5 px averages or the most saturated pixel in a small window, sRGB); a photo's exposure shifts them, so they set hue and contrast, not literal tokens.

**The 992.1 GT3 RS rev counter (photo 01, checked against 02 and 03).** Proportions are measured on the 4000 px image, with R the outer radius of the tick track (**Our reading**):
- Outer track, 0.87R to 1.0R: near-black (#0F0E0E). A thick white bar at every 1,000 (#FAF9F9, about 0.13R long), and short warm-yellow fine ticks between them (#DBBE49 at their brightest), about nine per thousand, so one per 100 rpm. From 9 to 10 the two bars are red (#B92136), a solid red arc runs along the outer edge and the fine ticks turn red.
- Numeral band, 0.64R to 0.87R: satin charcoal (#3A3A38 in the press light, lighter by day in 02). Numerals 0 to 10 in white, upright, a heavy low-contrast grotesque, cap height about 0.10R, centred at 0.76R. "10" sits at about 4 o'clock and the 0 is hidden by the pointer at rest.
- Inner zone, inside 0.64R: near-black (#161516). Unlit telltales (park brake, ABS, indicators, engine) show only as ghosts. "GT3RS" in a silver-grey italic script (#555150), "GT3" solid and "RS" outlined, centred 0.24R above the centre and about 0.68R wide.
- Pointer: lemon yellow (#F2EA65) with a white tip, reaching about 0.86R; a cyan-teal light runs along its upper edge. It sits under a flat spun-aluminium cap of radius about 0.10R, with a short tail carrying a yellow segment and a dark tip.
- Speed window: a navy-black chord (#0C1019) across the bottom of the inner zone, from about 0.25R to 0.55R below the centre and ±0.51R wide. A large white speed figure with "km/h" under it, and PRND stacked vertically at its right, P in red.
- Under the window, fine concentric grooves on the face; under the dial, "1/min × 1000" in small white type on the housing. The dial sits in a matte black cylindrical pod with a lighter satin bevel, on a black stand between the two screens.

**Side screens of the RS (01, 02, 03, 05).** Porsche's UI type (Porsche Next, not OFL): sentence case labels ("Compression", "Front", "Rebound", "Aerodynamics", "Low Downforce"), uppercase only for modes ("TRACK", "NORMAL"). The damping pages are open arcs with the value in the centre ("+2") and a coloured rim that matches the wheel dial (red, blue, yellow, white). The speedometer page has yellow fine ticks like the rev counter. The resting pages show a white car silhouette or the GT3RS logo inside a thin grey circle.

**The family's yellow.** The same yellow runs through the pointer (lemon, hue about 56°), the fine ticks (warmer, about 48°), the GT3RS console badge (06), the 12 o'clock wheel marker and the ESC/TC ring (04). Red is used only for the limit zone and P. **Our reading:** yellow is the GT3 RS's own signal colour, and it should be one palette role (open question 4) rather than two.

**992.2 GT3 digital face (07, 08).** The same anatomy drawn on a screen: grey numeral band, yellow fine ticks, the red zone as a filled wedge from 9 to 10, the engaged gear in a small yellow-outlined box right of the centre, speed in the centre, a range readout under it, and the segmented shift arcs outside the scale (unlit grey).

**Turned face (09).** 0 near 5 o'clock; the figures climb clockwise through the bottom and up the left, 8 near 1 o'clock; a short red band across 12; the sector from about 1 to 5 o'clock is free of figures and holds the speed; white pointer, "GTS" script above the centre.

**Apollo FDAI (ref_01, ref_02, ref_03, photo 10).** An octagonal black bezel with slotted screws, deep enough to read as a box in ref_04. Three rate scales outside the ball: light blue-grey strips (#B9CCD0 under workshop light) with white tick ladders and black triangle pointers. Three yellow needles (#E9BF1F) cross the ball: one from the top, two meeting from the sides. The ball: a warm light-grey half (#AFAB9F by daylight in ref_03) and a black half, white or black numerals and lines. Around it, a dark charcoal roll ring (#3A3D42) with white ticks, two-digit figures every 30° (03, 06, 12, 15) and white diamond index marks at the quarters. Gold-amber arcs on the ring mark the error scales. A red flag (#ED4A40) with white "OFF". The LM panel round it is a mid blue-grey.

**Crew Dragon docking screen (11).** True black space with faint stars. One thin light-grey ring (#CDCDCD, about 2 px at 1264 px) with notches at the top (ROLL), right (PITCH, letters stacked), bottom (YAW) and left (X, Y, Z), and a fainter inner ring. A small circular reticle with a cross and a dot in the centre. The target is a green diamond outline with a green dot. Errors are green (#27FF00) with one decimal ("51.2°", "157.1 m"); rates are cyan (#21D4FF, "−0.4 °/s") and turn orange (#FFA400) when too fast. Error arcs sit inside the ring at each notch: cyan when the rate is fine, orange when it is not. Labels are small grey capitals in a thin sans. A small grey navball floats top right.

### 11.4 Five-golden inspection

| Golden | Take from it | Must not copy |
|---|---|---|
| `LiquidGlass_02_mid_cruise.png` | True-black separation between detached parts, and a straight shift row above the hero, as the docking strip is | The sapphire lens over the gear and the pill readouts: Apogee is metal and ceramic flight hardware, not glass drops |
| `PorscheAnalog_02_mid_cruise.png` | The rendered-hardware method (real depth in the ring) and the turned-scale maths (`DialScale` in `DialMode::Track`) | The five tubes, the hub cap, the gear porthole right of the hub, the orange lacquer needle and the bezel lenses. It already owns the turned face, so the turned face is not Apogee's signature (11.1) |
| `BoschDdu_02_mid_cruise.png` | Tabular discipline for every changing figure (Δv, mission time, lap delta) and a strict micro-label grid | The housing slab, the LED columns in the bezel and the boxed race tiles |
| `RetroCyber_02_mid_cruise.png` | Honest light sources: a lit lamp looks lit and an unlit one stays a physical cap (the docking lights) | The VFD cavity, scanlines, segment digits and cyan phosphor |
| `Gt7HoodPro_hood_02_mid_cruise.png` | A shift strip that stays dark until it has something to say and switches on the exact threshold frame | The flat bar layout and the hood plinth (Apogee is cockpit only) |

### 11.5 Reuse gate (`kit-and-prebuild-reuse-gate`)

- `KPR1`: yes. `assets/clusters/gt3_rs_apogee/prebuild/manifest.json` on `origin/main` (5fbe5a14) has the same content as this worktree's (only line endings differ). Six items: `rev_counter_ring_500` (runtime sprites `_0`, `_1`, `_2`), `docking_light_off` (`_0` to `_2`), `docking_light_on` (`_0`), and three masters with no runtime file yet: `mli_foil_crinkle_height`, `star_field_tile`, `heat_shield_tile_coating`. Deferred: the attitude ball and its cage. Masters are in `D:\FH6\dashes\gt3_rs_apogee\masters\prebuild-worktree\`. The gold matcap and gold Fresnel LUT asked for by the section 8 LIBRARY GAP exist as masters there (`computed\gold_matcap_master.png`, `gold_fresnel_lut_master.png`) and on branch `claude/prebuild-followup-batch-a` (WIP commit 36df44d6), but not on `main`.
- `KPR2`: yes (mapping). Ring, red band, shift arcs and orbit circles: `sd_arc` and `shape::TickRing`; the transfer ellipse: `sd_polyline` in chunks; docking strip: `shape::SegmentedBar` or `common::ShiftLights`; springs, `Hysteresis`, `Strobe` and `StrobeClock` from `anim.rs`; dial grooves and brushed titanium: `paint::Grooves`, `paint::Brushed`; star tile: `paint::ImagePaint`; crest: `logo::CarLogo`; type: `text.rs` MSDF. Two gaps: `optics::Metal` has only Mercury and Chromium (no gold or titanium n, k), and `mesh.wgsl` shades each draw with one flat colour (no texture sampling), so the textured attitude ball cannot run on the mesh pass as it stands.
- `KPR3`: yes. `common::needle_dial::DialScale` (`DialMode::Track`) for the turned-scale angles (reuse the maths, not `NeedleDial`'s drawing); `common::gball::GBall` and `felt_force` for the ball's pitch and roll; `common::shift` (`ShiftLights`, `draw_pod`, `LimiterCue`) for the docking strip; `hero_gear::HeroGear`, `speed::TabularSpeed`, `label::micro_label` and `label::logo_zone`. `housing::default_for` returns `None` for this theme, which fits detached parts on black. `review.rs` states as usual. `LapTracker` is not in `common/` on `main`, so the lap readout of section 5 needs its own small timer or waits for that promotion.
- `KPR4`: NOT ASSESSED. No recipe yet (`tools/asset-forge/src/recipes/gt3_rs_apogee.rs` builds nothing). `hero::mat::metal::GOLD` exists on `main` for the Blender side.
- `KPR5`: findings for the thread to justify before building. (a) The attitude ball needs either a kit change (a textured mesh draw) or an analytic ray-sphere paint with an equirectangular lookup in `shape.wgsl`; either one is new kit code and goes to `docs/specs/optics.md` or the kit guide first. (b) Shading the gold foil live needs gold's n, k in `optics::Metal`, or else the baked gold matcap from the batch-A branch once it merges.
- `KPR8`: NOT ASSESSED at 1:1 (step 1 did not open the tiles). From `sheet.png` at 2048 px: the unlit docking cap shows a faint square highlight on its dome, worth a 1:1 look; the heat-shield coating reads as flat grey at sheet size.
- `KPR9`: yes for the two SDXL prompts in the manifest: both name only the raw material (crumpled foil, star field) and no instrument words.

### 11.6 Three directions

**A. Apogee Track Face (recommended).** The 992.1 RS dial as the photos show it, rebuilt as flight hardware and turned so the shift rpm stands at 12. Kept from the car: the near-black outer track with a white bar per 1,000 and warm-yellow 100-rpm ticks, the charcoal numeral band, the lemon-yellow pointer colour (now the craft and its short plume), the script zone (the logo zone), the navy-black speed window with the gear. Driving job: the yellow fine ticks become the shift assistant. From each gear's landing rpm to the shift rpm they light one by one, dark until useful, so the car's two yellow bars fold into the scale; at the shift rpm the docking strip above the dial captures and the apogee mark holds `shift`. Left, the attitude ball shows felt G, a yaw-rate pointer and the slip prograde marker; right, the transfer plot coaches the shift with "speed at shift" and Δv. Apart from `PorscheAnalog`: one hubless dial, no tubes, the RS's own tick colours, the craft, the strip, the ball and the plot. Apart from `LfaV10Nurburgring`'s single ring: Apogee's ring never moves and its centre holds the gear. Apart from `AmgMbuxSupersport`: the side parts are round instruments with depth, not perspective wings.

**B. Docking capture.** The rev counter becomes a Crew Dragon docking ring: a thin light ring with ROLL, PITCH and YAW notches, the gear in the central reticle and a diamond target on the ring at the shift rpm. Driving job: RANGE reads the rpm left to the shift point and RATE the rpm per second, so the driver sees both how far and how fast; error arcs inside the ring carry yaw rate (top), slip (right) and longitudinal G (bottom), in the palette's calm colour and turning to `warning` when large. No other dash uses a docking reticle. Risk: it can end as flat modern UI, which TJX has said is not enough ("2027 future, not anything less"), and it keeps little of the GT3 RS an owner would recognise.

**C. Flight director.** A large attitude ball becomes the hero in an octagonal LM-style bezel, with the gear and speed on its horizon line. The roll ring round the ball carries the rpm scale with the craft as its index, the top rate scale becomes the docking strip, the right scale longitudinal G and the bottom scale yaw rate. Driving job: every force the car feels is in one instrument. Risk: the GT3 RS's round rev counter is gone, which weakens a Supercar dash named after a car, and a large moving ball pulls the eye from the gear.

**Ranking and recommendation:** A, then B, then C. Build A. Borrow from B only its graphic grammar for the micro details (thin notched rings, the diamond target at the shift rpm, figures with one decimal), never its flat look.

### 11.7 What the build thread can skip, and what is still open

**Skip (done here):**
- Checking whether a 992.2 GT3 RS exists: it does not on 2026-12-01; the target stays the 992.1 car.
- Finding the RS dial face: photo 01 at 4000 px gives the layout, the proportions and the colours (11.3).
- Looking up the gear ratios and working the orbit numbers: 11.1a.
- Finding the turned-face and Track Screen looks: photos 07, 08, 09.
- Re-opening the FDAI and docking-screen sources: 11.1 and 11.3, photos 10, 11 and ref_01 to ref_05.
- Fetching reference images: sixteen are in the folder with `SOURCES.md` and hashes.
- The five-golden inspection (11.4) and the reuse inventory (11.5, `KPR1` to `KPR3`, `KPR9`).
- Choosing a direction: 11.6 recommends A.

**Still open:**
- The 992.1 RS shift-assist bars lit: no photo found. Shape and count are taken from the 992.2 GT3 (about seven segments a side, **Our reading**). Direction A folds them into the scale, which needs no count.
- The fine-tick count (about nine per thousand) is read from one photo; a second close-up would settle it.
- The Apollo ball's exact line spacing between the 30° figures and the size of the red pole patches: the prebuild ball texture can start with 30° figures and 10° lines and be checked against ref_01.
- The ball's render path (`KPR5` a): a kit change or an analytic sphere; the thread decides and justifies it.
- The gold matcap and Fresnel LUT wait on `claude/prebuild-followup-batch-a` merging to `main`.
- Check C in the real game for the angular velocities, tyre temperature units and lap fields that section 5 uses.
- Open questions 1 to 9 of section 9 stand, with two updates: question 4 (yellow role) now has the family yellow measured in 11.3, and question 5 (classic face) is settled by photo 01: the classic RS face has 5 at 12, so an option for it means a 5-at-12 scale, not `PorscheAnalog`'s turned one.
- The copy of this note in `D:\FH6\dashes\gt3_rs_apogee\research\RESEARCH.md` is older than this section; whoever syncs the drive refreshes it.

#### 11.8 Corrections after the board v2 review (orch-reviewers, 2026-12-01)
- **K7:** the premiere release does not contain the words "yellow bars … flash blue". It says only that the "gearshift indicators to the left and right of the analogue tachometer" come from the GT3. The yellow fill and the blue flash rest on the press kit's wording and on one owner's forum post, so they are **unconfirmed** for the 992.1 RS. The board's blue capture at the shift point follows the GT3's documented blue flash and is logged as Our reading.
- **Section 2:** the Drive folder line "no image files yet" is stale. The photos are in `D:\FH6\dashes\gt3_rs_apogee\research\references\` (11.2), and the Drive copy is the mirror.
- **Major bars:** the car's are about 0.13R long. Board v3 uses R 217 to 249 (0.128R).
- **The face:** board v3 uses the 992.1 RS face as the default (5 at 12, 0 at −120°, red bars at 9 and 10 at the lower right), because `PorscheAnalog`'s golden already owns the turned face (11.1). The apogee of the pull is the shift index on the pod at the shift rpm, not 12 o'clock. A turned face stays a possible OSD option only if the thread can tell it apart from `PorscheAnalog`.
- **Yaw rate** on the ball's lower needle and scale comes from `angular_velocity_y`, which is decoded but not in the golden packets (check C). The fallback is a_lat ÷ v, labelled MODEL.
````
