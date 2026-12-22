# ZNismoSport: research note

Build #57, catalog row 68, category Retro, Target `inspired`, family Modern Digital 2027, view cockpit, new. The real things are the 12.3-inch TFT meter of the 2024 Nissan Z NISMO (RZ34), which Nissan Japan calls the "Advanced Drive-Assist Display", in its Sport mode, and the three analogue pod gauges ("triple meter" in the US manual, "3連サブメーター" in Japan) on top of the dash for boost, turbo speed and voltage; the game car is the 2024 Nissan Z NISMO. Pre-researched 2026-11-28 by the thread "Research the upcoming dashes ahead" before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read that day at the linked source; **Seen** is a kind of Cited, read off a photograph at the linked URL (colours, angles and small print from 800 to 1500 px press photos are approximate); **Computed** shows its inputs and numbers (`python3 -I`); **Our reading** is a conclusion drawn for this dash. "Unconfirmed" names what step 1 must still check. Source keys (NUS24, PH1 and so on) are listed in sections 2 and 10.

**How it differs from its Retro siblings.** `HakosukaS20` is a 1970 binnacle of six chrome-rimmed cowls, matt black printed faces lit green by rim lamps, and no screen at all. `GtrNismoMfd` is the R35: a carbon tach inside a toothed "mesh-gear" ring lit blue, amber needles, blue LCDs and the MFM screen. `SkylineR34Mfd` (note on `origin/claude/project-thread-tenxez`) is white italic numerals, orange-red needles on a silver panel and a navy MFD with green bars. This dash is the only one that is two eras at once: a 2020s colour TFT whose tachometer is turned so the redline sits at 12 o'clock under a strip of race-car shift lights, outlined in NISMO red, with three modern-made period-style gauges standing on the dash top above it (black faces, plain white upright numerals, thin orange-red needles, each in its own visor-topped black cowl). No chrome rims, no lamp tint, no italic type, no LCD segments.

## 1. The real display: parts kept, measured, and departures

