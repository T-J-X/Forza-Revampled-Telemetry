# AeroSmokeTunnel: research note

Build #59, catalog row 35, category Psychedelic, Target `concept`, family Modern Digital 2027, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here with `python3 -I` and numpy (scripts in the run's scratchpad, re-runnable from the formulas given); inputs and results are stated. **Our reading** is a conclusion or proposal for this dash, open to the board and the direction check. "Unconfirmed" marks what step 1 must still check. The WebFetch budget for the session ran out during this run, so pages were read in the PC's built-in browser; PDFs did not render there (the Stanford AA200 notes, the MIT 18.354 notes), and Milne-Thomson, Batchelor, Acheson and Anderson were not readable online. Where this note leans on those books it says so and cites a page that quotes them.

**Rechecked 2026-12-01** (orch-psychedelic, step-1 pre-build check, section 11): every number in §4.1 and §4.2 was computed again with a separate script (Node, complex arithmetic, 3600 points round the ellipse) and agrees to the printed digits. The map's source is corrected in §4.1 (Wikipedia does not give the ellipse case; the MIT 18.354 notes do). Two new real photographs are added in §2: R12 is the only known photograph of this model with circulation.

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
| R12 | McKee and Bush (MIT), Hele-Shaw potential flow with circulation made by an electric current: Fig. 3(a) a circle with Γ = 0, Fig. 3(c) the same circle with Γ about 48 mm²/s; Fig. 2(c), 2(e) an aerofoil at and above the Kutta value. CC BY 4.0 (added 2026-12-01) | not known | https://arxiv.org/html/2410.07366v1 |
| R13 | CU Boulder Flow Visualization course: laser-sheet glycol fog over a model Toyota Supra, a thin bright line on black. CC BY 4.0 (added 2026-12-01) | not known | https://www.flowvis.org/2025/11/13/fog-flow-over-supra/ |

