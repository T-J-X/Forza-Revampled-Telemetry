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
5. **A swappable font.** The numerals are Saira at its normal width and weight 400, slanted by 15 degrees: 99 to 102 % of the width of the car's own, and its lean (photo 02: 15.5 at the median). The gear is Saira Condensed, and units and trip figures are Saira Semi Condensed. The driver's own font replaces every figure. The digital speed stands as the board sets it, its figures close together: equal cells leave a hole round every 1 in a face this wide ("1 1 8"). It is centred as if it ended in a 0, so nothing moves while only the last figure counts.
6. **A frame the driver can switch off.** The real 12.3-inch screen sits in a visor. Ours stands in a frame of its own, satin metal round black glass, on by default. TJX, 2026-12-22: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option". Without it the two rims stand on OLED black with the open page between them.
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

Asked before the first board. Every point is settled since: see the table below.

1. **Speed placement.** R1 puts digital speed at the top centre between hairlines; the brief puts tabular speed inside the speedometer. Recommend the real place, enlarged to cap ≥ 84 (TOKENS Z2), which also sits closer to the gear.
2. **Gear placement.** Unknown in Classic (F4). Proposal until F4: the gear in the centre above the content, cap 180, with `M`; the stack keeps R N M small at the bottom right as R1 does.
3. **Dial size.** Real proportions give Ø459 at ±446 on a 1412 px glass; the brief's Ø430 at ±400 is close. The board picks; the gear must stay the brightest thing (faces ≤ 20% luminance).
4. **Default centre content and the sibling sheet.** Engine Data is the photographed AMG state, but its orange caps on a horizon echo Supersport's fire walls. Recommend Engine Data as default with the caps kept small and soft (the real look), and check the sibling sheet at thumbnail; if they collide, default to the ECO ball or G-force.
5. **Font.** Barlow Semi Condensed with slant, not Saira and Titillium (AMG family rule); confirm against F1.
6. **The two red rim marks** in R1 (F10) are dropped or become the gear run-out tick.
7. **Status row.** Keep R1's row (clock slot, `PARK`, chip, stack, box) with the replacements in section 5, or drop it to keep the tubes clean.
8. **Catalog correction (for the lead):** the brief's Telemetry line says fuel has no verified telemetry; `fuel` is now decoded (check C), as are torque and the handbrake. Clock and temperatures remain absent. The brief's "nine-item legend" is the plug-in hybrid's; the combustion legend has eight items.

### Deliberate changes on boards v3.7 to v4.0 (2026-12-22), against photos 01, 02 and 05

Everything else on the dials is measured off the photos. These are the places where the board departs from the car on purpose.

| On the car | On the board | Why |
|---|---|---|
| The gear is a small letter at the foot of the rev counter, outside it | A tall upright gear in the middle of the rev counter, with the word "gear" under it; the unit "x1000/min" stands above it, where the car has it | The gear must read first, in a glance, and must not read as revs |
| Digital speed stands at the top, between the dials | Inside the speedometer, slanted and wide as the car prints it, its unit below it | It sits where the eye already looks for speed |
| The screen sits in a visor | A satin metal frame of its own round black cover glass, in the outline of TJX's picture; the driver can switch it off (board v4.0) | TJX: "make them all look like the blender renders"; "always keep as an option" |
| The ring round a dial is light on the screen: one lit line at its sides, 5 px at its top (11.10) | A machined rim over a real well, with a polished lip where the car's bright line runs (board v4.0) | The film decides light and depth, the car shape and place (Lead · Design and Project Lead, 2026-12-22) |
| The needle is a line of light | A blade of glowing acrylic with body, core and shadow, in the same place and red; its light falls on face, well and lip (board v4.0) | The same |
| The small gauges are flat segments | The same four segments as the lit part of a round glass rod in the rim's foot (board v4.0) | The same |
| The needle fades out close to the middle | It stops at 0.38 of the radius | The middle holds the gear and the speed |
| The AMG mark in the speedometer | The logo of the car being driven, below the page | Every dash shows the brand of the car |
| Two small red marks on the speed scale | Left out | The game has no source for them |
| No lines round the page | Two thin lines, one over it and one under it, bent away at their ends | They stand on TJX's twin-gauge picture |
| "x1000/min", the speed's unit and the gauges' marks are printed about 12 px high at our size | The same letters, 15 to 17 px high (board v3.8) | At the car's size they are gone in a glance at 0.9 m |
| One speed scale, to 330 km/h | A long one beside it, for a car that has gone past the end; it comes only at a standstill or with the next car | Cars in the game go faster than that, and a needle must not jump back while the car gains speed |
| The scene behind the page is a plain with a drawn grid (01, 05) | Still dunes at dusk, no grid and no road | It must differ from Superscreen and Supersport |
| Coolant gauge in the right ring | Tyre temperature | The game sends no coolant temperature |
| The coolant symbol mirrors in full, waves and all, for 6 px; the AMG letters for about 8 | Both symbols and the logo mirror for 8 px (board v3.9) | One floor for everything that stands on it |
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

## 11. Step 1 check (orch-supercar, 2026-12-01, completed 2026-12-08)

