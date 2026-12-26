# BionicSpaceframe: research note

Build #68, catalog row 39, Hypercar category, Target `inspired` (by the Czinger 21C's printed node chassis; the 21C is not in the game), Race Dash family, view cockpit, new dash. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here with `python3 -I` (and numpy) from cited or repo values, with the inputs and numbers shown. **Our reading** is a conclusion drawn for this dash, including what a photo shows, open to the direction check. "Unconfirmed" marks what step 1 must still check. Telemetry fields marked "decoded, offset confirmed at check C" are read by the decoder since main 60c99c9 and wait only for the real-game check at the PC.

## 1. The real display and the real structure

The dash is `inspired`, and it borrows from two real things on one car: the printed node structure (the brief's subject) and the 21C's own driver display (what an owner would recognise). Research found a third, closer target: the **NeuralNode** of the 2026 21C Spyder, a printed exoskeletal dash structure that holds the instrument panel. It is the brief's idea built for real, and it should lead the board.

### 1.1 The printed structure (kept)
| # | Fact | Label and source |
|---|---|---|
| S1 | Divergent's Adaptive Production System (DAPS) designs parts by computation, prints them by laser powder bed fusion and bonds them in a fixtureless robot cell with in-house adhesives; "over 350 AM parts" on the 21C, about 20% of its mass. | **Cited**, [Metal AM, Winter 2021](https://www.metal-am.com/articles/metal-3d-printing-in-automotive-how-the-czinger-21c-is-redefining-next-generation-car-manufacturing/) |
| S2 | Printed parts include the front and rear impact structures, the rear subframe, the front structural assembly, suspension arms, the steering column and the gearbox case. | **Cited**, same (Figs. 2 to 6, 12); [ASME 2025](https://www.asme.org/topics-resources/content/3d-printing-meets-high-performance-in-czinger-hypercars) |
| S3 | Topology optimisation sets the material by the real loads; the result is "organic, skeleton-like shapes", and the rear subframe "is commonly compared to a metal skeleton". | **Cited**, ASME |
| S4 | The alloys are Divergent's own: commercial printable aluminium (Scalmalloy named) did not survive their crash design, so they engineered their own; the BrakeNode is "Czinger's proprietary Z301 aluminum alloy". | **Cited**, Metal AM; [Czinger 21C Spyder press release](https://www.czinger.com/new-czinger-21c-spyder) |
| S5 | The 2015 Blade, the forerunner: nodes "printed from aluminum and then joined together using carbon fiber tubing", "similar to lugs used in building bicycles". | **Cited**, [Make, 2015](https://makezine.com/article/digital-fabrication/3d-printing-workshop/3d-printed-super-car-top-gear-crowd-love/) |
| S6 | Node to tube joint (Divergent patent US 11,110,514): the node's spigot sits inside the tube; four printed sealing grooves with O-rings bound three adhesive paths; adhesive goes in at one port under vacuum and leaves at another; the node may have a hexagonal base and a hollow centre. | **Cited**, [Google Patents US11110514](https://patents.google.com/patent/US11110514) |
| S7 | What a node looks like on the car: satin pale-grey metal, not brushed; webs with triangular lightening windows, thin ribs, round machined bosses with black socket-head bolts, smooth tubes between nodes, all against a black carbon tub. | **Our reading** of photos 1 to 5 (Section 2) |
| S8 | Generative design with beams: Autodesk's research extracts a frame of straight beams from a topology-optimised field by tracing its skeleton, and snaps junction angles to a chosen range such as 45° or 90°. | **Cited**, [Autodesk Research 2023](https://www.research.autodesk.com/blog/new-research-brings-beam-structures-to-generative-design/) |

### 1.2 The 21C driver display (kept where it fits)
Photo 6, a 21C Blackbird at the Quail in 2023, parked with the display on, is the only clear view found. Everything in D1 to D7 is **Our reading** of it unless marked.
| # | Feature |
|---|---|
| D1 | One landscape TFT behind a small lozenge wheel (flat top and bottom, silver spokes, a bronze 12 o'clock band), in a carbon hood with angled sides, carried on a silver printed bracket. Top Gear: "the simple, clear screen beyond it mounted on a 3D printed structure" (**Cited**, [Top Gear first drive 2025](https://www.topgear.com/car-reviews/czinger/21c/first-drive)); SlashGear: "small gauge cluster" whose supports are printed (**Cited**, [SlashGear](https://www.slashgear.com/2152451/czinger-21c-first-drive-hypercar-price-performance/)). |
| D2 | A central lens shape made of two shallow arcs. Inside the upper band, centred, a digital rpm readout ("0 RPM"). Amber curved bars at the left and right ends of the lens, each with a small icon (fuel pump left, battery right as far as the photo shows; unconfirmed). |
| D3 | Speed in the centre, large white digits in a rounded hexagonal frame, "MPH" under it. |
| D4 | Below: "AUTO N GEAR", the gear letter larger and white, then a gold italic "21C" mark. |
| D5 | Left column: media (album art and track), clock, outside temperature; bottom left TRIP. Right column: drive mode in a box ("TOUR"), cabin temperature; bottom right ODO. |
| D6 | Colour: near-black navy ground, white numerals, amber and gold accents, a green icon top left. The gold may be Blackbird trim (unconfirmed). |
| D7 | The driver display doubles as the infotainment, with wireless CarPlay (**Cited**, Spyder press release; [Jalopnik 2026](https://www.jalopnik.com/2236170/czinger-21c-spyder-more-downforce-than-any-convertible-reveal-specs/)). Shift lights, the rev bar in motion and any start-up animation were not found: unconfirmed, step 1 frame-steps an onboard video (Goodwood 2024 and Laguna Seca record laps exist). |

### 1.3 The NeuralNode (the better target)
The Spyder's NeuralNode replaces "the multi-part structure of a conventional dashboard with a single integrated system", "with an exoskeletal form"; it is "Encasing the instrument panel before reaching toward the driver"; air flows to the vents through hollow channels inside it; "two arms extend from either side" as mounts for machined-metal controls (**Cited**, Spyder press release; Jalopnik). Our reading: the brief's cluster "hung in a spaceframe from two column mounts" is the NeuralNode seen from the seat. Keep the two arms as the two column mounts, the exoskeleton as the frame, and the hollow channel as the brief's 12 px LED channel milled along the beam.

### 1.4 Departures (each also in Section 9)
Brushed titanium, not satin aluminium (S4, S7); struts are metal, not carbon tubes (S5); no screen, no hood: the modules hang in the frame (D1); the gear is giant and centred in the hub (family rule), where the 21C centres speed and puts the gear small below (D3, D4); media, climate, mode and clock are dropped (Section 5).

## 2. Reference photos

No image bytes could be saved from the cloud session; every item is listed for the PC to fetch. The Commons `Special:FilePath` links redirect to the full image.

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Bare 21C chassis: tub, front structure, BrakeNode-era upright, rear subframe | https://commons.wikimedia.org/wiki/Special:FilePath/Czinger_21C_chassis_at_Quail_2023.jpg | [Commons file](https://commons.wikimedia.org/wiki/File:Czinger_21C_chassis_at_Quail_2023.jpg) |
| 2 | Front structure close: webbed nodes, lightening windows, machined bosses, bolts | https://commons.wikimedia.org/wiki/Special:FilePath/Czinger_21C_chassis_front_at_Quail_2023.jpg | Commons, same series |
| 3 | Rear structure and subframe, the "skeleton" | https://commons.wikimedia.org/wiki/Special:FilePath/Czinger_21C_chassis_rear_at_Quail_2023.jpg | Commons |
| 4 | Rear suspension: printed arms and nodes | https://commons.wikimedia.org/wiki/Special:FilePath/Czinger_21C_rear_suspension_at_Quail_2023.jpg | Commons |
| 5 | Front suspension | https://commons.wikimedia.org/wiki/Special:FilePath/Czinger_21C_front_suspension_at_Quail_2023.jpg | Commons |
| 6 | Interior: driver display on its printed bracket, hood, wheel (Section 1.2) | https://commons.wikimedia.org/wiki/Special:FilePath/Czinger_21C_blackbird_interior_at_Quail_2023.jpg | Commons |
| 7 | Brake upright and caliper | https://commons.wikimedia.org/wiki/Special:FilePath/Czinger_21C_brake_at_Quail_2023.jpg | Commons |
| 8 | Rear structure render (Fig. 3), steering column (Fig. 4), assembled rear structure (Fig. 12) | unknown | [Metal AM article](https://www.metal-am.com/articles/metal-3d-printing-in-automotive-how-the-czinger-21c-is-redefining-next-generation-car-manufacturing/) |
| 9 | NeuralNode cockpit of the 21C Spyder | unknown (press images) | [Czinger Spyder release](https://www.czinger.com/new-czinger-21c-spyder), [Jalopnik](https://www.jalopnik.com/2236170/czinger-21c-spyder-more-downforce-than-any-convertible-reveal-specs/), [Motor1 gallery](https://www.motor1.com/photos/930741/czinger-21c-spyder/) |
| 10 | Cockpit and display in use, 24 photos | unknown | [Top Gear first drive](https://www.topgear.com/car-reviews/czinger/21c/first-drive) |
| 11 | Node with sealing grooves, adhesive ports and hex base (FIGs. 1 to 2) | unknown | [US11110514](https://patents.google.com/patent/US11110514) |
| 12 | Freeform against beam-optimised footbridge; GE bracket as a beam lattice | unknown | [Autodesk Research](https://www.research.autodesk.com/blog/new-research-brings-beam-structures-to-generative-design/) |
| 13 | Michell's examples a to e (e: 45° rhumb lines between two couples) | unknown | [Wikipedia: Michell structures](https://en.wikipedia.org/wiki/Michell_structures) |
| 14 | Anisotropic against isotropic microfacet spheres (Fig. 9.25) | unknown | [PBR book 4ed §9.6](https://pbr-book.org/4ed/Reflection_Models/Roughness_Using_Microfacet_Theory) |

Drive `references` folder: [bionic_spaceframe/references](https://drive.google.com/drive/folders/1jna2urjPHjrKy97mtl1vd8UBFgWsdqzJ) (holds `SOURCES.md`).

## 3. How the real thing behaves, with motion notes

A chassis does not move, so the behaviour that matters is how light moves on metal, plus the 21C display (unconfirmed in motion, D7). Each state lists the dash's behaviour; the light model is Section 4.3.
| State | Real thing | The dash |
|---|---|---|
| Start-up | 21C display start-up not found (unconfirmed). | Frame first: one highlight sweeps the struts from both mounts to the hub (the light azimuth swinging −160° to −135°, 600 ms, decelerate), then the hub, gear and beam fade up. No module lights before its node is lit. |
| Idle | A still structure under still light shows still highlights. | Frozen: constant G, constant highlights (the brief's own rule). Beam channel at idle level; only ranks 1 to 3 glow. |
| Cruise | 21C: speed and rpm digits update (D2, D3). | Highlights move only with lateral G. Speed digits tabular, last digit with hysteresis. |
| Pull to the limiter | 21C shift lights unconfirmed. | Pods fill outside-in in the 36 px strip on per-car, per-gear thresholds, 0 ms attack (tokens); the beam LED channel fills along the beam. |
| Limiter | Unconfirmed. | Only the pod strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode; node bosses hold a steady `shift` reflection (Section 7). |
| Gear change | The 21C's gear letter changes (D4). | Load-path glint along the strut chains (Section 7); the gear is the only large moving element. |
| Braking | Real metal: no change. | Light leans with longitudinal G (tokens: 6° per g); the frame keeps still. |
| Drift, lateral G | Real metal: highlights slide along curved members as the light turns (Section 4.3). | Highlights slide along every strut, up to 185 px at 1.5 g (**Computed**, 4.3); ±4 px frame parallax. |
| Reverse, neutral | 21C: "AUTO N GEAR" (D4). | `R` and `N` in the hub; glint suppressed for shifts into or out of N and R (Section 6). |
| Shut-down | Unconfirmed. | The reverse of start-up; frame last. |

## 4. The maths and physics

### 4.1 The catalog row, checked
Row: Michell truss, members along principal-stress lines, θ_p = ½ atan2(2τ_xy, σ_xx − σ_yy); round a point load the two families are the spirals r = r₀ e^(±θ); test: the families cross at 90° everywhere.
- Michell (1904): optimal frames are made of orthogonal families of curves, either tangents and involutes or **intersecting logarithmic spirals**; his example (e) for two equal and opposite couples is rhumb lines at 45° to the meridians (**Cited**, [Wikipedia: Michell structures](https://en.wikipedia.org/wiki/Michell_structures), from Michell, Phil. Mag. 8(47), 589 to 597).
- The plane case that gives r = r₀ e^(±θ) is a **couple applied to a hub** (Michell's torque wheel), not a point force: round a hub carrying torque T the field is pure shear, τ_rθ = T ÷ (2π r² t), σ_r = σ_θ = 0, so the principal directions lie at 45° to the radius, and a curve at 45° to the radius obeys dr ÷ (r dθ) = ±1, which is r = r₀ e^(±θ) (**Computed**). The row's "point load" should read "a couple (torque) at a hub"; the formula and the test are right. This fits the brief, whose glint is "shift torque" leaving the hub. Catalog correction: wording only.
- **Test values (Computed):** converting that polar field to Cartesian and applying the row's θ_p formula gives θ_p − (polar angle) = 45.000000° at (300, 0), (0, 300), (420, 210), (−250, 140) and (100, −380). Unit tangents of r = e^θ and r = e^(−θ) at their crossing have dot product 2.2e−17, so 90°.

### 4.2 The frame as a discrete torque wheel (Computed)
- **Mounts.** (±420, +210) lie at R_m = 469.57 px from the hub centre, at polar angle 26.565° (screen y down).
- **Arc length.** On r = r₀ e^(±θ), ds = √2 r dθ, so the arc from r₀ to R is s = √2 (R − r₀). With hub radius r₀ = 150 px (the gear cap 240 needs a ring of about that radius; the board sets it): s = 451.95 px (numerical check 451.95), sweeping 65.39° of polar angle. At 4000 px/s the glint takes **112.99 ms** hub to mount. For r₀ = 140 or 160: 466.09 px, 116.5 ms; 437.80 px, 109.5 ms.
- **Which spirals reach the mounts.** From r₀ = 150 the spiral reaching the right mount starts on the hub at −38.82° (r = r₀ e^(+θ) family) or at 91.95° (the other family); mirror for the left mount.
- **48 struts, exactly.** n spirals per family, spaced 2π ÷ n, cross at radii r₀ e^(kπ ÷ n). For n = 8 and r₀ = 150 the crossings are at 222.1, 329.0 and 487.2 px: three segments per spiral between hub, two node rings and the mount circle, times 16 spirals = **48 struts**, the brief's cap. Every crossing is a node, so every strut ends in node bosses, as the brief demands.
- **It does not fit whole.** The cockpit envelope runs from y −320 to +240 about the anchor (CLUSTER_PROMPT step 2), so a wheel of radius 470 or 487 leaves the envelope above and below. Our reading: keep the exact spiral net inside the circle that touches the beam (about r = 300), and carry the members that would leave it to the beam nodes (top) or the two mounts (bottom) as straight chords, the way Prager-type discrete trusses end on supports. The board decides; the spiral part stays exact and testable.
- **Taper.** In the pure-shear field the force per member is τ times the member spacing, (1 ÷ r²) × r, so a fully stressed member's area goes as 1 ÷ r and a round strut's drawn width as 1 ÷ √r. From r 150 to 470 the width falls by √3.13 = 1.77, for example 9 px at the hub to 5 px at a mount. Thick at the hub, thin at the mounts: honest for torque at the hub, the opposite of a "growing from the mounts" look. The stress at the hub is 9.80 times that at a mount.

### 4.3 Brushed titanium and the sliding highlight
- **Anisotropic GGX.** D(m) = 1 ÷ (π α_x α_y cos⁴θ_m (1 + tan²θ_m (cos²φ_m ÷ α_x² + sin²φ_m ÷ α_y²))²), Λ(ω) = (√(1 + α²(φ) tan²θ) − 1) ÷ 2 with α²(φ) = cos²φ α_x² + sin²φ α_y², G = 1 ÷ (1 + Λ(ω_o) + Λ(ω_i)) (**Cited**, PBR book 4ed §9.6, Trowbridge-Reitz). It reduces to the isotropic lobe of `docs/specs/optics.md` §7 when α_x = α_y. optics.md has no anisotropic form yet; the lead should know.
- **Kit numbers.** The strut swatch uses roughness 0.3 and anisotropy 0.85 (kit manifest). With the Disney mapping α_x = r² ÷ a, α_y = r² a, a = √(1 − 0.9 anisotropy) (mapping from Burley 2012, read only through a search listing: unconfirmed), α_x = 0.1857, α_y = 0.0436, ratio 4.26, and the lobe's half-maximum is 6.98° across the grooves and 1.61° along them (**Computed**).
- **Which way the streak runs.** A brushed surface's highlight stretches across the grooves. A strut brushed along its length (the brief's "tangent-aligned") therefore shows a soft, wide sheen band along its length; a lathe-turned strut shows a crisp line. Our reading: keep tangent-aligned brushing for the struts (soft, low greeble) and use turned finish only on the machined node bosses, so bosses sparkle and struts glow.
- **Titanium reflectance.** Linear F0 of titanium (0.4432, 0.3993, 0.3599), luminance 0.406 (**Cited**, [Adobe metal references](https://experienceleague.adobe.com/en/docs/substance-3d/general-knowledge/asm/metal-material-references); Computed luminance). The kit swatch was rendered with (0.542, 0.497, 0.449), luminance 0.503, a common real-time table value whose source was not checked here (unconfirmed). Aluminium, the real node metal, is (0.916, 0.923, 0.924), luminance 0.921. The brief's base ≤12% luminance is met by environment and roughness, not by F0: the tokens' `brushedTitanium.base` #2A2E35 has relative luminance 0.0270 (**Computed**).
- **The highlight slides along a spiral, exactly.** For a key light low over the screen, the brightest point on a curved member is where its tangent is square to the light's screen direction. On a 45° spiral the tangent angle is θ ± 45°, so a light turn of Δφ moves the bright point by Δθ = Δφ, an arc of √2 r Δφ. The kit's light turns 25° × clamp(g_lat ÷ 1.5) (optics.md §7), so at 0.3 g, 0.8 g and 1.5 g the bright point travels 31, 82 and 154 px at r = 250, and 37, 99 and 185 px at r = 300 (**Computed**). This makes the brief's "highlights slide along every strut through a corner" a physical result, not an effect.

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Light azimuth, strut highlights | `acceleration_x` via `Signals::g_lat` | verified | −135° + 25° clamp(g_lat ÷ 1.5) (optics.md §7), `light` spring |
| Light lean | `acceleration_z` via `g_long` | verified | 6° per g (tokens `glass.optics.tiltDegPerG`) |
| Frame parallax ±4 px | g_lat | verified | family: frame ±4, modules ±2, data 0 |
| 10 pods, strobe, beam LED channel | `current_engine_rpm`, `engine_max_rpm`, `engine_idle_rpm` | verified | `Signals::shift_rpm`, car-profile and per-gear thresholds, outside-in, 0 ms attack |
| Gear in the hub | `gear` | verified | `Gear` enum |
| Load-path glint direction | gear up or down edge | verified | up: hub to mounts; down: mounts to hub (Section 7) |
| Speed, left sub-node | `speed_ms` | verified | `Signals::unit`, hysteresis on the last digit |
| Tyre nodes, thermal steps | `tire_temp_fl` .. `_rr` | decoded, offset confirmed at check C | unit not stated (Forza titles have sent °F; unconfirmed); bands after check C reads a cold start |
| Tyre nodes, 1 px slip outline | `tire_combined_slip_*` | decoded, offset confirmed at check C | normalised: 0 full grip, above 1.0 loss of grip ([FH6 Data Out](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation), as read by the RackFocus note); outline at 0.8, `warning` above 1.0 |
| Lap tiles, right | `current_lap`, `last_lap`, `best_lap`, `lap_number`, `race_position` | decoded, offset confirmed at check C | seconds, 0.0 when not in a race; free roam swaps to `power_watts` (`Signals::power_unit`), `boost_psi`, `distance_traveled`; fallback timer from `timestamp_ms` |
| FUEL lamp | `fuel` | decoded, offset confirmed at check C | 0 to 1; lit below 0.10; hidden if the value never changes in a session (family: no lamp that can never light) |
| LIM lamp | rpm, max rpm | verified | rpm ≥ 0.99 × max with hysteresis |
| SPIN lamp (MODEL) | `tire_slip_ratio_*` of the driven wheels by `drivetrain_type`, `accel` | decoded, offset confirmed at check C | any driven \|ratio\| > 1.0 with throttle > 0.2 for 100 ms |
| LOCK lamp (MODEL) | `tire_slip_ratio_*`, `brake` | decoded, offset confirmed at check C | any \|ratio\| > 1.0 with brake > 0.2 for 100 ms; sign convention unconfirmed |
| Node part numbers (idea, below) | `car_class`, `car_performance_index`, `num_cylinders`, `drivetrain_type` | decoded, offset confirmed at check C | engraved text, set once per `car_ordinal` |

**TC and ABS.** FH6 sends no assist or intervention state, so a lamp named TC or ABS would claim something the dash cannot see. The slip they act on is in the packet, so the brief's "synthesised TC/ABS" become **SPIN** and **LOCK**, labelled MODEL, as the RackFocus note also recommends (**Our reading**). The family spec's "rear slip > 0.15" reads as a raw ratio; in FH6's normalised units it needs about 1.0 (same finding as RackFocus; the lead may already have it).

### What the game cannot send
Each dropped part of the real 21C display with its **bold replacement** (R = recommended). Nothing is faked; anything modelled carries MODEL.
1. **Media and CarPlay (D5, D7).** **R: the build plate.** Real printed nodes carry part numbers; the left column mount's boss carries an engraved plate set from the car: class and PI, cylinder count and drivetrain ("S1 · 900 · 8 CYL · AWD"). Exact, decoded, still. Second: a **drivetrain torque map**: the driven axle's tyre nodes get a 1 px `secondary` inner rim, chosen by `drivetrain_type`.
2. **Outside and cabin temperature (D5).** **R: the tyre nodes** (decoded temperatures in thermal steps, already in the brief). Second: an engine **LOAD** readout, torque ÷ the car's learned peak torque (`torque`, decoded; fallback P × 60 ÷ (2π rpm)).
3. **Drive mode TOUR, Street, Sport, Track, Track+ (D5).** **R: the zen tier as the dash's own mode**: the user's choice of full frame or beam and hub only (the brief's zen tier), shown as an engraved word on the right mount; a setting, not data. Second: the car's class letter from `car_class` in the same box.
4. **Hybrid battery state and regen (D2 right bar, unconfirmed).** **R: the power-flow beam**: the beam LED channel's fill follows rpm (brief) and its far end shows `power_watts` sign, ink when driving, `secondary` when the engine drags (negative power, if FH6 sends it; unconfirmed). Second: the right end bar of the 21C's lens kept as a short arc of `boost_psi`.
5. **Trip and ODO (D5).** Not dropped: `distance_traveled` (decoded) is the free-roam tile's trip, labelled TRIP, never ODO (the game has no odometer).
6. **Front-axle lift and ride height** (21C feature; Spyder text and SlashGear). **R: tyre nodes ride the suspension**: each tyre node moves ±3 px with `normalized_suspension_travel_*` (decoded), so the lower frame visibly carries the car. Second: none needed.
7. **Clock, warnings and service messages.** **R: nothing; black OLED.** The frame is the content, and empty lattice is the design. No replacement is invented for space that never existed in the frame.

## 6. Edge cases
1. **Max rpm 0 or tiny, idle near max.** Guard `shift_rpm.max(1.0)` and (max − idle) ≥ 1; hide pods and the beam channel, keep gear, speed and frame.
2. **12,000+ rpm and diesels at 4,500.** Thresholds from the car profile; the 10 pods and the channel are fractions, so nothing changes. The 21C itself revs to 11,000 (**Cited**, Top Gear; Spyder release); Wikipedia's infobox gives 11,500 rpm for peak power and its text 10,500 (**Cited**, [Wikipedia](https://en.wikipedia.org/wiki/Czinger_21C)), so do not quote a 21C redline on the product page without the maker's figure.
3. **EVs.** Single gear, no idle: no gear edges, so no glint; the channel runs from 0. The frame still lives with G.
4. **Reverse, neutral, gear above 10.** No glint into or out of N or R (no torque flows through a neutral); `Gear::from_raw` maps above 10 to N (repo).
5. **Units.** Speed from `Signals::unit`; power from `Signals::power_unit`.
6. **Limiter bounce of about 50 rpm a frame.** Hysteresis on the last pod and the LIM lamp; the glint is edge-driven by gear only.
7. **Spikes and crashes.** Clamp the light's swing at 1.5 g (kit does); a gear edge during a 3 g spike still glints once. Never drive strut motion from G beyond the ±4 px parallax.
8. **Airborne.** G near 0, light returns to rest on its spring; landing spike clamped.
9. **Stale or paused stream.** The host hides the dash; on resume the light starts at rest and no glint is replayed.
10. **Fast shifts.** At most one glint per family in flight; a new edge restarts it (113 ms per pass, so three shifts a second never overlap).
11. **Glint sampling.** 4000 px/s is 66.7 px a frame at 60 Hz and 33.3 at 120 (**Computed**): draw the glint as an arc-length Gaussian at least 140 px long (two frame steps), or it reads as hopping dots.
12. **Reduced-flash mode.** The glint is non-emissive and moves, so it is not a flash; keep it, at 40% peak. The strip breathes at 2 Hz.
13. **Palette extremes and random palettes.** Struts are metal (ink and environment), not palette; only pods, channel, gear, lamps and tyre steps use roles. Cap the frame's mean luminance at 12% whatever the palette.
14. **Font swap.** Gear and speed sit inside rings and bosses; tabular figures keep widths fixed so the hub and sub-node never resize.
15. **Cockpit only.** No hood variant listed.
16. **Colour-only cues and colour vision.** Tyre steps also change outline weight; SPIN, LOCK, FUEL, LIM carry text.
17. **Greeble risk.** With all 48 struts lit at once the lattice competes with ranks 1 to 3; at rest only struts whose tangent faces the light reach the sheen, which by 4.3 is a minority (Our reading), and the zen tier fades all but beam and hub.

## 7. Signature moments

**Limiter.** Only the pod strip strobes (10 Hz at 50% duty; 2 Hz breath in gentle mode, tokens).
- **A (recommended): the brief's.** Pods strobe inside the 36 px strip; their node bosses hold a steady `shift` reflection on the turned boss face (a lit lens reflected in its own housing). The beam channel turns steady ink. Nothing else changes.
- **B: the channel as a lens.** Milled channel glass catches the strobing pods as a steady, smeared `shift` caustic along its length (non-flashing, averaged at 50%). Needs the flash audit.

**Gear change.**
- **A (recommended): torque reverses, the family swaps.** In a torque wheel one spiral family is in tension and the other in compression, and reversing the couple swaps them (**Our reading** from 4.1). So an upshift sends the glint outward along the r = r₀ e^(+θ) family to both mounts, and a downshift sends it inward along the r = r₀ e^(−θ) family: up and down shifts look different because the physics differs. 113 ms per pass, 60% white peak, non-emissive, arc-length parameter only (no extra pass), as the brief costs it.
- **B: node pulses.** As the glint passes each node ring (222, 329 px), the turned boss faces flick to full specular for one light-spring step; a train of three ticks per mount.
- **C: the brief as written.** One glint down the strut chains, reversed on downshift, both families at once.

## 8. What it needs from the 4K library

**Its kit** (PR #18 branch `claude/project-thread-ib67x9`, `PREBUILD.md` and `assets/clusters/bionic_spaceframe/prebuild/manifest.json`, read through the GitHub API): one Blender swatch, `brushed_titanium_strut`, 4096 × 4096 seamless 16-bit sRGB with `_normal` and `_rmh`; metal colour (0.542, 0.497, 0.449), aniso 0.85, roughness 0.3, grain 0.8, linear finish; "the struts' surface (base 12% luminance at most); the truss is the dash's Michell geometry". No runtime copy (the recipe downsizes it).

**Shared parts to reuse:** `liquid_metal_studio_env` and `liquid_metal_env_band` (KineticLiquidMetal kit) as what the titanium mirrors, turned with the G light; `brushed_titanium` (KoenigseggGyro) and `spun_titanium` (LfaV10Nurburgring) for turned boss faces; `carbon_twill_12` (KoenigseggGyro) or `carbon_twill_rim` (AmgOneF1) if the struts become carbon tubes (departure 2); `polished_steel_matcap` (PaganiHorologerie) for the socket-head bolts; `shift_led_32_off` / `_on` (SimInputTrace, SimPitWall) as stand-in pods; `antiglare_matte_grain` is not needed (no screen).

CLUSTER_PROMPT requires one bespoke ComfyUI and one bespoke Blender asset, and the kit has no ComfyUI item, so:
- LIBRARY GAP: as-printed aluminium node skin, 4096 × 4096 seamless swatch with normal and rough/metal/height, satin pale grey with faint powder-bed layer lines and bead-blast grain; Blender; the node bodies, which the photos show satin, not brushed (S7), against the brushed struts.
- LIBRARY GAP: trabecular (cancellous) bone micro-structure height map, 4096 × 4096 seamless greyscale, height only, shaded by the dash's metal; ComfyUI SDXL base plus refiner; the open lattice inside the node webs (the maker's own "bones" language), organic and so an SDXL fit.
- LIBRARY GAP: LED lens pod in a turned node boss, 30 px lens in a 48 px boss for the brief's 36 px beam strip, off and on, at the rest key and the two swing keys; Blender; the 10 pods (the family's 88 × 30 pods and the 40 px SimPitWall LEDs are other sizes).
- LIBRARY GAP: socket-head bolt and machined boss face sprite, 24 px, three light keys; Blender; the bosses the photos show at every node (optional, the family lists Allen-bolt sprites as optional).

Layout-dependent (not gaps): the seeded lattice glTF and its baked 1440 × 560 RG16F distance and tangent field (they follow the hub radius and beam height the board sets), the hub ring, the beam and the column mounts.

## 9. Departures and open questions for the board
1. **Titanium, not aluminium.** Real nodes are Divergent's aluminium alloys, satin as printed (S4, S7). Keep brushed titanium for the struts (brief and kit), and make node bodies satin as-printed metal (gap 1), so the photos still read true.
2. **Metal struts, not carbon tubes.** The node-and-tube idea (S5, S6) suggests carbon struts with spigots into titanium nodes, sealing grooves visible at each joint. Option for the board; costs the anisotropic sheen the brief wants.
3. **Lead with the NeuralNode.** Its two arms are the brief's two column mounts and its hollow air channel the brief's LED channel (1.3). Name it on the product page.
4. **Keep three 21C display cues.** The rounded-hexagon speed frame (D3, and the patent's hex node base) for the speed sub-node; the shallow lens of two arcs (D2) for the beam's curvature; amber end bars as the beam channel's two ends. The hub stays a ring for the gear (family rule) unless the board prefers a rounded hexagon.
5. **The wheel does not fit the envelope** (4.2). Exact spirals inside about r 300, straight chords to beam and mounts beyond; n = 8 gives 48 struts.
6. **Taper thick at the hub** (4.2). Width ∝ 1 ÷ √r, 9 to 5 px.
7. **Brushing direction** (4.3). Struts brushed along their length (soft sheen), bosses turned (crisp sparkle).
8. **Lamps renamed SPIN and LOCK**, MODEL.
9. **Catalog maths row wording**: "round a point load" should be "round a couple (torque) at a hub" (4.1).
10. **Distinct from siblings.** `IsochromaticLoadPath` (Psychedelic) draws stress as photoelastic fringes: this dash shows stress only as geometry, never colour by stress or fringes. `BugattiTourbillon` is a skeleton movement with bridges, jewels and gear trains: no jewels, no gears here. `KoenigseggGyro` a turning ring and pendulum, `PaganiHorologerie` two dials and guilloché, `RattrapanteSector` a split-hand fan, `T50Floodlit` one floodlit dial, `ValkyrieLmp1` a carbon yoke, `AmgOneF1` F1 shift lights; `SapphireMystery` (Liquid Glass) a floating hand in clear sapphire. BionicSpaceframe is the only dash with no dial and no panel, whose open structure is the layout.
11. **21C display in motion** (D7). Step 1 frame-steps an onboard lap for shift lights, rev bar and start-up before borrowing anything more.

## 10. Housing in the wheel delete

TJX drives in the cockpit view with the wheel deleted, and the factory dials are always covered (2026-12-16: "i dont wanna see oem but our beatiful clustersw"; "each scrim and dash fit is custom for each dash we make"). Orchestrator · Scrim & dash fit owns the housing and builds it; it accepted this one on 2026-12-22 (07:18 UTC), with the panel as Lead · Design ruled it (07:12).

**What it is.** The casting is the housing. The Spyder's NeuralNode is an exoskeleton that encases the instrument panel and reaches toward the driver on two arms (1.3), so nothing goes round our frame: no case and no bezel.

**Hardware**
- **Panel:** black glass behind the whole open frame, frameless, with a lit chamfer 1 to 2 px wide. It reaches at least 12 px past every mark the dash draws, so every reading stands on true black. The scrim's carbon is the surround outside it.
- **Joint:** the two column pads bolt to the panel at (±470, 196) with the plate's own zinc flange bolts. Nothing else touches it; the frame stands about 30 px proud, and the light between the two is what gives it depth.
- **Shadow:** the frame's contact shadow never falls on a reading (Lead · Design ruling 4 in `FIT-RECORD-SPEC.md`).

**The frame's outline** (local px; three rounded rectangles, joined). Every mark lies inside it by at least 1 px: the casting, the beam's end arcs and the MODEL labels. The panel is this outline grown by 12 px. It is measured on the plate v3 recipe's own geometry and is confirmed here once the plate has passed.

| Piece | x | y | Corner radius |
|---|---|---|---|
| The beam with its end arcs | −645 to 645 | −319 to −227 | 34 |
| The hub, both modules, the tyres, the legs and the lamps | −548 to 548 | −319 to 241 | 70 |
| The lamp bar and the column pads | −596 to 596 | 164 to 241 | 31 |

**Sources.** The exoskeleton and its two arms: the Spyder press release and Jalopnik (1.3). The black carbon behind pale nodes: photos 1 to 5 (S7). The black glass panel and the bolted pads are **our design**; no source shows how Czinger closes the space behind the NeuralNode.

**Departures.** The NeuralNode carries a screen and air vents; ours carries the readings in the frame itself. The real frame joins the car's structure; ours stands on a panel, because it has to cover a road car's dials. The real nodes stand against carbon; ours stand on black glass, and the carbon starts outside it.

**Conditions**
- The housing draws only where `housing::shown` says so. The hood view has none: there the frame floats, as on the board.
- The compact layout (1200 x 540) is laid out again for the binnacle, not shrunk.

## 11. Sources

Czinger and Divergent
- https://www.czinger.com/new-czinger-21c-spyder
- https://www.metal-am.com/articles/metal-3d-printing-in-automotive-how-the-czinger-21c-is-redefining-next-generation-car-manufacturing/
- https://www.asme.org/topics-resources/content/3d-printing-meets-high-performance-in-czinger-hypercars
- https://makezine.com/article/digital-fabrication/3d-printing-workshop/3d-printed-super-car-top-gear-crowd-love/
- https://patents.google.com/patent/US11110514
- https://en.wikipedia.org/wiki/Czinger_21C

Reviews and press
- https://www.topgear.com/car-reviews/czinger/21c/first-drive (Jethro Bovingdon, 2025)
- https://www.slashgear.com/2152451/czinger-21c-first-drive-hypercar-price-performance/ (Michael Teo Van Runkle)
- https://www.jalopnik.com/2236170/czinger-21c-spyder-more-downforce-than-any-convertible-reveal-specs/ (Daniel Golson, 2026)
- https://www.motor1.com/photos/930741/czinger-21c-spyder/ (gallery, not read)

Photos
- https://commons.wikimedia.org/wiki/File:Czinger_21C_chassis_at_Quail_2023.jpg and the Quail 2023 series (CC BY-SA 4.0)
- https://commons.wikimedia.org/wiki/File:Czinger_21C_blackbird_interior_at_Quail_2023.jpg

Structures and generative design
- https://en.wikipedia.org/wiki/Michell_structures (Michell 1904, Phil. Mag. 8(47), 589 to 597)
- https://www.research.autodesk.com/blog/new-research-brings-beam-structures-to-generative-design/

Shading
- https://pbr-book.org/4ed/Reflection_Models/Roughness_Using_Microfacet_Theory
- https://experienceleague.adobe.com/en/docs/substance-3d/general-knowledge/asm/metal-material-references
- Not read (PDF without text): Burley, Physically Based Shading at Disney, SIGGRAPH 2012 course notes, for the anisotropy mapping.

Telemetry
- https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation (via the RackFocus note, not re-read)
- Repo: `program/phases/07-cluster-factory/CATALOG.md`, `CLUSTER_PROMPT.md`, `docs/design/families/race-dash.md`, `docs/specs/optics.md`, `data/design_tokens.json`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/cluster.rs`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-clusters/src/common/bezel.rs`, sibling notes in `crates/fh6-clusters/src/clusters/`; PREBUILD.md and the kit manifest on branch `claude/project-thread-ib67x9`.

## 12. Benchmarks and reuse

Written on 2026-12-22, after the board and plate v2. `docs/DESIGN_BAR.md` section 1 and `kit-and-prebuild-reuse-gate` ask for both before Penpot, so the closing review answers those lines no. Nothing below changes the board.

### 12.1 The five golden dashes

Compared in cruise at one scale beside a CPU preview of our casting: `five_goldens.png` and `squint.png` in `D:\FH6\dashes\bionic_spaceframe\research\goldens_2026-12-22\`.

| Golden | What it teaches | Here |
|---|---|---|
| `LiquidGlass` | One large gear in its own lens, speed beside it, separate pieces on black | The same order: gear in the hub, speed in the left module, three tiles in the right |
| `PorscheAnalog` | The hardware is nearly black and shows by its edges; only ticks, numerals and needles are bright | Our casting is pale metal, as the real one is, so its brightness has to be watched (below) |
| `BoschDdu` | Lap tiles that fall back in free roam, one lamp per warning | The same fallback, and lamps that stay dark until they have a cause |
| `Gt7HoodPro` | A shift strip that is dark until it matters, then unmistakable | The ten windows are dark at idle; the shift point lights them all, and the limiter adds one strobing lens |
| `RetroCyber` | The tach is the instrument's own shape | The beam's windows are the only rev scale |

**Finding.** In the preview, 17.7 % of the envelope lies between 0.05 and 0.35 relative luminance; the five goldens have 4.3 to 5.4 %. The mean is about twice theirs. With the picture blurred the gear still reads first and the speed second, so the frame may stay pale, but it gets no brighter than this: the casting's median stays at 0.07 or below.

### 12.2 What is reused

| Need | Taken from |
|---|---|
| Gear, speed, logo zone | `common`: `HeroGear`, `TabularSpeed`, `label::logo_zone` |
| Rev states | `common::ShiftLights` (levels and thresholds only; the windows are drawn by the dash) |
| Lap fields and text, SPIN and LOCK causes, the hot-tyre edge | `common::lap`, `common::race`, `common::tyre_slip` |
| Light swing, springs, held digits | `common::VirtualLight`, the kit's `Spring` and `Hysteresis` |
| Light, metals, parts and the ComfyUI texture | `asset-forge`'s hero library (`Rig::hero`, `Mat`, `Part`, `make_texture`) |

Left out, with the reason:

- **`brushed_titanium_strut`**, the only item of the dash's pre-built kit: the photos show blasted aluminium, not brushed titanium (S7, and Lead · Design on 2026-12-22).
- **`AlarmColumn`**: it draws a column or row of its own lenses. The four lamps here are openings in the casting, so the dash lights those, by the causes in `common::race`.
- **`TyreSlipQuad`**: it draws a car from above. Here each tyre has its own turned socket.
- **`shift::draw_pod`**: a pod strip over the beam would be a second rev display (RL1).
- **The kit's tabular figures** (`Painter::number`, `TextStyle::tabular`): their cell is 0.60 em, and the widest digit of Saira Condensed Bold is 0.487 em. The figures would stand apart, and three digits would outgrow the left hexagon. The dash sets its digits in cells as wide as the face's own widest digit (`Figures` in `mod.rs`), so they still hold still as they change.
- **The label style of the tokens** (Saira 600 to 800 at 0.16 em, as `label::micro_label` sets it): at 15 px and the 0.20 cap it reads at 2.0 to 2.4:1 on a 960x540 view, where print needs 2.5:1. The print here is weight 900 at 0.06 em, which gives 2.5 to 2.7:1 in the same ink. Heavier, not brighter, as the glance rule asks.

New in the recipe: the casting itself, one height field over the struts, nodes and webs. The hero library has lathes, extrusions and bezels but no blended casting.

## Recovered category research (historical, PR #88)

Source commit: `cdf3c1f05b34add298fc798a9eaf53252674bf76`, original research blob: `8ce0f9eca6d8f65a45e39ae86c7f0206fbd101a8`. The earlier category research below contains useful photographic observations, citations, calculations and prebuild evidence missing from this rewritten page. It records the earlier design only; current TASK, AGENTS, spec and later recorded review decisions govern. Earlier action items, board choices, approvals, and statements that an older section wins are not reinstated. No visual sign-off or fresh validation is implied.

````markdown
## Step 1 completed ahead (orch-hypercar, 2026-12-01)

Done ahead of the dash thread by the Hypercar orchestrator: photos fetched and viewed, open questions settled where a photo can settle them, the maths rechecked, the 5-golden inspection and the reuse gate. No Penpot, no GPU, no cargo. The design brief for the board is `D:\FH6\dashes\bionic_spaceframe\research\DESIGN_INPUT.md`.

### Photos viewed
All in `D:\FH6\dashes\bionic_spaceframe\references\` (copied from the Drive `references` folder, plus a fourth fetch pass logged in `FETCHED.md` there). Each was opened with the image reader; the display and node details were read from 1:1 and 3x crops.
- `ref_01` bare chassis, `ref_02` front structure, `ref_03` rear structure, `ref_04` rear suspension and the show placard, `ref_05` front suspension, `ref_07` brake upright (Commons, Quail 2023, CC BY-SA 4.0).
- `ref_06` Blackbird interior with the display on (Commons, CC BY-SA 4.0). The key photo for the display.
- `ref_15` rolling chassis, `ref_16` Blackbird engine bay (Commons, CC BY-SA 4.0).
- `ref_17` V Max front: the printed dash support seen through the windscreen; `ref_18` V Max cockpit and display; `ref_19` V Max engine bay; `ref_20` rolling chassis with the cowl lattice under the display hood (Commons Flickr imports, CC BY 2.0).
- `ref_22` blue 21C (Commons, CC0).
- `ref_23` Spyder hero, `ref_24` V Max seats, `ref_25` node close-up (czinger.com press images).
- `ref_26` Spyder NeuralNode cockpit with the display lit, `ref_27` Spyder (maker's press images through Jalopnik; `ref_26` is only 780 x 438).
- Not fetched: Commons `DSCF1451` (HTTP 429), and rows 8 to 14 of Section 2 (figures inside articles, a patent and papers).

### Answers
**The structure behind the display (Section 1.3, open question 3).**
- Cited (`ref_20`, `ref_17`): the 21C coupe already holds its display this way. Under the carbon display hood sits a printed cross-member: branching members that cross in X shapes, bolted with two bolts at each end to the carbon tub sides. The brief's "cluster hung in a spaceframe from two mounts" is on the coupe, not only on the Spyder.
- Cited (`ref_26`): the Spyder's NeuralNode is a dark satin metal exoskeleton that wraps the display and sends arms toward the driver, carrying the red start button and the control pods.
- Our reading: lead the board with both. The coupe's cowl lattice gives the two end mounts; the NeuralNode gives the dark metal and the arms.

**Node material and finish (S7, departure 1).**
- Cited (`ref_02`, `ref_04`, `ref_05`, `ref_25`): show chassis nodes are matte, bead-blasted pale grey with a fine granular skin, not brushed and not shiny. Machined spot faces round the bolt holes are flat, smoother and slightly brighter. Bolts are hex flange heads with some socket heads (`ref_02` top node). Letters are raised and polished on the matte body ("CZINGER" on a bracket, the emblem inlaid, `ref_25`); part numbers are engraved; small 2 x 2 dot marks appear on many nodes.
- Cited (`ref_16`, `ref_26`): fitted to a finished car the printed parts look darker, satin silver-grey in the Blackbird engine bay and dark satin gunmetal on the Spyder NeuralNode.
- Cited (`ref_02`, `ref_04`, `ref_05`): every tube-to-node joint shows a thin orange-red bond line where the adhesive meets the spigot (the patent's bond, S6).
- Cited (`ref_04` placard): material "Patented aluminum based superalloy"; manufacturing "Additive Manufacturing"; assembly "Fixtureless robotic assembly"; chassis mass 281 lbs.
- Our reading: dark satin metal for the struts, as on the Spyder, fits the ≤12% base rule better than the pale show-chassis grey. Keep brushed titanium for the struts (brief, kit swatch), give node bodies a satin bead-blast skin, give boss spot faces a turned finish, and render the bond line as a 1 px dark groove, not orange-red (colour only by exception).

**The 21C driver display (D1 to D7, open question 4).** Read from `ref_06` (Blackbird, 3x crop), `ref_18` (V Max) and `ref_26` (Spyder).
- D1 confirmed: one landscape screen in a carbon hood with chamfered sides, on a satin-silver printed bracket (`ref_06`, `ref_20`).
- D2 corrected: the upper band of the lens is a broad gold gradient arc under the "0 RPM" readout (Our reading: the rev bar's track at 0 rpm). The end pieces are thin white arcs, not amber bars. The fuel-pump icon is at the right end, not the left; the left icon is a small amber symbol that looks like a temperature glyph (unconfirmed). Nothing reads as a battery.
- D3 corrected: the speed "0" is a wide rounded-square digit with "MPH" under it; there is no hexagon frame round the speed.
- New, Cited (`ref_26`): on the Spyder the gear is centred, "P" inside a glowing red double hexagon, under a tick-marked arc with a red zone at its right end, with amber segment arcs at both sides and rpm digits top left. The hexagon belongs to the gear, which matches the family rule (giant centred gear).
- D4 confirmed: "AUTO N GEAR" with amber words and a white gear letter, the gold "21C" script under it (`ref_06`).
- D5 confirmed: media, clock and outside temperature left; "TOUR" in a box and cabin temperature right; TRIP bottom left, ODO bottom right (`ref_06`).
- D6 settled: the accent colour follows the edition. Blackbird gold and amber (`ref_06`, sampled band about #D3AE7A in sunlight, ground about #0F121B); V Max blue (`ref_18`); Spyder red and amber (`ref_26`). Our reading: the accent is the palette's `primary`, not a fixed gold.
- Typography, Our reading: the numerals and caps are a squared, extended sans (Eurostile-like). Michroma, already shipped in `assets/fonts/michroma`, is the closest OFL face for micro labels and the engraved build plate; values stay Saira Condensed (`race`) by the family rule.
- D7 still open: no still shows shift lights or a rev bar in motion.

**Maths (Section 4).** Cited ([Wikipedia: Michell structures](https://en.wikipedia.org/wiki/Michell_structures), read 2026-12-01): the orthogonal families are "systems of intersecting logarithmic spirals" (or tangents and involutes), and discrete versions are called Prager trusses. Computed again with node: the polar torque field gives θ_p − polar angle = 45.000000° at all five test points; mount radius 469.57 px; arc 451.95 px over 65.39°; 112.99 ms at 4000 px/s; crossing rings 222.1, 329.0 and 487.2 px for n = 8. All match Section 4. The catalog wording correction ("a couple (torque) at a hub", not "a point load") stands.

**Node placement, Computed.** With n = 8 and both families starting at hub angles m·45°, ring k crossings sit at angles kπ/8 + m·π/4: ring 1 (r 222) at 22.5° + m·45°, ring 2 (r 329) at 0° + m·45°. So the hub carries 8 start bosses, the speed node fits on ring 2 at 180° (−329, 0), the lap tiles hang from ring 2 at 0° (+329, 0), and four tyre nodes fit on ring 1 below the hub at (±205, +85) and (±85, +205). Ring 2 at 90° (y −329) leaves the envelope, so the top of the net ends on the beam by chords (Section 4.2).

### Corrections to this note
- D2: fuel pump on the right; white end arcs, not amber bars; no battery icon seen.
- D3: no hexagon round the speed. The hexagon is the Spyder's gear frame (`ref_26`).
- Section 9 item 4: the "rounded-hexagon speed frame" cue moves to the gear: a 1 px rounded-hexagon window inside the hub ring.
- S7: nodes are bead-blasted matte pale grey on show chassis, darker satin on finished cars; add raised polished lettering, engraved part numbers, 2 x 2 dot marks and the bond line.
- Section 1.3: the coupe's cowl lattice (`ref_20`) is a closer match to the brief's two-mount frame than first thought.
- FETCHED.md pass 3: the files were never missing; the titles needed spaces.

### 5-golden benchmark inspection (`*_02_mid_cruise`)
- `LiquidGlass`: take the true-black field and hairline rim light on objects that float with no panel; avoid any glass drop or refraction (that is `SapphireMystery` and the Liquid Glass family).
- `PorscheAnalog`: take rendered hardware depth and metal that still reads as metal at glance size; avoid round bezels and dials, because this dash has no dial.
- `BoschDdu`: take the giant centred gear, tabular right-aligned figures and lens-cap pods; avoid the hooded housing and the boxed screen (brief: no panel, no bezel).
- `RetroCyber`: take only the rule that lit things glow and structure does not; avoid scanlines, phosphor, 7-segment digits and chamfered bezels.
- `Gt7HoodPro`: take the dark-until-alert shift strip and frameless legibility over the game scene; avoid the hood plinth and bar (this dash is cockpit only).

### Kit & Prebuild Reuse Gate (step 1, pre-Penpot)
- `KPR1`: yes. `assets/clusters/bionic_spaceframe/prebuild/manifest.json` holds one item, `brushed_titanium_strut` (4096 swatch with `_normal` and `_rmh`, no runtime copy); Drive `bionic_spaceframe/prebuild/` and `hero_prebuild_bionic_spaceframe_brushed_titanium_strut/` exist.
- `KPR2`: yes. Struts: `paint::Brushed::from_principled(0.3, 0.85, …)` (its doc already gives 0.1857 and 0.0436 for this swatch) and `brushed_dg` in `shape.wgsl`; `optics::ggx_d_aniso` and `ggx_specular_aniso` exist, so Section 4.3's "optics.md has no anisotropic form yet" is out of date. Strut fallback: `shape::Piece::capsule`; polylines `sd_polyline`. Hub hexagon window: `sd_polygon`. Mesh pass for the lattice glTF: `mesh.rs` (`Meshes`, `MeshData::from_glb`). Light swing and parallax: `anim::Spring`; LIM hysteresis: `anim::Hysteresis`; strobe: `anim::Strobe` / `StrobeClock`; bloom: `bloom.wgsl`; legibility under the gear: `pool.rs`.
- `KPR3`: yes. `common::shift` (`PodStyle`, `draw_pod`, `LimiterCue`), `common::hero_gear::HeroGear` (its `was_upshift` drives the glint direction), `common::speed::TabularSpeed`, `common::race` (`AlarmLamp`, `AlarmColumn`, `DataTile`, `TileFormat`, `draw_fixed`, `rev_condition`, `tyre_condition`), `common::label` (`micro_label`, `metric`), `common::type_sets`. `review::RACE_PAGE` and `LapTracker` are not on this checkout (grep found none): check `main` again at the build.
- `KPR4`: yes for the plan. `hero::mat::machined_alu()` already has `finish "bead"`: the node skin (gap 1) is a recolour of it, not a new material. `mat::spun` for turned boss faces, `mat::led_cap` for pods. Shared prebuilds confirmed on disk: `liquid_metal_studio_env` and `liquid_metal_env_band` (kinetic_liquid_metal), `brushed_titanium` and `carbon_twill_12` (koenigsegg_gyro), `spun_titanium` (lfa_v10_nurburgring), `polished_steel_matcap` (pagani_horologerie), `shift_led_32_off` / `_on` (sim_input_trace, sim_pit_wall). `recipes/bionic_spaceframe.rs` is still empty.
- `KPR5`: yes, two departures to justify at build. `hero::part::Shape` has `Lathe`, `Extrude` and `Mesh` but no tube sweep, so the spiral struts need a tube mesh built in the recipe (or a shared `geom::tube`, which is shared code: ask the coordinator). The 1440 x 560 distance and tangent field bake has no kit helper.
- `KPR6` to `KPR9`: NOT ASSESSED (closing and pre-cloud checks).
- LIBRARY GAP lines, checked:
  - Gap 1 (as-printed node skin): confirmed as a need, corrected as a recolour of `hero::mat::machined_alu()` (bead finish) with faint layer lines; satin pale grey on show chassis (`ref_25`), darkened for OLED.
  - Gap 2 (trabecular bone height map, ComfyUI): kept. The photos show organic webs and, in the Spyder and engine bay, Voronoi-like cell lattices (`ref_19`). The SDXL prompt must name only the raw material (KPR9).
  - Gap 3 (LED lens pod in a turned boss): kept; `shift_led_32_*` stays the stand-in.
  - Gap 4 (bolt and boss sprite): kept as optional; the photos show hex flange heads more often than socket heads, so make the sprite a hex flange bolt on a spot face.

### What the build thread can skip
- Fetching photos: 20 are on D: and viewed. Drive holds only the first three; copy the rest up with the 4K masters.
- Re-deriving the truss maths and the node rings: rechecked above.
- The display questions D1 to D6.
- The 5-golden inspection and the step-1 reuse inventory.

### What is still open
- D7: the 21C display in motion (shift lights, rev bar, start-up). Needs an onboard video frame-stepped; no still shows it.
- `ref_26` is 780 px wide: the Spyder display's tick arc and amber segments are read at low resolution.
- The left end-arc icon on the Blackbird display.
- Whether FH6 sends negative `power_watts` (Section 5 item 4) and the tyre temperature unit: check C.
- Rows 8 to 14 of Section 2 (article figures, patent drawings) and Commons `DSCF1451`.
- The hub as a round 8-boss ring with a hexagon window, or a rounded hexagon outright: a board choice.
````
