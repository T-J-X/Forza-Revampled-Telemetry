# HakosukaS20: research note

Build #48, catalog row 64, category Retro, Target `inspired`, family Classic Analog, view cockpit, new. The real thing is the instrument binnacle of the Nissan Skyline 2000GT-R, the "Hakosuka": the PGC10 four-door sedan (February 1969 to October 1970) and the KPGC10 two-door hardtop (October 1970 to September 1972); the game car is the 1971 hardtop, so the KPGC10 binnacle leads and the PGC10 is the second reference. Pre-researched 2026-11-28 by the thread "Research the upcoming dashes ahead" before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read that day at the linked source; **Seen** is a kind of Cited, read off a photograph at the linked URL (colours and small print from low-resolution press photos are approximate); **Computed** shows its inputs and numbers (`python3 -I`); **Our reading** is a conclusion drawn for this dash. "Unconfirmed" names what step 1 must still check. Source keys (NIS-HT, SCN-K and so on) are listed in section 10.

**How it differs from its Retro siblings.** `SkylineR34Mfd` (note on `origin/claude/project-thread-tenxez`) is a 1999 car: white italic numerals, orange-red needles on a silver panel, and a navy MFD with green bars. `GtrNismoMfd` is the R35: a carbon tach in a toothed ring lit blue, amber needles, blue LCDs and an MFM screen. `PorscheAnalog` is five overlapping tubes of a 2024 Porsche, upright German type, orange lume. `SynthwaveOutrun` is a 1980s poster concept. This dash is the only one from 1970: a row of six black hooded cowls with thin chrome rims, matt black printed faces, plain upright white numerals, lamp-lit (not backlit) at night through a green filter, set in a black padded dash with a walnut console. No screen, no LCD, no italic type, no lume.

## 1. The real display: parts kept, measured, and departures

