# F35HelmetHmd: research note

Build #28, catalog row 18, category Sci-Fi, Target `recreation`, family ADAS & HUD (pattern-setter `TeslaAdas`), views cockpit and hood. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 from the page linked. **Computed** means worked out here with `python3 -I` from cited or brief values; the inputs and outputs are given so step 1 can re-run them. **Our reading** is a conclusion drawn for this dash, open to the direction check. Only public, unclassified material was used: maker pages, the program office page, press, public-domain US Navy training manuals and NASA/USAF research reports. Nothing here describes weapons or sensor modes beyond what those pages print, and the dash draws only generic HUD conventions (the brief's own rule).

## 1. The real display

**What this dash recreates: the "virtual HUD" page of the F-35 Gen III Helmet Mounted Display System (Collins Aerospace and Elbit Systems), as the pilot sees it when looking forward.** The F-35 has no physical HUD; the helmet draws HUD symbology on the visor, and when the pilot looks forward a fixed "virtual HUD" snaps into place ahead of the nose.

| # | Feature | Label and source |
|---|---|---|
| R1 | **No HUD glass at all.** "The F-35 is the first modern fighter to use an HMD to the exclusion of a HUD." The HMD projects "two identical images onto the visor, one for each eye, focused at infinity", carrying "HUD vector symbology as well as sensor video". | Cited, [F-35 JPO, HMDS](https://www.jsf.mil/hmds) |
| R2 | **Field of view 30 by 40 degrees, binocular, 100 percent overlap**; the HUD, the HMD and visor-projected night vision are "fully integrated". The engineering helmet of 2007 had 30 by 50 degrees before the continuous visor. | Cited, [Collins Aerospace product page](https://www.collinsaerospace.com/what-we-do/Military-And-Defense/Displays-And-Controls/Airborne/Helmet-Mounted-Displays/F-35-Gen-Iii-Helmet-Mounted-Display-System); [FlightGlobal, 17 Apr 2007](https://www.flightglobal.com/fixed-wing/2007/04/f-35-takes-off-with-helmet-display/) |
| R3 | **The virtual HUD is world-fixed ahead of the nose.** It "snaps into place digitally when the pilot looks forward" and "snaps over to the right as the pilot turns their head". | Cited, [TWZ, SRVL video, 2019](https://www.twz.com/29569/check-out-this-f-35-helmet-display-video-of-a-rolling-landing-on-the-hms-queen-elizabeth); [TWZ, Navy test videos, 2020](https://www.twz.com/12297/navy-presents-new-f-35-helmet-display-videos-and-flight-test-dangers) |
| R4 | **Layout of the primary flight page.** On Lockheed's published simulated view: airspeed (625 kt) "displayed in a rectangle on the left", groundspeed "GS 786" just below it, an attitude indicator (pitch and roll against the horizon) in the centre, a heading scale at top centre (279 to 290), altitude "14,000" in a rectangle on the right. "The F-35 helmet-display layout and symbols are similar to those of F-22 and F-16 head-up displays." | Cited, [Air & Space, "Super Helmet", Sept 2017, gallery image 1 of 4](https://www.smithsonianmag.com/air-space-magazine/super-helmet-180964342/) |
| R5 | **Boxes, not tapes.** R4 describes boxed digital airspeed and altitude, as in the F/A-18 and T-45 HUDs ("KIAS and barometric altitude digital data boxes"); the F-16 HUD has moving tapes. No public source read shows a moving tape on the F-35 virtual HUD. | Cited for the T-45, [NAVAIR P-1259 p. 9-4](https://navyflightmanuals.tpub.com/P-1259/Velocity-Vector-Relationship-To-Aircraft-Waterline-141.htm); **for the F-35 confirmed 2026-12-01** on the Air & Space simulated view itself (both readouts are boxes, no tape; section 11.2) |
| R6 | **Flight path marker with an on-speed bracket and an acceleration caret.** "Like a classic HUD, the HMD shows the pilot a flight path marker (or velocity vector), with a bracket to indicate if the aircraft is 'on speed'... a caret moves up or down in reference to the flight path marker to give an acceleration-deceleration cue." | Cited, F. Colucci, "Tailored to Trap", Avionics (Aviation Today), 1 Dec 2012, quoted on [F-16.net forum](https://www.f-16.net/forum/viewtopic.php?p=241959) (re-read 2026-12-01; the Aviation Today original now redirects to satellitetoday.com and 404s). The caret is visible on the Air & Space simulated view, a `>` on the FPM's left wing |
| R7 | **Monochrome green.** The visor shows two "green spots" (the exit pupils); the LCD display shows a "green glow" in low light because its backlight lights the whole frame; OLED displays "avoid this effect by only illuminating the active pixels". The glow was too bright "even when set on the lowest level". OLED helmets went to the Navy and Marine Corps from 2020. | Cited, [Code One, "Lightning Sight", 2009](https://www.codeonemagazine.com/u2_article.html?item_id=12); [Penn State EOC, OLED HMD (quotes GAO-18-321)](https://eoc.psu.edu/project/oled-helmet-mounted-display-improves-performance-and-cost-for-f-35/); [Air Force Times, 8 Dec 2021](https://www.militarytimes.com/news/your-military/2021/12/08/f-35-helmets-that-fix-green-glow-are-on-their-way-but-not-to-the-air-force/) |
| R8 | **Stability matters.** Program issues in 2012 included "jitter" (lack of stability of the displayed symbology), latency and alignment, since mitigated. | Cited, Senate testimony of 24 Apr 2013, quoted on [F-16.net forum](https://www.f-16.net/forum/viewtopic.php?p=241959) |
| R9 | **Why green.** HUDs "typically use green light for their display symbology because the human eye is most sensitive to these wavelengths"; symbology is collimated and conformal (1:1 with the world). | Cited, [Radiant Vision Systems, "Quality Considerations for Aviation HUDs", 2018](https://www.radiantvisionsystems.com/blog/quality-considerations-aviation-head-displays-huds) |
| R10 | **Contents named by the maker side:** airspeed, altitude, rate of climb and weapon aiming, plus alerts. The helmet also overlays DAS infrared video and night-vision camera video under the symbology. | Cited, Code One (R7); JPO (R1) |

**Generic HUD conventions the F-35 page shares (public standards and manuals):**

| # | Convention | Label and source |
|---|---|---|
| C1 | **Pitch ladder:** positive pitch solid, negative pitch dashed; rungs "become more acute as pitch angle increases, and they always point at the horizon"; the horizon is "a larger, unlabeled bar". | Cited, [NAVAIR P-1259 p. 4-4 and 4-5](https://navyflightmanuals.tpub.com/P-1259/Hud-Navigation-Symbology-85.htm) |
| C2 | Ladder variants tested by USAF/NASA: tapered, straight or bent ("V", each rung rotated by half its angle); labels "slightly above and inboard from the end"; minus signs below the horizon; 5 degree spacing (10 degrees beyond ±30 in compressed ladders). The climb-dive marker is "a winged and tailed circle". | Cited, [NASA TM-4665, TRISTAR I, Newman et al., 1995](https://ntrs.nasa.gov/api/citations/19950017610/downloads/19950017610.pdf) |
| C3 | **Velocity vector limits:** T-45 limits it to ±7 degrees laterally and +3/−11 degrees vertically; beyond the limit it is caged and a "ghost velocity vector" shows the true path; it "will flash when display limits are exceeded". It is deflected "for drift and/or side-slip". | Cited, NAVAIR P-1259 p. 4-4 and 9-4 |
| C4 | **Heading scale:** a moving 30 degree wide scale with digits every 10 degrees; turning right moves it right to left. Bank scale marks 0, 5, 15, 30, 45 degrees. | Cited, [NAVAIR P-1259 p. 4-5](https://navyflightmanuals.tpub.com/P-1259/Bank-Scale-And-Pointer-86.htm) |
| C5 | **Digit steps:** airspeed in 1 kt steps; barometric altitude in 20 ft steps; vertical speed in 10 ft/min steps. | Cited, [NAVAIR P-1259 p. 4-5 and 4-6](https://navyflightmanuals.tpub.com/P-1259/Vertical-Speed-87.htm) |
| C6 | **F-16 practice (simulator documentation, a lead only):** current G at upper left, maximum G latched on the left and reset by the pilot, scales switchable off leaving digital readouts, heading scale moves below the speed and altitude scales once the gear is up. | Our reading of the open-source FlightGear F-16 manual, [NikolaiVChr/f16 wiki, HUD](https://github.com/NikolaiVChr/f16/wiki/HUD); unconfirmed against a real -1 manual |
| C7 | MIL-STD-1787 sets "symbol geometry, font, recommended dimensions, and mechanizations" for USAF displays, and leaves out colour, brightness and the dynamic behaviour. Its dimensions were not readable for free (shop pages only, DTIC was under maintenance). **Replaced 2026-12-01 by the public handbook:** HUD line width 1 mrad has "been used for HUDs with good results"; one HUD required stroke width "between 0.12 and 0.2 times the symbol height"; "line widths from 0.5 to 1.5 mr are visually acceptable"; the large font for airspeed, altitude and heading is 24 arcmin ("007 criteria"), 22 arcmin the minimum for characters that move or rotate; monochrome displays were green because the P-43 phosphor is efficient, the eye is most sensitive to green, and narrow filters reject sunlight. | Cited, [MIL-HDBK-87213A (USAF), 8 Feb 2005, Distribution A](https://everyspec.com/MIL-HDBK/MIL-HDBK-9000-and-Up/MIL-HDBK-87213A_21776/), 3.2.1.2.3 and the font guidance; MIL-STD-1787 itself still unread (DTIC 403, retail only) |
| C8 | **Typeface:** B612 was designed 2010 to 2012 for Airbus cockpit screens (Intactile DESIGN with ENAC and Université de Toulouse III) and opened in 2017. It is a civil cockpit face, not the F-35's stroke font, whose face is not public. | Cited, [Google Fonts, B612 Mono](https://fonts.google.com/specimen/B612+Mono/about) |

**Our reading:** the recognisable F-35 page is sparse: two boxed numbers at the sides, a heading scale on top, a winged flight path marker over a thin ladder in the middle, all in one green on nothing. That matches the brief, with one correction: the brief's left speed tape and right rpm tape are F-16 conventions, and the F-35 page shows boxes (R4, R5). The better real target is unchanged; the recreation should lead with the boxes (section 9, D1).

## 2. Reference photos

All Wikimedia files are US federal government works (public domain). Press images are listed by page for the PC to fetch and are used as reference only, never shipped.

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | The F-35 HMDS helmet, visor and optics (USMC) | https://upload.wikimedia.org/wikipedia/commons/9/9b/F-35_Helmet_Mounted_Display_System.jpg | [Commons](https://commons.wikimedia.org/wiki/File:F-35_Helmet_Mounted_Display_System.jpg) |
| 2 | Small crop of the same helmet | https://upload.wikimedia.org/wikipedia/commons/0/0c/F-35_HMDS.jpg | Commons, same category |
| 3 | Lockheed simulated pilot's view: airspeed box left, GS below, attitude centre, heading top, altitude box right (R4) | not known; gallery image 1 of 4 | [Air & Space, "Super Helmet"](https://www.smithsonianmag.com/air-space-magazine/super-helmet-180964342/) |
| 4 | Real HMD video, F-35B rolling landing, virtual HUD and STOVL symbology | embedded video | [TWZ 29569](https://www.twz.com/29569/check-out-this-f-35-helmet-display-video-of-a-rolling-landing-on-the-hms-queen-elizabeth) |
| 5 | Real HMD night video and GIFs, virtual HUD snapping with head turns, monochrome night picture | embedded GIFs and the Flight Test Safety Committee video | [TWZ 12297](https://www.twz.com/12297/navy-presents-new-f-35-helmet-display-videos-and-flight-test-dangers) |
| 6 | A-7E HUD symbology drawing, labelled (US Navy, 1975): the classic ladder, FPM and readouts | https://upload.wikimedia.org/wikipedia/commons/b/ba/Heads_up_display_symbology.png | [Commons](https://commons.wikimedia.org/wiki/File:Heads_up_display_symbology.png) |
| 7 | F/A-18 HUD gun symbology photo: boxed airspeed and altitude, stroke weight | https://upload.wikimedia.org/wikipedia/commons/a/ae/F-18_HUD_gun_symbology.jpeg | Commons, Category Head-up displays in aircraft |
| 8 | F-15E LANTIRN: green stroke symbology over infrared video (the nearest public analogue to HMD over DAS) | https://upload.wikimedia.org/wikipedia/commons/3/3a/F-15E_LANTIRN_IR_HUD_image.jpg | Commons, same category |
| 9 | F-14A in an F/A-18 HUD, 1988: green glow on a real combiner, line widths against the sky | https://upload.wikimedia.org/wikipedia/commons/1/17/F-14A_Tomcat_in_head-up_display_c1988.jpg | Commons, same category |
| 10 | Eurofighter HUD during evasive manoeuvres: rolled ladder | https://upload.wikimedia.org/wikipedia/commons/e/eb/Eurofighter_HUD_Evasive_maneuvers.jpg | Commons, same category |
| 11 | F/A-18C pilot behind the HUD combiner, carrier deck | https://upload.wikimedia.org/wikipedia/commons/7/7a/US_Navy_030528-N-0295M-007_A_pilot_looks_through_his_Heads-Up_Display_%28HUD%29_while_sitting_in_his_F-A-18C_Hornet_aboard_the_aircraft_carrier_USS_Constellation_%28CV_64%29.jpg | Commons, same category |
| 12 | Declassified F-16 HUD video of an Auto-GCAS recovery: how the ladder, FPM and readouts move in a steep dive and roll-out (motion reference) | https://upload.wikimedia.org/wikipedia/commons/5/52/Auto-GCAS_Saves_Unconscious_F-16_Pilot%E2%80%94Declassified_USAF_Footage.webm | Commons, same category |
| 13 | NASA TM-4665 figures 7 to 9: climb-dive marker and the tapered, straight and bent ladder variants | PDF figures 7, 8, 9 | [NTRS 19950017610](https://ntrs.nasa.gov/api/citations/19950017610/downloads/19950017610.pdf) |
| 14 | B612 Mono specimen | specimen page | [Google Fonts](https://fonts.google.com/specimen/B612+Mono/about) |

Drive `references` folder: [f35_helmet_hmd/references](https://drive.google.com/drive/folders/1dm7hCqjKcMTlh98BuBOBtl-_U7sQOW93), with `SOURCES.md` listing every item above. No image bytes were saved by the cloud research; the PC fetches the URLs.

## 3. How the real thing behaves, with motion notes

| State | Real behaviour | Dash motion (Our reading) |
|---|---|---|
| Start-up | Not documented publicly. The symbology appears once the helmet is aligned; the magnetic tracker needs no pre-flight alignment (Code One). | No show: the tokens want every readout live from frame 1 and the dash rebuilds on view changes. At most a 120 ms fade-in of the stroke layer. |
| Idle, parked | Readouts static, FPM hidden or at boresight at zero speed (an aircraft at rest has no velocity vector). | FPM hidden below 5 m/s (brief), boresight and ladder drawn, speed box `0`. Nothing moves. |
| Cruise | Ladder and horizon conformal and stable (R8: jitter was a defect); heading scale slides right to left in a right turn (C4). | Springs on roll and pitch, critically damped; heading tape at 20 px per degree (Computed: a 30 degree window across 600 px). |
| Pull to the limiter | Aircraft equivalent: the acceleration caret climbs above the FPM wing (R6). | Lock line fills outside-in; an acceleration caret beside the FPM wing moves with longitudinal G. |
| Limiter / shift | No aircraft equivalent; a HUD flashes a symbol only at a limit (C3, the bank pointer flashes past 47.5 degrees). | Only the lock line and the box's 4 px top bar strobe 10 Hz, 50% duty (house rule); everything else steady. |
| Gear change | None. | Brackets open and the gear digit cuts (section 7). |
| Braking | Caret drops below the wing (R6). | Caret below the wing, length by deceleration; no colour change (one hue). |
| Drift, lateral G | FPM deflected by drift and sideslip, limited and caged at the field edge with a ghost (C3). | FPM slides by β at 14 px per degree with a 1 px leash; at the window edge it cages and a dashed ghost marks the true β (section 9, D3). |
| Reverse, neutral | None. | `R` or `N` in the gear brackets; in reverse the FPM is hidden (velocity points backwards, the marker would leave the window). |
| Airborne | Ladder pitches with the jet. | Ladder and FPM follow the measured pitch and v_y; G box shows near 0 G. |
| Shut-down | Display off with the helmet. | Host hides the dash on a stale stream (AGENTS directive 9). |

No public source gives symbol animation timings; every timing above is ours and the step-1 thread can measure frame steps in reference 4, 5 and 12.

## 4. The maths

The dash has no row in "Real geometry and maths". The mappings are kinematics only, and the values the unit tests can assert are in section 5 (Computed).

One check of the brief against itself (**Computed**): the brief clamps the FPM at ±35 degrees of β at 14 px per degree, which is ±490 px, but its attitude window is 560 px wide (±280 px). The marker would leave the window at β = 20 degrees. Either the clamp becomes ±20 degrees, or the marker cages at the window edge (the real HUD's own answer, C3). The family spec carries the same ±35 degree figure. This is not a maths-row error; it goes to the board as D3 and the lead may want the brief and family spec to say which.

## 5. Telemetry mapping

Raw fields come from `FrameInput.telemetry` (`FH6TelemetryData`); smoothed ones from `Signals`.

| Visual part | Input | State | Transform |
|---|---|---|---|
| Lock line, 12 dashes | `rpm`, `max_rpm`, shift rpm | verified | per-car, per-gear thresholds; outside-in fill |
| Gear in brackets | `gear` | verified | `Gear::from_raw`; R, N, 1 to 10 |
| Speed box (left, rank 2) | `speed` | verified | display unit from `AppConfig`; integer changes only when the difference is 0.6 or more (TOKENS) |
| Line under the speed box (the "GS" slot) | `g_lat`, `g_long` | verified | `G 1.2` = √(g_lat² + g_long²) to one decimal; session max-G latch beside it |
| rpm box (right, the altitude slot) | `rpm` | verified | digits in 50 rpm steps with 100 rpm hysteresis (Our reading, after C5's quantised altitude) |
| Line under the rpm box | `position` y | decoded, offset confirmed at check C | `ALT 312` in m or ft; MODEL-free, it is the game's world height. Fallback: hide |
| Pitch ladder offset | `orientation` pitch minus a 2 s baseline | decoded, offset confirmed at check C | ×4, 56 px per real degree (Computed: 14 × 4); fallback: ladder fixed at the horizon |
| Ladder rotation | `orientation` roll | decoded, offset confirmed at check C | ×2, sprung; fallback: level |
| FPM lateral | local `velocity` x, z | decoded; magnitudes checked on the synthetic goldens, **sign and frame unverified** (section 11.5) | β = atan2(v_x, v_z); 14 px per degree. Computed: (5, 20) m/s gives 14.04 degrees, 196.5 px; (−3, 25) gives −6.84 degrees, −95.8 px; (10, 10) gives 45 degrees, caged |
| FPM vertical | local `velocity` y, z | decoded; **v_y is 0 in all 20 goldens**, so untested (section 11.5) | atan2(v_y, v_z) ×4 at 14 px per degree; Computed: (0.5, 30) gives 0.955 degrees, 53.5 px |
| Acceleration caret | `g_long` | verified | caret offset from the FPM wing, 40 px per G (Our reading), clamped ±1.5 G |
| On-speed bracket, as on-shift bracket | `rpm`, shift rpm | verified | the F-35 bracket for "on speed" (R6) becomes a bracket on the rpm box that closes at the shift rpm |
| Heading tape (shy) | `orientation` yaw | decoded, offset confirmed at check C | heading = yaw in degrees mod 360 (Computed: π/2 gives 90.0; sign to confirm at check C); fallback: integrate `yaw_rate` from the timestamp, relative heading only |
| Lap clock, bottom right | `race_progress` current_lap | decoded, offset confirmed at check C | m:ss.t; fallback: a session timer from the timestamp |
| Brake caret weight | `brake` | verified | caret thickens 2 to 3 px with brake |

**What the game cannot send** (only what is truly absent from the 88 fields), each with replacement ideas; the recommended one is marked.

| Real part | Replacement idea |
|---|---|
| Targeting: diamonds for possible targets, circles for designated ones (R4), weapon aiming (R10) | **A. Recommended: a "steering diamond" on the racing line**, from `driving_line` (normalised driving line, decoded, offset confirmed at check C): a small diamond above the horizon that slides left or right by the car's offset from the game's line and closes into a circle when the car sits on it. It is a real reading, drawn in target grammar. B. A brake cue chevron from `normalized_ai_brake_difference` (same check). |
| DAS infrared and night-vision video under the symbology (R1, R10) | **A. Recommended: a conformal horizon line across the whole width**, beyond the attitude window, at alpha 40, carrying ground-stabilised ticks that stream toward the boresight with speed (speed and yaw rate only): the "see-through" world as strokes, still at rest. B. The shared `horizon_haze` band (section 8) below the horizon at a few percent luminance, the TJX cloud-and-horizon idea, only in the hood view. |
| Mach and angle of attack | **A. Recommended: a "car AoA" readout,** α = pitch-free angle between body and velocity, atan2(v_y, v_z) in tenths of a degree, as a small `α 0.4` under the FPM; verified fields. B. Drop. |
| Vertical speed, barometric and radar altitude | **A. Recommended:** world height from `position` y (above) and its rate as a climb caret on the rpm box (decoded). B. Drop the radar altitude; the game has no terrain height. |
| Groundspeed, wind | The speed box already shows ground speed; the "GS" line holds G (above). |
| Waypoint steering, time-to-go, datalink tracks, bullseye | **A. Recommended: lap data in the same grammar:** `LAP 3  P2` (lap number and race position, decoded) where the steerpoint text sits; hidden outside races. B. Distance travelled in km or mi. |
| Fuel and bingo | `fuel` is decoded (check C): **A. Recommended:** a shy `FUEL` cue at 10% and below, steady, never blinking (the real one blinks; house rule). B. Drop. |
| Warnings (FLY UP, LIMIT, master caution) | **A. Recommended:** a steady boxed `LIMIT` cue when the rpm sits on the limiter, in the shift colour, beside the steady `SHIFT` cue. B. `SPLASH` for 600 ms on a smashable hit (`smashable`, decoded), event only. |

## 6. Edge cases

- **max_rpm 0 or tiny:** `Signals` clamps it to 1; the lock line and rpm box hide below 1,000 rpm of range, the gear and speed stay.
- **Idle near max:** thresholds start from idle; if max minus idle is under 1,000 rpm the lock line fills on rpm fraction only.
- **12,000 rpm and above:** rpm box needs five digits in a fixed cell; 50 rpm steps still read. **Diesel 4,500:** fine.
- **EV (single gear, odd rpm):** gear `1` steady; lock line still follows rpm; if `cylinders` is 0 the shift cue still works from rpm.
- **Reverse:** FPM hidden, β not shown; gear `R`. **Neutral:** `N`, FPM still live (coasting).
- **Gear above 10:** two digits fit the brackets at cap 170 (Saira Condensed is narrow).
- **mph and km/h, hp and kW:** speed unit from `AppConfig`; altitude follows the speed unit (m or ft); power is not shown.
- **Limiter bounce of about 50 rpm a frame:** rpm box hysteresis of 100 rpm; lock-line dash edges use 2% hysteresis.
- **Spikes and crashes (huge G):** G readout clamps at 9.9 with a 150 ms median; the max-G latch ignores samples that jump more than 3 G in one frame (Our reading).
- **Airborne:** v_y large, FPM vertical cages at the window edge; ladder follows pitch; nothing flashes.
- **Stale or paused stream:** the host hides the dash.
- **Palette extremes and random palettes:** the stroke hue is the text-safe primary lifted to OKLCH L ≥ 0.80. Computed: `#3CFF7A` has OKLCH L 0.879, C 0.232, h 148.8, and 15.8:1 on black (9.1:1 at alpha 140); a darker green such as `#20C040` (L 0.706) fails the brief's L floor and must be lifted.
- **Font swap:** the user font replaces `display` (gear); the `aviation` role (B612 Mono) carries the boxes and stays a fixed-cell mono so digits never shift.
- **Cockpit and hood:** hood moves the boxes to ±560 and shrinks the attitude window to 760 × 150 (brief); at 150 px tall only ±1 rung fits (Computed: 56 px per degree).
- **Reduced-flash mode:** lock line breathes at 2 Hz; the `LIMIT` cue stays steady.
- **Colour-only cues and colour vision:** the display is one hue by design, so every state already has a shape: brackets closed or open, caret above or below, dashes filled or empty, a boxed word.

## 7. Signature moments

**Shift and limiter.**
- **A. Recommended (the brief's, kept):** the lock line fills outside-in; at the shift rpm the four corner brackets snap into a closed box round the gear (80 ms, ease-out) and a boxed `SHIFT` lights steady above it; at the limiter only the lock line and the box's 4 px top bar strobe 10 Hz. Grounded in R6: the F-35's own on-speed bracket is a bracket that closes on a target value.
- **B.** The on-shift bracket on the rpm box closes round the digits instead of the gear brackets, so the gear stays still; less visible at a glance.

**Gear change.**
- **A. Recommended:** brackets spring open 12 px outward and back (120 ms), the digit cuts with no roll (HUD digits step, C5), the lock line empties from the centre outward on the rpm drop.
- **B.** A one-frame "cage" of the FPM to the boresight on the shift, recalling the caged velocity vector (C3); rejected as default because it hides the real β at the moment of a shift.

## 8. What it needs from the 4K library

The pre-build (PR #18, `PREBUILD.md` and `kits.rs` on `origin/claude/project-thread-ib67x9`) lists `F35HelmetHmd` as **procedural only, no kit**; there is no `assets/clusters/f35_helmet_hmd/prebuild/manifest.json`. The B612 Mono and Saira Condensed TTFs are in `assets/fonts/`, and `fh6-kit` generates MSDF glyphs at load (`text.rs`), so the brief's atlases are not a gap.

Shared parts it can reuse: the computed `horizon_haze` band (seamless 4096 × 1024 luminance, seed 110003) from the `AmgMbuxSupersport` kit, for replacement B of the DAS video.

The asset rule (one bespoke ComfyUI and one bespoke Blender asset per dash, CLUSTER_PROMPT "Asset rules") meets a display that is strokes on black. Layout-independent parts that would serve it:

LIBRARY GAP: HMD stroke glow profile, a 256 × 1 16-bit linear look-up table of the halo falloff round a 2 px stroke (6 px reach, the brief's ranks 1 to 3 halo), computed on the CPU, so every stroke and glyph glows the same and no flat rectangle poses as glow; asset-forge `prebuild` computed map.
LIBRARY GAP: visor inner-surface reflection plate, 3840 × 1080 at 1:1, a very faint curved polycarbonate highlight with no symbology, alpha ≤ 12, rendered in Blender (glossy dielectric, studio rig) as the dash's bespoke Blender asset; used only in the hood view behind the strokes, never as a painted rim.
LIBRARY GAP: night cloud-deck band, 4096 × 1024 seamless, very low luminance, made in ComfyUI (SDXL base and refiner), as the dash's bespoke ComfyUI asset under the conformal horizon if replacement B is chosen; the `horizon_haze` band is the fallback.

## 9. Departures and open questions for the board

1. **D1. Boxes before tapes.** The F-35 page shows boxed airspeed and altitude (R4, R5). Recommend a boxed speed (left) and a boxed rpm (right, the altitude slot), and make the brief's two tapes optional shy layers; this also answers the brief's density risk. If the board keeps an rpm tape (rank 3 needs an analog rpm read), it should be a short tape beside the box, and the lock line carries the analog read either way.
2. **D2. Heading below, not on top.** Top centre holds the gear (rank 1), where the real page has its heading scale. Move the heading tape under the attitude window, as the F-16 does once the gear is up (C6).
3. **D3. FPM limit.** The ±35 degree clamp exceeds the window (section 4). Recommend caging at the window edge (±20 degrees) with a dashed ghost marking the true β, never a flash (C3 flashes; house rule).
4. **D4. One hue, no glow wash.** The real LCD helmet glows green over the whole frame (R7). The dash recreates the OLED helmet: only lit strokes, true black elsewhere, which is also what the OLED panel and the scrim want.
5. **D5. Numerals honest under exaggeration.** The ladder is ×4, so rung labels give real car degrees (1, 2) at 56 px spacing, not 5 and 10.
6. **D6. Font.** B612 Mono is a civil Airbus face; the real stroke font is not public. Keep B612 Mono in the `aviation` role and say so in the handover.
7. **D7. No maker or program marks.** No Lockheed, Collins or Elbit name or logo; the logo zone shows the driven car's logo, small, under the rpm box.
8. **D8. Customisable without losing the look** (TJS's "change needle colour" idea, carried over): stroke colour (palette primary; default the 'phosphor' preset `#3CFF7A`), stroke weight 1.5 to 3 px (`config.extra`, default 2 px), halo on or off (default on, ranks 1 to 3), ladder exaggeration ×2 to ×6 (default ×4), heading tape and lap clock shy or off, gear font (`display` role, default Saira Condensed 700), box font fixed (`aviation`).
9. **Open:** whether the asset rule applies in full to a stroke display; the three gaps in section 8 are offered so it can.

## 10. Sources

**F-35 HMDS, makers and program**
- Collins Aerospace, F-35 Gen III HMDS: https://www.collinsaerospace.com/what-we-do/Military-And-Defense/Displays-And-Controls/Airborne/Helmet-Mounted-Displays/F-35-Gen-Iii-Helmet-Mounted-Display-System
- F-35 Joint Program Office, HMDS: https://www.jsf.mil/hmds
- Elbit America (now Twenty-Six Defense), F-35 HMDS page (marketing only): https://www.elbitamerica.com/f-35-hmds-product
- Code One (Lockheed Martin), S. Carroll, "Lightning Sight", 2009: https://www.codeonemagazine.com/u2_article.html?item_id=12
- FlightGlobal, "F-35 takes off with helmet display", 17 Apr 2007: https://www.flightglobal.com/fixed-wing/2007/04/f-35-takes-off-with-helmet-display/

**Press and released video**
- Air & Space, R. Mola, "Super Helmet", Sept 2017: https://www.smithsonianmag.com/air-space-magazine/super-helmet-180964342/
- TWZ, T. Rogoway, F-35 HMD rolling landing video, 2019: https://www.twz.com/29569/check-out-this-f-35-helmet-display-video-of-a-rolling-landing-on-the-hms-queen-elizabeth
- TWZ, T. Rogoway, Navy F-35 helmet display videos, 2020: https://www.twz.com/12297/navy-presents-new-f-35-helmet-display-videos-and-flight-test-dangers
- Air Force Times, R. S. Cohen, green glow, 8 Dec 2021: https://www.militarytimes.com/news/your-military/2021/12/08/f-35-helmets-that-fix-green-glow-are-on-their-way-but-not-to-the-air-force/
- Penn State EOC, OLED display for the F-35 HMD: https://eoc.psu.edu/project/oled-helmet-mounted-display-improves-performance-and-cost-for-f-35/
- F-16.net forum excerpts of Avionics "Tailored to Trap" (2012) and Senate testimony (2013): https://www.f-16.net/forum/viewtopic.php?p=241959

**HUD symbology standards, manuals and research**
- FAS summary of MIL-STD-1787A: https://man.fas.org/dod-101/sys/ac/equip/mil-std-1787.htm
- NASA TM-4665, R. L. Newman et al., TRISTAR I, 1995: https://ntrs.nasa.gov/api/citations/19950017610/downloads/19950017610.pdf
- NAVAIR P-1259 (T-45C) HUD pages: https://navyflightmanuals.tpub.com/P-1259/Hud-Navigation-Symbology-85.htm, https://navyflightmanuals.tpub.com/P-1259/Bank-Scale-And-Pointer-86.htm, https://navyflightmanuals.tpub.com/P-1259/Vertical-Speed-87.htm, https://navyflightmanuals.tpub.com/P-1259/Velocity-Vector-Relationship-To-Aircraft-Waterline-141.htm
- Radiant Vision Systems, A. Corning, HUD quality considerations, 2018: https://www.radiantvisionsystems.com/blog/quality-considerations-aviation-head-displays-huds
- FlightGear F-16 HUD manual (lead only): https://github.com/NikolaiVChr/f16/wiki/HUD
- L. M. Roust, "Evaluation of head-up display formats for the F/A-18 Hornet", NPS thesis, 1989 (opened, not read in full; step 1 reads it): https://archive.org/stream/evaluationofhead00rous/evaluationofhead00rous_djvu.txt

**Typeface**
- Google Fonts, B612 Mono: https://fonts.google.com/specimen/B612+Mono/about

**Images**
- Wikimedia Commons, Category Head-up displays in aircraft: https://commons.wikimedia.org/wiki/Category:Head-up_displays_in_aircraft
- Wikimedia Commons, Category Helmet mounted displays: https://commons.wikimedia.org/wiki/Category:Helmet_mounted_displays

**Not reachable on 2026-11-28 (step 1 retries):** Aviation Today 2010, 2015 and 2018 F-35 helmet articles (moved, 404); NATO STO HFM-350 educational note (404); DTIC ADA331767 and other DTIC reports (site maintenance). WebFetch's shared hourly budget ran out after one call, so the NASA report was read once by WebFetch and the rest in the PC browser.

## 11. Ahead-of-build status (orch-sci-fi, 2026-12-01)

Done by the Sci-Fi orchestrator ahead of the build thread, step 1 only (no board, no code, no assets). Labels as in section 1.

### 11.1 Sources checked

| Point | Result on 2026-12-01 |
|---|---|
| R1 (no HUD, two images at infinity, "HUD vector symbology as well as sensor video") | Cited, holds: re-read on [jsf.mil/hmds](https://www.jsf.mil/hmds) |
| R2 (30 × 40°, 100% overlap) | Cited, holds: the Collins page now lives at [rtx.com/collinsaerospace/…/f-35-gen-iii-helmet-mounted-display-system](https://www.rtx.com/collinsaerospace/what-we-do/industries/military-and-defense/displays-and-controls/airborne/helmet-mounted-displays/f-35-gen-iii-helmet-mounted-display-system) ("bi-ocular, 30-by-40-degree-wide field-of-view has 100 percent overlap"); it states no resolution and no symbology |
| R3 (virtual HUD snaps forward) | Cited, holds for the phrase: TWZ 29569's own summary calls it the "virtual HUD" the pilot sees looking forward; the "snaps" wording is in TWZ 12297, whose page text was not machine-readable this pass |
| R4 (Lockheed simulated view: boxes, GS, heading 279 to 290, 14,000) | Cited, holds word for word: the Air & Space paragraph was read with a plain HTTP client (WebFetch gets 403); it adds "Diamonds are possible targets; circles, designated ones". The image itself was found and measured (11.2) |
| R5 (boxes, not tapes) | Confirmed for the F-35 from the image (11.2), and by search results quoting Aviation Today 2015 ("airspeed on the left, altitude on the right", a "very close duplication" of the F-16/F-22 HUD); that page now 404s at its new host, so this second source is Our reading of a search summary |
| R6 (FPM, on-speed bracket, acceleration caret) | Cited, holds (forum quote re-read); the caret is visible in the image |
| R7 (green, LCD glow, OLED fix) | Cited, holds (Code One re-read: "two green spots"; Penn State EOC). OLED microdisplays are by eMagin under contract to Collins (press results; Our reading, press pages 403) |
| R8 (jitter, latency) | Cited, holds (Bogdan SASC testimony, 24 Apr 2013, via the forum) |
| R10 (airspeed, altitude, rate of climb, weapon aiming) | Cited, holds (Code One) |
| C2 (NASA TM-4665 ladder) | Cited, holds: "dashed lines below", labels "slightly above and inboard from the end", "Leading minus signs", bent lines "rotated at an angle one-half of the angle from the horizon", the "winged and tailed airplane symbol" (PDF now on D:, 11.3) |
| C1, C3, C4, C5 (NAVAIR P-1259) | Not re-fetched this pass; kept as Cited 2026-11-28 |
| C7 (MIL-STD-1787 widths) | Still unreadable (DTIC 403, shops only). Replaced by MIL-HDBK-87213A (C7 row): 1 mrad lines, 0.5 to 1.5 mrad acceptable, stroke 0.12 to 0.2 × symbol height, 24 arcmin large font, green P-43 |
| Green wavelength | P-43 (Gd₂O₂S:Tb) peaks at 545 nm, yellowish green (Cited, CRT phosphor tables from the search, e.g. [FH Münster CRT phosphors](https://en.fh-muenster.de/ciw/downloads/personal/juestel/juestel/CRT-Phosphors.pdf)); MIL-HDBK-87213A names P-43 as the usual monochrome cockpit phosphor. The F-35's own source is a microdisplay whose spectrum is not public: Our reading is "HUD green near 545 nm", not a measured F-35 value |

### 11.2 The real page, measured (the board's target)

The one published view of the F-35 HMD page is the Air & Space simulated view (2649 × 1506 px, copyrighted, URL in `D:\FH6\dashes\f35_helmet_hmd\references\SOURCES.md`). Measured on it (Computed; the ladder's 5° rungs are 208 px apart, so 41.6 px per page degree; positions are from the FPM, + up, + right):

| Element | Real look | Position / size |
|---|---|---|
| Heading scale | conformal (labels every 10°, `26 27 28 29 30`, two-digit tens; minor ticks at 5°), scale spans the page; current heading boxed (`290`) above the scale with a caret down; a second value `279` with an underline (a set heading, Our reading) | labels +11.7°, ticks +10.8°, box +12.8°; 41.9 px per heading degree, so 1:1 with the ladder |
| Airspeed | 3 digits in a thin rectangle, `GS 786` under it in smaller type; a small `20` with a slanted tick above the box (meaning unknown) | box centre −21.3°, +5.1°; box 2.4° × 1.3° (99 × 54 px); digit cap 30 px = 0.55 of box height; box width 3.3 × cap |
| Left stack | `α 3.8`, `M 1.17`, `G 1.0`, one per line, left-aligned under the speed box | +1.1°, 0.0°, −1.0° (centred on horizon level), x at the box's left edge |
| Altitude | `14,000` in a wider rectangle, `R 7,850` (radar altitude) under it | box +5.1° high, about 160 × 62 px (3.8° × 1.5°) |
| Pitch ladder | straight rungs (not bent), each half 2.7° long with a 3.0° centre gap; positive rungs solid with an end tick pointing down to the horizon; negative rungs dashed (5 dashes a half) with the tick pointing up; numbers outboard at both ends (`10`, `5`, `-5`, `-10`); horizon line long and unlabelled | 5° spacing, conformal |
| Flight path marker | small circle with wings on the horizon line and a short tail up; an acceleration caret `>` on the left wing (R6) | at the ladder's centre |
| Bank scale | arc of short ticks below the FPM, open at the top, triangle pointer with a digital `0` under it | pointer −6.7° |
| Bottom | steering text bottom centre-left (`R 58.4 NM`, `T 0:04:27`, `EMCON`, `DL 014`), altimeter setting `30.22` bottom right | −7° to −8° |
| Line weight | one weight for everything: box lines, ladder, ticks and glyph stems | 3 to 4 px FWHM = 0.07 to 0.10° = 1.3 to 1.7 mrad (Computed); glyph stem / cap = 0.13, inside the handbook's 0.12 to 0.2 |
| Colour | one green, no second hue, nothing filled, over a dark night picture | sampled peak `#30DD2A` (HSV hue 118°); it is a marketing render, so the hue is Our reading only |
| Type | sans-serif, upright, regular weight, tabular digits; not a stroke-font look in this render | Our reading |

Caveat (Our reading): in this render the airspeed box sits 21° left of the FPM but the altitude box only 1° left of it, so the page is not symmetric about the FPM; the FPM and ladder have drifted right of the display centre, as an FPM does with drift, while the boxes stay display-fixed. The public F-35 demonstrator photo of 2011 (reference 21) shows the same grammar: a left column of speed, `GS`, `M`, `G` and `α`; altitude top right; dashed negative rungs with up-ticks.

Scale on the TV (Computed, 55" 16:9 4K: 1.2176 m wide, 0.3171 mm pixels; viewing distance d is an assumption, see open questions):

| d | px per mrad | 1 mrad line | 2 px line | 24′ digits | the real 43′ digits | px per degree |
|---|---|---|---|---|---|---|
| 1.0 m | 3.15 | 3.2 px | 0.63 mrad | 22 px | 39 px | 55 |
| 1.5 m | 4.73 | 4.7 px | 0.42 mrad | 33 px | 59 px | 83 |
| 2.0 m | 6.31 | 6.3 px | 0.32 mrad | 44 px | 79 px | 110 |

So at 1.5 m the brief's 2 px stroke is below the handbook's 0.5 mrad acceptable floor; a real HUD line is about 4 to 5 px. A conformal 40° page would be about 3,440 px wide at 1.5 m: the dash has to be a scaled copy of the page (36 px per page degree puts 40° into the 1,440 px envelope), with lines and type kept at or above their real angular size.

**Board layout target (Our reading, from the table above; local 4K px from the anchor, + down; cockpit envelope x ±720, y −320 … +240):**

| Zone | Real element it takes the place of | Geometry |
|---|---|---|
| Z1 lock line | heading scale (top row, ticks) | 12 dashes over 760 px at y −300, drawn in the scale's grammar (thin baseline, ticks), fill outside-in |
| Z1 gear | boxed current heading above the scale | Saira Condensed, cap 170, centre (0, −185), four corner brackets that close to a box at the shift rpm (brief) |
| Z2 speed box | airspeed box | centre (−390, −150); box 3.3 × cap wide, cap / 0.55 high; B612 Mono cap 72 to 96; one line weight |
| Z2 under-speed line | `GS 786` | `G 1.2` at (−390, −80), cap about 0.4 × box cap |
| rpm box | altitude box | centre (+390, −150), wider box (5 digits) |
| under-rpm line | `R 7,850` | world height `ALT 312` or hidden (section 5) |
| left stack | `α / M / G` | `β 4.2` and `G 1.2` at x −390, y +40 … +100 (horizon level) |
| Z4 attitude | ladder, horizon, FPM, caret | window 560 × 240 centred (0, +60); straight rungs, half 93 px, gap 104 px (2.7° and 3.0° at 34.5 px per page degree), solid above with down-ticks, dashed below with up-ticks, labels outboard both ends; FPM with the acceleration caret on its left wing |
| bank scale | bank arc | ticks on a 150 px arc under the FPM, triangle pointer, bottom near y +210 |
| bottom right | `30.22` | lap clock (brief) at (+390, +200) |
| line weight | one weight | 4 px at 4K for every stroke and box, glyph stems near 0.13 × cap; halo per the brief (ranks 1 to 3) |

Hood: the same page, boxes at ±560, window 760 × 150 (brief), bank scale dropped (only ±1 rung fits, section 6).

### 11.3 Reference photos

`D:\FH6\dashes\f35_helmet_hmd\references\` (created), with `SOURCES.md` (file, URL, licence, what it shows): 18 files. The 8 Drive photos copied (`ref_01` … `ref_11`); the 2 rows SOURCES.md listed only by URL now fetched (`12_f16_autogcas_hud.webm`, `13_nasa_tm4665.pdf`); 8 new public-domain or CC items: `15_t45c_hud_video.webm` (real T-45C HUD video, boxed readouts in motion), `16_afrl_hmd_closeup_1994.jpeg`, `17_f22_cockpit_hud.jpg`, `18_f35a_pilot_hmds_nellis_2013.jpg`, `19_luke_gen3_hmds_2015.jpg`, `20_f35_demonstrator_2015.jpg`, `21_f35_navy_demonstrator_2011.jpg` (the only public-domain picture of F-35 HMD-style symbology found), `22_f35_casco_piloto.jpg` (CC BY 2.0). Copyrighted, URL only: the Air & Space simulated view (the key target), its helmet photo, and the two TWZ videos. Nothing was written to the Drive folder.

### 11.4 Five-golden inspection (DESIGN_BAR §1) and the sibling

| Golden | This dash takes | It avoids |
|---|---|---|
| `LiquidGlass` | true-black separation; one light colour on black; the strip-over-ribbon order at the crown | glass lenses, rims, any refraction or material: an HMD has no object in front of the symbols |
| `PorscheAnalog` | the tight rank order (gear and speed lead) | rendered hardware, bezels, needles, a dial face |
| `BoschDdu` | tabular discipline: fixed cells, numbers that never shift, a strict grid | the housing, coloured tiles, LED caps, two accent colours |
| `Gt7HoodPro` (hood) | hood legibility with no box and no backing; a dark-until-alert strip; a compact, low row | the plinth, grey bars and the separate hardware pieces |
| `RetroCyber` | one-colour emission; a ghost cell idea for fixed digits | the VFD cavity, scanlines, segment glyphs and the chamfered bezel (that is the Retro look, not a 2020s helmet) |
| `TeslaAdas` (family sibling) | the family's boresight-free calm: one saturated hue only for what matters | the 3D road and cars, grey world, white type, Japanese labels, the gear and speed stacked at the right, the grey pod strip. F35HelmetHmd has no scene: only strokes, one hue, the gear at top centre and the boxes left and right |

The current `F35HelmetHmd` goldens are the scaffold (title text, blue rev line, white numbers): nothing of it is kept.

### 11.5 Open points from the pre-research, resolved

1. **FPM cage at the 560 px window edge.** The real answer (C3): the marker is limited at the display edge and a ghost shows the true path; the T-45 flashes it, the house rule forbids flashing. Resolved: the solid FPM clamps at ±256 px (window half-width 280 minus a 24 px marker radius; 18.3° at 14 px/°); past it the marker stays at the edge with a short dashed leash, and the `β` digits keep the true angle. The brief's ±35° is dropped. Computed: (10, 10) m/s gives 45°, caged.
2. **Boxes or tapes.** Boxes (R4, R5, 11.2). No tapes; the rpm analog read is the lock line. The brief's tapes stay out.
3. **Telemetry for the attitude and FPM axes** (`crates/fh6-core/src/telemetry.rs`, `tests/golden/packets/*.json`):
   - `velocity_x/y/z` (bytes 32, 36, 40) and `acceleration_x/y/z` (20 to 28) are decoded and covered by the 20 goldens, but those packets are synthetic (`mock-udp`): they prove the offsets, not the game's axes or signs. v_y is 0 in every golden. Packet 08 has v_x +8.2 with a_x +6.5 (same sign), which a real steady drift would not give (slip outward, acceleration inward), so the goldens cannot settle the sign of β.
   - `yaw`, `pitch`, `roll` (56, 60, 64) are decoded but 0 in every golden: unverified until the real-game check.
   - Use `FH6TelemetryData::car_slip_angle_rad` (it already tapers β below 3 m/s) instead of a new atan2.
   - Resolved: FPM lateral from β (offsets verified, sign to confirm on a real capture); ladder pitch, roll and FPM vertical are built with the fallbacks of section 5 (ladder fixed and level, FPM vertical 0) until a real capture confirms them.

### 11.6 Kit & prebuild reuse gate (pre-Penpot)

- `KPR1`: yes. No `assets/clusters/f35_helmet_hmd/prebuild/manifest.json` on this head or `origin/main`; `PREBUILD.md` lists the dash as procedural only. The WIP branch `origin/claude/prebuild-followup-batch-a` (36df44d6) holds `assets/clusters/f35_helmet_hmd/prebuild/computed/hmd_stroke_glow.png` (the section 8 gap 1, 256 × 1, 16-bit), with masters on Drive `f35_helmet_hmd\prebuild\computed\` and `D:\FH6\dashes\f35_helmet_hmd\masters\prebuild-worktree\computed\`, no manifest. The same folders hold three `antiglare_matte_grain` masters; this dash has no screen face, so they do not apply.
- `KPR2`: yes. Strokes, rungs, boxes, brackets and carets: `Painter::stroke` with `shape.wgsl` `sd_polyline`, `sd_polygon`, `sd_bar`, `sd_chevron`; lock-line dashes: `shape::SegmentedBar`; bank ticks: `shape::TickRing`; halo: `Painter::glow` (`shape::Glow`) and the bloom pyramid; type: `text.rs` MTSDF (B612 Mono, Saira Condensed); motion: `anim::Spring` (roll, pitch), `Hysteresis` (rpm digits), `Strobe`/`StrobeClock` (10 Hz limiter), `Tween` (FPM fade, bracket snap); colour lift: `color::Oklch`. Not needed: optics, fluid, particles, mesh, `perspective::Camera25`, pools.
- `KPR3`: yes. `common::ShiftLights` / `shift::LimiterCue` (lock line and limiter), `common::HeroGear` (gear), `label::micro_label`, `label::shy`, `label::logo_zone`, `label::metric`, `gball::felt_force` (G readout). `housing.rs`: no housing (a stroke display has no hardware). `review.rs`: `STATES`, `Driver`, `sequence_frame`; `RACE_PAGE` and `LapTracker` are not on this head. Not used on purpose: `adas_road` (TeslaAdas's road, keeps the siblings apart), `seg7`, `bezel`, `glass_plate`, `needle_dial`.
- `KPR4`: NOT ASSESSED (pre-cloud; no recipe yet; `tools/asset-forge/src/recipes/f35_helmet_hmd.rs` is empty).
- `KPR5`: no. The stroke glow LUT (gap 1) overlaps `Painter::glow`; nothing in `RESEARCH.md` yet says what the LUT gives that a Gaussian glow does not. Smallest fix: the build thread either uses `Painter::glow` and drops the LUT, or writes one line of justification.
- Findings:
  - `hmd_stroke_glow.png`: on a WIP branch only; not on `main`, no manifest.
  - `antiglare_matte_grain` masters in this dash's Drive and D: prebuild folders: not applicable to this dash.

### 11.7 What the build thread can skip

- Re-checking R1, R2, R4, R5, R6, R7, R8, R10 and C2 (done above, with fresh quotes).
- Hunting for the F-35 page image: it is found, measured, and its URL recorded (11.2).
- Fetching reference photos: 18 files are on D: with `SOURCES.md`; nothing left to fetch from the old list.
- The MIL-STD-1787 hunt: MIL-HDBK-87213A gives the numbers the board needs.
- The five-golden and sibling inspection (11.4) and the pre-Penpot reuse gate (11.6).
- The three open points of the pre-research (11.5).

It still owns: the direction check, the Penpot board from 11.2, the per-frame motion timings (reference 15 and 12 videos can be stepped), and the bespoke-asset decision (section 8, 9).

### 11.8 Open questions

1. TV viewing distance for the stroke and type sizes (11.2 assumes 1.5 m). A TJX question: one number.
2. Line weight: the brief's 2 px against the real 4 to 5 px at 1.5 m. Recommend 4 px for every stroke; the brief and family spec say 2 px.
3. Hue: the brief's `#3CFF7A` (HSV hue 139°, blue-green) against the real yellow-green (P-43 545 nm; the render samples at 118°). Recommend nudging the 'phosphor' preset toward yellow-green while keeping OKLCH L ≥ 0.80; a board decision.
4. The signs of β and the pitch, roll and yaw offsets need one real-game capture.
5. The bank scale: real, but it adds strokes; keep it shy or drop it in the hood view.
6. Whether the `20` above the real speed box and the `279` heading value should be mirrored by anything (Our reading: no, their meaning is not public).

### 11.6 Board round 3 (orch-reviewers' round 2 findings, 2026-12-09)
- Static parts to the 0.20 cap: the speed and rpm boxes and the gear brackets (except at redline, where the closed brackets are the live shift cue) at stroke opacity 0.52 of `#66FF4D` (about 0.18); the heading-scale ticks and baseline at 0.40; the static labels (MPH, the shift target, the session max G) at 0.52. The boxes lose their glow. The numerals stay at full strength.
- Live readouts at the gate: the G readout and the lap clock at full strength and 1.25 × size.
- Redline: the SHIFT cue sits between the closed gear box and the +5 rungs (no overlap). Hood: the G readout moves down 22 px, clear of MPH.
- Not changed: the flat green and the boxed-numeral grammar (orch-reviewers: the boxed numerals are this dash's own move; the green waits on TJX, `#3CFF7A` or the board's `#66FF4D`).

### 11.9 Board re-checks and the bespoke-asset decision (build chat, 2026-12-16)

- **Re-checks left open by the r3 re-gate:** `SHIFT` on `r3_03`: yes, the boxed cue sits 3 px under the closed gear box and 4 px above the +5 rungs, no overlap (`D:\FH6\dashes\f35_helmet_hmd\review\recheck_shift_r3_03.png`, 3x crop of 1780,1740 280x140). Hood `G` on `r3_hood_02`: yes, about 150 px clear of `MPH` and inside the 1760 x 400 envelope by about 3 px, as is the lap clock (`recheck_hood_bottom_edge.png`). Both margins are tight; the code keeps them as board coordinates.
- **The asset rule on a stroke display (section 9, item 9): it applies in full,** through the one picture the real helmet draws under its strokes: the DAS infrared and night-vision video (R1, R10; reference 8, LANTIRN, the public analogue). The dash has no sensor video, so replacement B is made bespoke rather than borrowed:
  - **ComfyUI:** a seamless 4096 px top-down tile of a moonlit night stratocumulus deck in thermal-infrared greyscale (`tools/asset-forge/src/recipes/f35_helmet_hmd.rs`, `DECK`, seeds 280101 and 280102), vetted at 1:1 and passed by Tools · Asset check before it is used.
  - **Blender:** the deck as a ray-traced cloud volume whose top follows that tile, seen level from 700 m above it, with haze and a faint airglow out to the real limb, rendered by Cycles as a 4096 x 1024 luminance band (`BAND_BPY`, changed on 2026-12-22; the first plan was a flat glowing plane from 3.2 km). Real perspective (cells shrink to the horizon, a soft limb) is what a flat noise band cannot fake.
  - **Use:** inside the attitude window only, below the conformal horizon line, rolled and offset with the ladder (fixed and level until check C confirms the angles), tinted the stroke hue, the window's faded edges as its mask, and capped at 0.20 relative luminance as a static part. Never presented as sensor data: no target, track, map or traffic on it (family honesty rule).
  - Not made: the visor reflection plate (section 8 gap 2): at alpha 12 it would be invisible on the OLED, and anything brighter is a painted optic. The stroke glow LUT (gap 1): dropped for `Painter::glow` (KPR5).
- **Board:** the band is a visible change, so board r4 adds it to the attitude window in all four states and the hood before any code, and goes back to orch-sci-fi's R0 and Lead · Design's look check with the plates.

### 11.10 TJX's answers: 1 m and the real yellow-green (2026-12-16)

Passed on by the Project Lead, asked in its chat at about 13:30 UTC:
- Viewing distance, TJX: "About 1 m" from the 55" C1 (11.8 question 1 assumed 1.5 m).
- Green, TJX: "Real yellow-green": `#66FF4D` is the default stroke colour (the board's hue; 11.8 question 3), still configurable (D8).

**Size check at 1 m** (11.2 table, row 1.0 m: 3.15 px per mrad, 55 px per degree; the board r3 exports measured at 3x):
| Element | On board r3 | At 1 m | Gate | Answer |
|---|---|---|---|---|
| Stroke (boxes, brackets, rungs, ticks) | 4 px | 1.27 mrad | handbook floor 0.5 mrad; real line 1.3 to 1.7 mrad | yes; TJX allows finer: **3 px** (0.95 mrad, 1.9 x the floor) for every stroke from board r4 |
| Smallest type: `MPH`, `MAX 1.1`, `SH 7,600` | cap about 26 px | 28′ | 24′ minimum | yes (at 1.5 m it was 19′, a no) |
| G and lap readouts | cap about 32 px | 35′ | 24′; live readout 4.5:1 in the blur gate | yes; keep the size, the contrast margin (G 4.6:1) needs it |
| Speed and rpm numerals | cap 72 to 96 px | 79′ to 105′ | real digits 43′ = 39 px | yes |
| Gear | cap 170 px | 3.1° | rank 1 | yes |

Type stays as drawn: at 1 m every size passes, and the blur gate (960 x 540 at sigma 1.5) does not change with distance. Only the stroke weight goes finer, 4 to 3 px; board r4 re-runs the glance gate on the thinner boxes and rungs before R0.

### 11.11 The cloud deck measured against a real one (2026-12-22, round 4)

Tools · Asset check sent tile `_f` back twice: A11 on 2026-12-21 (the shared half-offset seam pass drew a lattice at 2 x 2 and copied the centre lines into the edges) and A4 on 2026-12-22 (separate heads made of hard balls, where a real deck is broad soft mounds that touch, with thin grey veil between them, narrow torn gaps and wispy edges).

**Reference:** "Clouds off the coast of Chile (MODIS 2017-11-28)", NASA, public domain, on Wikimedia Commons; region 300, 2900, 1000 x 750 px at 1:1, viewed and measured in the browser, not saved. Linear luminance, the image's 99.5th percentile = 1:

| | p5 | p25 | p50 | p75 | p95 | contrast (sd / mean) at 1, 4, 16, 64 px | skew |
|---|---|---|---|---|---|---|---|
| Real deck | .240 | .529 | .673 | .794 | .917 | .011, .032, .070, .056 | near 0 |
| Tile `_f`, at the same mound size | | | | | | .023, .097, .246, .288 | about +1 (bright balls on black) |
| Round 4 layout, seed 280441 | .168 | .424 | .559 | .694 | .862 | .013, .030, .089, .094 | near 0 |

So a real deck is mostly mid grey, its dark share is veil and not sea, and its fine contrast is a third of round 3's. `deck_layout` in the recipe builds that form; its doc comment says how. The night tone stays where Asset check approved it on `_f` (linear p5 .011, p95 .565): a final grade gives .011 and .560 on the layout.

**Tiling:** no half-offset pass. SDXL restyles a periodic layout; the small step it leaves at the wrap is removed with a periodic-plus-smooth decomposition (Moisan 2011, by FFT), which copies nothing; the 4x upscale runs over the tile padded with its own wrapped edges. On `_f`'s SDXL output this took the wrap step from 13.5 times the interior's to 0.1 times.

### 11.12 One scale for the picture, the ladder and the marker (2026-12-22)

On the real page the DAS picture, the pitch ladder and the flight path marker share one scale (11.2: 41.6 px per degree in both axes; that is what makes them conformal), and the picture lies behind the whole page. Board r3 has no picture, and its ladder has two scales: rung lengths at 34.5 px per degree, rung spacing at 15.6. So its ladder is squat (spacing / half rung 0.84, against 1.85 on the real page). For board r4:

- **One scale per view for all three, 18 px per page degree in the cockpit** (14 in the hood, 11.13)**:** ±5 degree rungs at ±90 px, half rungs 49 px (2.7 degrees), gap 54 px (3.0 degrees), the marker's cage at ±14.2 degrees (±256 px). At 18 the ±5 rungs still fit the 240 px window; at 20 they fall in its faded edge.
- **No exaggeration:** pitch and roll at ×1 by default, so the rung labels are the car's real degrees (this settles D5; D8 keeps ×2 to ×4 as an option, with the labels divided to match). Pitch is not re-centred: on a 5 degree climb the +5 rung sits on the marker, as on the real page.
- **The picture lies behind the page's lower half,** not in a 560 px box: the deck from its limb down to the envelope's edge, faded out at the sides and the bottom, black above the limb.
- **The dip is real:** the horizon line marks level, and from 700 m above the deck its limb lies 0.85 degrees below that line, 15 px at 18 px per degree, as from a real cockpit.

**Reference for the perspective view** (viewed and measured in the browser, not saved): "Clouds over the North Sea", Rose Abrams, CC0, 2048 x 1536, and "Chmury aerial", Andrzej Otrębski, CC BY-SA 4.0, 3559 x 2500, both on Wikimedia Commons: a stratocumulus deck in low light from an aircraft. Fine contrast (sd / mean of the linear luminance after a 65 px high-pass) by row below the glow's peak:

| Photo | 94 px | 190 px | 334 px | 430 px | 600 px and more |
|---|---|---|---|---|---|
| North Sea | .017 | .047 | .104 | .21 | .19 to .28 |

So the mounds are packed and flattened into thin bands far out, each with a lit side and a soft shadow, and the deck fades smoothly into the glow at the limb, with no hard horizon.

### 11.13 Board r4 (2026-12-22)

**Lead · Design's ruling** (2026-12-22 07:40 UTC, `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`):
- Do twelve dashes on the top scale count as a separate strip? "Yes, they count as a strip. The ticks stay as the scale; the revs become one line along it that grows from both ends to the gear's box."
- Which part flashes on the limiter? "The piece where that line meets the gear's box: two mirrored ends, each at most 42 px, in the display's brightest green."
- Ruling A of the same file: a part that copies a named photo may hold print at one constant level up to 0.75. The photo here is the Air & Space F-35 HMD simulated view (`D:\FH6\dashes\f35_helmet_hmd\references\SOURCES.md`).

This replaces the first plan of the same day (the line wrapped round the box; carets beside the cue).

**The board, in local 4K px from the anchor, y down.** Hue `#66FF4D`, strokes 3 px.

| Part | Cockpit (18 px per degree) | Hood (14 px per degree) |
|---|---|---|
| Rev line | y -292, from x ±550 to ±138 | y -172, from ±720 to ±124 |
| Limiter pieces | 28 x 12 at x ±(104 to 132) | 28 x 12 at x ±(90 to 118) |
| Gear and its brackets | x ±100, y -292 to -80; cap 170 at y -186 | x ±86, y -172 to +8; cap 142 at y -82 |
| Cue box (`SHIFT`, `LIMIT`) | x ±90, y -73 to -27, cap 30 bold | x ±86, y +15 to +59, cap 29 bold |
| Speed box; rpm box | x -550 to -270; +222 to +550; y -212 to -76; caps 92, 72 | x -720 to -440; +392 to +720; y -94 to +36; caps 88, 70 |
| `MPH`; `SH 7,600` | y -49, cap 28 | y +63, cap 28 |
| Left stack | x -550, width 208: `β`, `G`, `MAX` at y +14, +68, +122, cap 40 | x -720: `β`, `G` at y +114, +164, cap 36 |
| Horizon line | y +84, half length 300, cut round the marker | y +98, half length 380 |
| Lap; brand zone | y +206 right, cap 40; y +213 left, wordmark 26 or `TJX` cap 28 | y +164 right, cap 36; y +114 right |

- **One rev instrument, four states.** The line is full at `shift_rpm`; ticks every 1,000 rpm hang under it, numbered every 2,000. From 0.86 of `shift_rpm` the four brackets grow; at `shift_rpm` they close to a 6 px box with a steady boxed `SHIFT`. On the limiter the cue reads `LIMIT`, and only the two pieces beside the box strobe (10 Hz, lit on the first frame, dark in every other state): 35 x 22 px each with their glow, limit 42.
- **Levels (relative luminance):** frames and ticks 0.20; print (labels, scale numbers, driver's name) 0.40; the wordmark 0.33, because it is a solid mark; the rev line 0.48 at rest and full from the build-up; live figures full.
- **Marker:** on the horizon line at β x the view's scale, turned with the roll, upright, caged at ±256 px, hidden below 11 mph. No leash and no ghost: the real page has neither. The nose cross shows only once the marker has left it.
- **Cloud picture:** cockpit only, inside x ±544 with faded sides, black above the limb. None in the hood, where the real road is behind the page.
- **Hood:** 2.5 px black keylines at 72% round every stroke, so that it reads over a white bonnet.
- **Type:** punctuation in cells of 0.44 of the advance (`5,750`, `0.4`, `1:24.6`).

**Measured on the preview** (960 x 540 at sigma 1.5): gear 15.6 to 15.8:1, speed 10.8, rpm 9.1, `β` 4.6, G 5.6, `MAX` 5.8, lap 5.6, cue 5.2 to 5.7, `MPH` 3.5, `SH` 3.3, scale numbers 2.9, horizon 3.0 to 3.4.

**No compact layout.** The lit marks are 1108 x 530 px, so the tightest binnacle on record (GT-R, 526 x 237) shows the full layout at 0.45x: gear 76 px, speed 41, smallest live figure 17.9, against floors of 72, 36 and 17.7 (`COMPACT-BOX.md`).
