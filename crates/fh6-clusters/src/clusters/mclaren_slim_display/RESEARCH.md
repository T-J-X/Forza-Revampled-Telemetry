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
