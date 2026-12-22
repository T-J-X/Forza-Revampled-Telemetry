# AeroSmokeTunnel: research note

Build #59, catalog row 35, category Psychedelic, Target `concept`, family Modern Digital 2027, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here with `python3 -I` and numpy (scripts in the run's scratchpad, re-runnable from the formulas given); inputs and results are stated. **Our reading** is a conclusion or proposal for this dash, open to the board and the direction check. "Unconfirmed" marks what step 1 must still check. The WebFetch budget for the session ran out during this run, so pages were read in the PC's built-in browser; PDFs did not render there (the Stanford AA200 notes, the MIT 18.354 notes), and Milne-Thomson, Batchelor, Acheson and Anderson were not readable online. Where this note leans on those books it says so and cites a page that quotes them.

## 1. The benchmark

**Benchmark: Van Dyke, *An Album of Fluid Motion* (1982), Fig. 1, "Hele-Shaw flow past a circle", photograph by D. H. Peregrine.** It is the one real photograph of exactly the flow this dash draws: unseparated plane potential flow past a bluff body, made visible by streaks.

| # | What makes it recognisable | Label and source |
|---|---|---|
| B1 | Dye streaks in water moving at 1 mm/s between glass plates 1 mm apart. The caption calls it paradoxical that the cleanest picture of inviscid potential flow comes from the opposite extreme, viscous creeping flow in a narrow gap. | **Cited**, caption reproduced on Stoter's computational album, Fig. 1 page |
| B2 | Fore-aft symmetry and no wake: the lines close behind the body exactly as they open in front. Hele-Shaw flow obeys the same Laplace equation as inviscid potential flow. | **Cited**, Stoter Fig. 1 (Darcy reduction); Wikipedia, Hele-Shaw flow |
| B3 | Lines evenly spaced far upstream, displaced sideways round the body, crowded at the shoulders. | **Cited**, Stoter Fig. 1 renders; the crowding is the speed-up (§4) |
| B4 | **Streak width goes as 1 ÷ \|u\|**: streaks broaden where the flow is slow (at the front and rear stagnation points) and thin where it is fast (at the shoulders). Stoter's re-creation sets its tube width from 1 ÷ \|u\| for exactly this reason. | **Cited**, Stoter Fig. 1 "Visualization"; **Computed**: two streamlines Δψ apart are Δψ ÷ \|u\| apart, so this is exact |
| B5 | A plain body with nothing drawn on it; all the information is in the lines. | **Our reading** of the figure |

**Our reading.** For the OLED the polarity inverts: pale smoke lines on black, as in a real smoke tunnel (§3), at the brief's ≤22% luminance. The visual review measures the render against B2 to B4: even upstream spacing, visible shoulder crowding, fat slow lines at the nose, and (at β = 0) no wake at all unless the Föppl option (§4.5) is on.

**A better target?** A smoke photograph of a car in plan view would be closer to the subject, but every car smoke image found (the DLR Schlörwagen model, the Isuzu smoke tunnel of SAE 741029) is a side view, and real car flow separates (§4.4). The Hele-Shaw figure is kept as the benchmark for the line geometry; the smoke-tunnel photos (R5 to R8) set the line rendering. Step 1 searches for a plan-view car smoke image (Hucho, *Aerodynamics of Road Vehicles*, and the figures of SAE 741029) and reports if one exists.

## 2. Reference photos

