# TreadSeismograph: research note

Build #63, catalog row 42, category Apple Vision, Target `concept`, family ADAS & HUD, views cockpit and hood, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on the linked page on 2026-11-28 (the page is named in the line and listed in section 10). **Computed** means worked out here with `python3 -I` and numpy, inputs shown. **Our reading** is a conclusion or proposal for this dash, open to the direction check. Anything not confirmed says "unconfirmed" and what step 1 must check.

Rules carried over: family `docs/design/families/adas-hud.md` (a state machine, not scenery; one saturated hue for what is in the path, red only for imminent action; anything modelled is labelled as such). Category (CATALOG, Apple Vision): graphics fixed in the world or at two real depths; the brief's category note says the four ribbons are world-anchored graphics and there are no glass panes, so this dash stays an ink-and-stroke display. Any glass part (the puddle segment) obeys the glass rule: clear `fh6_kit::OpticalGlass`, no painted rim, no fresnel band.

**The headline correction.** Since main 60c99c9 the decoder reads all 88 fields of the FH6 Data Out list, including normalised and metric suspension travel, rumble-strip and puddle flags, surface rumble, tyre slip angle, slip ratio and combined slip per wheel. The catalog's maths row ("Suspension travel is not verified telemetry: until it is, the traces are this model driven by acceleration, labelled `MODEL`"), the brief's category note ("not verified yet") and its Risk line ("Rumble, puddle depth and wheel rotation speed are not decoded yet") are out of date. **The real per-wheel fields drive the four traces**, each labelled "decoded, offset confirmed at check C". The quarter-car model stays for two stated purposes only: (1) a fallback, labelled `MODEL`, when the suspension fields read a constant while the car moves (check C failed or the stream lacks them), and (2) the test oracle and drawing scale: it says what a real trace contains (body motion near 1.4 Hz, wheel hop near 12 Hz) so the gain, the clamp and the baseline filter are chosen from physics, not taste.

## 1. The benchmark

**One benchmark: the Göttingen record of the 1906 San Francisco earthquake, written by Wiechert's astatic horizontal seismograph on smoked paper** (Cited, USGS "A Seismogram of the 1906 Earthquake"; Steffen et al. 2014, Fig. 7). It is the most reproduced early seismogram, the same instrument recorded the 1989 Loma Prieta earthquake for a like-for-like comparison (Cited, USGS Loma Prieta comparison page), and the instruments are still running in the Erdbebenhaus built in 1902 (Cited, Steffen et al. 2014). What makes it recognisable:

| # | Feature | Source |
|---|---|---|
| B1 | **A needle scratching soot.** The signal is "written on an endless sheet of smoked paper"; the writing point is the "writing index" or needle | Cited, Steffen et al. 2014 |
| B2 | **The trace is light on dark.** A needle that removes soot leaves a pale line on a black ground (the Ewing seismograph of 1881 likewise had needles "scratch" traces on a glass disc "heavily covered with soot") | Cited for the scratching (Berkeley Seismo Blog); the colour of the Göttingen image is **unconfirmed**: step 1 views R1 and R3 at 1:1 |
| B3 | **Time marks are gaps.** "Time marks are scratched on the paper every minute by lifting the writing index" | Cited, Steffen et al. 2014 |
| B4 | **Quiet line, then the quake.** Small wiggles from half an inch in are the P waves; large wiggles halfway along are the S waves; the record spans about 1,600 s (26 min) | Cited, USGS 1906 seismogram page |
| B5 | **It went off-scale.** "The instrument subsequently went off-scale when surface waves arrived" | Cited, USGS 1906 seismogram page |
| B6 | **Mechanical magnification.** 200 times by a lever system on the horizontals (a 17 t pendulum filled with baryte), 160 times on the vertical | Cited, Steffen et al. 2014 |
| B7 | **A weight-driven drum.** The paper "runs around a cylinder by a weight-driven clock", is changed daily and is fixed in methylated spirit and shellac | Cited, Steffen et al. 2014 |
| B8 | **The shape of a quake.** It "begins very abruptly and gradually tapers out"; a rockfall is a teardrop | Cited, PNSN helicorder tour |

How a later drum looks, for the stylus pods and the ruling (the helicorder, the instrument most people picture):

| # | Feature | Source |
|---|---|---|
| H1 | A pen shifts across a revolving drum, writing a helix that reads, laid flat, as lines in a book: left to right, top to bottom; each line 15 minutes, four lines an hour; the vertical lines are added time intervals | Cited, USGS "What is a Drum Recorder?" |
| H2 | Geotech Helicorder RV-301B: heat stylus on heat-sensitive paper, or ink pen; paper 96.5 × 30 cm; drum 10 to 90 min per revolution; pen translation 0.55 to 45 mm per revolution; line width 0.127 mm average; rectilinear pen 50 mm deflection, curvilinear pen 100 mm; pen lift and pen pressure controls; flat ±1 dB from dc to 20 Hz | Cited, Geotech RV-301B datasheet |
| H3 | At 15 min a revolution the 965 mm sheet moves past the pen at 64.3 mm/min, 96 lines fill 24 hours, and a 300 mm sheet allows at most 3.1 mm between lines, so a large quake (50 mm deflection) overwrites a dozen neighbouring lines | Computed: 965 ÷ 15; 24 × 60 ÷ 15; 300 ÷ 96 |
| H4 | Directly driven pens swing on an arc, so charts carry curvilinear printed scales; markers include capillary ink pens, fibre pens, heated styli on thermal paper and electric styli | Cited, Wikipedia "Chart recorder" |
| H5 | **A chart sampled by distance is real.** Babbage's dynamometer car (1838 or 1839): the paper advance "was geared to the wheels", with "about a dozen pens connected with a bridge" each marking its own curve | Cited, Wikipedia "Chart recorder", quoting Babbage |

H5 grounds both of this dash's odd ideas in one real object: the chart moves with the wheels (one sample per 0.5 m) and a row of pens rides a bridge (the ten stylus pods). **Better target?** The helicorder is more familiar but its lines are time, not distance, and its ink is dark on white; the Göttingen record matches a black OLED and the brief's hairline neutral ink. The benchmark stays the Göttingen 1906 record, with the helicorder and Babbage's car as the hardware references. The brief's other references keep a minor role: Craft's 1970 stacked plot of CP 1919 (318 MHz, pulses every 1.337 s, successive pulses stacked bottom to top; Cited, Scientific American blog) shows how several traces read stacked in depth with hidden lines, which is how four ribbons seen from a low camera overlap.

**Siblings, and how to tell this dash apart** (Our reading of their notes in `crates/fh6-clusters/src/clusters/`). `Lightpainter` draws one glowing light trail of the car's world path, curved like the road and lit; `GeodesicWell` is a grid surface bent by G; `ArNavWayfinder` puts navigation graphics on a predicted road. TreadSeismograph draws **four straight, unlit ink ribbons, one per wheel, whose shape is the wheel's data**, not the road's plan. So: the ribbons run straight back from the contact patches like chart paper (they never bend with yaw), they never glow, and they are scratched light-on-dark ink with minute-gap time marks. At thumbnail size it reads as four parallel seismograph lines, not a trail.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| R1 | The benchmark: Göttingen record of the 1906 San Francisco earthquake, P then S, about 26 min | https://earthquake.usgs.gov/earthquakes/events/1906calif/18april/images/gotNS0_small.gif | https://earthquake.usgs.gov/earthquakes/events/1906calif/18april/seismogram.php |
| R2 | The same instrument's 1906 and 1989 Loma Prieta records compared (figures from Wald and others) | unknown | https://earthquake.usgs.gov/earthquakes/events/1906calif/18april/got_seismogram_lp.php |
| R3 | Fig. 7: the 1906 record on the astatic horizontal seismograph | unknown (in the PDF) | https://hgss.copernicus.org/articles/5/1/2014/hgss-5-1-2014.pdf |
| R4 | Fig. 5: smoking the paper | unknown (in the PDF) | same as R3 |
| R5 | Fig. 8: removing a smoked paper from the seismographs (2005); Fig. 6: the seismograph room about 1905 | unknown (in the PDF) | same as R3 |
| R6 | Helicorder drums on display at the UAF Geophysical Institute, about 2003 (USGS photo, courtesy AVO/USGS) | unknown; the page has a "Full Resolution" link | https://avo.alaska.edu/image/view/6655 |
| R7 | Geotech Helicorders (photos on the USGS explainer) | unknown | https://earthquake.usgs.gov/monitoring/seismograms/about.php |
| R8 | An analog drum record: flat quiet lines and one earthquake (public domain) | https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/thumbnails/image/classic_seis.gif | https://www.usgs.gov/media/images/analog-seismogram-recording |
| R9 | Ewing's 1881 smoked-glass disc seismogram, two concentric scratched rings | unknown | https://seismo.berkeley.edu/blog/2018/03/08/today-in-earthquake-history-oldest-seismogram-1881.html |
| R10 | Helicorder examples: rockfall (teardrop) beside earthquake (abrupt onset) | unknown | https://assets.pnsn.org/OUTED/VIRTTOURS/helicorder.html |
| R11 | Geotech RV-301B product photo and specification | unknown (in the PDF) | https://www.alphageofisica.com.br/geotech/geo_instrument/ds-rv301b_br.pdf |
| R12 | Polygraph chart recorder and circular chart photos | unknown | https://en.wikipedia.org/wiki/Chart_recorder |
| R13 | Craft's Fig. 5.37, CP 1919 stacked plot (reproduced with permission; reference only) | unknown | https://www.scientificamerican.com/blog/sa-visual/pop-culture-pulsar-the-science-behind-joy-division-s-unknown-pleasures-album-cover/ |
| R14 | Quarter-car model, body-bounce and wheel-hop figures (from Gillespie ch. 5) | unknown | https://bamason2.github.io/ttc066-module/notes/Section_5.html |
| R15 | Rumble strip dimension diagrams (shoulder, centre line, edge line) | unknown | https://highways.dot.gov/safety/rwd/keep-vehicles-road/rumble-strips/design-construction |

Drive `references` folder: https://drive.google.com/drive/folders/1SlbVGepOlqnlG5jA5ykaW3lalvkpQmli (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\tread_seismograph\references\`), with `SOURCES.md`. No image bytes were saved from here; the PC fetches R1 and R8 by direct URL and the rest from their pages. R13 is a permission-reproduced figure: reference only, never traced.

## 3. How the real thing behaves, with motion notes

A seismograph has no start-up animation and no shift lights, so every state below is **Our reading**, built from B1 to B8 and H1 to H5, with TOKENS motion rules.