### 1.1 The TFT meter (the screen part)
| # | Fact | Label |
|---|---|---|
| S1 | "12.3-inch customizable digital meter display", all-new, "with three display modes to suit driver preference"; "the redline shift point at the 12 o'clock position". | Cited NGL21 |
| S2 | The three modes: Normal (the usual meter design), Enhanced (shows navigation or audio large) and Sport (the tachometer placed in the centre). The US manual calls them normal, enhanced and sports mode and changes them with "Change Meter View" from the steering-wheel shortcut menu and scroll dial. | Cited NJP, COB, OM24 p. 2-6 |
| S3 | A GT500 race driver who advised on the meter asked for race-car shift lights that go "from green to yellow to red, with red telling the driver to shift", and for the redline at the top "so when the shift light turns red it does so at the same time the tachometer needle is reaching redline". | Cited ZN3 |
| S4 | Nissan: "The meter is positioned with the redline pointing straight up (twelve o-clock position)", with shift lights "like those in a racecar". | Cited HID |
| S5 | Upshift indicator settings: "Customization" (red at a set engine speed, 5,200 to 8,500 rpm in 100 rpm steps), "Auto" and "OFF". | Cited OM24 p. 2-11 |
| S6 | Sport mode layout (standard Z, Japanese press image): one large round tachometer in the centre with a black face, white tick ring and white upright numerals 0 to 8 (×1000 r/min); 0 sits at about 4 o'clock and the scale runs clockwise through the bottom and the left, 4 at about 9 o'clock, 7 at 12 o'clock and 8 at about 1 o'clock. The red zone is a band of red ticks starting at 7 (12 o'clock) and running clockwise just past 8. The needle is thin and orange-red. In the centre: a chrome "Z" emblem over a blue horizontal lens-flare glow. Gear ("N" with a small "s") top left of the dial, speed with "km/h" top right. A thin row of shift-light segments runs across the top of the screen above the dial. Left of the tach: a smaller digital boost gauge, −1.0 to 1.5 ×100 kPa. Right: two twin-reading gauges (engine oil temperature and pressure; water temperature and differential or transmission oil temperature). Bottom: trip, range and a fuel bar. | Seen PH2 |
| S7 | Normal mode: two round dials, tach left (0 to 8, 0 at about 7:30 and 8 at about 4 o'clock, red ticks from about 7) and speedometer right, each with a glowing red inner ring round a central digital readout (gear in the tach, speed in the speedo); a driver-assist picture between them. Jalopnik called them "dimensional, floating gauge-like objects". | Seen PH3; Cited JAL |
| S8 | Enhanced mode: the two dials shrink to half-arcs at the screen edges (tach on the left, 0 at the bottom, 8 at the top) and the centre panel widens. | Seen PH4 |
| S9 | NISMO: "The graphics in the fully digital TFT meter display feature a red outline around the tachometer, a NISMO logo and a special red 'flash' during the start-up animation." In the NISMO cockpit photo the Sport-mode tach reads as a dial filled with red light. **Checked 2026-12-01 on PH15:** the face stays black; the outline is a thick glowing pink-red ring whose light spills inward as a red radial wash round a pink-white horizontal flare behind the Z; the "nismo" wordmark (white, red final "o") sits in the upper dial; a "SPORT+" pill sits under the Z (11.2). | Cited NUS24; Seen PH5, PH15 |
| S10 | Start-up (all grades): pressing the start button plays an animation in which the past models (S30, S130, Z31, Z32, Z33, Z34, RZ34) appear one after another. | Cited NJP |
| S11 | Steering wheel of the NISMO: leather and Alcantara with a red marker at 12 o'clock, so the wheel's marker, the redline and the shift lights all line up at the top. | Cited NUS24; Our reading |
| S12 | 2024 Z NISMO: 9-speed automatic only, Sport+ mode, 420 hp at 6,400 rpm, 384 lb-ft from 2,000 to 5,200 rpm. A manual NISMO came later (Japan MT switch on the current NISMO page; US 2026 model year). | Cited NUS24, YD, NJPN, WIK |
| S13 | Engine redline: 6,800 rpm (secondary source). The press images show the red zone starting at 7 on the display. **Unconfirmed** which one the 2024 NISMO's display uses. **2026-12-01:** the NISMO display (PH15) and the US-unit meter (PH12) also start the red band at 7 and end it at about 8.6 (Computed in 11.1); the engine figure of 6,800 stays secondary. For the dash this does not matter: the red start comes from telemetry (section 4). | Cited WIK; Seen PH2, PH3, PH12, PH15 |

### 1.2 The three pod gauges
| # | Fact | Label |
|---|---|---|
| P1 | "Three analog pod gauges on the instrument panel (boost, turbo speed, volt) within the driver's eyesight", inspired by previous generations. | Cited NGL21 |
| P2 | Japanese order, seen from the seat: left voltmeter, centre turbo speed, right boost ("写真右からブースト計、ターボ回転計、電圧計"); the voltmeter is on the left "as on past Fairlady Z". The Japanese car is right-hand drive. **Checked 2026-12-01:** the left-hand-drive car mirrors it: boost left, turbo speed centre, volt right, so boost is always the pod nearest the driver and the voltmeter the one nearest the passenger. | Cited NJP, COB; Seen PH16 (LHD car, Manila 2024) |
| P3 | Manual: the boostmeter "indicates boost pressure of the engine"; the turbo speedometer "indicates revolutions of the turbocharger"; the voltmeter reads battery or generator voltage, normal range 11 to 15 V. | Cited OM24 p. 2-12 |
| P4 | Faces (Japanese press photo): matt black faces, white upright sans numerals, white major and minor bar ticks, a thin white arc along part of each scale. Volt: 8, 10, 12, 14, 16 with "V", a battery symbol and "VOLT". Turbo: 0, 5, 10, 15, 20, 25 with "×10kRPM", a turbo symbol and "TURBO SPEED" on two lines. Boost: −1.0, −0.5, 0, 0.5, 1.0, 1.5 with "×100kPa", a turbo symbol and "BOOST". The labels sit in the lower right quadrant. | Seen PH1 |
| P5 | Scales start at about 7 to 7:30 o'clock and end at 3 o'clock, a sweep of roughly 225 to 240°, the end stop at 3 o'clock on all three. **Measured 2026-12-01:** turbo 0 at 135° and 25 at 2° (screen angles, clockwise from 3 o'clock), sweep 227°; volt 8 at 129° and 16 at 6°, sweep 237°; take 230° ± 5° (photo perspective). Each scale ends in a short radial end stop joined to a thin white outer arc. | Seen PH1; Computed in 11.1 |
| P6 | Needles: thin, tapered, bright orange-red, from a small black centre cap; no visible tail at this size. Ignition-on rest positions in PH1: volt about 12.5, turbo at 0, boost at about 0. **Corrected 2026-12-01 at 4× zoom:** the needle has a counterweight tail about one third of its pointer length, and it lies over a large matte black hub dome about 0.3 × the face diameter, not a small cap. Orange sampled #F4713B to #F97A45. In the NISMO press photo PH5 the pod needles read crimson (about #A41F38); whether the NISMO's pods have red needles or the photo is graded red is **unconfirmed**. | Seen PH1, PH5 |
| P7 | Bezels and cowls: each face sits in a dark satin (black or smoked) bezel ring, not chrome, inside a separate black cylindrical cowl whose top edge juts forward as a short visor; the three cowls stand side by side on a black base at the foot of the windscreen, above the centre vents. | Seen PH1, PH5, PH6 |
| P8 | The dash top round them is matte black with a fine grain (soft-touch or leather-grain), not crackle paint. | Seen PH1, PH6 |
| P9 | Night lighting of the pods: **unconfirmed** (no source read shows them lit). Step 1 must find an owner's night photo or video: lit print colour, needle glow, evenness. **Still open 2026-12-01:** two searches (English, Japanese) found no night photo; the build thread keeps white print with no tint as the default and draws the night state from that. | none |

### 1.3 The heritage the pods quote
- The S30 (1969 on) had three gauges on the centre of the dash. On the US 240Z (left-hand drive) they were water temperature and oil pressure on the left, a combined amp and fuel gauge in the centre, and the clock on the right (Cited ZST). Best Car gives the Japanese order as clock, voltmeter with fuel, and water temperature with oil pressure (Cited BCW). The RZ34 changed the contents to boost, turbo speed and volt and kept the place and the voltmeter (Cited BCW, NJP).
- Nissan calls the three gauges "the most visual interior design element linking 50 years of Z heritage", placed "to reduce eye movement fatigue" (Cited HID). Later Zs with dash-top pods named there: 1977 S31, 1981 280Z-T, 350Z (Cited HID).
- Period face construction for S30-era Nissan meters: heat-resistant polycarbonate faces with multi-colour silk-screen print and heat-resistant plastic needles, which the 2023 replica faces copy (Cited CW).
- **Our reading:** the RZ34 pods are not 1969 replicas; they are modern stepper gauges drawn in the plain race-gauge style (black, white, orange needle). The brief's "physical 1969 hardware" should become "the RZ34's own period-style pods, built as physical hardware".

### 1.4 The realistic period hardware look (what the board must reproduce)
- **Cowls:** three separate black cylinders with a forward visor on top, fine-grain matte plastic, standing on a grained black base. Depth makes the upper face shadowed by day (Seen PH1).
- **Bezel:** a thin dark satin ring with one soft highlight on its upper inner edge; no bright chrome (Seen PH1).
- **Faces:** flat matt black, white print in a plain grotesque. **Our reading:** closest open match is the family's `dial` font (Barlow Semi Condensed 500); DIN 1451 style is the alternative. The small unit legends ("×10kRPM", "×100kPa") are condensed caps.
- **Needles:** orange-red, slim, black hub cap; a stepper gauge, so the motion is quick and damped with a small overshoot (Our reading: no source gives timing).
- **Lens:** flat clear glass or acrylic at the cowl mouth; reflections are the cowl interior and the windscreen sky, which is why the visor exists (Our reading).
- **Screen:** a TFT behind a smoked cover glass in a thin black frame; anti-glare grain; true blacks are not true on a TFT (a faint backlight glow), which the OLED dash must not imitate as a grey slab (Our reading).

### 1.5 What the user can change, and the period default
TJS (10:55): "you can change for example needle color etc". Each choice stays a believable object. Keys follow the `config.extra` string pattern of the other Retro notes.
| Part | Period default | User choices (each still a real object) | Maps to |
|---|---|---|---|
| Pod needle colour | Orange-red paint (P6) | White, yellow, NISMO red, palette | palette `primary`; `ZNismoPodNeedle` = `orange` / `white` / `yellow` / `red` / `palette` |
| Pod face | Matt black, white print (P4) | White face with black print, dark grey | palette `primary_text` for print; `ZNismoPodFace` = `black` / `white` / `grey` |
| Pod print lighting at night | Unconfirmed (P9); default white print | Warm white, amber, red | palette `secondary`; `ZNismoPodLamp` |
| Pod bezel | Dark satin ring (P7) | Polished chrome (S30 look), red anodised (NISMO trim) | `ZNismoPodBezel` = `satin` / `chrome` / `red` |
| Tach outline | NISMO red outline (S9) | Off (standard Z), palette accent | palette `accent`, counts against the red budget; `ZNismoOutline` |
| Tach centre emblem | NISMO logo (S9) | Chrome Z over the blue flare (standard Z, S6), custom name | `Logo`; `ZNismoEmblem` = `nismo` / `z` / `custom` |
| Shift-light colours | Green, yellow, red (S3) | Single colour (palette `shift`) | palette `shift` and the strip ramp; `ZNismoShiftRamp` |
| Numerals | Plain upright sans | The user's font swap | font roles `dial` (pods), `display` (gear, speed) |
| Brightness | Instrument brightness control (OM24 p. 2-4) | Steps, never below the contrast gate | `AppConfig` brightness |

## 2. Reference photos
| # | What it shows | Direct image URL | Source page | Saved |
|---|---|---|---|---|
| PH1 | The three pods front-on: faces, scales, needles, cowls, bezels, dash grain (used in 1.2, 1.4) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2607/interior/z_2607_interior_03.webp | https://www3.nissan.co.jp/vehicles/new/z/interior.html | `D:\FH6\dashes\z_nismo_sport\references\ref_01_pods_front.webp` (800x450, the largest the CDN serves) |
| PH2 | Sport mode: centred tach, redline at noon, shift-light row, boost and oil gauges (1.1, 3, 7) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2607/interior/z_2607_interior_02.webp.ximg.l_12_m.smart.webp | same | `D:\FH6\dashes\z_nismo_sport\references\ref_02_sport_mode.webp` (1500x750 original, suffix dropped) |
| PH3 | Normal mode: two dials with red inner rings (1.1) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2204/interior/z_2204_interior_cs1_02.jpg.ximg.l_12_m.smart.jpg | same | `D:\FH6\dashes\z_nismo_sport\references\ref_03_normal_mode.jpg` (1200x600) |
| PH4 | Enhanced mode: half-arc dials at the edges (1.1) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2204/interior/z_2204_interior_cs1_03.jpg.ximg.l_12_m.smart.jpg | same | `D:\FH6\dashes\z_nismo_sport\references\ref_04_enhanced_mode.jpg` (1200x600) |
| PH5 | NISMO cockpit: red-lit Sport tach, pods in place, wheel with red 12 o'clock marker (1.1, 1.2) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/specifications/nismo_design/z_2608_specifications_nismo_design_02.webp.ximg.l_full_m.smart.webp | https://www3.nissan.co.jp/vehicles/new/z/specifications/nismo_design.html | `D:\FH6\dashes\z_nismo_sport\references\ref_05_nismo_cockpit.webp` (1500x750) |
| PH6 | Whole cockpit: pods at the windscreen base, grained dash top (1.2, 8) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/interior/z_2608_interior_pc_01_v1.webp.ximg.l_12_m.smart.webp | https://www3.nissan.co.jp/vehicles/new/z/interior.html | `D:\FH6\dashes\z_nismo_sport\references\ref_06_cockpit_whole.webp` (1500x750) |
| PH7 | Centre-screen sport gauges (oil and water temperatures), the screen version of the pod style (5) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/interior/z_2608_interior_columns_01_v2.webp.ximg.l_4_m.smart.webp | same | `D:\FH6\dashes\z_nismo_sport\references\ref_07_centre_sport_gauges.webp` (600x680) |
| PH8 | NISMO 9AT sport display (red sector gauges) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/performance/nismo_design/z_2608_specifications_nismo_design_interior_02_v1.webp.ximg.l_4_m.smart.webp | NISMO design page | `D:\FH6\dashes\z_nismo_sport\references\ref_08_nismo_9at_display.webp` (600x580) |
| PH9 | NISMO 6MT display (viewed 2026-12-01: ENG OIL TEMP / PRESS and WATER TEMP / DIFF OIL twin gauges) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/performance/nismo_design/z_2608_specifications_nismo_design_interior_03_v1.webp.ximg.l_4_m.smart.webp | NISMO design page | `D:\FH6\dashes\z_nismo_sport\references\ref_09_nismo_6mt_display.webp` (600x580) |
| PH10 | Centre cluster: pods, vents, screen stacked (1.2) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/interior/z_2608_interior_05.webp.ximg.l_6_m.smart.webp | interior page | `D:\FH6\dashes\z_nismo_sport\references\ref_10_centre_stack.webp` (800x450) |
| PH11 | Start-up animation and mode change (video, poster image) (3) | https://www3.nissan.co.jp/content/dam/Nissan/jp/vehicles/z/2607/interior/z_2607_interior_video_01.webp (video: https://videos.nissan-cdn.net/nissan/ja-JP/videos/z_2607_interior_01_1080p.mp4) | interior page | poster: `D:\FH6\dashes\z_nismo_sport\references\ref_11_startup_poster.webp` (1920x720); video not fetched |
| PH12 | Z Proto demonstration meter cinemagraph (shift lights and redline at noon in motion) | https://www.nissan-global.com/EN/STORIES/RELEASES/the-essence-of-z-ness-3/ASSETS/IMG/Z-ness3_09.gif | https://www.nissan-global.com/EN/STORIES/RELEASES/the-essence-of-z-ness-3/ | `D:\FH6\dashes\z_nismo_sport\references\ref_19_zproto_meter_cinemagraph.gif` (1100x549, 331 frames) |
| PH13 | Tachometer cinemagraph and triple-gauge history photos (S31, 280Z-T, 350Z) | page figures | https://www.nissan-global.com/EN/STORIES/RELEASES/all-new-z-hidden-designs/ | S130 and 350Z dashes: `ref_23_s130_1981_dash.jpg`, `ref_22_350z_z33_pods.jpg`; US LHD cockpit `ref_21_us_lhd_cockpit.jpg` (same `D:` folder) |
| PH14 | S30 and later triple pods (gallery of nine) | page gallery | https://bestcarweb.jp/feature/column/412242 | not fetched (heritage covered by ref_22, ref_23) |
| PH15 | **New 2026-12-01.** NISMO Sport mode meter, sharp (answers 9.6) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2607/specifications/nismo_design/z_2607_specifications_nismo_design_cs2_04.webp | NISMO design page | `D:\FH6\dashes\z_nismo_sport\references\ref_15_nismo_sport_meter.webp` (1500x844) |
| PH16 | **New.** Left-hand-drive Z, pods from the seat (answers 9.4) | Wikimedia Commons `File:MIAS_2024_-_2024_Nissan_Z_RZ34_(interior).jpg` (CC BY-SA 4.0; credit in `SOURCES.md` on `D:`) | Commons | `D:\FH6\dashes\z_nismo_sport\references\ref_12_lhd_interior_mias2024.jpg` (4096x3072) |
| PH17 | **New.** Real NISMO photographed in a showroom (hooded screen, pods) | Commons `File:Nissan_Fairlady_Z_NISMO_(5BA-RZ34)_interior.jpg` (CC BY-SA 4.0) | Commons | `D:\FH6\dashes\z_nismo_sport\references\ref_14_nismo_interior_owner.jpg` (1920x1440 thumbnail; original refused, HTTP 429) |
| PH18 | **New.** Screen twin gauges incl. ACCEL (6MT) and DIFF OIL (S/ST) | z_2609_interior_columns_03.webp, _04.webp, z_2608_interior_columns_02_v2.webp (same CDN path as PH7) | interior page | `ref_16_screen_gauges_6mt_accel.webp`, `ref_17_screen_gauges_9at.webp`, `ref_18_screen_gauges_st.webp` (600x680) |
| OM24 | Owner's manual | https://zcca.org/wp-content/uploads/2025/10/2024-nissan-z-owner-manual.pdf | ZCCA | `D:\FH6\dashes\z_nismo_sport\references\ref_20_owner_manual_2024_z.pdf` (not re-read: no PDF renderer on the PC) |

Drive `references` folder (with `SOURCES.md`): https://drive.google.com/drive/folders/1KnokO4BLZbA174Y8J419nTy8AuwuXEFI (no image bytes were saved there). Since 2026-12-01 every photo above is on the external drive in `D:\FH6\dashes\z_nismo_sport\references\` with its own `SOURCES.md` (file, what it shows, URL, licence, pixel size); the Drive copies of the 2026-11-28 lists sit beside it as `SOURCES_drive_2026-11-28.md` and `FETCHED_drive_2026-11-28.md`.

## 3. How the real thing behaves, with motion notes
- **Start-up:** the past Z generations appear one after another (S10); the NISMO adds a red "flash" (S9). Timing, easing and length are **unconfirmed**: step 1 frames the PH11 video and an owner video of a NISMO start. The pods are stepper gauges: whether they sweep at ignition is **unconfirmed**.
- **Idle:** tach needle near 0 at about 4:30 to 5 o'clock in Sport mode (Computed in 4); boost pod near 0 or slightly negative (vacuum); turbo pod near 0; volt pod about 14 with the engine running (P3, P6).
- **Cruise:** boost below 0 at light throttle (the face prints vacuum to −1.0, P4); turbo pod low.
- **Pull to the limiter:** the needle climbs clockwise through the left side to the top; the shift lights fill green, yellow, then red, and red coincides with the needle at the redline at 12 o'clock (S3, S4). Fill direction (outside-in, left to right or centre-out) is **unconfirmed**; PH2 is too small. **Checked 2026-12-01 on the PH12 cinemagraph (ref_19, 331 frames at 30 ms):** the strip is 9 cells, mirrored: green, green, amber, amber, one long red centre cell (about twice as wide), amber, amber, green, green; it fills outside-in in pairs (outer greens first), and when the red centre lights the whole row turns red at once, as the needle reaches 12 o'clock; off cells stay faintly visible (11.2).
- **Shift point:** red lights at the user's set rpm (5,200 to 8,500) or the Auto point (S5). Whether it flashes at the limiter is **unconfirmed**; our rule is fixed anyway (7).
- **Gear change:** the 9AT NISMO halves downshift time against the Performance grade (NUS24); the gear figure changes with no documented animation (**unconfirmed**).
- **Braking, lateral G, reverse, neutral:** nothing documented for the meter; "N" shows as in PH2 and PH3.
- **Shut-down:** **unconfirmed**.

## 4. The maths
No row in "Real geometry and maths". The dial angles and pod scales the tests can assert:
- **Sport tach angle** (Computed from Seen PH2): with 7,000 at 12 o'clock and 0 at about 4 o'clock (120° clockwise from 12), the scale runs 240° ÷ 7 = 34.3° per 1,000 rpm, so 8,000 lands 34.3° past 12 and a 700 rpm idle at 144° (just past 4 o'clock). For our dash: θ(rpm) = θ_red + (rpm − redline) × k, with θ_red = 0° (12 o'clock) and k = sweep ÷ max_rpm, the redline taken from `shift_rpm` or the red start the dash uses. Test: rpm = redline gives θ = 0. **Corrected 2026-12-22 (PH15, every tick from 0 to 8,500):** the scale is not even. 0 stands at 126°, 2,000 at 180° (27° per 1,000 rpm), then 36° per 1,000 to 7,000 at 0° and 8,500 at 54°; the photo keeps within 1.8° of that once the camera's turn of 2.7° is taken out. For our dash: 0 at 126°, 2/7 of `shift_rpm` at 180°, `shift_rpm` at 360°, even in between.
- **Boost pod units** (Computed): kPa = psi × 6.894757; the face reads ×100 kPa, so 14.7 psi (the Z's peak boost per WIK) = 101.4 kPa = 1.01 on the face; the face's ends are −14.5 psi and +21.8 psi.
- **Turbo face** (Computed): full scale 25 × 10,000 = 250,000 rpm.
- **Torque fallback** (Computed): τ = P × 60 ÷ (2π × rpm); NISMO at 313 kW and 6,400 rpm gives 467 N·m (the quoted peak, 521 N·m, is at lower rpm). Test: P = 0 or rpm < idle ÷ 2 gives 0, never a division blow-up.

## 5. Telemetry mapping
| Visual part | Input | Status | Transform |
|---|---|---|---|
| Sport tach needle | `rpm`, `max_rpm`, `idle_rpm` | verified | 4; clamp to the scale; scale numerals from `max_rpm` |
| Red zone start at 12 o'clock | `shift_rpm` (or `max_rpm` × the Z's 7,000 ÷ 8,000 fraction when absent) | derived | rotation fixed so this value sits at 0° |
| Shift lights (green, yellow, red) | `shift_fraction` | derived | segment count lit; red at 1.0; limiter strobe (7) |
| Gear | `gear` | verified | "R", "N", 1 to 10+ |
| Speed | `speed`, `unit` | verified | tabular figures |
| Boost pod | `boost` (`boost_psi`) | verified | 4, ×100 kPa face (psi face option, 9) |
| Turbo-speed pod, replaced | see below | | |
| Volt pod, replaced | see below | | |
| Centre emblem flare | `throttle` | verified | flare width 40 to 100% with throttle, never a flash |
| Start-up sequence | `race_on` false to true | verified | plays once per session start |

**What the game cannot send** (and the replacement for each):
1. **Turbo speed** (centre pod). **Recommended: POWER pod**, printed exactly like the turbo face (0 and five numerals, "×100kW" or "×100PS" by `power_unit`, the turbo symbol swapped for a crank symbol), driven by `power` (verified). The face range is printed, as on a real gauge: 0 to 5 by default, a 0 to 10 face chosen at session start for cars above 450 kW, and the needle pegs at the stop past that. Second: **TORQUE pod** (×100 N·m, decoded, offset confirmed at check C, fallback from section 4). Third: **SPOOL pod**, boost rate of change shown as a centre-zero gauge (MODEL label, derived from `boost` and the timestamp).
2. **Voltage** (left pod). **Recommended: G pod** in the voltmeter's layout, longitudinal G centre-zero (braking left, acceleration right, −1.5 to +1.0), from `g_long` (verified), on the `needle` spring. Second: **FUEL pod**, honouring the S30's centre fuel-and-volt gauge (1.3), driven by `fuel` (decoded, offset confirmed at check C; if fuel never moves in a session the pod falls back to G). Third: an **AMP-style centre-zero** face (the US 240Z's ammeter look) driven by signed `g_lat`.
3. **Oil temperature, oil pressure, water and transmission or differential temperatures** (Sport-mode right side, S6). **Recommended:** drop them and give the space to the shift-light row and the speed, which the brief already does. Second: two small screen gauges in the same red-sector style for **tyre temperature front and rear average** (decoded `tyre_temp`, check C) labelled as such.
4. **The screen's own boost gauge** (left side, S6): the pod already shows boost, so drop it and put the tabular speed there (the brief's layout). Second: a **throttle and brake pair** drawn as the screen's red-sector arcs.
5. **Range, trip, outside temperature, clock, driver-assist picture (Normal and Enhanced modes), navigation and audio:** not built; the mode is fixed to Sport. Replacement: the **past-generation start-up** (S10) as the dash's greeting, which needs no data.

## 6. Edge cases
- **Max rpm 0 or tiny:** hold the needle at 0, hide the numerals, keep the pods live. **Idle near max:** keep a minimum 1,000 rpm of scale below the red start.
- **High-revving (12,000+):** the 12 o'clock rotation holds; numerals step every 2,000 rpm when more than ten would print. **Diesels (4,500):** same rule, fewer numerals.
- **EVs** (single gear, no idle): the tach still works from `rpm`; the boost pod rests at 0 and is labelled; the power pod becomes the useful one.
- **Reverse, neutral, gear above 10:** "R" and "N"; two-digit gears in the same box. The NISMO itself has 9 forward gears.
- **mph and km/h, hp and kW:** speed label follows `unit`; the power face prints "×100PS" or "×100kW" (Computed: 313 kW = 420 hp, 426 PS).
- **Limiter bounce of about 50 rpm a frame:** hysteresis on the red shift-light state (on at 1.0, off below 0.97); the needle follows instantly, the strip does not flicker except by the strobe rule.
- **Spikes and crashes:** the G pod clamps at its printed ends and the spring keeps it from slamming; the boost pod clamps at −1.0 and 1.5.
- **Airborne:** G near zero; nothing special.
- **Stale or paused stream:** the app hides the dash.
- **Palette extremes and random palettes:** pod print and needle keep a contrast check against black; the tach outline stays `accent`, red never used for structure besides the outline the real car has (counted in the red budget).
- **Font swap:** the pod numerals and screen figures follow it; the unit legends stay small caps.
- **Reduced-flash mode:** the shift strip breathes at 2 Hz; the start-up red flash becomes a fade.
- **Colour-only cues:** the shift strip also changes length and the red segment is the full strip, so colour-vision users read the fill; the pods are read by angle.

## 7. Signature moments
- **Limiter / shift strobe** (only the strip strobes, 10 Hz at 50% duty; 2 Hz breath in gentle mode). Idea A, **recommended**: the real Z strip, green then yellow then red segments filling toward the centre, the whole row turning red at the shift point with the needle at 12 o'clock, and only this row strobing on the limiter. Idea B: the red outline round the tach brightens to a steady `shift` at the shift point (the brief's idea) while the strip strobes. Idea C: the centre NISMO emblem's flare narrows to a hot line at shift, steady, no flash.
- **Gear change.** Idea A, **recommended**: the gear figure swaps with a fast vertical wipe (token motion) while the boost pod needle dips and recovers on its spring, so the two eras answer differently to one shift. Idea B: the red outline sweeps once round the dial on an upshift (a 120 ms arc, rank 3 luminance). Idea C: a short downshift echo of the start-up "red flash" at 20% on the outline only.