Direct image URLs could not be read (the browser's page text gives no image sources and WebFetch was exhausted); each row names the page and the figure, so the PC can fetch it.

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| R1 | Van Dyke Fig. 1, Hele-Shaw flow past a circle (Peregrine), plus Stoter's Darcy re-creation with 1 ÷ \|u\| tube width | not known; the page's figures are in the album's GitLab folder `content/chapters/01-creeping/Fig1/` | https://album-monfaj-c96dbe5983452b3220ce308b3a749fc737eb1103e9563acf99.gitlab.io/chapters/01-creeping/fig1/ |
| R2 | Van Dyke Fig. 24, circular cylinder at R = 1.54 (attached viscous flow, Taneda) | not known | https://album-monfaj-c96dbe5983452b3220ce308b3a749fc737eb1103e9563acf99.gitlab.io/chapters/02-laminar/fig24/ |
| R3 | Van Dyke Fig. 40 and 41, cylinder at R = 9.6 and 13.1: the first standing eddy pair | not known | https://album-monfaj-c96dbe5983452b3220ce308b3a749fc737eb1103e9563acf99.gitlab.io/chapters/03-separation/fig40/ and .../fig41/ |
| R4 | Van Dyke Fig. 42, cylinder at R = 26 (Taneda): the standing pair the Föppl model idealises; eddy cores move downstream with R | not known | https://album-monfaj-c96dbe5983452b3220ce308b3a749fc737eb1103e9563acf99.gitlab.io/chapters/03-separation/fig42/ |
| R5 | DLR, Schlörwagen model in the wind tunnel, flow lines tight to the body (CC-BY 3.0) | the page's Download link | https://www.dlr.de/en/images/2011/2/schloerwagen-flow-image_1835/ |
| R6 | NASA Glenn: smoke on the F-18 LEX vortex, and a paper aeroplane in a small smoke tunnel | not known | https://www.grc.nasa.gov/WWW/K-12/airplane/tunvsmoke.html |
| R7 | Virginia Tech AOE 3054 smoke tunnel (Aerolab), Figure 12 sample picture: water-vapour streaklines from a rake 6.4 mm apart | not known | https://borgoltz.aoe.vt.edu/aoe3054/manual/expt1/text.html |
| R8 | Isuzu automotive smoke tunnel, 1/6-scale cars, 39 kerosene-vapour lines (abstract only; figures behind the paywall) | not known | https://saemobilus.sae.org/papers/three-dimensional-airflow-visualization-smoke-tunnel-741029 |
| R9 | Potential flow round a circle: stream function and potential contours over the pressure field | not known (Wikimedia files on the page) | https://en.wikipedia.org/wiki/Potential_flow_around_a_circular_cylinder |
| R10 | Joukowsky map of a circle to an airfoil, with the circle-plane velocity formula | not known (Wikimedia files on the page) | https://en.wikipedia.org/wiki/Joukowsky_transform |
| R11 | Vasconcelos, Moura and Schakel, Fig. 1 (vortex pair behind a cylinder) and Fig. 2 (Föppl phase portrait, κ = 45/32) | not known | https://ar5iv.arxiv.org/html/1208.5656 |
| R12 | Clay model on the mill, Porsche AG 2024 (`DSC_7016.jpeg`, `DSC_6448.jpeg`): red-brown clay, film-black glass, shut lines cut in, the ball mill's passes left visible. **The car's look** | on the page | https://newsroom.porsche.com/en/2024/company/porsche-hybrid-design-process-style-porsche-35627.html |
| R13 | Smoke threads round a half-body, TecQuipment AF80: thin bright cores in a fainter sheath, denser bursts that travel down the thread with a sharp front and a long tail, roll-ups on the lee side. **The smoke's look** | `Smoke-Trails-Flow-Visualisation-AF80.jpg` | https://www.tecquipment.com/flow-visualisation-wind-tunnel |
| R14 | Stainless tube fitting, Swagelok SS-400-6 product photo: satin flats, one even tone per face, crisp edges without a visible bevel, a turned collar behind the hexagon. **The nozzles' nuts and taps** | `SS-400-6PD.jpg` | https://products.swagelok.com/en/c/straights/p/SS-400-6 |
| R15 | CNC-milled aluminium, as machined and bead-blasted, Geomiq. **The frame's finish** | on the page | https://geomiq.com/cnc-surface-finishes/ |

R12 to R15 were opened in the browser on 2026-12-22 and nothing was saved. No close photo of a whole rake was found: the Aerolab tunnel's (R7) is about 20 px wide in its picture, and TecQuipment shows only its threads. The rake here is assembled from parts that have a photo.

Drive `references` folder: https://drive.google.com/drive/folders/1w3qPkizPC2Ax4dF1bUtgV2wSpoZZ2RWo (holds `SOURCES.md`; no image bytes could be saved from this run).

## 3. How the real thing behaves, with motion notes

A smoke tunnel has few states; each is mapped to a dash state below.

- **Smoke lines are streamlines only in steady flow.** Smoke follows filament lines (all particles that passed one injection point); in steady flow these are identical to streamlines (**Cited**, VT AOE 3054 §1). So the dash's ψ contours are honest smoke lines only while the flow is steady; a changing β makes real smoke lag, which the springs in §5 imitate.
- **Laminar and slow, or nothing.** Honeycomb and a 9.25:1 contraction keep the flow laminar, "paramount" for visible filaments; turbulence mixes the smoke away (**Cited**, VT). The Isuzu tunnel ran at 2 to 9 m/s (**Cited**, SAE 741029); NASA notes smoke does not work well above about 300 mph (**Cited**). **Our reading:** real smoke lines are calm and slow, which supports the brief's ≤22% ink and still contours.
- **Rake geometry.** Lines come from a rake of evenly spaced nozzles: 6.4 mm pitch at VT, 39 lines in one vertical plane at Isuzu (**Cited**). **Our reading:** a fixed count of lines (9 to 15 visible) seeded at equal ψ upstream, not lines that appear and vanish.
- **Start-up.** The VT generator gives vapour "within a minute or so" after SMOKE is pressed (**Cited**). Dash greeting (Our reading): the rake fills from the centre line outward, one line per 40 ms, each line drawn from the rake downstream at the dash's drift rate, about 0.6 s in all; no flash.
- **Idle and standstill.** No flow: contours of the last β fade to 30% over 1.5 s below 5 m/s (the brief hides β below 5 m/s) and the dashes stop (they advance only with distance travelled).
- **Cruise.** α = 0: the Fig. 1 picture, symmetric, still contours, slowly drifting dashes.
- **Pull to the limiter and the limiter.** The tunnel has no rpm; the flow does not react. Only the diamond strip strobes (§7).
- **Gear change.** See §7 (a smoke-wire pulse).
- **Braking.** Steady potential flow has the same streamline shape at every speed (§4.3); the stagnation fan is a tint of the true slow region at the nose (§4.6), MODEL brightness.
- **Drift / lateral G.** The free stream swings to α = −β while the silhouette stays heading up; the stagnation point walks round the nose to the windward flank (§4.2), and in the rotating frame the lines bend into arcs round the turn centre (§4.4).
- **Reverse.** v_z < 0: β passes ±90° and the air arrives from the tail; the model handles it exactly (the ellipse is fore-aft symmetric). Our reading: allow it, the picture stays honest.
- **Shut-down.** Stale stream: the host hides the dash.

## 4. The maths and physics

### 4.1 Map and potential (catalog row checked)
- Map ζ = z + c² ÷ z takes the circle \|z\| = a to the ellipse of semi-axes A = a + c²/a and B = a − c²/a (**Cited**, Wikipedia, Joukowsky transform, for the map family; the ellipse case is the standard textbook one, Milne-Thomson *Theoretical Aerodynamics* pp. 128 to 131 is cited there, unread here). For A = 90, B = 36: **a = 63, c² = 1701, c = 41.2432** (**Computed**). Inverse: z = (ζ + √(ζ² − 4c²)) ÷ 2, taking the root with \|z\| ≥ a.
- Circle plane conjugate velocity W̃ = U e^(−iα) + iΓ ÷ (2πz) − U a² e^(iα) ÷ z² (**Cited**, Wikipedia, Joukowsky transform, with the centre at 0). This is dF/dz of the catalog's F(z) = U(z e^(−iα) + a² e^(iα) ÷ z) + iΓ ÷ (2π) ln(z ÷ a), so the row is right. Physical plane: u − iv = W̃ ÷ (1 − c² ÷ z²).
- **Sign convention.** With +iΓ ÷ (2π) ln z, positive Γ is **clockwise**: the line integral of velocity anticlockwise round a circle of radius 400 is −150.000 for Γ = +150 (**Computed**). Wikipedia's Kutta value Γ = 4πV R sin(α + …) is positive for positive α in the same formula, which is the clockwise, lift-up convention of Anderson (**Cited** for the formula; Anderson pp. 195 to 208 is cited there, unread here). Milne-Thomson writes velocity as minus the gradient of φ, so his signs differ (unconfirmed; step 1 checks before copying any formula from him).

### 4.2 Values the unit tests assert (all **Computed**, U = 1, px units)
| Test | Value |
|---|---|
| ψ spread on the ellipse, α ∈ {0°, 20°, 90°}, Γ ∈ {0, 150} | ≤ 1.1 × 10⁻¹³ (constant) |
| Max surface speed, flow along the major axis | **1.400000 U** at (0, ±36), = U(1 + B/A); nose speed 9 × 10⁻⁹ (stagnation) |
| Flow across (α = 90°) | max 3.500000 U = U(1 + A/B), at the ends of the major axis |
| α = 30° | max 2.12897 U near (86.7, −9.6) |
| Circle for comparison | 2U at the shoulders, Cp from 1 to −3 (**Cited**, Wikipedia, circular cylinder) |
| Far field at (5000, 300) | \|u\| = 0.99991, ψ ÷ y = 0.99991 |
| 5-point Laplacian of ψ at (150, 60), α = 20°, Γ = 150, h = 0.5 | −3.1 × 10⁻⁸ (harmonic) |
| ψ at (0, 60), (0, 100), (200, 50), (−150, 40), α = 0, Γ = 0 | 32.000000, 80.246504, 46.999529, 35.340132 |
| ψ at (0, 60), (200, 50), (−150, 40), (0, −120), α = 20°, Γ = 150 | 36.069854, 12.602151, 91.775274, −78.911777 |
| Stagnation points, α = 20°, Γ = 0 | (±84.5723, ±12.3127) (circle angles α and π + α, mapped) |
| Stagnation with Γ = 150, α = 0 | sin θ_s = −Γ ÷ (4πUa) = −0.18947, θ_s = −10.92°, at (88.370, −6.821); speed there 7 × 10⁻⁹ |

### 4.3 Frames, signs and what speed does
- **Body frame used here** (Our reading): ξ axis from nose to tail, η axis to the car's right, so the nose is at ζ = −A and air arrives along +ξ. Then the relative air velocity is v_z − i v_x, so **α = −β** with β = atan2(v_x, v_z). Screen: X = η, Y = ξ (y down), which puts the nose up. The catalog row says "α the body slip angle": it is the slip angle with its sign flipped in this frame, and the row should say so.
- **The pattern does not depend on U.** Potential flow is linear: the shape depends only on α and Γ ÷ (Ua). "Line spacing goes as 1 ÷ U" holds only if Δψ is fixed in absolute units, and then spacing at 300 km/h is 1/15 of that at 20 km/h. **Catalog note:** this is a design mapping, not physics; the row needs a clamp (proposal: far-field spacing 36 px at 30 km/h easing to 18 px at 250 km/h, log in speed, MODEL).

### 4.4 Physical honesty: separation, yaw and the turning frame
- **No wake, no drag.** Potential flow gives equal pressure fore and aft and zero drag, d'Alembert's paradox; a real fluid of any viscosity forms a boundary layer, separates and leaves a wake (**Cited**, Wikipedia, circular cylinder). A car in crossflow is a bluff body, so the real picture in a drift has a wake the model lacks.
- **The bound "yaw-rate vortex" is physically tiny.** A body rotating in ideal fluid gains no circulation (Kelvin; unconfirmed source, step 1 cites Batchelor or Acheson). The only physical scale is the spinning-cylinder value Γ = 2πa²Ω (a viscous, Magnus-like effect, MODEL). For a 4.6 m car drawn 180 px long, a = 1.610 m: at 20 m/s and 0.5 rad/s Γ = 8.14 m²/s and the stagnation point moves 1.15°; at 10 m/s and 1.0 rad/s, 4.62° (**Computed**). Invisible in cruise drifting.
- **What yaw really does: the rotating frame (exact kinematics, recommended).** Seen from the car, still air moves on circles about the turn centre. Two exact terms: (1) the rotating ellipse's own inertial potential F_rot = −iΩ c² a² ÷ z² (Ω anticlockwise positive), the elliptic-cylinder result of Lamb's *Hydrodynamics* §72 (unread here; re-derived: the normal velocity matches the body's to 2 × 10⁻⁸ of Ωa); (2) subtract the frame rotation, ψ_rel = Im(F) + ½Ω\|ζ\|². ψ_rel is constant on the body (spread 1.6 × 10⁻¹²) and the relative speed vanishes at the turn centre, V ÷ \|Ω\| to the inside of the corner (0.72 of 783 px/s at the predicted point, body disturbance only) (**Computed**). At 20 m/s and 0.5 rad/s the turn radius is 40 m = 1565 px and a free line bows 64.7 px over a 900 px chord; at 10 m/s and 1 rad/s, 391 px and 259 px. This flow has uniform vorticity −2Ω in the car frame, so it is no longer potential flow there; it is still an exact stream function.
- **Sign of the turn.** A right turn is clockwise seen from above, Ω = −r in this frame. Whether Forza's `angular_velocity_y` is positive for a right turn is unconfirmed: `common/adas_road.rs` assumes positive-right and asks for the check. Check C: drive a steady right-hand circle and read the sign. If the bound Γ option is kept, Γ = +2πa² r (clockwise for a right turn, the sense the body drags the air).

### 4.5 The wake pair, honestly (Föppl, MODEL)
- Föppl (1913) found standing pairs behind a cylinder in a stream on the curve r₀² − a² = 2 r₀ y₀, with strength κ = −Γ ÷ (2πUa) = (r₀² + 1)(r₀² − 1)² ÷ r₀⁵ (a = 1); the upper vortex turns clockwise; the pair is marginally stable to symmetric and unstable to antisymmetric disturbances, the seed of vortex shedding (**Cited**, Vasconcelos et al., eqs 1, 9, 10 and §I). Images sit at a² ÷ z̄ᵢ (circle theorem, eq. 1).
- **Computed:** on the curve the vortex velocity vanishes to 2 × 10⁻¹⁶ at r₀/a = 1.5, 2, 3, with Γ ÷ (Ua) = 4.2017, 8.8357, 16.5483 (agreeing with the earlier lead's 4πUy₀(1 − a⁴/r₀⁴)). For our ellipse (α = 0) the cores sit at (98.7, ±10.3), (108.1, ±21.2), (129.3, ±42.2), (152.7, ±61.6), (177.4, ±80.0) px for r₀/a = 1.25 to 3.0; the tail is at 90. ψ stays constant on the ellipse with the pair and images, also with the pair turned to α = 20° (spread 1.3 × 10⁻¹³).
- **Replaced for the build (2026-12-22, MODEL).** Smoke that rolls up behind the car needs eddies that move, so `flow.rs` uses a guided vortex street instead of this standing pair: the nose's lee edge and the tail let an eddy go in turn, every 0.55 car lengths of drift, with a strength of 0.36 U times the car's length and a soft core. The eddies ride the exact stream and do not push each other. Each has its circle-theorem image, so no air goes through the car (tested). Free vortices were tried first and fell into disorder within one car length.
- **What it is and is not.** The pair is exact only for the circle; mapped to the ellipse it is a valid instantaneous flow but not an equilibrium (vortex motion changes under the map), and the pair's strength is fixed by where it sits, so "strength follows yaw rate" cannot hold. Taneda's photographs (R3, R4) show the eddy cores moving downstream as Reynolds number grows (**Cited**, Stoter Fig. 42 caption). **Our reading:** set r₀ from crossflow, r₀/a = 1 + 1.5·sin²β (none at β = 0, wake grows broadside), take κ from eq. 10, and keep yaw for §4.4. Labelled MODEL.

### 4.6 Drawing the lines and dashes
- **Line weight** w = w₀·U ÷ \|u\|, clamped 1 to 3 px around the brief's 2 px (B4; exact spacing ratio).
- **Distance to a line** \|ψ − kΔψ\| ÷ \|u\| for anti-aliasing (the lead's formula, **Computed** consistent).
- **Dashes as smoke-wire timelines.** A pulsed smoke wire makes timelines (Corke and Nagib's technique, unconfirmed: step 1 reads the 1977 paper). In this model a parcel's lag behind the free stream is the drift distance D(s) = ∫(U ÷ \|u\| − 1) ds along the line, independent of speed. Dash phase = (d − D(s)) ÷ λ with d the distance travelled, so dashes stop at rest, stretch at the shoulders and bunch at the nose. **Computed** extra lag (px) for lines starting 60, 30, 10, 3, 1 px off the axis: 5.7, 16.0, 36.8, 61.3, 83.9, growing as ln(1 ÷ ψ) (Darwin drift): cap D at 120 px.
- **Stagnation fan.** The region \|u\| ÷ U < 0.3 (Cp > 0.91) round the true stagnation point; opacity from brake and −g_long, ≤30%. The shape is exact, the brightness a braking cue (MODEL).
- **Route.** A cluster has no custom fragment shader (CATALOG, "What the kit can draw today"). Proposal: route (a), march 9 to 15 lines on the CPU (RK2, about 400 steps each) only when α, Ω or r₀ change past a deadband, drawn as `Shape::Polyline` chunks of ≤ 8 segments; the dash phase is one uniform.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Free-stream angle α | `velocity` x, z | Verified | α = −β, β = atan2(v_x, v_z) (`Signals::slip_deg`); hidden below 5 m/s with a 120 ms fade; `light` spring |
| Line spacing Δψ | `speed` | Verified | log mapping with clamp (§4.3), MODEL |
| Dash phase | `race_progress` `distance_traveled` | Decoded, offset confirmed at check C | (d − D(s)) ÷ λ, λ = 40 px; fallback d = ∫ speed dt from `timestamp` |
| Line curvature round the turn | `yaw_rate` (`angular_velocity_y`) | Decoded, offset confirmed at check C (sign too) | ψ_rel term of §4.4, `light` spring, deadband 0.02 rad/s; fallback r = a_lat ÷ V |
| Bound Γ (option) | `yaw_rate` | as above | Γ = 2πa² r, MODEL, off by default |
| Föppl pair | `velocity` (β) | Derived | r₀/a = 1 + 1.5 sin²β, κ from eq. 10, MODEL |
| Stagnation fan | `brake`, `g_long` | Verified | opacity ≤ 30% × max(brake, −g_long ÷ 1.0 g) |
| Silhouette | `car_class` (and `car_ordinal`) | Decoded, offset confirmed at check C | class to sedan, SUV or supercar (class letters unverified, telemetry.rs); `car_group` as a better key if step 1 maps its values |
| Crown ribbon, diamonds | `rpm`, `idle_rpm`, `max_rpm`, shift rpm | Verified | family grammar; scale from the car |
| Gear, speed | `gear`, `speed` | Verified | Saira Condensed 800 and 600 |
| Light azimuth, parallax | `g_lat`, `g_long` | Verified | felt-force azimuth, ≤ 6 px parallax |

### What the game cannot send
| Dropped part (of a real tunnel) | Replacement ideas (★ recommended) |
|---|---|
| Force balance readout (drag, lift, Cd) | ★ **A turntable yaw readout**: real tunnels set yaw with a turntable; here "YAW β 12°" is exact, derived from velocity. Second: the model's peak surface speed ratio (1.40 at β = 0, 3.50 broadside) in the FLOW · MODEL tag. |
| Real separated wake and shedding | ★ **The Föppl pair** of §4.5, MODEL. Second: a Kármán street whose phase advances with distance travelled at a Strouhal number near 0.2 (unconfirmed value; step 1 cites it), still at rest. |
| Pressure taps and CFD fields | ★ **Line weight from 1 ÷ \|u\|** (B4), so speed-up reads without colour. Second: a Cp hairline along the silhouette rim, ink only. |
| The car's real body shape | ★ **Class silhouette over the ellipse model**, labelled. Second: a capsule fallback for unknown classes. |
| Ambient wind | ★ none; the free stream is the car's own motion, which is honest. Second: `puddle` per wheel adds a faint spray dash on that side (Our reading, optional). |

## 6. Edge cases
- **Max rpm 0 or tiny, idle near max:** ribbon and diamonds clamp; the flow does not use rpm.
- **High-revving (12,000+) and diesels (4,500), EVs:** tach scale from the car; the flow is unaffected; EVs show the same tunnel.
- **Reverse:** β beyond 90°, air from the tail, exact (§3). **Neutral:** flow continues by speed.
- **Gear above 10:** two-digit glyph fits the 200 cap. **mph and km/h:** display only; the model uses m/s.
- **hp and kW:** unused.
- **Limiter bounce of about 50 rpm a frame:** affects only the strip; digits have hysteresis.
- **Spikes and crashes:** clamp β rate (≤ 180°/s), \|r\| ≤ 2.5 rad/s and the turn radius ≥ 0.4 of the window width, so a spin draws circles and not a singular point on screen.
- **Airborne:** velocity stays valid; keep the flow; zero brake fan.
- **Stale or paused stream:** the host hides the dash.
- **Palette extremes, random palettes:** lines are ink (luminance ≤ 22%), the fan uses `warning` at ≤30%; red never used.
- **Font swap:** gear and speed only; the MODEL tag stays Titillium.
- **Reduced flash:** no flow element flashes; the strip breathes at 2 Hz.
- **Colour-only cues:** none; the fan is also a shape, the wake a structure.
- **Colour vision:** ink and amber differ in luminance as well as hue.
- **Near-standstill (1 to 5 m/s):** β ramps down as `car_slip_angle_rad` already does; contours freeze at the last α.

## 7. Signature moments
**Limiter.** Only the modern11 diamond strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode. Ideas for the rest: (L1, ★) the flow ignores rpm, so the calm tunnel contrasts with the strobing strip; the fused ribbon holds the shift colour at 85% (family rule). (L2) the rake's centre line draws at full 22% while the strip strobes, steady.

**Gear change.** (G1, ★) **A smoke-wire pulse:** on each upshift one bright timeline (ink at 22%, the others at 14%) leaves the rake and advects by the true drift distance D(s), so it bends round the nose and lags along the axis, exactly as a pulsed smoke wire draws a timeline; it fades past the tail in about 0.8 s of drift. (G2) the rake re-seeds its lines from the centre outward over 160 ms. (G3) the family light sweep across the gear glyph only.

## 8. What it needs from the 4K library
**The kit for this dash:** not read. This run was told to use no git commands, so PREBUILD.md, kits.rs and any manifest on the PR #18 branch were not opened; step 1 reads them (grep `aero_smoke_tunnel`).

**Shared parts in the repo now:** `assets/adas/` meshes and sprites (`sport_sedan`, `suv`, `supercar`, `hypercar`, `ego_coupe`) as the source for orthographic plan views; `assets/glass/blue_noise_128.png` for dithering the 14 to 22% ink; `assets/fonts/saira-condensed/` and `assets/fonts/titillium-web/` for the MSDF atlases.

LIBRARY GAP: plan-view 1 px outline silhouettes of sedan, SUV and supercar (hypercar and coupe as extras), closed SVG paths about 180 px long with wheels and mirrors on separate layers, from the `assets/adas` meshes by a Blender orthographic line-art pass, shared with IsochromaticLoadPath's plan outlines.
LIBRARY GAP: smoke-filament grain, 4096×4096 seamless, a soft streak density texture (alpha only, fine turbulent grain, ≤3% modulation) laid along the computed lines, never drawing them; ComfyUI (SDXL) master.
LIBRARY GAP: smoke-rake nozzle tile, a single brushed-steel nozzle with its vapour bead, 64×96 px at 4K, tileable along the rake at the top of the flow window; Blender.
### Kit and prebuild reuse gate (2026-12-22, before the plates)
- `KPR1`: yes. `PREBUILD.md` lists this dash as one that draws its figure from the model: no kit, no manifest, no `assets/clusters/aero_smoke_tunnel/`. The three gaps above were never filled by the library; the plates below replace them.
- `KPR2`: yes. Threads: `Shape::Polyline` in chunks of at most 8 segments with a gradient per chunk. Plate: `ImagePaint` at three light angles. Print: MSDF text. Motion: `Spring`, `Hysteresis`, `StrobeClock`. Logo: `logo::CarLogo`. Not used: `fluid` (the stream function is exact and costs 13 to 35 µs), `particles`, `OpticalGlass` (nothing live passes behind the tube's glass, so the plate carries it).
- `KPR3`: yes. `common::VirtualLight` for the light's swing, `TabularSpeed` for the speed, `label::logo_zone` for the brand or name, `PathRibbon` for the light in the tube. `HeroGear` without its pulse, because the strobe sits beside the gear (RL20).
- `KPR4`: yes. `hero::Scene`, `Rig`, `Mat`, `Part::mesh`, `lathe` and `extrude`, `img::box_down`. No bpy of its own.
- `KPR5`: yes. `solid.rs` (a solid cut from a distance field, and pipes that lie in the picture plane) and `car.rs` (the clay car's height field) sit in the dash's own recipe: the library turns and extrudes, which makes neither a crowned frame round a curved window nor a car body. A highlight knee and a mirror-only light plane are missing from the library; they go to Tools · Blender if the look test keeps them.
- `KPR8`, `KPR9`: NOT ASSESSED until the first texture exists. The ceiling's prompt names lamps, panels and a tunnel ceiling, no instrument.

## 9. Departures and open questions for the board
1. **The flow window is too short.** A 180 px car heading up in a 900×200 window leaves 10 px above and below, so there is no upstream or wake. Options: a 900×420 window; a 90 px silhouette; or the car heading sideways. Recommended: 900×420.
2. **Yaw draws curvature, not a vortex** (§4.4): the brief's yaw-rate Γ is replaced by the exact rotating-frame term; bound Γ stays an option.
3. **The wake pair is MODEL, set by crossflow**, not by yaw rate (§4.5).
4. **Speed changes spacing only by mapping** (§4.3); the catalog row should say so and carry the clamp.
5. **α = −β** in the body frame used here; the row should state its frame and that positive Γ is clockwise.
6. **Reverse shown** rather than hidden (§3).
7. **Distinct from siblings.** AeroPlasmaBlade (Sci-Fi, hood) draws nine hairlines across a delta-wing chord and peels them off a tip; this dash draws closed-form ψ contours past a car body in plan, cockpit, with a stagnation fan and no glow. IsochromaticLoadPath also uses a plan outline, but its loops sit inside it at the tyres; here every line is outside the body. SuminagashiMarble's yaw vortex winds ink rings at a stone; here yaw bends free-stream lines.
8. **Bespoke assets** (CLUSTER_PROMPT: one ComfyUI and one Blender asset, visibly used): the smoke grain (ComfyUI) and the rake nozzle plus silhouettes (Blender), from the gap lines.

## 10. Sources
**Flow and maths**
- Stoter, An album of computational fluid motion, Fig. 1, 24, 40, 41, 42: https://album-monfaj-c96dbe5983452b3220ce308b3a749fc737eb1103e9563acf99.gitlab.io/chapters/01-creeping/fig1/ (and the chapter pages in §2)
- Wikipedia, Potential flow around a circular cylinder: https://en.wikipedia.org/wiki/Potential_flow_around_a_circular_cylinder
- Wikipedia, Joukowsky transform: https://en.wikipedia.org/wiki/Joukowsky_transform
- Wikipedia, Hele-Shaw flow: https://en.wikipedia.org/wiki/Hele-Shaw_flow
- Wikipedia, An Album of Fluid Motion: https://en.wikipedia.org/wiki/An_Album_of_Fluid_Motion
- Vasconcelos, Moura and Schakel, Vortex motion around a circular cylinder: https://ar5iv.arxiv.org/html/1208.5656
- Not read online (cited through the pages above): Milne-Thomson, *Theoretical Aerodynamics*; Batchelor, *An Introduction to Fluid Dynamics*; Acheson, *Elementary Fluid Dynamics*; Anderson, *Fundamentals of Aerodynamics*; Lamb, *Hydrodynamics*.

**Smoke tunnels**
- Virginia Tech AOE 3054, Experiment 1, Flow visualization: https://borgoltz.aoe.vt.edu/aoe3054/manual/expt1/text.html
- NASA Glenn, Smoke and tuft flow visualization: https://www.grc.nasa.gov/WWW/K-12/airplane/tunvsmoke.html
- Oda and Hoshino, SAE 741029, Three-Dimensional Airflow Visualization by Smoke Tunnel: https://saemobilus.sae.org/papers/three-dimensional-airflow-visualization-smoke-tunnel-741029
- DLR, Schlörwagen flow image: https://www.dlr.de/en/images/2011/2/schloerwagen-flow-image_1835/
- TecQuipment, AF80 flow visualisation wind tunnel: https://www.tecquipment.com/flow-visualisation-wind-tunnel

**Hardware**
- Porsche AG, Style Porsche on the hybrid design process (clay model): https://newsroom.porsche.com/en/2024/company/porsche-hybrid-design-process-style-porsche-35627.html
- Swagelok, SS-400-6 tube fitting: https://products.swagelok.com/en/c/straights/p/SS-400-6
- Geomiq, CNC surface finishes: https://geomiq.com/cnc-surface-finishes/
- Smoke-wire leads, unread: https://ui.adsabs.harvard.edu/abs/1977icia.cong...74C/abstract and https://ui.adsabs.harvard.edu/abs/1981aiaa.meetS....J/abstract

**Repo**
- `program/phases/07-cluster-factory/CATALOG.md` (brief, Psychedelic rules, maths row); `docs/design/families/modern-digital.md`; `docs/TELEMETRY_USAGE_MATRIX.md`; `crates/fh6-core/src/telemetry.rs`; `crates/fh6-clusters/src/common/adas_road.rs`; `/mnt/project-files/dash-research/fluid-maths.json` (lead only).
