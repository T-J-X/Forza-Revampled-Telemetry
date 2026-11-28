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
| S9 | NISMO: "The graphics in the fully digital TFT meter display feature a red outline around the tachometer, a NISMO logo and a special red 'flash' during the start-up animation." In the NISMO cockpit photo the Sport-mode tach reads as a dial filled with red light. | Cited NUS24; Seen PH5 (low resolution, **unconfirmed** whether the face is red or only the outline) |
| S10 | Start-up (all grades): pressing the start button plays an animation in which the past models (S30, S130, Z31, Z32, Z33, Z34, RZ34) appear one after another. | Cited NJP |
| S11 | Steering wheel of the NISMO: leather and Alcantara with a red marker at 12 o'clock, so the wheel's marker, the redline and the shift lights all line up at the top. | Cited NUS24; Our reading |
| S12 | 2024 Z NISMO: 9-speed automatic only, Sport+ mode, 420 hp at 6,400 rpm, 384 lb-ft from 2,000 to 5,200 rpm. A manual NISMO came later (Japan MT switch on the current NISMO page; US 2026 model year). | Cited NUS24, YD, NJPN, WIK |
| S13 | Engine redline: 6,800 rpm (secondary source). The press images show the red zone starting at 7 on the display. **Unconfirmed** which one the 2024 NISMO's display uses. | Cited WIK; Seen PH2, PH3 |

### 1.2 The three pod gauges
| # | Fact | Label |
|---|---|---|
| P1 | "Three analog pod gauges on the instrument panel (boost, turbo speed, volt) within the driver's eyesight", inspired by previous generations. | Cited NGL21 |
| P2 | Japanese order, seen from the seat: left voltmeter, centre turbo speed, right boost ("写真右からブースト計、ターボ回転計、電圧計"); the voltmeter is on the left "as on past Fairlady Z". The Japanese car is right-hand drive. **Unconfirmed:** whether the US left-hand-drive car keeps this order (the pods sit on the centre line, so it may). | Cited NJP, COB |
| P3 | Manual: the boostmeter "indicates boost pressure of the engine"; the turbo speedometer "indicates revolutions of the turbocharger"; the voltmeter reads battery or generator voltage, normal range 11 to 15 V. | Cited OM24 p. 2-12 |
| P4 | Faces (Japanese press photo): matt black faces, white upright sans numerals, white major and minor bar ticks, a thin white arc along part of each scale. Volt: 8, 10, 12, 14, 16 with "V", a battery symbol and "VOLT". Turbo: 0, 5, 10, 15, 20, 25 with "×10kRPM", a turbo symbol and "TURBO SPEED" on two lines. Boost: −1.0, −0.5, 0, 0.5, 1.0, 1.5 with "×100kPa", a turbo symbol and "BOOST". The labels sit in the lower right quadrant. | Seen PH1 |
| P5 | Scales start at about 7 to 7:30 o'clock and end at 3 o'clock, a sweep of roughly 225 to 240°, the end stop at 3 o'clock on all three. | Seen PH1, **approximate**; step 1 measures it |
| P6 | Needles: thin, tapered, bright orange-red, from a small black centre cap; no visible tail at this size. Ignition-on rest positions in PH1: volt about 12.5, turbo at 0, boost at about 0. | Seen PH1 |
| P7 | Bezels and cowls: each face sits in a dark satin (black or smoked) bezel ring, not chrome, inside a separate black cylindrical cowl whose top edge juts forward as a short visor; the three cowls stand side by side on a black base at the foot of the windscreen, above the centre vents. | Seen PH1, PH5, PH6 |
| P8 | The dash top round them is matte black with a fine grain (soft-touch or leather-grain), not crackle paint. | Seen PH1, PH6 |
| P9 | Night lighting of the pods: **unconfirmed** (no source read shows them lit). Step 1 must find an owner's night photo or video: lit print colour, needle glow, evenness. | none |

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
| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| PH1 | The three pods front-on: faces, scales, needles, cowls, bezels, dash grain (used in 1.2, 1.4) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2607/interior/z_2607_interior_03.webp | https://www3.nissan.co.jp/vehicles/new/z/interior.html |
| PH2 | Sport mode: centred tach, redline at noon, shift-light row, boost and oil gauges (1.1, 3, 7) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2607/interior/z_2607_interior_02.webp.ximg.l_12_m.smart.webp | same |
| PH3 | Normal mode: two dials with red inner rings (1.1) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2204/interior/z_2204_interior_cs1_02.jpg.ximg.l_12_m.smart.jpg | same |
| PH4 | Enhanced mode: half-arc dials at the edges (1.1) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2204/interior/z_2204_interior_cs1_03.jpg.ximg.l_12_m.smart.jpg | same |
| PH5 | NISMO cockpit: red-lit Sport tach, pods in place, wheel with red 12 o'clock marker (1.1, 1.2) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/specifications/nismo_design/z_2608_specifications_nismo_design_02.webp.ximg.l_full_m.smart.webp | https://www3.nissan.co.jp/vehicles/new/z/specifications/nismo_design.html |
| PH6 | Whole cockpit: pods at the windscreen base, grained dash top (1.2, 8) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/interior/z_2608_interior_pc_01_v1.webp.ximg.l_12_m.smart.webp | https://www3.nissan.co.jp/vehicles/new/z/interior.html |
| PH7 | Centre-screen sport gauges (oil and water temperatures), the screen version of the pod style (5) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/interior/z_2608_interior_columns_01_v2.webp.ximg.l_4_m.smart.webp | same |
| PH8 | NISMO 9AT sport display (red sector gauges) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/performance/nismo_design/z_2608_specifications_nismo_design_interior_02_v1.webp.ximg.l_4_m.smart.webp | NISMO design page |
| PH9 | NISMO 6MT display (not viewed; step 1 checks) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/performance/nismo_design/z_2608_specifications_nismo_design_interior_03_v1.webp.ximg.l_4_m.smart.webp | NISMO design page |
| PH10 | Centre cluster: pods, vents, screen stacked (1.2) | https://www-asia.nissan-cdn.net/content/dam/Nissan/jp/vehicles/z/2608/interior/z_2608_interior_05.webp.ximg.l_6_m.smart.webp | interior page |
| PH11 | Start-up animation and mode change (video, poster image) (3) | https://www3.nissan.co.jp/content/dam/Nissan/jp/vehicles/z/2607/interior/z_2607_interior_video_01.webp (video: https://videos.nissan-cdn.net/nissan/ja-JP/videos/z_2607_interior_01_1080p.mp4) | interior page |
| PH12 | Z Proto demonstration meter cinemagraph (shift lights and redline at noon in motion) | page figure | https://www.nissan-global.com/EN/STORIES/RELEASES/the-essence-of-z-ness-3/ |
| PH13 | Tachometer cinemagraph and triple-gauge history photos (S31, 280Z-T, 350Z) | page figures | https://www.nissan-global.com/EN/STORIES/RELEASES/all-new-z-hidden-designs/ |
| PH14 | S30 and later triple pods (gallery of nine) | page gallery | https://bestcarweb.jp/feature/column/412242 |

