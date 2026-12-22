# MclarenSlimDisplay: research note

Build #65, catalog row 70, category Supercar, Target `inspired`, family Modern Digital 2027, views cockpit and hood, new dash. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Every fact carries one label: **Cited** (a source that was opened and read on 2026-11-28, linked), **Computed** (inputs and numbers shown, worked with `python3 -I`), or **Our reading** (a judgement for step 1 to confirm). Where nothing could be confirmed the note says "unconfirmed" and what step 1 must check.

The big findings. (1) The in-game 2021 McLaren 765LT **does** have the Folding Driver Display: McLaren's own 765LT release names it. The Senna has it too. (2) The real slim strip is not only gear, revs and speed: one source lists, left to right, the gear, the gearbox mode, the rev counter, the speed and a set of shift lights, and two say it is a **second, smaller screen** exposed by the fold, in a carbon-clad strip. (3) The brief's "600 ms on the `default` spring" cannot work as written: that spring settles in about 0.18 s. (4) "Foreshortened by cos θ" is the orthographic limit; a true perspective fold also keystones, and the numbers are in section 4. No source gives the hinge position, the angle or the duration; the only first-hand record found is McLaren's own film, which step 1 must step through frame by frame.

## 1. The real display: parts kept and departures

### 1a. What the real Folding Driver Display is

