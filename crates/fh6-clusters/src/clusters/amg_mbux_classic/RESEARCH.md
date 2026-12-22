# AmgMbuxClassic: research note

Build #38, catalog row 61, category Supercar, Target `recreation`, family Modern Digital 2027, view cockpit. Pre-researched 2026-11-28 by the thread "Research the upcoming dashes ahead" before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here from cited inputs or measured on a cited photo, with the numbers shown so a test can assert them; **Our reading** means a conclusion drawn for this dash, open to the direction check. "Check C" is the real-game capture at the PC that confirms the offsets of the newly decoded packet fields.

Read first: the `Shared AMG MBUX notes` in `amg_mbux_superscreen/RESEARCH.md` (branch `claude/project-thread-aig4a0`), the Supersport note (`amg_mbux_supersport/RESEARCH.md`, branch `claude/project-thread-yw1el9`) and the TrackPace note in this crate. This note does not repeat their palette, type and motion rules; it says where it departs from them.

## Deliberate changes (read first)

The catalog's AMG rules ask every AMG note to open with these.

1. **One small piece flashes, and nothing else.** The limiter's own block, just past the limiter on the rev counter's scale, strobes at 10 Hz with half the time lit, or breathes at 2 Hz, or stays lit, as the driver chooses. The red zone, the needles, the hairlines and the warm bar never flash.
2. **Deltas by role, with a sign.** Classic shows no lap delta. Any faster or slower cue (none is planned) uses `go` and `warning` with a sign and a direction.
3. **No maker's marks.** The real speedometer carries the AMG wordmark under its centre (R1). The dash shows the logo of the car being driven, or the driver's own name, under the centre page. No AMG, Mercedes or star mark is drawn, and no asset carries one.
4. **Palette roles.** The default palette is the shared `amgMbux` one. Red stands where the real display has it: the two needles, the glow they leave on the hairlines, the red zone, the hot end of the tyre gauge and the thin rules on the centre page. Everything else is print in the ink role, and a gauge that warns is amber.
5. **A swappable font.** The numerals are Saira at its normal width and weight 400, slanted by 12 degrees: 99 to 102 % of the width of the car's own. The gear is Saira Condensed, and units and trip figures are Saira Semi Condensed. The driver's own font replaces every figure. The digital speed stands as the board sets it, its figures close together: equal cells leave a hole round every 1 in a face this wide ("1 1 8"). It is centred as if it ended in a 0, so nothing moves while only the last figure counts.
6. **No housing slab.** The real 12.3-inch screen sits in a visor; the dash floats on OLED black with `bezel::over_clear`, as Supersport (its change 6).
7. **What the game cannot send is dropped and replaced** (section 5): coolant or oil temperature, outside temperature, range, the drive-program box, speed-limit marks, navigation, audio and assistance pages.

## 1. The real display

