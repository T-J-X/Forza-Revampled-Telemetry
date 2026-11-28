# GeodesicWell: research note

Build #45, catalog row 40, category Apple Vision, Target `concept`, family ADAS & HUD, views cockpit and hood (cockpit anchor (1920, 1835), envelope −720, −320, 1440 × 560; hood anchor (1920, 1760), envelope −880, −220, 1760 × 400; `docs/design/TOKENS.md` Layout). Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on the linked page on 2026-11-28 (the page is named in the line and in section 10). **Computed** means worked out here with `python3 -I` and numpy, inputs shown. **Our reading** is a conclusion or proposal for this dash, open to the direction check. Anything not confirmed says "unconfirmed" and what step 1 must check.

Family rules carried over (`docs/design/families/adas-hud.md`): a state machine, not scenery; one saturated hue for what is in the path, red only for imminent action; anything predicted is drawn and labelled as predicted, never as sensor data; no fake traffic. Category rule (CATALOG, Apple Vision): graphics fixed to the world or at two real depths, shown by parallax. This dash has no glass panes, so it stays a stroke display.

## 1. The benchmark

**One benchmark: NASA's artist's concept of Gravity Probe B circling the Earth** (Commons file `GPB_circling_earth.jpg`, dated 18 May 2008, public domain as a NASA work). It is the most widely reused picture of "mass bends spacetime": the Earth sits in a smooth dip of a square lattice, the probe circling above. It beats the brief's other references as a benchmark for one reason that is on the file page itself: Commons flags the picture as disputed because its grid "looks like a Gaussian instead of power-law" (Cited, [Commons file page](https://commons.wikimedia.org/wiki/File:GPB_circling_earth.jpg)). That flaw is exactly this dash's surface, z = −D e^(−ρ²/(2s²)). So the visual review measures against a real, famous image of a Gaussian well, and the dash is honest about what it draws.

| # | What makes it recognisable | Label |
|---|---|---|
| B1 | A square (Cartesian) lattice, not polar rings, evenly spaced in plan and seen obliquely from above, so lines converge to a far vanishing region | Our reading of the image; step 1 checks it at 1:1 on the PC copy |
| B2 | The dip is smooth, has a rounded bottom and returns to flat at a finite distance, Gaussian in profile | Cited (Commons dispute note above) |
| B3 | The mass sits in the dip, the dip centred under it; nothing else on the sheet | Our reading |
| B4 | Thin, uniform, light lines on dark; they crowd together on the dip's far wall, where the slope foreshortens them, and spread on the near wall | Our reading; this crowding is the cue that sells depth (section 4) |
| B5 | A second GP-B picture, the mission logo, draws the frame-dragging twist as the grid itself swirling round the mass | Our reading of the logo (Commons/Wikipedia file `Gravity_Probe_B_logo_(KSC-03PD3038).jpg`); unconfirmed detail |
| B6 | No numbers, no labels on the sheet: the geometry is the message | Our reading |