| # | Feature | Label and source |
|---|---|---|
| R1 | Named the **Folding Driver Display**, one of "two separate high-definition screens" of the McLaren Driver Interface; the other is the 8-inch Central Infotainment Screen, a vertical touchscreen carousel. Announced 1 March 2017, ahead of the 720S reveal at Geneva on 7 March 2017. | Cited: [McLaren release, 1 Mar 2017](https://www.conceptcarz.com/z20171/z33361/a6919/events/events.aspx); [Wikipedia, 720S](https://en.wikipedia.org/wiki/McLaren_720S) |
| R2 | **Fitment.** 720S (2017 to 2023): yes. **765LT (2020): yes**, "an 8.0-inch, high-resolution Central Infotainment Screen that works in conjunction with a Folding Driver Display", and "The Folding Driver Display and Central Infotainment Screen surrounds are available in carbon fibre". **Senna (2018): yes**, "The McLaren Folding Driver Display will be familiar from the 720S". 750S (2023): no, its display sits in a binnacle on the steering column and does not fold. 600LT: not established (no opened page mentions its display); step 1 checks a 600LT cabin photo. | Cited: [765LT release, 3 Mar 2020](https://s3.documentcloud.org/documents/6793113/McLaren-765LT-Coupe-Press-Release.txt); [PistonHeads, Senna](https://www.pistonheads.com/news/general/mclaren-senna--full-details/37520); earlier web check ([Automotive Interiors World](https://www.automotiveinteriorsworld.com/news/mclaren-reveals-driver-focused-cabin-for-all-new-750s-supercar.html), [Top Gear 750S](https://www.topgear.com/car-reviews/mclaren/750s/interior)) |
| R3 | **Full Display Mode**: "an upright TFT screen", "the default on vehicle unlocking as part of the 'welcome' sequence", "the display format changing according to a driver's choice of Comfort, Sport, or Track driving modes". | Cited: McLaren release, 2017 |
| R4 | **Full-mode contents**: speed, revs, gear, fuel information (Top Gear); "a larger speedometer and tachometer, as well as trip information, vehicle status, fuel level, outside temperature, warning lights" (The Drive); "exterior and engine temperatures" (Car Throttle); "a round tachometer", trip computer, fuel and temperature gauges (Autoblog, via the earlier web check). Car Throttle calls the full screen "widescreen". | Cited: [Top Gear news](https://www.topgear.com/car-news/geneva-motor-show/behold-mclarens-bewitching-new-speedo); [The Drive](https://www.thedrive.com/tech/7993/mclaren-720s-will-have-a-fancy-new-folding-digital-gauge-display); [Car Throttle](https://www.carthrottle.com/news/mclarens-imminent-new-super-series-will-have-futuristic-folding-double-display-because-racecar) |
| R5 | **Slim Display Mode**: "selected manually at the touch of a button or automatically deployed when linked to active dynamics functionality", the display slides "down to show only essential information in a strip". Top Gear: the dials physically move and slot into the dashboard, "with just a carbon-clad strip of revs and speed left", and they fold automatically "when the car is hunkered down in its most aerodynamic mode". Car Throttle: the driver can link slim to chosen modes, for example full in Comfort and Sport and slim in Track. | Cited: McLaren release; Top Gear news; Car Throttle |
| R6 | **The strip is a second screen.** Car Throttle: the display "tilts forward and slides back into the dashboard, revealing a second, smaller screen". Diariomotor: the information is limited to "una pequeña franja, en la parte superior de la pantalla" (a small band at the top of the screen). IEEE Spectrum: "a slim-edge display". | Cited: Car Throttle; [Diariomotor](https://www.diariomotor.com/noticia/mclaren-720s-instrumentacion/); [IEEE Spectrum](https://spectrum.ieee.org/2018s-top-ten-tech-cars-mclaren-720s) |
| R7 | **Strip order, left to right**: gear engaged, gearbox mode (manual or automatic), rev counter, speed, and "un código de luces" (a code of lights) telling the driver the right moment to shift. Car Throttle, from the teaser image: speed, gear and gearbox mode, engine speed, and to their eye an 8,000 rpm scale. | Cited: Diariomotor; Car Throttle (their reading of a photo) |
| R8 | **The unfold on entry**: the instruments, at first hidden behind the wheel, pivot "con un movimiento ascendente giratorio" (with a rising, turning movement). | Cited: Diariomotor |
| R9 | **Screen sizes.** The Drive calls the full screen "the full 8-inch screen"; McLaren gives 8 inches only for the central screen. Unconfirmed: step 1 measures the driver screen against the 8-inch central screen in a 765LT press photo (both are in shot in cabin views). | Cited: The Drive, McLaren release; the conflict is Our reading |
| R10 | **Around it**: the drive-mode controls live in a vertical pod (the Active Dynamics Panel) left of the wheel; the three-spoke wheel carries no buttons; the 765LT cabin is Alcantara with carbon fibre, McLaren Orange stitching as a theme option and a 12 o'clock wheel marker. | Cited: [Top Gear 720S interior](https://www.topgear.com/car-reviews/mclaren/720s/interior); 765LT release |
| R11 | **Variable Drift Control**: a fingertip slider on a digital screen sets the drift angle allowed before stability control steps in, nine levels. | Cited: IEEE Spectrum |
| R12 | **Engine scale**: M840T, max engine speed 8,500 rpm; 765LT peak power 765 PS at 7,500 rpm, 800 Nm at 5,500 rpm; the 765LT gearbox lets a downshift wait "momentarily on the rev-limiter" until it can engage. | Cited: [Wikipedia, M840T](https://en.wikipedia.org/wiki/McLaren_M840T_engine); 765LT release |
| R13 | **Not established by any source read**: the hinge line, the fold angle and direction in detail, the duration and the motor sound; the strip's pixel size and aspect; the typeface; the colours beyond "full-colour" TFT; the number and colour of the strip's shift lights; whether the full display has its own shift lights; the per-mode screen layouts. All come from frames of McLaren's film (photos 1 to 4) at step 1. | |

**Our reading of the mechanism.** The sources agree on a rigid unit that tips forward and drops into the dash top, and on a strip that faces the driver afterwards and sits "at the top". The simplest body that fits both is a box whose front face is the main TFT and whose top face (or top rear edge) carries the strip screen: as the box rotates through about 90°, the main face turns away and the top face turns to the driver, then the box sinks so only the strip shows above the cowl. Whether it rotates top-away or top-towards-the-driver decides which face ends up facing the driver; section 4 models both and step 1 picks one from the film.

### 1b. What this dash keeps, and what it changes

| Real part | In this dash | Kept or departure |
|---|---|---|
| Two physical states, full and slim | Cockpit view = full slab, hood view = slim strip (brief) | **Kept**, mapped to views |
| The fold as a rigid body with a motor | The signature move, on view change or the OSD setting | **Kept**; the motion model is in section 4 |
| Welcome unfold on unlocking | Unfold on the first `race_on` 0 → 1 after launch | **Kept** (same rule as the ignition sweep) |
| Strip order gear, mode, revs, speed, shift lights | Strip: gear tab, rev bar, speed, and the shift cells along the strip | **Kept** in order; the mode slot is replaced (section 5) |
| Carbon-clad strip housing | Twill carbon on the strip body | **Kept** (existing twill swatches, section 8) |
| Round tachometer in full mode | Brief: a horizontal rev bar shared with the strip | **Departure** (brief). Open question 1 offers the round tach back in a Comfort look |
| Per-mode screens (Comfort, Sport, Track) | Three looks as an OSD setting, never guessed from telemetry | **Kept** as a setting (open question 2) |
| Fuel gauge | `fuel`, decoded | **Kept**, label "decoded, offset confirmed at check C" |
| Engine and outside temperature, warnings, trip computer | Replaced (section 5) | **Departure** |
| Variable Drift Control slider (central screen) | Live body-slip slider (section 5) | **Departure**, ours |

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | McLaren's film of the fold, thumbnail | https://i.ytimg.com/vi/PUHm-rzsbsI/maxresdefault.jpg (standard thumbnail path; PC confirms) | https://www.youtube.com/watch?v=PUHm-rzsbsI |
| 2 | Same film: Full Display Mode in Comfort, Sport, Track | frame grabs at the PC | same |
| 3 | Same film: every frame of the fold | frame grabs at the PC | same |
| 4 | Same film: the strip square-on | frame grab at the PC | same |
| 5 | Top Gear news carousel, full and slim | page images | https://www.topgear.com/car-news/geneva-motor-show/behold-mclarens-bewitching-new-speedo |
| 6 | Car Throttle teaser of the strip | lead image | https://www.carthrottle.com/news/mclarens-imminent-new-super-series-will-have-futuristic-folding-double-display-because-racecar |
| 7 | Diariomotor gallery (strip order) | gallery | https://www.diariomotor.com/noticia/mclaren-720s-instrumentacion/ |
| 8 | GTspirit teaser images | page images | https://gtspirit.com/2017/03/01/mclaren-720s-cool-new-folding-driver-display/ |
| 9 | Autoblog interface images | page images | https://www.autoblog.com/2017/03/01/mclaren-720s-driver-interface/ |
| 10 | paultan.org gallery | page images | https://paultan.org/2017/03/03/second-gen-mclaren-super-series-model-to-feature-folding-driver-display-two-modes-available-to-driver/ |
| 11 | Top Gear 720S interior carousel | page images | https://www.topgear.com/car-reviews/mclaren/720s/interior |
| 12 | 765LT press interior images | media gallery | https://cars.mclaren.press |
| 13 | 765LT brochure interior pages | PDF pages | https://assets.documentcloud.org/documents/6793124/McLaren-765LT-Product-Brochure.pdf |
| 14 | 750S column display (contrast) | page images | https://www.topgear.com/car-reviews/mclaren/750s/interior |

Drive `references` folder, with `SOURCES.md`: https://drive.google.com/drive/folders/1QR8L290yx8DKxunRh-n108sanw2hVSNI (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\mclaren_slim_display\references\`). No image bytes were saved from the cloud; the PC fetches every URL listed. The images themselves were not looked at by this thread, so everything visual above is from text sources.

## 3. How the real thing behaves, with motion notes

| State | Real car | Label | This dash |
|---|---|---|---|
| Start-up | Full mode is the default on unlocking, part of the welcome sequence; the unit rises and turns into place from behind the wheel | Cited (McLaren; Diariomotor) | The unfold, once, on the first `race_on` 0 → 1 after launch, skippable, never on unpause; gear and speed live from the first frame |
| Mode change | Display format changes with Comfort, Sport, Track; slim can be linked to chosen modes or the most aerodynamic mode | Cited | Look and fold follow the OSD setting or the view, never a guessed mode |
| Fold to slim | Tilts forward, slides back and down into the dash; strip screen revealed | Cited (Car Throttle, Top Gear) | Section 4 model; duration from the film |
| Idle, cruise | Not described | | Still at constant input (house rule) |
| Pull to limit, shift lights | The strip has a shift-light code | Cited (Diariomotor); count, colours, stages unconfirmed | Shift cells along the strip, outside-in by `shift_fraction` |
| Limiter | The 765LT can sit on the limiter during a held downshift | Cited (765LT release) | Only the shift cells strobe |
| Gear change, braking, drift, reverse, neutral, shut-down | Not described by any source read | | Section 7; shut-down: the app hides the dash, no fold-away (hide is 0 ms by rule) |

Timing: no source gives it. The film is the only first-hand record found; step 1 steps through it (photo 3) and records the frame count from first movement to rest, at the film's frame rate, plus whether the motion has ramps at both ends or overshoot. The motor sound is not described anywhere read; the dash makes no sound in any case.

## 4. The maths: a physically honest fold

The catalog has no maths row for this dash, but the brief names a modelled figure (the fold), so it is set out here. Two corrections to the brief come first.

**Correction 1, the timing (Computed).** The `default` spring is T = 0.237 s, ζ = 0.9 with ω = 2π/T = 26.5 rad/s (`fh6_kit::anim::SpringSpec`, `TOKENS.md`). Its step response is within 2% of the target after 0.177 s and within 0.5% after 0.207 s (numerical integration, dt 0.1 ms). It therefore cannot carry a 600 ms move; `slow` settles in 0.27 s. A motor-driven fold is not a spring anyway: a geared motor moves at a near-constant rate with short ramps at each end and does not overshoot. **Proposed model:** a trapezoidal velocity profile over a fixed duration T_f with ramps of 15% at each end. Normalised time u = t / T_f, full angle Θ:

- peak rate ω_max = Θ / (T_f (1 − r)), r = 0.15;
- θ(u) = ½ ω_max u² / r for u < r; ½ ω_max r + ω_max (u − r) for r ≤ u ≤ 1 − r; Θ − ½ ω_max (1 − u)² / r above.

Test values for Θ = 90° (Computed): θ(0.10) = 3.529°, θ(0.15) = 7.941°, θ(0.25) = 18.529°, θ(0.50) = 45.000°, θ(0.75) = 71.471°, θ(0.90) = 86.471°, θ(1) = 90°. The profile is symmetric: θ(u) + θ(1 − u) = Θ. For T_f = 600 ms the peak rate is 176.5°/s. T_f is a placeholder until step 1 measures the film; it stays at or below 1,000 ms (the boot limit in `TOKENS.md`). The catalog brief's "600 ms on the `default` spring" line needs fixing (the lead reports it).

**Correction 2, the projection (Computed).** "Foreshortened by cos θ" is what an infinitely distant eye sees. With a real eye at distance D, a slab of height h hinged on its bottom edge and tipped by θ maps a point at height s and lateral position x to

- y' = e + (s cos θ − e) · D / (D + s sin θ), x' = x · D / (D + s sin θ),

with e the eye height above the hinge, the sign of sin θ positive for top-away (forward) and negative for top-towards-the-driver. This is a true homography: the far edge shrinks (keystone), not just the height. Test values, slab 900 × 330 px, D = 7h = 2,310 px (Our reading: an eye about 0.75 m from a screen about 0.11 m tall gives about 7), e = h/2:

| θ | Forward: top edge y' | cos θ only | Forward: top width | Backward: top edge y' | Backward: top width |
|---|---|---|---|---|---|
| 0° | 330.0 | 330.0 | 900.0 (1.0000) | 330.0 | 900.0 |
| 30° | 277.7 | 285.8 | 840.0 (0.9333) | 295.1 | 969.2 (1.0769) |
| 45° | 227.1 | 233.3 | 817.4 (0.9083) | 241.0 | 1,001.1 (1.1124) |
| 60° | 165.0 | 165.0 | 800.9 (0.8899) | 165.0 | 1,027.1 (1.1412) |
| 75° | 95.1 | 85.4 | 790.9 (0.8787) | 72.7 | 1,044.1 (1.1601) |
| 90° | 20.6 | 0.0 | 787.5 (0.8750) | −27.5 | 1,050.0 (1.1667) |

The face goes edge-on at θ = 90° + atan(e/D) = 94.09° when tipping away, and at 85.91° when tipping towards the driver. So with the eye above the hinge a forward fold to 90° still shows a 20.6 px sliver of the face: the dash top (the Alcantara plane) must occlude it, which is what the real dash does when the unit "slides back into the dashboard". The unit tests assert the table and the two edge-on angles.

**Light (Computed).** Shade the face by Lambert, E = E₀ · max(0, n·l). With the family's `light` at elevation 40° on the viewer's side and a forward fold, n·l = cos(θ − 40°): 0.766 at rest, 0.985 at 30°, 0.996 at 45°, 0.940 at 60°, 0.819 at 75°, 0.643 at 90°. The face brightens slightly as it tips into the light and then dims, a real highlight crossing, driven by the existing `light` token (its azimuth still swings with g_lat). The cover glass should also carry a reflection that slides as the face turns (LIBRARY GAP below).

**The strip as the box's top face (Our reading, model).** If the strip is on the box's top face (thickness d), the same rotation turns that face towards the driver when the box tips top-towards-the-driver: its projected height grows from 0 at θ = 0 to d · D / (D − h) at 90°. Step 1 picks the direction from the film; the code takes the sign as a constant.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Rev bar (full and strip) | rpm, idle_rpm, max_rpm | verified | fill = rpm / scale end; numerals every 1,000 up to ceil(max_rpm / 1,000) |
| Shift cells (strip and full) | rpm, shift_rpm (`shift_fraction`) | verified | outside-in fill; strobe on the limiter only |
| Gear tab | gear | verified | numeral; R, N |
| Speed | speed, `unit` | verified | tabular, hysteresis on the last digit |
| Fuel gauge (full) | fuel | decoded, offset confirmed at check C | 0 to 1 as empty to full; hidden if it never changes in a session (fuel use off) |
| Power and torque readouts (full, right) | power, `power_unit`; torque | power verified; torque decoded, offset confirmed at check C | torque fallback P × 60 / (2π rpm) |
| Boost (full, right) | boost | verified | psi or bar by unit |
| Tyre temperatures (full, replacing engine temperature) | tyre_temp | decoded, offset confirmed at check C | four bars; Forza titles have sent °F (unit unconfirmed for FH6) |
| Slip slider (replacing the strip's mode slot and the VDC slider) | velocity | verified (derived) | β = atan2(v_x, v_z), marker on a ±15° slider, nine ticks like the real nine VDC levels |
| G dot, pedals | g_lat, g_long; throttle, brake | verified | `gBall` spring; two bars |
| Housing edge light | g_lat | verified | the `light` azimuth |
| Lap block (Track look) | race_progress (current, last, best lap) | decoded, offset confirmed at check C | shown only when lap_number > 0 |
| Fold state | view, `config.extra` `MclarenSlimDisplayMode` | setting | section 4 model; never from telemetry |

### What the game cannot send, and what replaces it

1. **Engine (coolant and oil) temperature gauge.** No field. **Recommended A:** the same gauge slot carries the four tyre temperatures (decoded, check C), each bar with a step count so colour is never the only cue. B: a brake-heat MODEL, energy in from ½ m v² lost under braking (mass learned as power ÷ (a · v) at full throttle), cooling with speed, labelled MODEL.
2. **Outside temperature.** No field. **Recommended A:** the race or session time (`current_race_time`, decoded, check C) in the same corner. B: leave it dark.
3. **Trip computer (trip distance, consumption, range).** Distance and fuel are decoded; range is not sent. **Recommended A:** trip distance from `distance_traveled` and consumption as Δfuel / Δdistance, both decoded (check C), with range written only as "laps of fuel left" once two laps are logged, labelled MODEL. B: a trip from speed integrated over the timestamp (verified, exact) when the decoded distance is zero.
4. **Gearbox mode (M or A) in the strip.** Not sent. **Recommended A:** the slip slider (above), which takes the real VDC slider's look into the strip, with drivetrain (decoded) as a tiny RWD or AWD tag. B: car class and PI (decoded) as a two-character tag.
5. **Warning lights and vehicle status.** Not sent. **Recommended A:** a "status" row that lights only from real events: rumble strip, puddle and surface rumble per wheel (decoded, check C) as four small wheel marks. B: leave it empty and let the slab's lower band carry the pedals.
6. **Drive-mode screens (Comfort, Sport, Track).** Not sent; kept as a setting (open question 2).

## 6. Edge cases

- **max_rpm 0 or tiny:** clamp to 1; bar dark, numerals hidden below 1,000 rpm of range. **Idle near max:** bar from 0, not idle.
- **High revs (12,000+):** numerals every 2,000 above 12 so the 86 px strip never crowds; scale end 13 for 12,100. **Diesel (4,500):** end 5. **765LT:** 8,500 max gives end 9, matching the real engine (Car Throttle read 8,000 from a teaser; unconfirmed).
- **EVs:** one gear, no idle: gear tab shows the gear the game sends; shift cells still follow `shift_fraction`.
- **Reverse, neutral:** R and N in the tab; the fold never runs on gear. **Gear above 10:** `Gear::label` fallback.
- **Units:** km/h or mph; hp or kW; tyre temperature in the user's unit after conversion; torque in N·m.
- **Limiter bounce (about 50 rpm a frame):** hysteresis on stage thresholds and digits; strobe keys off a latched limiter state.
- **Spikes and crashes:** G dot clamps at 3 g; the brake-heat MODEL ignores decelerations above 2.5 g.
- **Airborne:** β is meaningless at low or vertical speed: slip slider holds centre below 5 m/s.
- **Stale or paused stream:** the app hides the dash in one frame; no fold runs on hide. On unpause no unfold.
- **View change mid-fold:** the fold reverses from its current angle (θ is state, not a replayed clip).
- **Palettes:** McLaren factory palette is primary `#FF8000`, accent `#FF9900`, shift flash `#FFFFFF` (`car_brands.json`); random palettes keep red for the limit and the housing on a low-luminance role.
- **Font swap:** strip digits at cap 150 in an 86 px bar need a condensed face; a wide user font scales to fit the tab.
- **Cockpit and hood:** both listed; the fold is the bridge between them.
- **Reduced flash:** shift cells breathe at 2 Hz; the fold still runs (it is motion, not flash) but can be set to a 150 ms crossfade.
- **Colour vision:** shift stages carried by cell count and position; tyre bars by step count; slip by marker position.

## 7. Signature moments

**Limiter (only the shift cells strobe):**
1. **Recommended: strip cells strobe, bar end steady.** The real strip's "code of lights" strobes at 10 Hz, 50% duty, and the last tenth of the rev bar holds a steady `shift` colour, as the brief says. Grounded in R7.
2. Downshift hold: when the limiter is reached on a downshift (rpm at max with gear not yet changed), the cells hold steady for the wait and strobe only on an upshift limit, echoing the 765LT's "momentarily on the rev-limiter" downshift (R12).

**Gear change:**
1. **Recommended: tab roll with a hinge tick.** The new gear rolls into the tab about a horizontal axis, a 90° flip using the same projection as the fold (section 4), on the `fast` spring, so the gear change is the fold in miniature.
2. Token gear change (`TOKENS.md`) plus a light sweep along the strip's carbon top edge at 4,000 px/s.

**The fold itself** (brief's signature): trapezoid profile, perspective projection, Lambert shade, the strip face turning in as the main face turns away; gear and speed shown on whichever face is the more visible at each frame (switch at the edge-on angle, not at 45°).

## 8. What it needs from the 4K library

Pre-build kit (PR #18 branch, `kits.rs` and `assets/clusters/mclaren_slim_display/prebuild/manifest.json`): two computed surfaces, masters only.
- `antiglare_matte_grain` (4096², seed 160001): micro-grain on the screen face, at most 4% luminance modulation. It is the same seed as `AmgOneF1`'s; a micro-grain is not a sibling-look risk.
- `alcantara_black` (4096², seed 650002): the dash top the slab folds into, and the occluder that hides the 20.6 px face sliver at 90°.

Shared parts it can reuse: the 2x2 twill swatches `carbon_twill_surround` and `carbon_twill_pane_frame` (10 px tows, `GtrNismoMfd`, `T50Floodlit`) for the carbon-clad strip and the optional carbon display surround (R2, R5). MSDF atlases for Saira Condensed and Titillium Web come from the shared font set. Housings sized by the board are not gaps.

LIBRARY GAP: a satin soft-touch black polymer swatch, 4096² seamless with normal and roughness, for the back and sides of the display body seen during the fold (Blender swatch; no kit has one).
LIBRARY GAP: a dark-cabin reflection environment for the cover glass, a 256 × 1 band plus a 2048² octahedral map of a windscreen and roof seen from the binnacle, so the reflection slides as the face turns (computed in asset-forge like the liquid-metal studio, CPU, exact).
LIBRARY GAP: a hinge-knuckle profile strip, 4096 × 64 with normal and height, for the pivot edge that shows mid-fold (Blender, a lathe profile; independent of the slab width).

## 9. Departures and open questions for the board

1. **Rev graphic in the full display.** The real full display has a round tachometer (R4); the brief uses a bar so both states share one graphic. Proposal: keep the bar in the Track look and offer a round tach in the Comfort look, so an owner recognises the default screen.
2. **Three looks.** The real display has per-mode screens (R3). Proposal: `MclarenSlimDisplayLook` = Comfort, Sport, Track as an OSD setting; slim can be linked to Track by the user, as the real car allows (R5).
3. **Strip contents.** The brief says gear, revs and speed "and nothing else"; the real strip adds the gearbox mode and shift lights (R7). Proposal: add the shift cells (required anyway) and the slip slider in the mode slot.
4. **Fold direction and the strip face.** Unresolved by text (section 1a, section 4). Step 1 decides from photo 3.
5. **Fold timing.** Replace "600 ms on the `default` spring" with the trapezoid profile and the film's measured duration (section 4).
6. **Strip proportions.** The brief's 1500 × 86 bar is 17.44:1 and the slab 900 × 330 is 2.73:1 (Computed). Step 1 measures both from photo 4 and photo 2 and keeps the real ratios where the blur gate allows.
7. **Colours and type.** No source gives them. Factory palette McLaren Orange; the typeface stays the family's until frames show the real one.
8. **Senna and 600LT.** The Senna has the same display (R2); no Senna-specific layout was found. 600LT unconfirmed.
9. **Sibling distinction.** `RevueltoCorsa` has a honeycomb and a Y strip, `LfaV10Nurburgring` a hubless ring with a light-wedge needle, `ValkyrieLmp1` a wheel OLED, `PaganiHorologerie` a watch movement. This dash is told apart by the moving body: the only Supercar dash whose display physically changes shape, plus a single long strip in the hood view.

## 10. Sources

**Maker material**
- McLaren press release, 1 March 2017 (copy): https://www.conceptcarz.com/z20171/z33361/a6919/events/events.aspx
- McLaren film of the display: https://www.youtube.com/watch?v=PUHm-rzsbsI
- McLaren 765LT press release, 3 March 2020: https://s3.documentcloud.org/documents/6793113/McLaren-765LT-Coupe-Press-Release.txt
- McLaren 765LT brochure: https://assets.documentcloud.org/documents/6793124/McLaren-765LT-Product-Brochure.pdf
- McLaren media site: https://cars.mclaren.press

**Press and reviews**
- Top Gear, Geneva news, 1 March 2017: https://www.topgear.com/car-news/geneva-motor-show/behold-mclarens-bewitching-new-speedo
- Top Gear, 720S interior: https://www.topgear.com/car-reviews/mclaren/720s/interior
- Top Gear, 750S interior: https://www.topgear.com/car-reviews/mclaren/750s/interior
- Top Gear, 600LT interior (no display detail): https://www.topgear.com/car-reviews/mclaren/600lt/interior
- Car Throttle, 1 March 2017: https://www.carthrottle.com/news/mclarens-imminent-new-super-series-will-have-futuristic-folding-double-display-because-racecar
- Diariomotor, 1 March 2017: https://www.diariomotor.com/noticia/mclaren-720s-instrumentacion/
- The Drive, 1 March 2017: https://www.thedrive.com/tech/7993/mclaren-720s-will-have-a-fancy-new-folding-digital-gauge-display
- IEEE Spectrum, 29 March 2018: https://spectrum.ieee.org/2018s-top-ten-tech-cars-mclaren-720s
- PistonHeads, Senna, 7 February 2018: https://www.pistonheads.com/news/general/mclaren-senna--full-details/37520
- From the earlier web check: https://paultan.org/2017/03/03/second-gen-mclaren-super-series-model-to-feature-folding-driver-display-two-modes-available-to-driver/ , https://www.autoblog.com/2017/03/01/mclaren-720s-driver-interface/ , https://gtspirit.com/2017/03/01/mclaren-720s-cool-new-folding-driver-display/ , https://www.automotiveinteriorsworld.com/news/mclaren-reveals-driver-focused-cabin-for-all-new-750s-supercar.html

**Reference works**
- Wikipedia, McLaren 720S: https://en.wikipedia.org/wiki/McLaren_720S
- Wikipedia, McLaren M840T engine: https://en.wikipedia.org/wiki/McLaren_M840T_engine

**Repo**
- `program/phases/07-cluster-factory/CATALOG.md` (brief, Supercar row, flash and telemetry), `docs/design/families/modern-digital.md`, `docs/design/TOKENS.md` (springs, strobe, gear change), `crates/fh6-kit/src/anim.rs` (spring definition), `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `assets/car_brands/car_brands.json`, the PR #18 branch's `PREBUILD.md`, `kits.rs` and this dash's prebuild manifest.

## 11. Step 1 check (orch-supercar, 2026-12-08)

Done ahead of the build thread. It checks sections 1 to 10 against the web and, for the first time, against lit photos of the real display. Labels: **Cited** (link, read 2026-12-08), **Computed** (inputs shown), **Our reading** (judgement from the photos). Local coordinates are 4K px from the anchor, x right, y down. Cockpit: envelope 1440 x 560 from (1200, 1515), anchor (1920, 1835), so x -720 to 720, y -320 to +240. Hood: envelope 1760 x 400 from (1040, 1540), anchor (1920, 1760), so x -880 to 880, y -220 to +180. Photos are in `D:\FH6\dashes\mclaren_slim_display\research\references\`; `SOURCES.md` has URL, page, licence and sha256.

### 11.1 Facts re-checked

| Fact | Old status | New status | Source |
|---|---|---|---|
| Slim strip order, left to right: gear, gearbox mode, rev counter, speed, shift lights | Cited (text only) | **Holds, and now seen.** Photo 05 shows exactly: a large "N" with a small "M" at the left, a rev scale with numerals 1 to 9 in the middle, the speed "0" in a rounded box at the right | Cited: [Diariomotor](https://www.diariomotor.com/noticia/mclaren-720s-instrumentacion/) (read 2026-12-08, text matches); Our reading for the photo |
| The strip is a second, smaller screen | Cited | **Holds.** "revealing a second, smaller screen" is on the page. Photo 05 shows a small black window set into a carbon cowl, with a visible lip all round | Cited: [Car Throttle](https://www.carthrottle.com/news/mclarens-imminent-new-super-series-will-have-futuristic-folding-double-display-because-racecar); Our reading for the photo |
| "Carbon-clad strip of revs and speed"; dials slot into the dash; auto-fold in the most aerodynamic mode | Cited | **Unconfirmed (relabelled 2026-12-08).** The Top Gear page returns 403 from here and a search for the "carbon-clad" wording found no page that has it. Other pages (Tires and Parts, search summaries) agree only that the strip shows speed, revs and gear, with no word on carbon or auto-fold | Unconfirmed: [Top Gear](https://www.topgear.com/car-news/geneva-motor-show/behold-mclarens-bewitching-new-speedo) (not opened); the carbon cowl itself rests on photo 05 (Our reading) |
| A button press folds the screen down; the strip shows only speed, gear and tachometer | not noted | **New, agrees.** Newer source for the same behaviour | Cited: [Tires and Parts](https://tiresandparts.net/news/parts/mclaren-develops-slim-display-mode-720s-2) |
| Entry unfold "con un movimiento ascendente giratorio" | Cited | **Holds.** Text read again | Cited: Diariomotor |
| Full display has a round tachometer | Cited (text) | **Holds, and now seen** in three images. It is a ring with a gap at the bottom, numerals 0 to 9 inside, the gear in the middle | Cited: The Drive page text ("larger speedometer and tachometer", read 2026-12-08); Our reading for photos ref_01, 02, 09 |
| Full display is "8-inch" | Unconfirmed | **Probably wrong, still unmeasured.** The Drive says "the full 8-inch screen"; McLaren gives 8 inches only for the central screen (unconfirmed here: the 765LT release was not opened; search summaries of it say 8.0-inch for the central screen). In photo 09 the driver screen is about 3:1 and wide, so it is not an 8-inch 16:10 panel. No dimension found | Cited: [The Drive](https://www.thedrive.com/tech/7993/mclaren-720s-will-have-a-fancy-new-folding-digital-gauge-display); Our reading |
| 765LT has the Folding Driver Display, carbon surround option, 8.0-inch central screen | Cited | **Not re-opened.** The McLaren release text now returns 403 from here, and a search for its wording found nothing. Relabelled 2026-12-08: not opened (403), but a search on 2026-12-08 returned McLaren's media PDFs and Parkers saying the 765LT pairs an 8.0-inch central screen with a Folding Driver Display and offers carbon-fibre surrounds for both; that is a second source, in search summary form only. Photos 02 to 10 are 720S launch images, not the 765LT | Cited via search summary (McLaren media PDF, Parkers; pages not opened); original link not opened: [765LT release](https://s3.documentcloud.org/documents/6793113/McLaren-765LT-Coupe-Press-Release.txt) |
| 765LT lists "shift lights in slim display mode" (a used-car listing, from a search snippet) | not noted | **Not found.** The listing page has no such text. Dropped. The shift code in the strip rests on Diariomotor only | Cited: Diariomotor (read 2026-12-08); listing: not confirmed |
| 750S does not fold | Cited | **Holds.** Photo 08 (Artura, same family) shows a fixed column binnacle with the drive-mode pod on the cowl. 750S photo 07 is display-off. The Wikimedia file page (opened) only describes a 750S interior and says nothing about folding, so "does not fold" is not Cited | Our reading from photos 07 and 08; the Wikimedia pages give licence and identity only |
| Max engine speed 8,500 rpm | Cited | **Holds** for the engine (page opened 2026-12-08: "redlines at 8500 rpm"). The photo scales end at 9 (numerals 1 to 9, 8 and 9 red), which fits 8,500 | Cited: Wikipedia M840T; Our reading for the scale |
| Colours "beyond full-colour TFT" | not established | **Now estimated.** Orange ring, orange gear, red 8 and 9, white speed. The 2017 press render (02) is grey and white with no orange, so the colour looks to depend on mode or release | Our reading, photos ref_01, 02, 09 |
| The hinge, fold angle and duration | resolved in §11.14 | The top tips towards the driver about the bottom edge. The film gives about 90 to 100 degrees over 2.0 to 2.1 s. | McLaren film and photo 10 |
| 600LT display | not established | **Dropped.** Not needed: the in-game car is the 765LT | not checked |
| `fuel`, tyre, power mapping (section 5) | decoded | **Unchanged.** Photo 09 shows the real right panel carries a car-top tyre view with four tyre pressures, two bars (the temperature bars, 201 F and 198 F), a fuel bar and a range. That is the same job as our replacement in section 5, so the replacement is now a kept part and no longer a departure | Our reading, photo 09 |

### 11.2 Reference photos

12 files incl. `SOURCES.md`; 10 images, 4 distinct lit images of the display (ref_01, 02, 05, 09). 02, 03 and 04 are one press image from three sites; 05 and 06 are one press image from two sites.

| File | What it shows |
|---|---|
| `ref_01_mclaren_own_film_folding.jpg` | McLaren film frame: lit Full Display, orange ring, big N, speed 0 KM/H, blurred side panels |
| `02_gtspirit_folding_display_1.jpg` | Press image: Full Display in a carbon-topped binnacle, grey ring tach, trip panel left, temperature and fuel gauges right |
| `03_topgear_full_display_carousel.jpg` | Same image as 02, wider crop |
| `04_paultan_folding_display_1.jpg` | Same image as 02, largest (2352 px wide); use this one for pixel work |
| `05_paultan_folding_display_2.jpg` | Press image: Slim Display Mode in its carbon cowl. The best view of the strip's content |
| `06_carthrottle_teaser.jpg` | Same image as 05, small |
| `07_wikimedia_750s_interior_jp.jpg` | 750S cabin, display off (context) |
| `08_wikimedia_artura_interior_jp.jpg` | Artura cabin, display off, drive-mode pod on the cowl (context) |
| `09_digitaltrends_720s_dashboard.jpg` | Real 720S, Full Display lit: orange ring, big N, speed box, warning text, tyre panel, "H SPORT / P COMFORT". The best colour and type reference |
| `10_tiresandparts_slim_and_full_pair.jpg` | Slim above, full below, same camera: the only view that shows both bodies in the same place |

Not found: any lit photo of the Track or Sport Full Display screens, any lit photo of the 765LT's own display, and any video of the fold. McLaren's press site and the 765LT release return 403 from here.

### 11.3 What the photos show (not in the text above)

Corrected by 11.10: the speed's "outline" is the digit 0, and the orange band is constant.

Hex values are by eye (no pixel tool); a pixel pass on the board is open item 4.

- **Slim strip (photo 05).** The glass is roughly 500 × 105 px seen obliquely. The carbon lip wraps around it. With the glass height as h, the N on the left has a cap of 0.21 h and the small M stands near its foot. The scale runs above numerals 1 to 9 of about 0.075 h. The last two are red. The wide zero at the right has a cap of about 0.17 h, with a small unit below. The thin band above the scale carries the shift lights. See §11.14 for its proportions.
- **Full display (photos 09, ref_01).** About 3:1 wide. Three zones: a left info panel (about 28% of the width), a ring tach (about 33%, as tall as the screen), a right panel (about 28%). The ring is a thick orange band (about #F26B1D) with a thin white needle with a tail; 8 and 9 and the end of the band are red (about #E0402F); numerals 1 to 9 sit inside the ring, white or grey, in a wide squared face with rounded corners (the "N" and "5 6 7" look like Saira or Michroma at a wider cut). The gear is orange (about #FF8A2A), one glyph about 27% of the screen height, with a tiny "A" at its lower right; the speed is a wide white zero to the lower right of the gear, about 10% of the height, with "MPH" under it. Left and right panels are framed by thin orange curved hairlines (top and bottom) that bend toward the ring. The "START/STOP" tab is a small orange tag at the ring's foot. Right panel (09): a car-top tyre view, two vertical green bars with 201 F and 198 F, a fuel bar with "--- mi", and "H SPORT / P COMFORT" in red and green at the foot. Status text white; the "720S" badge sits at the top right in red italic.
- **Press render (photo 02).** Same layout but grey and white: grey ring, white 0 and 8 9 in red, a speed-limit sign, trip list on the left. This is a 2017 render and differs from the lit photos in colour only. Our reading: the colour is a mode or release setting; the build should treat orange as the McLaren look and let the palette engine swap it.
- **Housing.** Full: a soft-touch (Alcantara-looking) hood with a flat-topped, chamfered, nearly rectangular opening, topped by carbon on the left edge. Slim: a carbon cowl, glossy twill, a visor over a small window. The fold: the same housing footprint holds both; the strip window sits at the lower third of the full screen's height.
- **Fold direction.** Photo 10 shows the raised face and the carbon back in the folded position. The strip occupies the lower edge of the open cluster. McLaren’s film resolves the direction between the two stills. The upper lip comes towards the driver, the broad face turns down and the narrow face rises into view. See §11.14.

### 11.4 Five-golden inspection

Looked at `tests/golden/images/*_02_mid_cruise.png` (and the hood golden), and at today's Supercar boards (Gt3RsApogee v4, AmgMbuxTrackPace cockpit and hood v1, AmgMbuxClassic v1, LfaV10Nurburgring v1, RevueltoCorsa v1).

- `LiquidGlass`: take the dark field and one lit object carrying the gear; do not copy glass drops or a floating ribbon.
- `PorscheAnalog`: take real hardware depth (a lit rim, a needle with a hub); do not copy the five-dial layout or a Dauphine needle.
- `BoschDdu`: take the tabular figures and the strict grid for the strip; do not copy a framed race tile or the blue tach wedge.
- `RetroCyber`: take true black and a clear stepped shape that reads at a glance; do not copy a cavity, scanlines or a ghost 7-segment.
- `Gt7HoodPro` (hood): take the dark-until-alert shift strip, the black keyline and the compact solid plate; do not copy a short strip over two numerals in a row at the centre. This dash puts the gear at the left end and the speed at the right end of one long window.
- Today's siblings: Apogee, AmgMbuxClassic and Lfa are round-dial dashes; Revuelto is a wide red arc with a honeycomb; TrackPace is a G-force circle with a lap panel. This dash must not use a second round dial pair, a red arc over an outlined gear, a G circle, or a honeycomb. Its own shapes: a solid black window in a carbon cowl, a single orange ring, and the fold.

### 11.5 Reuse gate

Ran `kit-and-prebuild-reuse-gate` as a checklist by hand (the Skill tool was not used; answers are from the repo).

- `KPR1`: yes. `assets/clusters/mclaren_slim_display/prebuild/manifest.json` (same on `origin/main`) has two computed surfaces, `antiglare_matte_grain` (4096 x 4096, seed 160001) and `alcantara_black` (seed 650002). Both are needed (screen face, hood). No carbon item: the twill swatches are shared (`carbon_twill_*`).
- `KPR2`: partly. Kit has `Painter`, SDF shapes, `TickRing`/`SegmentedBar`, `Spring`, `Hysteresis`, `Strobe`, text, `Pool` legibility, `LogoIndex`/`CarLogo`, `perspective.rs` (a pinhole camera) and `mesh.rs` (glTF pass). **Gap:** no 2D quad homography to draw the flat slab at a fold angle. Options for the thread to test: the mesh pass with a textured plane under `Camera25`, or draw the slab into an offscreen and warp it. Decide before the board's motion frames.
- `KPR3`: yes. Reuse `common/tach.rs` `TachArc` (`with_sweep`, `angle_at`, `draw_numerals`, limiter cue) for the ring (sweep about 250 degrees), `TachBar` (`with_segments`, `draw_scale`) for the strip's shift band and scale, `common/shift.rs`, `hero_gear.rs`, `speed.rs`, `gball.rs`, `tyre_slip.rs`, `signed_bar.rs`, `label.rs` (`logo_zone`), `housing.rs`. Not reused: `needle_dial.rs` (the needle is a thin white tailed line, simple enough to draw directly), `bezel.rs`.
- `KPR4`: yes for the plan. Hero library `tools/asset-forge/src/hero/` has `carbon`, `alcantara`, `matte`, `piano_black`, `glass`, `emissive` in `mat.rs` and `part.rs`/`geom.rs` for the cowl and the housing. `recipes/mclaren_slim_display.rs` is empty (`build` does nothing), so the cowl and hinge are the Blender job. The three LIBRARY GAPs of section 8 stand.
- `KPR5`: yes with one note. The real carbon cowl (photo 05) is a glossy twill, not matte: the shared `carbon_twill_surround` swatch fits; confirm its tow size at 1:1 against the cowl before use. Findings: nothing duplicated.

### 11.6 Three directions, and the proposed zone table

**A. "Folding Binnacle" (recommended).** The real object and its real screens. Cockpit: the full binnacle, a soft-touch hood on a 1200 x 400 screen with the orange ring tach in the middle and two framed side panels, a 12-cell shift strip on the crown. Hood: the slim strip, a solid black window in a carbon cowl, gear and mode at the left, the rev scale in the middle with the shift band above it, speed at the right: the order of photo 05. The fold between them is the signature, with a trapezoid profile (section 4). Colour is McLaren orange on black with white ink; red only for 8, 9 and the limit. At thumbnail size the hood reads as one long window, which no sibling is; the cockpit reads as one orange ring in a hood, not twin dials.

**B. "Unroll".** The same two states, but the fold is the rev graphic changing shape: the ring tach unrolls into the strip's straight scale (the ring's 250-degree arc straightens into the 780 px line and the gear tab slides to the left end) while the housing tips. One continuous shape, so rpm stays readable the whole move. Ranked second: it is the most original idea, but it asks the kit for a bend (a path morph) that does not exist, and it hides the physical fold that makes this dash recognisable. It can be a detail of A, not a separate dash.

**C. "Active Dynamics".** Builds on the 765LT's name for its drive-mode pod: the full display's left panel becomes a live chassis panel (slip angle slider with nine ticks, the four tyre bars, "H" and "P" lines set from the OSD look, never from telemetry). Ranked third: it moves attention to the side panels and away from the ring, and the "H" and "P" lines would be labels of a setting, not a game state.

**Recommendation: A, with C's tyre and slip panel as the right panel and B's idea kept as the fold's detail (the numerals stay readable through the move).** One question for the board: Comfort, Sport and Track looks (open question 2 of section 9) are not seen in any photo, so the board should draw one full look and let the palette carry the rest.

**Proposed zones, cockpit (full binnacle).** Computed from the proportions in 11.3 scaled to a 1200 x 400 screen (3:1) centred at (0, -40).

| Zone | Part | Rank | Size and position | Note |
|---|---|---|---|---|
| C0 | Housing: soft-touch hood with chamfered opening, carbon on the left edge | ground | 1280 x 480, x -640 to 640, y -280 to +200 | Alcantara prebuild; edge light from `g_lat` |
| C1 | Screen (black, anti-glare grain) | ground | 1200 x 400, x -600 to 600, y -240 to +160 | grain at most 4% |
| C2 | Ring tach: band, needle, numerals 0 to 9 | 3 | centre (0, -40), outer radius 200, band 22 px, sweep about 250 degrees with the gap at the bottom, numerals 34 px at radius 150 | 27.8 degrees per 1,000 rpm for a 9 scale (Computed 250 / 9); 8 and 9 red; thin white needle with tail |
| C3 | Gear | 1 | centre (0, -75), cap 150 (the real glyph is 27% of the screen, 108 px; the brief's 200 would overrun the ring), "M" or "A" mark 28 px at its lower right | Computed: top at -150, bottom 0, inside the ring (inner radius 178) |
| C4 | Speed in a rounded box | 2 | centre (0, +65), cap 70, box 200 x 80, "mph" 24 px under | Computed: 3 digits at font 100 and 0.55 em = 165 px; chord at y +100 is 220 px, so it fits the ring |
| C5 | Shift strip, 12 cells | 1 (as the brief) | 760 x 30 on the housing crown at (0, -297), cells 58 x 30, gap 6 | sits on the housing, above the screen; outside-in; strobe on the limiter only |
| C6 | Left panel: G dot, throttle, brake | 4 | frame x -590 to -250, y -215 to +135; G ring 140 px at (-420, -50); two bars 200 x 14 at y +70 and +105 | framed by two orange hairlines (top and bottom, 2 px) that bend toward the ring |
| C7 | Right panel: tyre quad, power, boost | 4 | frame x +250 to +590, same y; tyre view 110 x 150 at (+330, -60); power value cap 56 at (+470, -40), "hp" 28 px; boost cap 40 at (+470, +50) | 4-digit fit: "1015" at cap 56 (font 80, digit 44 px) is 176 px plus "hp" 44 = 220 px in a 300 px field (Computed) |
| C8 | Warning and mode line | 5 | (+420, +125), 300 x 28 px | status from real events only; "H" and "P" labels are a setting |
| C9 | Brand logo zone | 5 | (+420, -215), 140 x 36 px | where the real "720S" badge sits; shows the car's brand or the driver's name |
| C10 | Start/stop tab (the ring's foot mark) | 5 | (0, +150), 90 x 34 px, orange | optional: shows the lap or ignition state |

**Proposed zones, hood (slim strip).** The hood shows the slim strip. The cockpit shows the full binnacle by default; with the OSD setting `MclarenSlimDisplayMode` = slim it shows the same strip at (0, +105) in a cowl y +10 to +200 (1440 wide fits the envelope exactly). Fold hinge in cockpit: the housing's lower edge, y +200 (Our reading from photo 10).

| Zone | Part | Rank | Size and position | Note |
|---|---|---|---|---|
| H0 | Carbon cowl with visor lip | ground | 1440 x 190, x -720 to 720, y -105 to +85, centre (0, -10) | twill swatch; the lip is 18 px all round |
| H1 | Window (black) | ground | 1300 x 118, x -650 to 650, y -69 to +49 | it is the legibility pad on a bright bonnet: solid black, no scrim; the real strip is the same |
| H2 | Gear tab: "N" with the "M" mark | 1 | x -640 to -520, centre (-580, -10), cap 100 (the photo 05 glyph is about 21% of the window; 100 is 85%, the bigger size for the road view) | Computed: cap 100 is 85% of 118; keyline 6 px; reads at 220 mph |
| H3 | Shift band | 1 | x -480 to 300, y -62 to -46, 12 cells of 61 px with a 4 px gap | Computed: (780 - 11 x 4) / 12 = 61.3; dark until the alert, then fills; red from the shift point |
| H4 | Scale line and exact-rpm fill | 3 | x -480 to 300, y -36 to -28; fill 8 px; marker 14 px tall at the live rpm | numerals 1 to 9 under it, cap 34, 86.7 px apart (Computed 780 / 9); 8 and 9 red |
| H5 | Speed in a rounded box | 2 | x +340 to +640, centre (+490, -10), cap 90, box 280 x 96, "mph" 24 px | Computed: 3 digits at font 128 and 0.55 em = 211 px, fits 280 |
| H6 | Brand logo zone | 5 | (+790, -10), 100 x 40 px, outside the cowl | square emblems keep their ratio |
| H7 | Power (optional, for the OSD look) | 5 | none | the real strip has none; leave empty |

The whole hood strip is 1440 x 190, 82% of the 1760 width and 48% of the 400 height, so the bonnet shows through above and below. Which view shows which: the **cockpit** view shows the full binnacle (C0 to C10); the **hood** view shows the slim strip (H0 to H6). Four-digit power fits only in the full display (C7).

### 11.7 What the build thread can skip, and what is still open

**Skip (already settled):**
- Whether the 720S family has the fold, and what the strip shows: settled. Order, content, the carbon cowl and the black window are seen in photo 05.
- Re-checking the strip order, the round ring tach on the full display and the gear and speed styling: photos 09, 05 and ref_01 settle them.
- Finding more lit photos: the same four lit images are on every press site; a further search is unlikely to pay off before a video frame or a 765LT owner photo turns up.
- The reuse inventory, the five-golden notes, the zone tables and the 4-digit power check (11.4 to 11.6).
- The corrections in the earlier sections (spring timing, projection, section 4 test values): carry them over unchanged.

**Still open (and why):**
1. **Answered on 2026-12-22, see 11.14.** The film establishes the hinge, direction and duration. The apparent settle could be camera motion. Use a rigid stop.
2. **Track answered on 2026-12-22, see 11.14; Comfort and Sport are still open.** The Comfort, Sport and Track layouts of the full display: only one lit mode is seen in the photos (orange). Do not guess; draw one look and let the palette carry the rest.
3. The 765LT's own display: no lit 765LT photo was found, and its press release was not readable on 2026-12-08. The 720S photos are used as the family reference.
4. Hex values in 11.3 are by eye. Sample them from photos 09 and 05 in a pixel tool before the palette is fixed.
5. The typeface: McLaren names none. Use Saira at a wider cut or Michroma after a type test on the board.
6. A 2D quad warp in the kit (11.5, `KPR2`): the thread tests the mesh route first.
7. The real screen's pixel size and the full display's exact aspect: photo 09 gives about 3:1, no figure published.

### 11.9 Citation check (2026-12-08)

Every link in 11.1 was opened again with WebFetch. Results:

- **Confirmed (page says it):** Diariomotor (strip order, "con un movimiento ascendente giratorio"; the shift code is worded as "un código de luces para avisarnos del momento idóneo para cambiar de marcha", never "shift lights"), Car Throttle ("revealing a second, smaller screen"), Tires and Parts (button folds the display; strip shows speed, gear, tachometer), The Drive ("larger speedometer and tachometer", "full 8-inch screen"), Wikipedia M840T (8,500 rpm). That is 7 rows of 15 (strip order, second screen, new button row, entry unfold, round tach, shift-code row, 8,500 rpm), plus the Drive half of the 8-inch row.
- **Corrected:**
  1. Top Gear row: relabelled Unconfirmed. Page gives 403 and no second source carries "carbon-clad" or the auto-fold wording.
  2. 765LT row: no longer plain Cited. Original 403; kept only as "Cited via search summary" (McLaren media PDF, Parkers).
  3. 8-inch row: the claim that McLaren gives 8 inches only for the central screen is marked unconfirmed (the Drive part holds).
  4. 750S "does not fold" row: relabelled Our reading; the Wikimedia page does not mention folding.
- Not Cited rows (Our reading, Computed or dropped) were not checked against pages.
- Reference images: all 10 image files exist and their sha256 match `SOURCES.md`; `FETCHED.md` is a non-image file and was not hashed.

### 11.10 The real display measured (2026-12-22; corrects 11.3)

Measured on photo 09 at 3x and 4x, in units of the ring's radius R. The full table is `D:\FH6\dashes\mclaren_slim_display\boards\v4\MEASURED.md`. Where 11.3 differs, this section wins.

- **The speed has no box.** What 11.3 calls "a rounded-square outline" is the digit 0 of the speed itself, drawn in a wide face with a thick stroke. Photo 05's speed is a 0 as well.
- **The orange band does not fill with the revs.** It is lit all the way round at any rpm. The revs are the needle and a glow of about 30 degrees behind it. The rim turns from white to red at about 7,700.
- **The ring is large.** It is as tall as the screen, which cuts it at 0.90 R below the centre. Numerals 1 to 9 stand inside it at 0.74 R with a cap of 0.119 R; there is no 0. One thousand is 30 degrees, with 9 at 3 o'clock.
- **Hairlines, not frames.** Two orange lines a side run in from the edge, turn about 21 degrees with a soft bend and fade out at the rim.
- **Right panel:** the car from above between two curved gauges (oil and coolant temperature), the fuel bar under them. The packet sends neither temperature, so the dash puts boost and power there, and the pedals in the fuel bar's place.

TJX on this dash, 2026-12-09 (Orchestrator · Supercar's chat and `LEAD-STATE.md`): "Yes but as we know we make a big twist and customise them way better than original"; "Yes animation wild crazy unique"; on the hood view, "i want both for mclaren, and the others no add more" (the full display and the slim strip together).

### 11.11 Finer details of the real display (2026-12-22, 5x crops of photo 09 and McLaren's film frame `ref_01`)

- **The START/STOP tab ends the ring.** At six o'clock a trapezoid with an orange outline covers the start of the ring: its top edge is at 0.700 R below the centre and 0.184 R to each side, its foot 0.2245 R to each side. So the ring needs no cut edge and no end cap.
- **The rim** is a thin white line, 0.976 to 1.000 R. It is brightest at the top (0.91 to 0.97 of white between 120 and 165 degrees, counted clockwise from six o'clock), falls to about 0.65 at the sides, and turns red from its outer edge from about 232 degrees to fully red at 268.
- **The band** is one even orange all the way round, luminance 0.35 to 0.38, about `#FC8224`. The inner band beside it is a dark brown, 0.012 to 0.02, warmer towards the low end.
- **The gauges beside the car** are channels 0.086 R wide: a white line on the outer edge, tapered ticks, and the green fill on the inner half only.
- **The numerals** have an aspect of 1.12 and a stem of 0.224 of the cap. Michroma with a stroke of 0.10 of the cap added comes closest among the shipped OFL faces. Hair ticks stand every 200 rpm.
- **The slim strip (photo 05)** reads gear on the left, then a bar above a thin scale line with the numerals under it and a white blade on the scale, then the speed on the right.

### 11.12 The left panel: a drift fan (Our reading, approved in the direction answers of 2026-12-22)

The real car's own drift display is the source. McLaren's Variable Drift Control lets the driver set the slide with a slider beside a picture of a 720S in a corner ([CAR magazine](https://carmagazine.co.uk/car-news/tech/mclaren-variable-drift-control-how-does-it-work), [Autoblog](https://www.autoblog.com/2017/03/01/mclaren-720s-driver-interface/), [Jalopnik](https://jalopnik.com/1794894685)), and it has nine levels ([IEEE Spectrum](https://spectrum.ieee.org/2018s-top-ten-tech-cars-mclaren-720s)). Search summaries only; the pages were not opened.

So the panel is nine blades on one pivot, like a hand fan. They lie stacked when the car runs straight and spread to the side it slides to. The white marker points where the car travels, the figure at the pivot is the angle, and a small orange mark keeps the best angle of the run. The value is `Signals::slip_deg`, held at 0 below about 10 mph, where the angle is noise.

### 11.13 The left gauge on a car without a turbo

Boost stays at 0.0 on every naturally aspirated and every electric car, the default 911 GT3 included, so the gauge would be dead on them. It shows boost once the car has shown any, and torque until then. Torque is power divided by the engine's angular speed, both already in the matrix, so no new packet field is needed.

### 11.14 McLaren's film measured (2026-12-22; answers 11.7 items 1 and 2, corrects the fold of board v4.1)

[The film](https://www.youtube.com/watch?v=PUHm-rzsbsI) runs 21.26 s at 1080p and 25 fps. The frames are private references on the FH6 drive (`research\references\film_1` to `film_5`, listed in `SOURCES.md`), and the fit is `research\fold\fit_fold.py`. Orchestrator · Supercar measured the same film on its own; where the two readings differ, both are given.

**The fold**
- **Direction:** the hinge is the lower edge and the top tips **towards the driver**, so the glass ends up facing down. Board v4.1 had it tip away.
- **Time:** it starts at 13.45 to 13.55 s and lands at about 15.55 s, so 2.0 to 2.1 s. A soft start of 0.2 to 0.4 s, then a constant speed of about 42 to 50 degrees a second. The total is about 90 to 100 degrees; the fit cannot pin it closer.
- **The two pictures:** the big one squeezes down to its lower edge and fades, gone by about 15.0 s. The strip is lit from the start, first shows as a line of light at 14.2 to 14.4 s and is half open at 14.7 s. So the gear and the speed can be read at every moment.
- **After landing (not settled):** my fit shows the head easing back about 4 degrees over 1.3 s; the orchestrator reads that as the camera moving, with no bounce. Measure a fixed cabin point again before any settle is drawn; until then there is none.

**Track mode, full display**
- There is no ring. The rev scale is a wide band across the top whose ends hang lower than its middle: two white rails, a dark channel, ticks like clips, a white blade with an orange-brown wedge behind it, and 8 and 9 in red.
- Above it stands the car's own shift bar: one flat bar of three equal parts, green, red and blue.
- The gear is large with no ring round it, and the speed stands at its lower right.
- **The mode change unrolls the ring into the band** in about 0.5 to 0.6 s: the needle and the side panels go first, the ring opens and flattens with its numerals travelling along, and the bar, the blade and the panels fade in last.

**The strip at rest**
- In order: gear, START/STOP with M, the three-part bar over a thin scale line, speed.
- The bar is 1.52 times as wide as the distance from 1 to 9, and its height is 4.5% of its width. The blade starts under it and never touches it.
- The scale and the numerals are white, red from about 7,700. No orange fills it; behind the blade there is only a short grey fill.
- The lit parts show as soft streaks in the gloss ledge under the glass.

### 11.15 Senna handbook, checked 2026-12-22

The [European Senna Owner’s Manual, 15QA035CP](https://mclaren-web.s3.eu-west-2.amazonaws.com/files/Senna%20-%20Owner%20Manual%20-%20P15%20-%20Europe%20-%20English%20-%2015QA035CP.pdf) explains which parts of the related display vary with the selected mode. The 720S photos and film above determine the visible geometry here.

- **Pages 3.02–3.03.** The red numeral follows the current engine limit. A cold engine or neutral can lower that limit. Under hard acceleration in Track, the green, red and blue segments come on in that order. The final blue segment marks the upshift. Use the packet’s limit and the shared shift decision. There is no independent oil-temperature model in the dash.
- **Pages 3.14–3.15.** Sport and Track put the gear in the middle, exchanging it with speed. The large face follows that layout. The narrow face has its own left and right reading positions.
- **Page 4.15.** The settings picture offers four deployment choices. The driver can keep either face showing, request folding from Sport upwards, or reserve folding for Track and Race. The prose for the Sport choice names Sport and Track only. This records the manufacturer’s options. WheelDash keeps its existing display setting and receives no McLaren mode selector from the packet.
