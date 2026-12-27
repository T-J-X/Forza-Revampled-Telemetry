# AmgMbuxTrackPace: research note

Build #29, catalog row 57, category Supercar, Target `recreation`, family Modern Digital 2027, views cockpit and hood. Pre-researched 2026-11-28 by the thread "Research the upcoming dashes ahead" before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here from cited inputs, with the numbers shown so a test can assert them; **Our reading** means a conclusion drawn for this dash, open to the direction check. "Check C" is the real-game capture at the PC that confirms the offsets of the newly decoded packet fields.

Read first: the `Shared AMG MBUX notes` in `amg_mbux_superscreen/RESEARCH.md` (branch `claude/project-thread-aig4a0`) and the Supersport note (`amg_mbux_supersport/RESEARCH.md`, branch `claude/project-thread-yw1el9`). This note does not repeat their palette, type and motion rules; it says where it departs from them.

## Deliberate changes (read first)

The catalog's AMG rules ask every AMG note to open with these.

1. **No flashing area outside the shift strip.** Only the 12-cell upshift bar strobes (10 Hz, 50% duty; 2 Hz breath in reduced flash). Nothing large flashes, including the green and red delta states and the cabin-light lean.
2. **Deltas by role, with a sign and a direction.** Ahead is `go`, behind is `warning`, always with `+` or `−` and an arrow or chevron, never colour alone. The real system uses green and red only (Cited, see 1.6).
3. **No maker's marks.** The logo zone shows the driven car's logo or the custom name. No AMG, Mercedes or star mark is drawn, and no asset carries one.
4. **Palette roles.** Default palette is the shared `amgMbux` family default. TRACK PACE is not a red style in any source read, so red is used only where the real one uses it: the G-meter maxima (Cited, 1.3) and the `warning` delta. The yellow manual `M` uses `primary_text`, as the shared notes say.
5. **A swappable font.** Barlow Semi Condensed (OFL), the AMG family face set by the shared notes, replaces the brief's Saira and Titillium so the five AMG dashes read as one maker's screens. The user's display font replaces the numerals.
6. **No housing slab.** The parts float on OLED black, as for Supersport (its change 6, `bezel::over_clear`).
7. **What the game cannot send is dropped and replaced** (section 5): stored circuits, tyre pressures, oil and transmission temperatures, aero position, video, the AR ghost car and race navigation each get a telemetry-driven replacement.

## 1. The real display

### What it is
The **TRACK PACE menu (display style) of the second-generation MBUX driver display**: the 12.3-inch screen in a visor on the Mercedes-AMG GT (C192), SL (R232), C 43 / C 63 (W206) and the W214-step CLE 53. It is the cluster face of AMG TRACK PACE, a data logger built into MBUX.

### Feature inventory (text sources; the drawn form waits for frame grabs)

