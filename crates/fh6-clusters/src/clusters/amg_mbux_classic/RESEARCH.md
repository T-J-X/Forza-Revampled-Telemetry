# AmgMbuxClassic: research note

Build #38, catalog row 61, category Supercar, Target `recreation`, family Modern Digital 2027, view cockpit. Pre-researched 2026-11-28 by the thread "Research the upcoming dashes ahead" before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here from cited inputs or measured on a cited photo, with the numbers shown so a test can assert them; **Our reading** means a conclusion drawn for this dash, open to the direction check. "Check C" is the real-game capture at the PC that confirms the offsets of the newly decoded packet fields.

Read first: the `Shared AMG MBUX notes` in `amg_mbux_superscreen/RESEARCH.md` (branch `claude/project-thread-aig4a0`), the Supersport note (`amg_mbux_supersport/RESEARCH.md`, branch `claude/project-thread-yw1el9`) and the TrackPace note in this crate. This note does not repeat their palette, type and motion rules; it says where it departs from them.

## Deliberate changes (read first)

The catalog's AMG rules ask every AMG note to open with these.

1. **No flashing area outside the shift strip.** Only the 12-cell upshift bar strobes (10 Hz, 50% duty; 2 Hz breath in reduced flash). The rev counter's red area, the needles and the `PARK` lamp stay steady.
2. **Deltas by role, with a sign.** Classic shows no lap delta. Any faster or slower cue (none is planned) uses `go` and `warning` with a sign and a direction.
3. **No maker's marks.** The real speedometer carries the AMG wordmark below its centre (R1). The dash puts the logo zone exactly there and shows the driven car's logo or the custom name. No AMG, Mercedes or star mark is drawn, and no asset carries one.
4. **Palette roles.** Default palette is the shared `amgMbux` family default. Classic is not a red style: red appears only where the real one has it (the two needles, the rev counter's red area, the red ends of the engine-data ladders, the `PARK` lamp). Scale numerals use the text role, the `M` tag uses `primary_text`, as the shared notes say.
5. **A swappable font.** The real numerals are a light, slanted grotesque (R1); the dash uses Barlow Semi Condensed, the AMG family face from the shared notes, with the 0.10 slant, in place of the brief's Saira and Titillium. The user's display font replaces the numerals.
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

## 10. Sources

Mercedes material: [MY24 AMG C Sedan supplement](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf); [MY24 AMG CLE Coupe supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf); [W206 C-Class release (Brand Spur)](https://brandspurng.com/2021/02/24/the-new-mercedes-benz-c-class-saloon-and-estate-this-is-how-inspiring-the-comfort-zone-can-be/); [MBUSA S-Class release](https://media.mbusa.com/releases/the-new-mercedes-benz-s-class-2021); [AMG GT Coupé press kit, Aug 2023](https://media.mercedes-benz.ch/download/9595ea6c-ddc6-465b-aaac-1d1fc4e7fc57/20230819-en-pi-mercedes-amg-gt-coupeacute.pdf) (GT 63: 430 kW, 800 N·m; "integrated into a three-dimensional visor"); [Mercedes online manual, red mark](https://moba.i.mercedes-benz.com/baix/cars/118.3_mbux-high_2021_b/en_GB/page/ID_87d5596c493762d8354ae365689e58e4-eb9741d4571e5e22354ae365157ca12b-en-GB.html).

Reviews and photos: [AOL / Car and Driver, GT 63 Pro interior (R1)](https://www.aol.com/articles/peek-inside-mercedes-amg-gt63-132500000.html); [AutoGuide, MBUX driver displays](https://cdn-fastly.autoguide.com/auto/manufacturers/mercedes-benz/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays-44607835); [DriveLife, SL 63](https://www.drivelife.co.nz/2024/04/2023-mercedes-amg-sl63-4matic-car-review/); [hothardware, GT 63 Pro](https://hothardware.com/news/2025-mercedes-amg-gt63-is-a-track-ready-beast); evo C 63 S E review (via the Supersport note).

Videos (for frames, not opened): listed in 2.1.

Repo and leads: `/mnt/project-files/dash-research/amg-display-styles.json` (items 1, 4, 6, 13, 17); Superscreen, Supersport and TrackPace notes; PREBUILD.md and `kits.rs` on `claude/project-thread-ib67x9`; Supersport Drive `references/sources.md`; `data/design_tokens.json` (`needle` spring); `docs/design/TOKENS.md` (limiter strobe, zones).

## 11. Step 1 check (orch-supercar, 2026-12-01) (partial, stopped 2026-12-01 for the pace rule)

Done by the orch-supercar research pass ahead of the dash thread. It stopped at a save point for the pace rule, so 11.1 covers the facts that could be re-read before the stop, and 11.7 lists what is still open. Reference photos and `SOURCES.md` (URL, page, licence note and sha256 per file) are in `D:\FH6\dashes\amg_mbux_classic\research\references\`. Labels as in this note: **Cited** (read 2026-12-01), **Computed** (inputs shown), **Our reading**. File numbers below (P01 to P11) are the photo files `01_...` to `11_...` in that folder.

### 11.1 Facts re-checked

| Fact | Old status | New status | Source |
|---|---|---|---|
| Press: "The proven display with two tubes and changing content between them"; Classic is "a familiar display environment" | Cited | **Cited**, holds | [Brand Spur, W206 release](https://brandspurng.com/2021/02/24/the-new-mercedes-benz-c-class-saloon-and-estate-this-is-how-inspiring-the-comfort-zone-can-be/) |
| "seven colour schemes with ambient lighting" (1.17) | Cited; effect on Classic unconfirmed | **Cited**, holds. Effect still not stated anywhere. Photos show the needle hue from crimson (P01) to magenta (P02, P05, P06, P08): white balance or colour scheme, **open** | same; P01 to P08 |
| SL 63: eight menus; Classic "speed and fuel on the left", "rpm and oil temp on the right" (1.4) | Cited | **Cited**, holds | [DriveLife, SL 63](https://www.drivelife.co.nz/2024/04/2023-mercedes-amg-sl63-4matic-car-review/) |
| Classic has the "more easily readable trad rev counter and larger gear indicator" (1.16) | Cited via Supersport note | **Cited**, holds, read directly | [evo, C 63 S E](https://www.evo.co.uk/mercedes/c63/205529/mercedes-amg-c63-s-e-performance-2024-review-affalterbachs-bmw-m3-rival-misses) |
| Both dials have "a red digitized needle" (1.3) | Cited (AutoGuide) | Page returns 404 on 2026-12-01, not re-read. The fact holds on every photo (P01 to P08): **Our reading** from photos | AutoGuide URL in 1.3 |
| **Where the gear sits in Classic (F4)** | unconfirmed | **Resolved from Mercedes's own art.** The Classic preview tile in the style carousel shows a three-gear strip `3 4 5`, the engaged gear large, in the bottom gap of the rev counter (P03 on a CLE 53, P04 on an SL 63). No live driving frame yet, so its size and roll timing stay open | P03, P04 |
| **The light needle leaves a lit sector, not a 200 ms afterglow** (1.9, 7) | brief: afterglow fades in 200 ms | **Changed.** With the engine running, the face's hairlines between 0 and the needle glow red, and the ring glows red from 0 to the needle tip; the glow is strongest at the ring and next to the needle. It is a steady sector, present while the needle stands still (P02 idling, P05, P06, P08, and the preview P03 on both dials). Parked with the engine off (P01) there is no sector. **Our reading** from photos | P02, P03, P05, P06, P08 |
| Second-generation needle has no hub (1.9) | R1 only | **Holds** on P02, P03, P05, P06, P08. The earlier generation had a round hub cap and an inner well (P09, P11) or a hub lens (P10): this is what tells the two generations apart | P09, P10, P11 |
| Dial faces are dark and opaque (1.10) | Our reading | **Changed: the faces are translucent.** The centre content's sky, horizon and mountain ridge run on behind both tubes and show through the faces as a dark band (P02, P05). The face is a dark tint over a full-width backdrop, not a black disc | P02, P05 |
| Painted glare at the upper left of the ring (1.10) | R1 | **Partly changed.** On P02 (neutral light) the ring is a thin near-white line with brighter arcs at the upper left and lower right. Part of R1's glare is the visor's real reflection. **Our reading** | P01, P02 |
| Numerals are warm white (1.12) | R1 | **Changed:** numerals are neutral white on P02, P05, P06; R1's warm cast is its golden-hour white balance. **Our reading** | P02, P05 |
| Trip digits in the centre content | not covered | Upright (not slanted) regular figures, between two short red hairlines, unit between them ("393.5 / km / 393") | P02, P05 |
| km/h scale end (F9) | unconfirmed; proposal 360 | **Resolved: it follows the car, in two forms.** Linear by 30 to 330 (C 63 S E, P05, P06; SL press P07 by 30). Two-slope on the CLE 53: 0 to 120 by 20, then 160 to 280 by 40 (P02). The preview art: 0 to 120 by 20, then 150 to 330 by 30 (P03). mph: linear by 20 to 220 (P01) | P01 to P07 |
| Sweep about 260° (1.6) | Computed, R1 | **Holds:** CLE 53 speedometer 0 at −132.5°, 280 at +132.5° (265°), ±3° from the photo. See 11.3 | P02, Computed |
| Ring diameter and centre spacing (1.5) | Computed, R1 | **Holds:** centre spacing ÷ ring diameter is 1.95 on R1 and 1.93 on P02 | Computed |
| Red area 7 to 8 (1.8) | R1 | **Holds** on AMG cars: a thick red bar on the inner side of the ticks from about 7.2 to 8 with red ticks; numerals 7 and 8 stay white (P02, P05). The non-AMG car paints 7 and 8 red (P08) | P02, P05, P08 |
| Plug-in hybrid rev counter | not covered | **New, Cited:** the C 63 S E's Classic has "a new tacho that swings down from the 12-O'Clock vertical position": 0 at 12, 8 at about half past four, POWER and CHARGE on its left half, battery 0 to 100% in its gap. The combustion GT 63 and the mild-hybrid CLE 53 keep the full 260° scale | [Driven Car Guide](https://www.drivencarguide.co.nz/reviews/brute-fource-2024-mercedes-amg-c63-s-e-performance-sedan-review/); P05, P06 |
| Small gauge in the rev counter's gap (1.11) | coolant C-H (R1) | **Varies by drivetrain:** coolant C-H (GT 63, P01), POWER/CHARGE (CLE 53 and non-AMG mild hybrids, P02, P08), battery 0-100% (C 63 S E, P05). The fuel arc under the speedometer is on every car | P01, P02, P05, P08 |
| Drive-program box colour | teal "C" | **New:** the box takes the program's colour: teal or blue `C` (P01, P09), red `S+` (P02, P05) | P01, P02, P05, P09 |
| Top centre (1.13) | speed between hairlines | Holds. In km/h markets a round speed-limit sign and assistance icons flank the speed (P02, P05, P06) | P02, P05, P06 |
| The two red marks on the speedometer rim (F10) | unconfirmed | Seen on P01, P02, P05, P06 at different speeds; meaning still **open** | P01 to P06 |
| GT 63 Pro 603 hp, 627 lb ft (1.14) | Cited (hp) | Not re-read: the page returned 403. 627 lb ft still unconfirmed | hothardware URL in 1.14 |
| Manual legends (1.1, 1.2) | Cited | Not re-read in this pass (pace stop) | MBUSA PDFs in 1.1 |

### 11.2 Reference photos

All in `D:\FH6\dashes\amg_mbux_classic\research\references\`; URLs, pages, licence notes and sha256 in `SOURCES.md` there. Third-party photos, study only.

| File | What it shows |
|---|---|
| `01_gt63pro_c192_classic_engine_data_parked_mph.jpg` | R1: GT 63 Pro, Classic, Engine Data, parked, mph (renamed from `ref_01`) |
| `02_cle53_c236_classic_trip_idle_kmh.jpg` | CLE 53, Classic, idling with the lit sector, two-slope km/h scale; the best square-on lit frame |
| `03_cle53_c236_style_carousel_classic_preview_gear_strip.jpg` | CLE 53 style carousel; the Classic preview shows the `3 4 5` gear strip and both lit sectors |
| `04_sl63_r232_style_carousel_classic_preview_mph.jpg` | SL 63 carousel, the same preview art (copied from the Supersport folder) |
| `05_c63se_w206_classic_trip_halfdial_tach_kmh.jpg` | C 63 S E, Classic, half-dial tach from 12 o'clock, horizon and grid floor |
| `06_c63se_w206_classic_consumption_centre_kmh.jpg` | C 63 S E, Classic, Consumption centre content, lit sector close up |
| `07_sl63_r232_press_classic_kmh_partial.jpg` | SL press interior, Classic speedometer in part |
| `08_w206_non_amg_classic_owner_video_mph_running.jpg` | non-AMG Classic, mph, engine running (video thumbnail) |
| `09_gen1_gt63se_x290_classic_kmh_hub_needles.jpg` | lineage: GT 63 S E 4-door, earlier dials with hub caps and cyan rims |
| `10_gen1_e63s_w213_round_dials_yellow_kmh.jpg` | lineage: E 63 S, earlier black/yellow round dials with a hub lens |
| `11_gen1_glb_x247_classic_owner_video_lowres.jpg` | lineage: first-generation MBUX round dials, low resolution |
| `99_sl63_r232_exterior_no_display.jpg` | pass 1's R8: exterior only, not a reference |

Six are lit and legible (01, 02, 05, 06, 09, 10). No driving frame near the limiter was found.

### 11.3 What the photos show

Colours are estimated from the photos (P02 and P05 under neutral light unless named), so they carry the photos' white balance. **Our reading** unless marked Computed.

- **Ground.** OLED black outside the screen art. The centre content's backdrop runs full width: a clear blue sky (about #1E4FD0 at the top to #7FC8FF at the horizon glow), a thin dark mountain ridge on the horizon, and a floor of blue-violet soft dots (about #3A48E0 to #7A6BFF) with a fine perspective grid (P02, P05). No clouds. The same ridge shows through both dial faces.
- **Tube face.** A dark navy tint (about #05070F at the centre to #0B1424 near the ring) over that backdrop, a soft blue inner rim light just inside the ring, and the radial hairline fan (about #8090A8 at low alpha) from each tick inward to about 0.55 r. The bottom gap has no hairlines.
- **Ring.** A thin near-white line (about #E6EAF4, with a faint lilac edge), about 0.6% of the ring diameter wide, brighter over arcs at the upper left and lower right.
- **Ticks.** Minor ticks short and thin; majors long, and doubled (two parallel strokes) at the numbered steps on the speedometer above 120 and at each 1,000 on the rev counter.
- **Needle.** A thin line of light from the ring to about the centre, white-hot where it meets the ring with a small star flare, then crimson-magenta (about #E8185A on P02; #E3242B on P01), fading toward the centre. No hub, no tail.
- **Lit sector.** Red hairlines and a red ring from 0 to the needle; brightest at the ring and beside the needle, fading toward 0 and toward the centre. Present at idle (P02 at about 850 rpm).
- **Red area.** A thick red bar (about #E01E3C) on the inner side of the ticks from about 7.2 to 8, with red ticks, steady.
- **Type.** Scale numerals medium-light, slanted about 10°, neutral white, set inside the ticks at about 0.77 r. Units in small slanted type (`km/h`, `x1000/min`). Digital speed at the top: large, light, slanted. Trip figures upright.
- **Gear (preview art, P03).** `3 4 5` in the rev counter's bottom gap, the engaged gear about 2.5 times the height of its neighbours, white.
- **Geometry, Computed** from P02 (crop of the 3000 px photo; centres and numeral centres read by eye, ±3°). Speedometer numerals: 0 at −132.5°, 20 at −107.6°, 40 at −80.6°, 60 at −55°, 80 at −29.2°, 100 at −1.1°, 120 at +27.8°, 160 at +54.7°, 200 at +80.8°, 240 at +107.6°, 280 at +132.6° (degrees clockwise from 12 o'clock). So ten equal steps of about 26.5°: six of 20 km/h to 120, then four of 40 km/h. As a map: θ(v) = −132.5° + 26.5° · v / 20 for v ≤ 120, and θ(v) = 26.5° + 26.5° · (v − 120) / 40 above. Centre spacing ÷ ring diameter = 1288 ÷ 668 = 1.93 (R1: 1.95).
- **Lineage (P09 to P11).** The earlier generation had needles that ran through a round hub cap, an inner well ring and a cyan-blue glow round the rim; the second generation drops the hub, the well and the cyan glow for a thin white ring and a light needle. Both light a red sector behind the rev needle (P10).

### 11.4 Five-golden inspection

The `02_mid_cruise` goldens (`tests/golden/images/`), one line each: what this dash takes, and what it must not copy.

- `LiquidGlass`: take light living under a material (the needle and its sector glow from inside the tube); do not copy the glass lenses, the pill speed or the floating gear disc.
- `PorscheAnalog`: take tick discipline and a rim that catches light at one azimuth; do not copy the machined bezels, hub caps, dauphine needle or the five-dial cluster: the real Classic is a screen, not hardware.
- `BoschDdu`: take the strict figure grid for the bottom row and trip figures; do not copy the housing slab or the tile panels.
- `RetroCyber`: take one accent on black and the screen's own texture belonging on every lit surface (here the dotted blue floor); do not copy the cavity, segments or scanlines.
- `Gt7HoodPro` (hood): take "dark until it matters" (the red area stays dim red until the needle reaches it); do not copy the plinth or the flat bar.

### 11.5 Reuse gate (KPR, pre-Penpot)

- `KPR1`: yes. No prebuild for this dash: `assets/clusters/amg_mbux_classic/` does not exist, `git show origin/main:assets/clusters/amg_mbux_classic/prebuild/manifest.json` fails (main `5fbe5a14`), and `program/phases/07-cluster-factory/PREBUILD.md` line 25 says Classic waits for its frame grabs. `tools/asset-forge/src/recipes/amg_mbux_classic.rs` is the empty registered stub.
- `KPR2`: yes. Kit: `Painter` shapes and `Gradient`s for ring, face, sector and needle; `shape::TickRing` (major and minor) for the scales; `ImagePaint` for any plate; `LayerOptions::bloom()` for needle tips and the lit sector; `Spring` with feed-forward for needles; `Hysteresis` for speed and figures; `Strobe` for the shift strip only; `logo::CarLogo` through `common::label::logo_zone`. No optical glass (the real display has none), no fluid, no mesh pass, no particles.
- `KPR3`: yes. `housing::default_for` already returns `Some(false)` for `AmgMbuxClassic` (`housing.rs` line 34). `common::needle_dial::NeedleDial` does **not** fit as it stands: its sweep is fixed at 270° (`DialScale::new`), it draws a hub cap unless `HubStyle::External`, its ghost needles are the LFA kind, and it has no two-slope scale or lit sector. Reuse its maths pattern, not the widget, unless the dash adds a 260° mode through the coordinator. Also usable: `common::label::{logo_zone, micro_label}`, `common::VirtualLight` (ring highlight azimuth), `common::gball` for a G-force page, `review::sequence_frame` for the motion check. `HeroGear` is the house gear motion, but the real Classic rolls a three-gear strip; AmgMbuxSupersport has one on its branch (not on main yet), so check main before building another.
- `KPR4`: not assessed (no recipe yet). Candidates: Supersport's `horizon_haze` prebuild for the horizon; the Superscreen `sky.png` must **not** be reused (its clouds are Superscreen's alone, DESIGN_BAR §2, and the real Classic sky has none). `assets/glass/blue_noise_128.png` for dithering the dark faces.
- `KPR5`: departures to justify at build time: a 260° (or two-slope) dial scale and the lit sector are not in the kit or `common/`.
- Finding: the ring and scale numerals are static. DESIGN_BAR §4 caps unchanged pixels at 0.20 relative luminance, while the real ring is near white. The board must set the resting ring and numerals at or under that cap and let the lit sector lift them, which also keeps the brightest pixels live.

### 11.6 Three directions

1. **Lit Sector (recommended).** The faithful second-generation tubes, made the glance instrument. Driving job: read rpm and speed as an area of light, not as a thin line, so the rev counter reads in peripheral vision. Each needle is a hub-less blade of light; the face's hairlines and the ring light red from 0 to the needle (the real behaviour, 11.1), and on OLED the resting ring and numerals sit dim so the sector is the brightest thing on each dial after the gear. Translucent faces over one full-width blue sky with the ridge and the dotted floor; the gear as the real `3 4 5` strip in the rev counter's gap, enlarged to rank 1; steady red area; only the shift strip strobes. Told apart: Supersport has no dial and no needle (rpm is depth in a tunnel); Superscreen is one central red tunnel with clouds; TrackPace is a G-meter and timing column; PorscheAnalog is machined hardware with hub caps; CarplayIsland joins its dials with a glass pane. Classic is the only one with two hub-less light needles painting sectors over a shared horizon.
2. **Street-precision scale.** Same tubes, but the speedometer uses the real two-slope scale (11.3), chosen from the car's top speed: fine 20 km/h (or 10 mph) steps where the driver cruises, coarse steps above, plus the gear run-out tick (section 5). Driving job: hold a speed accurately at a glance. Best folded into direction 1 as its scale rule rather than shipped alone.
3. **Engine Data horizon.** The centre content leads: the real Engine Data ladders standing on the dotted floor, filling from power and derived torque, with the tubes kept quieter. Driving job: feel the engine's load. Risk: the orange caps on a horizon read close to Supersport's fire walls at thumbnail size, and it moves the eye off the gear.

Recommendation: direction 1, with direction 2's scale rule inside it and Engine Data as one of the OSD centre contents, not the default.

### 11.7 What the build thread can skip, and what is still open

Done here, so the thread can skip it:
- Finding the gear's place in Classic (F4): the real art puts a `3 4 5` strip in the rev counter's gap (P03, P04).
- The km/h scale end (F9): it follows the car, linear by 30 or two-slope; the two-slope map is computed in 11.3.
- The needle's look and the lit sector: read from P02, P05, P06, P08; the brief's 200 ms afterglow is replaced by the real steady sector.
- The face: translucent over a full-width sky; no hub; no inner well (P09 to P11 show what the older generation had, for contrast).
- Reference fetching: 11 usable images with sha256 in `SOURCES.md`; R1 renamed to `01_...`.
- The five-golden inspection (11.4) and the pre-Penpot reuse gate KPR1 to KPR3 and KPR5 (11.5).
- Checking `NeedleDial`: it does not fit as is (270°, hub cap).

Still open (stopped for the pace rule before these could be fetched):
- **Driving frames** F2, F3, F5 to F8: needle and sector motion, the limiter (whether the red area brightens, whether anything flashes), Engine Data under load, start-up, night, the switch into Classic. No owner-video frame of Classic while driving was found; the candidate videos are in `SOURCES.md`.
- **The gear strip live**: size and roll timing on a real shift (only the preview art shows it).
- **F10, the red rim marks**: seen on four photos, meaning not found.
- **Needle hue**: crimson or magenta, and whether the seven colour schemes recolour Classic.
- **Re-reads not done**: the MBUSA PDF legends (1.1, 1.2), hothardware (403), AutoGuide (404), 627 lb ft.
- **KPR4**: no recipe yet; decide on `horizon_haze` versus a bespoke ComfyUI sky with ridge and dotted floor.
- **Typeface**: still not named by any source.
