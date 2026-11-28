# Lightpainter: research note

Build #54, catalog row 41, category Apple Vision, Target `concept`, family ADAS & HUD, views cockpit and hood (cockpit anchor (1920, 1835), envelope −720, −320, 1440 × 560; hood anchor (1920, 1760), envelope −880, −220, 1760 × 400; `docs/design/TOKENS.md` Layout), new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on the linked page on 2026-11-28 (the page is named in the line and listed in section 10). **Computed** means worked out here with `python3 -I` and numpy, inputs shown. **Our reading** is a conclusion or proposal for this dash, open to the direction check. Anything not confirmed says "unconfirmed" and what step 1 must check.

Rules carried over: family `docs/design/families/adas-hud.md` (a state machine, not scenery; one saturated hue for what is in the path, red only for imminent action; anything remembered or predicted is drawn as such, never as map or sensor data). Category (CATALOG, Apple Vision): graphics fixed in the world or at two real depths, shown by parallax; the category note says this dash has no glass panes, so it stays a stroke-and-light display.

## 1. The benchmark

**One benchmark: "Moving lights at night on mountain road at Stelvio Pass", a single 240 s exposure of one car on the hairpins of the Stelvio's eastern ramp, winner of the EGU Photo Competition 2022** (Cited, Imaggeo page 16977). Its metadata: Fujifilm X-T30, 15 mm, f/3.5, 240 s, ISO 250, 5002 × 3332 px, taken 21 August 2021, licence CC BY-ND 3.0 with credit to the photographer (Cited, same page). The page describes one car breaking "the calm and silent darkness" on the hairpin bends (Cited). The Stelvio's northern side has 48 mostly tight hairpins over 28 km, numbered with stones (Cited, Wikipedia Stelvio Pass).

What makes this kind of photograph recognisable, each feature with its basis:

| # | Feature | Label and source |
|---|---|---|
| B1 | **One continuous ribbon of light that is the road itself.** Only the lit path exists; the photographer uses the trail as a guiding line from foreground to background, best on an S-shaped road | Cited, Canon UK Redline article (tips 3 and 7) |
| B2 | **The exposure length is the length of road driven.** Photographers set the shutter to the time a car takes to cover the road; gaps appear where a car stopped or left the frame | Cited, Canon UK Redline article (tips 5 and 7) |
| B3 | **The trail's length matches this brief's 2 km.** 240 s at an average of 8.3 m/s is 1.99 km; at 10 m/s, 2.4 km. In the game the same 2,048 m takes 102 s at 20 m/s and 41 s at 50 m/s | Computed |
| B4 | **Stacked hairpins read as parallel lines at different heights.** The brief's "true elevation" is what makes a pass legible; a flat map would lose it | Our reading of B1 with the Wikipedia lead photo (hairpins near the top of the eastern ramp); step 1 views the benchmark at 1:1 |
| B5 | **Red tail lamps one way, white head lamps the other.** A car moving away from the camera paints red, one coming towards it paints white | Our reading (lamp colours by direction; the light-trail guides that would cite it were found by search but not read). Unconfirmed: step 1 reads one guide and views the benchmark's colours at 1:1 |
| B6 | **Braking burns brighter.** A stop lamp must be at least 5 times as bright as the rear position lamp it is combined with (UN R7 §6.2.4.2), so braking adds 2.32 stops; a single R1 tail lamp is 4 to 17 cd and an S1 stop lamp 60 to 260 cd on axis | Cited, UN R7 via lexaris; stops Computed |
| B7 | **Overexposed cores lose their colour.** When the red channel clips, a red light renders orange and yellow; only when every channel clips is it white | Cited, Bob Atkins, Channel Clipping |
| B8 | **Bright points become stars.** A stopped-down iris makes a polygon; each straight edge gives two spikes, so n blades give n spikes if n is even and 2n if odd: nine blades give 18 | Cited, Wikipedia Diffraction spike |
| B9 | **The night is not pure black.** Long exposures carry noise, bright spots and fog; the benchmark exposed at EV100 −5.6 | Cited, Nikon Z 8 Reference Guide (Long Time-Exposures); EV Computed: log2(3.5² ÷ 240) − log2(250 ÷ 100) = −4.29 − 1.32 |
| B10 | **Streak width is set by the lamps and the distance, not by speed.** At 15 mm on the X-T30 (3.77 µm pixels) a 1.5 m headlamp pair is 29.9 px wide at 200 m, 11.9 px at 500 m and 6.0 px at 1 km; one 0.2 m lamp is 1.6 px at 500 m | Computed from the Fujifilm spec (23.5 mm sensor, 6240 px) and the pinhole model |