**What it is.** The **Classic menu (display style) of the second-generation MBUX driver display** on AMG cars: the 12.3-inch screen in a visor on the Mercedes-AMG GT (C192), SL (R232), C 43 / C 63 S E Performance (W206) and the W214-step CLE 53. **Cited:** "The Classic menu shows the driver display separated into speedometer and tachometer" ([MY24 AMG C Sedan supplement, p. 32](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf)); in the C-Class press text, "The proven display with two tubes and changing content between them" ([Brand Spur, W206 release](https://brandspurng.com/2021/02/24/the-new-mercedes-benz-c-class-saloon-and-estate-this-is-how-inspiring-the-comfort-zone-can-be/), read in the PC browser).

**Primary photo (R1).** A 3000 × 2000 Car and Driver photograph of a 2025 AMG GT 63 Pro (US) in Classic with the Engine Data centre content, parked, studied at 1:1 in the PC browser ([AOL gallery](https://www.aol.com/articles/peek-inside-mercedes-amg-gt63-132500000.html), image R1 in section 2). It is slightly off-axis, so angles carry about ±3°. Items marked "R1" are **Computed** or read from it.

| # | Feature | Status and source |
|---|---|---|
| 1.1 | **Legend.** Combustion (CLE 53, p. 24): 1 speedometer, 2 tachometer, 3 gear display, 4 48 V battery state of charge, 5 outside temperature, 6 centre display content (example: temperature), 7 time, 8 fuel level and filler-flap side. Plug-in hybrid (C 63 S E, p. 33) adds high-voltage charge and a recuperation display (nine items). | **Cited**, [CLE supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf) and C Sedan supplement, via `amg-display-styles.json` items 6 and 13 |
| 1.2 | **AMG centre contents:** trip and total distance, From Start / From Reset, ECO display, consumption, ATTENTION ASSIST, audio, navigation, temperatures (transmission oil, engine oil, coolant), set-up (drive, AMG DYNAMICS, suspension, sound), **engine data (current power output and current torque)**. Chosen by swiping on the left Touch Control. | **Cited**, C Sedan p. 33 (leads json item 6) |
| 1.3 | **Speed left, rpm right, red needles.** "On the left is the speedometer while the rpm gauge is to the right. Both have a red digitized needle", digital speed at the top, fuel and outside temperature at the bottom. | **Cited**, [AutoGuide, GLC 300](https://cdn-fastly.autoguide.com/auto/manufacturers/mercedes-benz/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays-44607835) (read in the PC browser) |
| 1.4 | **SL 63:** "two analogue (but digital) dials, speed and fuel on the left, and then rpm and oil temp on the right", the selectable data area in the centre, the current speed zone and assistance reminders above it. | **Cited**, [DriveLife, SL 63](https://www.drivelife.co.nz/2024/04/2023-mercedes-amg-sl63-4matic-car-review/) (read in the PC browser) |
| 1.5 | **Geometry.** Dial ring diameter about 0.325 of the screen width; dial centres about 0.63 of the width apart (±0.316 from centre). On a 1412 px glass that is Ø459 at x ±446 (the brief's Ø430 at ±400 is about 7% smaller and 10% closer). | **Computed**, R1: tach ring 682 px, centre separation 1327 px, screen about 2100 px wide |
| 1.6 | **Scale sweep.** Both scales run about 260° clockwise, 0 at about −130° (7:40 o'clock), end at about +130°, linear. Tach fit: 0 at −129.1°, 4 at −0.8°, 8 at +128.6° (32.2° per 1,000 rpm). Speedometer fit: 0 at −130.4°, 220 at +131.3° (23.8° per 20 mph). The open 100° gap at the bottom holds the small gauge. | **Computed**, circle fit to the numeral centres on R1 (`python3`) |
| 1.7 | **Scales on the GT 63 Pro (US).** Speedometer 0 to 220 mph, numerals every 20, a major tick every 20 and a minor every 10. Tach 0 to 8 ×1000/min, numerals every 1,000, ticks every 250 with a double tick at each 500. Numerals sit inside the ticks at about 0.77 of the ring radius. | R1. The km/h scale end is unconfirmed (F9). |
| 1.8 | **Red area.** A thick red arc on the inner side of the tach ticks from 7 to 8, with red ticks inside it; the numerals stay warm white. The fuel is cut at "the red mark on the rev counter". | R1; **Cited**, [Mercedes online manual](https://moba.i.mercedes-benz.com/baix/cars/118.3_mbux-high_2021_b/en_GB/page/ID_87d5596c493762d8354ae365689e58e4-eb9741d4571e5e22354ae365157ca12b-en-GB.html) (leads json) |
| 1.9 | **The light needle.** A thin red line of light from the ring to the dial centre (length about 1.0 r), brightest at the ring with a white-hot core and a small star flare where it meets the ring, fading to nothing at the centre. **No hub cap, no counterweight, no tail.** The ring glows red for about 15° either side of the tip. | R1 at 2× (tip 338 px from the centre against a 341 px ring radius) |
| 1.10 | **The tube.** A thin bright ring (polished, cool white, with a painted glare at the upper left) round a dark navy-black face. A fan of fine light hairlines runs radially from the ticks inward to about 0.38 r, so the face reads as the inside of a tube; the bottom sector behind the small gauge has none. | R1 |
| 1.11 | **Small gauges in the bottom gap.** Speedometer: a segmented white fuel arc from 0 through 1/2 to 1 along the ring, a pump icon and a range readout ("- - - - mi"). Tach: a C to H arc with a coolant icon and °F, its H end red. SL 63 shows oil temperature on the right (1.4). | R1; 1.4 |
| 1.12 | **Type.** Scale numerals, speed and labels are a light, slightly slanted grotesque in a warm white; units in small italics ("mph", "x1000/min"). | R1. The typeface is not named anywhere (shared notes). |
| 1.13 | **Top centre.** Digital speed (light slanted "0", "mph" under it) between two long hairlines, and a boxed secondary unit ("0 km/h") at the right. | R1; 1.3 |
| 1.14 | **Engine Data centre content.** Title "Engine Data"; a blue dusk sky and a soft horizon over a dark blue plane; two raised perspective ladders (torque left, power right) run from orange glowing caps at the horizon towards the viewer, with fine white ticks; their near ends turn red and carry the car's rating (627 and 603: the GT 63 Pro's published 603 hp and, unconfirmed here, 627 lb ft). Live values "0 lb ft" and "0 HP" in orange under the ladders. | R1; [hothardware, GT 63 Pro](https://hothardware.com/news/2025-mercedes-amg-gt63-is-a-track-ready-beast) for 603 hp |
| 1.15 | **Bottom row.** Telltale (left), clock "12:11 pm", `PARK` in red, outside temperature "77°F", the R N D P stack with the engaged letter large, and a teal drive-program box ("C"). A small car icon at the top right. | R1 |
| 1.16 | **The gear.** Testers who preferred Classic on the C 63 S E cited its "more easily readable trad rev counter and larger gear indicator" (evo, via the Supersport note). R1 is parked in automatic and shows only `P` in the stack, so where the manual gear and the yellow `M` sit in Classic is not seen. | **Cited** (evo, in the Supersport note); placement unconfirmed (F4) |
| 1.17 | **Colour schemes.** The S-Class step lets both screens be shown "in seven colour schemes with ambient lighting". Whether Classic's face or needles recolour is not documented. | **Cited**, Brand Spur W206 release; effect on Classic unconfirmed (F7) |
| 1.18 | **ECO display** in Classic (S-Class) is "a ball rolling on a stylized road". | **Cited**, [MBUSA, S-Class](https://media.mbusa.com/releases/the-new-mercedes-benz-s-class-2021) via leads json |

**Better target?** None. R1 is the AMG GT (C192) the catalog names, in the exact menu. The first-generation AMG Classic (A 45, 2019) is lineage only.

**What R1 corrects in the brief:** the real speed readout sits at the top centre, not inside the speedometer; the speedometer's interior holds only the wordmark (our logo zone); the needles have no hub; the small gauges sit in the open bottom gap of each dial; the Engine Data content is a perspective road, not a panel.

## 2. Reference photos

Only R1 was studied at full size; the rest are listed for the PC to fetch. Third-party photographs, for study only: never committed, shipped or traced.

| # | What it shows | Direct image URL (where known) | Source page |
|---|---|---|---|
| R1 | 2025 AMG GT 63 Pro, Classic, Engine Data centre, parked, US units, 3000 × 2000 | https://hermes.media.static.aol.com/media/2026/07/08/29f62fe3-5150-3c41-9558-92521eb5ed46/1c48e7dd-78bc-471f-a27e-b55312b72968.jpg | [AOL / Car and Driver gallery](https://www.aol.com/articles/peek-inside-mercedes-amg-gt63-132500000.html) |
| R2 | The same photo, already in Drive | Drive file `gt63_c192_classic_style_compare_01.jpg` in `amg_mbux_supersport/references` | same |
| R3 | SL 63 style carousel with Classic highlighted | Drive file `sl63_r232_style_menu_classic_highlighted_01.jpg` (same folder) | [cars.com SL 63 review](https://www.cars.com/articles/2023-mercedes-amg-sl63-review-dynamic-droptop-coddler-473658/) |
| R4 | Base GLC 300 Classic (same generation), one photo per menu | not extracted | [AutoGuide](https://cdn-fastly.autoguide.com/auto/manufacturers/mercedes-benz/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays-44607835) |
| R5 | Manual figure: Classic menu with callouts 1 to 9 (plug-in hybrid) | PDF page 33 | [MY24 AMG C Sedan supplement](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf) |
| R6 | Manual figure: Classic menu, CLE 53 (combustion, 8 callouts) | PDF page 24 | [MY24 AMG CLE Coupe supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf) |
| R7 | AMG GT 63 Supersport, blue, parked: the same orange caps as the Engine Data ladders, for the sibling sheet | Drive file `gt63_c192_supersport_idle_01.jpg` (Supersport folder) | [Car and Driver gallery](https://www.caranddriver.com/photos/g45781348/2024-mercedes-amg-gt-63-drive-gallery/) |
| R8 | SL 63 review photos (page images 1 and 16; content not checked) | https://i0.wp.com/www.drivelife.co.nz/wp-content/uploads/2024/04/2023-Mercedes-AMG-SL63-4MATIC-Road-Test-Full-comprehensive-Car-Review-Drivelife-16.jpg | [DriveLife](https://www.drivelife.co.nz/2024/04/2023-mercedes-amg-sl63-4matic-car-review/) |
| V1 to V8 | Videos for frame grabs (2.1) | | |

Drive references folder: https://drive.google.com/drive/folders/1gG2lpQ0wqqNRUHg69wk69zuNYiP3vE4M (`SOURCES.md` lists every row above and the videos below).

### 2.1 Frames step 1 must grab

The prebuild waits for these. Video candidates (titles from search results, content not opened, so each must be checked): V1 [How to Use the Driver Display on a 2024–2026 Mercedes-Benz](https://www.youtube.com/watch?v=rfa7kdsWxZA); V2 [SL 55 display options](https://www.youtube.com/watch?v=w-lHb2vPOv8); V3 [Driving the new £175,000 Mercedes-AMG SL 63](https://www.youtube.com/watch?v=5x5s2L18Db4); V4 [GLC 63 S E launch](https://www.youtube.com/watch?v=MzRyBQHS-SI) (Supersport; checks whether the driver switches style); V5 [CLE 53 driver display](https://youtube.com/watch?v=1uOltuu_caI); V6 [AMG Start Up Compilation](https://www.youtube.com/watch?v=WrxPQmd1DMU); V7 and V8 from the leads json item 0 ([O-jX8wDU2fQ](https://www.youtube.com/watch?v=O-jX8wDU2fQ), [GXdzMknwMQA](https://www.youtube.com/watch?v=GXdzMknwMQA)); gen-1 lineage [CLA 45 S dash](https://www.youtube.com/watch?v=QxSFKv80GNs). Grab, in this order of value:

1. **F1, Classic at rest, square to the lens, full screen, a km/h market if possible.** Re-measures 1.5 to 1.12 without R1's perspective: ring width, tick lengths and weights, hairline count, numeral cap height against the ring, the needle's width at the tip, the glare position. This frame alone unblocks the ring, face and needle assets.
2. **F2, both needles mid-scale while driving** (about 100 km/h, 3,000 rpm): needle length and glow, whether the scale behind the needle lights or keeps an afterglow, whether the ring halo travels with the tip.
3. **F3, a pull into the red area and the limiter, manual mode:** whether an upshift bar appears in Classic, whether the red arc brightens, whether anything flashes (count frames at the video's rate).
4. **F4, an upshift and a downshift in manual:** where the gear and the yellow `M` sit in Classic (tach centre, centre content or the stack), their size, the gear change animation, and how fast the needle drops (frames from pre- to post-shift rpm).
5. **F5, Engine Data under load:** whether the orange caps travel from the horizon towards the viewer with torque and power, how the ladders fill, what the red near end does at peak.
6. **F6, start-up (ignition on):** needle sweep or not, logo, how long until the dials settle.
7. **F7, night:** needle bloom, ring brightness, auto dimming, and whether the seven colour schemes recolour Classic.
8. **F8, the switch into Classic** from another style (the transition).
9. **F9, the km/h scale end and the C 63 S E (hybrid) version** with its recuperation item.
10. **F10, the red marks on the speedometer rim** (two small red ticks in R1 near 35 and 57 mph): set speed, speed limit or something else.
11. **F11, R, N and D:** how the stack and the gear display change.
12. **F12, the G-force and temperature centre contents in Classic** (layout reuse from Supersport or not).

## 3. How the real thing behaves, with motion notes

Real timing is documented nowhere read. Durations are proposals tied to house springs (shared notes, "Motion timing", and `data/design_tokens.json`) until F2 to F8 give real ones.

| State | Real (source) | The dash |
|---|---|---|
| Start-up | AMG start-up logo exists; animation undocumented (leads json item 17) | No sweep until F6 shows one. Proposal: tubes fade in 300 ms, ring glare first, then the needles rise from 0 to the live value on the `needle` spring. Never a full-scale sweep unless F6 shows it. |
| Idle, parked | R1: needles at 0 at rest (engine off or `PARK`) | Rev needle at idle (−106° at 900 rpm on a 10,000 scale); speed needle at 0; `PARK` lit when the handbrake is on and the car is still. |
| Cruise | Needles follow speed and rpm (leads json item 1) | `needle` spring (T 0.07 s, ζ 0.75, feed-forward; tokens) on both. Digital speed with 0.6 hysteresis. |
| Pull to the limiter | Upshift bar in manual mode (shared notes) | Bar fills outside-in on the per-car thresholds; the rev needle's ring halo enters the red arc, which lifts to a steady `shift` glow. |
| Limiter | Not documented (F3) | Only the bar strobes. Needle held by the 60 rpm backlash. |
| Gear change | Not documented (F4) | `HeroGear`; the rev needle drops on the spring and its afterglow shows the drop (section 7). |
| Braking | Speed needle falls | No extra cue: the packet has no recuperation, so the ladders simply empty. |
| Drift, lateral G | Classic shows G only as a centre content | G-force centre content when chosen; otherwise nothing moves. |
| Reverse, neutral | Stack R N D P (R1) | Stack shows R, N or M with the engaged letter large; gear numeral `R` in `warning`. |
| Shut-down, menus, pause | Data Out stops in menus and pauses (FH6 Data Out, cited in the TrackPace note) | The host hides the dash on a stale stream. |

## 4. The maths

No row in "Real geometry and maths". The dial maths, all **Computed** (`python3`), for the unit tests:

- **Sweep.** Both dials 260° from −130° to +130° (R1 fit: 258° tach, 261.7° speedo; take 260 until F1). `θ(v) = −130° + 260° · v / v_end`.
- **Rev scale end** from the driven car: `end = ceil((max_rpm + 500) / 1000) · 1000`; red arc from `max_rpm` to `end`. Checks: max 7,000 gives end 8,000 and red from 7 to 8 (R1's GT 63 Pro), red start at +97.5°; max 9,000 gives end 10,000, red from +104.0°; max 12,000 gives end 13,000; a 4,500 diesel gives end 5,000 and 52° per 1,000. Numerals every 1,000 up to an end of 13, every 2,000 above.
- **Speed scale end.** 220 mph (R1). km/h end unconfirmed (F9); proposal 360 km/h (20 km/h minor, 40 km/h numerals). Checks: 100 mph at −11.8°, 100 km/h at −57.8°.
- **Needle afterglow** (brief: fades in 200 ms): `a(t) = exp(−t / τ)` with τ = 200 / ln 20 = 66.8 ms, so 5% is left at 200 ms.
- **Torque fallback:** `τ = P · 60 / (2π · rpm)`; 300 kW at 6,000 rpm gives 477.5 N·m. Ratings in R1: 627 lb ft = 850.1 N·m, 603 hp = 449.7 kW.
- **Gear run-out speed** (replacement idea in 5): `v_out = (v / rpm) · max_rpm`, learned per gear into the fixed `[f32; 10]` table; 120 km/h at 5,000 rpm with a 7,000 limiter gives 168 km/h.

## 5. Telemetry mapping

Fields from `crates/fh6-core/src/telemetry.rs` and `Signals` (`crates/fh6-kit/src/cluster.rs`). "Verified" = long-verified against the golden packets; "decoded, check C" = decoded since main 60c99c9, offset confirmed at check C.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Rev needle, red arc, scale | `rpm`, `idle_rpm`, `max_rpm` | verified | Section 4 map; `needle` spring with feed-forward from `rpm_rate`. |
| Upshift bar (12 cells) | `rpm`, `shift_rpm` | verified | Per-car, per-gear thresholds, outside-in; only this strobes. |
| Speed needle, digital speed, km/h box | `speed`, `unit`, `speed_ms` | verified | Needle on the `needle` spring; digits with 0.6 hysteresis; the box shows the other unit, exact. |
| Gear, `M` tag, stack | `gear` | verified | `Gear::label()`; stack R / N / M, engaged letter large; `M` always on. |
| Engine Data: torque ladder | `torque` | decoded, check C (N·m) | × 0.7376 for lb ft with hp. Fallback `P·60/(2π·max(rpm, idle, 500))`, labelled derived. Ladder top = session peak, rounded up. |
| Engine Data: power ladder | `power_watts`, `power_unit` | verified | ÷ 745.7 (hp) or ÷ 1000 (kW); ≤ 0 shows 0. |
| Fuel arc | `fuel` | decoded, check C | 0..1 onto the segmented arc; reserve tick at 0.1. Hidden if it reads 0 while racing (unconfirmed field). |
| `PARK` lamp | `hand_brake`, `speed_ms` | decoded, check C | Lit when handbrake > 0.5 and speed < 0.5 m/s. |
| G-force centre content | `g_lat`, `g_long` | verified | Polar target 0.5 / 1.0 / 1.5 g, red maxima held after 150 ms (Supersport's measured form). |
| Tach bottom arc (replaces coolant) | `boost_psi` | verified | See replacements. |

### What the game cannot send

- **Coolant or oil temperature (tach bottom arc).** **Recommended: boost**, labelled `BOOST`, from −1 to 2 bar (psi with mph): the real AMG Warm-up page itself shows "Boost pressure" beside the oil temperatures (leads json item 4). Second: tyre warm-up, the mean of the driven axle's `tire_temp_*` (decoded, unit to confirm), cold blue to white.
- **Range ("- - - - mi").** **Recommended: trip distance** from `distance_traveled` (decoded), labelled `TRIP`. Second: tank use per 100 km from the slope of `fuel` against distance, labelled MODEL.
- **Outside temperature.** **Recommended: class and PI chip** (`car_class`, `car_performance_index`, decoded), such as `A 800`. Second: `num_cylinders` and drivetrain, such as `V8 · AWD`.
- **Drive-program box ("C").** **Recommended: drivetrain letters** (`drivetrain_type`: FWD, RWD, AWD) in the same teal box. Second: the car's group.
- **Clock.** **Recommended: race time** (`current_race_time`, decoded) in an event, else the PC's local clock, which is real time, not faked (board decides). Second: current lap time.
- **Red speed marks on the rim (speed limit or set speed).** **Recommended: the gear run-out tick**, a red tick at `v_out` of the current gear (section 4), so the speedometer shows where this gear hits the limiter. Second: the session top speed, held.
- **Speed-zone sign and assistance reminders (top centre).** Dropped; the km/h box stays (it is real and exact).
- **Centre contents with no data** (navigation, audio, ATTENTION ASSIST, set-up, consumption). **Recommended: the ECO ball**, the real Classic ECO display ("a ball rolling on a stylized road", 1.18), driven by `g_long` and throttle so it rolls forward under load and back on the brakes. Second: a car-data page (cylinders, drivetrain, class, PI). The driven-line map stays TrackPace's alone.
- **Top-right car icon.** Dropped, or a small puddle and rumble telltale from `wheel_in_puddle_*` and `wheel_on_rumble_strip_*` (decoded).

### Parts the driver can change (TJS, 2026-11-28 10:55: "you can change for example needle color")

| Part | Maps to | Default |
|---|---|---|
| Needle colour | palette `primary` (needles, ring halo, red arc) | `amgMbux` red |
| Numeral and tick colour | palette text role | warm white |
| Face tint | palette `secondary` at ≤ 20% luminance | navy-black |
| Ring finish | `config.extra` `amg_classic_ring` (bright, dim, off) | bright |
| Afterglow | `config.extra` `amg_classic_afterglow` (on, off) | on |
| Centre content | `AmgMbuxClassicCentre` in the OSD | Engine Data (see 9.4) |
| Numeral font | the user's display font | Barlow Semi Condensed 300, slant 0.10 |
| Units | `AppConfig` speed and power units | from the app |

## 6. Edge cases

| Case | The dash does |
|---|---|
| `max_rpm` 0 or tiny (< 1,500) | Scale drawn with an end of 8, needle parked at 0, bar dark; no NaN. |
| Idle near max (corrupt) | Clamp idle to `max_rpm`; idle only floors the torque fallback. |
| 12,000+ rpm, 4,500 diesel | End from section 4 (13 or 5); numerals every 2,000 above 13 so they never collide. |
| EV (one gear, odd rpm) | Needle follows rpm; `Gear::label()` gives `1`; boost arc reads 0 and dims. |
| Reverse, neutral, gear above 10 | `R` in `warning`, `N`; raw 11+ is neutral. |
| mph and km/h, hp and kW | Scale end and labels swap on the next frame; box shows the other unit. |
| Limiter bounce (about 50 rpm a frame) | 60 rpm backlash on the needle and the digits. |
| Spikes, crashes | G maxima only after 150 ms; needle never exceeds the scale end. |
| Airborne | rpm may flare: needle follows; nothing else reacts. |
| Stale or paused stream | Host hides the dash. |
| Car change (`car_ordinal`) | Scale rebuilt, ladder peaks reset, gear run-out table cleared; needle glides. |
| Palette extremes, random palettes | Needle on `primary`; if `primary` is near the face tint, the white-hot tip core and the ring halo keep it visible. |
| Font swap | Scale numerals and digits follow; tabular figures for speed. |
| Reduced flash | Bar breath 2 Hz; afterglow kept (it is not a flash). |
| Colour-only cues | The red arc is also a thicker band; the run-out tick is also longer than the minor ticks. |

## 7. Signature moments

- **Limiter.** (a) **Recommended:** only the upshift bar strobes; the red arc holds a steady `shift` glow and the ring halo at the needle tip widens from 15° to 25°. (b) The bar strobes and the rev needle's white core holds full; everything else is still.
- **Gear change.** (a) **Recommended: the afterglow drop** (brief): on an upshift the rev needle falls on the spring and leaves a fading red sweep (τ 66.8 ms) across the ticks it left, so the size of the drop is visible for 200 ms. (b) The gear run-out tick on the speedometer slides to the new gear's value on the `needle` spring. (c) `HeroGear` on the numeral alone.
- **The light needle** (brief, confirmed by R1): a blade of light with no hub, white-hot at the ring, lighting the ring where it touches.

## 8. What it needs from the 4K library

The pre-build made **no kit** for this dash: PREBUILD.md and `kits.rs` (PR #18 branch) say AmgMbuxTrackPace and AmgMbuxClassic "wait for their frame grabs", and there is no `assets/clusters/amg_mbux_classic/prebuild/manifest.json`.

Reusable now: `assets/glass/blue_noise_128.png`; the shared MSDF fonts (Barlow Semi Condensed in `assets/fonts/`); Supersport's `horizon_haze` for the Engine Data sky (tinted blue); Supersport's `flame_front_loop` only if F5 shows the caps flicker (R1 shows soft glows, so a computed glow is likelier). T50Floodlit's `dial_ring_480` and LFA's `titanium_ring_480` are machined hardware and would make the dash read as a physical gauge, which the brief's risk line forbids.

LIBRARY GAP: tube ring, Ø460 at 4K (re-made if the board changes the size), thin bright cool-white ring with the painted glare at the upper left, luminance plus alpha; computed on the CPU (analytic), after F1 fixes its width.
LIBRARY GAP: tube face plate, 2048² master (1:1 at the board's size), dark navy-black face with the fan of fine radial hairlines from 0.38 r to the ticks and the empty bottom sector; computed, after F1 gives the hairline count.
LIBRARY GAP: light-needle profile, 512 × 32 luminance plus alpha, white-hot core at the ring end fading to zero at the centre, with its glow; computed, coloured by `primary` at run time.
LIBRARY GAP: needle-tip flare and ring halo, 96 × 96 star flare plus a 256 × 1 angular halo falloff LUT (±15°); computed.
LIBRARY GAP: Engine Data cap glow, 128 × 64 soft orange cap with a bright rim, luminance plus alpha; computed, after F5.

## 9. Departures and open questions for the board

1. **Speed placement.** R1 puts digital speed at the top centre between hairlines; the brief puts tabular speed inside the speedometer. Recommend the real place, enlarged to cap ≥ 84 (TOKENS Z2), which also sits closer to the gear.
2. **Gear placement.** Unknown in Classic (F4). Proposal until F4: the gear in the centre above the content, cap 180, with `M`; the stack keeps R N M small at the bottom right as R1 does.
3. **Dial size.** Real proportions give Ø459 at ±446 on a 1412 px glass; the brief's Ø430 at ±400 is close. The board picks; the gear must stay the brightest thing (faces ≤ 20% luminance).
4. **Default centre content and the sibling sheet.** Engine Data is the photographed AMG state, but its orange caps on a horizon echo Supersport's fire walls. Recommend Engine Data as default with the caps kept small and soft (the real look), and check the sibling sheet at thumbnail; if they collide, default to the ECO ball or G-force.
5. **Font.** Barlow Semi Condensed with slant, not Saira and Titillium (AMG family rule); confirm against F1.
6. **The two red rim marks** in R1 (F10) are dropped or become the gear run-out tick.
7. **Status row.** Keep R1's row (clock slot, `PARK`, chip, stack, box) with the replacements in section 5, or drop it to keep the tubes clean.
8. **Catalog correction (for the lead):** the brief's Telemetry line says fuel has no verified telemetry; `fuel` is now decoded (check C), as are torque and the handbrake. Clock and temperatures remain absent. The brief's "nine-item legend" is the plug-in hybrid's; the combustion legend has eight items.

### Deliberate changes on board v3.5 (2026-12-22), against photos 01, 02 and 05

Everything else on the dials is measured off the photos. These are the places where the board departs from the car on purpose.

| On the car | On the board | Why |
|---|---|---|
| The gear is a small letter at the foot of the rev counter, outside it | A tall upright gear in the middle of the rev counter | The gear must read first, in a glance |
| Digital speed stands at the top, between the dials | Inside the speedometer, slanted and wide as the car prints it, its unit below it | It sits where the eye already looks for speed |
| The needle fades out close to the middle | It stops at 0.38 of the radius | The middle holds the gear and the speed |
| The AMG mark in the speedometer | The logo of the car being driven, below the page | Every dash shows the brand of the car |
| Two small red marks on the speed scale | Left out | The game has no source for them |
| The scene behind the page is a plain with a drawn grid (01, 05) | Still dunes at dusk, no grid and no road | It must differ from Superscreen and Supersport |
| Coolant gauge in the right ring | Tyre temperature | The game sends no coolant temperature |
| Fuel range figure and a filler arrow | Left out | The game sends neither |
| Nothing marks the limiter | A small block just past it, dark until the limiter, then lit | One small piece may flash; the red zone stays steady |
| A warm bar does not exist | A bar under the gear at the shift point | A steady cue at the gear |
| Trip page with consumption and range | Distance, driving time, average speed, peak power | Only figures the game sends or that follow from them |
| P R N D and S or M | P R N D | The game sends no gearbox mode |

The two lines the car does not have, the limiter block and the warm bar, follow TJX's golden rule of 2026-12-09: "if built in like mbux we use that but better." The red zone stays the car's own device, and both cues sit on the dial it belongs to.

## 10. Sources

Mercedes material: [MY24 AMG C Sedan supplement](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf); [MY24 AMG CLE Coupe supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf); [W206 C-Class release (Brand Spur)](https://brandspurng.com/2021/02/24/the-new-mercedes-benz-c-class-saloon-and-estate-this-is-how-inspiring-the-comfort-zone-can-be/); [MBUSA S-Class release](https://media.mbusa.com/releases/the-new-mercedes-benz-s-class-2021); [AMG GT Coupé press kit, Aug 2023](https://media.mercedes-benz.ch/download/9595ea6c-ddc6-465b-aaac-1d1fc4e7fc57/20230819-en-pi-mercedes-amg-gt-coupeacute.pdf) (GT 63: 430 kW, 800 N·m; "integrated into a three-dimensional visor"); [Mercedes online manual, red mark](https://moba.i.mercedes-benz.com/baix/cars/118.3_mbux-high_2021_b/en_GB/page/ID_87d5596c493762d8354ae365689e58e4-eb9741d4571e5e22354ae365157ca12b-en-GB.html).

Reviews and photos: [AOL / Car and Driver, GT 63 Pro interior (R1)](https://www.aol.com/articles/peek-inside-mercedes-amg-gt63-132500000.html); [AutoGuide, MBUX driver displays](https://cdn-fastly.autoguide.com/auto/manufacturers/mercedes-benz/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays-44607835); [DriveLife, SL 63](https://www.drivelife.co.nz/2024/04/2023-mercedes-amg-sl63-4matic-car-review/); [hothardware, GT 63 Pro](https://hothardware.com/news/2025-mercedes-amg-gt63-is-a-track-ready-beast); evo C 63 S E review (via the Supersport note).

Videos (for frames, not opened): listed in 2.1.

Repo and leads: `/mnt/project-files/dash-research/amg-display-styles.json` (items 1, 4, 6, 13, 17); Superscreen, Supersport and TrackPace notes; PREBUILD.md and `kits.rs` on `claude/project-thread-ib67x9`; Supersport Drive `references/sources.md`; `data/design_tokens.json` (`needle` spring); `docs/design/TOKENS.md` (limiter strobe, zones).