## 8. What it needs from the 4K library
The pre-build kit for #57 (PR #18, branch `origin/claude/project-thread-ib67x9`, manifest present):
- `hooded_pod_170` (Blender sprite, 186 px, three light keys): the cowl. It is a symmetric tube with a polished chrome inner ring and a "crackle" outer material. The real cowl has a forward visor on top and a dark satin ring (P7), so it needs a remake (gap below).
- `pod_crystal_170` (Blender, 180 px): the lens reflections over the needle. Usable as is.
- `crackle_black_paint` (computed 4096²): **wrong for this car too.** The Z's dash top and cowls are fine-grain matte (P8), not crackle or wrinkle paint. HakosukaS20's note handed it to this dash; neither dash should use it.
- `dash_top_leatherette` (computed 4096², 20 px Worley grain): close to the real fine grain; check the grain scale against PH1 at step 1. Stitching on the real dash top is **unconfirmed**.
Shared parts to reuse: `antiglare_matte_grain` (other kits) over the screen part; `lcd_backlight_mura` (SkylineR34Mfd kit) at very low strength for the TFT's backlight glow; the NISMO and Z logos in `assets/logos/`.

LIBRARY GAP: visor-topped pod cowl, Blender sprite about 186 px for a Ø170 pod, a black fine-grain cylinder whose top edge juts forward as a short visor, with a dark satin bezel ring (no chrome), three light keys; replaces `hooded_pod_170` (blender-hero-assets).
LIBRARY GAP: orange-red pod needle with black hub cap, Blender sprites, needle about 70 × 4 px tapered and cap about Ø14 for a Ø170 face, painted plastic with an unlit and a lit pass, tinted at run time for the needle-colour choice (blender-hero-assets).
LIBRARY GAP: fine-grain matte black plastic swatch, 4096² seamless with height and normal, the soft-touch grain of the cowls and their base (asset-forge computed surface).
LIBRARY GAP: TFT cover-glass and pixel-grid swatch, a smoked anti-glare cover over a visible RGB stripe at the 12.3-inch panel's pitch (pitch **unconfirmed**), for the screen part at 1:1 (asset-forge computed).

