# SolarisWarpCore: research note

Build #46, catalog row 24, category Sci-Fi, Target `concept`, family Sci-Fi (FUI / film dialect), view cockpit only, a rebuild. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 in the source linked (section 10 lists every URL). **Computed** means worked out here with `python3 -I` and numpy from cited equations; the inputs and outputs are given so step 1 can re-run them. **Our reading** is a conclusion for this dash, open to the direction check. **Unconfirmed** means it was not read in a source today and step 1 must check it.

## 1. The benchmark

A `concept` dash names one real object for the visual review. **Ours is the Gas Dynamic Trap (GDT) at the Budker Institute, Novosibirsk: a long, straight, axisymmetric magnetic mirror.** The brief's figure is two straight vertical "magnetic bottles" ringed by coil hoops, and that is a linear mirror machine, not a tokamak or stellarator. The brief's own references (JET, Wendelstein 7-X coil halls) are toroidal machines, so they stay as mood references for the coil hall and the glow, while the GDT is what the review measures the columns against.

What makes it recognisable:
- B1. **One straight cylinder of plasma, 7 m long and 28 cm across, inside a row of circular coils** (**Cited**, Wikipedia "Gas Dynamic Trap", specifications). Its aspect is 25 : 1; the brief's column is 380 × 90 px, 4.2 : 1 (**Computed**). The board keeps the brief's proportions; the long-tube read comes from the evenly spaced hoops.
- B2. **Weak field in the middle, very strong field at the two ends.** At most 0.35 T in the centre, up to 15 T at the ends (**Cited**, same page), a mirror ratio R_m = 15 ÷ 0.35 = 42.9 (**Computed**). The end coils are the big, heavy ones; the structure figure on the same page draws the magnets in red with the field profile under them (reference 1).
- B3. **Leaky ends.** "The machine loses material out of the ends of the mirror" and is refuelled to hold its density (**Cited**, same page). Mirrors are "inherently leaky" because particles inside a cone of angles escape (**Cited**, Wikipedia "Magnetic mirror"). The loss cone is the dash's own physics (section 4), so the column ends are where the figure shows loss.
- B4. **The first mirror was a Pyrex tube with small magnets spaced evenly along it and a pair of much larger magnets at each end** (**Cited**, Wikipedia "Magnetic mirror", Early work, describing the 1952 Livermore device). That is almost exactly the brief's column: ten hoops, with the end pair heavier. **Our reading:** draw the two end hoops of each column visibly thicker than the eight central-cell hoops.
- B5. **The colour is hydrogen's.** No visible-light photograph of GDT plasma was found today (unconfirmed; step 1 searches the Budker Institute and the PPCF overview by Ivanov and Prikhodko 2013). The colour reference is therefore physics plus other hydrogen and deuterium machines (section 4.4): a pink to violet glow from the Balmer lines, brightest at the cool edge, with the hottest core dark in visible light (**Cited**, EUROfusion FAQ; Zap Energy blog).

A better-known alternative, the Wisconsin HTS Axisymmetric Mirror (WHAM, first plasma 16 July 2024, 17 T HTS end magnets; **Cited**, UW Physics news and the ANS headline), is compact and its public photos show the machine, not the plasma (the ANS article is behind a login). It goes in the references as a second real mirror for the coil look, not as the benchmark.