**The lattice discipline (the brief's second reference, Oblivion 2013, screen graphics directed by Bradley G Munkowitz, GMUNK).** The graphic language brief "stressed functionality and minimalism" with "a bright, unified color palette" that reads on dark or bright backdrops, one consistent language across the Bubbleship cockpit, the light table and every HUD (Cited, [Motionographer, 19 Apr 2013](https://motionographer.com/2013/04/19/bradley-g-munkowitz-oblivion-screen-graphics/)). GMUNK explains "the use of a dot grid to hang all the design elements on", with thin details throughout (Cited, [HUDS+GUIS, 1 May 2013](https://www.hudsandguis.com/2013/05/02/oblivion-interface-design/)). **Our reading for this dash:** the lattice is not decoration but the grid everything hangs on. The puck, the ring, the pods and the readouts all sit on lattice nodes or lattice lines in plan (the gear's x = 0 is a lattice line, the ring's radius is a whole number of cells), and every stroke is one of two weights.

**Flamm's paraboloid stays as a contrast, not the benchmark.** It is the exact embedding of the Schwarzschild equatorial slice, w = 2√(r_s(r − r_s)), and Wikipedia says plainly it "should not be confused with a gravity well" and that no ordinary particle's worldline lies on it (Cited, [Schwarzschild metric, Flamm's paraboloid](https://en.wikipedia.org/wiki/Schwarzschild_metric)). Its shape is also wrong for a floor: it has a throat with a vertical wall at r = r_s and no bottom, and it rises without limit as r grows (section 4). The rubber-sheet picture is a metaphor for a potential well (Cited, [Wikipedia, "gravity well" section](https://en.wikipedia.org/wiki/Gravity_well)). So this dash never says "spacetime" or "gravity" on screen; the well is a picture of the force the driver feels.

**Better target?** None found. The GP-B concept art is the closest real image to the brief's floor; the Tesla FSD chase framing in the brief survives only as "the ego state is shown on the ego" (the puck), per the family.

**Sibling separation.** `ArNavWayfinder` is a first-person road with remembered gates and rails; this dash has no road, no gates and no vanishing-point ribbon. `VisionSpatialGlass` is four clear glass panes in a triptych; this dash has no glass. `ChronoEventHorizon` (Sci-Fi) has a small rank-4 Flamm funnel G meter with a test particle under an accretion disk; this dash's well is the whole Z4 floor, Gaussian, on a square lattice, with no disk, shadow or lensing. `Gt3RsApogee` is barred from any warped grid by its own brief ("`GeodesicWell` already owns the gravity-well lattice"). Our reading: the thumbnail test is "square lattice floor dented under a light puck"; no sibling has a lattice floor.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | THE BENCHMARK: GP-B concept art, Earth in a Gaussian-looking lattice dip | https://upload.wikimedia.org/wikipedia/commons/d/d1/GPB_circling_earth.jpg (derived from the file name) | [Commons](https://commons.wikimedia.org/wiki/File:GPB_circling_earth.jpg) |
| 2 | GP-B mission logo, curved grid with the frame-dragging twist | https://upload.wikimedia.org/wikipedia/commons/7/7a/Gravity_Probe_B_logo_%28KSC-03PD3038%29.jpg (derived) | [Wikipedia file page](https://en.wikipedia.org/wiki/File:Gravity_Probe_B_logo_(KSC-03PD3038).jpg) |
| 3 | Flamm's paraboloid, wireframe (contrast: throat, no bottom) | https://upload.wikimedia.org/wikipedia/commons/c/c2/Flamm%27s_paraboloid.svg (derived) | [Commons](https://commons.wikimedia.org/wiki/File:Flamm%27s_paraboloid.svg) |
| 4 | Flamm's paraboloid, side view | https://upload.wikimedia.org/wikipedia/commons/2/21/Flamm.svg (derived) | [Commons](https://commons.wikimedia.org/wiki/File:Flamm.svg) |
| 5 | Flamm's paraboloid, older raster render | https://upload.wikimedia.org/wikipedia/commons/2/26/Flamm%27s_paraboloid.jpg (derived) | [Commons](https://commons.wikimedia.org/wiki/File:Flamm%27s_paraboloid.jpg) |
| 6 | The Flamm plot in its article, with the "not a gravity well" caption | page figure | [Wikipedia](https://en.wikipedia.org/wiki/Schwarzschild_metric) |
| 7 | Torus with positive, negative and zero Gaussian curvature | page figure | [Wikipedia](https://en.wikipedia.org/wiki/Gaussian_curvature) |
| 8 | Oblivion screen graphics: Bubbleship cockpit, light table | page images | [Motionographer](https://motionographer.com/2013/04/19/bradley-g-munkowitz-oblivion-screen-graphics/) |
| 9 | Oblivion montage and the dot grid | page images, video | [HUDS+GUIS](https://www.hudsandguis.com/2013/05/02/oblivion-interface-design/) |
| 10 | GMUNK's Oblivion GFX portfolio | page images | [gmunk.com](https://gmunk.com/OBLIVION-GFX) |
| 11 | Grid aliasing and moiré in the mid distance; the phone-wire AA fix | page figures | [Golus, grid shader](https://bgolus.medium.com/the-best-darn-grid-shader-yet-727f9278b9d8) |
| 12 | WOLED RWBG subpixel layout and fringing | page figures | [PC Monitors](https://pcmonitors.info/articles/qd-oled-and-woled-fringing-issues/) |
| 13 | Sickness against oscillation frequency of optical flow | PDF figures | [Loughborough repository](https://repository.lboro.ac.uk/articles/journal_contribution/Frequency_characteristics_of_visually_induced_motion_sickness/9346865) |

Drive `references` folder (SOURCES.md lists every URL for the PC to fetch): https://drive.google.com/drive/folders/1lpU3M_6lLG4yBLhhmPvnvCsY3QetZ0Fr. No image bytes were saved by this cloud run. The five Commons direct URLs were derived from the file names by the Commons MD5 path rule and not opened; the PC confirms them on fetch.

## 3. How the real thing behaves, with motion notes

The benchmark is a still picture, and rubber-sheet demonstrations are not instruments, so every state below is **Our reading**, built on TOKENS motion rules (Cited from `docs/design/TOKENS.md`) and the vection rules of section 6.

- **Start-up.** Gear and speed live from frame 1. The lattice materialises outward from the puck by plan radius over 600 ms (`emphasizedDecelerate`), never by opacity of the whole sheet; the well starts flat because a parked car feels about 0 g. The ignition sweep (350 ms up, 300 ms down, first `IsRaceOn` 0 → 1 only) runs on the pods and the ring.
- **Idle.** Nothing moves: the lattice flows only with speed, so at 0 m/s it is still, and the well holds flat (TOKENS "idle is still"). Engine idle vibration does not reach the floor.
- **Cruise.** The lattice flows under the puck at true ground speed (cell size chosen by speed, section 6), the well is a shallow dent, the geodesic is nearly straight. Nothing else moves.
- **Pull to the limiter.** Felt force points backward, so the well slides behind the puck (0.5 σ per g) and deepens with |G|; the puck rides the forward slope. Pods fill outside-in, the ring fills from its far point toward its near point on both sides.
- **Limiter.** Only the pod strip strobes (10 Hz, 50% duty; 2 Hz breath in gentle mode). The ring holds closed and steady in the shift colour.
- **Gear change.** TOKENS: old glyph to 0.92 and out in 50 ms, new from 1.12 with a 24 px slide on `fast`, a 1-frame rim flash at 60%. Family flourish options in section 7.
- **Braking.** Felt force points forward: the well slides ahead and the geodesic runs downhill into it, the picture of "the car is being pulled toward the stop". Our reading: the brake light rule of the family (red only for imminent action) keeps the well neutral; only a lock-up (combined slip over 1.0 on a front wheel) tints the tear.
- **Drift and lateral G.** The well slides to the outside of the bend; combined slip over 1.0 on any tyre tears the rim on the sliding side; the lattice flows along the velocity, not the heading, so the drift angle shows as the angle between the flow and the puck's β notch.
- **Reverse and neutral.** Reverse: the lattice flows backward at true speed, the geodesic hides (a prediction backward is not useful), the pods follow rpm. Neutral changes nothing.
- **Airborne.** All four suspension values at full extension (decoded): the well relaxes to flat on the `slow` spring (there is no felt horizontal force in free fall), the lattice keeps flowing at horizontal speed, the puck tilt freezes.
- **Shut-down.** Hide in 0 ms (AGENTS rule 9); show over 200 ms.

## 4. The maths and physics

**The surface (Catalog row, checked).** z(ρ) = −D e^(−ρ²/(2s²)), with ρ the plan distance from the well centre, D = 60, s = 150 (floor units, which the brief equates with screen px at the near edge).

**Gaussian curvature of a graph z = F(x, y):** K = (F_xx F_yy − F_xy²) ÷ (1 + F_x² + F_y²)² (Cited, [Wikipedia, Gaussian curvature, "Alternative formulas"](https://en.wikipedia.org/wiki/Gaussian_curvature), after Gauss 1827). At the bottom F_x = F_y = F_xy = 0 and F_xx = F_yy = D/s², so K(0) = (D/s²)². do Carmo itself was not opened (no free copy found); MathWorld's Monge patch page gives the same result but its equations are images (Cited page, formula unread). Step 1 may confirm it in a printed text.

**Computed.** K(0) = (60/22500)² = **7.1111e−6 per px²**, from the Monge formula, from a finite-difference Hessian (7.1111108e−6) and from the surface-of-revolution form K = z′z″ ÷ (ρ(1 + z′²)²), all agreeing to 1e−15. **The catalog value is correct**; the row should add the unit (per square floor unit).

| ρ | ρ/s | K | K/K(0) |
|---|---|---|---|
| 0 | 0 | 7.1111e−6 | 1 |
| 50 | 0.33 | 5.4805e−6 | 0.7707 |
| 100 | 0.67 | 2.3170e−6 | 0.3258 |
| 150 | 1.00 | 0 | 0 |
| 200 | 1.33 | −8.5100e−7 | −0.1197 |
| 214.42 | 1.4295 | **−8.8493e−7 (minimum)** | −0.1244 |
| 300 | 2.00 | −3.8173e−7 | −0.0537 |
| 450 | 3.00 | −7.018e−9 | −0.0010 |

- **Sign change at ρ = s exactly** (Computed: K(149.9) = +3.11e−9, K(150.1) = −3.11e−9). The numerator is (D/s²)²(1 − ρ²/s²)e^(−ρ²/s²), which alone would put the minimum at ρ = √2 s = 212.13; the (1 + z′²)² denominator moves it to 214.42. That circle is the surface's parabolic line, the curve of zero curvature between the cup and the saddle-shaped ring (Cited term, Gaussian curvature article). **Our reading: the event-horizon ring is drawn at ρ = s**, the parabolic line, which is also where the slope is steepest.
- **Steepest slope** z′(s) = D ÷ (s√e) = 0.24261, **13.637°** (Computed).
- **Total curvature.** Inside ρ < s: 2π(1 − 1/√(1 + z′(s)²)) = **0.177134**; over the whole plane: −3.7e−12, zero to integration error (Computed; Gauss-Bonnet for a dent that is flat at infinity). So a geodesic that passes the well wide is bent toward it by the cup and back by the saddle ring, and the net turn is small.

**Why a Gaussian well is not Flamm's paraboloid, in plain words.** Flamm's surface is the true shape of space around a non-rotating mass, but it is a funnel with a vertical throat at r_s, no bottom, negative curvature everywhere (K = −r_s ÷ (2r³), Computed: −0.1481, −0.0625, −0.0185, −0.0005 at r = 1.5, 2, 3, 10 r_s) and a rim that keeps rising (w = 0, 2, 4, 6 r_s at r = 1, 2, 5, 10 r_s). The Gaussian well has a rounded bottom with positive curvature, a saddle ring past ρ = s, and flattens out. Flamm's surface also does not make particles roll: Wikipedia states no ordinary particle's worldline lies on it, and that even a tachyon's geodesic on it is "not the trajectory one gets through a rubber sheet analogy" (Cited, Schwarzschild metric). Our floor is a rubber sheet, so it is a picture, labelled as such.

**Geodesics on the height field.** With primes for arc length on the surface and W² = 1 + F_x² + F_y², Q = F_xx x′² + 2F_xy x′y′ + F_yy y′²: x″ = −F_x Q ÷ W², y″ = −F_y Q ÷ W² (Our derivation: the normal curvature of a unit-speed curve is II(t, t) = Q ÷ W, and the in-surface acceleration of a geodesic is zero). The state (x, y, x′, y′) is integrated by RK4; z′ = F_x x′ + F_y y′.

**Clairaut (Cited, [Wikipedia, Clairaut's relation](https://en.wikipedia.org/wiki/Clairaut%27s_relation_(differential_geometry)), after Pressley p. 183 and do Carmo p. 257):** on a surface of revolution, ρ sin ψ is constant along a geodesic, ψ the angle to the meridian; Pressley reads it as conservation of angular momentum about the axis. For a unit-speed curve ρ sin ψ = ρ · (ρ dφ/ds), so the catalog's "ρ² dφ/ds is constant" is the same statement (Computed identity). In plan coordinates c = (x − c_x) y′ − (y − c_y) x′.

**RK4 drift (Computed).** Well at the origin, start (−800, b) heading +x, path length 1600, 64 steps (h = 25):

| b | End point (64 steps) | Exit heading | max |Δc| 64 steps, f64 | 256 steps | f32, 64 steps | max |speed² − 1| |
|---|---|---|---|---|---|---|
| 30 | (789.6007, 8.6573) | −1.54911° | 2.28e−6 | 2.26e−9 | 5.7e−6 | 1.05e−6 |
| 90 | (791.3023, 43.6842) | −3.36095° | 3.31e−6 | 3.28e−9 | 3.1e−5 | 6.8e−7 |
| 150 | (795.0737, 109.2139) | −2.95093° | 1.46e−6 | 1.45e−9 | 3.1e−5 | 3.4e−7 |
| 300 | (799.7947, 295.8588) | −0.29695° | 8.0e−9 | 8.1e−12 | not run | 1.9e−8 |

Negative heading means turning toward the well. The error falls about 1000× for 4× more steps, as RK4's fourth order predicts. In f32 the drift is set by rounding (relative 2e−7 to 3.4e−7), not by the step.

**The dash case (Computed).** Puck fixed at (0, 0) heading +y, well slid 75 units to −x (1 g lateral, half a σ per g), path 600 units, 64 steps: end x = −1.837, −7.298 and −16.244 for D = 20, 40, 60, so the path bends **toward the felt force, 1.565° and 16.2 units at D = 60**, and 64 against 256 steps differ by under 6e−6. A path launched through the well centre stays on its meridian (end x = 0 exactly), the cheapest Clairaut test of all.

**Catalog correction (for the lead).** The Telemetry line says "angular velocity y / max(v, 3 m/s) → geodesic curvature". A geodesic has zero geodesic curvature by definition, so either the path is a geodesic and yaw rate cannot bend it, or yaw rate sets its geodesic curvature κ_g and the path is no longer a geodesic (and Clairaut no longer holds). **Our reading, recommended:** integrate r″ = (Q/W) n + κ_g (n × r′) with κ_g = ω_y ÷ max(v, 3 m/s) scaled to floor units, n the surface normal. At κ_g = 0 it is the catalog's geodesic and the Clairaut test applies; when cornering it is the driven arc laid on the warped floor. Check (Computed): on a flat floor κ_g = 1/300 over 600 units ends at (−424.844, 272.789), equal to the circle (300(1 − cos 2), 300 sin 2) to 1e−6. With the well at −75 and κ_g = −1/300 (a right turn, felt force left) the end moves 8.36 units from the flat arc: the well visibly drags the prediction outward. The board must decide if that drag is wanted (section 9, item 1). The row's wording should read "geodesics, or curves of geodesic curvature ω/v, on a Gaussian well".

**Tests the unit tests can assert (all Computed, f64 unless said):** K(0) = 7.111111e−6 (rel. 1e−9); K(s) = 0 (abs. 1e−15); K min −8.84930e−7 at ρ = 214.418; ∫K dA over ρ < s = 0.177134; total over the plane |·| < 1e−9; max slope 0.242612 at ρ = s; flyby b = 90 with 64 steps: end (791.302, 43.684) ± 0.01, heading −3.3610° ± 0.001, Clairaut drift < 1e−5 (f64) or < 1e−4 (f32); a meridian start keeps x = 0; κ_g = 1/300 on a flat floor matches the circle to 1e−5; speed² stays within 1e−5 of 1.

**Cost.** 2,048 height evaluations (64 × 32 vertices) plus 64 RK4 steps (256 derivative calls) a frame is well under 0.05 ms CPU (Our reading; step 1 benches it). By the kit's rules a cluster has no vertex hook, so the lattice is projected on the CPU and drawn as `Shape::Polyline` chunks of at most 8 segments: 64 lines of 32 points and 32 lines of 64 points come to about 512 chunks (Computed count). Step 1 checks that against the 0.3 ms dash CPU budget, or asks the coordinator for route (d), a kit lattice paint.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Pod strip (Z1, twelve 20 px pods at y −292) | `rpm`, `idle_rpm`, `max_rpm`, shift rpm | verified | outside-in; strobe 10 Hz at the limiter only |
| Event-horizon ring (rank 3) at ρ = s | rpm fraction | verified | fill by ground-ellipse angle from the far point to the near point on both sides; 6 px near tapering to 3 px far; closes at the shift rpm in the shift colour |
| Hero gear at (0, −160) | `gear` | verified | R, N, 1 to 10, 11+ as the number |
| Speed (left) | `speed`, unit | verified | 0.6 hysteresis |
| Boost (right) | `boost_psi` | verified | unit per config; hidden if never above 0.5 psi this session |
| Lap (right) | `current_lap`, `lap_number` | decoded, offset confirmed at check C | fallback: a session timer from the timestamp |
| Well offset | `g_lat`, `g_long` (felt = −a) | verified | 0.5 s per g toward the felt force on the `gBall` spring, clamped at 2 g (150 units, the puck then sits on the ring) |
| Well depth D | \|G\| | verified | Our reading: 40 units per g, capped at 60 (1.5 g), on `gBall` |
| Geodesic path | `yaw_rate` (`angular_velocity_y`) and velocity | decoded, offset confirmed at check C | κ_g = ω ÷ max(v, 3 m/s); fallback κ = a_lat ÷ v² (verified). Note `FH6TelemetryData::yaw_curvature` guards with 2 m/s, not the family's 3 m/s; the dash uses its own guard |
| Rim tear (side, length) | `tire_combined_slip_*` ×4, `tire_slip_angle_*` sign | decoded, offset confirmed at check C | any wheel over 1.0 opens the rim on the sliding side, length ∝ the excess; heals on `fast`; fallback |β| over 6° from verified velocity, side from sign(v_x). The meaning of 1.0 is unconfirmed: check C logs it at the grip limit |
| β notch on the puck | `velocity` x, z | verified | β = atan2(v_x, v_z), hidden below 5 m/s |
| Lattice flow | `velocity` x, z, `yaw_rate` | verified (velocity), decoded (yaw rate) | world-locked: translate by the local velocity, rotate by integrated yaw rate; fallback for rotation: heading from velocity |
| Puck tilt | `normalized_suspension_travel_*` ×4 | decoded, offset confirmed at check C | pitch from front minus rear mean, roll from left minus right, low-passed (section 6), ±4°; fallback from g_long and g_lat (MODEL) |

**What the game cannot send** (recommended idea first, each driven by telemetry the packet carries):

1. **The mass that makes the dip (the Earth in the benchmark).** (a) **Recommended: the felt force is the mass** (brief): depth from |G|, place from the G vector, so the dip is always the driver's own load. (b) The engine as the mass: depth from power ÷ peak power seen this session (verified power), labelled MODEL.
2. **Spacetime itself.** (a) **Recommended: say nothing.** No "spacetime" or "gravity" label anywhere; the well is unlabelled geometry, per the catalog row. (b) One `inkLabel` nano tag "G" at the rim's far point.
3. **The road ahead and the route (family).** (a) **Recommended: the κ_g path on the floor** (section 4), 1.5 s of travel long, fading by distance. (b) The last 1.5 s of world position (decoded, check C) as a fading wake behind the puck, which is real history, not prediction.
4. **The frame-dragging twist (GP-B logo, B5).** (a) **Recommended: a yaw swirl.** Lattice nodes inside ρ < s rotate about the well centre by an angle ∝ ω_y e^(−ρ²/(2s²)), capped at 6°, a MODEL that echoes the logo and reads as "the car is rotating". (b) None.
5. **The orbiting probe.** (a) **Recommended: none;** the puck's tilt (suspension) is the only body on the sheet. (b) A 1 px tick on the ring at the angle of the felt-force vector, the probe's place.
6. **Terrain under the car.** (a) **Recommended: surface rumble ripples.** `surface_rumble_*` and `wheel_on_rumble_strip_*` (decoded) raise a 2-unit ripple on the lattice near that wheel's corner of the puck, a deformation that never translates the sheet. (b) `wheel_in_puddle_*` softens lattice lines near that wheel for 300 ms.
7. **Traffic and other objects (family).** (a) **Recommended: none.** Invented dents would read as sensor data. (b) None.
8. **A grip limit the game does not state.** (a) **Recommended: combined slip** as mapped. (b) The peak |G| seen this session as a faint ring of depth on the floor, so the dip shows how close today's load is to the best.

## 6. Edge cases

**Nausea rules (from sources).** Vection is felt "when a large area of the visual field is stimulated by coherent motion", after a 1 to 10 s delay (Cited, [Seno et al. 2017](https://pmc.ncbi.nlm.nih.gov/articles/PMC5703118)). Sensory conflict is the leading account of visually induced sickness; one theory has moving patterns drive optokinetic nystagmus; added viewpoint jitter raised both vection and sickness in the studies reviewed (Cited, [Keshavarz et al. 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4403286)). For fore-aft optical flow, sickness "peaked between 0.2 and 0.4 Hz", and those frequencies "should be avoided" (Cited, [Diels and Howarth 2013](https://repository.lboro.ac.uk/articles/journal_contribution/Frequency_characteristics_of_visually_induced_motion_sickness/9346865)). Rules (Our reading):
- **N1 Congruent flow only.** The lattice moves only as the true ground under the car moves (velocity and yaw), so it agrees with the game's own view and adds no conflict. G never translates the sheet; it only moves the dent.
- **N2 No added oscillation.** The well follows G, and a slalom or a run of linked bends can swing G near that 0.2 to 0.4 Hz band (unconfirmed; step 1 can measure it from a recorded lap); keep the dent local (ρ ≤ 3s) and the far lattice fixed, so no whole-field fore-aft flow oscillates.
- **N3 No jitter.** Puck tilt and well depth are low-passed (suspension through `gBall`, plus a 3-frame median against spikes); the camera never shakes.
- **N4 Small field.** The 1440 px envelope is 456.6 mm wide on the 55-inch C1 (pixel pitch 0.3171 mm, Computed), 25.7° at 1.0 m and 17.3° at 1.5 m: a central, not peripheral, field. Keep the lattice inside Z4 and fade it at the envelope edges.
- **N5 Line crossing rate.** Lines passing a point at v ÷ cell Hz. Pick the cell from 1, 2, 4, 8, 16 m as the smallest with v ÷ cell ≤ 10 Hz (Computed: 5 m/s → 1 m at 5 Hz; 15 → 2 m, 7.5 Hz; 30 → 4 m, 7.5 Hz; 50 → 8 m, 6.25 Hz; 70 → 8 m, 8.75 Hz; 90 → 16 m, 5.6 Hz), with 10% speed hysteresis and a 150 ms crossfade of the dropped lines. At 60 Hz this keeps a line under 0.17 cell per frame; 1 m cells at 30 m/s would be 0.5 cell per frame, the wagon-wheel limit.
- **N6 Comfort switch.** `config.extra` `geodesic_well.flow = "true" | "still"`; "still" freezes translation and rotation and keeps only the dent (open question 8).

**Moiré and WOLED rules.** Thin lines receding in perspective alias, and a grid shows moiré in the mid to far distance unless no line is drawn thinner than a pixel and its alpha is scaled by intended width ÷ drawn width, so the far grid converges to its coverage brightness, not to solid lines (Cited, [Golus 2023](https://bgolus.medium.com/the-best-darn-grid-shader-yet-727f9278b9d8), "phone-wire AA" after Emil Persson). LG WOLED subpixels run RWBG, with a red fringe to the left and green to cyan to the right of a bright edge, so vertical edges are the ones that fringe (Cited via one WebFetch summary, [PC Monitors](https://pcmonitors.info/articles/qd-oled-and-woled-fringing-issues/)). Rules (Our reading):
- **M1** Every lattice polyline is at least 1 px wide on screen; past that, alpha ×= intended ÷ drawn.
- **M2** Fade lines out where the on-screen pitch falls below 6 px (well clear of the 2 px period where pixel beats begin), and in the brief's 120 px dissolve.
- **M3** Lines stay neutral `hairline` ink, never saturated, so WOLED colour fringes on near-vertical lines (the longitudinal lines near x = 0) are not tinted further; never snap a 1 px line to a pixel column.
- **M4** The 24 px near pitch is a floor, not a constant; the cell LOD (N5) never shrinks it.

**The rest.**
- **Max rpm 0 or tiny, idle ≥ max:** pods and ring empty, gear and speed drawn, lattice and well still live; guard every division.
- **Idle near max, 12,000+ rpm, 4,500 rpm diesels:** scales from the car's idle and shift rpm only.
- **EVs (single gear, no idle, odd rpm):** the ring follows rpm fraction; if rpm stays flat while speed rises, it follows power ÷ peak power this session (labelled).
- **Reverse, neutral, gear above 10:** section 3; 11+ as the number.
- **mph and km/h, hp and kW:** speed and boost follow config; the lattice cell is metric internally and never shown.
- **Limiter bounce (about 50 rpm a frame):** 120 rpm off hysteresis on pods (TOKENS); the strobe keys off a 150 ms limiter latch.
- **Spikes and crashes (huge G):** offset clamps at 2 g, depth at 60; a G jump over 3 g in one frame is treated as a crash, the well holds its last value for 200 ms and relaxes.
- **Airborne:** section 3.
- **Stale or paused stream:** the app hides the dash; on resume no sweep, the lattice resumes from its last phase.
- **Palette extremes and random palettes:** the lattice is fixed `hairline` ink; the ring and pods use palette roles; the tear uses `caution`, never red unless a lock-up; a 1 px dark keyline keeps a bright primary readable on the floor.
- **Font swap:** gear and speed take the user's display font; labels stay Titillium.
- **Cockpit and hood:** the hood envelope is wider and 160 px shorter, so the camera pitches flatter and the well sits lower (open question 6); pods at the hood strip height.
- **Reduced flash:** the strobe becomes the 2 Hz breath; the rim flash on gear change is dropped.
- **Colour-only cues and colour vision:** the tear is a gap in the lines, not only a hue; the closed ring is thicker (6 px) as well as recoloured.

## 7. Signature moments

**Limiter and shift.**
- (a) **Recommended: the brief's horizon.** At the shift rpm the ring closes at its near point in the shift colour and holds steady; on the limiter only the 20 px pod row strobes.
- (b) **Past the horizon.** When the ring closes, lattice lines inside ρ < s drop to 50% alpha in one 150 ms crossfade, steady, so the "inside" reads as beyond the limit without any flashing area.

**Gear change.**
- (a) **Recommended: one ripple.** On the gear change a single radial wave z += A sin(k(ρ − ct)) runs from the puck to the ring in 200 ms (A = 4 units, one wavelength 60 units), once, while the numeral follows TOKENS. It is a deformation, never a flow, and lasts under one 3 Hz period.
- (b) **The ring resets.** The ring empties from its near point back to the new gear's landing rpm on the `ribbon` spring while the lattice holds still; with (a) off this is the plain choice.
- (c) **The well breathes.** On an upshift the depth eases out by the drop in longitudinal G that the shift causes anyway, so the dent lifts by itself; no added animation (pure telemetry).

## 8. What it needs from the 4K library

- **Its kit:** none. PREBUILD.md on the PR #18 branch lists GeodesicWell among the dashes that are "procedural only by their briefs", `tools/asset-forge/src/prebuild/kits.rs` names it only in that doc comment, `tools/asset-forge/src/recipes/geodesic_well.rs` is registered and empty, and the branch has no `assets/clusters/geodesic_well/prebuild/manifest.json`.
- **Shared parts it reuses:** `assets/glass/blue_noise_128.png` (on main) to dither the lattice's far fade on OLED black; the repo fonts `saira-condensed`, `saira`, `titillium-web` (MSDF atlases from the dash's own font step); the kit's SDF circles for the puck and pods, `Shape::Polyline` for the lattice and path, and the closed-form springs.
- **Not used:** any glass, car sprites or meshes.

No LIBRARY GAP: every part is a stroke or an SDF computed at run time. Code needs for the handover (not library): a preallocated 64 × 32 vertex buffer and the RK4 path in the dash module; a CPU bench of the about 512 polyline chunks, or a request for a kit lattice paint (route d) if they exceed the budget.

## 9. Departures and open questions for the board

1. **Which way the well slides.** Toward the felt force (brief) bends the path toward the outside of the bend (1.565° over 600 units at 1 g, section 4), against the car's real turn. Options: keep it and call the drag the picture of load; or slide the well toward the acceleration so the dent sits inside the bend and the path bends with the turn. Recommended: keep the brief's direction for the dent, and draw the path with κ_g from yaw rate so it still turns the right way.
2. **"Geodesic curvature" in the Telemetry line** (section 4 correction): the path is a curve of geodesic curvature ω/v, a true geodesic only when driving straight.
3. **"The puck at the well's centre" and "its centre slides"** contradict; recommended: the puck is fixed on screen and the well slides.
4. **Depth law:** 40 units per g capped at 60 (1.5 g) is our proposal; the brief gives only the cap.
5. **Ring at ρ = s**, the parabolic line, rather than an arbitrary rim radius.
6. **Camera:** the benchmark looks down at roughly a third of a right angle (Our reading of the image, unmeasured); the board picks the pitch that shows the dip's crowded far wall in cockpit and hood.
7. **Cell LOD by speed (N5)** in place of a fixed metric cell.
8. **Comfort switch** for players sensitive to flow (N6): default "true"?
9. **Yaw swirl and rumble ripples** (section 5 items 4 and 6) are optional; both are labelled MODEL or decoded and both are local deformations.
10. **Category proof:** the lattice is world-locked (graphics fixed to the world) and the gear floats above it at a different depth; parallax of 1/z on the floor against 0 on the gear proves it.

**Catalog corrections (for the lead):** (1) the maths row value 7.1111e−6 is right; add the unit and the zero at ρ = s; (2) the Telemetry line's "geodesic curvature" (item 2); (3) the category note's "tyre slip and suspension travel ... not verified yet" should read decoded, offset confirmed at check C (main 60c99c9).

## 10. Sources

Benchmark and references
- Wikimedia Commons, GPB circling earth (NASA, with the "Gaussian instead of power-law" dispute note): https://commons.wikimedia.org/wiki/File:GPB_circling_earth.jpg
- Wikipedia, Gravity Probe B logo file: https://en.wikipedia.org/wiki/File:Gravity_Probe_B_logo_(KSC-03PD3038).jpg
- Commons search for Flamm's paraboloid files: https://commons.wikimedia.org/w/index.php?search=Flamm+paraboloid&ns6=1&fulltext=1
- Motionographer, Bradley G Munkowitz: Oblivion Screen Graphics: https://motionographer.com/2013/04/19/bradley-g-munkowitz-oblivion-screen-graphics/
- HUDS+GUIS, Oblivion interface design: https://www.hudsandguis.com/2013/05/02/oblivion-interface-design/
- GMUNK, Oblivion GFX (page not opened): https://gmunk.com/OBLIVION-GFX

Geometry and physics
- Wikipedia, Gaussian curvature: https://en.wikipedia.org/wiki/Gaussian_curvature
- Wikipedia, Clairaut's relation (differential geometry), after A. Pressley, Elementary Differential Geometry (2001), p. 183, and M. do Carmo, Differential Geometry of Curves and Surfaces, p. 257: https://en.wikipedia.org/wiki/Clairaut%27s_relation_(differential_geometry)
- Wolfram MathWorld, Monge patch (equations not readable as text): https://mathworld.wolfram.com/MongePatch.html
- Wikipedia, Schwarzschild metric, Flamm's paraboloid section (cites L. Flamm, Physikalische Zeitschrift 17, 448, 1916): https://en.wikipedia.org/wiki/Schwarzschild_metric
- Wikipedia, gravity well (in Sphere of influence): https://en.wikipedia.org/wiki/Gravity_well

Comfort and display
- B. Keshavarz, B. E. Riecke, L. J. Hettinger, J. L. Campos, Vection and visually induced motion sickness: how are they related?, Front. Psychol. 6:472 (2015): https://pmc.ncbi.nlm.nih.gov/articles/PMC4403286
- T. Seno et al., The Oscillating Potential Model of Visually Induced Vection, i-Perception 8(6) (2017): https://pmc.ncbi.nlm.nih.gov/articles/PMC5703118
- C. Diels, P. A. Howarth, Frequency characteristics of visually induced motion sickness, Human Factors 55(3), 595-604 (2013): https://repository.lboro.ac.uk/articles/journal_contribution/Frequency_characteristics_of_visually_induced_motion_sickness/9346865
- B. Golus, The Best Darn Grid Shader (Yet), 2023: https://bgolus.medium.com/the-best-darn-grid-shader-yet-727f9278b9d8
- PC Monitors, QD-OLED and WOLED fringing issues (via one WebFetch summary for the WOLED part): https://pcmonitors.info/articles/qd-oled-and-woled-fringing-issues/

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, Apple Vision maths row, Gt3RsApogee and ChronoEventHorizon briefs); `docs/design/families/adas-hud.md`; `docs/design/TOKENS.md`; `crates/fh6-core/src/telemetry.rs`; `crates/fh6-kit/src/cluster.rs`; `docs/TELEMETRY_USAGE_MATRIX.md`; sibling notes `ar_nav_wayfinder/RESEARCH.md`, `chrono_event_horizon/RESEARCH.md`, `vision_spatial_glass/RESEARCH.md` (branch `origin/claude/project-thread-cx5bbu`); PREBUILD.md and kits.rs on `origin/claude/project-thread-ib67x9`.

Leads not opened: Inigo Quilez, filterable procedurals (box-filtered grid), https://iquilezles.org/articles/filterableprocedurals; NASA's original GP-B image page (the Commons source link, nasa.gov mission_pages/gpb); a printed do Carmo for the Monge formula; studies of moving ground grids specifically (none found; the rules above extrapolate from random-dot optical flow).