## 9. Departures and open questions for the board
1. **Catalog correction: the red zone starts at 12 o'clock; it does not end there.** The brief says the dial is "turned so that the red zone ends at 12 o'clock". Nissan and the race driver put the redline (the start of the red) at the top, and PH2 shows red from 7 at 12 o'clock running clockwise past 8 (S3, S4, S6).
2. **Catalog correction: idle sits at the lower right.** The brief's Risk line says "keep idle at the lower left". In the real Sport mode 0 is at about 4 o'clock and the scale climbs clockwise through the bottom and the left (S6, section 4).
3. **Catalog correction: the pods are modern period-style gauges, not 1969 hardware.** Faces, needles and cowls follow the RZ34 (1.2), with the S30 as heritage only (1.3). The "crackle-black finish" in the brief's Phase 6 line is wrong: fine-grain matte (P8).
4. **Pod order:** left volt, centre turbo, right boost (P2). The brief's boost, power, G order puts boost first; keep the real positions so pod 1 (left, replacing volt) is G, pod 2 (centre) is power, pod 3 (right) is boost. Step 1 confirms the US order. **Corrected 2026-12-01:** the left-hand-drive car puts boost on the left (PH16), so the brief's order (boost, power, G from left to right) is the real LHD order and stands; the right-to-left order above was the Japanese RHD car.
5. **Boost face units:** Japan prints ×100 kPa (P4). Whether the US face prints psi is **unconfirmed**; offer both faces and follow `unit` if a psi face is confirmed. **2026-12-01:** the US-unit screen boost gauge prints psi, −15 to 20 (PH12); the US pod face is still unread, so both faces stay, chosen by `unit`.
6. **NISMO tach face:** red outline only, or a red-filled face as PH5 suggests? Step 1 needs a sharp NISMO meter photo. **Answered 2026-12-01 (PH15):** black face, glowing red outline ring with a red inward wash (S9, 11.2).
7. **Shift strip:** the real strip is a full-width row across the screen top in three colours (S3, S6); the brief's 740 × 28 bar of 10 cells keeps the idea. Fill direction to confirm. **Corrected 2026-12-01:** the strip is not full width; it spans about 0.9 of the tach's diameter and sits on the dial's top edge, 9 cells filling outside-in (section 3, 11.2).
8. **Centre emblem:** NISMO logo (S9) on our default; the standard Z's chrome Z and blue flare as an option.
9. **Display mode fixed to Sport;** Normal and Enhanced are not built (as the brief says).
10. **Pod night lighting** to confirm (P9) before the board draws the night state. Still open after 2026-12-01.