A Japanese touge was checked as the alternative: Irohazaka in Nikko has 48 hairpins on two one-way roads, the older one downhill only and the newer one uphill only, with an observation deck at Akechidaira (Cited, Amusing Planet). One-way roads would colour-code direction (all white or all red per road), a nice fact, but no single dated night exposure with metadata was found, so the Stelvio photo stays the benchmark. **No better real target was found.**

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| R1 | The benchmark: one car's 240 s trail on the Stelvio hairpins at night (CC BY-ND 3.0, credit required) | https://imaggeo.egu.eu/media/uploads/2022/03/31/16977/53a67227401c997b50c4349a9abe614f55c72d49cdd067b353728e02384864ee.jpeg (5002 px); preview https://imaggeo.egu.eu/media/thumbs/previews/2022/03/31/16977/16977.webp.2048x1536_q85.webp | https://imaggeo.egu.eu/view/16977/ |
| R2 | The same hairpins by day (the lead photo: "Some of the 48 hairpin turns near the top of the eastern ramp") | unknown; the PC takes it from the page | https://en.wikipedia.org/wiki/Stelvio_Pass |
| R3 | Diffraction spikes by blade count (figure "Comparison of diffraction spikes for apertures of different shapes and blade count"; 9 blades, 18 spikes) | unknown | https://en.wikipedia.org/wiki/Diffraction_spike |
| R4 | Nikon exposure indicator: optimal, −1/3 EV, and "Overexposed by over 3 1/3 EV" in monitor and viewfinder | unknown | https://onlinemanual.nikonimglib.com/z8/en/exposure_32.html |
| R5 | Fujifilm X-T30 EVF and LCD layouts: exposure indicator (item u), histogram, blinking highlight alert, framing outline | unknown | https://fujifilm-dsc.com/en/manual/x-t30/about_this_camera/display/index.html |
| R6 | A red subject rendered orange and pink by red-channel clipping | unknown | https://bobatkins.com/photography/tutorials/clipping/clipping.html |
| R7 | Twilight light trails over a fog-cloaked viaduct, and the heart-shaped road at 30 s | unknown | https://www.canon.co.uk/get-inspired/tips-and-techniques/light-trail-photography-with-photo-competition-winner/ |
| R8 | A 562 s exposure in the same article (the long end of exposure lengths) | unknown | same as R7 |
| R9 | Pinhole camera geometry (the similar-triangles figure) | unknown | https://en.wikipedia.org/wiki/Pinhole_camera_model |
| R10 | Irohazaka hairpins seen from above (day photos; night unconfirmed) | unknown | https://www.amusingplanet.com/2014/02/irohazaka-winding-road-japan.html |
| R11 | Maloja Pass light trails (not read; unconfirmed what it shows) | unknown | https://fstoppers.com/entry/644062 |
| R12 | Ikeda's test pattern [nº1] installation: black-and-white data patterns on monitors in a dark room | unknown | https://special.ycam.jp/datamatics/en/testpattern.html |

Drive `references` folder: https://drive.google.com/drive/folders/1PdtcozO4hGJB2X-e7aaVpMuDHH8dhWuv (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\lightpainter\references\`), with `SOURCES.md`. No image bytes were saved from here; the PC fetches R1 by its direct URL and the rest from their pages.

## 3. How the real thing behaves, with motion notes

The "real thing" is a camera on a tripod with the shutter open. The dash keeps its rule: the picture changes only when the car moves.