**Why not the brief's D-shaped hoops.** D-shaped coils are a tokamak's toroidal-field coils, which wrap a torus in a ring; a straight bottle is made with circular coils (**Our reading**, from B4 and Fitzpatrick's mirror figure, "two Helmholtz coils"). Circular hoops seen from slightly above read as flat ellipses. Departure 1 asks the board.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: GDT structure with the magnets in red, heating systems, and the field profile along the machine | https://upload.wikimedia.org/wikipedia/commons/9/99/The_Gas_Dynamic_Trap%2C_Structure_and_B-Fields.gif (computed from the file name; PC checks) | https://en.wikipedia.org/wiki/Gas_Dynamic_Trap |
| 2 | Benchmark: GDT seen from above, the long row of coils | not known (second figure on the page) | https://en.wikipedia.org/wiki/Gas_Dynamic_Trap |
| 3 | GDT diagnostic layout along the vessel | https://upload.wikimedia.org/wikipedia/commons/1/1a/Gas_Dynamic_Trap_-_Diagnostics.png (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Gas_Dynamic_Trap_-_Diagnostics.png |
| 4 | MAST plasma in visible light: the pink-violet hydrogen glow, bright edge, filaments | https://upload.wikimedia.org/wikipedia/commons/b/b2/MAST_plasma_image.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:MAST_plasma_image.jpg |
| 5 | ST25 spherical tokamak RF discharge, pink glow | https://upload.wikimedia.org/wikipedia/commons/9/91/Tokamak_ST25_rf_discharge.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Tokamak_ST25_rf_discharge.jpg |
| 6 | Hydrogen discharge tube: the colour of a cool hydrogen column | https://upload.wikimedia.org/wikipedia/commons/8/83/Hydrogen_discharge_tube.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Hydrogen_discharge_tube.jpg |
| 7 | Deuterium discharge tube, for the D-alpha fuel colour | https://upload.wikimedia.org/wikipedia/commons/e/e5/Deuterium_discharge_tube.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Deuterium_discharge_tube.jpg |
| 8 | Visible hydrogen spectrum: H-alpha red, H-beta cyan, H-gamma and H-delta violet | https://upload.wikimedia.org/wikipedia/commons/2/21/Visible_spectrum_of_hydrogen.jpg (computed; PC checks) | https://en.wikipedia.org/wiki/Balmer_series |
| 9 | Wendelstein 7-X coils with plasma (the brief's coil-hall reference) | https://upload.wikimedia.org/wikipedia/commons/b/b3/W7X-Spulen_Plasma_blau_gelb.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:W7X-Spulen_Plasma_blau_gelb.jpg |
| 10 | W7-X experimental field-line visualisation: glowing lines threading the coils | https://upload.wikimedia.org/wikipedia/commons/9/9b/Wendelstein_7-X_experimental_field_line_visualization.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Wendelstein_7-X_experimental_field_line_visualization.jpg |
| 11 | Zap FuZE-Q Z-pinch in visible light (pink, purple or blue) and the side and end-on high-speed frames | not known (blog figures 1 and 2) | https://www.zapenergy.com/blog/fusions-cool-glow |
| 12 | Sandia Z machine discharge, for the arc-bridge look (the arcs are not the pinch; unconfirmed caption) | https://upload.wikimedia.org/wikipedia/en/0/0b/Z-machine480.jpg (computed, path uncertain: en or commons; PC checks) | https://en.wikipedia.org/wiki/File:Z-machine480.jpg |
| 13 | WHAM on the lab floor, the second real mirror machine | not known | https://www.physics.wisc.edu/2024/07/18/first-plasma-marks-major-milestone-in-uw-madison-fusion-energy-research |

Drive `references` folder: https://drive.google.com/drive/folders/1sGShEu7ppHA5EhOiuFEJXRo7aFvwn52R (holds `SOURCES.md`; no image bytes saved here, the PC fetches each URL listed).

## 3. How the real thing behaves, with motion notes

A mirror machine runs in shots: gas puff, breakdown, heating, a few milliseconds of confined plasma, decay (**Cited**: GDT holds beta 0.6 for 5 ms; Zap's plasmas last under a hundred microseconds). Nothing in a real shot is slow enough to copy as timing, so every timing below is the house's (TOKENS motion) and the real machine gives only the order of events and what glows.

| State | Real machine | The dash (Our reading unless marked) |
|---|---|---|
| Start-up | Coils energise before the gas puff; then breakdown lights the column | **Boot:** the coils energise in pairs from the base in 5 steps (brief), then the column lights at its idle height. ≤ 1 s, skippable; gear and speed live from frame 1 (family). |
| Idle | A confined plasma sits steady in the field | Plasma at its idle height, filament 40 px, **perfectly still**: no shimmer, no breathing, no clock-driven noise (motion rule below). |
| Cruise | n/a | Height follows rpm on the `ribbon` spring; noise advects only with distance travelled, so the plasma flows at a rate tied to road speed. |
| Pull to the limiter | Heating raises pressure | Columns rise in step; boost pinches the waist (section 4.2); the strip fills outside-in from its per-car thresholds. |
| Limiter / shift | n/a | Columns at their caps; the steady arc bridges over the gear; only the strip strobes (section 7). |
| Gear change | n/a | Plasma drops to the new rpm height; each coil it passes takes a 1-frame 60% rim flash, top to bottom, within 50 ms (brief). |
| Braking | n/a | Height falls with rpm; nothing extra flashes. Brake may set the loss-cone jets dimmer (section 5). |
| Drift / lateral G | Plasma shifts in the vessel under a sideways force (Our reading) | Felt lateral G pushes the filament toward one wall by up to 18 px (brief), sprung; the G light azimuth moves the 1 px rim highlights. |
| Reverse / neutral | n/a | Glyph R or N; plasma follows rpm as normal. Reverse adds nothing that flashes. |
| Shut-down / stale stream | Plasma decays in milliseconds, coils ramp down | The host hides the dash on a stale stream (AGENTS directive 9); no shut-down animation is needed. |

**Motion rule (binding, from the brief's Risk line): idle is still.** The plasma's noise phase advances only by distance and boost, never by the clock. Per frame: Δφ = (Δd ÷ λ) × (1 + k_b × boost⁺), where Δd is this frame's distance increment, λ a texture wavelength in metres (proposal 4 m), boost⁺ = max(boost_psi, 0) ÷ 20 clamped to [0, 1], k_b = 1.5 (proposal). Boost scales the advection per metre and never adds motion on its own, so a parked car revving in neutral stays still. Δd comes from `distance_traveled` (decoded, offset confirmed at check C), clamped to [0, 1.5 × speed_ms × dt] to reject jumps and resets; fallback Δd = speed_ms × dt from the verified speed. The gate `dash_gates.rs` checks two fresh builds fed the same packets draw the same frames, and this rule passes it by construction.

## 4. The maths and physics

Catalog row: "Trapped fraction √(1 − 1 ÷ R_m). Bennett relation μ₀I² = 8πN k_B(T_e + T_i). Under adiabatic compression the column radius goes as I^(−3/2)." Tests: "Mirror ratio 4: loss-cone half-angle 30.00°, trapped fraction 0.8660."

### 4.1 The magnetic mirror: loss cone and trapped fraction

- **Model (Cited, Fitzpatrick, "Magnetic Mirrors", eqs. 2.87 to 2.90).** The magnetic moment is conserved, so a particle at the midplane is trapped when its pitch angle θ satisfies sin²θ > B_min ÷ B_max = 1 ÷ R_m. The rest lie in a loss cone of half-angle θ_m, sin²θ_m = 1 ÷ R_m, and escape along the field. The same page says collisions keep scattering trapped particles into the cone and that loss-cone distributions drive velocity-space instabilities.
- **Trapped fraction (Computed).** For an **isotropic** midplane distribution the escaping fraction is the solid angle of the two cones over 4π, 2 × 2π(1 − cos θ_m) ÷ 4π = 1 − cos θ_m, so trapped = cos θ_m = √(1 − 1 ÷ R_m). It does not depend on the speed distribution, only on its isotropy. A Monte Carlo of 2,000,000 isotropic Gaussian velocities at R_m = 4 gives 0.86607, against 0.866025 exact.
- **Values (Computed).** R_m = 4: θ_m = 30.0000°, trapped 0.866025, lost 0.133975 (**the catalog row holds**). R_m = 2: 45.00°, 0.707107. R_m = 8: 20.70°, 0.935414. GDT, R_m = 42.9: 8.77°, 0.988304.
- **The isotropy assumption, stated.** The formula holds at one instant for a plasma that was isotropic at the midplane when the mirror closed, with no electrostatic potential and no collisions. Three things break it in a real machine, and the dash should label the figure MODEL: (a) the loss cone empties within a bounce time, so the trapped plasma is a loss-cone distribution, not an isotropic one; (b) collisions refill the cone, a slow leak (Fitzpatrick); (c) the ambipolar potential in a real mirror changes the cone into a hyperboloid in velocity space that depends on energy (Our reading; the GDT literature measures this potential, arXiv 2111.10573, not read today). The fraction away from the midplane is √(1 − B(z) ÷ B_max), smaller toward the throats.
- **A computed field for the column (Computed).** Ten circular loops of radius 45 px (half the column width), evenly spaced over 380 px, on-axis Biot-Savart B = μ₀IR² ÷ (2(R² + z²)^(3/2)) per loop. With equal currents the ripple is only 1.0168, so it is no mirror. Giving the end pair 8.4009 × the current of the central eight makes R_m = 4.000, with B_max at 188.6 px from the centre. Local trapped fraction along the column: 0.8660 at the centre, 0.8609 at ±50 px, 0.8335 at ±100, 0.6621 at ±150, 0.4151 at ±170, 0 at the throat. This is the physical case for heavier end coils (B4) and for a column whose brightness tapers to nothing at both caps.

### 4.2 The Z-pinch: Bennett relation and the adiabatic exponent

- **Bennett relation (Cited).** Haines, "A review of the dense Z-pinch" (2011), eq. 2.7: 8πN k_B(ZT_e + T_i) = μ₀I², with N the ion line density (ions per metre, eq. 2.5). Wikipedia "Pinch (plasma physics)" gives 2Nk(Z_iT_e + T_i) = μ₀I² ÷ 4π, the same thing. **The catalog row is right for Z = 1** (hydrogen or deuterium); the row should say "N ions per unit length, Z = 1". In practical units I² = 3.2044 × 10⁻¹² × N × (T_e + T_i in eV) (**Computed**): N = 10¹⁹ m⁻¹ and I = 1 MA give T_e + T_i = 3.62 × 10⁸ K = 31.2 keV; N = 10¹⁸ and 100 kA give 3.12 keV.
- **Derivation of the radius law (Computed from the cited relations).** Hold N fixed and let the current rise slowly, so the column passes through Bennett equilibria.
  1. Bennett: T = T_e + T_i ∝ I² ÷ N, so T ∝ I².
  2. Density: n = N ÷ (πa²) ∝ a⁻².
  3. Adiabatic law p ∝ n^γ with p = nk_BT gives T ∝ n^(γ−1) ∝ a^(−2(γ−1)).
  4. Equate: I² ∝ a^(−2(γ−1)), so **a ∝ I^(−1 ÷ (γ−1))**.
- **The exponent (Computed).** γ = 5/3: a ∝ I^(−3/2). **The catalog's −3/2 is right for γ = 5/3.** It needs its assumption written down: γ = 1 + 2 ÷ f (**Cited**, Wikipedia "Heat capacity ratio"), and 5/3 means three degrees of freedom shared by collisions. A purely radial compression of a collisionless plasma heats only the two perpendicular degrees of freedom, f = 2, γ = 2, which gives **a ∝ I^(−1)**. For reference f = 1 (γ = 3) gives a ∝ I^(−1/2). Doubling I shrinks the radius to 0.35355 (γ = 5/3), 0.5 (γ = 2) or 0.70711 (γ = 3). Haines' review, read today, does not state the −3/2 law itself, so it is our derivation from his eq. 2.7; Chen and Bellan were not read today (unconfirmed; step 1 checks Chen's section on the adiabatic equation of state, where γ = (2 + N) ÷ N appears in our memory, which is not a source).
- **Recommended catalog wording:** "Under adiabatic compression at fixed line density (γ = 5/3, collisional) the column radius goes as I^(−3/2); a collisionless radial compression (γ = 2) gives I^(−1)." Tests could assert a(2I) ÷ a(I) = 0.35355 and T(2I) ÷ T(I) = 4.
- **The brief's pinch mapped (Computed).** The brief compresses the filament from 40 to 22 px with boost. With a ∝ I^(−3/2) that needs I ÷ I₀ = (22 ÷ 40)^(−2/3) = 1.48968, so the dash maps I ÷ I₀ = 1 + 0.48968 × boost⁺ and draws a = 40 × (I ÷ I₀)^(−3/2) px. The temperature rises by 1.48968² = 2.2191 over the same squeeze.
- **Core brightness from the same model (Computed).** Bremsstrahlung power per unit volume goes as n²√T (standard scaling; unconfirmed source, step 1 cites a text). Per unit length, with N fixed, P_L ∝ n²√T × a² ∝ a^(−(γ+1)) = a^(−8/3): ×4.9245 from 40 to 22 px. Per unit drawn width (÷ 2a), surface brightness ∝ a^(−11/3): ×8.9537. The brief says boost drives "core brightness"; this is the physical curve to drive it, tone-mapped into the brief's 70% luminance cap (a log or Reinhard curve), labelled MODEL.

### 4.3 What the fallback must be

The catalog maths row says "the fallback is this model at a lower resolution, not curl noise", and the brief's Phase 6 line says "procedural curl-noise fallback". **Our reading:** the maths row wins. The figure is the mirror profile (4.1) times a radial filament profile of radius a (4.2); noise or a flipbook only dresses it as fine striations inside that envelope, advected by the motion rule. Departure 4.

### 4.4 Plasma colour: what is physics and what is palette

- **Lines (Cited, Wikipedia "Balmer series", NIST wavelengths in air).** H-alpha 656.279 nm (red), H-beta 486.135 nm (cyan), H-gamma 434.0472 nm (blue), H-delta 410.1734 nm (violet). Deuterium's lines shift by the reduced-mass ratio (**Computed** with m_e, m_p, m_d): D-alpha 656.100 nm, D-beta 486.003 nm, D-gamma 433.929 nm. A camera cannot tell H from D by eye.
- **The mixture looks pink.** "A strong red and aqua-blue, which combine to give the pink colour" (**Cited**, EUROfusion FAQ). Hydrogen plasma "can radiate light that looks anywhere from pink to purple to blue. Or it may not emit visible light at all" (**Cited**, Zap Energy blog). Impurities tint it: beryllium blue-green, oxygen blue (EUROfusion).
- **The hot core is dark, the edge glows.** In the centre "it is so hot that the electrons are able to escape from their atoms, and so there is less light emitted"; light comes from the cooler edges (**Cited**, EUROfusion FAQ). Zap: fusion happens "in the hot, dense middle of that moving stream, invisible to our eyes and the cameras" (**Cited**).
- **So the brief's "primary-to-white core" is palette, not physics.** Physics says a hollow glow: brightest in a sheath at the edge, a dim core, pink. The palette says a primary filament lifting to white at its centre, which reads as "hot" to a driver and keeps colour on palette roles (house rule: all colour from palette roles). **Recommended:** keep the palette core as the default; add the physical touch in shape, not colour: a faint edge sheath at the filament's rim (1 to 2 px brighter shoulder) so it reads as plasma rather than a light sabre. Offer an optional `config.extra` setting "true hydrogen colour" that swaps the ramp to a Balmer pink with a hollow profile, off by default (departure 3). Bremsstrahlung brightening on compression (4.2) is real physics of the hot core, but in X-rays, not visible light; the dash uses it as the core brightness law and labels it MODEL.

## 5. Telemetry mapping

| Visual part | Input (`Signals` / packet) | Status | Transform |
|---|---|---|---|
| Plasma height, both columns in step | `rpm`, `idle_rpm`, `shift_rpm` | verified | h = H × clamp((rpm − idle) ÷ (shift − idle)), `ribbon` spring; linear, so the tach reads true |
| Axial brightness taper | fixed mirror R_m = 4 (4.1) | model | local trapped fraction √(1 − B(z) ÷ B_max) from a 1024-entry table, MODEL |
| 12-pod strip over the caps | `rpm`, per-car, per-gear thresholds | verified | outside-in, 0 ms attack, ≤ 50 ms release, 100 rpm hysteresis |
| Limiter strobe | `rpm` at the limiter | verified | 10 Hz, 50% duty, strip only; reduced flash: 2 Hz breath |
| Arc bridge | `rpm` ≥ shift rpm | verified | steady SDF capsule, 6 px core, shift role; never flickers |
| Filament radius (pinch) | `boost` | verified | a = 40 × (1 + 0.48968 boost⁺)^(−3/2) px, sprung |
| Core brightness | `boost` via a | verified (model) | ∝ (40 ÷ a)^(8/3), tone-mapped to ≤ 70% luminance, MODEL |
| Sideways push, light azimuth | `g_lat` (felt, the sign flipped from `acceleration_x`) | verified | ≤ 18 px, `light` spring |
| Noise advection | `distance_traveled`; `boost` | decoded, offset confirmed at check C; boost verified | motion rule (section 3); fallback Δd = speed_ms × dt |
| Gear glyph | `gear` | verified | R, N, 1 to 10+; TOKENS gear change |
| Speed | `speed`, `unit` | verified | Saira Condensed 700, cap 96 |
| Power micro-label | `power` (power_watts), `power_unit` | verified | hp or kW per `power_unit` |
| Torque micro-label | `torque` | decoded, offset confirmed at check C | unit unstated on the FH6 page (Motorsport sends N·m); fallback τ = P × 60 ÷ (2π rpm), hidden below 300 rpm |
| Four thermal cells | `tyre_temp` FL, FR, RL, RR | decoded, offset confirmed at check C | 4-step TOKENS thermal (below 70 / 100 / 112, then overheated), 150 ms crossfade; unit unconfirmed (Forza has sent °F; the token steps read as °C), convert before stepping |
| 1 px fuel tick, left base | `fuel` | decoded, offset confirmed at check C | 0 to 1 assumed; hidden if constant 0 or 1 for a whole session |
| Coil rim flash cascade | `gear` rising edge, `rpm` | verified | 1 frame 60% per coil passed, top to bottom, ≤ 50 ms |

The `SolarisWarpCore` row in `docs/TELEMETRY_USAGE_MATRIX.md` today lists only `rpm`, `max_rpm`, `gear`, `speed` (the scaffold). The dash thread adds `boost`, `g_lat`, `power`, `torque`, `tyre_temp`, `fuel`, `race_progress` and any of the replacements it adopts.

### What the game cannot send

The benchmark is a lab machine, so the parts to replace are its instruments and signals. Each gets a replacement the telemetry drives; one per part is **recommended**. Nothing is faked: a modelled value says MODEL.

1. **Plasma loss out of the ends (end-loss analyser).** **Recommended: lost grip is lost plasma.** Faint jets leave both caps of each column in the loss-cone shape (half-angle 30° at R_m = 4), their brightness set by `tyre_combined_slip` (decoded, offset confirmed at check C), the left column by the left wheels and the right by the right; fallback the verified body slip β = atan2(v_x, v_z). Steady at zero slip, so idle is still. Second: the jets scale with brake (verified), the plasma "dumped" under braking.
2. **Heating power (neutral beams, ECRH).** **Recommended: engine power as the heating beam.** A hairline beam enters each column base at an angle, its length ∝ power_watts ÷ peak power seen (verified). Second: throttle (verified) as beam-on duty, a steady bar not a flicker.
3. **Vacuum gauge.** **Recommended: manifold vacuum is a real vacuum.** When boost < 0, a Chakra Petch micro-label shows it in inHg or kPa (boost verified, sign as sent); at boost > 0 it changes to the pinch readout. Second: none needed.
4. **Coil current and field readout.** **Recommended: throttle drives the coils.** Hoop rims lift from 20% to 35% luminance with throttle, the end pair first (verified). Second: `g_long` (verified) brightens the upper or lower hoops under acceleration or braking.
5. **Neutron or fusion yield counter.** **Recommended: smashables as "neutron bursts".** A smashable hit (`smashable` fields, decoded, meaning unverified) sets one 150 ms spark at the column bases, event only, with a 250 ms lockout. Second: `rumble_strip` per wheel (decoded, check C) as a short tick in that wheel's thermal cell.
6. **Shot clock and shot number.** **Recommended: `current_lap` as the shot clock** in micro type (decoded, check C; fallback a session timer from the verified timestamp, which is not motion so the idle rule holds). Second: `lap_number` as the shot number.
7. **Plasma temperature (Thomson scattering).** **Recommended: the Bennett temperature ratio T ÷ T₀ = (I ÷ I₀)², shown as a small "×2.22" style figure at full boost, labelled MODEL.** Second: keep the tyre thermal cells as the only temperatures on the dash (they are real).
8. **Field-line pictures (W7-X electron-beam traces, reference 10).** **Recommended: steer twists faint field lines** round the column, a helix whose pitch tightens with |steer| (verified), drawn at alpha ≤ 20. Second: yaw rate (decoded, check C) for the twist.

## 6. Edge cases

- **Max rpm 0 or tiny:** hold the last good scale; columns at idle height, strip dark; never divide by zero (shift − idle ≥ 100 rpm guard).
- **Idle near max:** the height range shrinks; clamp so idle sits at no more than 30% height.
- **12,000+ rpm and 4,500 rpm diesels:** the scale is the car's own; strip thresholds per car. Diesels with high boost pinch hard: the pinch clamps at 22 px.
- **EVs:** one gear, no idle, boost 0, so the filament stays at 40 px and the core at its rest brightness; height uses rpm ÷ max. Torque fallback is fine; at 0 rpm hide torque.
- **Naturally aspirated cars:** boost is 0 or negative, so no pinch ever. Open question 6 asks whether torque should drive the "current" instead.
- **Reverse and neutral:** glyph R or N; plasma follows rpm. No extra event.
- **Gear above 10:** two-digit glyph fits the gear cap.
- **mph and km/h, hp and kW:** from `unit` and `power_unit`.
- **Limiter bounce (about 50 rpm a frame):** 100 rpm hysteresis on the arc and the strip; the arc never flickers; the height spring hides the bounce.
- **Spikes and crashes (huge G):** clamp the push at 18 px and the light azimuth spring; no glitch on the gear (family rule). A crash may trigger the family's 80 to 120 ms glitch event elsewhere.
- **Airborne:** G near zero, push centres; nothing else changes.
- **Stale or paused stream:** the host hides the dash. Distance stops, so the plasma is still anyway.
- **`distance_traveled` jumps or resets (race start, rewind):** the per-frame clamp in section 3 drops it.
- **Tyre temps in an unknown unit or absent (all zero):** cells show an empty outline "no data" state, never a guessed colour.
- **Palette extremes and random palettes:** primary near white flattens the core lift; lift toward white in OKLCH lightness and cap at 70%. The arc uses the shift role, which the validator keeps 60° of hue from primary.
- **Font swap:** the gear and speed follow the user's font; micro-labels stay Chakra Petch.
- **Reduced-flash mode:** strip breathes at 2 Hz; the coil rim cascade drops to 30% and the spark events are off.
- **Colour-only cues and colour vision:** thermal cells add a fill level (one to four bars) as well as colour; the arc is also a shape.

## 7. Signature moments

**Limiter / shift** (only the strip strobes):
- A. The brief: both columns at their caps; a steady 6 px shift-coloured arc bridges over the gear; strip at 10 Hz.
- B. **Recommended: the arc as a bowed plasma bridge with a frozen kink.** Keep A, and give the arc a gentle upward bow (a hot arc rises) plus one static m = 1 kink, the helical mode a Z-pinch actually shows (**Cited** as an instability type, Wikipedia "Pinch"), whose amplitude grows 0 to 6 px with how long the driver holds the limiter, set once and never animated by the clock. It stays steady, so the flash rule holds.
- C. Throat closure: at the limiter the end hoops reach full rim brightness and the loss-cone jets shut off, "the bottle sealed", all steady.

**Gear change:**
- A. The brief: plasma drops through the coils; each coil passed gives a 1-frame 60% rim flash, top to bottom, within 50 ms.
- B. **Recommended: A plus a relaxing pinch.** On the rising gear edge boost falls and rpm drops, so the filament widens back along the Bennett-adiabatic law (4.2) on the `snap` spring while the cascade runs; one physical cause, two visible effects.
- C. A single m = 0 "sausage" ripple runs down each filament once over 150 ms (the other pinch instability, same source), event only, MODEL.

## 8. What it needs from the 4K library

From the pre-build (PR #18 branch, `PREBUILD.md` and `tools/asset-forge/src/prebuild/kits.rs`): **there is no `solaris_warp_core` kit** and no `assets/clusters/solaris_warp_core/prebuild/manifest.json`. PREBUILD.md says "SolarisWarpCore's coil hoops ... are optional profile strips, and the brief's analytic bevel is the default".

Shared parts it can reuse: the titanium swatches of other kits for the hoops' grain, `spun_titanium` (LfaV10Nurburgring), `brushed_titanium` (KoenigseggGyro) and `brushed_titanium_strut` (BionicSpaceframe); `shift_led_32_off` / `_on` (SimInputTrace, SimPitWall) as a stand-in for the 36 px pods if the board accepts the size; ChronoEventHorizon's `accretion_shear_filaments` (greyscale sheared smoke filaments) as a trial dressing inside the filament, never the figure; Saira Condensed and Chakra Petch in `assets/fonts/`.

The asset rules ask for at least one bespoke ComfyUI and one bespoke Blender asset, both visibly used. Still needed:

LIBRARY GAP: `mirror_coil_hoop` off and lit, Blender sprite, about 110 px wide at 1:1 (2× master), two weights (central-cell hoop and the heavier end mirror coil, section 4.1), rest plus the two G-swing keys: circular titanium coil seen from slightly above, a wound-conductor band inside a machined case, dark faces ≤ 20% luminance with a light-driven 1 px rim. Blender hero library.

LIBRARY GAP: `plasma_striation_luma_4096`, ComfyUI (SDXL base and refiner), seamless 4096² greyscale: fine filamentary striations running along one axis, like a long-exposure plasma column or a discharge tube's glow, no hard edges; tinted by the palette and advected by distance inside the model's envelope. Dressing only, never the figure.

LIBRARY GAP: `mirror_field_profile`, computed (CPU, exact), 1024 × 1, 16-bit linear: B(z) ÷ B_min and the local trapped fraction for 10 loops of radius 45 px over 380 px with the end pair at 8.4009 × current (R_m = 4.000), the column's axial taper. asset-forge `prebuild` computed map, tested against section 4.1.

LIBRARY GAP: `balmer_glow_ramp`, computed (CPU), 256 × 1: the sRGB colour of an H-alpha, H-beta, H-gamma, H-delta mixture for the optional "true hydrogen colour" mode; the line intensity ratios need a cited source first (unconfirmed). asset-forge `prebuild` computed map.

## 9. Departures and open questions for the board

1. **Circular hoops, not D-shaped.** D-shapes belong to a torus; a straight mirror uses circular coils, end pair heavier (B4, 4.1). Recommended: circular, seen as flat ellipses.
2. **Heavier end coils.** Needed physically for a mirror ratio of 4 (end current 8.4 × the centre). The brief draws all ten alike.
3. **Core colour.** The brief's white-hot core is palette; real hot plasma is dark in the core and pink at the edge (4.4). Recommended: palette core plus a faint edge sheath; optional true-colour setting.
4. **Fallback.** The brief's curl-noise fallback conflicts with the maths row; recommended: the model at low resolution, noise only as dressing.
5. **The exponent's assumption.** Keep I^(−3/2) and write γ = 5/3 into the catalog row (section 4.2); the lead reports the wording fix.
6. **NA cars never pinch.** Boost is zero or negative without a turbo. Options: accept it (honest), or drive the current from torque ÷ peak torque seen. Recommended: accept it, and show the vacuum label (section 5, item 3) so the space is used.
7. **Benchmark colour.** No GDT plasma photo found; step 1 searches for one before the direction check.
8. **Sibling distance.** NeuralCyberSynapse is one central organic tree with a climbing front; TeslaAdas is a road scene. This dash is two straight, symmetric, engineered columns with hard titanium hoops and a bridge over the gear: at thumbnail size it reads as two pillars and an arch.
9. **Glow budget.** Two columns at 70% luminance beside a 100% gear on a dimming pad (brief); the review checks the gear still leads.

## 10. Sources

Benchmark and machines:
- Gas Dynamic Trap, Wikipedia: https://en.wikipedia.org/wiki/Gas_Dynamic_Trap
- GDT diagnostics figure: https://commons.wikimedia.org/wiki/File:Gas_Dynamic_Trap_-_Diagnostics.png
- Magnetic mirror, Wikipedia: https://en.wikipedia.org/wiki/Magnetic_mirror
- WHAM first plasma, UW-Madison Physics: https://www.physics.wisc.edu/2024/07/18/first-plasma-marks-major-milestone-in-uw-madison-fusion-energy-research
- WHAM, ANS Nuclear Newswire (headline only, rest behind a login): https://www.ans.org/news/article-6242/wham-realta-gets-first-plasma-with-17-tesla-magnets-in-mirror-fusion-test/
- GDT ambipolar potential (not read; lead): https://arxiv.org/pdf/2111.10573

Physics:
- R. Fitzpatrick, Plasma Physics, "Magnetic Mirrors": https://farside.ph.utexas.edu/teaching/plasma/Plasma/node22.html
- M. G. Haines, "A review of the dense Z-pinch" (2011), PDF copy: https://jp-petit.org/science/Z-machine/HAINES_juin_2011.pdf
- Pinch (plasma physics), Wikipedia (Bennett relation): https://en.wikipedia.org/wiki/Pinch_(plasma_physics)
- Heat capacity ratio, Wikipedia (γ = 1 + 2 ÷ f): https://en.wikipedia.org/wiki/Heat_capacity_ratio
- Crews, Datta, Meier, Shumlak, "The Kadomtsev pinch revisited" (γ = 2 and 5/3 cases): https://arxiv.org/html/2404.06636v1
- Not read today, step 1 checks: F. F. Chen, Introduction to Plasma Physics and Controlled Fusion (mirror and equation of state chapters); P. M. Bellan, Fundamentals of Plasma Physics; W. H. Bennett, "Magnetically self-focussing streams", Phys. Rev. (1934), cited through the Wikipedia article.

Colour:
- EUROfusion FAQ, "Where does the plasma colour come from?": https://euro-fusion.org/faq/where-does-the-plasma-colour-come-from/
- Zap Energy, "Fusion's cool glow" (2025): https://www.zapenergy.com/blog/fusions-cool-glow
- Balmer series, Wikipedia (NIST air wavelengths): https://en.wikipedia.org/wiki/Balmer_series
- Helion, "Why is fusion plasma pink?" (not read; lead): https://www.helionenergy.com/blog/why-is-fusion-plasma-pink

Reference images (section 2): the Commons and Wikipedia file pages listed there.

Repo: `program/phases/07-cluster-factory/CATALOG.md` (brief, Sci-Fi row, maths row), `CLUSTER_PROMPT.md`, this module's `spec.md` and `README.md`, `docs/design/families/sci-fi.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, `data/design_tokens.json` (thermal steps), and on `origin/claude/project-thread-ib67x9` `PREBUILD.md` and `tools/asset-forge/src/prebuild/kits.rs`.