## 10. Sources
Nissan (maker):
- NUS24: Nissan, "New 2024 Nissan Z NISMO: Amplifying the sports car experience" (BusinessWire copy of the US press kit release) https://www.businesswire.com/news/home/20230731443052/en/New-2024-Nissan-Z-NISMO-Amplifying-the-sports-car-experience ; press kit page https://usa.nissannews.com/releases/2024-nissan-z-press-kit ; Canada https://canada.nissannews.com/releases/2024-nissan-z-press-kit
- NGL21: Nissan global premiere release, August 2021 (full text via The Auto Channel) https://www.theautochannel.com/news/2021/08/18/1035079-new-nissan-z-close-up-official.html ; original https://global.nissannews.com/en/releases/all-new-nissan-z-premieres-in-new-york
- ZN3: Nissan Stories, "The essence of Z-ness #3" https://www.nissan-global.com/EN/STORIES/RELEASES/the-essence-of-z-ness-3/
- HID: Nissan Stories, "Hidden design elements in the all-new Nissan Z" https://www.nissan-global.com/EN/STORIES/RELEASES/all-new-z-hidden-designs/
- NJP: Nissan Japan web catalogue, interior https://www3.nissan.co.jp/vehicles/new/z/interior.html
- NJPN: Nissan Japan, NISMO design https://www3.nissan.co.jp/vehicles/new/z/specifications/nismo_design.html
- OM24: 2024 Nissan Z Owner's Manual, pp. 2-4 to 2-12 https://zcca.org/wp-content/uploads/2025/10/2024-nissan-z-owner-manual.pdf