| State | Ribbons (four wheels) | Stylus pods and rpm stylus | Readouts |
|---|---|---|---|
| Start-up | The needles drop onto the paper one by one (FL, FR, RL, RR, 80 ms apart): a short pen-down tick at each contact patch, then flat lines. Nothing scrolls until the car moves | Pods fade in outside-in at idle level; the rpm stylus settles from the left stop with no overshoot | Gear and speed fade in |
| Idle (stopped) | Still. One sample per 0.5 m means a parked car writes nothing (brief); the last 128 m stays on the paper | The rpm stylus jitters at idle and its 1.5 s trace scrolls up (time-driven, so it moves when the ribbons do not) | Static |
| Cruise | Quiet lines with faint body motion and occasional wheel hop teeth, like the flat lines before P in B4 | Pods follow rpm | Speed changes |
| Pull to the limiter | Rear ribbons squat (travel up), any wheelspin widens the driven pair into caution slip bands (brief) | Pods fill to the shift colour at the shift mark | |
| Limiter | Unchanged | Only the pod strip strobes, 10 Hz at 50% duty (2 Hz breath in gentle mode); the rpm trace clips flat at the right stop, "off-scale" like B5 | |
| Gear change | All four needles lift for one sample: a 0.5 m gap across the ribbons, a time mark like B3 (section 7) | Stylus drops back; pods empty and refill | Gear digit swaps |
| Braking | Fronts dive (travel up), rears extend; lock-up turns the front pair into flat warning dashes (brief) | | |
| Drift | Slip angle smears the ribbons sideways, rear pair widest; colour only for slip | | |
| Kerb strike | Only the touched wheels' ribbons burst into teeth: abrupt onset, taper out (B8), inkMuted, no glow | | |
| Airborne | All four wheels at full stretch: needles lift, the ribbons break, and the gap's length is the real jump length (section 5) | | |
| Reverse, neutral | Paper keeps its direction (a drum does not reverse); see section 6 | | R or N |
| Shut-down or stale | The app hides the dash; on return, the paper is as it was | | |

Motion rules (Our reading): the ribbons move only by scrolling with distance; no easing, no springs, no glow, no bloom; the newest sample appears at the contact patch at once (a pen has no lag worth drawing; H2 is flat to 20 Hz, above the 12 Hz wheel hop).

## 4. The maths and physics

**The quarter-car model** (Cited, Gillespie, Fundamentals of Vehicle Dynamics, ch. 5, via the Oxford Brookes TTC066 notes; the same two equations are in `fluid-maths.json`):

m_s z_s″ = −k_s(z_s − z_u) − c_s(z_s′ − z_u′)
m_u z_u″ = k_s(z_s − z_u) + c_s(z_s′ − z_u′) − k_t(z_u − z_r)

with suspension travel z_s − z_u. The notes give the usual approximations: body bounce with the springs in series, ride rate K_bb = k_s k_t ÷ (k_s + k_t), ω = √(K_bb ÷ m_s), damping ratio ζ = c_s ÷ √(4 K_bb m_s), typically 0.2 to 0.4; wheel hop with the springs in parallel, ω = √((k_s + k_t) ÷ m_u), "expected in the range 11 to 13 Hz" (Cited). Their large-saloon example: 300 kg, 30 kg, 20 and 160 kN/m, 1,500 N s/m (Cited).

**The catalog row checks out** (Computed, m_s 300 kg, m_u 40 kg, k_s 25 kN/m, k_t 200 kN/m):