This section was written for boards v3 to v3.3; where it proposes a layout, section 9 has what the board does now. Step 1 (R&D) for this dash, done ahead of the build thread: a first pass on 2026-12-01 and the completing pass on 2026-12-08 (this text). Reference photos and `SOURCES.md` (URL, page, licence note and sha256 per file) are on the external drive, `D:\FH6\dashes\amg_mbux_classic\research\references\`. File numbers below (P01 to P12) are the photo files `01_...` to `12_...` there. Labels as in this note: **Cited** (link, read 2026-12-08 unless the row says otherwise), **Computed** (inputs shown), **Our reading**. Two sibling goldens from `origin/main` (2026-12-08) are saved beside the note for the comparison: `D:\FH6\dashes\amg_mbux_classic\research\sibling_supersport_02_mid_cruise.png` and `sibling_superscreen_02_mid_cruise.png`.

What changed on 2026-12-08, in short: (1) the manual puts the colour list on the Understated menu, not on Classic; (2) a new photo (P12) shows the same Classic with a pink dusk sky and the scale numerals mostly not drawn at standstill; (3) the gear strip `3 4 5` is only in Mercedes's carousel art, no live frame shows it, and Supersport now owns the rolling strip, so Classic shows one large gear (11.6, E); (4) `common::tach::TachArc::with_sweep` takes a 260° sweep, so the "NeedleDial does not fit" finding stands but a tach widget that does fit exists; (5) the red rim marks are most likely speed-limit or overspeed reminders, which the game cannot send.

### 11.1 Facts re-checked

| Fact | Old status | New status | Source |
|---|---|---|---|
| "The proven display with two tubes and changing content between them"; "a familiar display environment"; seven colour schemes with ambient lighting | Cited 2026-12-01 | **Cited**, holds (re-read 2026-12-08: all three phrases are on the page) | [Brand Spur, W206 release](https://brandspurng.com/2021/02/24/the-new-mercedes-benz-c-class-saloon-and-estate-this-is-how-inspiring-the-comfort-zone-can-be/) |
| Colour schemes apply to Classic (1.17, F7) | unconfirmed | **Changed.** The CLE 53 supplement's only colour list is under "Changing color settings on the Understated menu" ("To call up the color list: press the Touch Control" on that menu, with the ambient lighting following the choice). The Classic section has no colour setting. Classic's needle is magenta-red in every photo (P01 to P12). The sky does change: blue on P05, pink dusk on P12 (same car, same `S+`, about the same hour), so the sky is a themed backdrop (time of day or ambient setting), **Our reading**. Needle hue crimson (P01) versus magenta (P02 to P12) is still **open** (white balance or a setting) | CLE 53 supplement p. 25 ([MBUSA PDF](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf), text read); P05, P12 |
| Manual legend (1.1): 1 Speedometer, 2 Tachometer, 3 Gear display, 4 State of charge of the 48 V battery, 5 Outside temperature, 6 Center display content, 7 Time, 8 Fuel level and filler-flap location | Cited, not re-read | **Cited**, holds (eight items, combustion mild hybrid). Item 3 is the *gear display*: on every live photo it is the `R N D P` stack with the engaged letter large (P01, P02, P05, P12), not a strip | CLE 53 supplement p. 24, text read 2026-12-08 |
| Centre contents (1.2): trip and total distance, From Start and From Reset, ECO display, consumption, ATTENTION ASSIST, audio, navigation, temperatures (transmission oil, engine oil, coolant), set-up (drive, AMG DYNAMICS, suspension, sound), engine data (current power output and current torque) | Cited | **Cited**, holds, chosen by swiping up or down on the left Touch Control. Photos of the same C 63 S E add a vehicle-and-tyre page and a message-memory page (seen in the review gallery, not saved) | CLE 53 supplement p. 24 to 26 |
| "The Classic menu shows the driver display separated into speedometer and tachometer. The area in between can be filled with various types of information." | Cited | **Cited**, holds. The heading reads "Classic or Understated menus (Mercedes-AMG vehicles)" | CLE 53 supplement p. 23 |
| The fuel is cut at the red mark on the rev counter | Cited | **Our reading** (relabelled 2026-12-08). The supplement says only that in manual mode "the fuel supply is interrupted in order to prevent the engine from overrevving" at the engine's limiting speed, and tells the driver to shift up before the red area; it does not say the cut happens at the red mark, and nothing is Classic-specific | CLE 53 supplement, Manual shifting (Driving and parking, p. 12 to 13, not p. 5; text read 2026-12-08) and the online manual in 1.8 |
| Classic has the "more easily readable trad rev counter and larger gear indicator" (1.16) | Cited | **Cited**, holds, re-read 2026-12-08 | [evo, C 63 S E](https://www.evo.co.uk/mercedes/c63/205529/mercedes-amg-c63-s-e-performance-2024-review-affalterbachs-bmw-m3-rival-misses) |
| The tacho "swings down from the 12-O'Clock vertical position" (plug-in hybrid) | Cited 2026-12-01 | **Cited**, holds, re-read 2026-12-08 ("Classic is always, er, classic, with clear dials and a new tacho that swings down from the 12-O'Clock vertical position") | [Driven Car Guide, C 63 S E](https://www.drivencarguide.co.nz/reviews/brute-fource-2024-mercedes-amg-c63-s-e-performance-sedan-review/) |
| SL 63: eight menus; Classic "speed and fuel on the left", "rpm and oil temp on the right" (1.4) | Cited | **Cited**, holds (read 2026-12-01) | [DriveLife, SL 63](https://www.drivelife.co.nz/2024/04/2023-mercedes-amg-sl63-4matic-car-review/) |
| Both dials have "a red digitized needle" (1.3) | Cited (AutoGuide) | AutoGuide page was 404 on 2026-12-01, not retried. Holds on every photo: **Our reading** from P01 to P12 | AutoGuide URL in 1.3 |
| GT 63 Pro 603 hp, 627 lb ft (1.14) | Cited (hp) | hothardware returns 403 on 2026-12-08, so **not re-confirmed**. A search summary gives 577 hp for the plain GT 63 (Hagerty), which is a different trim. 627 lb ft **still unconfirmed**. Only the printed ladder caps on P01 show 603 and 627. Tests must not assert them | P01; [Hagerty first drive](https://www.hagerty.com/media/?p=352459) (search summary only) |
| Where the gear sits in Classic (F4) | 2026-12-01: "resolved from art", strip `3 4 5` in the tach gap | **Narrowed.** The strip is only in the carousel's preview tile (P03, P04), Mercedes's own art of Classic while driving. In all live Classic photos the gear is the `R N D P` stack (automatic cars, parked). No live frame shows a manual gear in Classic, so whether the live display draws the strip is **open**. Decision in 11.6 (E) | P01, P02, P05, P12; P03, P04 |
| The light needle leaves a lit sector (1.9, 7) | brief: 200 ms afterglow | **Changed** (2026-12-01) and holds: a steady sector from 0 to the needle, present at idle, absent with the engine off (P01) | P02, P03, P05, P06, P08 |
| Second-generation needle has no hub | R1 | Holds on P02, P03, P05, P06, P08, P12; the earlier generation has hub caps or lenses (P09 to P11) | P02, P12, P09 to P11 |
| Faces are translucent over a full-width backdrop | Our reading | Holds, and P12 shows it best: the sky, glow and ridge run through both tubes under a light darkening tint | P02, P05, P12 |
| Scale numerals are neutral white (R1's warm cast is its white balance) | Our reading | Holds | P02, P05 |
| All scale numerals are always drawn | assumed | **Changed.** On P12 (C 63 S E, `READY`, parked, clock 06:43) the speedometer shows only `0`, `30` and `330` and the tach only `0 1 2 3`; P05 (same car, a minute or two later) shows the full scale. **Our reading:** the numerals reveal from zero, either as the start-up animation or washed out against the bright sky. **Open** (F6) | P12, P05 |
| km/h scale end (F9) | resolved 2026-12-01 | **Holds:** it follows the car: linear by 30 to 330 on the C 63 S E (P05, P06, P12), two-slope on the CLE 53 (0 to 120 by 20, then 160 to 280 by 40, P02), mph linear by 20 to 220 (P01) | P01, P02, P05, P12 |
| Sweep about 260° (1.6) | Computed | **Holds** (CLE 53 speedometer 0 at -132.5°, 280 at +132.5°, ±3°). The C 63 S E's tach is a different shape: 0 at 12 o'clock, a half-dial (P12) | P02, P12 |
| Ring diameter and centre spacing (1.5) | Computed | **Holds** (spacing over diameter 1.95 on P01, 1.93 on P02) | Computed |
| Red area 7 to 8 (1.8) | R1 | **Holds** on AMG cars (P01, P02, P05); the non-AMG car paints 7 and 8 red (P08) | P01, P02, P05, P08 |
| Small gauge in the rev counter's gap (1.11) | coolant C-H | **Varies by drivetrain:** coolant C-H (GT 63), POWER/CHARGE (CLE 53, P02), battery 0-100% (C 63 S E, P05, P12). The fuel arc under the speedometer is on every car | P01, P02, P05, P12 |
| Drive-program box colour | teal `C` | **Holds:** teal or blue `C` (P01), red `S+` (P02, P05, P12) | P01, P02, P05, P12 |
| Top centre (1.13) | speed between hairlines | Holds. In km/h markets a round speed-limit sign and assistance icons flank the speed (P02, P05, P12) | P02, P05, P12 |
| The two red marks on the speedometer rim (F10) | unconfirmed | **Still not confirmed by a page we could open** (the owner threads return 403). Search summaries read 2026-12-08 say owners disagree: speed-limit reminders for the country (35 and 55 named on a GLE, a 2023 reply), an overspeed warning line, or a set-speed pointer (blue or green by trim). **Our reading:** they are speed-limit reminders from the car's camera and map data, which the game cannot send. Drop them; the gear run-out tick takes the red-mark job | [mbworld GLE thread](https://mbworld.org/forums/gle-class-v167/878598-can-anyone-tell-me-wat-purpose-these-red-dots-serve.html) (search summary, page not opened); P01, P02, P05, P06 |
| The earlier generation, for contrast | P09 to P11 | Holds (hub caps, an inner well, cyan rim glow) | P09 to P11 |
| Typeface | not named | **Still not named.** The Superscreen note says Mercedes's corporate type is not freely licensed; Barlow Semi Condensed with a 0.10 slant is what the merged siblings use | Superscreen note on `origin/main` |
| Newer sources | | None found. The MY25 AMG GT Coupe manual did not come up in search; the MY24 CLE 53 and C Sedan supplements are the Classic text. The SL press page (P07) is from the 2022 reveal | WebSearch 2026-12-08 |

### 11.2 Reference photos

All in `D:\FH6\dashes\amg_mbux_classic\research\references\`; URLs, pages, licence notes and sha256 in `SOURCES.md` there. Third-party photos, study only, never committed, shipped or traced.

| File | What it shows |
|---|---|
| `01_gt63pro_c192_classic_engine_data_parked_mph.jpg` | R1: GT 63 Pro, Classic, Engine Data, parked, mph |
| `02_cle53_c236_classic_trip_idle_kmh.jpg` | CLE 53, Classic, idling with the lit sector, two-slope km/h scale; the best square-on lit frame |
| `03_cle53_c236_style_carousel_classic_preview_gear_strip.jpg` | CLE 53 carousel; the Classic preview tile shows `3 4 5` and both lit sectors |
| `04_sl63_r232_style_carousel_classic_preview_mph.jpg` | SL 63 carousel, the same preview art |
| `05_c63se_w206_classic_trip_halfdial_tach_kmh.jpg` | C 63 S E, Classic, half-dial tach, horizon and grid floor |
| `06_c63se_w206_classic_consumption_centre_kmh.jpg` | C 63 S E, Classic, Consumption content, lit sector close up |
| `07_sl63_r232_press_classic_kmh_partial.jpg` | SL press interior, Classic speedometer in part |
| `08_w206_non_amg_classic_owner_video_mph_running.jpg` | non-AMG Classic, engine running (video thumbnail) |
| `09_gen1_gt63se_x290_classic_kmh_hub_needles.jpg` | lineage: earlier dials with hub caps and cyan rims |
| `10_gen1_e63s_w213_round_dials_yellow_kmh.jpg` | lineage: earlier black and yellow round dials |
| `11_gen1_glb_x247_classic_owner_video_lowres.jpg` | lineage: first-generation MBUX round dials, low resolution |
| `12_c63se_w206_classic_dusk_sky_scale_reveal_kmh.jpg` | **New 2026-12-08.** C 63 S E, Classic with a dusk sky and no centre readouts, scale numerals mostly not drawn, `READY` |
| `99_sl63_r232_exterior_no_display.jpg` | exterior only, not a reference |

Seven are lit and legible (01, 02, 05, 06, 09, 10, 12). **One image added on 2026-12-08.** No frame of Classic while driving, near the limiter, at a gear change, at start-up or at night was found (11.7). What was tried: the candidate videos' thumbnails (YouTube serves only a few fixed frames per video; the ones checked were a presenter, a car exterior, a car-show clip and an acceleration-timer overlay on a Supersport-style screen, none Classic); searches for owner videos and press galleries (they returned manuals, forum threads and review text, no frames); and the neighbouring images of the two review galleries already used (seven more photos viewed: Supersport, navigation, vehicle-info and carousel pages; only P12 is Classic).

### 11.3 What the photos show

Colours are estimated from the photos (P02 and P05 under neutral light unless named) and carry their white balance. **Our reading** unless marked Computed.

- **Ground.** OLED black outside the screen art. The centre content's backdrop runs full width: on P02 and P05 a clear blue sky (about #1E4FD0 at the top to #7FC8FF at the horizon glow), a thin dark mountain ridge, and a floor of blue-violet soft dots (about #3A48E0 to #7A6BFF) with a fine perspective grid. On P12 the same backdrop is a violet-to-magenta dusk (about #2A1A5A at the top, #FF4FB0 to #FFF0F8 at the horizon glow) with dim stars and two ridge layers, and no floor dots (no centre content). No clouds in either.
- **Tube face.** A dark tint (about #05070F at the centre to #0B1424 near the ring) over that backdrop, a soft inner rim light just inside the ring, and the radial hairline fan (about #8090A8 at low alpha) from each tick inward to about 0.55 r. The bottom gap has no hairlines. On P12 the face is nearly clear: the dusk shows through at full strength under a light darkening.
- **Ring.** A thin near-white line (about #E6EAF4, faint lilac edge), about 0.6% of the ring diameter, brighter at the upper left and lower right. On P12 the ring is a bright white hairline, and the bottom arc with the small gauge is a thicker segmented band.
- **Ticks.** Minor ticks short and thin; majors long and doubled at each numbered step on the speedometer above 120 and at each 1,000 on the rev counter.
- **Needle.** A thin line of light from the ring to about the centre, white-hot where it meets the ring with a small star flare, then crimson-magenta (about #E8185A on P02 and P12; #E3242B on P01), fading toward the centre. No hub, no tail. Measured on P01 and P02, both dials each, 2026-12-23, with the ring's outer edge at 225 px: the star stands at 221 to 222.5 px, on the ring, and its white is 6 to 7.5 px wide with a soft edge; the ring is red from 217 to 222 px, narrower towards the ends, with 0.87, 0.60, 0.22 and 0.03 of its light beside the needle at 6, 10, 15 and 20 degrees from it; at 6 degrees that red has 0.73 of the white print's light. Outside the ring there is no glow.
- **Lit sector.** Red hairlines and a red ring from 0 to the needle, brightest at the ring and beside the needle. Present at idle (P02, about 850 rpm); on P12 the tach's fan lights from 0 to the needle at about 1,000 rpm over the dusk.
- **Red area.** A thick red bar (about #E01E3C) on the inner side of the ticks from about 7.2 to 8, with red ticks, steady.
- **Type.** Scale numerals medium-light, slanted about 10°, neutral white, set inside the ticks at about 0.735 to 0.77 r. Units in small slanted type (`km/h`, `x1000/min`). Digital speed at the top: large, light, slanted. Trip figures upright.
- **Status row (P12).** Clock at the left, a green `READY` box and a blue `P` under the wordmark, outside temperature, the `S+` box. The AMG wordmark sits just under the speedometer's centre in P02 and between the dials' lower gaps in P12, so the logo zone's place follows the layout.
- **Gear.** Preview art (P03): `3 4 5` in the rev counter's bottom gap, the engaged gear about 2.5 times the height of its neighbours, white. Live photos: the stack `R N D P` at the right of the status row (P02, P12), the engaged letter large and white.
- **Geometry, Computed** from P02 (centres and numeral centres read by eye, ±3°). Speedometer numerals at -132.5°, -107.6°, -80.6°, -55°, -29.2°, -1.1°, +27.8°, +54.7°, +80.8°, +107.6°, +132.6° for 0, 20, 40, 60, 80, 100, 120, 160, 200, 240, 280: ten equal steps of about 26.5°. As a map: θ(v) = -132.5° + 26.5° · v / 20 for v ≤ 120, and θ(v) = 26.5° + 26.5° · (v - 120) / 40 above (100 km/h lands at 0°, 180 km/h at +66.3°). Centre spacing over ring diameter 1288 / 668 = 1.93 (R1: 1.95).
- **Lineage (P09 to P11).** Hub cap, an inner well and cyan rim glow; dropped in the second generation.

### 11.4 Five-golden inspection (2026-12-08)

The `02_mid_cruise` goldens in `tests/golden/images/`, opened on 2026-12-08. One line each: what this dash takes, and what it must not copy.

- `LiquidGlass`: take light that lives under a material (the needle and its sector glow from inside the tube); do not copy the glass lenses, the pill speed, the floating gear disc or the dashed strip on top.
- `PorscheAnalog` (five black machined dials in a row, a hub on the centre tach, a dauphine needle, white numerals, the gear in a small ball): take tick discipline and a rim that catches light at one azimuth; do not copy a bezel, a hub, dial depth or the five-dial row. Two round dials are the one thing they share, so the separation is in 11.6 (E).
- `BoschDdu`: take the strict figure grid for the status row and trip figures; do not copy the housing slab, the tile panels or the wedge under the gear.
- `RetroCyber`: take one accent on black and the screen's own texture belonging on every lit surface (here the dotted floor); do not copy the cavity, segments or scanlines.
- `Gt7HoodPro` (hood): take "dark until it matters" (the red area stays dim until the needle reaches it) and the single quiet line above the pod; do not copy the plinth or the flat bar.

### 11.5 Reuse gate (KPR, pre-Penpot; re-run 2026-12-08 with the `kit-and-prebuild-reuse-gate` skill, on `origin/main`)

This is the plan of 2026-12-08. The gate was answered again on 2026-12-22 for what was built (one ComfyUI landscape, one Blender ring, no rolling strip, no two-slope scale): `HANDOVER.md`, "Kit & Prebuild Reuse Gate".

- `KPR1`: yes. No prebuild for this dash: `git show origin/main:assets/clusters/amg_mbux_classic/prebuild/manifest.json` fails (the path does not exist on `origin/main`, fetched 2026-12-08); `PREBUILD.md` still says AmgMbuxTrackPace and AmgMbuxClassic "wait for their frame grabs"; `tools/asset-forge/src/recipes/amg_mbux_classic.rs` is the registered stub. The only AMG prebuild on `main` is Supersport's (`assets/clusters/amg_mbux_supersport/prebuild/`: `fire_jet_band`, `fire_jet_band_flow`, `flame_front_loop`, `fuse_line`, `fuse_sparks`, `horizon_haze`).
- `KPR2`: yes. Kit: `Painter` shapes and `Gradient`s for ring, face, sector and needle; `shape::TickRing` for the scales; `ImagePaint` for a sky plate; `LayerOptions::bloom()` for needle tips and the lit sector; `Spring` with feed-forward for needles; `Hysteresis` for speed and figures; `Strobe` for the shift strip only; `logo::CarLogo` through `common::label::logo_zone`; `noise` (fbm) for the dusk's stars and the floor dots if computed; `perspective::Camera25` for the Engine Data ladders. No optical glass (the real display has none), no fluid, no mesh pass, no particles.
- `KPR3`: yes. `housing::default_for` returned `Some(false)` for `AmgMbuxClassic` then; since board v4.0 it is `Some(true)`, for the metal frame. `common::needle_dial::NeedleDial` does **not** fit: `DialScale::new` fixes the sweep at 270° (line 255), the hub is `HubStyle::Cap` by default and its ghost needles are the LFA kind. **New since 2026-12-01:** `common::tach::TachArc::with_sweep(start, sweep)` takes any sweep (260° here), has `angle_at`, `tip` and `draw_numerals`, and takes a `LimiterCue`: use it for the rev counter and as the model for the speedometer, with the two-slope map in the dash's own `geom.rs`. Also usable: `common::shift` (`draw_strip`, `LimiterCue`) for the 12-cell bar; `common::hero_gear::HeroGear` for the gear (one numeral, no strip); `common::speed::TabularSpeed`; `common::label::{logo_zone, micro_label, metric}`; `common::VirtualLight` for the ring's highlight azimuth; `common::gball::GBall` for a G page; `common::type_sets::TypeSet::of(Category::Supercar)` (Inter Tight, Archivo Narrow, Saira, Manrope, Michroma) as fallback faces; `review::sequence_frame` for the motion check. **Supersport's rolling gear strip is not reusable code:** it is in that dash's own `mod.rs` (about lines 53, 619 and 1745 to 1760, plain timers), not in `common/`. Classic does not draw it (11.6, E), so nothing is duplicated.
- `KPR4`: NOT ASSESSED (no recipe yet). Candidates: Supersport's `horizon_haze` for the horizon glow only if it survives a 1:1 look (that thread kept it and rejected `fuse_line` and `flame_front_loop` at 1:1: do not use those two); `hero/` is not needed (no hardware). The Superscreen `sky.png` must not be reused (its clouds are Superscreen's alone, DESIGN_BAR section 2; Classic's sky has none). `assets/glass/blue_noise_128.png` for dithering the dark faces.
- `KPR5`: departures to justify at build time: the 260° and two-slope scales (built on `TachArc::with_sweep`), the lit sector and the translucent face over a shared backdrop are not in `common/`. Write them in `HANDOVER.md`.
- `KPR8`, `KPR9`: NOT ASSESSED: no texture exists. If the sky or floor dots become a computed or ComfyUI plate, inspect it at 1:1 for tiling and fringes, and keep SDXL prompts to the raw material (a dusk gradient and a ridge silhouette), never the words dial or gauge.
- Finding: the ring, scale numerals and sky are static. DESIGN_BAR section 4 caps unchanged pixels at 0.20 relative luminance, while the real ring is near white and the real horizon glow is bright. The board must set the resting ring, numerals and sky at or under that cap and let the lit sector, the speed and the load lift them (11.6, F).

### 11.6 Direction, gear decision, sibling separation and proposed zones

#### E. How Classic shows the gear

- **Decision: one large numeral, no rolling strip.** The gear is one numeral in the centre column under the speed, cap 150, with the `M` tag, moved by `HeroGear` (the house gear motion); the real `R N M` letter stack stays at the lower right with the engaged letter large.
- Reasons. (1) The real strip is only in the carousel preview art (P03, P04); the live photos show the stack, so the strip is unproven as a live element. (2) `AmgMbuxSupersport` is merged with a rolling three-gear strip as its signature (its RESEARCH.md and `mod.rs` on `origin/main`), and `AmgMbuxTrackPace` gave the strip up for the same reason (its 11.6). Two dashes with the same moving part blur at thumbnail size. (3) evo's "larger gear indicator" is met by a bigger numeral. (4) A numeral in the tach's gap would sit on the small gauge, which the real layout keeps (boost in our case).
- Log it as a deliberate change in the handover: the real Classic's strip is given up so the dash and Supersport stay apart.

#### What makes the two dials unmistakable

Our reading, from the goldens opened on 2026-12-08, judged at thumbnail size:
- **Against `PorscheAnalog`** (five black machined dials in a row, a centre tach with a hub and a dauphine needle, white numerals, an orange needle): Classic has two equal dials at the far edges, a thin white ring with nothing for a bezel, no hub and no needle shaft, and a centre that is open sky with a bright horizon band running behind both rings. The needle is a red hairline that paints red hairlines, not a pointer over a black face. Silhouette: two thin white circles far apart with a coloured band between, against five fat dark discs touching.
- **Against `AmgMbuxSuperscreen`** (two heavy red crescents hugging a centre circle with a cloud sky, a G target left and a gauge right): Classic's red is thin lines inside two complete white rings, not heavy crescents; the rings are full circles at the edges, not arcs around a centre; the centre holds a gear, not a round window with clouds; the sky runs behind the whole width, rings included.
- **Against `AmgMbuxSupersport`** (a blue tunnel with fire walls, a rolling gear strip, torque and power arcs at the edges): no tunnel, no halftone, no strip, no arcs; two round scales.
- **Against `AmgMbuxTrackPace`** (not built): flat panels around a ribbon; Classic has no panels.
- The check at the direction check is the `visual-review sheet` of 02_mid_cruise beside Superscreen, Supersport and PorscheAnalog, with the CATALOG yes or no line ("at thumbnail size the dash cannot be mistaken for a sibling").

#### F. Direction

**Confirmed: "Lit Sector".** Faithful second-generation tubes with no hub and no bezel hardware; rpm and speed read as a glowing red sector from zero to the needle (the real behaviour) over one shared full-width horizon, with the gear as one large numeral between the dials. The other two directions of 2026-12-01 stand: (2) the two-slope street scale, folded into 1 as its scale rule, and (3) Engine Data horizon, an OSD centre content, not the default.

Revisions made on 2026-12-08:
- **Gear:** one large numeral (E), not the strip.
- **The sky at rest is dim and rises with the data.** The real horizon is bright; DESIGN_BAR section 4 caps static pixels at 0.20. At rest the sky is held under the cap (about #0B1E5A to #2E5FA0, roughly 0.12 relative luminance, an estimate to be measured on the board render) and its glow lifts with speed and load, so the brightest pixels are live.
- **Scale numerals lit near the needle and dim elsewhere** (at the static cap). This agrees with P12's partial scale and costs no readability, since the needle sits on the number it points to.
- **Upshift bar (catalog brief):** the real Classic shows no bar in any photo; the only shift cue we can cite is the red area and the fuel cut. Keep the 12-cell bar as the catalog states (steady below the limiter, the only strobe) and flag it for the board as "keep or drop"; if kept it sits above the dials' crowns, clear of the tubes.
- **Colour (red is the default accent, DESIGN_BAR section 2).** `primary` (red): the two needles, their ring halo, the lit sector, the red area, the run-out tick. `secondary`: the sky, the face tint and the hairline fan (cool blue-violet, as the real backdrop). Text role (neutral white): rings, numerals, speed, gear. `go`: the drivetrain box and the ECO ball when it rolls forward under load. `warning`: the `PARK` lamp, reverse `R`, the fuel reserve tick and the bar's limiter cells (each also carries a word or a shape, so colour is never the only cue). `primary_text`: the `M` tag. Under a non-red palette the needles and sector follow `primary` and the sky follows `secondary`.

#### Proposed zone table (for the board; not final until the Penpot board)

Local 4K px from the anchor, x right, y down, so absolute = anchor + local. **Cockpit view:** envelope 1440 x 560 from (1200, 1515), anchor (1920, 1835): local x -720..+720, y -320..+240. Sizes are width x height; "cap" is cap height; digit width 0.6 em, em = cap / 0.72. **Computed** from the real proportions (11.1: ring diameter about 0.325 of the glass width, centre spacing about 0.63) scaled to the 1440 envelope (x 1.02): ring Ø468 at x ±455. Dial centre y -40 (the envelope's middle line), so the rings fill y -274..+194 and x ±221..±689.

| Part | Rank | Position (centre, local) | Size | Notes |
|---|---|---|---|---|
| Gear numeral + `M` tag | 1 | (0, -80); `M` at (+95, -150) | cap 150 (y -155..-5); `M` cap 30 | One numeral, `HeroGear`; the brightest thing on screen; `R` in `warning`, `N` dim |
| Digital speed, unit under it | 2 | (0, -243); unit at (0, -185) | cap 84, 3 digits 210 px wide (limit 442); unit cap 20 | Light, slanted, as the real top-centre speed; hairlines x ±(65..205) at y -185 either side of the unit; TOKENS Z2 minimum cap 84 met |
| Upshift bar, 12 cells | 1 (cue) | (0, -308) | 560 x 18 | Outside-in; the only strobe; keep-or-drop on the board; at x ±280 the ring tops are at y -215, so it clears the tubes by about 80 px |
| Speedometer dial (left) | 3 | (-455, -40) | Ø468; ring 3 px, minor ticks 10, major 18 (doubled above 120) | 260° sweep, two-slope map from 11.3; numerals at r 172, cap 24 |
| Rev counter (right) | 3 | (+455, -40) | Ø468 | 260° sweep, 0 at -130°; red area r 198..222 from `max_rpm` to the end; numerals at r 172 |
| Light needles + lit sector | 3 | on both dials | needle 3 px at the ring, white-hot core, bloom; sector hairlines and ring lit 0 to tip | Ring halo ±15° (25° in the red area); no hub |
| Scale numerals | 4 | r 172 on each dial | cap 24; 3 digits 61 px wide against 79.6 px between neighbours (26.5° at r 172) | At r 172 a 3-digit numeral reaches r 203 at 3 and 9 o'clock, 5 px inside the major ticks (r 208) |
| Fuel arc and trip readout | 5 | arc along the speedometer ring's bottom (y +110..+194); `TRIP 123.4 km` at (-455, +150) | cap 22, about 221 px wide against 273 available at that height | Replaces range; reserve tick at 0.1 in `warning` |
| Boost arc and value | 5 | arc along the rev counter's bottom; `BOOST 1.4 bar` at (+455, +150) | cap 22, about 221 px | Replaces coolant, -1 to 2 bar |
| Logo zone | 5 | (-455, +50) | wordmark 140 x 30 or crest 56 | The real wordmark sits about 0.19 diameter (89 px) below the dial centre and about 0.30 diameter (140 px) wide; shows the car's brand or the custom name |
| Centre content (OSD choice; Engine Data, ECO ball, G page, car page) | 4 | (0, +80) | 360 x 135 (y +15..+150) | Title cap 18 at y +25; the ladders as the real perspective bars |
| Power and torque values (4-digit) | 4 | y +125; torque centre x -90, power centre x +95 | cap 30: `1,100 lb ft` is 4 digits 101 + comma 13 + unit 69 = about 183 px, `1,020 hp` about 141 px, gap 24: total about 348 of 360 | A 4-digit power fits; if the user's font is wider, stack the two values |
| Clock or race time | 5 | (-150, +218) | cap 26 | PC clock or event time, labelled |
| `PARK` lamp | 4 | (0, +218) | icon 36 | `warning`; lit when the handbrake is on and the car is still |
| Class and PI chip | 5 | (+150, +218) | cap 24, `A 800` | Replaces outside temperature |
| Gear stack `R N M` + drivetrain box | 5 | stack at (+625, +170) (x +595..+655, y +120..+230); box `AWD` at (+680, +205) | letters cap 20, engaged cap 40; box 64 x 34 | At y +165 (205 below the dial centre) the ring reaches only x +568, so x +595 is clear |
| Gear run-out tick | 4 | on the speedometer ring at `v_out` of the current gear | 4 px long, longer than the minor ticks, `primary` | Replaces the red rim marks |
| Peak hold marks | 5 | on both rings | 3 px | Held 2 s |

Computed checks: everything sits inside x -720..+720 and y -320..+240 (dial rims reach x ±689 and y +194; the bottom row ends at y +235; the bar starts at y -317). The centre column between the tubes is 442 px wide at its narrowest (y -40) and wider above and below. The speed's 3 digits (210 px) and the gear (cap 150, about 160 px at two characters) fit with room. The two-slope speedometer for a 280 km/h car has 11 numerals (0 to 120 by 20, then 160 to 280 by 40), 79.6 px apart against 61 px wide. Rule for other cars: the knee stays at 120 km/h (75 mph), the coarse step stays 40 (25 mph), the scale end is the next coarse step above the car's top speed, and above 11 numerals every second coarse numeral is shown (a 12-step face is 21.7°, 65 px apart, only 4 px clear of a 61 px numeral). mph cars follow P01: linear by 20 to 220. A 4-digit power value at cap 30 is 141 px (limit 360), so `1000+ hp` fits.

Not covered here: the hood view. Classic is cockpit-only in the catalog; if a hood layout is wanted, the board decides (the two dials would shrink to about Ø330 on the 1760 x 400 envelope).

### 11.7 What the build thread can skip, and what is still open

Done here, so the thread can skip it:
- Finding where the gear sits in Classic, and deciding how to show it: one numeral (11.6, E); the strip is Supersport's.
- The km/h scale end and the two-slope map (11.3, 11.6), and the scale-end rule for faster cars.
- The needle's look and the lit sector (steady, no hub), the translucent face over a shared sky, the status row (P01, P02, P12), the small gauges by drivetrain and what replaces them (section 5).
- Whether colour schemes recolour Classic: the manual puts the colour list on the Understated menu; the needle stays red (11.1).
- The re-read of the manual legend and centre contents (CLE 53 supplement p. 23 to 26, text read), evo and Driven Car Guide.
- Reference fetching (12 usable images, sha256 in `SOURCES.md`), the five-golden inspection (11.4), the reuse gate (11.5), the sibling separation (11.6, E), a proposed zone table with computed fits (11.6), and the `NeedleDial` finding with its replacement `TachArc::with_sweep`.

Still open, with why:
- **Driving frames, limiter, gear change, start-up, night, Engine Data under load, the switch into Classic** (F2, F3, F4 live, F5 to F8): no frame of any of them exists in the sources we could reach (review galleries show parked cars; video thumbnails are fixed frames; the owner and forum pages return 403). A thread with a browser session can grab them from the videos in `SOURCES.md`; until then these are proposals from section 3 on house springs. Whether the red area brightens or the display flashes at the limiter is **not documented in anything read**.
- **Scale numerals revealing from zero (P12):** start-up or wash-out, unknown (F6).
- **Needle hue** (crimson versus magenta) and whether any setting recolours the sky: white balance or a setting, unknown.
- **The red rim marks (F10):** probably speed-limit reminders; no page we could open confirms it.
- **GT 63 Pro 603 hp and 627 lb ft:** hothardware 403, no second source for the Pro's torque; do not assert them in tests.
- **Typeface:** not named by any source; Barlow Semi Condensed 300 with a 0.10 slant (the merged siblings' choice), swappable.
- **Whether the live Classic draws a gear strip** on a manual car: only the preview art shows it. Does not block the build, since the dash does not draw it.
- **KPR4:** no recipe yet; decide at the board between a computed sky and `horizon_haze`.
- **The upshift bar:** the real Classic shows none; the board decides keep or drop.

### 11.9 Citation check (2026-12-08)

Every row labelled Cited in 11.1 was checked against its link on 2026-12-08. The CLE 53 supplement PDF was opened and its text extracted (pages 12 to 13 and 23 to 26), so the PDF rows are confirmed from the page itself.

Corrections:
- Fact "The fuel is cut at the red mark on the rev counter" (11.1): Cited -> **Our reading**. The supplement says the fuel supply is interrupted to prevent overrevving and to shift up before the red area; it never says the cut is at the red mark. Page reference corrected from p. 5 to p. 12 to 13.
- Fact "two tubes ... familiar display environment ... seven colour schemes" (11.1): note changed from "not re-read" to re-read; the wording is on the page. No label change.

Rows confirmed: 9 (Brand Spur, manual legend, centre contents, Classic menu sentence, evo, Driven Car Guide, DriveLife SL 63, colour list under Understated p. 25, and the Cited/Our-reading split of the rest unchanged); 1 relabelled. Rows already marked not re-confirmed or search-summary only (AutoGuide, hothardware, Hagerty, mbworld) stay as they are. The 13 image files all exist and every sha256 in `SOURCES.md` matches; none missing.

### 11.10 Measured on the photos (2026-12-22)

Ruler: the circle of the ticks, 198 units from the dial's centre, fitted as an ellipse on each dial (150 to 240 points). In these units the ring's outer edge is 211. Every value is **Computed** from the photo named.

| Part | Value | Photo |
|---|---|---|
| Ring, inner edge | one circle, at 206.1 (01) and 207.3 (02); it does not move with the angle | 01, 02 |
| Ring, line on that edge | 1.3 to 1.4 wide, lit at every angle | 01, 02 |
| Ring, whole width | 4.5 to 5.0 across the top; the outer band fades between 60 and 85 degrees, and from there only the line is left, with black outside it | 01, 02, both dials |
| Ring, light by angle from 12 o'clock | 0.96, 0.93, 0.88, 0.85, 0.82, 0.81, 0.77, 0.56, 0.33, 0.16, 0.14 of the peak at 0, 10, 20 ... 100 degrees | 02 |
| Glass, wall | from about 197.6; it covers the upper half and ends round at 90 degrees | 01, 02 |
| Glass, bright line | centre 203.65, 1.0 to 1.1 wide; 0.5 to 0.6 of the ring's peak at 12 o'clock | 01, 02 |
| Gap between glass and ring | black, 1.8 to 2.1 wide | 01, 02 |
| Glass, lower edge | from the wall's two rounded ends one clear edge runs across the dial and hangs 12 px in the middle; the light over it is 1.2 to 3.9 times the light under it at 120 to 180 px from the centre, and the edge is lost in the dark middle. A line 1 wide at R 197.2 runs on down the rim to about 136 degrees | 01, 02 |
| Small gauge | from 203.8 to 206.6 inside to 209.7 to 210.3 outside; its ends stand 32.8 degrees either side of 6 o'clock | 01 |
| Hairlines | ten to a numbered step, from the ticks to about half the radius | 02 |
| Light behind the needle | an eighth is left 20 degrees behind it | 03, on a small tile |
| Numerals | 15 to 19 degrees of lean, 15.5 at the median | 02 |
| Numerals by night | only those within 17 degrees of the needle are lit; half the light is left at 23 degrees, none at 34 | 12, one frame of a parked car |
| Needle | 3.3 px wide at the ring, 1.2 inside | 02 |