Press and owners:
- JAL: Jalopnik, "Here Are Five Great Design Details On The 2023 Nissan Z" (Jason Torchinsky) https://jalopnik.com/here-are-five-great-design-details-on-the-2023-nissan-z-1847506658
- YD: Yanko Design, "2025 Nissan Z NISMO Review" https://www.yankodesign.com/2025/11/24/2025-nissan-z-nismo-review-a-modern-icon-that-earns-its-badge/
- COB: COBBY, Fairlady Z interior https://cobby.jp/fairladyz-interior.html
- BCW: Best Car Web, on the new Z's triple meter https://bestcarweb.jp/feature/column/412242
- WIK: Wikipedia, Nissan Z (RZ34) https://en.wikipedia.org/wiki/Nissan_Z_(RZ34) (secondary; redline 6,800 and boost 14.7 psi need a primary source)

Heritage:
- ZST: The Z Store, factory amp/fuel gauge 1970 to 1972 240Z https://www.thezstore.com/product/199/factory-amp-fuel-gauge-70-72-240z
- CW: Car Watch, Pivot replica gauges for Hakosuka, Kenmeri and S30 https://car.watch.impress.co.jp/docs/news/1485447.html

Repo: `program/phases/07-cluster-factory/CATALOG.md` (brief, Retro wish), `CLUSTER_PROMPT.md`, `docs/design/families/modern-digital.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, PREBUILD.md and kits.rs on `origin/claude/project-thread-ib67x9`, sibling notes `hakosuka_s20/RESEARCH.md` and `gtr_nismo_mfd/RESEARCH.md`.

New on 2026-12-01: PH15 to PH18 and OM24's saved copy (section 2); Nissan Stories image paths for PH12 and PH13 (`.../the-essence-of-z-ness-3/ASSETS/IMG/Z-ness3_09.gif`, `.../all-new-z-hidden-designs/ASSETS/IMG/`); Wikimedia Commons for the two showroom photos. Nissan USA lists the gauges as "turbocharger boost, turbocharger turbine speed, voltmeter" in its 2024 specification sheet (https://zcca.org/wp-content/uploads/2025/10/Specifications-2024-Nissan-Z.pdf, as quoted by a web search on 2026-12-01; the order there is a list order, not a position).

## 11. Research-ahead (orch-retro, 2026-12-01)

Done by the orch-retro research-ahead pass, before the build thread, from the brief in that pass. Photos were opened and measured with `visual-review` (crop, annotate with protractor, probe) and colours sampled from the photos' pixels; press photos are retouched, so every hex below is **approximate** and tagged Seen. No cargo, no GPU job, no commit.

### 11.1 What was verified and corrected
| Point | Result | Label |
|---|---|---|
| S1 to S5, S10, S12, P1, P3, NGL21, ZN3, HID, NJP quotes | Not re-read in full this pass; the NJP, ZN3 and HID pages were opened for their images and match the note | Cited (2026-11-28), page checked 2026-12-01 |
| OM24 pages 2-4 to 2-12 (S2, S5, P3) | PDF saved to `D:`, but no PDF renderer is on the PC and the web reader returned the compressed stream: **not re-read** | Cited (2026-11-28) only |
| S6 Sport tach geometry | 7 at 12 o'clock; 0 at about 4 o'clock; red band 7 to about 8.6 with a white end tick; confirmed on PH2, PH12, PH15. Not even: 27° per 1,000 rpm up to 2,000, then 36° (corrected 2026-12-22, section 4) | Seen |
| Sport tach = kit `DialMode::Track` | `needle_dial.rs` Track: start = 270° − shift ÷ full × 270°. For full 8,000 and shift 7,000: start 33.75°, 33.75° per 1,000 rpm. **Does not fit (2026-12-22):** the kit's scale is even, the car's is not; the dash needs its own angle function (section 4) | Computed |
| Idle position | PH15 needle (gear P, engine running) at 52° screen angle: (52 − 30) ÷ 34.3 = 0.64 → about 650 rpm, lower right between 0 and 1 | Computed from Seen PH15 |
| S9 NISMO face | Black face with a glowing outline ring, not a red-filled face; corrected in S9 | Seen PH15 |
| Shift strip | 9 cells G G A A [R wide] A A G G, outside-in by pairs, whole row red at the shift point; width about 0.9 × the tach diameter, on the dial's top edge; cells are slanted parallelograms with a dim mirror row under them (the screen's fake floor reflection); off cells stay faintly lit; corrected section 3 and 9.7 | Seen PH2, PH12 (frames 0 to 154), PH15 |
| Pod order | LHD: boost left, turbo centre, volt right; corrected P2 and 9.4 (the brief's order stands) | Seen PH16 |
| Pod sweep | Turbo 227°, volt 237° (centre (397.5, 213.75) and (153.75, 210) in PH1 pixels; end points read at 4× zoom); take 230° ± 5°. On the PH1 ring's outer radius R (91 px): ring to 0.81 R, step to 0.67, scale arc 0.64, hub 0.216, needle 0.556 out and 0.22 back, pods 2.73 R apart (2026-12-22, `measure_r5.py`) | Computed |
| Pod needle and hub | Tail about 1/3 of the pointer; hub dome about 0.3 × face Ø; corrected P6 | Seen PH1 at 4× |
| Pod proportions | Face Ø : satin bezel outer Ø : cowl outer Ø ≈ 1 : 1.37 : 1.6 (PH1 volt pod: 120, 165, 190 px at 800 px wide) | Computed from Seen PH1 |
| NISMO screen left gauge | The 6MT NISMO's Sport mode shows a **G-Force** circle (crosshair, red dot, "Hold to RESET") where the 9AT NISMO and the standard Z show Boost | Seen PH5 (4× crop) vs PH15, PH2 |
| Screen needles | NISMO screen needles are red (#FF4434 tach, #FC021E boost); the standard Z's are orange (boost #FA974F) | Seen PH15, PH2 |
| Boost units | US-unit screen boost gauge prints psi, −15 to 20 (PH12); Japan prints ×100 kPa | Seen |
| ACCEL gauge | The standard 6MT screen offers an ACCEL twin reading (0 to 1, shown as %) beside water temperature | Seen PH18 (ref_16) |
| Start-up poster | An S30 silhouette lit in green light on black (PH11): the past-generations greeting is light-painted cars, not line art | Seen PH11 |
| P9 pod night lighting | Still open | none |
| P8 dash grain | Fine soft-touch grain, barely visible at PH1's scale: confirmed; the prebuilt leatherette is far coarser (11.4) | Seen PH1, PH16 |

### 11.2 The real display's look, precisely (for the board)
**Screen part (12.3-inch TFT, LED backlit, Sport mode).** Seen PH2 (standard), PH15 (NISMO), PH12 (US units).
- Background true black (#000000 to #000004 sampled); no visible panel grey in the press images.
- Tach: thin white outer circle (standard, #FFFFFF core, about 0.6% of the dial radius), or on the NISMO a thick glowing ring: hot core #FC487B (peaks near #ECDEEF), glow #BB0224 falling to #8A010E about 6% of the radius outside. Inside the ring a band of fine concentric hairlines (grooves) about 10% of the radius wide carries the ticks; in the red sector the band fills red (#F00C2F NISMO, #DE4B21 standard). Major ticks white bars at every 1,000 (about 10% of R long, 2.5% of R wide), minor white ticks at 500. Numerals white, upright humanist sans (Nissan's own face; **Our reading:** Saira is the nearest OFL family in the kit), cap about 14% of R, on a ring at about 80% of R.
- Centre: the "Z" emblem (chrome, black fill) over a horizontal lens flare, blue on the standard car (#4466BA), pink-white on the NISMO (#C85573, face wash #872A3F at the centre to #530014 at mid-radius), with a soft floor shadow under the Z. "SPORT+" pill #FF2877 with white text under it; "x1000r/min" white small text under that.
- Needle: thin, tapered, from off-centre (it starts outside the emblem; no visible hub), #FF4434 NISMO, orange on the standard car.
- Gear upper left of the dial (white, cap about 24% of R, a small subscript mode letter "s"), speed upper right (white, same cap) with "km/h" or "MPH" small to its right.
- Shift strip: lit green #42A451, amber #CCB79B (pale), red #C42626 (all read from the 256-colour GIF, so approximate); off cells green #052413, amber #392E0D, red #380F1A (PH15).
- Twin gauges: white circle, red end sectors, a horizontal divider, two digital values with icons, labels above and below in white caps.

**Pods (analogue stepper gauges, period style).** Seen PH1 at 4×, PH16.
- Face matt black #0B0B0E; print white #FFFFFF (numerals) and light grey #C4C3C5 (legends "VOLT", "TURBO SPEED", "BOOST", "x10kRPM", "x100kPa"); upright sans, numerals with a flat-topped 1 and open 4; legends in caps, unit legends mixed case.
- Scale: 230° from about 7:30 to 3 o'clock, thin white arc on the outer edge of the ticks, radial end stops at both ends, major bar ticks with numerals, minor ticks between.
- Needle orange #F57540 (sampled #F4713B to #F97A45), painted plastic, counterweight tail, over a matte black hub dome (#130A0C).
- Bezel: a wide satin dark-grey ring (highlight #7A797A, body near black), one soft highlight on the upper inner edge; inside it a thin black step ring to the face.
- Cowl: black fine-grain plastic, the upper third thickened into a visor that juts toward the driver (highlight #9F9F98 on its top edge); cowls stand side by side with almost no gap on a black grained base (dash #211F21 lit, darker in shade).
- Lens: flat clear glass; reflections are the windscreen sky (a pale band on the upper face) and the cowl interior.

### 11.3 Photo list on `D:`
`D:\FH6\dashes\z_nismo_sport\references\` holds 23 reference files (22 images, one of them the animated GIF cinemagraph, and 1 PDF manual) plus `SOURCES.md` and the two copied Drive lists: ref_01 to ref_12, ref_14 to ref_24 (ref_13 was refused, HTTP 429). `SOURCES.md` there gives file, what it shows, URL, licence or credit, and pixel size for each.

### 11.4 Kit & Prebuild Reuse Gate
- `KPR1`: yes — `assets/clusters/z_nismo_sport/prebuild/manifest.json` (4 items: `hooded_pod_170`, `pod_crystal_170`, `crackle_black_paint`, `dash_top_leatherette`), `README.md`, `sheet.png`, and Drive `z_nismo_sport/prebuild/` (plus `hooded_pod_170_emission.png`, the masters in `computed/`) read.
- `KPR2`: yes — mapping: tach and pod ticks `shape::TickRing`; tach angle `common::needle_dial` `DialMode::Track` (11.1); NISMO ring glow `shape::Outline` plus the bloom pyramid; face wash and flare `paint::Gradient`; shift cells `sd_polygon` / `shape::Piece`; red shift state `anim::Hysteresis` (on 1.0, off 0.97); limiter `anim::Strobe` / `StrobeClock`; pod needles `anim::Spring` (`needle` spring); dash grain fallback `noise::fbm2`; legibility `pool`; logo `logo::LogoIndex` / `CarLogo`; type MSDF `text`.
- `KPR3`: yes — reuse `common::hero_gear::HeroGear` (gear), `common::speed::TabularSpeed` (speed), `common::needle_dial` (Track geometry; check its hub and tick drawing can be turned off for the screen tach), `common::label::logo_zone`, `common::signed_bar` (if a centre-zero bar is wanted), `housing::shown`, `review::STATES`. `common::shift::PodShape` has `Pill`, `RoundRect`, `Jewel`, `Diamond` but no slanted parallelogram: the Z's cells need a new shape (add a `Slant` variant to `PodShape` through the coordinator, or a dash-local cell; justification in `KPR5`). `review::RACE_PAGE` / `LapTracker`: not on `main` (no). `common::gball` is not used, to stay apart from GtrNismoMfd's G plot.
- `KPR4`: NOT ASSESSED — no recipe yet; `tools/asset-forge/src/hero/` has `rig.rs`, `mat.rs`, `part.rs`, `geom.rs` for the remade cowl and needle (blender-hero-assets).
- `KPR5`: yes — departures with reasons: the visor-topped cowl (the prebuilt tube has no visor and a chrome ring, P7), the orange needle with tail and hub dome sprite (P6), the fine-grain plastic swatch (P8), and the slanted shift cell (11.1). The four LIBRARY GAP lines of section 8 stand.
- `KPR6`, `KPR7`: NOT ASSESSED — closing-review checks.
- `KPR8`: inspected at 2× (`visual-review sheet --straight`, crop): `hooded_pod_170` **no** — a symmetric tube, polished chrome inner ring with blue-white glints, no visor; wrong hardware for the Z, reject. `pod_crystal_170` **yes** — dim diagonal reflection band, clean alpha edge, usable over the pod faces. `crackle_black_paint` **no** — wrong material (P8), not used. `dash_top_leatherette` **no** — 20 px Worley cells with a dark groove network read as reptile or cracked plates at 1:1, far coarser than the soft-touch grain of PH1; regenerate at 3 to 5 px cells with shallow relief, or use `noise::fbm2` procedurally; its seamless wrap was NOT ASSESSED.
- `KPR9`: NOT ASSESSED — no SDXL prompt yet. When the swatch is made in ComfyUI, the prompt names only "fine-grain soft-touch black plastic", never gauges or dials.

### 11.5 5-golden benchmark notes
Viewed `tests/golden/images/{LiquidGlass,PorscheAnalog,BoschDdu,RetroCyber}_01_idle.png`, `LiquidGlass_hood_01_idle.png`, `RetroCyber_hood_01_idle.png`, `Gt7HoodPro_hood_01_idle.png` and both `_03_redline_strobe` of PorscheAnalog and RetroCyber, on one sheet.
- **LiquidGlass:** take the true-black separation between detached parts. Avoid glass drops and refraction: the Z's screen has flat cover glass and the pods flat lenses.
- **PorscheAnalog** (a what-not-to-do for TJX's points of 2026-12-01): no overlapping dials (the pods keep a gap and never sit on the screen's glass; the tach never sits under a pod); no plastic-looking bezels (the satin rings and visor cowls are Blender-rendered with one soft highlight and real shade under the visor); no flat faces (pod faces shaded by the visor, with lens reflections); no gear lens over the tach (the gear is a screen graphic in the emblem's place, not a lens); speed shown once (upper right only, no second speed readout). Take only its rendered-hardware depth, for the pods.
- **BoschDdu:** take tabular figures and the clean cell spacing of its LED row for the 9-cell strip. Avoid its carbon frame and tile grid; the Z screen has no tiles.
- **Gt7HoodPro:** take legibility without boxes (black keylines, no panels behind the numbers) and a compact plinth (the pods' grained base). Unlike its dark-until-alert strip, the Z's off cells stay faintly visible, as the real screen does.
- **RetroCyber:** take its faithfulness to one display technology. Avoid its scanlines, phosphor tint and cavity: the Z's period technologies are a TFT and printed analogue faces, neither of which has scanlines.

### 11.6 Sibling separation
ZNismoSport's skeleton is one centred noon-redline tachometer on a TFT, the gear in the dial's centre, a 9-cell slanted strip on the dial's top edge, and a row of three touching visor-topped pods standing on a dash base above the strip. `PorscheAnalog` is five overlapping round tubes in a row with the tach in the middle and a gear lens; nothing here overlaps and there is only one big dial. `SkylineR34Mfd` is a period dial at (0, −20) with the gear in an LCD window at its foot, speed in a window to the left, a straight 12-lamp row and two rectangular MFD tiles outboard; ZNismoSport has no rectangular tiles and no LCD window. `RetroCyber` is a wide Supra VFD cavity with a stepped bar tach, seven-segment speed and gear; no round dial at all. `HakosukaS20` is two big round dials side by side with the gear on a number drum between them and four small dials stacked outboard; ZNismoSport has one big dial and its small gauges are above, not beside. `GlyphDotMatrix` is a dot-matrix field (dot gear and speed, dot bar), with no dial. `GtrNismoMfd` is asymmetric: a toothed-ring tach with the gear window at its upper right, speed inside the dial's lower half and six gauge slots stacked beside it; ZNismoSport is symmetric with its secondary gauges in a row above. `SynthwaveOutrun` is a letterbox horizon with a sliced sun, no dial and no pods.

### 11.7 Proposed board layout (cockpit)
**Replaced by board R5 (2026-12-22):** the places as drawn are in [SKILLS.md](SKILLS.md). What follows is the first proposal.

Envelope: local x −720 to 720, y −320 to 240 around the anchor (1920, 1835), so 4K x 1200 to 2640, y 1515 to 2075 (`fh6-kit` `cluster.rs`, `data/design_tokens.json`). Rank 1 gear and shift strip, rank 2 speed, rank 3 tach, rank 4 pods and twin gauges, rank 5 logo. Coordinates are 4K pixels (local in brackets).

| Zone | 4K box or centre | Period technology | Default colours |
|---|---|---|---|
| Pods, left to right BOOST, POWER, G (LHD order) | centres (1745, 1605), (1920, 1605), (2095, 1605) [(−175, −230), (0, −230), (175, −230)]; face Ø112, satin bezel outer Ø152, cowl outer Ø170 (top at y 1520), visor lip to y 1515 | analogue stepper gauges: silk-screened black face, painted needle with tail, hub dome, flat glass, satin bezel, visor cowl (Blender sprites, three light keys) | face #0B0B0E, print #FFFFFF, legends #C4C3C5, needle #F57540, bezel highlight #7A797A, cowl highlight #9F9F98 |
| Dash base under the pods | x 1620 to 2220, y 1685 to 1697 [y −150 to −138] | fine-grain soft-touch plastic | #211F21 lit, fading to #000000 |
| Screen frame (TFT cover glass) | x 1450 to 2390, y 1700 to 2070 [x ±470, y −135 to 235] | 12.3-inch TFT behind smoked anti-glare glass, thin black frame; inside is true black, never a grey slab | frame edge highlight at 15% luminance at most |
| Shift strip (rank 1) | 336 × 16 centred at (1920, 1715) [(0, −120)]; 8 cells 30 wide, centre cell 64, gaps 4, slanted 12° | TFT graphic with its dim floor reflection below | lit #42A451 / #CCB79B / #C42626, off #052413 / #392E0D / #380F1A |
| Tach (rank 3) | Ø340 at (1920, 1895) [(0, +60)], y 1725 to 2065; noon redline, `DialMode::Track` | TFT graphic | numerals and ticks #FFFFFF, red sector #F00C2F, NISMO ring core #FC487B, glow #BB0224, needle #FF4434, face wash #530014 |
| Gear (rank 1) | cap 120 centred at (1920, 1895) [(0, +60)], over the flare where the Z emblem sits | TFT graphic | #FFFFFF; flare #C85573 behind |
| Logo zone (rank 5) | 120 × 26 centred at (1920, 1800) [(0, −35)], where the NISMO wordmark is printed | TFT graphic | car brand logo (NISMO wordmark on the Z NISMO), custom name allowed |
| Speed (rank 2) | cap 96 right-aligned to x 2300, baseline y 1823 [(+380, −12)], unit "km/h" / "mph" small to its right | TFT graphic, tabular figures | #FFFFFF |
| Twin gauge left: ACCEL / BRAKE | Ø160 at (1590, 1945) [(−330, +110)] | TFT twin gauge, red end sectors (ref_16's ACCEL) | ring #FFFFFF, sectors #F00C2F, needles #FF4434 |
| Twin gauge right: TYRE TEMP F / R | Ø160 at (2250, 1945) [(+330, +110)] | same | same; falls back to SLIP if tyre temperature is not confirmed at check C |

Lighting rank: gear and speed full white; tach numerals full white but smaller; pods rank 4 (no glow, shaded by the visor, print not brighter than the tach numerals); NISMO ring the only glow, steady, counted in the red budget. The board must keep a gap of at least 5 px between cowls and keep the cowls off the screen glass.

**OSD keys (`config.extra`).** Needle colour: `ZNismoPodNeedle` = `orange` (default) / `white` / `yellow` / `red` / `palette`; `ZNismoTachNeedle` = `nismo` (default, #FF4434) / `orange` (standard Z) / `palette`. Backlight or display colour: `ZNismoScreenGlow` = `nismo` (red ring and pink flare, default) / `z` (white outline, blue flare) / `palette`; `ZNismoPodLamp` = `white` (default) / `warm` / `amber` / `red` (print lighting at night). Face colour: `ZNismoPodFace` = `black` (default) / `white` / `grey`. Hardware: `ZNismoPodBezel` = `satin` / `chrome` / `red`; `ZNismoShiftRamp` = `gar` (green, amber, red, default) / `single`; `ZNismoBoostUnit` = `auto` (follows `unit`) / `kpa` / `psi`; `ZNismoEmblem` = `nismo` / `z` / `custom`. Gear, speed and shift strip stay readable in every choice.

### 11.8 Open after this pass
1. Pod night lighting (P9).
2. Whether the NISMO's pod needles are red or orange (P6).
3. The US pod face's boost units (psi or ×100 kPa) (9.5).
4. OM24's pages were not re-read this pass (no PDF renderer).
5. The tach's display typeface (Nissan's own); Saira is Our reading.
6. Start-up timing and shut-down (section 3); the PH11 video was not fetched.

### 11.9 What the build thread can now skip
- Fetching the reference photos: all are on `D:` with `SOURCES.md` (11.3).
- Finding a sharp NISMO meter photo (PH15) and the LHD pod order (PH16).
- Measuring the tach geometry and the pods' sweep: done (11.1; the uneven rev scale was found on 2026-12-22, section 4).
- Working out the shift strip: 9 cells, colours, fill order and the all-red shift state (section 3, 11.2).
- Sampling the period colours for the board (11.2).
- The 5-golden inspection and the reuse-gate pre-Penpot lines (11.4, 11.5), and the prebuild vetting: the board can plan to remake the cowl and the grain swatch now.
- The sibling paragraph (11.6) and a first layout within the envelope (11.7); the board still decides.