### 1.1 Feature inventory of the real binnacle
| # | Fact | Label |
|---|---|---|
| R1 | KPGC10: "a six instead of four gauge cluster" behind the three-spoke wheel; "large read outs for road and engine speed" in the centre, with "smaller water temperature, oil pressure, fuel and ammeter gauges" stacked "one above the other on either side". The ammeter and fuel moved off the console, which gained a storage compartment. | Cited SCN-K |
| R2 | PGC10 (1969): the two large dials with small water temperature and oil pressure gauges between them; ammeter and fuel on the centre console "above a plated metal 2000 GT script"; a clock, the radio and ventilation controls in the centre of the dash. | Cited SCN-P |
| R3 | PGC10 press photo: one wood fascia carries the whole binnacle; tachometer left of the pair and speedometer right; a small round "TEMP" dial sits high between them with a second small dial below it; round "AMP" and "FUEL" dials are set into the walnut console panel; a square analogue clock left of the radio. All faces black with white print and bright chrome rings. | Seen PH2 |
| R4 | KPGC10 interior: the gauges sit in a row of separate deep cylindrical cowls (hoods), each with a thin bright chrome rim at its mouth, angled toward the driver and set into a black padded dash; the small cowls are stacked two high on the centre side of the big pair. | Seen PH1, PH4 |
| R5 | The meter panel is a deep "mortar-shaped cone" or visor with the lens at its back, to stop daylight reflecting off the glass; the four small dials are slanted toward the driver. | Cited CF (owner-oriented blog; agrees with PH4) |
| R6 | The GT-R tachometer reads to 10,000 rpm (the 2000GT's reads to 8,000). | Cited SCN-P, CF |
| R7 | Tachometer numerals appear as two-digit hundreds (20, 30 ... 90, so the scale is in ×100 rpm, not ×1000); the speedometer's numerals are visible to at least 200 km/h. Read off a 900 px photo. | Seen PH2, low resolution, **unconfirmed** |
| R8 | Where the red zone starts on the dial: **unconfirmed** (no source read prints it). The engine's redline is 7,500 rpm (two independent secondary sources); peak power is at 7,000 rpm. The task note's "8,000 rpm area" is the 2000GT tach's full scale, not the S20's redline. | Cited CD22, SOS; NIS-HT |
| R9 | Speedometer full scale and the odometer drum in its face: **unconfirmed** (no source read gives the range). The brief's "240 km/h" stays unconfirmed; PH2 shows at least 200. | Seen PH2 |
| R10 | Needles in PH2 read as pale or white batons over small black hubs; their colour, tail and counterweight are **unconfirmed** at this resolution. | Seen PH2, unconfirmed |
| R11 | Night lighting: "the pale, greenish lighting peculiar to analogue meters" glows behind the wheel. | Cited CF |
| R12 | Period Nissan practice (S30 Fairlady Z, 1969 on, same maker and years): bayonet incandescent bulbs light each gauge through clear plastic domes tinted "Standard Green" fitted inside the gauge; the speedometer and tachometer have two domes each; owners call the result "very dim green". This is a sibling car, used as the best period analogy for the Hakosuka's method. | Cited CZC (analogy, Our reading for the GT-R) |
| R13 | Cabin: "spartan interior without amenities", full bucket seats without recliners, a 100 L fuel tank. | Cited NIS-HT |
| R14 | Heater, radio and **clock were options** on the GT-R, as were door pockets and the passenger belt; the ignition key was rearranged for competition. On the sedan the wood steering rim became moulded synthetic rubber from October 1969. | Cited WJA |
| R15 | Black vinyl upholstery; "wooden dash and centre console inserts matched the gear knob" (both generations); a black leatherette wheel rim (PGC10) and a three-spoke wheel with fluted alloy spokes (KPGC10). PH1 shows walnut on the KPGC10 console and a wood gear knob; the KPGC10 dash itself is black. | Cited SCN-K, SCN-P; Seen PH1 |
| R16 | Conflict: one owner-oriented blog says the GT-R was "black throughout" and the wood belonged to the GT and GT-X. PH1 and PH2 (Nissan press photos of GT-Rs, red wheel badge) show wood on the console, and on the PGC10 also across the binnacle. **Our reading:** black dash, walnut console (KPGC10); walnut binnacle fascia only on the PGC10. | Cited CF; Seen PH1, PH2 |
| R17 | The dash top is padded PVC with a leather-grain ("shibo") skin over urethane foam on a steel frame; it cracks with age. Not crackle paint. | Cited CF |
| R18 | Production: PGC10 832, KPGC10 1,197 (Japanese Wikipedia; Supercar Nostalgia gives 1,197 KPGC10, all right-hand drive). Both sources also print a total of 1,945, which does not equal 832 + 1,197 = 2,029; RM Sotheby's believes "only 1,115" coupes. The catalog's 1,197 is the best-sourced figure; keep it, but the total quoted elsewhere is inconsistent. | Cited WJA, SCN-K, RM; Computed |
| R19 | Dates: KPGC10 shown at Tokyo in October 1970 (added 5 October 1970), built until September 1972; first race March 1971. The catalog's dates hold. | Cited WJA, SCN-K, RM |
| R20 | S20: 1,989 cc, DOHC 24 valves, three Mikuni-Solex 40 PHH, 9.5:1, 118 kW (160 PS) at 7,000 rpm, 176 Nm (18.0 kgf·m) at 5,600 rpm; from October 1970 an unleaded-regular version gave 155 PS. | Cited NIS-HT, SCN-K, WJA |

**Better real target.** None: the KPGC10 binnacle is right and is the car in the game. Step 1 must still find one sharp, front-on photograph of an original KPGC10 dial (a museum car at Zama or the Toyota Automobile Museum, or a high-resolution auction gallery) for R7 to R10.

### 1.2 The realistic period hardware look (what the board must reproduce)
- **Cowls.** Deep black cylindrical hoods, matt, longer than they are wide on the small dials (Seen PH4), each ending in a thin polished chrome rim. The lens sits at the back of the cowl, so the face is in shadow by day and the rim catches the cabin light. **Our reading:** the rim is a rolled chrome-plated steel or plated plastic bezel, about 3 to 5% of the dial radius.
- **Faces.** Matt black print, white upright numerals in a plain grotesque, white bar ticks, fine minor ticks. **Our reading:** closest open match is the family's `dial` font (Barlow Semi Condensed 500), which is close to the period Japanese gauge sans; DIN 1451 is the alternative to try on the board. Period practice (Smiths, the British maker, 1961): "White figures on black dials are otherwise favoured", and figures were printed to respond to ultraviolet panel lighting (Cited MS61).
- **Needles.** Pale baton needles on small black hubs (Seen PH2, unconfirmed). Front-lit, they glow only where the lamp light falls.
- **Lens.** Flat glass at the back of each cowl, so its reflection is a soft dark disc of the cowl interior plus one small highlight from the cabin; no dome (Our reading from R5).
- **Night.** Lamp-lit from the dial rim through green filters (R11, R12): uneven, brightest near the two lamp positions of each big dial and falling toward the far side, with the green tinting the white print. A period dimmer was a rheostat on the light switch (unconfirmed for this car).
- **Surround.** Black padded leather-grain PVC dash; walnut veneer on the console; on the PGC10 option, walnut across the binnacle.

### 1.3 What the user can change, and the period default
TJX (10:55): "you can change for example needle color etc". Each change stays physically believable. Keys follow the `PorscheAnalog` pattern of `config.extra` strings.
| Part | Period default | User choices (each still a real object) | Maps to |
|---|---|---|---|
| Needle colour | White painted baton (to confirm, R10) | Orange paint, red paint, yellow, lime fluorescent paint | palette `primary` (needle) with a `config.extra` key `HakosukaNeedle` = `period` / `palette` |
| Face colour and print | Matt black, white print | White face with black print (a period race-gauge style), dark grey | palette `primary_text` for print; `HakosukaFace` = `black` / `white` / `grey` |
| Lamp colour | Green-filtered incandescent (R11, R12) | Bare bulb warm white (dome removed, as owners do, R12), amber filter, blue filter | palette `secondary` as the lamp tint; `HakosukaLamp` = `green` / `bulb` / `amber` / `blue` / `palette` |
| Lamp brightness | Dim, rheostat | 4 steps, never below the contrast gate | `AppConfig` brightness, `HakosukaLampLevel` |
| Numerals | Plain upright grotesque | The user's font swap (`FontChoice.text`), DIN-style | font role `dial` |
| Bezel finish | Polished chrome rim | Black rim, brushed aluminium rim | `HakosukaBezel` = `chrome` / `black` / `alu` |
| Surround | Black PVC with walnut console | All black (the "black throughout" reading of R16), PGC10 walnut fascia | `HakosukaSurround` = `kpgc10` / `black` / `pgc10` |
| Tell-tale colour | Red (period, Cited MGA) | Any palette colour except the needle's | palette `accent` |

## 2. Reference photos
| # | What it shows | Direct image URL | Source page | Saved (D:, 2026-12-01) |
|---|---|---|---|---|
| PH1 | KPGC10 interior, Nissan press photo: row of round cowls, walnut console, wood knob, alloy-spoke wheel | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/627565a0-3e22-4268-8396-aa163f05ce37/art-mg-nissankpgc10+06.jpg | https://supercarnostalgia.com/blog/nissan-kpgc-10-skyline-2000-gt-r | `D:\FH6\dashes\hakosuka_s20\references\ref_01_kpgc10_interior_press.jpg` (900x675) |
| PH2 | PGC10 dash front-on, Nissan press photo: tach and speedometer, TEMP dial, AMP and FUEL on the console, clock, walnut fascia | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/cfcd2747-45c4-4cfd-be99-206d175299b5/art-mg-nissanpgc10skylinegtr09.jpg | https://supercarnostalgia.com/blog/nissan-pgc-10-skyline-2000-gt-r | `...\ref_02_pgc10_dash_front_press.jpg` (900x1100) |
| PH3 | PGC10 interior from the passenger door: wood fascia strip, console gauges | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/e4980fd4-5d90-46f8-b36e-3a4fda59849a/art-mg-nissanpgc10skylinegtr08.jpg | same page | `...\ref_03_pgc10_interior_door_press.jpg` (900x1100) |
| PH4 | KPGC10 at the Toyota Automobile Museum, interior from the left door: the deep cowls in profile (small stacked pair inboard, tach, speedometer), black dash | https://upload.wikimedia.org/wikipedia/commons/4/46/Nissan_KPGC10_Skyline_2000GT-R_%2824063010223%29.jpg | https://commons.wikimedia.org/wiki/Category:Nissan_Skyline_2000GT-R_(KPGC10)_in_the_Toyota_Automobile_Museum | `...\ref_04_kpgc10_museum_cowls.jpg` (1920x1280 Commons thumbnail; the original gave HTTP 429) |
| PH5 | KPGC10 museum car, seats and door card; viewed 2026-12-01: no gauges in frame | https://commons.wikimedia.org/wiki/File:Nissan_KPGC10_Skyline_2000GT-R_(24063010240).jpg | same category | `...\ref_05_kpgc10_museum_cabin.jpg` (1920x1280) |
| PH6 | KPGC10 exterior lead photo (car identity for the board) | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/21812931-a732-4e32-a8ff-8fe2e8fd34d2/art-mg-nissankpgc10+04.jpg | SCN-K | `...\ref_06_kpgc10_exterior_press.jpg` (900x600) |
| PH7 | Nissan Heritage Collection KPGC10, high-resolution exterior | https://www.nissan-global.com/EN/HERITAGE_COLLECTION/img/modelDetail/401/high.jpg | https://www.nissan-global.com/EN/HERITAGE_COLLECTION/skyline_hardtop_2000gt-r.html | `...\ref_07_kpgc10_heritage_exterior_high.jpg` (2400x1800) |
| PH8 | Smiths Chronometric telltale tachometer in an MGA Twin Cam: red tell-tale needle beside the white main needle | https://www.mgaguru.com/mgtech/dash/pics/tt_tach_1.jpg, `.../tt_tach_2.jpg` | https://www.mgaguru.com/mgtech/dash/dt130.htm | `...\ref_08a_...jpg` (560x360), `...\ref_08b_smiths_telltale_tach_mga.jpg` (620x680) |
| PH9 | Period racing rev counter (Bluebird record car), museum object; only a 360x240 thumbnail is served | https://coimages.sciencemuseumgroup.org.uk/746/591/large_thumbnail_smg00651229.jpg | https://collection.sciencemuseumgroup.org.uk/objects/co25303/bluebird-rev-counter-tachometer-component-object | `...\ref_09_bluebird_rev_counter_smg.jpg` (360x240) |
| PH10 | S30 Z gauge internals: the green filter domes and bayonet bulbs (period Nissan night lighting) | photos in the first post (Flickr) | https://www.classiczcars.com/forums/topic/38995-diy-brighter-gauge-lights/ | not saved: both Flickr hosts refused the fetch; the thread's text stays cited (CZC) |
| PH11 | Mechanical counter wheels with the carry tooth (drum counter reference) | https://upload.wikimedia.org/wikipedia/commons/thumb/5/57/CountersMechanical.agr.jpg/960px-CountersMechanical.agr.jpg | https://en.wikipedia.org/wiki/Mechanical_counter | `...\ref_11_mechanical_counter_wheels.jpg` (960x765) |
| PH12 | 1974 Suzuki GT750 binnacle with the first motorcycle gear indicator, the nearest period gear readout | https://www.oldjapanesebikes.com/GT750_field_guide/img/page-A58/1974_GT750_gauges.jpg | https://www.oldjapanesebikes.com/GT750_field_guide/page-A58 | `...\ref_12_gt750_gear_indicator_1974_ojb.jpg` (500x375) |
| PH13 | **New.** KPGC10-001445 (RM Monterey 2014): speedometer close-up, 0-240 km/h, trip and odometer drums, orange needle, plus the edges of the tach and the right-hand small pair | https://cdn.rmsothebys.com/2/5/1/5/f/9/2515f976b1f401196a57e65cd47a2fddbc344175.webp | RM (section 10) | `...\ref_13_kpgc10_001445_speedo_closeup_rm.webp` (1920x1440) |
| PH14 | **New.** KPGC10-001445 interior: the six-cowl binnacle in order, black dash, walnut radio surround and console (also `ref_15` wider, `ref_16` speedo, `ref_17` cabin) | https://cdn.rmsothebys.com/2/5/9/a/a/2/259aa271dc615e954161b73561b3d81cb227b43d.webp | RM | `...\ref_14_kpgc10_001445_interior_rm.webp` (1920x1440), `ref_15` to `ref_17` |
| PH15 | **New.** Pivot "旧車GAUGE" reproductions of the Hakosuka 10,000 rpm tachometer face, which the maker says recreates the factory design: late KG-HB1 (white needle), late KG-HB1Y (orange needle), early KG-HA1, an angled view, and a fitting image in a late C10 (2000GT) binnacle | https://car.watch.impress.co.jp/img/car/docs/1485/447/009_o.jpg (also 008, 006, 013, 011) | https://car.watch.impress.co.jp/docs/news/1485447.html (PIV) | `...\ref_18` to `ref_22_pivot_*.jpg` (1920x1920 and 1920x1200) |

Every saved file, with its URL, credit and pixel size, is listed in `D:\FH6\dashes\hakosuka_s20\references\SOURCES.md` (22 photos; `...` above is that folder). The Drive `references` folder (https://drive.google.com/drive/folders/1M2sTeOg-jVnK9joLyU7YXtaupuBkSXqd) held only `SOURCES.md` and an empty `FETCHED.md`; both are copied beside the photos. PH1 to PH3, PH13 to PH15 are copyright (Nissan, RM Sotheby's, Pivot), for reference only.

## 3. How the real thing behaves, with motion notes
| State | Real behaviour | Label |
|---|---|---|
| Start-up | No needle sweep in 1970. Ignition on: the charge and oil lamps (if fitted) light; the ammeter swings to discharge on cranking; the oil pressure needle rises within a second of firing; fuel and temperature needles creep up over many seconds (thermal gauges). The instrument lamps come on only with the light switch. | Our reading (period practice; unconfirmed for this car) |
| Idle | Tach needle steady near 1,000 rpm with a small tremble from three carburettors; speedometer at rest on its stop pin. | Our reading |
| Cruise | Magnetic (eddy-current) speedometer needle with a slight cable-driven flutter; odometer units drum turning continuously (at 100 km/h a 0.1 km wheel advances one figure every 3.6 s). | Computed (100 km/h ÷ 3.6 = 27.8 m/s, 100 m per figure); mechanism Cited MS61, WKM |
| Pull to the limit | Tach needle sweeps clockwise; with a telltale fitted, the main needle pushes the red needle up past the set point and leaves it at the peak. | Cited MGA |
| Limiter | The S20 has no electronic limiter in 1970; the driver shifts by the dial and the sound. Racing practice turned the tach in the dash so the intended red line stood at 12 o'clock "where it is easy to see out of corner of your eye". | Cited MGA; Our reading |
| Gear change | Needle drops with the revs; no gear readout existed. Gear indicators arrived on Japanese motorcycles in 1974 as a red LED "8" (PH12). | Cited OJB |
| Braking | Speedometer falls; ammeter and oil steady. | Our reading |
| Drift / lateral G | Fuel needle slosh in a 100 L tank (real thermal gauges damp it heavily). | Cited NIS-HT (tank); Our reading |
| Reverse / neutral | Nothing shows the gear. | Our reading |
| Shut-down | Tach falls to zero; oil pressure drops; temperature and fuel sink over seconds; telltale stays until reset by hand. | Cited MGA (telltale); Our reading |

## 4. The maths
No row in "Real geometry and maths". The modelled parts are the springs and the drums; values for the tests:
- **Drum roll on `snap`** (T 0.102 s, ζ 1, critically damped, x = (1 + ωt)e^(−ωt), ω = 2π ÷ T = 61.6 rad/s): within 2% at 94.7 ms and within 0.5% at 120.6 ms. **Computed.** The brief's "roll at most 120 ms" holds at 0.5%; a test can assert the drum is within 2% of its detent at 95 ms.
- **Tell-tale fall on `light`** (T 0.15 s, ζ 1): within 2% at 139.3 ms. **Computed.**
- **Drum geometry.** A real odometer figure fills about 0.7 to 0.75 of the drum pitch (Our reading, from typical 18 mm wheels with 4 mm figures). With cap ÷ pitch 0.75 and 10 faces: gear drum cap 170 gives pitch 226.7 px and radius 360.8 px; speed drums cap 96 give pitch 128.0 px and radius 203.7 px. A 12-face gear drum (R, N, 1 to 10) shrinks the face angle to 30°. **Computed.**
- **Torque fallback check with the S20's own numbers:** 118 kW at 7,000 rpm gives 161.0 Nm by T = P × 60 ÷ (2π n); 176 Nm at 5,600 rpm gives 103.2 kW; 176 Nm = 17.95 kgf·m. **Computed.**
- **Dial sweep (if the board keeps a period 240° to 270° scale):** at 240° a 10,000 rpm face has 24° per 1,000 rpm and 7,500 rpm sits 60° right of 12 o'clock; at 270°, 27° and 67.5°. The scale always follows `EngineMaxRpm` (house rule). **Computed.**

## 5. Telemetry mapping
| Visual part | Input | Status | Transform |
|---|---|---|---|
| Tachometer needle | `rpm`, `max_rpm`, `idle_rpm` | verified | angle linear in rpm ÷ max over the board's sweep; `needle` spring with feed-forward |
| Tell-tale needle | `rpm` peak | derived from verified | peak hold; release rule in section 7 |
| Lamp row (10 jewels) | `rpm_fraction`, `shift_fraction` | verified | outside-in fill; strobe at the limiter |
| Gear drum | `gear` | verified | one detent per gear, `snap` spring, R and N faces |
| Speed drums and speedometer needle | `speed`, unit | verified | km/h or mph; hysteresis on the units drum (section 6) |
| Odometer and trip drums in the speedometer | `race_progress` (`distance_traveled`) | decoded, offset confirmed at check C | metres to km or miles; fallback: integrate speed × dt |
| FUEL small dial | `fuel` | decoded, offset confirmed at check C | E to F; real data, the period part kept |
| AMP small dial (centre-zero) | `g_long` | verified | −1 to +1 g on the ammeter's "− 0 +" face |
| OIL small dial | `torque` | decoded, offset confirmed at check C | 0 to the car's peak in kgf·m, the S20's period unit; fallback T = P × 60 ÷ (2π n) |
| TEMP small dial | `tyre_temp` (hottest rear or average of four) | decoded, offset confirmed at check C | unit unstated (Forza titles sent °F); C to H band; label TYRE |
| Cowl parallax and rim highlight | `g_lat`, `g_long` | verified | `parallax` spring, rim catchlight slides with G |
| Clock (optional zone) | `race_progress` (`current_lap`, `current_race_time`) | decoded, offset confirmed at check C | analogue hands as a stopwatch |

**The brief's sentence "Fuel, water temperature, oil pressure and the ammeter have no verified telemetry" is out of date** (main 60c99c9 decodes all 88 fields): fuel is now decoded and keeps its real dial; the other three are truly absent.

**What the game cannot send**
- **Water temperature.** Recommended: **TYRE** temperature on the TEMP dial, same C to H face, needle warming over a stint (decoded). Second: an engine heat MODEL (integrated rpm × throttle with a slow cool-down), labelled MODEL on the face.
- **Oil pressure.** Recommended: **torque in kgf·m** on the OIL dial, the unit Nissan printed for the S20 (decoded, fallback derived). Second: throttle position as a "carburettor" gauge, 0 to 100%.
- **Ammeter.** Recommended: **longitudinal G on the centre-zero ammeter face**, charge = accelerate, discharge = brake; the face is already a centre-zero meter, so nothing is faked. Second: lateral G on the same face.
- **Clock (an option on the real car).** Recommended: a period **stopwatch clock** running lap time from `current_lap` with a sweep seconds hand. Second: a rally-style "time since start" from the timestamp.
- **Boost.** The S20 is atmospheric; the brief's boost dial reads zero on this car. Show it only when `boost` is non-zero over the session (a swapped car), else use lateral G.
- **Warning lamps (charge, oil, brake).** Not in the telemetry. Replacement: the brake lamp lights from `brake` > 0.9 and the handbrake lamp from `handbrake` (decoded), both real.

## 6. Edge cases
- **Max rpm 0 or tiny:** hold the last good scale; below 1,000 rpm max, draw the dial at idle and hide the tell-tale.
- **Idle near max (EV-like):** lamp row stays dark until a real rise; tell-tale only above idle + 25% of span.
- **Very high revving (12,000+) and diesels (4,500):** relabel the face from `max_rpm`; keep the ×100 or ×1000 multiplier legend honest; red zone from the car's shift rpm.
- **EVs:** single gear, drum shows 1; tell-tale off; tach becomes a power meter only if the board chooses (label it).
- **Reverse, neutral, gear above 10:** a 12-face drum (R, N, 1 to 10); above 10 a second figure drum rolls in (rare).
- **mph and km/h, hp and kW:** speed drums and odometer follow the unit; the speedometer face swaps its print.
- **Limiter bounce of about 50 rpm a frame:** needle unaffected (spring); lamp strobe uses hysteresis of 100 rpm; the speed units drum holds ±0.6 km/h before rolling.
- **Spikes and crashes:** clamp G at ±3 g on the AMP and parallax; ignore one-frame speed jumps above 30 km/h.
- **Airborne:** drums freeze on the last value; rim catchlight eases back to centre.
- **Stale or paused stream:** the app hides the dash; on resume drums snap without a roll storm (one roll at most).
- **Palette extremes and random palettes:** needle and tell-tale never share a hue (≥ 25° apart); white print stays white on any face.
- **Font swap:** drum figures and face numerals take the swapped font; the drum pitch is recomputed from its cap height.
- **Reduced-flash mode:** limiter becomes the 2 Hz breath; no other change.
- **Colour-only cues and colour vision:** the tell-tale is thinner and longer than the main needle, not only red; the red zone is also a heavier tick band.
- **Night lamp at its dimmest:** numerals must still pass the contrast gate; the gear drum window is the brightest part of the dash.

## 7. Signature moments
**Tell-tale (the brief's signature).** A real telltale (Smiths Chronometric, PH8) is a red second needle that the main needle pushes and leaves at the highest reading; it was usually set near the intended red line, so it recorded only over-revs, and it was reset by hand (the exact knob is unconfirmed: step 1 must find a manual or a photo of the reset, likely a knob through the glass or bezel) (Cited MGA; MS61 lists "maximum-reading needles" among Smiths' competition parts).
1. **Brief's version, recommended with a period return:** the tell-tale rides each pull, holds the peak at the shift, and returns when the next pull passes 3,000 rpm. Instead of a free spring fall, it returns in three or four small steps over about 400 ms, as a thumb turning a reset knob would move it, and a tiny knob cap in the glass turns with it.
2. **Strict period:** the tell-tale is parked at the car's shift rpm and moves only on an over-rev; it holds until the car is stopped for 2 s, then the knob returns it. Most faithful, but it rarely moves.
3. **Two tell-tales:** red for the session peak and a pale one for the last pull. Clear, but not period.

**Limiter and shift.** Only the 10 jewelled lamps strobe (10 Hz, 50% duty; 2 Hz breath in gentle mode). Ideas: (a) lamps as faceted glass pilot jewels lit by bulbs that take about 40 ms to glow up and fade (an incandescent filament's thermal lag, Our reading), recommended; (b) the tachometer cowl's chrome rim catches a red reflection from the lamp row, never flashing itself.

**Gear change.** (a) Recommended: the gear drum rolls one detent on `snap` (within 2% at 95 ms), direction by up- or downshift, with a 1 px overshoot-free settle and the figure edges darkening as they curve away (cosine falloff of the drum). (b) The drum is a Veeder-Root style counter: the shift kicks it with a short mechanical judder (a 2 px vertical shake of the window, under 60 ms). (c) The speed drums' carry: the units drum rolls continuously like a real odometer and the tens drum rolls only during the units' 9 to 0 window (period carry, PH11, Cited WKM), rather than every drum snapping.

**Number drums, said plainly.** Drum counters for gear and speed are an invention: no 1970 car showed its gear, and the first gear readouts (1974 motorcycles) were LEDs (Cited OJB). Drums do fit the period as a mechanism: odometers, trip meters, fuel pumps and counters of the time were figure drums (Cited WKM, MS61). Base their look and roll on the speedometer's own odometer drums: white figures on black wheels in a slot, roll direction upward with increasing value. Recommend keeping them, with the odometer itself driven by `distance_traveled` so the period part carries real data.

## 8. What it needs from the 4K library
Kit on the PR #18 branch (`origin/claude/project-thread-ib67x9`, `PREBUILD.md` and `kits.rs` "hakosuka_s20", manifest present):
- `tube_ring_420` (Blender sprite, 436 px, three light keys): the two big dials, thin chrome ring on a deep matte tube. Fits R4; the 8 px ring width is "proposed" and step 1 should measure it (about 3 to 5% of the radius suggests 6 to 10 px at Ø420).
- `small_dial_ring_150` (166 px): the small dials. The kit text still says "three ... turned 12°"; the catalog now has four stacked; the sprite is reusable as is, but the comment in `kits.rs` is stale.
- `jewel_lamp_28_off` and `_on` (36 px): the 10 lamps.
- `worn_steering_wood` (ComfyUI 4096²): worn wood of a wheel rim, for reflections. The car's wood that shows is the console veneer, not a wheel.
- `crackle_black_paint` (computed, shared seed with ZNismoSport): wrong for this car, whose dash is padded leather-grain PVC (R17). Keep it for ZNismoSport only.
- Shared and reusable: the family's Barlow Semi Condensed MSDF atlases; the kit's computed clear glass for flat lenses.

LIBRARY GAP: walnut console veneer, ComfyUI seamless 4096², straight-grain lacquered walnut with a satin sheen, for the console and the PGC10 fascia option (comfyui-hero-textures).
LIBRARY GAP: black leather-grain PVC dash skin, 4096² seamless with height and normal, fine pebbled grain, the surface the cowls stand in (computed surface or comfyui-hero-textures).
LIBRARY GAP: period baton needle with black hub cap, Blender sprite about 200 × 12 px plus a Ø40 hub at three light keys, white paint, front-lit and unlit passes, tinted at run time (blender-hero-assets).
LIBRARY GAP: tell-tale needle and reset knob cap, Blender sprite, thin red needle about 210 × 5 px on its own small hub and a knurled Ø18 knob seen through glass (blender-hero-assets).
LIBRARY GAP: figure drum set, Blender glTF plus flipbook, a 10-face and a 12-face drum with white figures on black wheels, slot window and the darkening at the curve, for the gear, speed and odometer drums (blender-hero-assets).
LIBRARY GAP: rim-lamp light falloff masks, computed 1024² radial maps for a face lit from two lamp positions at the rim through a green filter, with bleed at the cowl wall, one per dial size (asset-forge computed).
LIBRARY GAP: matt printed dial-face swatch, 2048² disc, black ink on board with faint paper fibre and a slight sheen, under the procedural print (blender-hero-assets swatch).

## 9. Departures and open questions for the board
1. Drums for gear and speed are an invention (section 7); listed in the handover as the twist.
2. The brief's "three small dials at the right, turned 12°" (spec.md) was replaced in the catalog by four stacked dials; follow the catalog and the real KPGC10 (R1, R4).
3. The small dials keep their real faces (TEMP, OIL, FUEL, AMP) with honest relabels: FUEL real; TYRE, kgf·m torque and centre-zero G replace the absent three (section 5). Boost is dropped on this atmospheric car.
4. Surround: the brief's "bare black panel" becomes black padded PVC with a walnut console; the crackle paint is dropped (R15 to R17).
5. Night lighting green by default (R11, R12); the board shows day and night states.
6. Red zone start, speedometer range, needle colour and the multiplier legend are open until a sharp KPGC10 dial photo is found (R7 to R10).
7. Which side the tach sits: PH2 shows it left of the pair on the PGC10; confirm the KPGC10 order. The catalog layout puts the tach right (+290); keep the real order if confirmed.
8. Production count: keep 1,197 for the KPGC10 in the catalog; the 1,945 total quoted by several sources does not add up (R18).
9. The task note's "8,000 rpm area" should read "7,500 rpm redline, 10,000 rpm scale" (R6, R8).
10. Tell-tale reset mechanism to confirm from a manual or photo (section 7).

## 10. Sources
**Nissan and reference works**
- NIS-HT: Nissan Heritage Collection, Skyline Hardtop 2000GT-R (KPGC10), https://www.nissan-global.com/EN/HERITAGE_COLLECTION/skyline_hardtop_2000gt-r.html
- NIS-P: Nissan Heritage Collection, Skyline 2000GT-R (PGC10), https://www.nissan-global.com/EN/HERITAGE_COLLECTION/skyline_2000gt_r.html
- WJA: Japanese Wikipedia, 日産・スカイラインGT-R, https://ja.wikipedia.org/wiki/日産・スカイラインGT-R
- WKM: Wikipedia, Mechanical counter, https://en.wikipedia.org/wiki/Mechanical_counter

**Histories, auction lots and reviews**
- SCN-K: Supercar Nostalgia, KPGC-10 guide, https://supercarnostalgia.com/blog/nissan-kpgc-10-skyline-2000-gt-r
- SCN-P: Supercar Nostalgia, PGC-10 guide, https://supercarnostalgia.com/blog/nissan-pgc-10-skyline-2000-gt-r
- RM: RM Sotheby's Monterey 2014, KPGC10-001445, https://rmsothebys.com/auctions/mo14/lots/r205-1972-nissan-skyline-ht-2000gtr-hakosuka
- Gooding Pebble Beach 2022, KPGC10-000641, https://www.goodingco.com/lot/1971-nissan-skyline-h-t-2000gt-r-hakosuka
- CD22: Car and Driver via Yahoo Autos, BaT pick of the day, 1969 GT-R, https://autos.yahoo.com/1969-nissan-skyline-gt-r-223000962.html
- SOS: State of Speed, "Hakosuka Nissan Skyline GT-R: A Look Inside the Box", https://stateofspeed.com/2019/12/10/hakosuka-nissan-skyline-gtr/
- carsales, "Godzilla's grand daddy", https://www.carsales.com.au/editorial/details/godzillas-grand-daddy-42149
- CF: ClassicFrontier, ハコスカの内装を徹底解説, https://classicfrontier.jp/hakosuka-interior/

**Period instruments**
- MGA: MGA Guru, "The Telltale Tachometer", https://www.mgaguru.com/mgtech/dash/dt130.htm
- MS61: Motor Sport, March 1961, "How Fast?" (Smiths speedometer factory), https://www.motorsportmagazine.com/archive/article/march-1961/15/how-fast/
- Science Museum Group, Bluebird rev counter, https://collection.sciencemuseumgroup.org.uk/objects/co25303/bluebird-rev-counter-tachometer-component-object
- CZC: Classic Z Car Club, "DIY: Brighter Gauge Lights", https://www.classiczcars.com/forums/topic/38995-diy-brighter-gauge-lights/
- OJB: Old Japanese Bikes, GT750 field guide, gear indicator, https://www.oldjapanesebikes.com/GT750_field_guide/page-A58
- PIV: Impress Car Watch, Pivot "旧車GAUGE" reproduction tachometers for the Hakosuka, Kenmeri and S30Z (models KG-HA1, HA8, HB1, HB1Y, HB8; "the dial reproduces the period design"; white or orange needle), https://car.watch.impress.co.jp/docs/news/1485447.html (read 2026-12-01)

**Photos**
- PH1 to PH15 as listed in section 2; Wikimedia Commons category, https://commons.wikimedia.org/wiki/Category:Nissan_Skyline_(C10)_GT-R
- Earlier lead: `/mnt/project-files/dash-research/webcheck/HakosukaS20.md`

## 11. Research-ahead (orch-retro, 2026-12-01)

Step 1 finished ahead of the dash thread. Labels as at the top of this note: **Cited** (source key), **Seen** (read off a photo, with the file on D:), **Computed** (working shown), **Our reading**. Photos are in `D:\FH6\dashes\hakosuka_s20\references\` (listed in section 2 and that folder's `SOURCES.md`). Colours were sampled as averages of small pixel boxes (System.Drawing, 3x3 to 17x17 px) in the files named; studio product photos give the print's own colours, cabin photos under flash or daylight are lifted and only bound the real values.

### 11.1 What was checked and corrected
| Item | Before | Now | Label |
|---|---|---|---|
| R1 | Six gauges, two big, four small stacked on either side | Confirmed: one row of six round cowls at one height, from the centre console outward **small pair (stacked two high) - tachometer - speedometer - small pair (stacked two high)** | Seen PH14 (`ref_14`, `ref_15`), PH4 (`ref_04`); agrees with SCN-K |
| R4 | "Small cowls stacked two high on the centre side of the big pair" | **Corrected:** a stacked pair on each side, inboard of the tach and outboard of the speedometer. The cowls are hoods in one black grained moulding; neighbouring cowls touch along a thin web, no lens overlaps another | Seen PH14, PH4, PH15 `ref_21`; "one moulding" is Our reading |
| Order of the big pair | Open (section 9 item 7); catalog layout puts the speedometer left (−290) and the tachometer right (+290) | **Tachometer inboard (left), speedometer outboard (right)** on the KPGC10 (RHD), as on the PGC10 (PH2). The catalog layout is mirrored against the real car | Seen PH14 (`ref_14`: "0 10 20 30" on the left dial, "0 20 40 60" on the right), PH2 |
| R7 | ×100 scale, unconfirmed | Confirmed: numerals 0, 10, 20 ... 100 every 1,000 rpm, `X100` and `RPM` printed under the hub, long ticks every 1,000 rpm and short ticks every 500 | Seen PH15 `ref_18`, `ref_20` (late), `ref_19` (early); PH2 agrees at low resolution |
| Tach sweep | 240° to 270° proposed | **250°**: the 0 and 100 ticks sit 35° below the horizontal (0 tick at dx −400, dy +280 px from the hub in the 1920 px `ref_18`; atan(280/400) = 35.0°), so θ = −125° + 25° per 1,000 rpm from 12 o'clock; 7,000 rpm at +50°, 7,500 rpm at +62.5° | Computed from PH15 |
| R8 red zone | Unconfirmed | **Late face (from about 1970, the KPGC10's period): yellow band 7,000 to 7,500 rpm, red band 7,500 to 10,000 rpm. Early face: red 7,500 to 10,000, no yellow.** The band sits inside the tick ring, about 0.13 R wide. The bands follow `EngineMaxRpm` and the car's shift rpm (house rule) | Cited PIV and Seen PH15 (reproduction faces of the factory design); no sharp photo of an original KPGC10 tach face was found, so "the original is the same" is Our reading |
| R9 speedometer | 240 km/h unconfirmed | **Confirmed 0 to 240 km/h**: numerals every 20 outside the tick ring, long ticks every 20, short every 10, `Km/h` under the hub, a yellow band from 100 km/h and a red band to 240; a **trip meter window above the hub** (four drums plus a tenths drum with a coloured figure) and an **odometer window below the hub** (five white-on-black drums with thin dividers); a red `CHG` lamp at the bottom; sweep about 270° (0 tick 43.5° and 240 tick 47.8° below the horizontal in an oblique photo) | Seen PH13 (`ref_13`), PH15 `ref_21`; sweep Computed, approximate |
| Speedometer bands | none | The yellow-to-red change is at about 160 to 165 km/h on `ref_21` (a late 2000GT binnacle) and about 190 to 195 km/h on `ref_13` (the GT-R, its red faded). **Open** | Seen |
| R10 needles | "Pale baton, unconfirmed" | **Orange baton needle with a tail** (about 0.30 R behind the pivot) on a **black hub cap ringed in bright metal** (cap about 0.31 R across), two face screws either side of the hub at about 0.51 R. KPGC10-001445 has orange needles on the tach, the speedometer and the small gauges; Pivot sells the late 10,000 rpm face with a white needle (HB1) and an orange one (HB1Y). Default **orange**, white as the period option | Seen PH13, PH14, PH15; proportions measured on `ref_18` (Our reading at ±10%) |
| Typeface | "Plain grotesque, Barlow Semi Condensed 500 closest" | **Tall condensed grotesque, light to regular weight**: digit width about 0.5 of its height (a "5" 45 px wide by 90 px tall on `ref_18`), round-shouldered 2, 3 and 5, a **7 with a curved stem**, flat-topped 1; numeral cap about 0.18 R, set **outside** the tick ring. Barlow Semi Condensed is wider than the print; Barlow Condensed 400 is closer; no OFL face has the curved 7 (Our reading; check on the board) | Seen PH15, PH13 |
| Warning lamps on the faces | not listed | Late tach face: `BRAKE` (red) and `BEAM` (blue) lamp windows under `RPM`; early face: `BRAKE` only; speedometer: `CHG` (red) | Seen PH15, PH13 |
| Small gauges | "TEMP, OIL, FUEL, AMP" | Confirmed as small sector faces: a short arc of about 90° at the top with three numerals (OIL: 0, 3, 6 kg/cm²), the pivot low in the face, the label on a raised inner plate; right-hand pair on the GT-R reads a temperature scale with "50" (upper) and fuel (lower). Which of AMP and OIL sits on top of the inboard pair is **open** | Seen PH15 `ref_21` (2000GT), PH13 edge (GT-R) |
| Cowl rims | "Thin polished chrome, 3 to 5% of the radius" | A thin bright lip at the mouth of a black grained hood: bright in the Nissan press photo (PH1), dull grey on KPGC10-001445 (PH14). About 1 to 2% of the cowl diameter (5 to 8 px at Ø452; the prebuilt ring's 8 px fits) | Seen; width Our reading |
| R15, R16 wood | Black dash, walnut console | Confirmed on KPGC10-001445: black padded dash and binnacle; walnut veneer on the radio surround, the console panels and the knob | Seen PH14, PH15 `ref_15` |
| R5 deep cowls | Cited CF | Confirmed: the top of each face is in the hood's shadow | Seen PH4, PH14 |
| Production | 1,197 | Unchanged; Classic Driver estimates about 1,113 coupes (a third figure); keep the catalog's 1,197 | Cited (search result, classicdriver.com lot 371083) |

KPGC10-001445 was called "slightly over-restored" in sale coverage, so its faces may be restored parts (Our reading: they match the reproductions and the period press photos).

**Sampled colours** (the defaults the board starts from):
| Part | Hex | Where |
|---|---|---|
| Dial face (matt black print) | `#202020` (studio); `#232324` in the museum cabin | `ref_20` box at (700,1300); `ref_04` |
| Numerals and ticks | `#F6F6F6` new print; `#D4DBCB` aged, under flash | `ref_20` "50"; `ref_13` "80" |
| Tach yellow band | `#EEDB02` | `ref_20` |
| Tach red band | `#B82429` | `ref_20` |
| Speedometer yellow / red | `#B6B025` / `#A2131A` | `ref_21` |
| Needle, orange | `#DB8D04` new; `#C8A126` on the real car under flash | `ref_20`; `ref_13` |
| Needle, white option | `#A9A9A9` under the studio light (reads as satin white paint) | `ref_18` |
| Hub cap | `#1C1C1E` with a bright metal ring | `ref_20` |
| BRAKE / BEAM lamp lenses | `#AD0306` / `#025696` | `ref_20` |
| Dash and cowl PVC | `#161514` to `#31312F` lit (albedo near `#1A1A19`, Our reading) | `ref_15`, `ref_04` |
| Walnut | `#583923` (PGC10 fascia), `#7E5F28` to `#685036` (lit console) | `ref_02`, `ref_15`, `ref_21` |
| Night lamp tint | not sampled (no night photo found); green filter (R11, R12) | open |

### 11.2 Photos on D:
22 photos in `D:\FH6\dashes\hakosuka_s20\references\` (`ref_01` to `ref_22`, PH1 to PH15 in section 2), plus `SOURCES.md` (this pass), `SOURCES_drive_2026-11-28.md` and `FETCHED.md` copied from Drive. The key ones: `ref_13` (GT-R speedometer close-up), `ref_14` and `ref_15` (GT-R binnacle order), `ref_18` and `ref_20` (the late 10,000 rpm face, white and orange needle), `ref_21` (a late C10 binnacle with the small sector gauges). Not saved: PH10 (Flickr refused both hosts), Commons originals (HTTP 429; 1920 px thumbnails saved), Gooding gallery (no image URLs served).

### 11.3 Five-golden inspection (`docs/DESIGN_BAR.md` §1)
Viewed `tests/golden/images/{LiquidGlass,PorscheAnalog,BoschDdu,RetroCyber}_01_idle.png`, `LiquidGlass_hood_01_idle.png`, `RetroCyber_hood_01_idle.png` and `Gt7HoodPro_hood_01_idle.png`.
- **LiquidGlass.** Take: true black between objects and a dark-field catchlight on a thin rim (for the bright lip of each cowl). Avoid: any glass drop, dome or refraction; the Hakosuka's lenses are flat glass at the back of a hood (R5).
- **PorscheAnalog** (TJX 2026-12-01: "amater hour"). Avoid every point TJX named: no overlapping dials (the cowls touch along a web and never overlap), no plastic-looking bezels (a dark grained hood with a thin bright metal lip), no flat faces (printed board in a deep hood, the top in shadow, lamp light falling off across it), no gear lens over the tachometer (the gear lives in its own bay between the big pair), and speed shown once (see open question 1). Also avoid its 270° centred tach with lume needle: this dash has two equal big dials, a 250° tach and painted needles with no lume.
- **BoschDdu.** Take: strict alignment and hierarchy; the jewelled lamp caps as real lens hardware. Avoid: tiles, a screen or a dark glass panel.
- **Gt7HoodPro.** Take: the shift strip dark until it is needed; legibility from keylines, not boxes. Avoid: frameless modern type and floating parts.
- **RetroCyber.** Take: the period light source rendered as it really lit (there phosphor and grain; here a bulb behind a green filter, uneven across the face, R11, R12). Avoid: segment digits, scanlines and any emissive display; every figure here is printed or on a drum.

### 11.4 Kit and prebuild reuse gate (pre-Penpot part)
- `KPR1`: yes. `assets/clusters/hakosuka_s20/prebuild/manifest.json` (build 48, six items, `deferred` empty), `README.md`, `sheet.png` and `sprites/` read; the masters are in the Drive folder `hakosuka_s20/prebuild/`.
- `KPR2`: yes, mapped. Needle and drum springs: `fh6_kit::anim` (`Spring`, `Hysteresis` for the units drum, `Strobe`/`StrobeClock` for the lamp limiter); drums as meshes: `mesh.rs` + `mesh.wgsl` (glTF), with a flipbook fallback through `ImagePaint`; cowl lip catchlight: `fresnel_metal3`, `ring_light`, `RingLight`; flat lens: `optics.rs` glass at normal incidence (no dome); lamp falloff across the face: `paint.rs` `Gradient`/`ImagePaint` with the computed mask; face print and drum figures: `text.rs` MSDF; ticks: `shape.rs` `TickRing`; legibility under the gear drum: `pool.rs`; brand logo: `logo.rs` `CarLogo`.
- `KPR3`: yes, listed. `common/label.rs` (`logo_zone`, `micro_label`), `common/bezel.rs` (`Bezel`, `lit_rim`) for the lip if its forms fit, `common/shift.rs` (`PodShape`, `draw_pod`) as the lamp jewels' fallback, `housing.rs` (`default_for`, `shown`, `set`) for the binnacle moulding as an optional housing, `review.rs` (`STATES`, `sequence_frame`, `DriveContext`). `review::RACE_PAGE` is not on this head (grep), so no race page. `common/needle_dial.rs` `NeedleDial` is **not** a fit as it stands: its `DialMode::Symmetric` is a fixed 270° face with a lume core, a red wash and a sapphire crescent (the PorscheAnalog look). The dash needs a 250° tach, a 270° speedometer, painted needles with tails, a tell-tale and print outside the ticks; the thread should add a sweep option to `DialScale` (shared, ask the coordinator) or keep a small private dial with that reason written down (`KPR5`).
- `KPR4`: NOT ASSESSED (pre-cloud gate; no recipe yet). The hero library has `Part::bezel`, `face`, `ring`, `crystal`, `jewel`, `mesh`, `geom::blade` needles and `mat::leather`, `polished`, `ink`, `matte`, `glass`, `jewel`, `emissive`; no wood material, so the walnut stays a LIBRARY GAP (section 8).
- `KPR5`: yes for this pass; departures named: the private or extended dial (above), the drums, the walnut and PVC textures (section 8 gaps).
- `KPR8`: viewed at 1:1. `tube_ring_420_0.png`: the ring is clean with no alpha fringe, but the disc inside is a flat opaque grey (`#3D3D3C` to `#40403F`, sampled) with no hood depth, so use the ring only and draw the face and the hood shadow separately. `small_dial_ring_150_0.png`: clean ring, transparent centre, usable as is (its 166 px outer size fits the proposed Ø150 faces). `jewel_lamp_28_off`/`_on`: soft and milky at 36 px, the off state reads light grey, not dark: reject for a dark-until-needed shift row unless re-rendered darker; fallback `common/shift.rs` pods. `worn_steering_wood` (sheet): open rustic grain with a knot, not the straight-grain lacquered walnut veneer of the car: reject for the surround. `crackle_black_paint`: wrong material (R17): reject here (ZNismoSport only).
- `KPR9`: NOT ASSESSED (no new SDXL prompt yet). Rule for the walnut and PVC prompts: describe the raw material only.
- `KPR6`, `KPR7`: closing only.

### 11.5 Sibling separation
No two Retro dashes share a skeleton. `PorscheAnalog` is five overlapping tubes with a dominant centre tachometer and a gear lens on it; this dash is a straight row of six touching but separate cowls with two equal big dials and the gear in its own bay. `SkylineR34Mfd` is one central tachometer with MFD tiles floating around it; here there is no central dial and no screen. `RetroCyber` is one wide VFD cavity of segments and bars (Supra A70); here nothing emits but bulbs and nothing is a segment. `GlyphDotMatrix` is a field of LED dots; here every figure is printed or on a drum. `GtrNismoMfd` is a centre tachometer with six user slots around it; here the six places are fixed period instruments in one row. `SynthwaveOutrun` is a letterbox horizon with a sliced sun; this dash has no scene. `ZNismoSport` is a screen with three pods standing above it; here there is no screen and the small dials sit level with the big pair, stacked two high.

### 11.6 Proposed board layout (cockpit, 4K)
Anchor (1920, 1835); envelope 1440 x 560 from (1200, 1515), so x 1200 to 2640 and y 1515 to 2075. The real order is kept (tach inboard-left, speedometer outboard-right); the departure is the gear bay between the big pair, which the real car does not have.
| Zone | Rank | Box (4K px) | Period technology | Default colour |
|---|---|---|---|---|
| Gear drum bay | 1 | window 116 x 212 centred (1920, 1795), in a 148 px bay between the two big cowls | white figures on a black 12-face drum (R, N, 1 to 10) behind flat glass, cap 170 in a condensed grotesque (a period-width digit is about 85 px wide, Computed 0.5 x 170) | figures `#F6F6F6` on `#101010`; the brightest part of the dash |
| Speed drums (speedometer odometer window) | 2 | window about 200 x 128 centred (2220, 1915), below the hub as the real odometer | three white-on-black drums, cap 96, the units drum held with hysteresis | as above |
| Shift lamp row | 3 | 10 jewels Ø28 on 740 x 28 centred (1920, 1545) | glass pilot jewels over bulbs, about 40 ms glow-up and fade (R12, section 7) | off: dark `#1A1A19` glass; on: amber then red (Our reading); dark until the pull |
| Tachometer cowl, tell-tale | 3 | face Ø420 at (1620, 1815); cowl outer Ø452 (x 1394 to 1846, y 1589 to 2041) | printed face, 250° (0 to 100 x100), yellow 70 to 75, red 75 to 100, orange baton needle with tail, thin red tell-tale on the same arbor, `BRAKE` and `BEAM` lamp windows | face `#202020`, print `#F6F6F6`, bands `#EEDB02`/`#B82429`, needle `#DB8D04` |
| Speedometer cowl | 2 (frame of the drums) | face Ø420 at (2220, 1815); outer x 1994 to 2446 | printed face 0 to 240 km/h, about 270°, yellow from 100, red to 240, trip drums above the hub carrying the real distance (`distance_traveled`), `CHG` lamp | bands `#B6B025`/`#A2131A`; needle `#DB8D04` |
| Small pair, inboard | 4 | Ø150 faces (outer Ø166) at (1307, 1729) and (1307, 1901) | sector gauges, label on a raised plate: AMP (centre-zero, longitudinal G) and OIL (torque in kgf·m) (section 5) | as the big faces |
| Small pair, outboard | 4 | Ø150 at (2533, 1729) and (2533, 1901) | TEMP (tyre temperature) and FUEL (real) | as above |
| Logo zone and driver name | 5 | 110 x 70 centred (1920, 1985), under the gear window in the bay | printed badge plate | `#F6F6F6` on the face black |
| Binnacle moulding | 5 | one black grained hood joining the six cowls, about x 1210 to 2630, y 1525 to 2065 | padded PVC, leather grain, the cowls' hoods | `#1A1A19`; optional (`housing.rs`) |

Rank order: gear (drum window brightest), then speed (drums), then the shift lamps with the tach needle and tell-tale. Every element is inside the envelope (right-hand small cowls end at x 2616, cowl bottoms at y 2041).

**OSD keys** (`config.extra`, all of section 1.3 kept, defaults updated by 11.1): `HakosukaNeedle` = `orange` (default, `#DB8D04`) / `white` (period HB1) / `palette`; `HakosukaFace` = `black` (default `#202020`) / `grey` / `white`; `HakosukaLamp` = `green` (default filter) / `bulb` / `amber` / `blue` / `palette`; `HakosukaLampLevel` (4 steps, never under the contrast gate); `HakosukaBezel` = `chrome` (default lip) / `black` / `alu`; `HakosukaSurround` = `kpgc10` (default) / `black` / `pgc10`. The tell-tale takes palette `accent`, at least 25° of hue from the needle.

### 11.7 Open questions left
1. **Speed shown twice.** The catalog puts speed on drums inside a speedometer that keeps its needle; TJX named "speed shown twice" as a PorscheAnalog fault on 2026-12-01. The board must show the choice: (a) the catalog layout (needle and drums); (b) the needle only, with the drums carrying the real distance (period true, but the speed readout loses its rank 2 drums). Our reading: (a) is the brief, (b) is the period; ask in the direction check.
2. Tell-tale reset mechanism (knob through the glass or the bezel): no source found.
3. Which of AMP and OIL is on top of the inboard pair on the GT-R, and the AMP, TEMP and FUEL face scales.
4. The speedometer's yellow-to-red change (about 160 to 165 vs 190 to 195 km/h).
5. Needle colour by production run (white HB1 vs orange HB1Y); the default stays orange from the photographed GT-R.
6. The night lamp tint as a hex (no night photo of the binnacle found).
7. Bright or dull cowl lip (press photo vs KPGC10-001445).
8. No OFL face has the period curved-stem 7; pick on the board between Barlow Condensed and the family font.

### 11.8 What the build thread can now skip
- Fetching photos: 22 are on D: with `SOURCES.md` (only PH10 is missing, refused by Flickr).
- Finding the binnacle order, the tach scale, sweep and red zone, the speedometer range and its drum windows, the needle and hub, the warning lamps and the print's typeface: done above (11.1).
- Sampling the default colours (11.1).
- The five-golden inspection (11.3), the pre-Penpot reuse gate (11.4) and the sibling separation (11.5).
- A first layout inside the envelope with every zone's box (11.6). The thread still runs its own direction check and draws the board; the open questions (11.7) go to that check.

### 11.9 Measured for board r6, and corrections to 11.1 (2026-12-22)
T is the radius where the ticks of a large dial end. Read at 4x: `ref_20` is 1920 px wide with the pivot at (959.5, 958.5) and T = 491 px; the windows are from `ref_13`, the edge of the face, the cone and the small gauge from `ref_21`.

| Part | On the car |
|---|---|
| Edge of the face | T is 0.67 of its radius |
| Rev counter ticks | from -125.1 to +125.1 degrees, one every 12.5; long from 0.786 T, 0.026 T wide; short from 0.863 T, 0.013 T wide; all end at T |
| Coloured band | 0.90 T to T, the ticks run through it |
| Numerals | 0.205 T high, on their tick's ray, nearest edge at 1.07 to 1.08 T |
| Gaps in a numeral, in hundredths of its height | 2:17, 3:16, 4:14, 5:15, 6:16, 7:13, 8:14, 9:14, 0:16 before a 0; after a 1: 25 in "10", 15 in a three-figure one |
| X100, RPM, Km/h | centre 0.49, 0.79, 0.735 T under the pivot; 0.136, 0.168, 0.157 T high |
| BRAKE, BEAM, CHG | centre 1.08 T under the pivot (CHG 1.06), the first two 0.30 T to the side, 0.075 T high; their lamps at 1.225 T (CHG 1.18), 0.175 T across (CHG 0.15) |
| Face screws | 0.51 T to each side, 0.06 T above the pivot, 0.12 T across |
| Pointer | tip 0.89 to 0.91 T, tail 0.30 T, 0.047 T wide, a joint at 0.77 T |
| Hub collar | 0.307 T across, 0.025 T thick |
| Speedometer's 0 | a second thin tick, 0.056 T clockwise beside it |
| Trip well, odometer well | 0.86 x 0.29 T, 0.35 T above the pivot; 0.89 x 0.33 T, 0.40 T under it; figures 0.45 to 0.48 of the well's height |
| Cone, luminance | 0.023 to 0.027 at the top, 0.012 to 0.016 at the side, 0.002 to 0.009 at the foot |
| Bright ring, luminance | 0.29 at 60 degrees, 0.13 at 90, 0.14 at 120, 0.05 to 0.12 on to 270, none from 300 over the top to 30 |
| Small gauge (OIL) | 23 degrees to each side; pivot under a raised plate with a sagging edge; figures outside the ticks |

Corrections to 11.1:
- The trip has four wheels, three white and a yellow tenths wheel, not five.
- The counter windows have no frame: the sheet rolls over into a black well.
- The face is a matt black plastic sheet, silk-screened ([the maker of the reproduction](https://car.watch.impress.co.jp/docs/news/1485447.html)), not card.
- Between face and hood runs a glossy black cone that mirrors the print; the bright ring lies at its outer edge, not at the mouth.
- The yellow of `ref_13` runs from 100 to 195 km/h; that is the GT-R's, so r6 uses it.

A gap: the 0.6 s of TEMP and FUEL in SKILLS.md's motion plan is a guess. No source for a C10 was found.

Reuse gate for r6 (11.4 stands for the rest):
- `KPR2`, `KPR3`: yes. New needs mapped: light of the zone, the slot's lamps and the line round the gear are emission passes drawn with `BlendMode::Add`; the hold on the limiter is the kit's `sig.limiter_held`; the logo is `logo.rs`.
- `KPR5`: yes. The face's print is a private table of outlines, because no OFL face has the car's figures; the counters with a carry are private, because the kit has none.

## 12. Housing in the wheel delete (2026-12-22)

TJX drives in the cockpit without a wheel, and no factory dial may show. Each of the six dials stands in its own hood, as on the car; there is no slab behind them (ruled at r2 and r3).

- **What it stands on:** the scrim's forged carbon, with a pane of black glass that follows the dials 12 px outside every mark, in one flowing outline, 1464 x 526 px at (1188, 1552) (docs/design/SCRIM_FIT.md, section 2c, "a pane that follows its dials"). The pane also closes the small openings between hoods, slot and logo, so that no carbon shows between them.
- **Picture:** `D:\FH6\dashes\hakosuka_s20\boards\r6\on_the_carbon_cover.png`, 1:1, over `assets/scrim/plate/frosted/body.png` at one position of its light.
- **Why not the car's own binnacle:** the six hoods are one padded moulding there. A moulding of our own would be the slab again, and it would hide the plate the driver picks in the OSD.
- **Light:** nothing of the dash lights the carbon; the lit zone and the jewel fall on cone and hood only.
- **Where the car's own display is only dimmed** (TJX, 2026-12-22 about 21:50 UTC, to every chat): the same pane of black glass, not a carbon housing. The six hoods are the housing here, as on the car, and between them the pane is OLED black, so no dimmed dial shows through. The next picture shows it once over a dimmed car display.
- **Open:** r6 has passed, so Orchestrator · Scrim & dash fit can build the pane, fit it for each car and fill this dash's row in `binnacle.rs`.