| # | Feature | Status and source |
|---|---|---|
| 1.1 | Three parts: **1 G-meter, 2 centre display content (example: gear display), 3 telemetry display (example: selected race track)**. | **Cited**, MY24 AMG C Sedan supplement p. 36 figure legend ([MBUSA PDF](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf)); same legend in the CLE 53 supplement p. 27 ([MBUSA PDF](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf)) |
| 1.2 | Menu options: G-meter, race track selected, braking and acceleration procedure, gear currently selected. The centre follows the TRACK PACE settings: gear display, braking points, acceleration, quarter-miles, selected race track, current race, recorded route. The menu is "intended only for closed race tracks". | **Cited**, C Sedan supplement p. 36 |
| 1.3 | The G-meter shows "the forces that are exerted on the vehicle occupants both laterally and in the direction of travel"; "The maximum values will be shown in red in the coordinate system." | **Cited**, C Sedan p. 36; CLE p. 27 (wording "will appear in red") |
| 1.4 | Driver display menus on these cars: Classic, Understated, Service, Supersport, Sport, Track Pace (C-Class); press lists five styles Classic, Sport, Supersport, TRACK PACE, Discreet (AMG GT, SL). | **Cited**, C Sedan pp. 32 to 36; press texts in `amg-trackpace-one-superscreen.json` |
| 1.5 | Lap and sector times are shown "on the multimedia display, head-up display and in the instrument cluster". TRACK PACE records more than 80 values (speed, acceleration, steering angle, brake pedal) ten times a second; 40 parameters live on the centre Telemetry screen, up to four at once. | **Cited**, AMG GT Coupé press kit, Aug 2023 ([Mercedes-Benz CH PDF](https://media.mercedes-benz.ch/download/9595ea6c-ddc6-465b-aaac-1d1fc4e7fc57/20230819-en-pi-mercedes-amg-gt-coupeacute.pdf)) |
| 1.6 | Elements turn **green or red** against the reference lap; a reviewer saw "relative sector times in both the driver display and the head-up display", and the ambient light "glows green or red depending on which side of the timeline you're on". | **Cited**, [PistonHeads, 6 Nov 2022](https://www.pistonheads.com/news/blog/ghost-in-the-machine--ph-footnote/46434); ambient light also in the supplements ("lit in red or green depending on delta time") and [T3, 12 Nov 2022](https://www.t3.com/features/i-tried-the-mercedes-amg-track-pace-app-and-it-made-me-faster-around-the-circuit) |
| 1.7 | Time is captured "bis auf die Zehntelsekunde" (to a tenth of a second), and a visualisation shows "auf einen Blick" whether the driver is within the target time. | **Cited**, [mbpassion, 26 Apr 2021](https://mbpassion.de/2021/04/amg-track-pace-nun-als-on-demand-ausstattung/) |
| 1.8 | Timing starts by itself at the start line; sectors are set while recording a track; a different session can be the reference ("Add Recording"); the system notices a left or shortened circuit; 60 tracks pre-stored (T3). | **Cited**, C Sedan pp. 41 to 42; T3; press text in the leads json |
| 1.9 | Drag Race: acceleration, quarter mile, braking (braking in 5 mph / 10 km/h steps to standstill; distance at most one mile). | **Cited**, C Sedan p. 43; AMG CLA 2022 manual (leads json) |
| 1.10 | Head-up display TRACK PACE content: speed and gear, lap and sector times, acceleration and braking, track layout graphics; the GT's HUD "shows cornering angles and braking points". | **Cited**, AMG CLA 2022 manual (leads json); GT press kit |
| 1.11 | Manual mode shows a yellow `M`; an upshift bar appears on the driver's display or HUD in manual mode. | **Cited** in the shared AMG notes and the Supersport note (Mercedes online manual) |
| 1.12 | Earlier generations: first-generation MBUX Supersport put TRACK PACE in the **left-hand section** of the display, with Warm-up, Engine data, SETUP and G-meter on the right; two Drive photos show it (a Nürburgring GP map with tyre temperatures on an A 35, a "Start TRACK PACE" prompt on a GT 63 S 4-Door). | **Cited**, Mercedes online manual, AMG GT 4-Door (leads json); photos listed in section 2 |

**Not in any text source (take from frame grabs, section 2.1):** the drawn form of the G-meter (rings, cross-hair, axis values, dot), how lap time, delta and sectors are laid out, whether the track part draws a map and what it looks like, whether a rev band or speed figure is part of the menu, whether the style follows the drive program's colourway (blue in Comfort/Sport, red in Sport+/Race, as Supersport does), and the typeface. **Our reading** from the Supersport G-force page (gen 2, same screen and same family): the G-meter is likely a polar target with rings at 0.5, 1.0 and 1.5 g, a red dot and red maxima, which the Supersport note measured; step 1 must confirm it on the TRACK PACE menu itself.

**Better target?** None found. TRACK PACE is the only AMG style whose whole job is lap timing, and the catalog reserves the driven-line map for it. The first-generation left-section layout (1.12) is a fallback reference if no gen-2 frame is found.

## 2. Reference photos

No second-generation TRACK PACE cluster photo was found by text search: every gallery and owner thread read shows Supersport, Classic or the centre-screen app. That is the main gap, and why the prebuild says this dash waits for its own frame grabs. The tools here cannot view or save images, so each row is described from its page, caption or file name.

| # | What it shows | Direct image URL (where known) | Source page |
|---|---|---|---|
| R1 | Official Track Race screen of the app (centre display) | https://mbpassion.de/wp-cb4ef-content/uploads/de-amg-track-pace-track-race-xl.jpg | [mbpassion 2021](https://mbpassion.de/2021/04/amg-track-pace-nun-als-on-demand-ausstattung/) |
| R2 | Official Drag Race screen | https://mbpassion.de/wp-cb4ef-content/uploads/de-amg-track-pace-drag-race-xl.jpg | same |
| R3 | Official analysis view (lead image, 1440 × 810) | https://mbpassion.de/wp-cb4ef-content/uploads/de-amg-track-pace-analyse-xl.jpg | same |
| R4 | Official TRACK PACE page image, 1920 × 1080 | https://www.mercedes-amg.com/media/images/145a75e1ed796599b2621ee5cd168fadddd3419b-1920x1080.jpg | [mercedes-amg.com](https://www.mercedes-amg.com/en/amg-track-pace) |
| R5 | Gen 1: A 35 Supersport with TRACK PACE Nürburgring GP map and tyre temperatures | Drive file `gen1_a35_w177_supersport_trackpace_nurburgring_01.jpg` in `amg_mbux_supersport/references` | [reddit r/mercedes_benz](https://www.reddit.com/r/mercedes_benz/comments/f2hksu/anyway_at_all_to_get_this_digital_interface_on_a/) |
| R6 | Gen 1: GT 63 S 4-Door Supersport, "Start TRACK PACE" in the right part | Drive file `gen1_gt63s_4door_x290_supersport_trackpace_idle_01.jpg` (same folder) | [vicariousmag](https://www.vicariousmag.com/road-test-2019-mercedes-amg-gt-63-s-4-door/) |
| R7 | Gen 2: AMG GT 63 Supersport G-force page (polar G target left, speed / gas / brake right) | Drive file `gt63_c192_supersport_gforce_page_01.jpg` (same folder) | [MotorWeek](https://motorweek.org/road-tests/track-tests/2024-mercedes-amg-gt-63-coupe/) |
| R8 | Gen 2: SL 55 Supersport, G-force cross-hair in the centre | Drive file `sl55_r232_supersport_gforce_centre_blue_01.jpg` (same folder) | [CarBuzz](https://carbuzz.com/reviews/driven-2022-mercedes-amg-sl-55-proves-that-you-dont-need-the-63/) |
| R9 | Gen 2: AMG GT 63 Classic style, for type and panel finish | Drive file `gt63_c192_classic_style_compare_01.jpg` (same folder) | [AOL](https://www.aol.com/articles/peek-inside-mercedes-amg-gt63-132500000.html) |
| R10 | Gen 2: SL 63 style selector carousel (shows the menu that holds Track Pace) | Drive file `sl63_r232_style_menu_classic_highlighted_01.jpg` (same folder) | [cars.com](https://www.cars.com/articles/2023-mercedes-amg-sl63-review-dynamic-droptop-coddler-473658/) |
| R11 | Manual figure: Track Pace menu with callouts 1 to 3 | PDF page 36 | [MY24 AMG C Sedan supplement](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf) |
| R12 | Manual figure: TRACK PACE menu, CLE 53 | PDF page 27 | [MY24 AMG CLE Coupe supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf) |

Drive references folder: https://drive.google.com/drive/folders/1KI9uhfS3Um2DMvHYS2sIybgKC48OnXWx (its `SOURCES.md` lists these rows and the videos below for the PC to fetch).

### 2.1 Frames step 1 must grab
Video candidates (titles from search results; content not opened, so each must be checked): [C 63 S E Performance BOOST strategy demonstration](https://www.youtube.com/watch?v=t4oT2V8OHJE) (gen 2; boost strategy is a TRACK PACE feature, PistonHeads), [Mercedes AMG SL 55 2024](https://www.youtube.com/watch?v=RTo9uos3cZk) (returned for a Track Pace cluster query), [SL 55 display options](https://www.youtube.com/watch?v=w-lHb2vPOv8) (from the Supersport note), [2021 C63s Track Pace demo](https://www.youtube.com/watch?v=q9vsdx52PuE) and [A 35 TRACK PACE](https://www.youtube.com/watch?v=aUu_Tx1TVQ4) (gen 1, lineage), [Track Pace stoplight sprint, NL](https://www.youtube.com/watch?v=Z3GmQFsFp00) (Drag Race). Grab these frames, in this order of value:

1. **F1, the TRACK PACE style at rest, gen 2, full screen, square to the lens.** Measures the three parts' boxes, the G-meter form, the centre gear, the telemetry part, any rev band or speed figure, and the type.
2. **F2, a running lap on track**: current lap time, delta, sector chips, the map with the car marker. Hold two frames: one ahead (green), one behind (red), to read how much area changes colour.
3. **F3, a sector crossing and a lap crossing**: what freezes, for how long (count frames at the video's rate), how the delta enters.
4. **F4, the G-meter while cornering and braking, and after**: dot style, trail if any, how the red maxima are drawn (ticks, a polygon, or numbers).
5. **F5, the selected-track map in the telemetry part**: line weight, start/finish mark, sector marks, car dot, heading-up or north-up.
6. **F6, high revs and an upshift in manual**: whether the upshift bar shows in this style, the `M` tag, the gear animation.
7. **F7, a Drag Race run in the cluster** (acceleration or quarter mile): the timer layout.
8. **F8, the style in the red Sport+/Race colourway**, if the style follows the drive program.
9. **F9, the switch into TRACK PACE** from another style (the transition).
10. **F10, the HUD TRACK PACE content** (for the hood view) and **F11, the cabin light green and red** (hue, how fast it changes).

## 3. How the real thing behaves, with motion notes

Real timing is documented nowhere read; durations below are proposals tied to house springs (shared notes, "Motion timing") until F2 to F9 give real ones.

| State | Real (source) | The dash |
|---|---|---|
| Start-up, style switch | Not documented (F9) | Parts fade in on the house boot timing; the map draws its stored best lap from start to end over 600 ms if one exists, else shows `TRAIL` and dashes. |
| Idle, parked | Timing waits for the start line (1.8) | G dot centred, maxima held, lap column shows `--:--.-`, gear `N` or the gear with `M`. |
| Cruise | Delta "constantly updated" (A 45 test, leads json) | Delta updates at 10 Hz (the logger's rate, 1.5) with 0.05 s hysteresis on the shown tenth, so the figure does not shimmer. |
| Pull to the limiter | Upshift bar in manual (1.11) | Bar fills outside-in from the per-car thresholds; the G dot moves back with longitudinal G. |
| Limiter | Not documented | Only the upshift bar strobes (deliberate change 1). |
| Gear change | Not documented (F6) | `HeroGear` 1.12 → 1.0; a shift tick is stored on the trail (section 7). |
| Braking | G-meter shows occupant force (1.3) | The dot runs forward-down with the `gBall` spring (T 0.168 s, ζ 0.9, `data/design_tokens.json`); a new maximum turns its tick `warning` red and holds. |
| Drift, lateral G | Maxima red (1.3); TRACK PACE logs drift angle ([mercedes-amg.com](https://www.mercedes-amg.com/en/amg-track-pace)) | Dot sideways; a slim slip arc shows β (section 5). |
| Sector and lap crossing | Green or red against the reference (1.6) | The delta swing (section 7). |
| Reverse, neutral | Not documented | `R` in the `warning` role (tokens), `N`; timers pause, the trail keeps logging. |
| Shut-down, menus, pause | Data Out stops in menus, pauses, replays, rewinds and "after finishing a race" (**Cited**, [FH6 Data Out](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation)) | The host hides the dash on a stale stream; the dash keeps its buffers so the best lap survives a pause. |

## 4. The maths

The dash has no row in "Real geometry and maths". It has timing and geometry, and its tests should assert these (all **Computed**, `python3`):

- **Distances.** Quarter mile 402.336 m; eighth mile 201.168 m; 100 km/h = 27.778 m/s; 200 km/h = 55.556 m/s; 60 mph = 26.822 m/s.
- **Crossing interpolation.** At 60 Hz a frame is 16.667 ms; at 1 g the speed changes 0.1634 m/s per frame. A timer that stops on the first frame past a target is late by up to one frame, so each timer interpolates linearly between the two samples that bracket the target: t* = t₀ + (target − x₀)(t₁ − t₀)/(x₁ − x₀). Test: samples (t 0.000 s, v 27.0) and (t 0.016667 s, v 28.0) cross 27.778 at 0.012963 s.
- **Timestamp.** `TimestampMS` is a U32 that "can overflow to 0" (FH6 Data Out): it wraps after 49.71 days, so every difference uses `wrapping_sub`.
- **Braking from 100.** At 0.8, 1.2 and 1.6 g: 3.54, 2.36 and 1.77 s; 49.2, 32.8 and 24.6 m. The real Drag Race steps braking in 10 km/h bands (1.9), so the dash can show the 100 to 0 total and the band splits.
- **Lap buffers.** Sampling the driven line every 5 m, 4,096 samples hold 20.48 km (every FH6 circuit and the Nordschleife length); at 2 m they hold 8.19 km. One buffer of (x, z, t) in f32 is 49,152 bytes; the dash needs two (current and best), fixed size, no allocation.
- **Lap closure** (brief): the line returns within 15 m of its own start and the heading agrees within 30° (cos 30° = 0.8660), after at least 500 m and 20 s so a parked car or a U-turn never closes a lap. At 250 km/h a 60 Hz frame moves 1.157 m, so a 15 m gate is crossed in about 13 frames and cannot be missed.
- **Delta by projection, not by distance.** delta = t_cur − t_ref(p), where p is the current position projected onto the reference polyline, searched in a window of ±32 samples round the last match. Distance travelled alone makes a shorter line look ahead; the projection does not. Test: on a straight reference sampled every 5 m at 50 m/s (0.1 s per sample), a car at x = 102.5 m at t = 2.10 s has t_ref = 2.05 s and delta +0.05 s.
- **Map decimation.** The brief caps the map at 240 points. A uniform stride over a 5 km lap makes 20.8 m chords: a 15 m hairpin loses 4.21 m (sagitta), a 30 m one 1.87 m; over a 10 km lap the 15 m hairpin vanishes. So decimate once at lap close with Douglas-Peucker to 240 points (fixed scratch arrays), never by stride. At 0.25 px per m (a 1,200 m wide circuit in a 300 px box) 1.87 m is 0.47 px.
- **G-meter scale.** With rings at 0.5, 1.0 and 1.5 g and the edge at 2.0 g, a 300 px meter puts the rings at r 37.5, 75 and 112.5 px. g = a ÷ 9.80665.

**Catalog correction:** the brief's Telemetry line says "The game's lap and sector fields are not decoded". Since main 60c99c9 `best_lap`, `last_lap`, `current_lap`, `current_race_time`, `lap_number` and `race_position` are decoded (offset confirmed at check C). The line should read: use the game's lap fields when they are non-zero (a circuit race), and the self-closing trail lap otherwise. There are no sector fields in the packet. Also, `normalized_driving_line` is not the driven-line map (see 5).

## 5. Telemetry mapping

Fields from `crates/fh6-core/src/telemetry.rs` and `Signals` (`crates/fh6-kit/src/cluster.rs`). "Verified" = long-verified against the golden packets; "decoded, check C" = decoded, offset confirmed at check C.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| G dot | `signals.g_lat`, `g_long` (acceleration_x, _z) | verified | ÷ 9.80665, clamp to 2.0 g, `gBall` spring. Sign so the dot shows the force on the occupant (1.3): braking moves it forward; confirm the real direction in F4. |
| G maxima | same | verified | Per-quadrant held peaks after 150 ms; reset on `car_ordinal` change or an OSD reset. |
| Vertical G (optional chip) | acceleration_y (`g_vert`) | verified | TRACK PACE logs vertical acceleration (mercedes-amg.com); a small value under the meter. |
| Slip arc | velocity_x, _z | verified | β = atan2(v_x, v_z), shown only above 3 m/s. |
| Gear and `M` | `signals.gear` | verified | `Gear::label()`; `M` always on. |
| Speed | `signals.speed`, `unit` | verified | Tabular, 0.6 hysteresis. |
| Upshift bar, rev band | `rpm`, `idle_rpm`, `max_rpm`, `shift_rpm` | verified | Per-car, per-gear thresholds, outside-in. |
| Lap time, last, best | `current_lap`, `last_lap`, `best_lap` | decoded, check C | Shown when non-zero ("0.0 if not applicable", FH6 Data Out). Else the dash's own timer from `timestamp_ms`. |
| Lap count, position | `lap_number`, `race_position` | decoded, check C | `L3`, `P2` chips, only in a race. |
| Driven line, map | `position_x`, `_z` | decoded, check C (Y-up to check) | 5 m samples into the fixed buffers; heading-up by the trail's own direction (no yaw needed); `TRAIL` until a lap closes. |
| Delta, sectors | position + timestamp vs the best lap | derived | Projection delta (section 4); three equal-distance sectors of the reference lap. |
| Lap distance | `distance_traveled` | decoded, check C | Fallback: ∫ speed dt. |
| Drag timers | `speed_ms`, `timestamp_ms` | verified | Interpolated crossings; armed when speed < 0.5 m/s. |
| Line coach | `normalized_driving_line` (−127..127) | decoded, check C | **Our reading:** the car's lateral place against the game's driving line; a small bar under the map. May read 0 when the line assist is off. |
| Brake coach | `normalized_ai_brake_difference` (−127..127) | decoded, check C | **Our reading:** the player's braking against the AI's; a two-sided bar, `go` near 0. |
| Tyre quad | `tire_temp_*` | decoded, check C (unit not stated) | The Track Race "Tire temperature" widget (1.12); calibrate per car from the session's range. |

### What the game cannot send
- **Stored circuits, start lines and track outlines** (60 tracks, 1.8). **Replacement (recommended): the self-closing trail lap**, drawn as the map and labelled `TRAIL`, which becomes `LAP` after one closed loop; in a circuit race the game's lap fields time it exactly. Second idea: shift and braking ticks stored on the trail, so the map reads as the driver's own analysis view.
- **Race navigation, braking points and cornering angles** (HUD, 1.10). **Replacement (recommended): braking points from the best lap**, where the brake first passed 0.3, shown as ticks on the map and a "BRAKE 80 m" countdown on the next approach, labelled `REF` (exact, from the driver's own lap). Second: the AI brake difference bar (decoded, check C).
- **AR ghost car on the camera feed.** **Replacement (recommended): the ghost dot** on the map where the best lap was at the same elapsed time (brief).
- **Tyre pressures, oil and transmission temperatures, aero position, suspension data** (mercedes-amg.com). **Replacement (recommended): tyre temperature quad** (decoded). Second: combined slip per wheel as a grip-use quad (decoded, check C), or suspension travel bars.
- **Cabin ambient light green or red** (1.6). **Replacement (recommended): the kit's binnacle wash leans to `go` or `warning` with the delta**, a steady ramp, alpha within the wash's 12 to 35 of 255 (scrim.rs), off with the ambient toggle. It needs a kit hook (the host draws the wash in `primary`).
- **Video, acoustic sector feedback, boost strategy, fuel and clock row.** Dropped. Fuel is decoded (check C) and may fill a thin bar if the board keeps a status row.
- **Sector definitions.** **Replacement (recommended): three equal-distance sectors** of the reference lap. Second: sectors split at the two longest braking zones.

## 6. Edge cases

| Case | The dash does |
|---|---|
| `max_rpm` 0 or tiny | Bar parks dark; timers and G still work. |
| Idle near max, 12,000+ rpm, diesel 4,500 | Thresholds follow the car (TOKENS shift fractions); nothing scales to a fixed 9,000. |
| EV (one gear, odd rpm) | Bar follows rpm fraction; the gear shows `1` or `D` as `Gear::label()` gives. |
| Reverse, neutral, gear above 10 | `R` in `warning`, `N`, raw 11+ is neutral; timers pause in reverse. |
| mph and km/h | Drag targets switch: 0 to 60 mph and 0 to 100 km/h; quarter mile in both. |
| Limiter bounce (about 50 rpm a frame) | Bar uses the 60 rpm backlash of the shared notes. |
| Lap fields zero | Own timer; the game's fields win the moment they are non-zero. |
| Lap fields jump (restart, rewind) | `current_lap` falling by more than 1 s or `lap_number` falling resets the current lap, keeps the best. |
| Free roam, no loop | Map stays `TRAIL` (last 240 samples); timer dashes. |
| Teleport (position jump > 100 m in a frame) | Ends the current lap without a result; the trail restarts (as `trail.rs` does at 100 m). |
| Huge G spike, crash | Peaks taken only after 150 ms; clamp 2.0 g on the dot. |
| Airborne | g near 0; the dot rests at centre; laps keep timing. |
| Stale stream, end of race | Host hides the dash; buffers kept. |
| Car change | Best lap reset (a lap is car-specific); G maxima reset. |
| Palette extremes, random palettes | Delta stays on fixed `go` and `warning`; `primary` may be near either, so sign and arrow carry the meaning. |
| Font swap | Lap times use tabular figures; a proportional user font falls back to fixed advance for the timing column. |
| Cockpit and hood | Hood keeps G-meter, gear, lap time and a delta bar; map dropped (brief). |
| Reduced flash | Bar breath 2 Hz; the delta swing keeps its scale move but no brightness pulse. |
| Colour-vision | Sign, arrow and the chip's position carry ahead or behind. |

## 7. Signature moments

- **Limiter.** (a) **Recommended:** only the 12-cell upshift bar strobes, the gear and G-meter stay still; the real menu's own upshift bar (1.11) is the strip. (b) The bar holds steady `shift` and the G-meter's outer ring warms in `shift` as a steady ramp; still only the bar strobes.
- **Gear change.** (a) **Recommended: the shift tick.** `HeroGear` 1.12 → 1.0, and the trail stores a tick at the shift point, so after a lap the map shows where the driver shifted, the way TRACK PACE analysis shows driving data on the circuit. (b) The G dot's longitudinal dip during the shift is held as a faint 300 ms trace, a real physical signature of the shift.
- **The delta swing** (brief, kept): at a sector or lap crossing the time freezes for 2 s (to confirm in F3), the delta enters with its sign and an arrow, and on a lap the finished lap becomes the reference line if it is faster.

## 8. What it needs from the 4K library

The pre-build made **no kit** for this dash: PREBUILD.md and `kits.rs` (PR #18 branch) list `AmgMbuxTrackPace` among the dashes that "wait for their frame grabs", and there is no `assets/clusters/amg_mbux_track_pace/prebuild/manifest.json`.

Reusable now: the shared MSDF fonts in `assets/fonts/` (Barlow Semi Condensed, Saira, Titillium Web); `antiglare_matte_grain` (computed for SimInputTrace, SimPitWall and MclarenSlimDisplay) if the board puts a screen face behind the telemetry part; Supersport's `horizon_haze` only if the board shares its tunnel, which the sibling rule argues against.

LIBRARY GAP: G-meter ring and lens, Ø300 at 4K, rest key and two G-swing keys (Blender sprite, the brief's Phase 6 asset); made after F1 and F4 fix its form.
LIBRARY GAP: dark panel material behind the telemetry part, 4096² seamless (ComfyUI per the brief, or a computed halftone if F1 shows the gen-2 dotted halftone the Supersport note found on lit surfaces); made after F1.
LIBRARY GAP: 128² blue-noise dither tile for the map line's soft edge and the wash (computed), unless the shared one already exists.

Kit item (shared code, not a library gap): a hook that lets a dash set the binnacle wash colour (for the delta lean), since `scrim::Wash` takes the palette's `primary` from the host.

## 9. Departures and open questions for the board

1. **Font:** Barlow Semi Condensed, not Saira and Titillium (the AMG family rule). Confirm against F1.
2. **Gear rank:** the brief makes the gear rank 1; the real centre content's example is the gear display (1.1), so this matches, but its size is unknown until F1.
3. **Rev band:** the brief adds a slim rev band; no source shows one on TRACK PACE. Keep only if F1 or F6 shows it; the upshift bar alone may be enough.
4. **Colourway:** does TRACK PACE follow the drive program's blue or red (F8)? If yes, the board picks blue to stay apart from Superscreen's red.
5. **Map orientation:** heading-up (brief) or north-up like a stored circuit map (F5).
6. **Telling it apart:** Supersport's G-force page also has a G target left and data right. TRACK PACE is told apart by the timing column and the map; the board should give the map real presence at rank 4.
7. **Sectors:** three equal thirds (recommended) or braking-zone splits.
8. **Free-roam laps:** a Horizon world rarely loops; consider a manual "mark start" in the OSD (a `config.extra` key) as the real system's "Start Record" (1.8).
9. **Coach bars:** keep the line and brake coach only if check C shows the two fields carry data with the assists off.

## 10. Sources

Mercedes material: [MY24 AMG C Sedan supplement](https://Mbusa.Com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20C%20Sedan%20Owners%20Manual.pdf); [MY24 AMG CLE Coupe supplement](https://mbusa.com/content/dam/mb-nafta/us/owners/manuals/2024/2024-owners-manuals/MY24_AMG%20CLE%20Coupe%20Owners%20Manual.pdf); [AMG GT Coupé press kit, Aug 2023](https://media.mercedes-benz.ch/download/9595ea6c-ddc6-465b-aaac-1d1fc4e7fc57/20230819-en-pi-mercedes-amg-gt-coupeacute.pdf); [mercedes-amg.com AMG TRACK PACE](https://www.mercedes-amg.com/en/amg-track-pace); [Mercedes online manual, AMG GT 4-Door](https://moba.i.mercedes-benz.com/baix/cars/257.3_audio_2020_b/en_GB/page/ID_87d5596c493762d8354ae365689e58e4-7f8789aee8f0bf57ac190d2b518cb50b-en-GB.html) (via the leads json).

Reviews: [PistonHeads, Ghost in the machine](https://www.pistonheads.com/news/blog/ghost-in-the-machine--ph-footnote/46434); [T3, Track Pace app](https://www.t3.com/features/i-tried-the-mercedes-amg-track-pace-app-and-it-made-me-faster-around-the-circuit); [mbpassion, on-demand](https://mbpassion.de/2021/04/amg-track-pace-nun-als-on-demand-ausstattung/); [CAR magazine](https://carmagazine.co.uk/car-news/tech/amg-track-pace-app) (paywalled; its "no purple" point rests on the earlier fetch summary, unconfirmed).

Game: [Forza Horizon 6 Data Out documentation](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation).

Repo and leads: `/mnt/project-files/dash-research/amg-trackpace-one-superscreen.json`, `amg-display-styles.json`; Superscreen and Supersport notes on their branches; PREBUILD.md and `kits.rs` on `claude/project-thread-ib67x9`; Supersport Drive `references/sources.md`.

Videos (for frames, not opened): listed in 2.1.

## Recovered category research (historical, PR #89)

Source commit: `b23a14e8d3d4bb9053d5009686cd090cbb5cefb6`, original research blob: `aa448eeb89b66c087b33ec640d4afca8845bb4e6`. The earlier category research below contains useful photographic observations, citations, calculations and prebuild evidence missing from this rewritten page. It records the earlier design only; current TASK, AGENTS, spec and later recorded review decisions govern. Earlier action items, board choices, approvals, and statements that an older section wins are not reinstated. No visual sign-off or fresh validation is implied.

````markdown
## 11. Step 1 check (orch-supercar, 2026-12-01, completed 2026-12-08)

Written by the orchestrator thread "orch-supercar" ahead of the dash thread: first pass 2026-12-01 (11.1 to 11.3), completed 2026-12-08 (11.4, 11.5, the older points re-checked, 11.6 revised against the merged Supersport, the zone table, 11.7). Labels as above: **Cited** (read 2026-12-01 or 2026-12-08, link given), **Computed**, **Our reading**. Reference files are in `D:\FH6\dashes\amg_mbux_track_pace\research\references\` with `SOURCES.md` (URL, page, licence note, sha256 per file).

**The headline finding.** The gen-2 TRACK PACE style is not a separate skeleton from Supersport on the real car. It is the same perspective tunnel (mirrored horizontal rev scales, fire walls, lit lane floor, speed at the top), with the two outer areas turned into flat panels: a **G-Force** panel on the left and a **telemetry** panel on the right, and the gear shown as a small-big-small strip on the vanishing point. The photos the Supersport note filed as "Supersport G-force page" (GT 63, GT 63 S E, GLC 63 S E) show exactly this layout, and an SL 55 owner video shows the same layout with the style label `TRACK PACE` on screen. So the catalog's rule that the two dashes never share a skeleton must be met by a deliberate departure in this dash (11.6), not by copying the real one more closely. **Update 2026-12-08:** Supersport merged on 2026-12-08 as the tunnel plus torque and power arcs, with its own correction note (its RESEARCH.md, item 8) that the G-force page photos are TRACK PACE and the outer panels belong here. The two notes now agree, and the departure rule stands.

### 11.1 Facts re-checked

| Fact (section) | Old status | New status | Source |
|---|---|---|---|
| Three parts: 1 G-meter, 2 centre display content (example: gear display), 3 telemetry (example: selected race track) (1.1) | Cited | **Cited, confirmed**; the CLE legend says "Telemetry", the C-Class legend "Telemetry display". The CLE legend is on printed p. 27 (PDF p. 29), not p. 27 of the PDF | CLE supplement PDF p. 29; C Sedan supplement PDF p. 38 (printed p. 36), both read 2026-12-01 through pdf.js |
| Menu options and the seven centre-content settings (1.2) | Cited | **Cited, confirmed** word for word (gear display, braking points, acceleration, quarter-miles, race track selected on the central display, current race, record route) | same pages |
| Maxima "shown in red in the coordinate system" (1.3) | Cited | **Cited, confirmed** in text, and now **seen**: the maxima are red numbers at the four axis ends plus a red total, with short red ticks on each axis at the peak (files 11, 12) | files 11, 12 |
| Head-up display contexts include TRACK PACE (1.10) | Cited (CLA 2022) | **Cited** again for CLE: Supersport, TRACK PACE, Minimal, Race, Standard, ECO | CLE PDF p. 30 |
| Gen-2 cluster drawn form of the G-meter, panels and type (section 1, "Not in any text source") | open | **Closed by photos** (11.3): the TRACK PACE style is the tunnel with a G-Force panel and a telemetry panel | files 01, 02, 10 to 13 |
| "Our reading": G-meter is a polar target with rings at 0.5, 1.0, 1.5 g, a red dot and red maxima (section 1) | Our reading | **Confirmed** on the TRACK PACE style itself (ring labels `0.5`, `1.0`, `1.5 g`, red dot, red maxima) | files 01, 10 to 13 |
| Whether a rev band is part of the menu (9.3) | open | **Answered: yes, the tunnel's two mirrored rev scales** (0 1 2 4 6 8, red end) are part of the real style. No separate upshift bar shows in the parked photos | files 01, 02, 11 to 13 |
| Whether the style follows the drive program's colourway (9.4, F8) | open | **Partly answered**: every TRACK PACE photo found is the blue tunnel; the C 63 track video shows the tunnel blue with orange-red walls while driving. No red Sport+ TRACK PACE frame found. Still open | files 09 to 13 |
| Telemetry panel default content | unknown | **Seen**: three rows, `Speed 0.0 km/h` (or mph), `Accelerator pedal 0 %` (US: `Gas Pedal`), `Brake pedal 0 %`; live (21 % in file 13) | files 10, 11, 13 |
| Race-track content in the telemetry panel | unknown | **Seen only in the manual figures**: a chequered-flag backdrop with the circuit outline as a thin white line, a lap-timer icon with `- -` and a distance field `- - km` (CLE); a spiral line for "record route" (C-Class) | files 01, 02 |
| How lap time and delta show in the cluster while racing (F2) | open | **Seen (Our reading of which style)**: on a C 63 S E on track the wings show `Lap 2` (small, blue-grey), the running time `0:58.7`, and the delta in a filled green rounded box `-1.1`; on lap 1 there is no box at all (no reference). Speed stays at the top, the gear is a large amber numeral. The wings also carry the BOOST strategy label, so this is TRACK PACE during a "current race"; the video does not name the style | files 04, 07 to 09; [video](https://www.youtube.com/watch?v=t4oT2V8OHJE) |
| Delta shows to a tenth (1.7) | Cited (mbpassion) | **Seen**: the cluster box shows one decimal (`-1.1`, `-0.0`); the central display shows one or two (`-1.4`, `-0.70`, `+30.08`) | files 05, 09 |
| R1 to R4 direct URLs (section 2) | listed | **Still dead** (HTML error pages), replaced by files 05 and 06 | SOURCES.md |
| The Supersport note's "G-force page" photos | filed as Supersport | **Re-filed as TRACK PACE** (Our reading, strong): identical layout to the SL 55 frame labelled TRACK PACE and to the manual's TRACK PACE figure. The Supersport thread is told through the coordinator; its note is not edited here | files 10 to 13 |
| Gear display form | "large gear" (brief) | **Seen**: three-gear strip, current gear large and white (manual) or amber (C 63 on track), neighbours small and grey, with a faint floor reflection under the big numeral (manual) | files 01, 02, 09 |

Re-checked 2026-12-08 (the points the first pass left open):

| Fact (section) | Old status | New status | Source |
|---|---|---|---|
| Press kit numbers: more than 80 values, ten times a second, 40 live parameters, up to four at once (1.5) | Cited | **Cited, confirmed**: the kit says "ten times per second" (not "a second"), "40 parameters can be displayed live", "up to four of them at the same time". The same paragraph says lap and sector times show "on the multimedia display, head-up display and in the instrument cluster", and that the head-up navigation "shows cornering angles and braking points". The kit also says MBUX has "five display styles" but does not name them | [AMG GT Coupe press kit, Aug 2023](https://media.mercedes-benz.ch/download/9595ea6c-ddc6-465b-aaac-1d1fc4e7fc57/20230819-en-pi-mercedes-amg-gt-coupeacute.pdf), "AMG TRACK PACE: data logger" paragraph, read 2026-12-08 |
| Press list of five style names (1.4) | Cited (leads json) | **Cited in part**: "five display styles" is in the press kit; the five names (Classic, Sport, Supersport, TRACK PACE, Discreet) are not in it, so the names rest on the leads json and the manual menu lists | same; C Sedan supplement pp. 32 to 36 |
| Green or red against the reference, relative sector times in driver display and HUD, ambient light (1.6) | Cited | **Cited, confirmed**: "relative sector times in both the driver display and the head-up display"; the ambient light "glows green or red". T3 confirms green ahead, red behind, 60 pre-programmed tracks, a ghost car on the MBUX display; T3 does not mention purple | [PistonHeads](https://www.pistonheads.com/news/blog/ghost-in-the-machine--ph-footnote/46434), [T3](https://www.t3.com/features/i-tried-the-mercedes-amg-track-pace-app-and-it-made-me-faster-around-the-circuit), read 2026-12-08 |
| CAR magazine "no purple" point (section 10) | unconfirmed | **Still unconfirmed**: the page returns HTTP 402 (paywall). Treat as dropped: no source read says purple, and the dash does not use it | [CAR magazine](https://carmagazine.co.uk/car-news/tech/amg-track-pace-app) |
| Timing starts by itself at the start line; "Start Record" at the chosen point; Track Race readings include **Tire temperature** and **Miniature map** (1.8) | Cited | **Cited, confirmed**: "Timekeeping begins automatically when the starting line has been crossed"; the readings list is Tire temperature and Miniature map; "Start Record" is a menu item for a new track | C Sedan supplement PDF p. 43 |
| Reference lap taken from another session (1.8) | Cited | **Our reading** (corrected 2026-12-08): p. 43 only says the stored lap times "can be analyzed and compared with other lap times"; it does not say a reference comes from another session | C Sedan supplement PDF p. 43 |
| Drag Race: acceleration, quarter mile (stops at the target or at one mile), braking (1.9) | Cited | **Cited, confirmed** for acceleration and quarter mile (one mile maximum) | C Sedan supplement PDF pp. 43 to 45 |
| Manual mode yellow `M` and upshift bar (1.11) | Cited (shared notes) | **Not found in the C Sedan supplement** (searched "upshift", "shift bar", "yellow": only warning lamps). The `M` and bar stay as the shared notes' reading from the Mercedes online manual; not re-verified here | C Sedan supplement, searched 2026-12-08 |
| **New:** the content of the cluster is set by the driver: "Setting the TRACK PACE display on the head-up display and driver's display: IC and HUD Contents, activate or deactivate the desired contents" | not in the note | **Cited**: so what the cluster shows (lap, delta, sector, gear) is a menu choice, which supports a dash that lets the driver switch the timing column on and off in the OSD | C Sedan supplement PDF p. 47 |
| **New:** ambient light "lit red or green depending on Delta Time", a switch in the TRACK PACE settings | partly (1.6) | **Cited**, manual wording | same page |
| **New:** Boost Strategy "is part of AMG TRACK PACE" (C 63 S E Performance only, drive program I) and is a steering-wheel or Track Race setting | not in the note | **Cited**. This explains files 04 to 09: the BOOST label in the wings belongs to a TRACK PACE session, so those frames are TRACK PACE in a current race (strengthens, but does not prove, that the cluster style was TRACK PACE) | C Sedan supplement PDF p. 30 |
| **New:** HUD TRACK PACE view shows a circuit graphic, bends, braking points, delta speed and absolute times | not in the note | **Cited** (secondary): page opened 2026-12-08 and says "with circuit graphic, bends, braking points, delta speed and absolute times"; no HUD photo found | [wearemotordriven, C 63 models](https://wearemotordriven.com/auto-exotica/ae-inside-lane/the-new-mercedes-amg-c-63-models/), read 2026-12-08 |
| First-generation layout with TRACK PACE in the left section (1.12) | Cited (leads json) | **Not re-opened**: the two photos are already in the Supersport references and the note does not lean on them | no change |

**Frame hunt, 2026-12-08.** Looked again for real frames of: a red (behind) delta box in the cluster, the upshift bar in this style, the red colourway, the HUD or hood view, and the driven-line map in the cluster. **Found none.** Searches return only text; mercedes-amg.com and the old mbpassion image URLs still fail (403, 404); the one new video still reached (autoX short on the SL 55 centre screen, and a Sport style short) shows neither. The maxres still of the C 63 S E video is byte-identical to file 04. No image was added (SOURCES.md, section D).

### 11.2 Reference photos

| File | What it shows |
|---|---|
| 01_manual_cle53_trackpace_menu_figure.png | Official TRACK PACE figure (CLE 53), the layout in full: G-Force panel, 2-3-4 strip in the tunnel, flag panel with circuit, lap timer `- -`, distance `- - km` |
| 02_manual_c63_trackpace_menu_figure.png | Same for the C 63 S E: G dot drawn with a line from the centre (a vector), record-route spiral on the flag panel |
| 03_manual_cle53_supersport_menu_figure_compare.png | Supersport figure of the same manual: torque and power arcs where TRACK PACE has panels |
| 04_c63se_cluster_boost_lap_delta_yt_thumb.jpg | C 63 S E on track (thumbnail): Lap 2, 1:01.4, green delta boxes, amber gear 5 |
| 05_press_central_display_live_lap_gmeter_sectors.png | Gen-2 central display live lap: green delta pill, reference time, sector rows, G-meter, white ribbon road with gold chevron |
| 06_gen1_central_display_live_lap_sectors_map.jpg | Gen-1 live lap: sector rows, mini map coloured by sector, green delta box, green-lit floor |
| 07_c63se_cluster_lap1_no_reference_yt_0044.png | Lap 1, no reference: time only, no delta box |
| 08_c63se_cluster_lap2_delta_zero_yt_0105.png | Lap 2, delta `-0.0` in green |
| 09_c63se_cluster_lap2_delta_ahead_yt_0126.png | Lap 2, delta `-1.1`, walls lit at load, amber gear |
| 10_sl55_r232_trackpace_style_parked_yt_0011.png | SL 55, style label `TRACK PACE` on screen, panels at rest |
| 11_gt63_c192_trackpace_style_gmeter_maxima_parked.jpg | GT 63, sharp and lit: red maxima, Speed / Gas Pedal / Brake Pedal |
| 12_gt63se_c192_trackpace_style_gmeter_maxima_parked.jpg | GT 63 S E, sharp and lit: larger red maxima with red ticks on the axes |
| 13_glc63se_x254_trackpace_style_brake21_parked.jpg | GLC 63 S E, sharp and lit: values at rest white, brake 21 % |

Lit and legible display photos: 05, 06, 09, 11, 12, 13 (six; the brief asks for three). Also saved on 2026-12-08, outside the references folder: `D:\FH6\dashes\amg_mbux_track_pace\research\sibling_supersport_02_mid_cruise.png`, the merged Supersport golden, for the side-by-side.

### 11.3 What the photos show

Colours are estimated from the photos (Our reading, camera and screen gamma uncertain to about ±10 % in value).

- **Panels.** Flat translucent slabs angled to follow the tunnel wall, dark navy (about `#071a33` to `#0b2547`) with a thin brighter cyan-blue top edge line (about `#2f8fe0`) and a faint horizontal rule under each label. They are not boxes with borders; only the top edge and the rules are drawn (files 11 to 13).
- **G-Force panel.** Label `G-Force` mixed case, light blue-grey (about `#8fc4ea`), centred over the target. Target: three concentric rings on a dark blue disc with a fine radial hatch (blue `#1c5fb0` lines), cross-hair with small ticks, ring labels `0.5`, `1.0`, `1.5 g` in small white italics stacked up-right on a diagonal. The dot is red (about `#ff2a2a`) with a soft glow. Axis values at the four ends: white `0.0` at rest, **red when they hold a maximum** (about `#ff4040`); the total sits under the target with a unit `g` (or `G`) in white. Red maxima ticks cross each axis at the peak (file 12: `-0.9` forward, `-1.3` left, `1.0` right, total `0.8 g`).
- **Telemetry panel.** Three rows, each a mixed-case label in light cyan (about `#8fd0f5`) over a white value with unit (`0.0 km/h`, `0 %`), separated by thin rules. Right-aligned to the panel's centre line.
- **Type.** A squarish, slightly extended sans with open apertures for labels (Our reading: the Mercedes corporate UI face; not licensed, so Barlow Semi Condensed stays, as the shared notes say). Figures in the panels are upright and regular weight; the speed at the top is a thin italic. The ring labels are italic. Gear: regular-weight upright, large.
- **Gear strip.** Current gear about 2.2 times the height of its neighbours; neighbours grey (about `#8a8f99`), current white (manual) or amber (about `#e6b422`, C 63 on track: the manual-mode colour). A faint mirrored reflection on the floor under the big numeral (file 01).
- **Delta box (in the cluster).** A rounded rectangle about 2.3:1, filled dark green (about `#1d6b32` to `#2a8a43`) with a lighter green rim, numerals light green (about `#7cf08a`), one decimal, sign always shown (`-1.1`, `-0.0`). Above it, the running lap time in white (`0:58.7`) and `Lap 2` small in blue-grey. No box on lap 1. (No red box frame found; the central display uses red `+0.7` in a red pill, file from the T3 gallery not saved.)
- **Central display language (for ideas, not for copying).** Sector rows: name small grey, time white, delta in green or red without a box; the live delta sits in a lit pill at the top centre that glows green; the road is a thick white ribbon in perspective with a gold chevron for the car; the floor below takes the delta colour (green-lit in file 06).
- **Geometry (manual figure 01, 733 px wide crop of the screen).** Panels each about 22 % of the screen width, tunnel about 50 %; G target diameter about 45 % of the panel width; gear strip centred on the vanishing point at about 42 % of the screen height; speed at the top centre.

### 11.4 Five-golden inspection (2026-12-08)

The `02_mid_cruise` golden of each benchmark in `tests/golden/images/` was opened (`Gt7HoodPro_hood_02_mid_cruise.png` for the hood), plus the merged Supersport golden for the sibling check. One line each: take / must not copy.

| Golden | Take | Must not copy |
|---|---|---|
| `LiquidGlass` | A big white gear that carries the frame, with the speed in a plain pill beside it; light under the shapes and thin rims; the unlit end of a ribbon staying visible as a dim track | The sapphire drops, refraction and bloom (this is a flat screen with no glass), and the blue ribbon with a bead (TRACK PACE's ribbon is a road, not a tach) |
| `PorscheAnalog` | A G target rendered as hardware with a lit hub and a clean ring set (its right dial); real bevel and light only where there is a material | Round chrome bezels, analogue needles and dial ticks: the real TRACK PACE parts are flat slabs with no bezel |
| `BoschDdu` | A strict tabular grid with small caps labels (`PEDALS`, `G-FORCE`, `SPEED`) over hairline rules and one accent colour; a G-force ring with its value inside; thin precise rows. This is the closest model for the telemetry rows | A framed plate with side LEDs and a hexagon-like housing: no slab (the AMG rule), and no race-logger look (the category is a production screen) |
| `RetroCyber` | Held readouts that stay dim until live (the `0.2 G` chip, the unlit segments) and a bottom label row; how a dim track shows the full range | Phosphor, scanlines, 7-segment digits and the cyan-magenta palette |
| `Gt7HoodPro` (hood) | How little a hood view needs: a centred speed and gear pair with a hairline between, a single thin rail with one dot above, and tall free space around; everything small sits at the edges | The long dark rail slab and the chrome knob buttons; its pedal bars and tyre quad (TRACK PACE's side parts are the G target and the timing column) |
| Sibling: `AmgMbuxSupersport` (merged 2026-12-08) | The same screen family: black field, thin italic speed at the top, amber gear, thin grey unit labels, a lit blue-cyan rim on the floor, light red-orange as the heat colour | The whole skeleton: the perspective tunnel, the mirrored rev scales with the red end, the fire walls, the halftone, the torque and power arcs, the rolling three-gear strip |

Our reading: the five goldens agree on three things this dash needs (a big gear, one accent, hairline rules for secondary data), and none of them shows a timing column, a delta box or a map, so those parts are TRACK PACE's own to design.

### 11.5 Reuse gate (2026-12-08)

Run with the `kit-and-prebuild-reuse-gate` skill, on `origin/main` (fetched 2026-12-08). Findings and yes/no only.

- **KPR1 yes (inventory read).** `git show origin/main:assets/clusters/amg_mbux_track_pace/prebuild/manifest.json` fails: the file does not exist on main, and there is no `assets/clusters/amg_mbux_track_pace/` at all. Nothing is prebuilt for this dash. Prebuilt kits that exist for siblings: Superscreen (`rain_streaks`, `water_beads`, `wet_asphalt_2048` masters) and Supersport (`fire_jet_band`, `fire_jet_band_flow`, `flame_front_loop`, `fuse_line`, `fuse_sparks`, `horizon_haze`, `blue_perforated_panel`). None of them fits this dash: the rain and asphalt are Superscreen's, and the fire, fuse, jet and haze items are Supersport's tunnel (the part this dash must not reuse).
- **KPR2 yes (kit and shared code that fits).**
  - `common::gball::GBall`: friction-circle G meter with rings at 0.5, 1.0 and 1.5 g, a hairline cross, the felt-force dot on the `gBall` spring, a 500 ms trail and a total-g readout (`total_centi_g`). It covers the G target; its form is a plain ring set, so the real hatched disc, the four axis values and the red maxima ticks are this dash's own drawing on top (Superscreen also draws a G widget, as the sibling check in 11.6 covers).
  - `common::signed_bar::SignedBar`, `common::shift::ShiftLights` (outside-in strip, 0 ms attack, the 10 Hz strobe on the strip only, reduced-flash breath) and `LimiterCue`: the 12-cell upshift bar.
  - `common::hero_gear::HeroGear` (gear states, change motion, `R` in `warning`), `common::speed::TabularSpeed` (hysteresis 0.6), `common::label::micro_label` and `logo_zone`.
  - `common::race::{format_fixed, draw_fixed, DataTile}`: allocation-free fixed-point numbers and framed or open value tiles with a micro-label at 28% of the value height. They fit the lap time, the best and last rows, the delta and the 4-digit power, and `format_fixed` is the way to write `1:23.4` and `+12.34` without allocating. The race alarm lamps in the same file (TC, ABS, REV, tyre) are not wanted.
  - `common::tyre_slip::TyreSlipQuad` (thermal steps from `tire_temp_*`) for the optional tyre-temperature quad (the real Track Race reading list has Tire temperature).
  - `fh6_kit::perspective` (2.5D camera) and `common::adas_road` (camera maths, kappa from yaw rate): the lap ribbon needs a perspective projection of a polyline. `AdasRoad` itself is a three-lane road scene with traffic and cannot be reused as is; its camera and the kit's perspective helper can.
  - `common::ribbon::PathRibbon` (a light ribbon along any sampled path, 129 points): a candidate for the ribbon's centre line.
  - `fh6_core::trail` (world-position breadcrumb, 120 points, restart at 100 m jump): the driven-line map's source until lap closure is built; the lap buffers of 4,096 samples are this dash's own.
  - Fields the dash needs and where they are: `FrameInput.telemetry` is the raw packet, so `current_lap`, `last_lap`, `best_lap`, `lap_number`, `distance_traveled`, `normalized_driving_line`, `normalized_ai_brake_difference` and `tire_temp_*` are reachable (`fh6_core::telemetry`). `Signals` has `g_lat`, `g_long`, `slip_deg`, `yaw_rate`, `position` but no lap fields. `Signals` has no heading, so the ribbon's heading comes from the driven direction (position difference) or the velocity.
- **KPR3 yes (host plumbing).** `housing::default_for` must be `Some(false)` (no slab); the dash reads `housing::shown` through `bezel::level_alpha` as Supersport does. `common::VirtualLight` is for a lit hardware part; this dash has none, so it is not needed. `review::sequence_frame` drives the preview motion check only.
- **KPR4 not applicable yet (no bespoke asset is planned by this note).** Recommended direction needs no Blender or ComfyUI texture: the G disc's hatch is a computed fine radial hatch, the panels are rules and slabs, and the ribbon is vector. The old LIBRARY GAPs in section 8 stand only if the board adds a rendered G lens or a screen-face material; if it does, say so first (below).
- **KPR5 yes (what not to reuse).** Supersport's `horizon_haze`, `fire_jet_band` and `blue_perforated_panel`: tunnel and wall parts (this dash drops the tunnel). Its sparks and its `Geom::wedge_row` halftone: same reason. `antiglare_matte_grain` (computed for SimInputTrace, SimPitWall and MclarenSlimDisplay, named in section 8): not on main under this dash's folder; only if the board puts a face behind the timing column.
- **KPR8, KPR9 not applicable** until a texture exists. If the board asks for a ComfyUI or Blender part, KPR8 (1:1 vetting for tiling, edges and fringes) and KPR9 (no dial, gauge or display words in the SDXL prompt) run first. The Supercar orchestrator's earlier finding on Supersport's `beauty_0` (a seam at 12 o'clock and stair-stepped rib highlights, KPR8 no) is a reason to look hard before reusing any of that set.
- **Shared-code requests (open, for the coordinator).** (1) A kit hook so a dash can set the binnacle wash colour: `scrim::Wash::from_config(cfg, color)` still takes the colour from the host (`render_loop.rs` passes `palette.primary`), so the delta lean (green or red cabin light) cannot be done from the dash. Unchanged since the 2026-11-28 pre-research; the manual's switch (ambient light lit red or green with Delta Time, 11.1) is real. (2) Lap fields on `Signals` are not needed (the raw packet is in `FrameInput`).

### 11.6 Three directions, the recommendation and the proposed zones (revised 2026-12-08)

Every direction keeps the real parts that belong to TRACK PACE alone (the G-Force panel with red maxima, the telemetry rows, the green or red delta box with sign) and drops the tunnel, ribs, mirrored rev scales and fire walls. With Supersport merged, the skeleton to stay clear of is now concrete (11.4, last row): a perspective tunnel with mirrored rev scales and fire walls, a halftone on every lit surface, torque and power arcs at the edges, a rolling three-gear strip in the middle. All float on `#000000`, red accent by default (DESIGN_BAR section 2), only the shift strip strobes.

1. **Lap ribbon (recommended, confirmed).** The centre is the driver's own reference lap as a perspective ribbon, the way the TRACK PACE app draws the road (white ribbon, gold chevron: files 05 and 06): the best lap's line projected from the car's position, so it bends before the car turns in. Left: the G-Force panel as real. Right: the timing column (lap time, delta box, best and last, three sector chips) and the driven-line map as a flat inset. Driving job: where the line goes next and whether the driver is up or down.
2. **Flag-panel map.** The manual's right part made large: the chequered-flag panel as the main right-hand instrument with the driven-line map, sectors coloured green or red, a ghost dot. Faithful to the manual, but calm and flat; short of the 2027 bar.
3. **Data-logger traces.** The app's Diagram view in the cluster: a scrolling delta and speed trace against distance in the right panel, a G dot with a short trail on the left. Strong motorsport feel, but busy at glance distance and close to the sim-racing dashes.

**Recommendation: 1, the lap ribbon, with three revisions made on 2026-12-08 now that Supersport is in view.**
- **Gear.** Draw one large gear, not the small-big-small strip. The real TRACK PACE has the strip, but Supersport now ships a rolling three-gear strip as its own signature, so the strip is the one real part this dash gives up. Log it as a deliberate change.
- **Rev cue.** The tunnel's scales are gone, so the rpm reads on the 12-cell upshift bar alone (the catalog brief's own part), steady below the limiter and the only thing that strobes. No separate rev band.
- **G target.** Superscreen also has a G widget with red rings. Keep this one apart with the real TRACK PACE form: a hatched disc with a cross-hair, the four axis values and red maxima ticks, the total `g` below, and the red dot. It sits in a panel with a top-edge line and rules, not on a round lens.
- **Honest before the first lap.** Without a closed lap there is no reference to project. The ribbon then shows the driven line behind the car as dashes and the column says `TRAIL`; the ribbon becomes `LAP` after one closed loop or when the game's `best_lap` is non-zero (lap fields: 11.5, KPR2).
- **Colour.** Red is the default accent. The real display is blue, so: structure rims, panel top-edge lines and the ribbon's lit edge take the palette `primary` (red); labels take the cool grey `secondary`; the delta uses `go` and `warning` with sign and arrow; G maxima numerals and ticks use `warning`. Our reading: red-on-red (the primary and `warning`) makes the maxima less special, so the maxima also carry a tick and a hold (position, not hue). The board must show the dash under the red palette and one other.
- **Departure on record.** The real style shares Supersport's tunnel; this dash drops it on purpose (catalog sibling rule). The handover must log it.

Sibling check (Our reading, against the merged goldens): Supersport = tunnel, mirrored scales, fire walls, arcs, gear strip; TRACK PACE = flat panels either side of a white road ribbon, a delta box, a hatched G target. At thumbnail size the ribbon (a bright thin trapezoid on black) cannot be mistaken for Supersport's wide blue-lit tunnel.

#### Proposed zone table (for the board; not final until the Penpot board)

Local 4K px from the anchor, x right, y down, so absolute = anchor + local. **Cockpit:** envelope 1440 × 560 from (1200, 1515), anchor (1920, 1835): local x −720..+720, y −320..+240. **Hood:** envelope 1760 × 400 from (1040, 1540), anchor (1920, 1760): local x −880..+880, y −220..+180. Sizes are width × height; "cap" is the cap-height of the text. Computed from the catalog brief's own numbers (bar 760 × 30, gear cap 200 in its first layout, cap 96 for speed) scaled to leave the ribbon room; 0.6 em per tabular digit.

Cockpit view:

| Part | Rank | Position (centre, local) | Size | Notes |
|---|---|---|---|---|
| Upshift bar, 12 cells | 1 (shift cue) | (0, −300) | 760 × 24 | Outside-in; the only strobe; steady below the limiter |
| Gear numeral + `M` tag | 1 | (0, −205); `M` at (+100, −265) | cap 150 | One numeral; `R` in `warning`; `N` dim |
| Speed, tabular, unit under it | 2 | (0, −105) | cap 64, 3 cells = 115 px wide | Thin italic, as the real speed |
| Lap ribbon (perspective) | 3 | centre (0, +80); horizon y −60, chevron at y +195 | 80 wide at the horizon, 520 wide at y +235; height 295 | Reference line; thin lit edge; gold or `accent` chevron |
| Delta box | 3 | (+560, −185) | 240 × 84 (x +440..+680) | 5 characters at cap 56 are 168 px, plus a 30 px arrow and 20 px padding = 218 px, so it fits with 22 px spare; sign always shown |
| Lap time + `Lap n` | 3 | right-aligned at x +680, baseline y −235; `Lap n` at y −285 | cap 64 for `1:23.4` (6 characters, 230 px); label cap 22 | Dashes `--:--.-` until timing starts |
| Best and Last rows | 4 | x +350..+680, y −75 and −35 | cap 28 | `Best 1:21.7` |
| Sector chips (3) | 4 | y +5..+45, x +350..+680 | 3 × 104 × 40, gap 14 | Equal-distance thirds, green or red with a sign |
| Driven-line map | 4 | x +360..+680, y +70..+220 | 320 × 150 | `TRAIL` or `LAP`; at most 240 points; start mark, ghost dot |
| G-Force panel and target | 4 | target centre (−545, −35) | Ø270 (rings r 34, 68, 101 at 0.5, 1.0, 1.5 g; edge 2.0 g = 135 px); panel x −690..−400 | Axis values (four) at the ends, red when a maximum; total `g` under at y +150 |
| `G-Force` label | 5 | (−545, −200) | cap 22 | Mixed case |
| Power row (4-digit) | 4 | x −690..−400, y +185..+225 | cap 30 | `Power 1,020 hp`: label 90, value 4 digits 72, unit 50 = 212 px of 290 |
| Accelerator and Brake rows | 4 | under the power row or at the panel's foot | two thin bars 140 × 8 | The real panel's Gas Pedal and Brake Pedal, as bars with the percent |
| Logo zone | 5 | (0, +225) | crest 96 or wordmark 220 × 44 (rule: shows the car's brand or the custom name) | Under the ribbon's foot |

Hood view (map dropped; centre column plus two edge groups):

| Part | Rank | Position (centre, local) | Size | Notes |
|---|---|---|---|---|
| Upshift bar, 12 cells | 1 | (0, −205) | 640 × 20 | Same behaviour |
| Gear + `M` | 1 | (0, −125); `M` at (+85, −170) | cap 110 | |
| Speed | 2 | (0, −35) | cap 56 | |
| Delta bar | 3 | (0, +45) | 520 × 28, grows from the centre, `go` right of the centre line is faster | With the sign and arrow in text at cap 36 at its end |
| Lap time | 3 | right-aligned at x +800, baseline y −60 | cap 52 (`1:23.4` = 187 px) | Delta text box 200 × 70 at x +600..+800, y −40..+30 |
| Best row | 4 | x +600..+800, y +60 | cap 26 | |
| Short ribbon (optional) | 4 | x −200..+200, y +90..+170 | 80 tall | Only if the board keeps it |
| G target | 4 | (−700, −30) | Ø200 (rings r 25, 50, 75); total under at y +100 | |
| Power row | 4 | x −800..−600, y +125..+160 | cap 26 | `1,020` is 4 digits at 0.6 em = 94 px |
| Logo zone | 5 | (+720, +150) | wordmark 180 × 36 | |

Computed checks: the cockpit's right column is 330 px wide (x +350..+680), inside the 720 half-width with 40 px to the edge; a 4-digit power value never exceeds 94 px at the hood's cap 26 and 72 px at the cockpit's cap 30; the 5-character delta needs 218 px and has 240; the lap `1:23.4` needs 230 px and has 330. For a 4-digit `1:00:00.0` style value (over an hour) the column falls back to `59:59.9`; a longer lap shows dashes. Glance rank: gear and speed read first, the delta box second; the side parts stay at rank 4 luminance with no bloom (catalog risk line).

### 11.7 What the build thread can skip, and what is still open (2026-12-08)

Done here, skip it:
- The whole frame hunt for the gen-2 TRACK PACE layout at rest (F1), the G-meter form with its maxima (F4) and the track panel in the manual figures (F5): files 01, 02 and 10 to 13. Proving the G target, the telemetry rows, the gear strip and the delta box form: 11.3.
- Downloading and hashing the reference files: 13 images with `SOURCES.md`; a second hunt on 2026-12-08 found nothing new (11.1, SOURCES.md D).
- Re-checking the feature inventory (1.1 to 1.10) against the sources: all re-read; the press kit and the C Sedan supplement are confirmed word for word (11.1). Only the yellow `M` and upshift bar (1.11) and the first-generation photos (1.12) rest on earlier notes.
- The five-golden inspection (11.4) and the reuse gate KPR1 to KPR5 (11.5): done; the build thread re-runs them only if the board changes the direction. The sibling table against Supersport is in 11.6.
- The catalog's lap-field correction and the packet mapping: section 4 and 5 stand (the fields are decoded; `FrameInput.telemetry` carries them).
- The direction: 11.6 recommends the lap ribbon with the zone table above. The thread can start at the Penpot board from it.

Still open, with why:
- **A real frame of the delta box in red, the upshift bar in this style, the red colourway, the HUD or hood view and the driven-line map in the cluster.** Not found in text or still images; the manual figures show the map only as a thin outline on a flag panel. The board draws these from the rules (11.6) and labels them Our reading. A drive capture or an owner video with the style label visible would close it.
- **The style name on the racing frames (files 04 to 09).** The BOOST label is TRACK PACE's (manual p. 30), which makes TRACK PACE very likely, but no frame shows the style label while racing.
- **The yellow `M` and the upshift bar in the TRACK PACE style (1.11).** Not in the C Sedan supplement text; carried from the shared notes.
- **Timing: freeze length at a sector or lap crossing (F3), the switch into the style (F9), the green and red cabin light's speed (F11).** No source gives durations; proposals tied to house springs stay (section 3).
- **Check C on the real game:** the lap fields, position, `distance_traveled`, the tyre temperature unit and the two coach fields (`normalized_driving_line`, `normalized_ai_brake_difference`) are decoded but not verified against the real game (97% rule). The dash's lap timer and map must not ship on them untested, and the handover says so.
- **The delta-lean wash hook** (11.5): needs the coordinator's shared code change, or the lean is dropped and the delta box carries the meaning.
- **Colour:** red default against the real blue, and the maxima's red against a red primary (11.6): the board decides with both palettes shown.
- **Telling the Supersport side:** done on their side (their RESEARCH.md item 8 and the handover's orchestrator finding 6 record that the G-force page photos are TRACK PACE). Nothing is left to send.
- **Departure on record:** the dash gives up the real tunnel and the three-gear strip on purpose; the handover logs both as deliberate changes (catalog sibling rule versus "recreation").

### 11.9 Citation check (2026-12-08)

Every row labelled Cited in 11.1 was re-opened: the press kit PDF, PistonHeads, T3 and wearemotordriven pages, and the two MBUSA manual PDFs (text extracted, pages found by search: CLE pp. 29 and 30; C Sedan pp. 30, 38, 43, 45, 47).

- Row "Reference lap from another session (1.8)": was Cited, now Our reading. The manual (p. 43) says only that stored lap times can be compared with other lap times.
- Row "Press kit numbers (1.5)": still Cited, wording fixed: the kit says "ten times per second", not "a second"; "word for word" dropped.
- Row "HUD TRACK PACE view": still Cited (secondary); the page was opened this time, no longer "via search result".
- Row "Press list of five style names" stays "Cited in part" as written; "five display styles" is in the kit at the MBUX paragraph, the names are not.
- Not changed: the CAR magazine row (unconfirmed, paywall), the yellow `M` row (not found) and the first-generation row (not re-opened) already carry no Cited label. T3 does not mention purple (page text was cut off, so not proven absent).

Count: 12 Cited rows confirmed as written (or with the wording fix), 1 relabelled. Reference images: all 13 files exist and every sha256 in SOURCES.md matches; none missing, nothing changed in SOURCES.md.
````
