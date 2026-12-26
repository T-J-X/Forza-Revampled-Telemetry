# SolarisWarpCore: research note

Build #46, catalog row 24, category Sci-Fi, Target `concept`, family Sci-Fi (FUI / film dialect), view cockpit only, a rebuild. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 in the source linked (section 10 lists every URL). **Computed** means worked out here with `python3 -I` and numpy from cited equations; the inputs and outputs are given so step 1 can re-run them. **Our reading** is a conclusion for this dash, open to the direction check. **Unconfirmed** means it was not read in a source today and step 1 must check it.

## 1. The benchmark

A `concept` dash names one real object for the visual review. **Ours is the Gas Dynamic Trap (GDT) at the Budker Institute, Novosibirsk: a long, straight, axisymmetric magnetic mirror.** The brief's figure is two straight vertical "magnetic bottles" ringed by coil hoops, and that is a linear mirror machine, not a tokamak or stellarator. The brief's own references (JET, Wendelstein 7-X coil halls) are toroidal machines, so they stay as mood references for the coil hall and the glow, while the GDT is what the review measures the columns against.

What makes it recognisable:
- B1. **One straight cylinder of plasma, 7 m long and 28 cm across, inside a row of circular coils** (**Cited**, Wikipedia "Gas Dynamic Trap", specifications). Its aspect is 25 : 1; the brief's column is 380 × 90 px, 4.2 : 1 (**Computed**). The board keeps the brief's proportions; the long-tube read comes from the evenly spaced hoops.
- B2. **Weak field in the middle, very strong field at the two ends.** At most 0.35 T in the centre, up to 15 T at the ends (**Cited**, same page), a mirror ratio R_m = 15 ÷ 0.35 = 42.9 (**Computed**). The Ivanov and Prikhodko review (2017, Table 3 and §2.3) gives a 7 m mirror-to-mirror distance, up to 0.35 T in the centre, a mirror field adjustable up to 16 T, R_m 12.5 to 100, and a vessel about 1 m across (**Cited**, checked 2026-12-01, 11.2). The end coils are the big, heavy ones; the structure figure on the same page draws the magnets in red with the field profile under them (reference 1).
- B3. **Leaky ends.** "The machine loses material out of the ends of the mirror" and is refuelled to hold its density (**Cited**, same page). Mirrors are "inherently leaky" because particles inside a cone of angles escape (**Cited**, Wikipedia "Magnetic mirror"). The loss cone is the dash's own physics (section 4), so the column ends are where the figure shows loss.
- B4. **The first mirror was a Pyrex tube with small magnets spaced evenly along it and a pair of much larger magnets at each end** (**Cited**, Wikipedia "Magnetic mirror", Early work, describing the 1952 Livermore device). That is almost exactly the brief's column: ten hoops, with the end pair heavier. **Our reading:** draw the two end hoops of each column visibly thicker than the eight central-cell hoops.
- B5. **The colour is hydrogen's.** No visible-light photograph of GDT plasma was found (searched again 2026-12-01: Wikipedia, Commons, the Physics-Uspekhi review of 2017 and the JPP overview of 2024; none shows the plasma in visible light; 11.2). The colour reference is therefore physics plus other hydrogen and deuterium machines (section 4.4): a pink to violet glow from the Balmer lines, brightest at the cool edge, with the hottest core dark in visible light (**Cited**, EUROfusion FAQ; Zap Energy blog).

A better-known alternative, the Wisconsin HTS Axisymmetric Mirror (WHAM, first plasma 15 July 2024 (corrected 2026-12-01 from the UW-Madison release; 11.2), 17 T HTS end magnets; **Cited**, UW Physics news and the ANS headline), is compact and its public photos show the machine, not the plasma (the ANS article is behind a login). It goes in the references as a second real mirror for the coil look, not as the benchmark.