Drive `references` folder (with `SOURCES.md`): https://drive.google.com/drive/folders/1KnokO4BLZbA174Y8J419nTy8AuwuXEFI (no image bytes saved; the PC fetches the URLs listed in `SOURCES.md`).

## 3. How the real thing behaves, with motion notes
- **Start-up:** the past Z generations appear one after another (S10); the NISMO adds a red "flash" (S9). Timing, easing and length are **unconfirmed**: step 1 frames the PH11 video and an owner video of a NISMO start. The pods are stepper gauges: whether they sweep at ignition is **unconfirmed**.
- **Idle:** tach needle near 0 at about 4:30 to 5 o'clock in Sport mode (Computed in 4); boost pod near 0 or slightly negative (vacuum); turbo pod near 0; volt pod about 14 with the engine running (P3, P6).
- **Cruise:** boost below 0 at light throttle (the face prints vacuum to −1.0, P4); turbo pod low.
- **Pull to the limiter:** the needle climbs clockwise through the left side to the top; the shift lights fill green, yellow, then red, and red coincides with the needle at the redline at 12 o'clock (S3, S4). Fill direction (outside-in, left to right or centre-out) is **unconfirmed**; PH2 is too small.
- **Shift point:** red lights at the user's set rpm (5,200 to 8,500) or the Auto point (S5). Whether it flashes at the limiter is **unconfirmed**; our rule is fixed anyway (7).
- **Gear change:** the 9AT NISMO halves downshift time against the Performance grade (NUS24); the gear figure changes with no documented animation (**unconfirmed**).
- **Braking, lateral G, reverse, neutral:** nothing documented for the meter; "N" shows as in PH2 and PH3.
- **Shut-down:** **unconfirmed**.

## 4. The maths
No row in "Real geometry and maths". The dial angles and pod scales the tests can assert:
- **Sport tach angle** (Computed from Seen PH2): with 7,000 at 12 o'clock and 0 at about 4 o'clock (120° clockwise from 12), the scale runs 240° ÷ 7 = 34.3° per 1,000 rpm, so 8,000 lands 34.3° past 12 and a 700 rpm idle at 144° (just past 4 o'clock). For our dash: θ(rpm) = θ_red + (rpm − redline) × k, with θ_red = 0° (12 o'clock) and k = sweep ÷ max_rpm, the redline taken from `shift_rpm` or the red start the dash uses. Test: rpm = redline gives θ = 0.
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
4. **Pod order:** left volt, centre turbo, right boost (P2). The brief's boost, power, G order puts boost first; keep the real positions so pod 1 (left, replacing volt) is G, pod 2 (centre) is power, pod 3 (right) is boost. Step 1 confirms the US order.
5. **Boost face units:** Japan prints ×100 kPa (P4). Whether the US face prints psi is **unconfirmed**; offer both faces and follow `unit` if a psi face is confirmed.
6. **NISMO tach face:** red outline only, or a red-filled face as PH5 suggests? Step 1 needs a sharp NISMO meter photo.
7. **Shift strip:** the real strip is a full-width row across the screen top in three colours (S3, S6); the brief's 740 × 28 bar of 10 cells keeps the idea. Fill direction to confirm.
8. **Centre emblem:** NISMO logo (S9) on our default; the standard Z's chrome Z and blue flare as an option.
9. **Display mode fixed to Sport;** Normal and Enhanced are not built (as the brief says).
10. **Pod night lighting** to confirm (P9) before the board draws the night state.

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