| State | In a real long exposure | In the dash (Our reading unless marked) |
|---|---|---|
| Start-up | The frame is black until a light moves; a Nikon shows no exposure indicator in Bulb or Time (Cited, Z 8 guide) | On show, the trail starts empty (length 0) and grows from the head; the meter and blades materialise over 200 ms as the category does (VisionSpatialGlass V14). No fake trail is drawn while the buffer is empty |
| Idle (stopped) | A stopped lamp piles light onto one spot; a stopped car leaves a gap in the trail of a moving one (Cited, Canon UK tip 7) | Fade is by distance, so the image is perfectly still. The head keeps one steady glow capped at its normal alpha, never a growing blob (the brief's ≤160 cap) |
| Cruise | Even ribbon; brightness per length ∝ lamp intensity × dwell time, so slower road is brighter | Width ∝ speed and brightness ∝ throttle (brief). The physical rule is a second, labelled option (section 5) |
| Pull to the limiter | (Camera meter) the indicator walks toward + as light grows | The meter cursor walks right in 1/3-stop steps of rpm; the scale is in stops (section 4) |
| Limiter | Overexposure: the Nikon indicator shows an over-range mark past +3 1/3 EV (Cited, Z 8 guide); Fujifilm blinks overexposed areas (Cited, X-T30 displays) | Only the shutter strip strobes, 10 Hz at 50% duty (2 Hz breath in gentle mode). The over-range mark lights steady. No area blinks: the Fujifilm blink is rejected by the house flash rule |
| Gear change | (No photographic analogue) | Section 7 |
| Braking | Tail lamps go to stop-lamp level, ≥ 2.32 stops brighter (B6), and the core clips toward orange and white (B7) | `warning` core along the braked nodes, its exposure +2.32 stops over the body |
| Drift / lateral G | Front and rear lamps trace different arcs | The axle split (section 4 and 7); lateral G swings the 1 px rim light |
| Reverse | Reversing lamps are white | Section 6 |
| Neutral | Nothing changes while the car rolls | Trail still grows with distance; only the gear reads N |
| Shut-down | The shutter closes and the frame is kept | The app hides the dash on a stale stream; the buffer is kept for the session so the picture returns when the stream does |

Motion constants for the board: trail growth is exact (one node per 2 m); width and brightness ride the `ribbon` spring; re-framing eases 300 ms (brief); axle split and merge on the fast spring (brief); blades close inward over 120 ms at the shift point (Our reading, unconfirmed against the board).

## 4. The maths and physics

**The catalog row** ("Tach as a true exposure scale: EV = log₂(rpm ÷ rpm_shift). Projection x_s = f X ÷ Z.") was checked against the APEX definitions and recomputed.

| Item | Source and result |
|---|---|
| Exposure value | Ev = log2(A² ÷ T) (Cited, Wikipedia APEX system, from ASA PH2.5-1960; the meter constant K of ISO 2720:1974 is 12.5 with luminance in cd/m², same page). A change of 1 Ev is one exposure step, a halving or doubling |
| Sign | "The sense of exposure compensation is opposite that of the EV scale itself": more exposure is a smaller Ev (Cited, same page). The row's quantity rises with rpm and calls the redline overexposure, so it is an **exposure deviation in stops, compensation sign**, as camera meters display it (Nikon "underexposed by 1/3 EV") |
| 875 rpm at −3 | 7000 × 2⁻³ = 875 (Computed). **Holds** |
| Pinhole | y = f x ÷ x₃ on the virtual image plane (Cited, Wikipedia Pinhole camera model). With the cockpit width 1440 and a 40° horizontal view, f = 720 ÷ tan 20° = 1978.18 px; X = 10 m projects to 395.6 px at Z = 50 m and 197.8 px at Z = 100 m. **Holds** (Computed). Hood: f = 2417.78 px |
| Third-stop ticks, shift 7000 | 875, 1102, 1389, 1750, 2205, 2778, 3500, 4410, 5556, 7000, then 8819 at +1/3 (Computed) |

**The top of the scale (catalog correction).** +3 stops is 8 × shift rpm. With the default shift point (`tokens.rev_stages.shift_pct` 0.97, `crates/fh6-kit/src/tokens.rs`) a 9,000 rpm car shifts at 8,730 rpm, so +3 is 69,840 rpm and the limiter sits at **+0.044 stop**, 0.13 of one tick. Even with the shift at 7,000 rpm the 9,000 limiter is only +0.363 stop (just over one tick), and +3 is 56,000 rpm (Computed). The bottom end is honest: idle lands near −3 for most cars (9,000/1,000: −3.13; 12,000/1,500: −2.96; diesel 4,500/750: −2.54; 18,000/4,000: −2.13), because a stop is a doubling and idle is about an eighth of the shift point. So the positive half of a ±3 scale can never be reached, and drawing ticks there would print values the engine cannot make.

Proposed honest mapping (Our reading, recommended): **the printed scale runs from −3 stops to the limiter**, 1/3-stop ticks only up to log2(max ÷ shift), with 0 at the shift rpm in the shift colour; the segment from 0 to the limiter is the redline (overexposure) zone, and past its end a Nikon-style over-range mark (">") lights steady at the limiter. Below −3 an under-range mark ("<") lights instead (a stalled engine or a very low idle). On a 1,200 px meter one stop is 400 px, the 0.97 zone is 17.6 px and a 7,000-of-9,000 zone 145 px (Computed): visible either way. The "+1, +2, +3" positions are not drawn. Rejected: a linear stretch of shift-to-limiter over +0 to +3, because it is no longer a stop scale and the brief asks for a true one.

**Brief and row corrections for the lead:** (1) name the scale "stops (exposure compensation sense)", not EV, or say why the sign is reversed; (2) "−3 to +3 EV" becomes "−3 stops to the limiter, over-range mark beyond"; the row's two test values stand.

Other models the tests can assert (all Computed):

| Model | Formula | Values |
|---|---|---|
| Axle split | lateral separation of the front- and rear-axle paths = L sin β for wheelbase L, body slip β (rigid body, both points on the body axis) | L 2.7 m (MODEL default; the packet has no wheelbase): β 10° 0.469 m, 20° 0.923, 30° 1.350, 45° 1.909, 90° 2.700 |
| On-screen scale | px per metre at the head = f ÷ D for camera distance D | D 150 m: 13.19 px/m (split at 30°: 17.8 px); 300 m: 6.59 (8.9 px); 600 m: 3.30 (4.5 px); 1,200 m: 1.65 (2.2 px) |
| Elevation | a 50 m rise seen at pitch 38° moves f × 50 × cos 38° ÷ D | 520 px at 150 m, 130 px at 600 m: real elevation reads without exaggeration |
| Physical dwell | time a lamp spends on one 2 m node = 2 ÷ v | 5 m/s 0.4 s (+2.0 stops against 20 m/s), 10 m/s +1.0, 30 m/s −0.58, 50 m/s −1.32, 80 m/s −2.0 |
| Channel clip of a red lamp (1, 0.08, 0.04) | pixel = min(1, 2^s × colour) | at +1, +2, +3, +4 stops over red clipping: G 0.16, 0.32, 0.64, 1.0; green clips at +3.64 and blue at +4.64, so the core goes red, orange, yellow, white over 4.6 stops |
| Brake core | stop ÷ tail ≥ 5 | +2.32 stops (UN R7) |
| Gear step in stops | log2(rpm before ÷ rpm after) | a 1.35 ratio step is 0.43 stop |

**The axle split is too small to see at a full 2 km framing** (2.2 to 4.5 px at 30° for D 600 to 1,200 m). Our reading: draw the split L sin β in metres times a fixed exaggeration of 6, stated on the dash as "×6", the same honesty a photograph's bloom has; or only open it within the nearest 200 m where the scale is larger. The board chooses.

## 5. Telemetry mapping

`Signals` carries `position` but not distance travelled, orientation or the puddle flags; the dash reads those from `FrameInput.telemetry` (`FH6TelemetryData`). The matrix row for this dash (`docs/TELEMETRY_USAGE_MATRIX.md`) lists only `rpm`, `max_rpm`, `gear`, `speed` and must grow.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Trail nodes | `position` x, y, z | decoded, offset confirmed at check C | append when ≥ 2 m from the last node; keep the real arc length per node, because spacing is 2 m plus up to v·dt (the existing `fh6_core::trail` appends the raw point whenever it passes 2 m) |
| Elevation | `position` y | decoded, check C (sign of up unconfirmed) | world y into the camera, no exaggeration |
| Fade by distance | per-node cumulative arc length | derived (exact) | alpha falls to 0 at 2,048 m behind the head; `distance_traveled` (decoded, check C) is the cross-check only, since it may reset per race (unconfirmed) |
| Streak width | `speed_ms` | verified | ∝ speed, clamped; drawn as tapered `Shape::Line` segments (Polyline is constant width) |
| Streak brightness | `throttle` | verified | ∝ throttle (brief); option: physical dwell 2 ÷ v (section 4) |
| Taillight core | `brake` | verified | `warning` core at +2.32 stops where brake > 0.05 |
| β and axle split | `velocity` x, z | verified | β = atan2(v_x, v_z), hidden below 5 m/s; offset L sin β × 6 (MODEL wheelbase) |
| Rim light | `g_lat` | verified | 1 px rim azimuth from lateral G (brief) |
| Exposure meter, blades | `rpm`, `idle_rpm`, `max_rpm`, `shift_rpm` | verified | stops = log2(rpm ÷ shift); 60 rpm hysteresis on the cursor step |
| Gear and speed couplet | `gear`, `speed`, unit | verified | R, N, 1 to 10, 11+ as the number |
| Exposure-time caption | node timestamps (`timestamp_ms`) | verified | time spanned by the trail, for example "1′42″ · 2.0 km" |
| Wet reflection | `puddle` per wheel | decoded, check C | a mirrored low-alpha copy under nodes laid in water |
| Reverse lamp | `gear` = R | verified | white-neutral core (section 6) |

**What the game cannot send** (the benchmark's parts; each with a replacement, recommended first):

1. **The landscape (mountains, snow, sky).** (a) **Recommended: the altitude curtain.** From each node a 1 px drop line falls to a floor plane at the trail's lowest y, at 8% alpha, so the hairpins stand on a curtain like a GPS altitude profile (the brief's reference) and the pass reads as terrain built only from roads driven. (b) A faint horizon line at the floor plane, tilting with the camera. A seeded star field is rejected: it is not data.
2. **Other cars' trails (traffic).** (a) **Recommended: a second exposure of your best lap.** In a race, a separate 4,096-node buffer (96 KiB at 24 B) keeps the best lap's trail as a dimmer `inkMuted` ribbon, a true multiple exposure. (b) Nothing: one car, as the benchmark.
3. **Head lamps white, tail lamps red by direction.** (a) **Recommended: lamp-facing rim.** Each node stores whether the car moved toward or away from the camera (dot of velocity and view direction); the rim takes `ink` when approaching and the primary when receding, never red, which stays for braking. (b) Colour the whole body by direction (rejected for the red rule).
4. **Street-lamp sunstars.** (a) **Recommended: 18-point stars** (nine blades, B8) at the head and at each hard-brake onset, size from the exposure in stops, static. (b) Stars only at the head.
5. **Fog and atmosphere.** (a) **Recommended: dark-frame grain**, a seamless luminance tile at ≤ 2% (B9), dithered with the blue-noise tile. (b) Depth fog on far nodes.
6. **The photo's own settings.** (a) **Recommended: the exposure-time caption** (true time and length of the trail). (b) An "ISO" readout from boost (rejected: a pun, not a reading).

Rejected for sibling overlap: a first-person road, remembered gates, localisation against a road memory and anything ahead of the car (`ArNavWayfinder`); a lattice floor or well (`GeodesicWell`); glass panes and a receding rev tunnel (`VisionSpatialGlass`); a top-down driven-line map (`AmgMbuxTrackPace`); a nine-blade iris (`ApertureNine`, Liquid Glass): our blades are a straight strip of nine pods, never an iris.

**How this differs from ArNavWayfinder's road memory.** ArNav keeps 65,536 samples (131 km, about 1.5 MiB) of the whole session, hashes them in 32 m cells and localises the car against them to draw the road **ahead** from a first-person eye. Lightpainter keeps only the last 1,024 nodes (2 km, 24 KiB at 24 B: x, y, z f32, time u32, speed f16, throttle, brake, β, g_lat, gear and flags u8), never searches it, never predicts, and draws only the **past** from a high orbit (Computed sizes). Its ring forgets: drive 2 km and the old road is gone.

## 6. Edge cases

| Case | What the dash should do |
|---|---|
| Max rpm 0 or tiny, idle ≥ max | Floor the shift rpm at 1; meter hidden or parked at "<"; no log of 0 |
| Idle near max | Scale still −3 to the limiter; idle may sit right of −3; fine |
| 12,000+ rpm and diesels (4,500) | Scale is in stops of the car's own shift point, so it never changes width; only tick rpm values change |
| EVs (single gear, no idle, odd rpm) | Idle 0 shows "<" when stopped; the trail is unaffected |
| Reverse | The trail still grows; the core goes white-neutral (reversing lamps are white; Our reading, source for R23 unconfirmed) |
| Neutral, gear above 10 | Couplet shows N or the number; no other change |
| mph and km/h | Width uses m/s; only the readout and caption change unit |
| hp and kW | Not shown |
| Limiter bounce (~50 rpm a frame) | 60 rpm hysteresis on the cursor's tick and on the over-range mark |
| Spikes, crashes, huge G | Clamp width and rim; a position jump > 100 m in one packet resets the trail (as `fh6_core::trail`), never draws a line across the map |
| Rewind and restart | If the new position is within 6 m of an older node, truncate the ring to that node (unconfirmed how FH6 rewinds: check C logs it) |
| Airborne | Nodes keep real y, so jumps draw arcs; this is a feature |
| Stale or paused stream | The app hides the dash; `is_race_on` false freezes appends |
| Self-overlap | Max blend is not a kit `BlendMode` (Normal, Add, Screen, Multiply in `paint.rs`): use Screen with the ≤ 160 cap, or ask for a kit Max mode (route d) |
| Paint budget | `MAX_PAINTS` is 2,048 and the painter reuses only the previous paint, so per-segment colours must be quantised into runs (for example 32 levels per role) |
| Instance budget | Two axle trails of 1,023 tapered segments plus core and veil is about 4,000 of `MAX_INSTANCES` 16,384 |
| Palette extremes and random palettes | Body on primary, core on `warning`, rim `ink`; random palettes cannot give a primary near red (TOKENS) |
| Font swap | Couplet and caption on cap-height metrics; the meter has no numerals except an optional "0" |
| Cockpit and hood | Hood: f 2417.78 px, same camera, wider frame |
| Reduced flash | Shutter strip steady lit; blades close without the strobe |
| Colour-only cues, colour vision | Braking also widens the core and adds the brake-onset star; the over-range mark is a shape |

## 7. Signature moments

**Limiter / shift.** (a) **Recommended (brief plus camera grammar):** at the shift rpm the cursor lands on 0 and the nine blades close inward in the shift colour; at the limiter only the shutter strip strobes 10 Hz at 50% duty (2 Hz breath in gentle mode) while the ">" over-range mark holds steady, as a Nikon shows "over 3 1/3 EV". (b) A static zebra hatch on the head of the streak at the limiter, after the X-T30 highlight alert, but never blinking.

**Gear change.** (a) **Recommended: the gear notch.** Each upshift lays a 1 px cross-tick on the trail at that node, so the picture records where you shifted, and the blades do one close-open cycle (40 ms in, 80 ms out) like a frame advance. (b) The step in stops: the cursor drops by log2(rpm before ÷ rpm after), and a small "−0.4" (Titillium) fades beside it over 600 ms, the ratio step read as a photographer reads it.

**Drift.** The axle split (brief), with the caution veil and the ×6 exaggeration of section 4.

## 8. What it needs from the 4K library

No kit: PREBUILD.md and `kits.rs` on `origin/claude/project-thread-ib67x9` list Lightpainter among the dashes "procedural only by their briefs". Shared parts it can reuse: `assets/glass/blue_noise_128.png` (the shared blue-noise tile, for the low-alpha tail dither); `ApertureNine`'s `brushed_black_titanium_blade` swatch for the blade pods' finish. CLUSTER_PROMPT asks every dash for at least one bespoke ComfyUI and one bespoke Blender asset, so:

LIBRARY GAP: 18-point diffraction star sprite, 256 px at 1:1 (512 px master), luminance + alpha, computed on the CPU as the Fraunhofer pattern |FFT of a nine-sided aperture|²; for the head and brake-onset stars; asset-forge Calc, not SDXL.
LIBRARY GAP: streak cross-section lookup table, 256 × 64, 16-bit linear: exposure in stops by lateral offset to RGB through channel clipping for a red, a white and a neutral lamp; for the overexposed core and coloured fringe; asset-forge Calc.
LIBRARY GAP: shutter blade sprite for the 64 px pods on the 40 px strip, brushed black titanium with a polished chamfer, rest and two G-swing keys; Blender.
LIBRARY GAP: long-exposure dark-frame grain, seamless 4096² luminance, ≤ 2% modulation, faint warm fog patches; for the black field; ComfyUI SDXL.

Not an asset but shared code for the coordinator: a `BlendMode::Max` in the kit (section 6).

## 9. Departures and open questions for the board

1. **Stops, not EV, and a scale that ends at the limiter** (section 4): the brief's +3 is unreachable.
2. **Brightness ∝ throttle or physical dwell 2 ÷ v?** The brief's rule reads the driver; the physical rule makes hairpins burn hot like the benchmark. Proposed: throttle as default, physical as a `config.extra` option, labelled.
3. **Width ∝ speed is a departure from photography** (B10: width is lamp size and distance). Kept because it is the dash's speed encoding; say so in the handover.
4. **Axle split ×6** or near-field only (section 4).
5. **Camera model.** Proposed: a tripod fixed in the world at pitch 38°, its azimuth set to the heading when placed, moved to a new place with a 300 ms ease when the head nears the frame edge; speed bands choose its distance. Open: does a re-placement read as a cut?
6. **Max blend** is not in the kit (section 6).
7. **Wheelbase** is not in the packet: MODEL default 2.7 m; open whether to key it to `car_ordinal`.
8. **Ikeda reference:** take only the monochrome precision; his test pattern "flicker[s] intensely" at hundreds of frames per second (Cited, YCAM), which the flash rule forbids.
9. **Best-lap second exposure** costs a 96 KiB buffer outside the brief's 1,024 nodes; open whether that stays within the brief's honesty (it is still a road driven).

## 10. Sources

Benchmark and photography:
- Imaggeo, "Moving lights at night on mountain road at Stelvio Pass" (EGU Photo Competition 2022, CC BY-ND 3.0, credit Roberta Paranunzio): https://imaggeo.egu.eu/view/16977/
- Wikipedia, Stelvio Pass: https://en.wikipedia.org/wiki/Stelvio_Pass
- Canon UK, "Capturing movement with long exposures: tips from the Redline Challenge winner" (Marcus Hawkins): https://www.canon.co.uk/get-inspired/tips-and-techniques/light-trail-photography-with-photo-competition-winner/
- Amusing Planet, Irohazaka Winding Road (Kaushik Patowary, 2014): https://www.amusingplanet.com/2014/02/irohazaka-winding-road-japan.html
- Bob Atkins, Channel Clipping: https://bobatkins.com/photography/tutorials/clipping/clipping.html
- Wikipedia, Diffraction spike: https://en.wikipedia.org/wiki/Diffraction_spike
- Light-trail guides found by search, not read: https://www.australianphotography.com/photo-tips/the-art-of-light-how-to-shoot-light-trail-images, https://focus.picfair.com/articles/a-beginners-guide-to-photographing-light-trails, https://fstoppers.com/entry/644062

Exposure, cameras and projection:
- Wikipedia, APEX system (ASA PH2.5-1960, ISO 2720:1974): https://en.wikipedia.org/wiki/APEX_system
- Nikon Z 8 Reference Guide, Exposure: https://onlinemanual.nikonimglib.com/z8/en/exposure_32.html
- Fujifilm X-T30 manual: Specifications https://fujifilm-dsc.com/en/manual/x-t30/technical_notes/spec/, Exposure Compensation https://fujifilm-dsc.com/en/manual/x-t30/taking_photo/exposure/index.html, Camera Displays https://fujifilm-dsc.com/en/manual/x-t30/about_this_camera/display/index.html
- Wikipedia, Pinhole camera model: https://en.wikipedia.org/wiki/Pinhole_camera_model

Lamps and art:
- UN Regulation No 7 (position and stop lamps), via lexaris: https://lexaris.de/book/version/documentflat/head/2059171
- YCAM, Ryoji Ikeda, test pattern [nº1] (2008): https://special.ycam.jp/datamatics/en/testpattern.html

Repo: `CATALOG.md` (brief, Apple Vision row, Flash and telemetry, maths row, siblings), `CLUSTER_PROMPT.md`, `docs/design/families/adas-hud.md`, `docs/design/TOKENS.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs` and `trail.rs`, `crates/fh6-kit/src/cluster.rs`, `tokens.rs`, `paint.rs`, `painter.rs`, `scene.rs`, `shape.rs`; sibling notes `ar_nav_wayfinder/RESEARCH.md`, `geodesic_well/RESEARCH.md`, `vision_spatial_glass/RESEARCH.md` (branch `origin/claude/project-thread-cx5bbu`); PREBUILD.md and kits.rs on `origin/claude/project-thread-ib67x9` (read through the GitHub connector).