**Why not the brief's D-shaped hoops.** D-shaped coils are a tokamak's toroidal-field coils, which wrap a torus in a ring; a straight bottle is made with circular coils (**Our reading**, from B4 and Fitzpatrick's mirror figure, "two Helmholtz coils"). Circular hoops seen from slightly above read as flat ellipses. Departure 1 asks the board.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: GDT structure with the magnets in red, heating systems, and the field profile along the machine | https://upload.wikimedia.org/wikipedia/commons/9/99/The_Gas_Dynamic_Trap%2C_Structure_and_B-Fields.gif (computed from the file name; PC checks) | https://en.wikipedia.org/wiki/Gas_Dynamic_Trap |
| 2 | Benchmark: GDT seen from above, the long row of coils | https://upload.wikimedia.org/wikipedia/commons/5/52/Gas_Dynamic_Trap_Overhead.jpg (fetched 2026-12-01) | https://en.wikipedia.org/wiki/Gas_Dynamic_Trap |
| 3 | GDT diagnostic layout along the vessel | https://upload.wikimedia.org/wikipedia/commons/1/1a/Gas_Dynamic_Trap_-_Diagnostics.png (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Gas_Dynamic_Trap_-_Diagnostics.png |
| 4 | MAST plasma in visible light: the pink-violet hydrogen glow, bright edge, filaments | https://upload.wikimedia.org/wikipedia/commons/b/b2/MAST_plasma_image.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:MAST_plasma_image.jpg |
| 5 | ST25 spherical tokamak RF discharge, pink glow | https://upload.wikimedia.org/wikipedia/commons/9/91/Tokamak_ST25_rf_discharge.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Tokamak_ST25_rf_discharge.jpg |
| 6 | Hydrogen discharge tube: the colour of a cool hydrogen column | https://upload.wikimedia.org/wikipedia/commons/8/83/Hydrogen_discharge_tube.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Hydrogen_discharge_tube.jpg |
| 7 | Deuterium discharge tube, for the D-alpha fuel colour | https://upload.wikimedia.org/wikipedia/commons/e/e5/Deuterium_discharge_tube.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Deuterium_discharge_tube.jpg |
| 8 | Visible hydrogen spectrum: H-alpha red, H-beta cyan, H-gamma and H-delta violet | https://upload.wikimedia.org/wikipedia/commons/2/21/Visible_spectrum_of_hydrogen.jpg (computed; PC checks) | https://en.wikipedia.org/wiki/Balmer_series |
| 9 | Wendelstein 7-X coils with plasma (the brief's coil-hall reference) | https://upload.wikimedia.org/wikipedia/commons/b/b3/W7X-Spulen_Plasma_blau_gelb.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:W7X-Spulen_Plasma_blau_gelb.jpg |
| 10 | W7-X experimental field-line visualisation: glowing lines threading the coils | https://upload.wikimedia.org/wikipedia/commons/9/9b/Wendelstein_7-X_experimental_field_line_visualization.jpg (computed; PC checks) | https://commons.wikimedia.org/wiki/File:Wendelstein_7-X_experimental_field_line_visualization.jpg |
| 11 | Zap FuZE-Q in visible light (the saved figure shows the vessel with plasma light in two viewports; the side and end-on frames have no image URL) | https://cdn.prod.website-files.com/6500cc19ec1dfde111607ce2/67b4d1a8637f2720f73f9cad_fuzeq.jpg (fetched 2026-12-01) | https://legacy.zapenergy.com/blog/fusions-cool-glow |
| 12 | Sandia Z machine discharge, for the arc-bridge look (the arcs are flashover in the room, not the pinch: Cited, the file page, 2026-12-01; the file is non-free, so ref_17 is the public-domain alternative) | https://upload.wikimedia.org/wikipedia/en/0/0b/Z-machine480.jpg (computed, path uncertain: en or commons; PC checks) | https://en.wikipedia.org/wiki/File:Z-machine480.jpg |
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
- **Values (Computed).** R_m = 4: θ_m = 30.0000°, trapped 0.866025, lost 0.133975 (**the catalog row holds**). R_m = 2: 45.00°, 0.707107. R_m = 8: 20.70°, 0.935414. GDT, R_m = 15 ÷ 0.35 = 42.857: 8.79°, 0.98826 (corrected 2026-12-01; the earlier 8.77° and 0.988304 were off in the last digits).
- **The isotropy assumption, stated.** The formula holds at one instant for a plasma that was isotropic at the midplane when the mirror closed, with no electrostatic potential and no collisions. Three things break it in a real machine, and the dash should label the figure MODEL: (a) the loss cone empties within a bounce time, so the trapped plasma is a loss-cone distribution, not an isotropic one; (b) collisions refill the cone, a slow leak (Fitzpatrick); (c) the ambipolar potential in a real mirror changes the cone into a hyperboloid in velocity space that depends on energy (Our reading; the GDT literature measures this potential, arXiv 2111.10573, not read today). The fraction away from the midplane is √(1 − B(z) ÷ B_max), smaller toward the throats.
- **A computed field for the column (Computed).** Ten circular loops of radius 45 px (half the column width), evenly spaced over 380 px, on-axis Biot-Savart B = μ₀IR² ÷ (2(R² + z²)^(3/2)) per loop. With equal currents the ripple is only 1.0168, so it is no mirror. Giving the end pair 8.4009 × the current of the central eight makes R_m = 4.000, with B_max at 188.6 px from the centre. Local trapped fraction along the column: 0.8660 at the centre, 0.8609 at ±50 px, 0.8335 at ±100, 0.6621 at ±150, 0.4151 at ±170, 0 at the throat. This is the physical case for heavier end coils (B4) and for a column whose brightness tapers to nothing at both caps.

### 4.2 The Z-pinch: Bennett relation and the adiabatic exponent

- **Bennett relation (Cited).** Haines, "A review of the dense Z-pinch" (2011), eq. 2.7: 8πN k_B(ZT_e + T_i) = μ₀I², with N the ion line density (ions per metre, eq. 2.5). Wikipedia "Pinch (plasma physics)" gives 2Nk(Z_iT_e + T_i) = μ₀I² ÷ 4π, the same thing. **The catalog row is right for Z = 1** (hydrogen or deuterium); the row should say "N ions per unit length, Z = 1". In practical units I² = 3.2044 × 10⁻¹² × N × (T_e + T_i in eV) (**Computed**): N = 10¹⁹ m⁻¹ and I = 1 MA give T_e + T_i = 3.62 × 10⁸ K = 31.2 keV; N = 10¹⁸ and 100 kA give 3.12 keV.
- **Derivation of the radius law (Computed from the cited relations).** Hold N fixed and let the current rise slowly, so the column passes through Bennett equilibria.
  1. Bennett: T = T_e + T_i ∝ I² ÷ N, so T ∝ I².
  2. Density: n = N ÷ (πa²) ∝ a⁻².
  3. Adiabatic law p ∝ n^γ with p = nk_BT gives T ∝ n^(γ−1) ∝ a^(−2(γ−1)).
  4. Equate: I² ∝ a^(−2(γ−1)), so **a ∝ I^(−1 ÷ (γ−1))**.
- **The exponent (Computed).** γ = 5/3: a ∝ I^(−3/2). **The catalog's −3/2 is right for γ = 5/3.** It needs its assumption written down: γ = 1 + 2 ÷ f (**Cited**, Wikipedia "Heat capacity ratio"), and 5/3 means three degrees of freedom shared by collisions. A purely radial compression of a collisionless plasma heats only the two perpendicular degrees of freedom, f = 2, γ = 2, which gives **a ∝ I^(−1)**. For reference f = 1 (γ = 3) gives a ∝ I^(−1/2). Doubling I shrinks the radius to 0.35355 (γ = 5/3), 0.5 (γ = 2) or 0.70711 (γ = 3). Haines' review, read today, does not state the −3/2 law itself, so it is our derivation from his eq. 2.7; Chen and Bellan were not read. The scaling itself is now **Cited**: Khairi, Lian and Shumlak (arXiv 2510.03414, 2025) eqs. 7 to 9 give T₂/T₁ = (I₂/I₁)²(N₁/N₂) and a₂/a₁ = (I₁/I₂)^(1/(γ−1)) (N₂/N₁)^(γ/(2(γ−1))) for an adiabatically compressed sharp pinch; at fixed N this is our a ∝ I^(−1/(γ−1)) (11.2).
- **Recommended catalog wording:** "Under adiabatic compression at fixed line density (γ = 5/3, collisional) the column radius goes as I^(−3/2); a collisionless radial compression (γ = 2) gives I^(−1)." Tests could assert a(2I) ÷ a(I) = 0.35355 and T(2I) ÷ T(I) = 4.
- **The brief's pinch mapped (Computed).** The brief compresses the filament from 40 to 22 px with boost. With a ∝ I^(−3/2) that needs I ÷ I₀ = (22 ÷ 40)^(−2/3) = 1.48968, so the dash maps I ÷ I₀ = 1 + 0.48968 × boost⁺ and draws a = 40 × (I ÷ I₀)^(−3/2) px. The temperature rises by 1.48968² = 2.2191 over the same squeeze.
- **Core brightness from the same model (Computed).** Bremsstrahlung power per unit volume goes as n²√T (standard scaling, the NRL Plasma Formulary form P_br ≈ 1.69 × 10⁻³⁸ Z² n_e n_i √T_e W m⁻³ with T_e in eV; read through secondary sources 2026-12-01, 11.2). Per unit length, with N fixed, P_L ∝ n²√T × a² ∝ a^(−(γ+1)) = a^(−8/3): ×4.9245 from 40 to 22 px. Per unit drawn width (÷ 2a), surface brightness ∝ a^(−11/3): ×8.9537. The brief says boost drives "core brightness"; this is the physical curve to drive it, tone-mapped into the brief's 70% luminance cap (a log or Reinhard curve), labelled MODEL.
- **Which pinch this dash shows (Computed, 2026-12-22; the choice is Orchestrator · Sci-Fi's, `ORDER-r6.md`).** A Z-pinch needs a current along the column. This dash draws coils round its plasma and nothing that could feed a current into it, so the squeeze is the coils': all ten rise together, as in a theta pinch. From here on this law is the dash's, and the Bennett mapping above is history.
  1. The plasma keeps its flux: B × a² stays the same, so a = a₀ ÷ √(B ÷ B₀).
  2. 40 px to 22 px needs B ÷ B₀ = (40 ÷ 22)² = 3.3058. So **B ÷ B₀ = 1 + 2.3058 × boost⁺ and a = 40 ÷ √(B ÷ B₀) px**.
  3. The ions per length stay the same too, so n ∝ a⁻² ∝ B, and the adiabatic law T ∝ n^(γ−1) with γ = 5/3 gives **T ÷ T₀ = (B ÷ B₀)^(2/3)**, ×1.00 to ×2.22. The two ends are the old law's, because both compress the same plasma adiabatically (T ∝ a^(−4/3)). The way between them is not: 5 psi gives 31.9 px and ×1.35, 10 psi 27.3 px and ×1.67.
  4. The mirror ratio stays 4, because every coil's field grows by the same factor. The plasma's pressure grows as B^(5/3) and the field's as B², so β falls to 0.67 of its rest value: the field holds the plasma more firmly at full boost, never less.
- **The plasma's light on a coil (Computed, 2026-12-22).** Treat the plasma as a line of light on the axis. By the inverse-square and cosine laws a point r px off the axis gets ∫ r dz ÷ (r² + z²)^(3/2), so its share of an endless column's light is (a ÷ √(r² + a²) + c ÷ √(r² + c²)) ÷ 2, with a and c the plasma above and below its own plane (a counts below zero when the plasma ends under it). With r = 54 px: 0.50 at the coil where the plasma ends, 0.81 one coil below, 0.19 one coil above.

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

## 11. Ahead-of-build status (orch-sci-fi, 2026-12-01)

Step 1 (R&D) was finished ahead of the dash thread by the orch-sci-fi conductor's research pass. Nothing was committed by that pass; the build thread commits this file with its first commit. Small corrections were also made in place in sections 1, 2, 4.1, 4.2 and 4.4; each says "2026-12-01" or points here.

### 11.1 Done, and what the build thread can now skip

| Item | State | The build thread |
|---|---|---|
| Fact check of sections 1 and 4 against sources (11.2) | done | skips; reads 11.2 |
| Reference photos: the ten Drive files copied, nine more fetched to `D:\FH6\dashes\solaris_warp_core\references\` (19 images, `SOURCES.md` with URL, licence, content and hash) | done | skips; copies the new files (rows 02, 11, 14 to 20) to the Drive folder if wanted |
| 5-golden benchmark inspection (11.3) | done | skips |
| Kit and prebuild reuse gate, pre-Penpot lines `KPR1` to `KPR5` (11.4) | done | skips; still owes `KPR8` and `KPR9` before any SDXL plate is used |
| Unit-test values (section 4) | re-computed with node from the same equations (11.2) | writes the tests |
| Board geometry (11.5) | done | starts the Penpot board from these coordinates instead of a blank page |
| `LIBRARY GAP:` lines (section 8) | narrowed (11.4): two of the four need no asset | sends the two that remain to the pre-build thread, or makes them as its own bespoke assets |
| Penpot board, direction check, assets, code | not started | does them |

Do not use `D:\FH6\dashes\solaris_warp_core\research\RESEARCH.md`: it is a copy of 2026-11-30, older than this file.

### 11.2 Fact check (2026-12-01)

| Fact | Label | Source or working |
|---|---|---|
| GDT: plasma cylinder about 7 m long and 28 cm across; at most 0.35 T in the centre, up to 15 T at the ends; "loses material out of the ends"; beta 0.6 for 5 ms | Cited | Wikipedia "Gas Dynamic Trap", re-read |
| GDT: 7 m mirror-to-mirror; central field up to 0.35 T (0.1 to 0.35 adjustable); mirror field adjustable up to 16 T; R_m 12.5 to 100; central vacuum chamber about 1 m across; end expander tanks 2.6 m | Cited | Ivanov and Prikhodko, Phys. Usp. 60, 509 (2017), §2.3 and Table 3 (PDF text) |
| GDT plasma radius: Table 3 gives 6 to 7 cm in the central cross-section (the start-up plasma's Gaussian width is also 6 to 7 cm), against Wikipedia's 28 cm diameter | Cited, conflicting | same review, Table 3 and §3.1; the table's columns are misaligned in the PDF text, so the pairing is our reading of a 13-row table with 13 values. Either way the plasma is a thin filament in a much wider vessel (0.13 to 0.28 m in about 1 m): the brief's 40 px filament in a 90 px column is the same idea |
| GDT mirrors "are formed by external large-radius coils serially connected to the solenoid magnetic system and internal coils fed from an independent power supply" | Cited | same review, §2.3. Supports heavier end coils (B4, departure 2) |
| GDT mirror ratio 35, 7 m between mirrors | Cited (abstract only) | Bagryansky, J. Plasma Phys. 90, 905900218 (2024), through a search summary; the paper is paywalled. The machine runs at several ratios, so the board shows R_m 4, its own model value |
| GDT coil currents | Unconfirmed | not given in any source read; the dash does not need them (it uses its own 10-loop model, 4.1) |
| No visible-light photograph of GDT plasma is public in the sources searched | Our reading | searched Wikipedia, Commons, the two reviews and the JET/Zap colour pages. The colour reference stays physics plus other hydrogen machines (ref_04, 05, 18) |
| 1952 Livermore mirror: "a linear pyrex tube with magnets around the outside" in two sets, small magnets evenly spaced, "another pair of much larger magnets at either end"; mirrors "inherently leaky" | Cited | Wikipedia "Magnetic mirror", re-read |
| The same page: central rings "are not strictly needed and are absent in many mirror machines" | Cited | Wikipedia "Magnetic mirror". So the eight central hoops are a choice (a long central cell, as the GDT and Q-cumber have), not a physical need |
| Loss cone: sin²θ_m = B₀/B_m = 1/R_m; "the opening angle of the loss cone is not dependent on mass or charge"; Coulomb collisions scatter particles into the cone; the distribution becomes anisotropic as particles leave | Cited | Gallagher, TCD PY5012 Lecture 5 (after Chen), PDF text. Fitzpatrick's page could not be read (TLS certificate error); its content is the same |
| Trapped fraction √(1 − 1/R_m) for an isotropic midplane distribution | Computed | solid angle of the two cones, 1 − cos θ_m; re-run: R_m 4 gives 30.0000°, 0.866025 (the catalog row holds); R_m 2: 45°, 0.707107; R_m 8: 20.7048°, 0.935414 |
| GDT at R_m = 15/0.35 = 42.857: 8.79°, 0.98826 | Computed | corrects 8.77° and 0.988304 in 4.1. At R_m 35: 9.73°, 0.98561 |
| Ten loops of radius 45 px over 380 px: equal currents give a ripple of 1.0168 (no mirror); the end pair at 8.4009 × the central current gives R_m 4.0000 with B_max at 188.55 px | Computed | on-axis Biot-Savart, node, 0.01 px steps. Local trapped fraction 0.8660 (centre), 0.8609 (50), 0.8335 (100), 0.6621 (150), 0.4151 (170), 0.2105 (180), 0 at the throat: 4.1 holds |
| Denser ends instead: coils at ±190, ±170 and six at ±25.2, ±75.6, ±126 with equal currents give only R_m 1.31; R_m 4 then needs the four end coils at 3.8695 × the central current | Computed | node. So "denser" alone does not make a mirror of 4 in a column this short; the end coils must also be stronger |
| Flux-tube radius along the column a(z) = a₀ √(B₀/B(z)) (flux B πa² conserved): 40 px at the centre, 36.2 at ±100, 26.7 at ±150, 22.0 at ±170, 20.0 at the throat | Computed | ∇·B = 0 on the 8.4009 profile. New: the filament necks to half its width at both caps, the shape of ref_14's converging field lines |
| End-coil size for the same current density: cross-section ∝ ampere-turns, so a square section grows by √8.4009 = 2.898; a 6 px central band gives a 17.4 px end band | Computed / Our reading | the physical case for drawing the end pair heavier |
| Bennett relation 2Nk(Z_iT_e + T_i) = μ₀I²/4π, N ions per unit length | Cited | Wikipedia "Pinch (plasma physics)", re-read. Also (1 + Z)N_i k_B T = μ₀I²/8π for T_e = T_i: Khairi, Lian and Shumlak, arXiv 2510.03414 (2025), eq. 6. The catalog form holds for Z = 1 |
| I² = 3.2044 × 10⁻¹² N (T_e + T_i in eV); N = 10¹⁹ m⁻¹ at 1 MA gives 31.2 keV (3.62 × 10⁸ K); N = 10¹⁸ at 100 kA gives 3.12 keV | Computed | node, CODATA e and μ₀: 4.2 holds |
| Adiabatic sharp-pinch scaling: T₂/T₁ = (I₂/I₁)²(N₁/N₂) (eq. 7); a₂/a₁ = (I₁/I₂)^(1/(γ−1)) (N₂/N₁)^(γ/(2(γ−1))) (eq. 9) | Cited | Khairi, Lian and Shumlak 2025, eqs. 7 to 9 (the exponents' γ glyphs are lost in the PDF text; the form agrees with the search summary and with our derivation) |
| At fixed N: a ∝ I^(−3/2) for γ = 5/3, I^(−1) for γ = 2, I^(−1/2) for γ = 3; a(2I)/a(I) = 0.35355, 0.5, 0.70711 | Computed | from eq. 9; 4.2 holds. The catalog row's wording fix (state γ = 5/3, Z = 1) stands |
| γ = 5/3 for monatomic ions; the Kadomtsev-pinch paper works both γ = 2 and γ = 5/3 | Cited | Crews, Datta, Meier and Shumlak, arXiv 2404.06636 (2024), §III and Fig. 7 (no radius-current law stated there) |
| Pinch map 40 → 22 px: I/I₀ = 1.48968, T ratio 2.2191; P_L ×4.9245, surface brightness ×8.9537 | Computed | node; 4.2 holds |
| Bremsstrahlung P ∝ Z² n_e n_i √T_e (NRL form 1.69 × 10⁻³⁸ W m⁻³ with T_e in eV) | Cited (secondary) | arXiv 2506.06177 says its Gaunt-factor result is the one in the NRL Plasma Formulary; the formulary itself was not opened |
| m = 0 "sausage" and m = 1 "kink" instabilities of the Z-pinch | Cited | Wikipedia "Pinch (plasma physics)" |
| Hydrogen glow is pink from red and aqua-blue lines; the hot centre emits less light; impurities tint it (beryllium blue-green) | Cited | EUROfusion FAQ through a search summary (the page itself failed a TLS check today); ITER "Colour me a plasma" calls the core transparent |
| Hydrogen plasma "can radiate light that looks anywhere from pink to purple to blue. Or it may not emit visible light at all"; fusion happens in the "hot, dense middle ... invisible to our eyes and the cameras" | Cited | Zap Energy blog, now at legacy.zapenergy.com |
| Hydrogen emits "primarily" at 486 and 656 nm; the glow "generally happens at the edges"; "in the center of the plasma, the atoms are fully ionized, and the plasma is invisible" | Cited | Helion, "Why is fusion plasma pink?" (read 2026-12-01). Confirms 4.4's hollow profile. No line intensity ratios given, so `balmer_glow_ramp` stays unsourced |
| D lines 656.100, 486.003, 433.929 nm | Computed | reduced-mass ratio, node; 4.4 holds |
| JET ICRF image: a thin vertical pink-white filament in a pink haze, H₂ with 8 to 9% D at 3.3 T | Cited | Litaudon et al., Nucl. Fusion 57, 102001 (2017), Fig. 2 (ref_18, CC BY 3.0). The best real look for the filament |
| D-shaped coils are a tokamak's toroidal-field coils (the "Princeton D", a shape in pure tension in a 1/R field); ITER has eighteen | Cited | search summary of OSTI 6703419 and ITER newsline. A straight mirror's coils are circular (ref_02, ref_14, ref_15): departure 1 holds |
| WHAM first plasma 15 July 2024, 17 T HTS mirror coils with a 55 mm bore, made by Commonwealth Fusion Systems | Cited | UW-Madison release; APS DPP 2024 abstract (through a search summary). Corrects "16 July" in section 1 |
| Sandia Z-machine photo: arcs and sparks round conductors in the room, not the pinch | Cited | en.wikipedia file page of `Z-machine480.jpg` (non-free) |

### 11.3 Five-golden inspection (`tests/golden/images/`, read 2026-12-01)

| Golden | This dash takes | This dash avoids |
|---|---|---|
| `LiquidGlass` (02, cockpit) | Detached pieces on true black; the gear centred and largest; secondary data in micro type at the sides | Glass lenses, pill capsules round speed and data, grey shift pods visible at rest, the long rod across the crown |
| `PorscheAnalog` (02) | Rendered metal depth on the few physical parts (the hoops), whose rims catch the light; gear first, speed second | Dials, ticks, numerals, bezels, needles; the five-pod row |
| `BoschDdu` (03, redline) | Shift lights as LED caps that read as objects; only the strip changes at the limiter; tracked micro labels ("POWER hp") | The housing, tile grid, section headers and blue fills |
| `Gt7HoodPro` (hood 02) | Dark-until-alert strip; nothing boxed | Its BRK and THR bars are thin outlined vertical columns: the plasma columns must not read as bar gauges, so they have no outline, only the hoops, and the fill is a soft filament, not a block. The plinth bar and the tyre-quad car icon. Hood view is out of scope (cockpit only) |
| `RetroCyber` (03, family pattern-setter) | Accent kept for the strip and the limiter only; the gear stays steady at the limiter; rank 4 unglowing; idle is still | The VFD cavity, chamfer bezel, scanlines, 7-segment and ghost-888 digits, the stepped POWER and BOOST bargraph columns (the plasma is continuous, never stepped) |

### 11.4 Kit and prebuild reuse gate (pre-Penpot)

- `KPR1`: yes. `assets/clusters/solaris_warp_core/` does not exist (no `prebuild/manifest.json`); `tools/asset-forge/src/prebuild/kits.rs` has no entry; `PREBUILD.md` line 25 says the coil hoops "are optional profile strips, and the brief's analytic bevel is the default". Drive `solaris_warp_core\` holds only `references\`. `D:\FH6\dashes\solaris_warp_core\` has empty `boards\` and `masters\`, four scaffold goldens in `renders\goldens-main\`, a stale `research\` copy, and now `references\`. `tools/asset-forge/src/recipes/solaris_warp_core.rs` is the empty stub.
- `KPR2`: yes. Hoops: the kit has no ellipse primitive, so each 1 px rim is a closed `Shape::Polyline` from a fixed point array computed at load (or the Blender sprite as `ImagePaint`). Filament: `Shape::Polygon` (the necked outline of 11.2, fixed array) filled with a horizontal `GradientKind::Linear` across the width (soft edge, edge sheath, palette core); striation dressing as `ImagePaint` whose `uv` offset advects by distance (wrap repeat), absent without assets. Arc bridge: one `Shape::Arc` (centre, radius, 6 px thickness, start, sweep); the frozen m = 1 kink, if adopted, is a `Shape::Polyline` over a fixed array. Strip: `common::ShiftLights`. Springs, hysteresis, strobe: `anim::Spring`, `Hysteresis`, `Strobe`, `StrobeClock`; kink growth from `shift::LimiterCue::held()`. Gear legibility: `pool.rs` `Pool`. Bloom on plasma, arc and gear only. Text: MTSDF Saira Condensed, Chakra Petch. Spark events: `particles::Emitter` (fixed capacity). Optical glass, fluid, mesh pass and scrim: not used.
- `KPR3`: yes. `common::HeroGear`, `common::TabularSpeed`, `common::ShiftLights` with `draw_at` and `shift::PodStyle`, `shift::LimiterCue`, `common::VirtualLight` (G light for the rims), `label::micro_label`, `label::metric` and `label::logo_zone`, `glass_plate::dimming_pad` for the gear pad, `tyre_slip::TyreStep::from_celsius` and `TyreStep::color` (the four thermal steps from the tokens), `gball::felt_force` (felt lateral G). `housing.rs`: no housing (a concept on black). `review.rs`: `ReviewState`, `STATES`, `Driver`, `sequence_frame`; `RACE_PAGE` and `LapTracker` are not on this head.
- `KPR4`: yes. No cloud job queued. The `mirror_coil_hoop` gap is covered by existing hero parts: `Part::ring` (flat annulus with rounded edges) or `Part::lathe` with a `geom::profile` case section, turned with `Part::rotated` to a 10° view from above, in `mat::brushed(metal::TITANIUM)` (`brushed_titanium` in the cookbook) or `mat::anodised`; two section sizes (6 and 17.4 px at 1:1). The striation plate goes through `hero::sdxl`. Shared swatches `spun_titanium` (LfaV10Nurburgring), `brushed_titanium` (KoenigseggGyro), `brushed_titanium_strut` (BionicSpaceframe) exist in their manifests; `shift_led_32_off`/`_on` (SimInputTrace) exist.
- `KPR5`: yes, with two departures written down. (1) `mirror_field_profile` needs no asset: it is 1024 floats from a closed-form sum over ten loops, computed once in `new()` into a fixed array, cheaper than loading a file and exact (the tests of 11.2 check it). (2) The thermal cells cannot use `TyreSlipQuad::draw` (it draws a car-shaped quad); the dash reuses `TyreStep` and does its own 150 ms crossfade with `anim::Tween`, or asks the coordinator for a `draw_at` on `TyreSlipQuad` (shared code). No new optical effect.
- `KPR6`, `KPR7`: NOT ASSESSED (closing review).
- `KPR8`, `KPR9`: NOT ASSESSED (no prebuilt or SDXL asset exists for this dash yet).
- Findings:
  - `LIBRARY GAP: mirror_coil_hoop`: no new hero part needed (`KPR4`); it remains this dash's bespoke Blender asset.
  - `LIBRARY GAP: mirror_field_profile`: drop (`KPR5`, computed at load).
  - `LIBRARY GAP: plasma_striation_luma_4096`: still open (the bespoke ComfyUI asset). Prompt only the raw look (glowing gas, long-exposure striations), never "gauge" or "dial" (`KPR9`).
  - `LIBRARY GAP: balmer_glow_ramp`: still blocked on a cited line-intensity ratio; the optional true-colour mode can wait.
  - `shift_led_32_*` is 32 px; the brief's pods are 36 px tall and 48 px wide in 11.5. Use `PodStyle` (procedural) unless the board picks the sprite at its own size.

### 11.5 Board geometry (cockpit)

Local 4K px around the anchor; up is negative y. 4K screen = (1920 + x, 1835 + y). Envelope (kit `Layout`, `data/design_tokens.json`): x −720 to 720, y −320 to 240; on screen (1200, 1515) to (2640, 2075).

**"520 px apart" (Our reading).** Read as the clear gap between the inner walls, so the column centres are at ±305. Reasons: the gear gets 520 px clear for a two-digit "10" in Saira Condensed 800 at cap 220 (about 350 px wide, an estimate from the face's proportions, not measured); the plasma's bloom stays further from the gear; and the columns sit outside ArcLadderCascade's ladder radius of 260. Reading it centre to centre moves every column x below 45 px inwards (strip ±305, pitch 50.833, pods 42; arc chord ±215, R 975.02, length 433.56). Open question 1.

**Vertical budget (Computed).** End hoops at the caps reach 18.25 px above and below the cap line (half the 19.10 px ellipse at a 10° view, plus half the 17.4 px band), so the columns sit 8 px under the strip and the cells start under the bottom hoop.

| Element | Local | 4K screen | Notes |
|---|---|---|---|
| 12-pod strip | y −318 to −282 (36 tall); x −350 to 350; 12 pods 48 × 36, pitch 58.333, centres x ±29.167, ±87.500, ±145.833, ±204.167, ±262.500, ±320.833 | y 1517 to 1553; x 1570 to 2270 | spans both column caps outer wall to outer wall; fills outside-in; dark until it fills |
| Columns (vessel, not drawn) | x −350 to −260 and 260 to 350 (90 wide), y −256 to 124 (380 tall), centres (±305, −66) | x 1570 to 1660 and 2180 to 2270; y 1579 to 1959 | space between hoops stays black; no outline (11.3, Gt7HoodPro) |
| Hoop centre lines, both columns | y −256.00, −213.78, −171.56, −129.33, −87.11, −44.89, −2.67, 39.56, 81.78, 124.00 (pitch 42.222) | y 1579.00, 1621.22, 1663.44, 1705.67, 1747.89, 1790.11, 1832.33, 1874.56, 1916.78, 1959.00 | each an ellipse 110 × 19.10 (10° view from above) on x = ±305 |
| Central eight hoops | band 6 px, 1 px titanium rim lit by the G light, face ≤ 20% luminance | | black gaps of 17.1 px between hoops |
| End pair (y −256 and 124) | band 17.4 px (6 × √8.4009, 11.2), current 8.4009 × | | heavier, as the 1952 device and ref_15; ref_14 draws them with a smaller bore instead (open question 3) |
| Plasma filament | width w = w_boost × √(B₀/B(z)): 40 → 22 px with boost at the centre, half that at the throats; height h = 380 × clamp((rpm − idle) ÷ (shift − idle)) up from y 124; lateral push ≤ 18 px (40/2 + 2 px sheath + 18 = 40 ≤ 45, stays inside the wall) | | brightness × local trapped fraction (4.1), ≤ 70% luminance |
| Arc bridge (at shift) | circle through (−260, −244), (0, −268), (260, −244): centre (0, 1152.33), R 1420.33, half-angle 10.548°, length 522.95; 6 px core | apex at (1920, 1567) | 11 px from the core's top to the strip; 78 px above the gear's cap top; one `Shape::Arc` |
| Gear | Saira Condensed 800, cap 220, centred x 0; cap top −190, baseline 30 | y 1645 to 1865 | on a dimming pad; gear centre y −80 lies 14 px above the column centre |
| Speed | Saira Condensed 700, cap 96, centred x 0; cap top 56, baseline 152; unit micro label cap 14 at y 164 to 178 | y 1891 to 1987 | under the gear, between the cells |
| Thermal cells | left base (FL, RL), right base (FR, RR): front y 148 to 164, rear y 168 to 184, each 90 × 16 under its column | y 1983 to 1999 and 2003 to 2019 | unglowing; front above rear reads as the car; a fill of one to four bars for colour vision (section 6) |
| Fuel tick | 1 px vertical tick at x = −350 + 90 × fuel, y 186 to 191 | | open question 4 |
| Torque (left), power (right) | Chakra Petch micro labels cap 16, centred x ∓305, cap top 194, baseline 210 | y 2029 to 2045 | "1000+ HP" in four digits fits 90 px only at cap 16 or with the unit under; check on the board |
| Logo zone (OSD and logo rule) | left flank, centred (−535, −66); crest ≤ 96, wordmark ≤ 220 × 44, or the custom name | (1385, 1769) | the flanks x ±350 to ±720 are otherwise black |
| MODEL readouts (vacuum or pinch "×2.22", shot clock) | right flank, centred (535, −66), micro type | (2455, 1769) | labelled MODEL (section 5, items 3, 6, 7) |

Lowest ink at y 210 plus descenders, highest at −318: inside −320 to 240.

**Sibling separation (Our reading).** At thumbnail size this dash is two straight parallel pillars ringed by horizontal hoops, an arch at shift, and the gear between: "‖ 4 ‖". `ChronoEventHorizon`: one central shadow with an 1100 × 190 inclined disk and a curved strip, no verticals. `NeuralCyberSynapse`: one soma with an upward tree to a 1300 px crown of 16 boutons, all curves. `EvaBioSync`: two honeycomb wings sweeping up from a hexagonal capsule, closed cells. `ArcLadderCascade` is closest: a 220° horseshoe of radius 260 round the gear with a straight 15-pod crown, whose sides are near-vertical at x ±260. Keep apart by: columns straight and parallel, never curved; rungs (hoops) horizontal ellipses, not radial plates; the light is a continuous filament inside the column, not stage-by-stage charges; the arc appears only at shift; centres at ±305 (outside its radius). The direction check's thumbnail sheet against all four is the test.

### 11.6 Open questions

1. "520 px apart": the gap (centres ±305, recommended) or centre to centre (±260)?
2. The column uses 700 of the envelope's 1440 px; the flanks carry only the logo and MODEL readouts. Accept, or widen the spacing?
3. End hoops heavier (same bore, 17.4 px band) or smaller-bore and dense like ref_14 and the GDT's internal mirror coils? Both are physical; the bore choice changes the silhouette at the caps.
4. Fuel: a 1 px tick moving along the left base (11.5), or a level tick on the left column's outer wall (risks reading as the tach)?
5. The flux-tube neck (11.2) halves the filament at both caps. Adopt it as the column's shape, or keep a straight filament with the brightness taper only?
6. Loss-cone jets (section 5, item 1) would leave the top caps into the strip's 8 px gap and the bottom caps into the cells. Bottom only, sideways at the caps, or drop them?
7. GDT plasma radius: 6 to 7 cm (review table, misaligned in the PDF text) against 28 cm diameter (Wikipedia). It does not change the dash; note it if the panel asks.
8. Balmer line intensity ratios for the optional true-colour mode: no source yet.

### 11.7 Sources added 2026-12-01

- Ivanov and Prikhodko, "Gas dynamic trap: experimental results and future prospects", Phys. Usp. 60, 509 (2017): https://ufn.ru/en/articles/2017/5/d/ (PDF https://ufn.ru/ufn17/ufn17_5/ufn175d.pdf)
- Bagryansky, "Progress of open systems at Budker Institute of Nuclear Physics", J. Plasma Phys. 90, 905900218 (2024), doi 10.1017/S0022377824000473
- Gallagher, TCD PY5012 Lecture 5, magnetic mirroring: https://homepages.dias.ie/gallagpt/lectures/PlasmaPhysics/Lecture5_single_particle.pdf
- Khairi, Lian and Shumlak, ZaP-HD electrode erosion, arXiv 2510.03414 (2025), eqs. 6 to 9: https://arxiv.org/pdf/2510.03414
- Bremsstrahlung, NRL formulary form, via arXiv 2506.06177: https://arxiv.org/pdf/2506.06177
- Helion, "Why is fusion plasma pink?": https://www.helionenergy.com/blog/why-is-fusion-plasma-pink
- Zap Energy blog (moved): https://legacy.zapenergy.com/blog/fusions-cool-glow
- ITER, "Colour me a plasma": https://www.iter.org/node/17141
- D-shaped toroidal-field coils: https://www.osti.gov/biblio/6703419 ; ITER TF coils: https://iter.org/node/15574
- WHAM: https://news.wisc.edu/first-plasma-marks-major-milestone-in-uw-madison-fusion-energy-research/ ; APS DPP 2024: https://meetings-archive.aps.org/dpp/2024/zi03/1/
- New reference files (Commons): `Gas_Dynamic_Trap_Overhead.jpg`, `Basic_Magnetic_Mirror.jpg`, `Q-cumber_magnetic_mirror_in_1955.jpg`, `A_picture_of_the_2XII_Magnetic_Bottle.jpg`, `The_Z_Machine_(8056998596).jpg`, `Joint_European_Torus_ICRF_discharge_and_magnetic_flux.jpg`, `A_non-planar_coil_from_the_Wendelstein_7-X_stellarator.jpg`, `Wendelstein_7-X_schematic_view_of_magnets_system.jpg`; licences and hashes in `D:\FH6\dashes\solaris_warp_core\references\SOURCES.md`

### Board round 3 (orch-reviewers' round 2 findings, 2026-12-09)
- Coils: banded titanium gradient strokes, capped below the static limit; the front halves 1.15 × wider. The real ring is still a Blender `brushed_titanium` render (build).
- NM and HP: full white, 34 px, weight 600. MPH 36 px bold and the model readout at `#7B7B7B`.
- Open: `flash` on a sequence at redline. Exports `r3_*.png`.
- Round 4 (re-check): the pinch factor is live, so its value is full white at 36 px bold, over a static `PINCH MODEL` label at `#7B7B7B` (`r4_*.png`). Open: the rings between the end caps read as drawn ellipses; they come from the Blender `brushed_titanium` ring.

### Blender coil sprites (2026-12-09, local RTX 3070 Ti)
`assets/clusters/solaris_warp_core/`: `hoop_back_0.png`, `hoop_front_0.png`, `end_winding_0.png` (recipe `solaris_warp_core`, brushed titanium; masters in `D:\FH6\dashes\solaris_warp_core\masters\`). Vetted at 1:1: they read as turned titanium bar. Their speculars are rendered at full strength, so the dash draws them dimmed until the static parts sit under the 0.20 cap; check that on the first render.
