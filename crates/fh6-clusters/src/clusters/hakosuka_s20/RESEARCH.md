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
| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| PH1 | KPGC10 interior, Nissan press photo: row of chrome-rimmed cowls, walnut console, wood knob, alloy-spoke wheel | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/627565a0-3e22-4268-8396-aa163f05ce37/art-mg-nissankpgc10+06.jpg | https://supercarnostalgia.com/blog/nissan-kpgc-10-skyline-2000-gt-r |
| PH2 | PGC10 dash front-on, Nissan press photo: tach and speedometer, TEMP dial, AMP and FUEL on the console, clock, walnut fascia | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/cfcd2747-45c4-4cfd-be99-206d175299b5/art-mg-nissanpgc10skylinegtr09.jpg | https://supercarnostalgia.com/blog/nissan-pgc-10-skyline-2000-gt-r |
| PH3 | PGC10 interior from the passenger door: wood fascia strip, console gauges | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/e4980fd4-5d90-46f8-b36e-3a4fda59849a/art-mg-nissanpgc10skylinegtr08.jpg | same page |
| PH4 | KPGC10 at the Toyota Automobile Museum, interior from the left door: the deep tube cowls in profile, chrome rims, black dash | https://upload.wikimedia.org/wikipedia/commons/4/46/Nissan_KPGC10_Skyline_2000GT-R_%2824063010223%29.jpg | https://commons.wikimedia.org/wiki/Category:Nissan_Skyline_2000GT-R_(KPGC10)_in_the_Toyota_Automobile_Museum |
| PH5 | KPGC10 museum car, seats and cabin (not yet viewed for the dash) | https://commons.wikimedia.org/wiki/File:Nissan_KPGC10_Skyline_2000GT-R_(24063010240).jpg | same category |
| PH6 | KPGC10 exterior lead photo (car identity for the board) | https://images.squarespace-cdn.com/content/v1/5caed8960cf57d49530e8c60/21812931-a732-4e32-a8ff-8fe2e8fd34d2/art-mg-nissankpgc10+04.jpg | SCN-K |
| PH7 | Nissan Heritage Collection KPGC10, high-resolution 2,400 × 1,800 download (exterior) | via the page's "High resolution image" link | https://www.nissan-global.com/EN/HERITAGE_COLLECTION/skyline_hardtop_2000gt-r.html |
| PH8 | Smiths Chronometric telltale tachometer in an MGA Twin Cam: red tell-tale needle beside the white main needle | photo on the page | https://www.mgaguru.com/mgtech/dash/dt130.htm |
| PH9 | Period racing rev counter (Bluebird record car), museum object (not yet viewed) | photo on the page | https://collection.sciencemuseumgroup.org.uk/objects/co25303/bluebird-rev-counter-tachometer-component-object |
| PH10 | S30 Z gauge internals: the green filter domes and bayonet bulbs (period Nissan night lighting) | photos in the first post | https://www.classiczcars.com/forums/topic/38995-diy-brighter-gauge-lights/ |
| PH11 | Mechanical counter wheels, both sides, showing the carry tooth (drum counter reference) | figure at the top of the article | https://en.wikipedia.org/wiki/Mechanical_counter |
| PH12 | 1974 Suzuki GT750 binnacle with the first motorcycle gear indicator (a red LED "8" under a green lens), the nearest period gear readout | photos on the page | https://www.oldjapanesebikes.com/GT750_field_guide/page-A58 |

Drive `references` folder: https://drive.google.com/drive/folders/1M2sTeOg-jVnK9joLyU7YXtaupuBkSXqd (holds `SOURCES.md`; the PC fetches the listed URLs). PH1 to PH3 are Nissan copyright, for reference only.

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

**Photos**
- PH1 to PH12 as listed in section 2; Wikimedia Commons category, https://commons.wikimedia.org/wiki/Category:Nissan_Skyline_(C10)_GT-R
- Earlier lead: `/mnt/project-files/dash-research/webcheck/HakosukaS20.md`