| Quantity | Value |
|---|---|
| Exact 2-DOF undamped modes (eigenvalues of M⁻¹K) | **1.36865 Hz and 11.94657 Hz**, so the row's 1.369 and 11.947 Hz are right |
| Body-bounce approximation, K_bb = 22,222 N/m | 1.36979 Hz (error +0.08%) |
| Body with k_s alone | 1.45288 Hz (+6.2%) |
| Wheel-hop approximation, k_s + k_t | 11.93662 Hz (−0.08%) |
| Wheel hop with k_t alone | 11.25395 Hz (−5.8%) |
| Mode shapes | body mode: wheel moves 0.1126 of the body; hop mode: body moves 0.0150 of the wheel |
| Static deflection | suspension 117.7 mm, tyre 16.7 mm (g = 9.80665) |
| Saloon check (notes' values) | approximations 1.2252 Hz, ζ 0.325, 12.328 Hz; exact 1.2244 and 12.3358 Hz |

**Damping** (Computed from the 4 × 4 state matrix; |λ| is the undamped-equivalent frequency, ζ = −Re λ ÷ |λ|):

| c_s (N s/m) | ζ body, approx | ζ hop, approx c ÷ 2√((k_s+k_t)m_u) | Exact body: f, ζ, damped f_d | Exact hop: f, ζ, f_d |
|---|---|---|---|---|
| 1,000 | 0.1936 | 0.1667 | 1.3771, 0.1531, 1.3609 | 11.8732, 0.1721, 11.6960 |
| **1,500 (typical)** | 0.2905 | 0.2500 | **1.3881, 0.2310, 1.3506** | **11.7788, 0.2599, 11.3740** |
| 2,000 | 0.3873 | 0.3333 | 1.4046, 0.3108, 1.3350 | 11.6408, 0.3499, 10.9051 |
| 3,000 | 0.5809 | 0.5000 | 1.4597, 0.4797, 1.2807 | 11.2017, 0.5413, 9.4185 |

Note that the series approximation overstates body damping by about a quarter at these values (0.2905 against 0.2310 exact): a test should assert the exact eigenvalues, with the approximations as a separate, looser check (±1% on frequency).

**Proposed unit tests** (exact, no GPU): undamped modes 1.36865 and 11.94657 Hz (±1e-4); at c_s 1,500 N s/m, ζ 0.2310 and 0.2599, f_d 1.3506 and 11.3740 Hz (±1e-3); 256 × 0.5 m = 128 m; the bin logic below.

**What the model is for now** (Our reading). (1) The `MODEL` fallback: if all four suspension fields stay constant for 2 s while speed > 5 m/s, drive the 2-DOF model with the verified vertical acceleration as the body input and draw its z_s − z_u, labelled `MODEL`. (2) The drawing scale: at speed v a mode at f appears on the distance chart with wavelength v ÷ f. Body motion at 1.37 Hz is 10.2 m long at 50 km/h and 60.9 m at 300 km/h; wheel hop at 11.95 Hz is 1.16 m and 6.97 m (Computed). So in the 128 m window the body is two to twelve slow swells and the hop is the fine texture; the baseline filter (section 5) must pass both.

**One sample per 0.5 m with peak hold** (Computed unless marked).

| Speed | m/s | 128 m window lasts | m between packets at 60 fps | packets per 0.5 m bin |
|---|---|---|---|---|
| 10 km/h | 2.778 | 46.08 s | 0.046 | 10.8 |
| 50 km/h | 13.889 | 9.216 s | 0.231 | 2.16 |
| 108 km/h | 30.000 | 4.267 s | 0.500 | 1.00 |
| 300 km/h | 83.333 | 1.536 s | 1.389 | 0.36 |
| 400 km/h | 111.111 | 1.152 s | 1.852 | 0.27 |

- FH6 sends a packet per game frame ("at a rate equal to the game's frame rate", Cited, FH6 Data Out page), so the information spacing is v ÷ fps, not 0.5 m. Above 108 km/h at 60 fps (216 km/h at 120 fps) packets are sparser than bins: at 300 km/h only about one bin in three gets a packet. **The peak hold therefore runs per packet into its bin, and empty bins between two packets are filled** (linear for travel, carried for flags), so a one-packet kerb hit still marks its bin and never a gap that is not real.
- Memory: 4 wheels × 256 bins × 6 f32 channels (travel min, travel max, rumble peak, slip angle, slip ratio, flags) = 24,576 bytes; 4 strips × 256 × 2 = 2,048 vertices, the brief's "≈2k" (Computed).
- **Rumble strips alias, and it does not matter, because the game never sends their pitch.** A typical milled shoulder strip is 5 to 7 in wide at 12 in spacing, about 0.5 in deep (Cited, FHWA). At 0.3048 m pitch a 0.5 m sampler (spatial rate 2 /m, Nyquist pitch 1 m) folds 3.281 /m to 0.719 /m: a false 1.39 m pattern; a 0.25 m or 0.5 m pitch folds to zero (Computed). In time, the 12 in strip is 45.6 Hz at 50 km/h and 273 Hz at 300 km/h, above the 30 Hz Nyquist of a 60 fps stream at any normal speed (Computed). So the stream carries only an envelope: `WheelOnRumbleStrip` (a 0/1 flag) and `SurfaceRumble` (a non-dimensional force-feedback level; Cited, FH6 page). **The teeth are a drawing convention:** a zigzag at the chart's own limit (alternate bins up and down, a 1 m period), its amplitude the bin's peak surface rumble. Label it in the handover; do not imply the drawn pitch is the strip's. Race-circuit kerb ridge pitch was not found (unconfirmed; irrelevant for the same reason).

## 5. Telemetry mapping

`Signals` carries none of the per-wheel fields; the dash reads them from `FrameInput.telemetry` (`FH6TelemetryData`). The matrix row (`docs/TELEMETRY_USAGE_MATRIX.md`) lists only `rpm`, `max_rpm`, `gear`, `speed` and must grow to `suspension`, `suspension_m`, `surface_rumble`, `rumble_strip`, `puddle`, `tyre_slip`, `tyre_slip_ratio`, `tyre_temp`, `g_vert` and `velocity`. Field meanings are Cited from the FH6 Data Out page.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Chart advance | `speed_ms` × dt | verified | one bin per 0.5 m; stopped means still. `distance_traveled` (decoded, check C) is a cross-check only |
| Ribbon height ×4 | `normalized_suspension_travel_*` (0 = full stretch, 1 = full compression) | decoded, offset confirmed at check C | (travel − baseline) × gain, clipped flat at ±40 px (off-scale, B5); baseline a per-wheel mean with a 3 s time constant frozen when stopped (Our reading: passes body motion and hop, removes static sag) |
| Height in mm (optional label) | `suspension_travel_meters_*` | decoded, check C | real millimetres for a scale tick; the sign convention is unconfirmed |
| Teeth ×4 | `surface_rumble_*`, `wheel_on_rumble_strip_*` | decoded, check C | bin peak of surface rumble → zigzag amplitude; flag → the burst is drawn even if rumble is small. Drawing convention, section 4 |
| Puddle segment ×4 | `wheel_in_puddle_*` | decoded, check C; **a flag, not a depth** (S32, "= 1 when wheel is in a puddle") | the segment's length is the real distance driven in water; it is clear `OpticalGlass` (water n 1.333, R₀ ≈ 0.020 computed by the kit), no painted rim |
| Lateral smear ×4 | `tire_slip_angle_*` | decoded, check C; **normalised, not an angle** ("= 0 means 100% grip and abs > 1.0 means loss of grip") | sideways offset = clamp(value, −2, 2) × k px; the body angle β = atan2(v_x, v_z) (verified) is the true-angle fallback for the whole car |
| Spin bands, lock dashes | `tire_slip_ratio_*` with `throttle`, `brake` | decoded, check C (sign for spin vs lock unconfirmed) | abs ratio > 1 and throttle > 0.1 → caution band on that ribbon; abs ratio > 1 with brake > 0.1 → warning dashes. Cross-check: wheel rotation speed × learned radius against speed |
| Thermal step at the patch | `tire_temp_*` | decoded, check C; **units not stated** on the FH6 page | shown only outside a window learned from the car's own warm cruise (no absolute window until check C fixes the unit) |
| Airborne gap | all four `normalized_suspension_travel_*` < 0.02 | decoded, check C | needles lift: no ink until a wheel loads again |
| Pods, rpm stylus, 1.5 s trace | `rpm`, `idle_rpm`, `max_rpm`, `shift_rpm` | verified | pods outside-in by shift fraction; 60 rpm hysteresis |
| Gear, speed | `gear`, `speed`, unit | verified | R, N, 1 to 10, 11+ as the number |
| `MODEL` fallback | `acceleration_y` | verified | quarter-car response, labelled `MODEL` (section 4) |

**What the game cannot send** (the benchmark's and references' parts; recommended first):

1. **The road profile itself** (the ground motion a seismograph records; Magic Body Control's road scanning). (a) **Recommended: the wheel's own record**: suspension travel is the road as filtered by the car, exactly what a real seismometer gives. (b) Nothing more: the brief already forbids a synthesised road.
2. **The true rumble-strip pitch.** (a) **Recommended: the chart-limit zigzag** scaled by surface rumble (section 4). (b) Solid inkMuted burst envelope with no teeth.
3. **Puddle depth** (the brief assumed a depth). (a) **Recommended: the glass segment's length** (distance in water, real). (b) Its thickness from speed while in water (the faster through, the bolder the segment), labelled as a style.
4. **Absolute tyre-temperature window.** (a) **Recommended: a learned window** from the car's own warm cruise. (b) Hide the thermal step until check C confirms the unit.
5. **Real time marks of a clock** (B3). (a) **Recommended: distance marks**: a needle lift every 100 m (a 0.5 m gap) on all four ribbons, like the Wiechert minute marks. (b) Time marks every 10 s from `timestamp_ms` (verified) on the rpm trace only.
6. **Seismic phases (P, S, surface waves).** (a) **Recommended: none on screen**; the kerb burst's abrupt onset and taper is the analogy. (b) Nothing.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** guard the shift fraction; with max ≤ idle + 500, park the rpm stylus at the left stop and pods off.
- **12,000+ rpm and 4,500 rpm diesels:** the scale follows the car's max rpm; no tick labels needed. **EVs:** single gear, idle 0: the stylus rests at the left stop; the ribbons work unchanged.
- **Reverse:** a drum does not reverse; the chart advances by |speed|, gear R shows, and the paper keeps its direction (Our reading; open question 3). **Neutral, gear above 10:** N, and the number.
- **mph and km/h, hp and kW:** speed digits only; the chart advances in metres whatever the unit.
- **Limiter bounce (about 50 rpm a frame):** hysteresis on pods and digits; the rpm trace clips at the right stop.
- **Spikes and crashes:** a crash is an off-scale burst, clipped flat at 40 px on the touched wheels (B5), never scaled; one-frame spikes keep their bin only.
- **Airborne:** the gap rule; on landing, the bottoming spike is clipped. FH6 jumps can be long: a 60 m jump erases nearly half the window into a clean gap, which is honest and striking.
- **Stale or paused stream:** the app hides the dash; bins are kept.
- **Suspension fields stuck at 0:** after 2 s moving, switch to `MODEL` with a Titillium label, and say so in the handover.
- **Palette extremes, random palettes:** ribbons are fixed neutral ink; only caution and warning (fixed) colour them; pods use the palette's primary and shift roles.
- **Font swap:** gear and speed only; nothing on the ribbons is text.
- **Cockpit and hood:** both keep the low chase view; hood scales the ribbons to the hood envelope and keeps the 40 px clamp in its own scale.
- **Reduced-flash mode:** pods breathe at 2 Hz; nothing else ever flashes.
- **Colour-only cues and colour vision:** spin is a widened band, lock is a dashed line, puddle is a glass segment, kerb is teeth: each has a shape as well as a colour.

## 7. Signature moments

**Limiter (fixed rule: only the pod strip strobes, 10 Hz at 50% duty; 2 Hz breath in gentle mode).** (a) **Recommended: off-scale.** The rpm stylus hits its right stop and its trace runs flat there, as the Göttingen pen went off-scale (B5), while only the pods strobe. (b) The stylus head's tip shows a heated-stylus glow while pinned (no flash, a steady change). 

**Gear change.** (a) **Recommended: the time-mark lift.** All four needles lift for one bin, leaving a 0.5 m gap across the ribbons at the exact place of the shift, like the Wiechert minute marks (B3); the gaps then scroll back at road speed, so the driver can count the last shifts on the paper. (b) A hairline cross-rule across the four ribbons at the shift, like the time lines added to helicorder displays (H1). (c) The rpm stylus's trace shows the drop as a vertical step; no extra effect.

**Kerb strike** (the brief's moment): only the touched wheels burst, abrupt onset and taper (B8), inkMuted, no glow.

## 8. What it needs from the 4K library

No kit: `kits.rs` on `origin/claude/project-thread-ib67x9` (PR #18) lists TreadSeismograph among the dashes with nothing layout-independent to make (procedural only by the brief); there is no `assets/clusters/tread_seismograph/prebuild/manifest.json` on that branch (read through the GitHub connector, since this run used no git commands). Shared parts it can reuse: `assets/glass/blue_noise_128.png` (dither for the 40% tail fade at alpha ≤ 140); the kit's `OpticalGlass` for the puddle segment. CLUSTER_PROMPT asks every dash for at least one bespoke ComfyUI and one bespoke Blender asset, so:

LIBRARY GAP: smoked-paper soot ground, seamless 4096², luminance, modulation ≤ 3%, fine carbon-black grain with faint smoke-density swirls; the near-black paper the ribbons are scratched into (B1, B2); ComfyUI SDXL (organic surface).
LIBRARY GAP: stylus pod sprite for the 48 × 14 px pods (4× master), a pen-carriage arm in polished steel with a capillary pen tip, pen-up (unlit) and pen-down (lit) keys plus G-swing; grounds the pods in Babbage's pen bridge and the helicorder pen lift (H2, H5); Blender.
LIBRARY GAP: rpm stylus head, 64 px at 1:1 (256 px master), a heated-stylus tip on a short arm with an emissive tip variant for the pinned state (H2, H4); Blender.
LIBRARY GAP: shellac varnish sheen, seamless 2048² roughness and normal, very low relief, for a faint G-light gloss on the fixed record (B7); asset-forge Calc or ComfyUI.

## 9. Departures and open questions for the board

1. **Catalog correction (maths row, category note, Risk line):** the per-wheel fields are decoded since 60c99c9; the real fields drive the traces and the quarter-car is the `MODEL` fallback and test oracle only (headline and section 4).
2. **Catalog correction (brief's Telemetry line):** puddle is a flag, not a depth, and tyre slip angle is normalised, not an angle (FH6 page). The glass segment's length, not its depth, is the data.
3. **Reverse:** paper direction fixed (proposed) or reversed? A drum never reverses; reversing would erase the record.
4. **Baseline:** 3 s mean (proposed) shows bumps and kills sag; raw travel would also show dive, squat and roll as offsets. Board picks, maybe an `AppConfig` option.
5. **Puddle segment and the glass rule:** the brief's "fresnel rim" must be the computed Fresnel of `OpticalGlass`, never a painted band (CATALOG glass rule).
6. **Catalog inconsistency:** CATALOG line 78 lists TreadSeismograph as a "Motorsport-category dash from another family"; it is Apple Vision. The lead decides whether the Motorsport trait (strict grid, exact data) still applies.
7. **Two chart drives:** the ribbons move by distance and the rpm trace by time (1.5 s). Keep them visibly different (vertical scroll for rpm, toward the viewer for ribbons), as the brief has it.
8. **Clip, do not scale:** a hard 40 px clip (off-scale, B5) instead of soft compression, so a crash reads like the benchmark.
9. **Ribbons do not bend with yaw** (section 1), to stay apart from `Lightpainter`.

## 10. Sources

Benchmark and seismographs
- USGS, A Seismogram of the 1906 Earthquake: https://earthquake.usgs.gov/earthquakes/events/1906calif/18april/seismogram.php
- USGS, 1906 compared to Loma Prieta: https://earthquake.usgs.gov/earthquakes/events/1906calif/18april/got_seismogram_lp.php
- Steffen, Brunk, Leven and Wedeken (2014), From San Francisco to Tōhoku: 111 yr of continuous earthquake recording in Göttingen, Hist. Geo Space Sci. 5, 1 to 10: https://hgss.copernicus.org/articles/5/1/2014/ (PDF https://hgss.copernicus.org/articles/5/1/2014/hgss-5-1-2014.pdf)
- Berkeley Seismological Laboratory, Historical Seismic Records (smoked paper on rotating drums, Wiechert, 1910): https://seismo.berkeley.edu/seismo.paper.records.html
- Berkeley Seismo Blog, Oldest Seismogram 1881: https://seismo.berkeley.edu/blog/2018/03/08/today-in-earthquake-history-oldest-seismogram-1881.html
- USGS, What is a Drum Recorder?: https://earthquake.usgs.gov/monitoring/seismograms/about.php
- USGS, Analog Seismogram Recording: https://www.usgs.gov/media/images/analog-seismogram-recording
- PNSN, Helicorders: https://assets.pnsn.org/OUTED/VIRTTOURS/helicorder.html
- AVO, Helicorders at UAF: https://avo.alaska.edu/image/view/6655
- Geotech Helicorder RV-301B datasheet: https://www.alphageofisica.com.br/geotech/geo_instrument/ds-rv301b_br.pdf

Chart recorders and stacked plots
- Wikipedia, Chart recorder: https://en.wikipedia.org/wiki/Chart_recorder
- Christiansen (2015), Pop Culture Pulsar, Scientific American blog: https://www.scientificamerican.com/blog/sa-visual/pop-culture-pulsar-the-science-behind-joy-division-s-unknown-pleasures-album-cover/

Vehicle dynamics and roads
- Oxford Brookes TTC066 notes, Section 5 Ride Dynamics (condensed from Gillespie, Fundamentals of Vehicle Dynamics, ch. 5): https://bamason2.github.io/ttc066-module/notes/Section_5.html. Gillespie, Milliken and Jazar themselves were not opened (unconfirmed: step 1 checks Gillespie ch. 5 directly).
- FHWA, Rumble Strips Design and Construction: https://highways.dot.gov/safety/rwd/keep-vehicles-road/rumble-strips/design-construction

Telemetry
- Forza Support, Forza Horizon 6 Data Out Documentation: https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation
- Repo: `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, `docs/TELEMETRY_USAGE_MATRIX.md`, `docs/specs/optics.md`, `docs/design/TOKENS.md`, `docs/design/families/adas-hud.md`, `program/phases/07-cluster-factory/CATALOG.md`; `tools/asset-forge/src/prebuild/kits.rs` on `claude/project-thread-ib67x9`.

## 11. Ahead of the build (orch-apple-vision, 2026-12-01)

**Complete (2026-12-08).** Started 2026-12-01 and paused under the pace rule; closed on 2026-12-08 by the sub-section 11.10 below (what remains open there needs the real game, the coordinator or the board). 11.9 is the 2026-12-01 list, kept as written; 11.10 supersedes it.

Step 1 done ahead of the build thread by the Apple Vision orchestrator. Same labels as above: **Cited** (URL, read 2026-12-01 unless it says otherwise), **Computed** (inputs shown; worked with `node` in a scratchpad outside the repo, not Python), **Our reading**. Sections 1 to 10 stay as written; where this section differs, this section wins.

### 11.1 Facts checked and corrected

| # | Fact | Label and source | Note on sections 1 to 10 |
|---|---|---|---|
| F1 | The 1906 Göttingen record: small wiggles from half an inch in are the P waves, large wiggles halfway along are the S waves, the record spans about 1,600 s (26 min), and the instrument "went off-scale when surface waves arrived". The page does not name the instrument, smoked paper or the magnification. | Cited: [USGS 1906 seismogram](https://earthquake.usgs.gov/earthquakes/events/1906calif/18april/seismogram.php) | B4 and B5 confirmed. B1, B3, B6 and B7 rest on the Steffen et al. PDF alone. |
| F2 | Steffen et al. 2014: the abstract confirms Wiechert seismographs in Göttingen; the PDF text could not be extracted on this pass (compressed streams, no PDF tool on the PC). | Cited: [HGSS abstract page](https://hgss.copernicus.org/articles/5/1/2014/) | B1, B3, B6, B7: carried from the 2026-11-28 read, not re-read. |
| F3 | Drum recorders write a helix that reads, laid flat, left to right and top to bottom; 15 min a line, four lines an hour; the vertical lines were "added to indicate equal intervals of time". | Cited: [USGS, What is a Drum Recorder?](https://earthquake.usgs.gov/monitoring/seismograms/about.php) | H1 confirmed. |
| F4 | A Wood-Anderson recorder's synchronous motor drives its drum at a constant 1 mm per second. | Cited: Commons file caption from the Bureau of Reclamation (photo 05 below) | New. A paper speed for the rpm trace's feel: this dash's 1.5 s trace is a fast chart. |
| F5 | Quarter-car approximations: body bounce K_bb = K_s K_t ÷ (K_s + K_t), ζ = C_s ÷ √(4 K_bb M), "0.2 to 0.4"; wheel hop √((K_s + K_t) ÷ m), "Expected in the range 11 – 13 Hz"; example 300 kg, 30 kg, 20 and 160 kN/m, 1,500 N s/m. | Cited: [Oxford Brookes TTC066 Section 5](https://bamason2.github.io/ttc066-module/notes/Section_5.html) | Section 4 confirmed. Gillespie itself still not opened. |
| F6 | Undamped 2-DOF modes **1.36865 Hz and 11.94657 Hz** (m_s 300 kg, m_u 40 kg, k_s 25 kN/m, k_t 200 kN/m; roots of m_s m_u λ² − (k_s m_u + (k_s + k_t) m_s) λ + k_s k_t = 0, f = √λ ÷ 2π). Approximations 1.36979 and 11.93662 Hz. At c_s 1,500 N s/m: body f 1.3881, ζ 0.2310, f_d 1.3506 Hz; hop f 11.7788, ζ 0.2599, f_d 11.3740 Hz. Static deflection 117.7 mm and 16.7 mm. | Computed (closed form for the modes; Durand-Kerner on the damped quartic) | Every figure in section 4 reproduced to the digits given. Body wavelength at 50 km/h is 10.15 m (section 4 rounds it to 10.2). |
| F7 | A damper velocity histogram needs a logging rate of at least about 500 Hz per channel (1,000 Hz professional); road-racing bins of about 20 mm/s over ±250 mm/s; low speed 5 to 25 mm/s, high speed 25 to 200 mm/s, kerb strikes above 200 mm/s; MoTeC i2 Pro has unlimited suspension velocity histograms, i2 Standard a limited one. | Cited (search summary) of [HP Academy, damping histogram](https://www.hpacademy.com/courses/professional-motorsport-data-analysis/damper-analysis-damping-histogram/) and the MoTeC i2 page; bins and bands read on the HP Academy page | New. FH6 sends one packet a frame (60 to 120 Hz), far under 500 Hz: **no damper-velocity histogram on this dash**. Suspension position traces (what this dash draws) are what a 60 Hz stream supports. |
| F8 | Suspension position sign conventions differ between loggers (a forum user read extension as compression). | Cited (search summary) of the [MoTeC forum](https://forum.motec.com.au/viewtopic.php?p=13898) | Supports section 5: check C settles FH6's sign; the FH6 page's definition (0 = full stretch, 1 = full compression) is the only source. |
| F9 | The FH6 Data Out page answered 403 to a fetch on 2026-12-01. Its field meanings (packet per game frame; puddle a 0/1 flag; slip angle normalised; tyre temp unit not stated) are carried from the 2026-11-28 read; the decoder's own doc comments (`crates/fh6-core/src/telemetry.rs` lines 77 to 115) say the same. | Repo read | Section 5 stands. |
| F10 | visionOS: "Avoid anchoring content to the wearer's head ... anchor content in people's space"; "Provide visual cues that accurately communicate the depth of your content"; "In general, avoid adding depth to text"; refocusing between depths "too often or quickly can be tiring"; depth is for "large, important elements". | Cited: [Apple HIG, Spatial layout](https://developer.apple.com/design/human-interface-guidelines/spatial-layout) | New. Grounds 11.6: the ribbons sit in depth, the gear, speed and pods stay flat on one screen plane, and there are only two depths. |
| F11 | The cockpit envelope is (1200, 1515) to (2640, 2075), anchor (1920, 1835); the **hood envelope is (1040, 1540) to (2800, 1940)**, anchor (1920, 1760). | Repo read: `crates/fh6-kit/src/tokens.rs` lines 412 to 416 and `data/design_tokens.json` `layout` | Correction to the orchestrator's brief, which put the hood envelope's top at y 1560. |
| F12 | Family palette `adasHud`: primary #3B82F6, secondary #94A3B8, accent #38BDF8, shift #978DFC; fixed go #2BE37A, caution #FFB020, warning #FF2D3A, ink #F4F7FB (inkMuted alpha 158, inkLabel 120, inkGhost 16). | Repo read: `data/design_tokens.json` | Confirmed. |
| F13 | CATALOG's glass section still lists TreadSeismograph as "A Motorsport-category dash from another family" (now line 88, not 78). | Repo read, `program/phases/07-cluster-factory/CATALOG.md` | Section 9 Q6 stays open: a catalog fix for the coordinator. |
| F14 | At 1:1 world scale a 128 m record seen from a low camera collapses: with the cockpit geometry in 11.6 (eye 1.2 m, focal 820 px, nearest sample 3.0 m away), the last 60% of the record (z 54 to 131 m) fills 11 px of height, and a 40 px clip at the near end is 2.2 px at z 54 m and 0.9 px at the far end. | Computed: y = 1712 + 820 × 1.2 ÷ z; amplitude 40 × 3.0 ÷ z | New and important for the board: either shorten what is drawn or scale the paper (11.6, D2). |

### 11.2 Telemetry: what the per-wheel fields really are today

All are decoded at the offsets of the official field list (`crates/fh6-core/src/telemetry.rs`); none is verified against the real game. The 20 golden packets cover only the fields `mock-udp` writes, and none of these is among them (`tests/golden/packets/05.json` read); `mock-udp` writes none of them (grep). So every per-wheel channel is "decoded, offset confirmed at check C", as section 5 says.

| Channel | Field (bytes) | In `Signals`? | Matrix key | Verified? |
|---|---|---|---|---|
| Suspension travel, normalised | `normalized_suspension_travel_*` (68 to 80) | no: read `FrameInput.telemetry` | `suspension` | no (check C) |
| Suspension travel, metres | `suspension_travel_meters_*` (196 to 208) | no | `suspension_m` | no |
| Slip ratio | `tire_slip_ratio_*` (84 to 96) | no | `tyre_slip_ratio` | no; sign for spin vs lock unconfirmed |
| Wheel rotation speed | `wheel_rotation_speed_*` (100 to 112) | no | `wheel_speed` | no; unit (rad/s in Forza titles) unconfirmed |
| Rumble strip flag | `wheel_on_rumble_strip_*` (116 to 128, i32) | no | `rumble_strip` | no |
| Puddle flag | `wheel_in_puddle_*` (132 to 144, i32) | no | `puddle` | no; a flag, not a depth |
| Surface rumble | `surface_rumble_*` (148 to 160) | no | `surface_rumble` | no; non-dimensional |
| Slip angle, normalised | `tire_slip_angle_*` (164 to 176) | no | `tyre_slip` | no; normalised, not degrees |
| Tyre temperature | `tire_temp_*` (268 to 280) | no | `tyre_temp` | no; unit not stated |
| Body slip, yaw rate, position, speed, rpm, gear | `Signals` | yes | various | speed, rpm, gear, idle/max rpm verified on the goldens; yaw rate and position not in the goldens |

Findings:
- **No hardcoded stand-in exists today** (the module is the scaffold). The risk is in the brief's `MODEL` fallback: it must be labelled `MODEL` on screen and switch on only by the stuck-field rule of section 6; anything else would break AGENTS.md rule 2.
- The matrix row lists only `rpm`, `max_rpm`, `gear`, `speed`; the build adds `suspension`, `surface_rumble`, `rumble_strip`, `puddle`, `tyre_slip`, `tyre_slip_ratio`, `tyre_temp`, and `throttle`, `brake` (the spin and lock bands need them), plus `wheel_speed` only if the lock cross-check is drawn. `dash_gates` probes each with fixed values (`crates/fh6-clusters/tests/dash_gates.rs` lines 190 to 205), so the ribbons must change the frame for each.
- `review::STATES` and `sequence_frame` leave every per-wheel field at zero except the wet state's puddles (`crates/fh6-clusters/src/review.rs` lines 101 to 160); the 4 review renders would show four flat lines. The `dash_gates` scenarios do set suspension to a plausible reading (`docs/TELEMETRY_USAGE_MATRIX.md`, Inputs). The build asks the coordinator for a review pre-roll that writes suspension, rumble and slip into the review packets (a shared `review.rs` change) and labels it in the handover, as WindshieldHud asked for position.

### 11.3 Reference photos fetched

Into `D:\FH6\dashes\tread_seismograph\references\` with `SOURCES.md` (licence, author, size and what each shows, read from the Commons API on 2026-12-01). Image files only; nothing was run.

Eight saved: `01_tohoku_2011_drum_seismogram_weston.jpg` (CC BY-SA 3.0), `02_drum_seismograph_recording_weston.jpg` (CC BY-SA 3.0), `03_wiechert_seismograph.jpg` (PD), `04_wiechert_vertical_cwb.jpg` (CC BY-SA 3.0), `05_wood_anderson_drum_recorder.jpg` (CC BY-SA 2.0), `09_helicorder_dayplot_nicobar_2005.jpg` (PD), `10_usgs_gottingen_1906_ns.gif` (R1, USGS, 482 × 99) and `11_usgs_analog_drum_record.gif` (R8, USGS, 307 × 99). Three Commons files answered 429 and were not fetched (Kinemetrics seismograph, Kipp & Zonen chart recorder, Rebeur-Paschwitz 1889 records; listed in `SOURCES.md`, error pages renamed `FAILED_429_*.html`). None was viewed at 1:1 on this pass, so B2 (the colour of the Göttingen trace) is still unconfirmed. R2 to R7 and R9 to R15 (figures inside pages and PDFs) were not fetched.

### 11.4 Five-golden benchmark inspection (`docs/DESIGN_BAR.md` §1)

Read from `tests/golden/images/` (1920 × 1080 envelope crops viewed downscaled; 1:1 not assessed here). Findings and yes/no only.

- **`Gt7HoodPro` (hood):** daylight legibility by black keylines, no box; dark-until-alert strip. Carries over? **yes**: gear and speed get the keyline (tokens `type.keyline.alpha` 230) because they sit over the ribbons; the pod strip stays dark until its first stage. **no** for its plinth and tyre-car icon.
- **`BoschDdu`:** strict grid, tabular figures, LED caps. **yes** for tabular speed and the exact threshold frames of the pods. **no** for the bezel, caps and tiles: nothing here is hardware but the stylus pods.
- **`LiquidGlass`:** true-black separation, light under glass. **yes** for true black (nothing lit but strokes, digits and pods). Glass only in the puddle segment, through `OpticalGlass` (category glass rule).
- **`RetroCyber`:** phosphor and period display tech. **no**: this dash's period object is paper and a stylus, drawn as strokes, not a lit display.
- **`PorscheAnalog`:** Blender hardware depth. **no** quality reference (TJX, 2026-12-01: "amater hour"); the stylus pods are the only Blender part.
- Extra, the family's shipped dash **`TeslaAdas`**: chase-camera road with cars and side columns. TreadSeismograph **must not** share it: no road surface, no lanes, no cars, no ego model, no side columns (11.7).

### 11.5 Kit and prebuild reuse gate (pre-Penpot)

- `KPR1`: **yes**. No `assets/clusters/tread_seismograph/` folder and no `prebuild/manifest.json`; `program/phases/07-cluster-factory/PREBUILD.md` line 25 and `tools/asset-forge/src/prebuild/kits.rs` line 16 list TreadSeismograph as procedural only; `tools/asset-forge/src/recipes/tread_seismograph.rs` is the empty registered stub. Drive `tread_seismograph/prebuild/`: NOT ASSESSED (not opened; the Drive `references\` folder holds only `SOURCES.md` and `FETCHED.md`).
- `KPR2`: **yes**. Ribbons: `Shape::Polyline` strokes (`crates/fh6-kit/src/shape.rs` line 513) over fixed `[Vec2; N]` buffers projected with `fh6_kit::perspective::Camera25::chase`; teeth as the same polyline; spin bands as `Shape::Polygon`; lock dashes as `Shape::line` segments; puddle segment `fh6_kit::OpticalGlass` (`paint.rs` line 587, water n 1.333); pods `common::shift::draw_pod` with `PodShape` rect; limiter `anim::Strobe::LIMITER` (10 Hz, 50%) and `StrobeClock`; `anim::Hysteresis` for pods and digits; legibility under gear and speed by the tokens keyline, not a `Pool`; dither `assets/glass/blue_noise_128.png`; MSDF fonts `assets/fonts/saira-condensed`, `saira`, `titillium-web`. No fluid, particles, mesh or bloom.
- `KPR3`: **yes**. `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::shift::{PodStyle, draw_pod, LimiterCue}`, `common::label::{shy, logo_zone, micro_label}`, `common::VirtualLight` (only if the stylus sprite takes the G-swing), `review.rs` states and sequence. Not reused: `common::adas_road::AdasRoad` (TeslaAdas' skeleton), `common::tyre_slip::TyreSlipQuad` (a 2D quad, the wrong form here), `common::tach::TachBar` (its fill is not a stylus with a trace; check whether it can draw only the scale ticks before writing new ones). `housing.rs`: no housing.
- `KPR4`: **yes**, nothing queued yet. Section 8's four library gaps stay: smoked-paper soot ground (ComfyUI), stylus pod sprite and rpm stylus head (Blender, through `tools/asset-forge/src/hero/` `part.rs`, `mat.rs` polished steel, `rig.rs`), shellac sheen. Finding: the soot ground behind the ribbons must keep luminance modulation ≤ 3% and must not be static-bright (DESIGN_BAR §4, `visual-review static`); on true black at that level it may not be visible at all, so the board decides whether it earns its place before any ComfyUI job.
- `KPR5`: **yes**, two justified departures to record: (a) a ring-buffer projector that writes the four ribbons into fixed arrays each frame (no kit helper does this; small and private to the dash); (b) splitting each 256-point ribbon into chunks of about 32 points, each a separate `Polyline` at a stepped alpha, because `Polyline` has one paint per shape (no per-vertex alpha, so the 40% fade needs steps) and an SDF polyline's per-pixel cost grows with its point count. No new optical effect.
- `KPR6` to `KPR9`: NOT ASSESSED (closing-stage checks; no assets exist).

### 11.6 Geometry worked for the board (Our reading, Computed where marked)

**D1, which way the camera looks.** The brief has a low forward chase camera with the ribbons running "back toward the viewer". The record lies behind the car, so between camera and car only a few metres of it can show, and the newest sample (at the contact patch) is the smallest and farthest. Proposed instead: **the camera sits low in front of the car looking back over the footprint**, so each ribbon starts large at its contact patch at the bottom of the envelope and recedes toward a vanishing point, exactly like paper leaving a drum. Then the newest, most important sample is the biggest, the 40 px clip is measured where it matters, and the 40% fade coincides with the far, compressed end. The board shows both and picks.

**D2, paper scale.** At 1:1 (F14) the far 60% of 128 m is under 11 px tall. Options: (a) **1:1 world anchoring, draw 256 bins, accept that the far half is a fading hairline** (honest, simplest, truly world-anchored: each sample stays where the wheel wrote it); (b) paper at 1:4 (depth = 3 m + d ÷ 4), so 128 m spans 32 m of depth, the far end at y ≈ 1743 with a 3.6 px clip (Computed). Proposed: (a), because the category's trait is world anchoring and (b) makes the paper slide at a quarter of road speed, which reads as wrong against the footprint.

**Lanes.** Front and rear wheels of a side share a track line, so at true positions a front ribbon runs over its rear wheel's. Proposed: four chart lanes at lateral −2.0, −0.9, +0.9, +2.0 m (FL, RL, RR, FR: fronts outside), each fed by a 1 px leader from its real contact patch on the footprint.

**Cockpit numbers** (Computed: y = 1712 + 820 × 1.2 ÷ z, x = 1920 + 820 × X ÷ z; vanishing point (1920, 1712)):

| z (m) | y | lane x (FL, RL, RR, FR) | 40 px clip becomes |
|---|---|---|---|
| 3.0 (newest) | 2040 | 1373, 1674, 2166, 2467 | 40 px |
| 5.7 | 1885 | 1632, 1791, 2049, 2208 | 21 px |
| 13.0 | 1788 | 1794, 1863, 1977, 2046 | 9 px |
| 23.0 | 1755 | 1849, 1888, 1952, 1991 | 5 px |
| 54.2 (fade starts at 60% of 128 m) | 1730 | 1890 … 1950 | 2 px |
| 131 (oldest) | 1720 | 1907 … 1933 | 0.9 px |

The nearest 0.5 m bin is 47 px deep. Hood (y = 1640 + 900 × 0.9 ÷ z, newest at z 2.89 m, y 1920; lanes 1298, 1640, 2200, 2542 at the newest bin; vanishing point (1920, 1640)).

**Depth proof (category).** Two depths only (F10): the ribbons and footprint on the ground plane (depth 2), and gear, speed, pods and the rpm scale on the screen plane (depth 1). The camera sways laterally with lateral G (±0.15 m on the `light` spring): the newest ribbon ends move 41 px, the vanishing point under 1 px, the depth-1 readouts not at all (Computed: 820 × 0.15 ÷ 3.0; ÷ 131). That parallax is the category's proof and must show in the 60-frame sequence.

### 11.7 What keeps it apart (Our reading)

- vs `Lightpainter`: one glowing 3D path seen from a high fixed camera over 2 km, width = speed, lit. Here four unlit hairlines, straight (they never bend with yaw), 128 m, seen from the ground, colour only for slip and lock.
- vs `GeodesicWell`: a lit lattice floor bent by G with a puck. Here no grid, no surface; only four lines and a 1 px footprint. Both briefs put their pods at y −292: keep this dash's pods 48 × 14 rectangles (pen carriages), GeodesicWell's are 20 px round.
- vs `SimInputTrace`: flat 2D traces of driver inputs, scrolling right to left by time in a box. Here per-wheel road traces, by distance, in perspective, with no box.
- vs `CymaticResonanceField`: a tilted plate with sand on nodal lines; nothing in common but the tilt: here no plate edge, no particles.
- vs `TeslaAdas`, `ArNavWayfinder`, `WindshieldHud`: no road surface, lanes, cars, arrows or predicted path; the ribbons show only what each wheel felt.
- Thumbnail test: four converging pale lines from the bottom edge to one vanishing point, a gear in the gap between the inner pair, a short pod bar above.

### 11.8 The build thread can skip

- Re-checking the quarter-car figures (F6) and the benchmark's USGS facts (F1, F3).
- Fetching photos: they are in `D:\FH6\dashes\tread_seismograph\references\` with `SOURCES.md`.
- The 5-golden inspection and the pre-Penpot reuse gate (11.4, 11.5); it reruns `KPR6` to `KPR9` at closing.
- Looking for a damper-velocity histogram element (F7: the stream is too slow).
- Working out the projection numbers (11.6) for the board.

### 11.9 Open

1. Board picks D1 (camera looks back, proposed) and D2 (1:1, proposed) and the lane order.
2. Section 9 Q3 to Q8 stay open for the board (reverse, baseline, puddle glass, Motorsport trait, two chart drives, clip).
3. Coordinator: the CATALOG line 88 fix (F13), the matrix row, and the review pre-roll for per-wheel fields (11.2).
4. Check C on the real game: offsets, the suspension sign, the slip-ratio sign for spin against lock, the tyre-temperature unit, wheel rotation speed unit.
5. Steffen et al. PDF details (B1, B3, B6, B7) to re-read with a PDF reader; Gillespie ch. 5 still unopened.
6. This file’s numbering: section 10 is Sources and this is 11; nothing to renumber.
7. Not done under the pace rule: the three 429 photos; R2 to R7 and R9 to R15; viewing the saved photos at 1:1 (B2); the Drive `prebuild/` folder (`KPR1`); a 1:1 read of the five goldens; the Penpot board itself.

### 11.10 Closed on 2026-12-08 (orch-apple-vision)

Files are in `D:\FH6\dashes\tread_seismograph\references\` with `SOURCES.md`. Labels as above.

**Closed**
- **B1, B3, B6, B7 re-read in the Steffen et al. PDF** (the PDF text extracted this time with `pdftotext`; F2 is closed). Cited, [Steffen et al. 2014](https://hgss.copernicus.org/articles/5/1/2014/hgss-5-1-2014.pdf), page 5: the signal "is then magnified 200 times by a mechanical lever system and written on an endless sheet of smoked paper (Fig. 5), which runs around a cylinder by a weight-driven clock"; "Time marks are scratched on the paper every minute by lifting the writing index ('needle') off the paper"; "The smoked paper is changed daily" and fixed "by immersion in a solution of methylated spirit and shellac"; the vertical instrument is magnified 160 times. All four stand as section 1 has them. The paper does not give a paper speed in mm per minute (searched: none), so the only drum speed we have is F4's 1 mm per second (Wood-Anderson).
- **B2 corrected (the colour of the record).** Our reading of R1 (`10_usgs_gottingen_1906_ns.gif`, viewed at 1:1, 482 × 99): the USGS image is a **red trace on white**, one 1 px line, flat then abrupt, with no soot ground and no time marks visible; it is a modern reproduction, not the smoked sheet. Cited (Steffen) that the original is on smoked paper, but no photo of the Göttingen original was found, so "light line on a black ground" stays **our adaptation for a true-black OLED, not what the benchmark shows**. The honest wording for the board: the dash inverts a dark-ink-on-pale-paper record to pale ink on black.
- **Our reading: what the drum record looks like** (all saved photos viewed, 01, 05, 07, 08, 09, 10, 11). The ink traces are hairlines, about 1 to 2 px at 1:1 on the 3840 px Weston photo, in a near-black brown-grey ink on cream paper; the quiet lines are almost straight, a hand-width apart (about 80 px at that scale), and a large event does not clip: its strokes sweep tall, curved and slanted (the pen arc, H4) and overwrite the neighbouring lines (matches H3). Time marks are tiny regular notches or square steps in the line itself, one per interval, on every line (Weston, drum seismogram 01) or pairs of ticks on a ruled baseline under the record (1889 records, 08; the helicorder 09 uses full-height vertical rules every 90 s with the minutes in the margin). Helicorder lines alternate colour (red, black) every fourth line to help the eye (09). Paper is cream to grey with a printed station stamp (01) and a printed grid on chart-recorder paper (07, 100 divisions across, chart-speed dial up to 1000 mm/min). The 1889 Potsdam trace is the odd one: a thick smeared band that thins and thickens with the signal. So: the "scratched hairline with minute gaps" is right for the Wiechert; the traces of this dash should keep a constant hairline weight, regular tick notches (a gap every 100 m is our adaptation), and may overwrite one another, but a hard 40 px clip (section 9 Q8) is a departure: real pens swing past their neighbours.
- **Three Commons photos fetched** (the 429 set; one request every 6 s, no error this time): `06_kinemetrics_seismograph.jpg` (CC BY-SA 3.0), `07_kipp_zonen_chart_recorder.jpg` (CC BY-SA 3.0, Wusel007), `08_rebeur_paschwitz_1889_records.png` (CC BY-SA 4.0, 1,920 px thumbnail). R9 and R10 are in-page figures; not fetched (budget of three image downloads spent).
- **Quarter-car and Göttingen facts** need no more work (F1, F5, F6 stand).

**Still open, and why**
1. Board picks D1 (camera looks back), D2 (1:1 paper scale) and the lane order, plus section 9 Q3 to Q8: the Penpot board decides (the board is the next step, not research). New input for Q8: the real record overwrites neighbours instead of clipping (above).
2. Coordinator: the CATALOG line 88 fix (F13), the matrix row, the review pre-roll for per-wheel fields (11.2).
3. Check C on the real game: field offsets, suspension sign, slip-ratio sign for spin against lock, tyre-temperature unit, wheel rotation speed unit. Needs the game; carried forward to the build thread.
4. Gillespie, Fundamentals of Vehicle Dynamics ch. 5: a book, not on the public web; the TTC066 notes that condense it are Cited (F5). Carried forward as unconfirmed.
5. R2 to R7 and R9 to R15 as in-page or in-PDF figures: not needed for the dash's design; the Steffen Fig. 7 colour could be read from the PDF if the board wants it (the PDF is cached in the orchestrator's tool results, not in `references\`).
6. The Drive `prebuild/` folder (`KPR1`) and the 1:1 read of the five goldens: need the PC session at the build thread's step 1; the Penpot board itself is not research.
7. The three `FAILED_429_*.html` files stay in `references\` (instruction: leave them).

## 12. Motion: gaps (not verified) (build chat, 2026-12-22)

Constants of `motion.rs` and `record.rs` that have no source. Each is this chat's own choice, to be judged on the sequence and in the real game.

| Constant | Value | Why this value | Check |
|---|---|---|---|
| `LIFT_S`, `RISE_S`, `FALL_S` | 0.055 s up, 0.016 s to rise, 0.035 s to fall | A pen lifter is a small solenoid; a lift of about 0.1 s in all is long enough to leave a gap in the first metres of record | the upshift frames of the sequence |
| `STEP` | 0.10 m per g, at most 0.15 m | The eye leans like a driver's head; at 0.15 m the front row moves 41 px in the cockpit view and stays inside the envelope | the drift state, both views |
| `STROBE_FLOOR` | 0.2 of the light in the strobe's dark half | A still of the dark half must not look like the shift picture | `flash` audit over 21 frames or more |
| `paper_blur` | grain gone by 3 m/s, spokes a disc by 1.5 m/s | One 10 mm grain cell or one spoke pitch per frame at 60 Hz is where the eye loses it | the run-up from standstill |
| `FULL_SWING` | 0.25 of the stroke takes a pen to its stop | A kerb must reach the stop and a smooth road must not be flat | the real game: suspension travel on a road, a kerb and a jump |
| `ROUGH`, `KERB` | 0.35; 0.55 plus 0.45 | How far the teeth reach at full `surface_rumble`; the teeth are a drawing convention | the real game, on gravel and on a kerb |
| `SILENT_S` | 2 s, then 8 s once the fields have moved | Calls the quarter-car model (`MODEL`) when the packet's suspension fields stand still while driving | the real game: never shown if the fields work |

Not drawn: tyre temperature. The unit of `tire_temp` is not confirmed, and a colour on the record would claim one.

## 13. Housing in the wheel delete (build chat, 2026-12-22)

TJX, 2026-12-16: "yes each scrim and dash fit is custom for each dash we make".

**What it stands on.** The recorders are hardware inside the scene, not a case round it, and the dash has none of its own. In the cockpit view it therefore stands on the family's black OLED glass panel under the hood lip, over the factory dials, as `VisionSpatialGlass` does (Lead · Design's rule: a screen gets black glass). Orchestrator · Scrim & dash fit builds the panel and `housing::shown` decides when it draws. Unlit glass is `#000000`, so the paper runs out into the dark at the horizon and on both sides, as it does on the board. There is no panel in the hood and chase views.

**What the glass has to enclose** (measured on the board frames of round 3 at 11 of 255 or brighter, at the full sideways step to either side):

| View | Marks, local px | Size | Glass with 12 px to spare |
|---|---|---|---|
| Cockpit | x -714 to 717, y -309 to 231 | 1431 x 540 | 1455 x 564 |
| Binnacle box | x -572 to 563, y -248 to 242 | 1135 x 490 | the box itself: 1200 x 540, corners 80; at least 21 px free at its edge |

**The box.** The cockpit's recorders at 0.86 under the same horizon, the instruments set larger, no wheel labels. The view steps sideways by 0.05 m at most there (0.15 m in the cockpit), or the front uprights would run into the box's round corners.

**Which cars need the box.** Gear 170 px and speed 112 px keep the floors of 72 and 36 px down to a scale of 0.43. By the fit table of 2026-12-22 a dash of this size gets about 0.37 in the GT-R (box), 0.45 in the 992 and 0.67 or more in the Subaru, the Skyline and the Alpine (full layout).

**Open, for Orchestrator · Scrim & dash fit.** The panel's one cover-glass reflection lies in its upper third, and that is where this dash has its rpm rail, gear, speed and logo (y -309 to -108). No reflection may cross a reading, so here it has to stay in the two empty fields beside the belts (about x 350 to 700, y -90 to 60, and its mirror) or be left out.

## Recovered category research (historical, PR #84)

Source commit: `c7c41b1578cb36a0729c92c12cff262add91438c`, original research blob: `37e8620d1008824b4dbea48581dbdb55e293dc46`. The earlier category research below contains useful photographic observations, citations, calculations and prebuild evidence missing from this rewritten page. It records the earlier design only; current TASK, AGENTS, spec and later recorded review decisions govern. Earlier action items, board choices, approvals, and statements that an older section wins are not reinstated. No visual sign-off or fresh validation is implied.

````markdown
## 11. Ahead of the build (orch-apple-vision, 2026-12-01)

**Complete (2026-12-08).** Started 2026-12-01 and paused under the pace rule; closed on 2026-12-08 by the sub-section 11.10 below (what remains open there needs the real game, the coordinator or the board). 11.9 is the 2026-12-01 list, kept as written; 11.10 supersedes it.

Step 1 done ahead of the build thread by the Apple Vision orchestrator. Same labels as above: **Cited** (URL, read 2026-12-01 unless it says otherwise), **Computed** (inputs shown; worked with `node` in a scratchpad outside the repo, not Python), **Our reading**. Sections 1 to 10 stay as written; where this section differs, this section wins.

### 11.1 Facts checked and corrected

| # | Fact | Label and source | Note on sections 1 to 10 |
|---|---|---|---|
| F1 | The 1906 Göttingen record: small wiggles from half an inch in are the P waves, large wiggles halfway along are the S waves, the record spans about 1,600 s (26 min), and the instrument "went off-scale when surface waves arrived". The page does not name the instrument, smoked paper or the magnification. | Cited: [USGS 1906 seismogram](https://earthquake.usgs.gov/earthquakes/events/1906calif/18april/seismogram.php) | B4 and B5 confirmed. B1, B3, B6 and B7 rest on the Steffen et al. PDF alone. |
| F2 | Steffen et al. 2014: the abstract confirms Wiechert seismographs in Göttingen; the PDF text could not be extracted on this pass (compressed streams, no PDF tool on the PC). | Cited: [HGSS abstract page](https://hgss.copernicus.org/articles/5/1/2014/) | B1, B3, B6, B7: carried from the 2026-11-28 read, not re-read. |
| F3 | Drum recorders write a helix that reads, laid flat, left to right and top to bottom; 15 min a line, four lines an hour; the vertical lines were "added to indicate equal intervals of time". | Cited: [USGS, What is a Drum Recorder?](https://earthquake.usgs.gov/monitoring/seismograms/about.php) | H1 confirmed. |
| F4 | A Wood-Anderson recorder's synchronous motor drives its drum at a constant 1 mm per second. | Cited: Commons file caption from the Bureau of Reclamation (photo 05 below) | New. A paper speed for the rpm trace's feel: this dash's 1.5 s trace is a fast chart. |
| F5 | Quarter-car approximations: body bounce K_bb = K_s K_t ÷ (K_s + K_t), ζ = C_s ÷ √(4 K_bb M), "0.2 to 0.4"; wheel hop √((K_s + K_t) ÷ m), "Expected in the range 11 – 13 Hz"; example 300 kg, 30 kg, 20 and 160 kN/m, 1,500 N s/m. | Cited: [Oxford Brookes TTC066 Section 5](https://bamason2.github.io/ttc066-module/notes/Section_5.html) | Section 4 confirmed. Gillespie itself still not opened. |
| F6 | Undamped 2-DOF modes **1.36865 Hz and 11.94657 Hz** (m_s 300 kg, m_u 40 kg, k_s 25 kN/m, k_t 200 kN/m; roots of m_s m_u λ² − (k_s m_u + (k_s + k_t) m_s) λ + k_s k_t = 0, f = √λ ÷ 2π). Approximations 1.36979 and 11.93662 Hz. At c_s 1,500 N s/m: body f 1.3881, ζ 0.2310, f_d 1.3506 Hz; hop f 11.7788, ζ 0.2599, f_d 11.3740 Hz. Static deflection 117.7 mm and 16.7 mm. | Computed (closed form for the modes; Durand-Kerner on the damped quartic) | Every figure in section 4 reproduced to the digits given. Body wavelength at 50 km/h is 10.15 m (section 4 rounds it to 10.2). |
| F7 | A damper velocity histogram needs a logging rate of at least about 500 Hz per channel (1,000 Hz professional); road-racing bins of about 20 mm/s over ±250 mm/s; low speed 5 to 25 mm/s, high speed 25 to 200 mm/s, kerb strikes above 200 mm/s; MoTeC i2 Pro has unlimited suspension velocity histograms, i2 Standard a limited one. | Cited (search summary) of [HP Academy, damping histogram](https://www.hpacademy.com/courses/professional-motorsport-data-analysis/damper-analysis-damping-histogram/) and the MoTeC i2 page; bins and bands read on the HP Academy page | New. FH6 sends one packet a frame (60 to 120 Hz), far under 500 Hz: **no damper-velocity histogram on this dash**. Suspension position traces (what this dash draws) are what a 60 Hz stream supports. |
| F8 | Suspension position sign conventions differ between loggers (a forum user read extension as compression). | Cited (search summary) of the [MoTeC forum](https://forum.motec.com.au/viewtopic.php?p=13898) | Supports section 5: check C settles FH6's sign; the FH6 page's definition (0 = full stretch, 1 = full compression) is the only source. |
| F9 | The FH6 Data Out page answered 403 to a fetch on 2026-12-01. Its field meanings (packet per game frame; puddle a 0/1 flag; slip angle normalised; tyre temp unit not stated) are carried from the 2026-11-28 read; the decoder's own doc comments (`crates/fh6-core/src/telemetry.rs` lines 77 to 115) say the same. | Repo read | Section 5 stands. |
| F10 | visionOS: "Avoid anchoring content to the wearer's head ... anchor content in people's space"; "Provide visual cues that accurately communicate the depth of your content"; "In general, avoid adding depth to text"; refocusing between depths "too often or quickly can be tiring"; depth is for "large, important elements". | Cited: [Apple HIG, Spatial layout](https://developer.apple.com/design/human-interface-guidelines/spatial-layout) | New. Grounds 11.6: the ribbons sit in depth, the gear, speed and pods stay flat on one screen plane, and there are only two depths. |
| F11 | The cockpit envelope is (1200, 1515) to (2640, 2075), anchor (1920, 1835); the **hood envelope is (1040, 1540) to (2800, 1940)**, anchor (1920, 1760). | Repo read: `crates/fh6-kit/src/tokens.rs` lines 412 to 416 and `data/design_tokens.json` `layout` | Correction to the orchestrator's brief, which put the hood envelope's top at y 1560. |
| F12 | Family palette `adasHud`: primary #3B82F6, secondary #94A3B8, accent #38BDF8, shift #978DFC; fixed go #2BE37A, caution #FFB020, warning #FF2D3A, ink #F4F7FB (inkMuted alpha 158, inkLabel 120, inkGhost 16). | Repo read: `data/design_tokens.json` | Confirmed. |
| F13 | CATALOG's glass section still lists TreadSeismograph as "A Motorsport-category dash from another family" (now line 88, not 78). | Repo read, `program/phases/07-cluster-factory/CATALOG.md` | Section 9 Q6 stays open: a catalog fix for the coordinator. |
| F14 | At 1:1 world scale a 128 m record seen from a low camera collapses: with the cockpit geometry in 11.6 (eye 1.2 m, focal 820 px, nearest sample 3.0 m away), the last 60% of the record (z 54 to 131 m) fills 11 px of height, and a 40 px clip at the near end is 2.2 px at z 54 m and 0.9 px at the far end. | Computed: y = 1712 + 820 × 1.2 ÷ z; amplitude 40 × 3.0 ÷ z | New and important for the board: either shorten what is drawn or scale the paper (11.6, D2). |

### 11.2 Telemetry: what the per-wheel fields really are today

All are decoded at the offsets of the official field list (`crates/fh6-core/src/telemetry.rs`); none is verified against the real game. The 20 golden packets cover only the fields `mock-udp` writes, and none of these is among them (`tests/golden/packets/05.json` read); `mock-udp` writes none of them (grep). So every per-wheel channel is "decoded, offset confirmed at check C", as section 5 says.

| Channel | Field (bytes) | In `Signals`? | Matrix key | Verified? |
|---|---|---|---|---|
| Suspension travel, normalised | `normalized_suspension_travel_*` (68 to 80) | no: read `FrameInput.telemetry` | `suspension` | no (check C) |
| Suspension travel, metres | `suspension_travel_meters_*` (196 to 208) | no | `suspension_m` | no |
| Slip ratio | `tire_slip_ratio_*` (84 to 96) | no | `tyre_slip_ratio` | no; sign for spin vs lock unconfirmed |
| Wheel rotation speed | `wheel_rotation_speed_*` (100 to 112) | no | `wheel_speed` | no; unit (rad/s in Forza titles) unconfirmed |
| Rumble strip flag | `wheel_on_rumble_strip_*` (116 to 128, i32) | no | `rumble_strip` | no |
| Puddle flag | `wheel_in_puddle_*` (132 to 144, i32) | no | `puddle` | no; a flag, not a depth |
| Surface rumble | `surface_rumble_*` (148 to 160) | no | `surface_rumble` | no; non-dimensional |
| Slip angle, normalised | `tire_slip_angle_*` (164 to 176) | no | `tyre_slip` | no; normalised, not degrees |
| Tyre temperature | `tire_temp_*` (268 to 280) | no | `tyre_temp` | no; unit not stated |
| Body slip, yaw rate, position, speed, rpm, gear | `Signals` | yes | various | speed, rpm, gear, idle/max rpm verified on the goldens; yaw rate and position not in the goldens |

Findings:
- **No hardcoded stand-in exists today** (the module is the scaffold). The risk is in the brief's `MODEL` fallback: it must be labelled `MODEL` on screen and switch on only by the stuck-field rule of section 6; anything else would break AGENTS.md rule 2.
- The matrix row lists only `rpm`, `max_rpm`, `gear`, `speed`; the build adds `suspension`, `surface_rumble`, `rumble_strip`, `puddle`, `tyre_slip`, `tyre_slip_ratio`, `tyre_temp`, and `throttle`, `brake` (the spin and lock bands need them), plus `wheel_speed` only if the lock cross-check is drawn. `dash_gates` probes each with fixed values (`crates/fh6-clusters/tests/dash_gates.rs` lines 190 to 205), so the ribbons must change the frame for each.
- `review::STATES` and `sequence_frame` leave every per-wheel field at zero except the wet state's puddles (`crates/fh6-clusters/src/review.rs` lines 101 to 160); the 4 review renders would show four flat lines. The `dash_gates` scenarios do set suspension to a plausible reading (`docs/TELEMETRY_USAGE_MATRIX.md`, Inputs). The build asks the coordinator for a review pre-roll that writes suspension, rumble and slip into the review packets (a shared `review.rs` change) and labels it in the handover, as WindshieldHud asked for position.

### 11.3 Reference photos fetched

Into `D:\FH6\dashes\tread_seismograph\references\` with `SOURCES.md` (licence, author, size and what each shows, read from the Commons API on 2026-12-01). Image files only; nothing was run.

Eight saved: `01_tohoku_2011_drum_seismogram_weston.jpg` (CC BY-SA 3.0), `02_drum_seismograph_recording_weston.jpg` (CC BY-SA 3.0), `03_wiechert_seismograph.jpg` (PD), `04_wiechert_vertical_cwb.jpg` (CC BY-SA 3.0), `05_wood_anderson_drum_recorder.jpg` (CC BY-SA 2.0), `09_helicorder_dayplot_nicobar_2005.jpg` (PD), `10_usgs_gottingen_1906_ns.gif` (R1, USGS, 482 × 99) and `11_usgs_analog_drum_record.gif` (R8, USGS, 307 × 99). Three Commons files answered 429 and were not fetched (Kinemetrics seismograph, Kipp & Zonen chart recorder, Rebeur-Paschwitz 1889 records; listed in `SOURCES.md`, error pages renamed `FAILED_429_*.html`). None was viewed at 1:1 on this pass, so B2 (the colour of the Göttingen trace) is still unconfirmed. R2 to R7 and R9 to R15 (figures inside pages and PDFs) were not fetched.

### 11.4 Five-golden benchmark inspection (`docs/DESIGN_BAR.md` §1)

Read from `tests/golden/images/` (1920 × 1080 envelope crops viewed downscaled; 1:1 not assessed here). Findings and yes/no only.

- **`Gt7HoodPro` (hood):** daylight legibility by black keylines, no box; dark-until-alert strip. Carries over? **yes**: gear and speed get the keyline (tokens `type.keyline.alpha` 230) because they sit over the ribbons; the pod strip stays dark until its first stage. **no** for its plinth and tyre-car icon.
- **`BoschDdu`:** strict grid, tabular figures, LED caps. **yes** for tabular speed and the exact threshold frames of the pods. **no** for the bezel, caps and tiles: nothing here is hardware but the stylus pods.
- **`LiquidGlass`:** true-black separation, light under glass. **yes** for true black (nothing lit but strokes, digits and pods). Glass only in the puddle segment, through `OpticalGlass` (category glass rule).
- **`RetroCyber`:** phosphor and period display tech. **no**: this dash's period object is paper and a stylus, drawn as strokes, not a lit display.
- **`PorscheAnalog`:** Blender hardware depth. **no** quality reference (TJX, 2026-12-01: "amater hour"); the stylus pods are the only Blender part.
- Extra, the family's shipped dash **`TeslaAdas`**: chase-camera road with cars and side columns. TreadSeismograph **must not** share it: no road surface, no lanes, no cars, no ego model, no side columns (11.7).

### 11.5 Kit and prebuild reuse gate (pre-Penpot)

- `KPR1`: **yes**. No `assets/clusters/tread_seismograph/` folder and no `prebuild/manifest.json`; `program/phases/07-cluster-factory/PREBUILD.md` line 25 and `tools/asset-forge/src/prebuild/kits.rs` line 16 list TreadSeismograph as procedural only; `tools/asset-forge/src/recipes/tread_seismograph.rs` is the empty registered stub. Drive `tread_seismograph/prebuild/`: NOT ASSESSED (not opened; the Drive `references\` folder holds only `SOURCES.md` and `FETCHED.md`).
- `KPR2`: **yes**. Ribbons: `Shape::Polyline` strokes (`crates/fh6-kit/src/shape.rs` line 513) over fixed `[Vec2; N]` buffers projected with `fh6_kit::perspective::Camera25::chase`; teeth as the same polyline; spin bands as `Shape::Polygon`; lock dashes as `Shape::line` segments; puddle segment `fh6_kit::OpticalGlass` (`paint.rs` line 587, water n 1.333); pods `common::shift::draw_pod` with `PodShape` rect; limiter `anim::Strobe::LIMITER` (10 Hz, 50%) and `StrobeClock`; `anim::Hysteresis` for pods and digits; legibility under gear and speed by the tokens keyline, not a `Pool`; dither `assets/glass/blue_noise_128.png`; MSDF fonts `assets/fonts/saira-condensed`, `saira`, `titillium-web`. No fluid, particles, mesh or bloom.
- `KPR3`: **yes**. `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::shift::{PodStyle, draw_pod, LimiterCue}`, `common::label::{shy, logo_zone, micro_label}`, `common::VirtualLight` (only if the stylus sprite takes the G-swing), `review.rs` states and sequence. Not reused: `common::adas_road::AdasRoad` (TeslaAdas' skeleton), `common::tyre_slip::TyreSlipQuad` (a 2D quad, the wrong form here), `common::tach::TachBar` (its fill is not a stylus with a trace; check whether it can draw only the scale ticks before writing new ones). `housing.rs`: no housing.
- `KPR4`: **yes**, nothing queued yet. Section 8's four library gaps stay: smoked-paper soot ground (ComfyUI), stylus pod sprite and rpm stylus head (Blender, through `tools/asset-forge/src/hero/` `part.rs`, `mat.rs` polished steel, `rig.rs`), shellac sheen. Finding: the soot ground behind the ribbons must keep luminance modulation ≤ 3% and must not be static-bright (DESIGN_BAR §4, `visual-review static`); on true black at that level it may not be visible at all, so the board decides whether it earns its place before any ComfyUI job.
- `KPR5`: **yes**, two justified departures to record: (a) a ring-buffer projector that writes the four ribbons into fixed arrays each frame (no kit helper does this; small and private to the dash); (b) splitting each 256-point ribbon into chunks of about 32 points, each a separate `Polyline` at a stepped alpha, because `Polyline` has one paint per shape (no per-vertex alpha, so the 40% fade needs steps) and an SDF polyline's per-pixel cost grows with its point count. No new optical effect.
- `KPR6` to `KPR9`: NOT ASSESSED (closing-stage checks; no assets exist).

### 11.6 Geometry worked for the board (Our reading, Computed where marked)

**D1, which way the camera looks.** The brief has a low forward chase camera with the ribbons running "back toward the viewer". The record lies behind the car, so between camera and car only a few metres of it can show, and the newest sample (at the contact patch) is the smallest and farthest. Proposed instead: **the camera sits low in front of the car looking back over the footprint**, so each ribbon starts large at its contact patch at the bottom of the envelope and recedes toward a vanishing point, exactly like paper leaving a drum. Then the newest, most important sample is the biggest, the 40 px clip is measured where it matters, and the 40% fade coincides with the far, compressed end. The board shows both and picks.

**D2, paper scale.** At 1:1 (F14) the far 60% of 128 m is under 11 px tall. Options: (a) **1:1 world anchoring, draw 256 bins, accept that the far half is a fading hairline** (honest, simplest, truly world-anchored: each sample stays where the wheel wrote it); (b) paper at 1:4 (depth = 3 m + d ÷ 4), so 128 m spans 32 m of depth, the far end at y ≈ 1743 with a 3.6 px clip (Computed). Proposed: (a), because the category's trait is world anchoring and (b) makes the paper slide at a quarter of road speed, which reads as wrong against the footprint.

**Lanes.** Front and rear wheels of a side share a track line, so at true positions a front ribbon runs over its rear wheel's. Proposed: four chart lanes at lateral −2.0, −0.9, +0.9, +2.0 m (FL, RL, RR, FR: fronts outside), each fed by a 1 px leader from its real contact patch on the footprint.

**Cockpit numbers** (Computed: y = 1712 + 820 × 1.2 ÷ z, x = 1920 + 820 × X ÷ z; vanishing point (1920, 1712)):

| z (m) | y | lane x (FL, RL, RR, FR) | 40 px clip becomes |
|---|---|---|---|
| 3.0 (newest) | 2040 | 1373, 1674, 2166, 2467 | 40 px |
| 5.7 | 1885 | 1632, 1791, 2049, 2208 | 21 px |
| 13.0 | 1788 | 1794, 1863, 1977, 2046 | 9 px |
| 23.0 | 1755 | 1849, 1888, 1952, 1991 | 5 px |
| 54.2 (fade starts at 60% of 128 m) | 1730 | 1890 … 1950 | 2 px |
| 131 (oldest) | 1720 | 1907 … 1933 | 0.9 px |

The nearest 0.5 m bin is 47 px deep. Hood (y = 1640 + 900 × 0.9 ÷ z, newest at z 2.89 m, y 1920; lanes 1298, 1640, 2200, 2542 at the newest bin; vanishing point (1920, 1640)).

**Depth proof (category).** Two depths only (F10): the ribbons and footprint on the ground plane (depth 2), and gear, speed, pods and the rpm scale on the screen plane (depth 1). The camera sways laterally with lateral G (±0.15 m on the `light` spring): the newest ribbon ends move 41 px, the vanishing point under 1 px, the depth-1 readouts not at all (Computed: 820 × 0.15 ÷ 3.0; ÷ 131). That parallax is the category's proof and must show in the 60-frame sequence.

### 11.7 What keeps it apart (Our reading)

- vs `Lightpainter`: one glowing 3D path seen from a high fixed camera over 2 km, width = speed, lit. Here four unlit hairlines, straight (they never bend with yaw), 128 m, seen from the ground, colour only for slip and lock.
- vs `GeodesicWell`: a lit lattice floor bent by G with a puck. Here no grid, no surface; only four lines and a 1 px footprint. Both briefs put their pods at y −292: keep this dash's pods 48 × 14 rectangles (pen carriages), GeodesicWell's are 20 px round.
- vs `SimInputTrace`: flat 2D traces of driver inputs, scrolling right to left by time in a box. Here per-wheel road traces, by distance, in perspective, with no box.
- vs `CymaticResonanceField`: a tilted plate with sand on nodal lines; nothing in common but the tilt: here no plate edge, no particles.
- vs `TeslaAdas`, `ArNavWayfinder`, `WindshieldHud`: no road surface, lanes, cars, arrows or predicted path; the ribbons show only what each wheel felt.
- Thumbnail test: four converging pale lines from the bottom edge to one vanishing point, a gear in the gap between the inner pair, a short pod bar above.

### 11.8 The build thread can skip

- Re-checking the quarter-car figures (F6) and the benchmark's USGS facts (F1, F3).
- Fetching photos: they are in `D:\FH6\dashes\tread_seismograph\references\` with `SOURCES.md`.
- The 5-golden inspection and the pre-Penpot reuse gate (11.4, 11.5); it reruns `KPR6` to `KPR9` at closing.
- Looking for a damper-velocity histogram element (F7: the stream is too slow).
- Working out the projection numbers (11.6) for the board.

### 11.9 Open

1. Board picks D1 (camera looks back, proposed) and D2 (1:1, proposed) and the lane order.
2. Section 9 Q3 to Q8 stay open for the board (reverse, baseline, puddle glass, Motorsport trait, two chart drives, clip).
3. Coordinator: the CATALOG line 88 fix (F13), the matrix row, and the review pre-roll for per-wheel fields (11.2).
4. Check C on the real game: offsets, the suspension sign, the slip-ratio sign for spin against lock, the tyre-temperature unit, wheel rotation speed unit.
5. Steffen et al. PDF details (B1, B3, B6, B7) to re-read with a PDF reader; Gillespie ch. 5 still unopened.
6. This file’s numbering: section 10 is Sources and this is 11; nothing to renumber.
7. Not done under the pace rule: the three 429 photos; R2 to R7 and R9 to R15; viewing the saved photos at 1:1 (B2); the Drive `prebuild/` folder (`KPR1`); a 1:1 read of the five goldens; the Penpot board itself.

### 11.10 Closed on 2026-12-08 (orch-apple-vision)

Files are in `D:\FH6\dashes	read_seismograph
eferences\` with `SOURCES.md`. Labels as above.

**Closed**
- **B1, B3, B6, B7 re-read in the Steffen et al. PDF** (the PDF text extracted this time with `pdftotext`; F2 is closed). Cited, [Steffen et al. 2014](https://hgss.copernicus.org/articles/5/1/2014/hgss-5-1-2014.pdf), page 5: the signal "is then magnified 200 times by a mechanical lever system and written on an endless sheet of smoked paper (Fig. 5), which runs around a cylinder by a weight-driven clock"; "Time marks are scratched on the paper every minute by lifting the writing index ('needle') off the paper"; "The smoked paper is changed daily" and fixed "by immersion in a solution of methylated spirit and shellac"; the vertical instrument is magnified 160 times. All four stand as section 1 has them. The paper does not give a paper speed in mm per minute (searched: none), so the only drum speed we have is F4's 1 mm per second (Wood-Anderson).
- **B2 corrected (the colour of the record).** Our reading of R1 (`10_usgs_gottingen_1906_ns.gif`, viewed at 1:1, 482 × 99): the USGS image is a **red trace on white**, one 1 px line, flat then abrupt, with no soot ground and no time marks visible; it is a modern reproduction, not the smoked sheet. Cited (Steffen) that the original is on smoked paper, but no photo of the Göttingen original was found, so "light line on a black ground" stays **our adaptation for a true-black OLED, not what the benchmark shows**. The honest wording for the board: the dash inverts a dark-ink-on-pale-paper record to pale ink on black.
- **Our reading: what the drum record looks like** (all saved photos viewed, 01, 05, 07, 08, 09, 10, 11). The ink traces are hairlines, about 1 to 2 px at 1:1 on the 3840 px Weston photo, in a near-black brown-grey ink on cream paper; the quiet lines are almost straight, a hand-width apart (about 80 px at that scale), and a large event does not clip: its strokes sweep tall, curved and slanted (the pen arc, H4) and overwrite the neighbouring lines (matches H3). Time marks are tiny regular notches or square steps in the line itself, one per interval, on every line (Weston, drum seismogram 01) or pairs of ticks on a ruled baseline under the record (1889 records, 08; the helicorder 09 uses full-height vertical rules every 90 s with the minutes in the margin). Helicorder lines alternate colour (red, black) every fourth line to help the eye (09). Paper is cream to grey with a printed station stamp (01) and a printed grid on chart-recorder paper (07, 100 divisions across, chart-speed dial up to 1000 mm/min). The 1889 Potsdam trace is the odd one: a thick smeared band that thins and thickens with the signal. So: the "scratched hairline with minute gaps" is right for the Wiechert; the traces of this dash should keep a constant hairline weight, regular tick notches (a gap every 100 m is our adaptation), and may overwrite one another, but a hard 40 px clip (section 9 Q8) is a departure: real pens swing past their neighbours.
- **Three Commons photos fetched** (the 429 set; one request every 6 s, no error this time): `06_kinemetrics_seismograph.jpg` (CC BY-SA 3.0), `07_kipp_zonen_chart_recorder.jpg` (CC BY-SA 3.0, Wusel007), `08_rebeur_paschwitz_1889_records.png` (CC BY-SA 4.0, 1,920 px thumbnail). R9 and R10 are in-page figures; not fetched (budget of three image downloads spent).
- **Quarter-car and Göttingen facts** need no more work (F1, F5, F6 stand).

**Still open, and why**
1. Board picks D1 (camera looks back), D2 (1:1 paper scale) and the lane order, plus section 9 Q3 to Q8: the Penpot board decides (the board is the next step, not research). New input for Q8: the real record overwrites neighbours instead of clipping (above).
2. Coordinator: the CATALOG line 88 fix (F13), the matrix row, the review pre-roll for per-wheel fields (11.2).
3. Check C on the real game: field offsets, suspension sign, slip-ratio sign for spin against lock, tyre-temperature unit, wheel rotation speed unit. Needs the game; carried forward to the build thread.
4. Gillespie, Fundamentals of Vehicle Dynamics ch. 5: a book, not on the public web; the TTC066 notes that condense it are Cited (F5). Carried forward as unconfirmed.
5. R2 to R7 and R9 to R15 as in-page or in-PDF figures: not needed for the dash's design; the Steffen Fig. 7 colour could be read from the PDF if the board wants it (the PDF is cached in the orchestrator's tool results, not in `references\`).
6. The Drive `prebuild/` folder (`KPR1`) and the 1:1 read of the five goldens: need the PC session at the build thread's step 1; the Penpot board itself is not research.
7. The three `FAILED_429_*.html` files stay in `references\` (instruction: leave them).
````