The full list with licences and what the board takes from each is in `SOURCES.md` in the dash's `references` folder on the FH6 drive (`D:\FH6\dashes\aero_smoke_tunnel\references\`, written 2026-12-01; no image was downloaded). Still not found (2026-12-01): a plan-view smoke photograph of a car at yaw, and an open F. N. M. Brown (Notre Dame) smoke-tunnel image; Brown's photographs are in the Notre Dame archives and in some Van Dyke plates.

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
- Map ζ = z + c² ÷ z takes the circle \|z\| = a to the ellipse of semi-axes A = a + c²/a and B = a − c²/a, for c < a (**Cited**, MIT 18.354 notes, ch. 19 "Stream functions and conformal maps", read 2026-12-01 through a search summary; Wikipedia's Joukowsky page gives only z = ζ + 1/ζ and the unit circle to a plate, so it is not the source for the ellipse case). For A = 90, B = 36: **a = 63, c² = 1701, c = 41.2432** (**Computed**, rechecked 2026-12-01).
- **Correction: c² is not A² − B² in this form.** From the semi-axes above, A + B = 2a and A − B = 2c²/a, so **A² − B² = 4c²**, i.e. c² = (A² − B²) ÷ 4 = 1701, and the foci sit at ±2c = ±82.49 (**Computed**). "c² = A² − B²" is right only for the half-scaled map ζ = ½(z + c²/z), whose foci are at ±c (**Computed**). The build uses the form and numbers above; whoever writes the maths row or a unit test copies them, not "c² = a² − b²". Inverse: z = (ζ + √(ζ² − 4c²)) ÷ 2, taking the root with \|z\| ≥ a.
- Circle plane conjugate velocity W̃ = U e^(−iα) + iΓ ÷ (2πz) − U a² e^(iα) ÷ z² (**Cited**, Wikipedia, Joukowsky transform, with the centre at 0). This is dF/dz of the catalog's F(z) = U(z e^(−iα) + a² e^(iα) ÷ z) + iΓ ÷ (2π) ln(z ÷ a), so the row is right. Physical plane: u − iv = W̃ ÷ (1 − c² ÷ z²).
- **Sign convention.** With +iΓ ÷ (2π) ln z, positive Γ is **clockwise**: the line integral of velocity anticlockwise round a circle of radius 400 is −150.000 for Γ = +150 (**Computed**, rechecked 2026-12-01 with 20,000 points). Wikipedia's circle-plane velocity has the same +iΓ ÷ (2π(ζ − μ)) term (**Cited**, read 2026-12-01). Wikipedia's Kutta value Γ = 4πV R sin(α + …) is positive for positive α in the same formula, which is the clockwise, lift-up convention of Anderson (**Cited** for the formula; Anderson pp. 195 to 208 is cited there, unread here). Milne-Thomson writes velocity as minus the gradient of φ, so his signs differ (unconfirmed; step 1 checks before copying any formula from him).

### 4.2 Values the unit tests assert (all **Computed**, U = 1, px units)
| Test | Value |
|---|---|
| ψ spread on the ellipse, α ∈ {0°, 20°, 90°}, Γ ∈ {0, 150} | ≤ 1.1 × 10⁻¹³ (constant) |
| Max surface speed, flow along the major axis | **1.400000 U** at (0, ±36), = U(1 + B/A) with A the semi-axis along the flow and B the one across it, so 1 + 36/90; nose speed 9 × 10⁻⁹ (stagnation). The catalog's "1.4 U" is right; 1 + A/B = 3.5 belongs to the flow across (next row) |
| α = 20° (rechecked 2026-12-01) | max 1.778679 U near (−82.4, 14.5) |
| Flow across (α = 90°) | max 3.500000 U = U(1 + A/B), at the ends of the major axis |
| α = 30° | max 2.12897 U near (86.7, −9.6) |
| Circle for comparison | 2U at the shoulders, Cp from 1 to −3 (**Cited**, Wikipedia, circular cylinder) |
| Far field at (5000, 300) | \|u\| = 0.99991, ψ ÷ y = 0.99991 |
| 5-point Laplacian of ψ at (150, 60), α = 20°, Γ = 150, h = 0.5 | −3.1 × 10⁻⁸ (harmonic) |
| ψ at (0, 60), (0, 100), (200, 50), (−150, 40), α = 0, Γ = 0 | 32.000000, 80.246504, 46.999529, 35.340132 |
| ψ at (0, 60), (200, 50), (−150, 40), (0, −120), α = 20°, Γ = 150 | 36.069854, 12.602151, 91.775274, −78.911777 |
| Stagnation points, α = 20°, Γ = 0 | (±84.5723, ±12.3127) (circle angles α and π + α, mapped) |
| Stagnation with Γ = 150, α = 0 | sin θ_s = −Γ ÷ (4πUa) = −0.18947, so θ_s = −10.92° and 190.92°: both points, at (88.370, −6.821) and (−88.370, −6.821), move the same way (to −η); speed there 7 × 10⁻⁹. Max surface speed 1.665258 U at (0, 36) (rechecked 2026-12-01) |

### 4.3 Frames, signs and what speed does
- **Body frame used here** (Our reading): ξ axis from nose to tail, η axis to the car's right, so the nose is at ζ = −A and air arrives along +ξ. Then the relative air velocity is v_z − i v_x, so **α = −β** with β = atan2(v_x, v_z). Screen: X = η, Y = ξ (y down), which puts the nose up. The catalog row says "α the body slip angle": it is the slip angle with its sign flipped in this frame, and the row should say so.
- **The pattern does not depend on U.** Potential flow is linear: the shape depends only on α and Γ ÷ (Ua). "Line spacing goes as 1 ÷ U" holds only if Δψ is fixed in absolute units, and then spacing at 300 km/h is 1/15 of that at 20 km/h. **Catalog note:** this is a design mapping, not physics; the row needs a clamp (proposal: far-field spacing 36 px at 30 km/h easing to 18 px at 250 km/h, log in speed, MODEL).

### 4.4 Physical honesty: separation, yaw and the turning frame
- **No wake, no drag.** Potential flow gives equal pressure fore and aft and zero drag, d'Alembert's paradox; a real fluid of any viscosity forms a boundary layer, separates and leaves a wake (**Cited**, Wikipedia, circular cylinder). A car in crossflow is a bluff body, so the real picture in a drift has a wake the model lacks.
- **The bound "yaw-rate vortex" is physically tiny.** A body rotating in ideal fluid gains no circulation (Kelvin; unconfirmed source, step 1 cites Batchelor or Acheson). The only physical scale is the spinning-cylinder value Γ = 2πa²Ω (a viscous, Magnus-like effect, MODEL). For a 4.6 m car drawn 180 px long, a = 1.610 m: at 20 m/s and 0.5 rad/s Γ = 8.14 m²/s and the stagnation point moves 1.15°; at 10 m/s and 1.0 rad/s, 4.62° (**Computed**). Invisible in cruise drifting. A Hele-Shaw cell, the benchmark's apparatus, cannot make circulation at all when it is driven by pressure (**Cited**, Wikipedia, Hele-Shaw flow; McKee and Bush 2024, R12); McKee and Bush add it with an electric current in a magnetic field, and their Fig. 3(c) shows what a modest Γ does to a circle: lopsided, with both stagnation points moved, and no swirl (**Cited**). **Our reading:** if the Γ option is ever on, it must look like that photograph.
- **What yaw really does: the rotating frame (exact kinematics, recommended).** Seen from the car, still air moves on circles about the turn centre. Two exact terms: (1) the rotating ellipse's own inertial potential F_rot = −iΩ c² a² ÷ z² (Ω anticlockwise positive), the elliptic-cylinder result of Lamb's *Hydrodynamics* §72 (unread here; re-derived: the normal velocity matches the body's to 2 × 10⁻⁸ of Ωa); (2) subtract the frame rotation, ψ_rel = Im(F) + ½Ω\|ζ\|². ψ_rel is constant on the body (spread 1.6 × 10⁻¹²) and the relative speed vanishes at the turn centre, V ÷ \|Ω\| to the inside of the corner (0.72 of 783 px/s at the predicted point, body disturbance only) (**Computed**). At 20 m/s and 0.5 rad/s the turn radius is 40 m = 1565 px and a free line bows 64.7 px over a 900 px chord; at 10 m/s and 1 rad/s, 391 px and 259 px. This flow has uniform vorticity −2Ω in the car frame, so it is no longer potential flow there; it is still an exact stream function.
- **Sign of the turn.** A right turn is clockwise seen from above, Ω = −r in this frame. Whether Forza's `angular_velocity_y` is positive for a right turn is unconfirmed: `common/adas_road.rs` assumes positive-right and asks for the check. Check C: drive a steady right-hand circle and read the sign. If the bound Γ option is kept, Γ = +2πa² r (clockwise for a right turn, the sense the body drags the air).

### 4.5 The wake pair, honestly (Föppl, MODEL)
- Föppl (1913) found standing pairs behind a cylinder in a stream on the curve r₀² − a² = 2 r₀ y₀, with strength κ = −Γ ÷ (2πUa) = (r₀² + 1)(r₀² − 1)² ÷ r₀⁵ (a = 1); the upper vortex turns clockwise; the pair is marginally stable to symmetric and unstable to antisymmetric disturbances, the seed of vortex shedding (**Cited**, Vasconcelos et al., eqs 1, 9, 10 and §I). Images sit at a² ÷ z̄ᵢ (circle theorem, eq. 1).
- **Computed:** on the curve the vortex velocity vanishes to 2 × 10⁻¹⁶ at r₀/a = 1.5, 2, 3, with Γ ÷ (Ua) = 4.2017, 8.8357, 16.5483 (agreeing with the earlier lead's 4πUy₀(1 − a⁴/r₀⁴)). For our ellipse (α = 0) the cores sit at (98.7, ±10.3), (108.1, ±21.2), (129.3, ±42.2), (152.7, ±61.6), (177.4, ±80.0) px for r₀/a = 1.25 to 3.0; the tail is at 90. ψ stays constant on the ellipse with the pair and images, also with the pair turned to α = 20° (spread 1.3 × 10⁻¹³).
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
**The kit for this dash:** not read. This run was told to use no git commands, so PREBUILD.md, kits.rs and any manifest on the PR #18 branch were not opened; step 1 reads them (grep `aero_smoke_tunnel`). **Read 2026-12-01:** there is no kit. `PREBUILD.md` says AeroSmokeTunnel "draw[s] [its] figure from the model", `tools/asset-forge/src/prebuild/kits.rs` lists it with the procedural-only dashes, and `assets/clusters/aero_smoke_tunnel/` does not exist.

**Shared parts in the repo now:** `assets/adas/` meshes and sprites (`sport_sedan`, `suv`, `supercar`, `hypercar`, `ego_coupe`) as the source for orthographic plan views; `assets/glass/blue_noise_128.png` for dithering the 14 to 22% ink; `assets/fonts/saira-condensed/` and `assets/fonts/titillium-web/` for the MSDF atlases.

LIBRARY GAP: plan-view 1 px outline silhouettes of sedan, SUV and supercar (hypercar and coupe as extras), closed SVG paths about 180 px long with wheels and mirrors on separate layers, from the `assets/adas` meshes by a Blender orthographic line-art pass, shared with IsochromaticLoadPath's plan outlines.
LIBRARY GAP: smoke-filament grain, 4096×4096 seamless, a soft streak density texture (alpha only, fine turbulent grain, ≤3% modulation) laid along the computed lines, never drawing them; ComfyUI (SDXL) master.
LIBRARY GAP: smoke-rake nozzle tile, a single brushed-steel nozzle with its vapour bead, 64×96 px at 4K, tileable along the rake at the top of the flow window; Blender.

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
- MIT 18.354 (2015), ch. 19, Stream functions and conformal maps (the ellipse map): https://ocw.mit.edu/courses/18-354j-nonlinear-dynamics-ii-continuum-systems-spring-2015/ef91eb7ae926eb5668412487ba68aaef_MIT18_354JS15_Ch19.pdf
- McKee and Bush, Potential flows with electromagnetically-induced circulation in a Hele-Shaw cell (2024): https://arxiv.org/html/2410.07366v1
- Notre Dame archives, Frank N. M. Brown manuscripts (smoke photos 1942 to 1978): https://archives.nd.edu/findaids/ead/index/FMB001.HTM
- Not read online (cited through the pages above): Milne-Thomson, *Theoretical Aerodynamics*; Batchelor, *An Introduction to Fluid Dynamics*; Acheson, *Elementary Fluid Dynamics*; Anderson, *Fundamentals of Aerodynamics*; Lamb, *Hydrodynamics*.

**Smoke tunnels**
- Virginia Tech AOE 3054, Experiment 1, Flow visualization: https://borgoltz.aoe.vt.edu/aoe3054/manual/expt1/text.html
- NASA Glenn, Smoke and tuft flow visualization: https://www.grc.nasa.gov/WWW/K-12/airplane/tunvsmoke.html
- Oda and Hoshino, SAE 741029, Three-Dimensional Airflow Visualization by Smoke Tunnel: https://saemobilus.sae.org/papers/three-dimensional-airflow-visualization-smoke-tunnel-741029
- DLR, Schlörwagen flow image: https://www.dlr.de/en/images/2011/2/schloerwagen-flow-image_1835/
- Smoke-wire leads, unread: https://ui.adsabs.harvard.edu/abs/1977icia.cong...74C/abstract and https://ui.adsabs.harvard.edu/abs/1981aiaa.meetS....J/abstract

**Repo**
- `program/phases/07-cluster-factory/CATALOG.md` (brief, Psychedelic rules, maths row); `docs/design/families/modern-digital.md`; `docs/TELEMETRY_USAGE_MATRIX.md`; `crates/fh6-core/src/telemetry.rs`; `crates/fh6-clusters/src/common/adas_road.rs`; `/mnt/project-files/dash-research/fluid-maths.json` (lead only).

## 11. Pre-build check (orch-psychedelic, 2026-12-01)

Step-1 check by the Psychedelic orchestrator before the dash thread starts. Facts were corrected in place above (§4.1, §4.2, §4.4, §2, §8, §10); this section adds the golden inspection, the reuse gate, the sibling check and what is still open. No build, no GPU, nothing committed.

### 11.1 Facts checked
| Claim (catalog maths row or this note) | Result | Label |
|---|---|---|
| ζ = z + c²/z maps a circle to the ellipse | Yes, for \|z\| = a > c: semi-axes a ± c²/a | **Cited** (MIT 18.354 ch. 19) |
| "c² = a² − b²" | **Wrong for this form.** A² − B² = 4c²: c² = 1701, a = 63 for semi-axes 90 and 36. c² = A² − B² holds only for ζ = ½(z + c²/z) | **Computed** |
| ψ constant on the ellipse | Spread ≤ 9.2 × 10⁻¹⁴ for α = 0°, 20°, 90° and Γ = 150 | **Computed** |
| Shoulder speed 1.4 U | Yes: U(1 + B/A), A along the flow (the major axis), B across. 1 + A/B = 3.5 U is the flow across the body | **Computed** |
| Far field uniform | \|u\| = 0.99991 and ψ ÷ y = 0.99991 at (5000, 300) | **Computed** |
| Line spacing ∝ 1/U | Not physics: the streamline shape is the same at every U. Spacing goes as 1/U only if Δψ is fixed in absolute units; a design mapping with a clamp (§4.3) | **Computed**, **Our reading** |
| iΓ/(2π) ln(z/a) and its sign | Positive Γ is clockwise (circulation −150.000 anticlockwise for Γ = +150); same sign as Wikipedia's circle-plane velocity | **Computed**, **Cited** |
| Smoke lines are streamlines | Only in steady flow (filament lines) | **Cited** (VT AOE 3054) |
| Hele-Shaw shows potential flow | Yes, same Laplace equation; no circulation unless driven electromagnetically | **Cited** (Wikipedia; McKee and Bush) |
| F. N. M. Brown, Notre Dame | 2D smoke tunnel from 1940, kerosene smoke, a movable rake; photographs 1942 to 1978 in the university archives; no open image found | **Cited** (search summaries of the archive finding aid and Mueller's review; Mueller's text is a garbled scan, so treat details as unconfirmed) |
| Van Dyke plates | Fig. 1 (Peregrine), 24, 40 to 42 (Taneda) located through Stoter's album pages | **Cited** (2026-11-28 reading, links unchanged) |

### 11.2 Five-golden benchmark inspection (DESIGN_BAR §1)
- **LiquidGlass 02:** true black between parts and a gear that wins at once. This dash must keep the tunnel off the black between instruments: the flow window dissolves to `#000000` at its edges, never a grey panel.
- **PorscheAnalog 02:** real hardware depth and one contrast hue (orange) on the hands. The smoke rake nozzles and the silhouette rim must look made (lit 1 px rims, not flat vectors), and one hue carries the live data.
- **BoschDdu 02:** strict grid and tabular numbers. Speed must be tabular Saira 600 that does not shift as digits change, and labels sit on one baseline.
- **Gt7HoodPro hood 02:** the family pattern-setter: frameless, a thin rail, speed and gear set apart by one hairline, everything else very quiet. The tunnel must stay as quiet as GT7's side parts; at a glance only gear, speed and the strip read.
- **RetroCyber 02:** a real emissive medium with ghost segments and phosphor. The smoke is this dash's medium: it must look like lit vapour (soft, slightly glowing filaments with 1/\|u\| width), not a vector contour plot.

### 11.3 Kit and prebuild reuse gate
- `KPR1`: yes. No kit: `program/phases/07-cluster-factory/PREBUILD.md` (figure from the model), `tools/asset-forge/src/prebuild/kits.rs` line 15 (procedural only); `assets/clusters/aero_smoke_tunnel/` does not exist.
- `KPR2`: yes. Contour lines: `Shape::Polyline` (`crates/fh6-kit/src/shape.rs`), in chunks of at most 8 segments (`docs/kit/README.md`: a polyline evaluates every segment over its whole bounding box). Streamlines never cross, so the HopfFibration finding (2-segment chunks for crossings) does not apply. Points budget `MAX_POINTS` = 16,384 per scene (`crates/fh6-kit/src/scene.rs`): 15 lines × 400 points = 6,000 fits, with 9-point chunks (shared end points) about 6,750. Springs and deadbands: `anim.rs` (`Spring`, `Hysteresis`, `Strobe`). Legibility under the readouts: `Pool` (`pool.rs`, at most 6). Dithering: `assets/glass/blue_noise_128.png`. Silhouettes: `assets/adas/*.glb` through the mesh pass (`mesh.rs`) or as resvg SVG (`ImagePaint`). Glow on the smoke: bloom stays off (≤22% ink).
- `KPR3`: yes. `common/`: `HeroGear` (`hero_gear.rs`), `TabularSpeed` (`speed.rs`), `ShiftLights` and `draw_pod` with `PodShape` diamonds and `LimiterCue` (`shift.rs`), `PathRibbon` for the crown ribbon (`ribbon.rs`), `micro_label`, `shy` and `logo_zone` (`label.rs`), `felt_force` (`gball.rs`) for the light azimuth. `review.rs` states and `housing.rs` (frameless, no housing). Do not reuse `adas_road.rs` (perspective road, wrong view) except for its yaw-sign note.
- `KPR4`: NOT ASSESSED (no recipe yet). The silhouettes come from `assets/adas/` meshes by an orthographic line-art pass through `tools/asset-forge/src/hero/` (`Scene`, `Rig`, `part.rs`), never a hand-written bpy string.
- `KPR5`: yes, two departures to justify: (1) CPU streamline marching (RK2) instead of a per-pixel analytic pass, because a cluster has no custom fragment shader (CATALOG, "What the kit can draw today", route (a)); (2) marching squares is **not needed**: the stream function is closed form, so each line is traced from its upstream seed by integrating the velocity, which is cheaper and smoother than contouring a grid. No marching-squares helper exists in the kit or `common/` (searched 2026-12-01); none should be written for this dash.
- `KPR6`, `KPR7`: NOT ASSESSED (closing stage).
- `KPR8`: NOT ASSESSED (no asset yet). The smoke grain from ComfyUI must be checked at 1:1 for tiling; if it bands, drop it, since line width from 1/\|u\| already gives the smoke look.
- `KPR9`: NOT ASSESSED. The grain prompt describes only the material ("fine white vapour filaments, laminar smoke, black background"), never gauges or dials.
- Findings:
  - IsochromaticLoadPath also needs plan-view car outlines. One shared set (sedan, SUV, supercar, plus hypercar and coupe) from `assets/adas/`, made once, saves a second Blender pass; the brief's classes differ (single-seater, GT, SUV, truck there), so the shared set should cover the union.
  - The car class to silhouette map needs `car_class` (offset 216) or `car_group` (232) values checked against the game (check C); `car_group` may be the better key (body type), unconfirmed.

### 11.4 Siblings and the repeated skeleton
AeroPlasmaBlade (Sci-Fi, hood) draws nine hairline streamlines across a delta wing that peel off a tip with a plasma discharge on its edges: emissive, glowing, a wing, separated flow. This dash is the opposite: no glow, a car body in plan, closed-form unseparated flow at ≤22% ink, lines that part at the nose and close behind. At thumbnail size the tell is the shape (a lens-shaped parting round a car vs a triangle) and the light (soft vapour vs neon edges). IsochromaticLoadPath also shows a car from above, but its light is inside the body (fringes at the tyres) and the outside is black; here the body is empty and every line is outside it. TeslaAdas shows the car from behind in perspective on a road with traffic; here there is no road, no perspective and no other car. Against the other Psychedelic dashes (sand on a tilted plate, aurora rays, pendulum arcs, liquid metal, stress fringes, shear bloom) this is the only one whose figure is parallel flowing lines.

**The audit's repeated skeleton** (a centre lens, plain speed at the right, a bead row above, a wordmark below) is what the brief describes: gear at X 1920, speed at +320, diamonds above, tag below. **Proposal for the board: put the readouts on the tunnel.**
1. **The gear lives inside the car.** The body interior is the one place guaranteed free of lines and black, so the gear gets legibility for free. Scale the car so the glyph fits: heading up, about 400 px long and 160 px wide (ellipse A = 200, B = 80, same 2.5 ratio as 90 and 36), with the Saira Condensed 800 gear at cap 200 standing in the cabin. This also fixes the window-height problem of §9.1.
2. **The strip is the smoke rake.** The 11 modern11 diamonds sit on the inlet edge of the window as the rake's nozzles, each feeding one streamline. Rpm lights nozzles from both ends inward (family grammar); a lit nozzle feeds its line at full 22% ink, an unlit one at 14%. The limiter strobes only the nozzles; the lines stay calm.
3. **Speed sits at the outlet** downstream of the tail, on a `Pool` legibility backing, tabular, as a tunnel's airspeed readout; the lines pass behind the pool. The β yaw readout ("YAW 12°", exact) sits beside it, shown only while sliding.
4. **The crown ribbon becomes the tunnel wall:** the thin 1100 px tach ribbon runs along one or both side walls of the window (7 → 14 px), so the window itself is framed by the tach and no separate arc floats above.
5. **The MODEL tag and the logo zone** go on the test-section placard at a window corner, shy, not centred under the gear.
The direction check must still confirm the gear wins the 150 ms glance inside a 1 px rim, and that a car-shaped outline round the gear does not read as one more centre lens.

### 11.5 Open questions
1. Does the board accept the gear-in-the-car layout (§11.4), which changes the brief's 180 px car and 900×200 window? A brief change goes in the handover.
2. Forza's sign of `angular_velocity_y` for a right turn (check C), and which telemetry field picks the silhouette (`car_class` or `car_group`).
3. Is the Föppl wake pair kept (MODEL, set by crossflow) or dropped for a clean fore-aft symmetric picture? The brief says "strength follows yaw rate", which cannot hold (§4.5).
4. Strouhal number for the optional Kármán street (§5) is still uncited; drop the option if nobody needs it.
5. The smoke-wire timeline technique (Corke and Nagib, 1977) is still unread.

### 11.6 What the build thread can skip
- Re-deriving the map, the potential, the sign of Γ and the §4.2 test values: all rechecked 2026-12-01 with an independent script; copy them into the unit tests.
- Searching for a prebuild kit: there is none (KPR1).
- Searching for a plan-view car smoke photograph or an open F. N. M. Brown image: two searches found none; use R1 (geometry), R12 (circulation), R5, R7 and R13 (smoke look).
- Writing a marching-squares contourer: trace the lines from their seeds instead (KPR5).
- The five-golden inspection (§11.2), unless the goldens change on `main`.
- Rebuilding the references list: `SOURCES.md` on the FH6 drive has eleven rows with licences.

## 12. Recovered draft research checkpoint — 2026-12-22 (historical evidence)

The exact research note from the original AeroSmokeTunnel draft head `ed798608` is retained below for provenance, including its later reference inventory, CPU flow calculations, model choices, and kit-reuse notes. Sections 1–11 above remain the operative research and current corrections. Where the draft differs (including smoke drift speed, yaw smoothing, or rendering method), the difference is unresolved until the active board, code and runtime validation establish it; the historical snapshot is not a new design ruling or visual sign-off.

~~~~markdown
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
~~~~
