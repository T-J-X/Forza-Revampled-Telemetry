# Faraday Mandala: research note

Written 2026-11-28 for build #73 (catalog row 73, Abstract, target `concept`, Fluid / Generative family, cockpit). Step 1 of `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`. Every statement marked **Cited** was read from the source named, on that date. **Computed** means the thread worked it out from cited constants (the script's numbers are given so they can be checked). **Our reading** is a conclusion drawn for this dash, open to the direction check.

This note holds facts, maths and ideas only. The layout, the hierarchy and the look are designed on the Penpot page `07 · FaradayMandala` (step 2), not here.

## 1. The benchmark

A `concept` dash names one real object for the visual review to measure against. **Ours is the laboratory Faraday-wave photograph**: a shallow dish of liquid shaken vertically, photographed from straight above under a ring of lamps, exposed over whole periods of the subharmonic response (B3), so the standing pattern appears still. The canonical examples are the plates in Edwards and Fauve (1994) and Kudrolli and Gollub (1996).

What makes those photographs recognisable (each **Cited**):

| # | Feature | Source |
|---|---|---|
| B1 | Light comes from an axisymmetric **ring of lamps** round the dish with the camera on the axis looking down; Kudrolli and Gollub used 58 lamps with the camera at the centre (from a summary of their §3, pp. 135–137, which are not among the kept pages: **not verified**), Edwards and Fauve "an axisymmetric light ring centred above the container" with "a video or film camera mounted on axis, looking down" (p. 134, verbatim). Their lamp count, ring radius and camera height (30 × 15 W, 14.5 cm, 128 to 165 cm) come only from a summary of the PDF's later pages and are **not verified**. | Edwards & Fauve, JFM 278 (1994) §3, p. 134, [ifremer.fr](https://data-ww3.ifremer.fr/BIB/Edwards_Fauve_JFM1994.pdf); Kudrolli & Gollub, Physica D 97 (1996) §3, [uvm.edu](https://pdodds.w3.uvm.edu/files/papers/others/1996/kudrolli1996b.pdf) |
| B2 | The image is **reflected light, not height**: a surface element is bright only where its slope sends a lamp's light into the camera. In Kudrolli and Gollub's rig, bright regions are where the surface slope is 4.2° (from a summary of Kudrolli & Gollub p. 139: **not verified**; the kept page `_p07.png` does not carry the 4.2°, so the earlier "verified" was wrong, closing panel v15 finding 20). Everything else is dark (the principle is Edwards and Fauve's, B1, verbatim; Kudrolli and Gollub say it too, p. 139, R2: "the finite surface slope required to reflect light into the camera causes the bright areas to move toward the nodes for small wave amplitudes"). | Kudrolli & Gollub §3 |
| B3 | Exposures **span whole response periods**, so the standing pattern reads still: Kudrolli and Gollub average their images over two wave periods (4/f₀, the Fig. 10 caption on p. 145; the "one fluid period" read earlier from a summary is not on the kept pages); Douady used bicolour stroboscopy, alternating two colours each half period, because the waves oscillate at half the excitation frequency. | Kudrolli & Gollub §3; Douady, JFM 221 (1990) §3.2 and fig. 14, [utoronto.ca](https://www.physics.utoronto.ca/~phy326/far/Douady.pdf) |
| B4 | The pattern is a **crystal of light**: squares, hexagons, stripes, superlattices and quasi-patterns of bright cells on black, with point defects and grain boundaries where the order breaks. | Kudrolli & Gollub table 1, §4.4, figs 6, 10; Edwards & Fauve abstract |

**Our reading (corrected 2026-12-09, v16d panel R1):** the benchmark's hexagon photographs (R1 Fig. 1a, R6 Fig. 10a and b) are a bright web of lit flanks round dark cells, not a near-black picture; the squares of R1 Fig. 1b come nearer to thin contours on black. The dash chooses the thin-contour regime for every pattern (departure 22, §6): a near-black picture, lit only by thin bright contours where the surface tilts toward the lamps. That suits an OLED and the family rule that lit area stays low. It also gives the dash a physical reason for its light: the ring that lights the metal is a real part of the rig, not decoration.

## 2. The physics

### 2.1 Faraday's observation and the f ÷ 2 response

| # | Fact | Source |
|---|---|---|
| F1 | Faraday read "On a peculiar class of acoustical figures; and on certain forms assumed by groups of particles upon vibrating elastic surfaces" to the Royal Society on 12 May 1831 (Phil. Trans. 121). He describes "the well-known and peculiar crispations which form on water at the centres of vibration" (para. 43) and saw them with white of egg (para. 49) but not in oil, which gathered into lenses at the edges (para. 45). | **Cited**, OCR of Phil. Trans. 121, [jimclifford.ca](https://jimclifford.ca/philosophical-transactions-ocr-1665-1869/articles/jstor-107936/) |
| F1b | **On mercury.** A plate of amalgamated tin or copper "is flooded with the fluid metal" and "the crispations are formed with great facility, and of extreme beauty"; "A film quickly covers the metal", and a layer of ink, whose acid "removed all film", or "a little very dilute acetic or nitric acid" keeps it clean (paras 77, 78). Under dilute nitric acid "the rectangular arrangement is constantly obtained", "always at angles of 45° to its edges" (para 85). | **Cited**, same OCR |
| F1c | **Squares, and the half rate.** "the heaps were equidistant, and in rows parallel or at right angles to each other" (para 81). "there were two sets regularly and alternately arranged, the one set rising as the other descended" (para 98). "Each heap ... recurs or is re-formed in two complete vibrations of the sustaining surface" (para 101). | **Cited**, same OCR |
| F2 | Faraday noticed that the waves oscillate at half the excitation frequency; Matthiessen (1868) claimed they oscillate at the excitation frequency; Rayleigh (1883) agreed with Faraday. | **Cited**, Douady 1990 §1, p. 383 |
| F3 | Benjamin and Ursell (1954) showed the linearised equations are equivalent to a system of Mathieu equations, one per surface eigenmode, each parametrically excited. | **Cited**, Kumar & Tuckerman, JFM 279 (1994) §1, [espci.fr](https://blog.espci.fr/laurette/files/2018/01/KT1994JFM279.pdf); Douady §1 |
| F4 | The tongues of harmonic and subharmonic response alternate; the lowest tongue is subharmonic, so at onset the surface answers at half the forcing frequency (for 100 Hz forcing the first three tongues answer at 50, 100 and 150 Hz). Viscosity smooths the bottom of the tongues and, because dissipation grows with k, raises the threshold for larger k. | **Cited**, Kumar & Tuckerman §5, p. 58–60, fig. 1 |
| F5 | For forcing a cos(2ωt) the critical standing waves respond with frequency ω, and ζ(t + π/ω) = −ζ(t): half a response period later the surface is the negative of itself. | **Cited**, Edwards & Fauve §2.4 |
| F6 | π-phase defects in hexagon patterns are "associated with the subharmonic nature of the waves". | **Cited**, Kudrolli & Gollub §4.4, fig. 6 |

### 2.2 Dispersion and the wavelength

| # | Fact | Source |
|---|---|---|
| D1 | ω₀² = k tanh(kh) (g + σk²/ρ) for a layer of depth h; gravity waves where gk dominates, capillary waves where (σ/ρ)k³ dominates. | **Cited**, Douady §2.1, p. 385; Edwards & Fauve eq. 2 |
| D2 | Viscous damping of a surface mode δ = 2νk². | **Cited**, Edwards & Fauve §2.1; Toronto PHY326 manual p. 4, [utoronto.ca](https://www.physics.utoronto.ca/~phy326/far/far.pdf); Chen & Viñals write γ = 2νk₀²/ω₀, [arXiv patt-sol/9702002](https://arxiv.org/pdf/patt-sol/9702002) |
| D3 | Galinstan: density 6.44 g/cm³, viscosity 2.4 mPa·s at 20 °C, surface tension 0.535–0.718 N/m ("at 20 °C, dependent on producer", Wikipedia); above 1 ppm oxygen its skin oxidises to Ga₂O₃. | **Cited** by the `KineticLiquidMetal` thread from the Geratherm data sheet §9 ([umn.edu](https://apps.mnc.umn.edu/pub/msds/galinstan_fluid.pdf)) and [Wikipedia, Galinstan](https://en.wikipedia.org/wiki/Galinstan); that dash has no `RESEARCH.md` on `main` or this branch, so the row rests on the two sources linked here |
| D3b | Galinstan's surface tension **measured**: 534.6 ± 10.7 mN/m, pendant drop, in nitrogen at 28 °C with oxygen and moisture under 0.5 ppm, so without its oxide skin. | **Cited**, Liu, Sen & Kim, J. Microelectromech. Syst. 21 (2012) 443–450, [eScholarship](https://escholarship.org/uc/item/1657f1dp); from the abstract, the full text was not opened |
| D4 | A Faraday experiment on a gallium-indium alloy (EGaIn: 6,280 kg/m³, ν 5.13 × 10⁻⁷ m²/s) covered the metal with 0.5 M NaOH "to prevent the oxidation of the liquid metal surface so that it behaves as a simple fluid"; the interfacial tension was then 0.456 N/m and the Faraday threshold γF = 0.32 g at 40 Hz (§II). **Our reading**, not confirmed by the closing panel of v15: the v3 text of 23 Aug 2021 corrects a calibration error that made every acceleration ten times too high, so earlier versions read 3.2 g (checked 2026-12-08). | **Cited**, Tang, Zhao & Liu, [arXiv 2001.04641](https://arxiv.org/pdf/2001.04641) §II |

**Computed** (g 9.80665, ρ 6,440 kg/m³, σ 0.534 N/m, h 5 mm, ν = 2.4 mPa·s ÷ ρ = 3.73 × 10⁻⁷ m²/s; four cylinders; response at f ÷ 2 with f = rpm ÷ 60 × cylinders ÷ 2; k found by bisection on D1):

| rpm | drive f | response | λ | cells across 60 mm | px per λ at Ø760 | viscous decay 1/δ | onset a_c ≈ 4δω₀ ÷ (k tanh kh) |
|---|---|---|---|---|---|---|---|
| 800 | 26.7 Hz | 13.3 Hz | 17.44 mm | 3.4 | 221 | 10.3 s | 0.010 g |
| 1,500 | 50 Hz | 25 Hz | 10.30 mm | 5.8 | 130 | 3.6 s | 0.029 g |
| 3,000 | 100 Hz | 50 Hz | 6.14 mm | 9.8 | 78 | 1.28 s | 0.098 g |
| 6,000 | 200 Hz | 100 Hz | 3.79 mm | 15.8 | 48 | 0.49 s | 0.32 g |
| 9,000 | 300 Hz | 150 Hz | 2.87 mm | 20.9 | 36 | 0.28 s | 0.63 g |

- **A correction to the catalog's maths row.** Its 800 rpm value, λ = 17.91 mm, is the deep-water value (tanh(kh) set to 1). With the brief's own 5 mm depth, kh = 1.8 there and tanh(kh) = 0.947, so λ = 17.44 mm. The 3,000 and 9,000 rpm values (6.14 and 2.87 mm) are deep enough that the depth does not matter, and they check. The capillary-gravity crossover λ = 2π √(σ ÷ ρg) = 18.27 mm checks. The unit tests will assert 17.44; the handover asks the coordinator to fix the catalog row.
- **Sensitivity to σ.** At the top of galinstan's range (0.718 N/m) the wavelengths are 18.70, 6.76 and 3.17 mm: about 10% longer. The brief's 0.534 N/m is the **measured** value of a clean, oxide-free surface (D3b), which is the state of a mirror-bright dish; the higher figures of the range belong to other producers and conditions (D3). Under an electrolyte a gallium-indium alloy goes lower still (0.456 N/m, D4).
- **The crossover sits at idle.** At 800 rpm the wave is 17.44 mm against a crossover of 18.27 mm: idle is the mixed gravity-capillary regime, and from about 1,000 rpm upward the waves are capillary. That matters for which pattern the lab would see (§2.3).
- **The onset rises with frequency.** A pure-viscous estimate gives a threshold of 0.01 g at idle and 0.63 g at 9,000 rpm (Mathieu with linear damping, p_c = 4δ/ω₀; Kumar & Tuckerman warn that this simple model underestimates the threshold at small viscosity, F4, so these are lower bounds). In a real dish, friction at the walls and bottom dominates (Douady fig. 19 caption: "dissipation principally depends on the friction at the walls, including the bottom").

### 2.3 Which pattern a real surface chooses

| # | Fact | Source |
|---|---|---|
| P1 | Single-frequency forcing, silicone oils 0.04–1.0 cm²/s, 0.3 cm deep: hexagons at all viscosities below 25 Hz drive; squares between 25 and 50 Hz for ν ≤ 0.5 cm²/s; above 50 Hz squares for ν ≤ 0.2 and stripes for ν ≥ 0.3. | **Cited**, Kudrolli & Gollub table 1, §4.1 |
| P2 | High viscosity gives stripes; low viscosity gives squares in the capillary regime (large frequencies); at lower frequencies, in the mixed gravity-capillary regime, hexagons, eight-fold and other patterns are predicted. In Binks and van de Water's experiment the square-to-hexagon change came near 35 Hz and the hexagon-to-eight-fold change near 29 Hz (predicted 35.4 and 28.7 Hz). | **Cited**, Chen & Viñals abstract, fig. 1 and text |
| P3 | Weakly damped capillary waves favour squares for damping γ < 0.2; near the crossover the full equations gave an eight-fold quasi-pattern. | **Cited**, Zhang & Viñals, [arXiv patt-sol/9603005](https://arxiv.org/pdf/patt-sol/9603005), eq. 7, figs 2, 3 |
| P4 | The twelve-fold quasi-pattern of Edwards and Fauve needs **two-frequency** forcing, f(t) = a[cos χ cos(mωt) + sin χ cos(nωt + φ)] with m, n coprime and one of them odd; the quadratic terms that bring hexagons (three waves) and the twelve-fold pattern (six waves) arise only then. Single-frequency theory gives lines, squares and 2N-fold patterns. | **Cited**, Edwards & Fauve abstract, §2.4, §2.6, eq. 13; its twelve-fold field ζ = A sin(ωt) Σ₁⁶ e^{ik_j·x} + c.c. (eq. 23, p. 146, known only from a summary; a full-text read on 28 Nov reached p. 135 and could not confirm it, so the dash relies on the plane-wave sum of §2.3, not on that equation's wording) |
| P5 | Beyond stripes, squares and hexagons, experiments have shown quasipatterns, superlattices, oscillons and double hexagons. | **Cited**, Skeldon & Rucklidge, [arXiv 1504.01553](https://arxiv.org/pdf/1504.01553) §1 |
| P6 | A pattern written as η(r) = Σ A_i cos(k_i · r + φ_i); superlattices of squares (√2 × √2) and hexagons (√3 × √3) were seen above the square onset at 9.5 Hz in a 0.7 mm silicone-oil layer. | **Cited**, Wagner, Müller & Knorr, [arXiv patt-sol/9911001](https://arxiv.org/pdf/patt-sol/9911001), eq. 1, figs 2, 4 |

**Our reading for galinstan.** Faraday's own liquid metal, mercury kept clean under dilute acid, gave squares every time (F1b, F1c). Its kinematic viscosity (0.0037 cm²/s) is ten times lower than the thinnest oil in P1, so it is the weakly damped case of P3. At idle, near the crossover, the lab would expect hexagons or an eight-fold quasi-pattern (P2, P3); through the capillary revs it would expect squares (P1, P3). A twelve-fold mandala needs a second forcing frequency (P4). So the brief's climb (squares → hexagons → twelve-fold) is the dash's own mapping, as the brief already says, and it runs in roughly the opposite order to the lab. §4 sets out the choice for the board.

### 2.4 Amplitude above onset

| # | Fact | Source |
|---|---|---|
| A1 | Reduced forcing ε = (a − a_c) ÷ a_c. With the amplitude equation τ ∂A_i/∂t = εA_i − Σ Γ(θ_ij)|A_j|² A_i, the steady amplitude grows as √ε. | **Cited**, Wernet et al., "Amplitude measurements of Faraday waves", [ar5iv nlin/0008036](https://ar5iv.labs.arxiv.org/html/nlin/0008036) §III.B.2, eq. 3 (√ε is the steady state of that equation) |
| A2 | At cubic order the bifurcation is supercritical; Zhang and Viñals find amplitudes ∝ ε^½; Wagner et al. saw "no noticeable hysteresis for the primary onset". | **Cited**, Edwards & Fauve §2.4; Zhang & Viñals after eq. 7; Wagner et al. |

### 2.5 Order breaking into chaos

| # | Fact | Source |
|---|---|---|
| C1 | Hexagons melt continuously as the forcing rises: near-perfect at ε = 0.4, disordered at 0.6, spatiotemporal chaos at 0.8 (ν 0.2 cm²/s, 22.5 Hz). | **Cited**, Kudrolli & Gollub §5.1, figs 10, 14 |
| C2 | In a small circular cell the surface takes the cell's own modes, S(r, θ, t) = Σ a_lm(t) J_l(k_lm r) cos(lθ), with J_l′(k R) = 0 at the wall; l counts the angular maxima and m the nodal circles. Ciliberto and Gollub saw at least 30 modes (l, m from 1 to 7), such as (7, 2) and (4, 3), in a 6.35 cm radius, 1 cm deep cell driven near 16 Hz; where two modes' stability curves cross, the modes compete and the surface goes chaotic with a slow oscillation over 100 times slower than the drive. | **Cited**, Ciliberto & Gollub, PRL 52, 922 (1984), eq. 1, figs 1–3, [core.ac.uk](https://core.ac.uk/download/229116239.pdf); model in Il Nuovo Cimento D 6, 309 (1985), [core.ac.uk](https://core.ac.uk/download/229115768.pdf) |
| C3 | Large aspect ratio is needed to study patterns without the side walls; moderate-viscosity patterns in large containers are not strongly bound by the walls. | **Cited**, Chen & Viñals introduction; Skeldon & Rucklidge §2 |
| C4 | At the container wall a meniscus oscillates at the driving frequency and sends out waves of its own; in the EGaIn experiment the Faraday threshold was taken as the point where the meniscus-wave pattern breaks. | **Cited**, Tang, Zhao & Liu §II, §IV.1 |

**Computed:** with a 30 mm radius, kR is 10.8 at 800 rpm (3.4 cells across) and 65.6 at 9,000 rpm. At idle the dish is a small-aspect-ratio cell where the circular modes of C2 lead, and at high revs it is a large-aspect-ratio layer where the lattice of §2.3 leads. **Computed (the dish's own modes near idle, four cylinders, R 30 mm, from J_l′(kR) = 0):** the nearest modes are (l, m) = (8, 1), (4, 2), (2, 3) at 700 rpm (kR 9.58); (9, 1), (5, 2), (3, 3) at 800 rpm (kR 10.81); (10, 1), (6, 2), (1, 4) at 900 rpm; (2, 4), (0, 4), (7, 2) at 1,000 rpm; (9, 2), (6, 3), (13, 1) at 1,200 rpm. The modes sit about 0.2–0.6 apart in kR, so as the revs rise the dish passes from one mode to the next every 50 to 100 rpm, near-degenerate pairs and all, which is where Ciliberto and Gollub saw modes compete (C2). The pinned post makes the true modes annular (J_l and Y_l terms); the plain-disc forms are a close guide away from the post. Figure: a figure made in a cloud session, now lost (see "Figures" in §1) (a maths study, not a design).

**Our reading:** a true mandala (a Bessel mode J_l(kr) cos lθ: l petals and m rings) is what the real dish would show near idle.

## 3. The maths the code will assert (no GPU)

From the catalog's "Real geometry and maths" row, checked here:
- f = rpm ÷ 60 × cylinders ÷ 2; response f ÷ 2; k from D1 with ρ 6,440, σ 0.534, h 5 mm, g 9.80665.
- λ(800 rpm) = 17.44 mm (not 17.91, §2.2), λ(3,000) = 6.14 mm, λ(9,000) = 2.87 mm; crossover 18.27 mm.
- ζ = A √ε Σ cos(k e_i · x + φ_i) with 2, 3 or 6 unit vectors spaced 90°, 120° (equivalently 60°) or 30°: **Computed** with all φ_i = 0, ζ is unchanged by a 90° turn for squares, 60° for hexagons and 30° for the twelve-fold pattern (largest error over 200 random points 2 × 10⁻¹⁴); an eight-fold option (four vectors at 45°) is unchanged by 45°.
- Hexagons with φ_i = 0 are asymmetric: ζ runs from +3 to −1.5. Half a response period later (F5) the surface is −ζ, from +1.5 to −3: the "up" hexagons become the "down" honeycomb. A strobe at the crest shows one; a strobe half a period later shows the other.
- **Unit tests planned (CPU, no GPU), with tolerances:** `wavelength_matches_dispersion` (λ at 800, 3,000 and 9,000 rpm within 0.01 mm of the values above); `forcing_frequency_per_engine_kind` (four-stroke, rotary, EV pole pairs; exact); `pattern_symmetry` (90°, 60°, 30° turns, 1e-9); `half_period_flip_is_negation` (1e-12); `slope_law_hits_catch_tilt` (99th-percentile tilt at 50% throttle within 0.2° of the ring's `facet_tilt()`, via `StandingWaves::sample`); `crossfade_g99_table` (sampled p99 within 1% of the table at every weight); `m3_zoom_cells_across` (4 ± 0.5 to 21.1 ± 0.1 cells for the seven engines of §4.1); `limiter_drift_keeps_mean_slope` (within 1%, p99 within 3%); `no_wave_finer_than_cap` (rpm above max clamps k); `flat_below_threshold` (throttle ≤ 7%, the 2% hysteresis, amplitude exactly 0); `num_cylinders_zero_uses_setting` (the fallback path the golden packets take).
- **The 36 px cap and the cylinder count.** The brief caps the pattern at 36 px per wavelength (2.874 mm at 12.67 px/mm). **Computed:** that wavelength is reached at 9,000 rpm with four cylinders, 12,000 with three, 7,200 with five, 6,000 with six, 4,500 with eight, 3,600 with ten and 3,000 with twelve. A V12 would freeze the pattern from 3,000 rpm to the limiter. §4, idea M3, gives a fix that keeps λ exact.

## 4. Choices and ideas for the Penpot board

The board picks among these; none is a layout.

**Pattern mapping (the brief marks it as the dash's own):**
- **M1, the brief's climb:** squares → hexagons → twelve-fold over the three thirds of the revs, with 300 rpm crossfades. Visually it gets busier with the revs. Departure from the lab (§2.3): the order is reversed, and the twelve-fold pattern needs two-frequency forcing.
- **M2, the lab's order:** the dish's own circular mode (a mandala of petals and rings, C2) at idle, hexagons or eight-fold near the crossover, squares through the capillary revs (P1–P3), and chaos past the limiter (C1). Honest, but the top of the revs is the plainest pattern.
- **M3, the camera zoom (applies to M1 or M2):** the field of view of the "photograph" is set once per car from `EngineMaxRpm` and the cylinder count, so the 36 px wavelength lands at the car's own max rpm. λ stays exact in millimetres; only the magnification changes, as a lab camera's would. This removes the frozen pattern above 3,000 rpm on a V12.
- **Recommended for the board:** M1 with M3 as the signature. **Not** M2's circular mode at idle: the sibling check below rules it out. Idle with the throttle shut is a still mirror, as the brief says; with throttle at low revs the lattice stands at its longest wavelength. Every departure goes in the handover.

**Sibling check (2026-11-28, CATALOG.md briefs).** `CymaticResonanceField` (build #14, Psychedelic) draws circular-plate modes J_m(k r) cos mθ with sand on the nodal lines, stepped through nine (m, n) figures with the revs. A Bessel-mode mandala at idle would make this dash read as that one, which the brief's Risk line forbids ("must not read as a plate figure"). So this dash keeps to lattices and quasi-patterns of plane waves, on a reflective metal with no nodal lines drawn. `ChronoMultiverse` (build #23) owns the ferrofluid spikes along a crown arc and specular-only black fluid; this dash's metal is a bright mirror lit by its ring, with no spikes. `KineticLiquidMetal` (build #7) owns the single oil-slick blob and its thin-film colour; this dash shows no film colour.

**Sibling check, extended (2026-12-01, direction-check panel).** The other Abstract and Fluid / Generative neighbours: `KaleidoscopeMirror` owns mirrored sectors (twelve in 6th gear), so this dash's twelve-fold state is a quasi-pattern of six plane waves with its centre of symmetry 44 px off the dish's centre (`PATTERN_SHIFT`), never a sectored rosette. Since board v14 (2026-12-08) the gear's still zone (R 90, easing out to 120) covers the dish's centre, so the symmetry centre lies under the numeral and the lattice shows only as a band from R 120 to the lip: no rosette centre is visible; `HyperbolicTiles` owns a tiling bounded by a disc, while this dash's lattice is Euclidean and lit only where a slope mirrors the ring; `GoldenAngle` owns radial phyllotaxis, which nothing here draws.

**Sibling check, the rest of the Abstract and Fluid / Generative rows (2026-12-09, closing panel v14f; one line each from CATALOG.md's maths table).**
- `SuminagashiMarble` (the nearest risk: a liquid surface seen from above): area-preserving marbling maps of ink rings on still water, drawn as ink, with no mirror and no lattice. This dash shows no ink and no rings; its figure is a reflective lattice of plane waves.
- `LorenzButterfly`: the Lorenz attractor, a trajectory in three dimensions. No surface and no lattice.
- `HopfFibration`: projected Hopf fibres, linked circles. No surface.
- `LiquidMorph`: glass outlines that fuse by smooth union and the Rayleigh–Plateau break-up of a thread. A clear glass outline, not a metal surface.
- `VisionPetals`: a rosette of N circles of stacked glass. This dash keeps its symmetry centre off the dish's centre (`PATTERN_SHIFT`) and under the gear, so no rosette shows.
- `IsochromaticLoadPath`: photoelastic fringes, circles tangent at a load. Fringes in coloured light, not mirrored contours on metal.
- `AbyssalShearBloom`: Stable Fluids with light where the shear passes a threshold. Free flow, not a standing wave.
- `HarmonographDrive`: the curve of two damped pendulums, one line. No surface.

**Five golden benchmarks and the kit inventory (written late, 2026-12-01; the order of CLUSTER_PROMPT.md asks for them before Penpot, and this is reported as late in the handover).** Against `docs/DESIGN_BAR.md` §1: LiquidGlass keeps true black between separate lit objects, which the metal must match (flat metal black, lit only where it mirrors the ring); Gt7HoodPro's smoked lens cells and polished chamfers set the bar for the lamp caps and the lip (both re-rendered in fix round 1); BoschDdu and PorscheAnalog set the glance hierarchy (one hero numeral, the shift row leading at the limiter); RetroCyber shows a static structure held under the static cap. Kit and prebuild walk (KPR): the metal, waves and ring are the kit's (`OpticalGlass::metal`, `StandingWaves`, `RingLight`); `common/` gives `HeroGear`, `TabularSpeed`, `ShiftLights`, `LimiterCue`, `VirtualLight`; the hero library gives the plate (`Scene`, `Part`, `mat`, `Rig`); of the prebuild, only `liquid_metal_studio_env.png` is used (the matcaps, the Fresnel table and the env band are listed for the coordinator, since the prebuild is shared).

**Figures.** The figures this file cites were made in a cloud session and did not reach the repo or the Drive; they are lost. The numbers they illustrate are in the tables and the text here.

**Reference pages (R1 to R8).** The eight pages of Kudrolli & Gollub, Physica D 97 (1996) 133–154, kept for review in `D:\FH6\dashes\faraday_mandala\research\references\` and the worktree's `mockups/references/FaradayMandala/` (open copy; `SOURCES.md` in both folders gives the source; not in git): R1 `kudrolli_gollub_1996_p06.png` (journal p. 138), R2 `_p07` (p. 139), R3 `_p10` (p. 142), R4 `_p11` (p. 143), R5 `_p12` (p. 144), R6 `_p13` (p. 145), R7 `_p17` (p. 149), R8 `_p19` (p. 151). Together they hold photographs of squares (Fig. 1b), hexagons (Figs 1a, 6, 10), stripes (Figs 1c, 5, 7, 16, 17, 19), coexisting patterns (Figs 8, 9) and the melt into spatiotemporal chaos, lit by a ring of lamps with the camera on the axis. They hold **no twelve-fold quasi-pattern**: p. 151 says quadratic terms "are excluded for single frequency forcing", so the twelve-fold read (B4, the top third of the revs, review states 03 and 04) has no reference photograph and is unbenchmarked (P4, §6 item 3); the cold reviewer's comparisons at the direction check used R1 to R3.

**Light (from the benchmark):**
- **L1, the rev ring is the lamp ring.** In the photographs the only light is a ring of lamps round the dish (B1, B2). If the lit arc of the rpm ring is that ring, the metal reflects only the lit part of it, so the pattern's highlights fill in round the dish as the revs climb. The reflection follows from the surface normal and the kit's studio environment, no painted glow.
- **L1, computed (what a ring light lights).** A mirror facet sends a ring seen at angle α off the vertical into an overhead eye only when its tilt is α/2 (within the ring's own angular width). So: (a) with the pattern standing but its steepest tilt below α/2, the metal stays black; (b) as the amplitude reaches α/2, the steepest flanks light first, as small rings round each cell; (c) above it each flank splits into two thin contours that move apart. For hexagons with the ring at 16° and a ±1.2° band, the lit share of the dish is 0 at 0.3 and 0.6 of the catching tilt, 13.6% at 0.9, 29% at 1.2 and 10.8% at 2.0 (a figure made in a cloud session, now lost (see "Figures" in §1), a study of the optics, not a design). Kudrolli and Gollub's rig lit facets at 4.2° (B2). **Our reading:** the throttle then reads as light growing out of black, and the lit share stays far under the family's limit; the ring angle is chosen so the catching tilt falls near mid-throttle, and the peak lit share (about 30%) is one more input for the OLED luminance budget at the board.
- **L1, the ring angle and the slope law (computed).** With M3 the wavenumber in pixels changes with the revs, so a fixed amplitude would make the slopes, and so the lighting, follow rpm instead of throttle. The dash therefore sets the slope, not the height: target tilt θ(throttle) = θ_max √(ε/0.95) with ε = throttle − 0.05 (the √ε onset of A1), and amplitude A = tan θ / (k · G₉₉), where G₉₉ is the 99th-percentile slope of the unit pattern: 1.40 for squares, 1.76 for hexagons, 3.29 for the twelve-fold set (maxima 1.41, 1.76, 3.49; computed on a 2000² grid). During a crossfade a straight blend of the two G₉₉ values overstates the true value by up to 4.5% (squares → hexagons, at weight 0.4) and 2.7% (hexagons → twelve-fold, at 0.2), which would dim the contours by about 0.4° of tilt mid-fade; so the code holds an 11-entry table per crossfade (true G₉₉ at weights 0, 0.1, …, 1, computed here) and interpolates it, within 0.5%. Proposed θ_max 12°, which gives 2.8° at 10% throttle, 5.5° at 25%, 8.3° at 50%, 10.3° at 75%. **Chosen at the board (28 Nov 12:45):** a ring at α = 10° and 3° wide catches 5° facets, so the contours appear at about 20% throttle and split apart above it (a first choice of 16.5°, catching 8.25°, left mid-cruise at 42% throttle black, which the board renders showed), and every tilt stays under the 22° below which the kit's studio mirrors black (optics.md §7): the only light on the dish is the ring and the key light's glints. **Seen at the board:** the twelve-fold field's slopes spread wide (p90/p99 = 0.80, against 0.98 for hexagons and 0.93 for squares), so near the catching tilt it lights broken arcs, not closed rings. That is a visible signature of the top band, not a fault.
- **L1, how many lamps (computed).** A facet mirrors the one lamp at its own tilt azimuth, so a ring of N separate lamps cuts every lit contour into N dashes. Rendered 1:1 on hexagons (a figure made in a cloud session, now lost (see "Figures" in §1), an optics study, not a design): 30 lamps (Edwards and Fauve's count from a summary, unverified; B1's 58 for Kudrolli and Gollub is unverified too) give clearly dashed contours at the idle-end wavelength (192 px) and dotted ones at 36 px; 150 lamps alias into a shimmer at 36 px, the sparkle the closing review fails. A continuous ring gives clean closed contours at every wavelength, and it is what the kit's `RingLight` draws (one band, one arc). **Our reading for the board:** the visible light is a continuous diffused ring (a frosted band over the lamps), so what the driver sees round the rim matches what the metal mirrors; separate lamps would need dashed reflections the kit does not draw, and would misstate the optics. Kudrolli and Gollub's own Fig. 1 caption (R1, p. 138) supports the dashing: "an artifact due to the discrete nature of the lights". The band stays steady on the limiter (§9); only the lamp row strobes.
- **L2, the G-light** of the brief (lateral G turns the key light's azimuth) layered on L1.
- **L3, the shift lamps' stages (the house's, not the lab's).** The 11 lamps are the kit's `common::ShiftLights`: they fill outside-in from the palette's first stage (`palette.stages[0]` of the shift rpm, about 75% for the review car: 6,330 of 8,439 rpm) to the shift rpm, in the palette's stage colours (green, amber, red), take the steady shift colour from the shift rpm, and strobe at 10 Hz only on the limiter (`Signals::on_limiter`; tokens `motion.limiterStrobe`; a 2 Hz breath under reduced flash; rev-limiter law RL4 to RL10). **These crown lamps are not B1's ring:** the metal mirrors the lamp band (the kit's `RingLight`, L1), and the 11 crown lamps are the rev limiter built into the dish's crown (RL1), drawn as lit lenses apart from the ring (closing panel v15, finding 22). A Faraday rig has no such lamps; this is the house's shift-light behaviour, kept so every dash's lamps read alike. The scale marks the same zone (a thin arc in the stage colour from the onset to the shift rpm, the redline from the shift rpm to the max), so the arc and the lamps name one zone (design sign-off board, 2026-12-01).

**Signature moments:**
- **Limiter:** (v20, departure 26) the cut flattens the metal to a black mirror; only the lamp row strobes (house rule).
- **Gear change (the brief does not define one):**
  - **G1, the half-period flip:** the strobe jumps half a response period, so the surface shows −ζ (F5): the hexagons turn into their honeycomb, the squares shift by half a cell. One clean inversion per shift, eased, not a flash.
  - **G2, regrowth from the rim:** the throttle lifts, the old pattern decays (D2), and the new wavelength grows back in from the wall, where the meniscus waves start (C4), as a ring front toward the post. (Superseded in part by departure 24: the dash's front starts at 0.55 of the radius.)
  - Recommended: G2 with G1 as the moment the clutch bites; the board shows both.
- **Braking (throttle shut, so the brief has a flat mirror):** **K1, strobe detuning.** A strobe locked to the old frequency while the revs fall sees the pattern beat slowly between ζ and −ζ (the lab's way of watching a pattern move). The beat rate is the change in response frequency, capped at 1 Hz and smooth, so it never flashes. Or **K2:** braking raises the damping, and the last of the pattern dies from the rim inward.

**Telemetry the benchmark has that the game does not send, and what replaces it:**
- The rig's function generator shows the drive frequency and the accelerometer shows Γ = a ÷ g. Both are honest here: f follows from rpm and the cylinder setting, and ε from the throttle. **Idea R1:** a micro-label of the live response frequency in hertz (and the cylinder setting), the dash's own readout. The game does not send a cylinder count (the brief's OSD setting `FaradayMandalaCylinders` covers it).
- Nothing in the benchmark needs fake data, so nothing is dropped empty.

**Material (galinstan under electrolyte):** D3 and D4 mean an honest dish keeps the metal clean under an electrolyte or an inert gas, or the oxide skin stops the waves. **Idea S1:** a thin, clear cover layer over the metal (the house's optical glass, `docs/specs/optics.md`) that also gives a crisp rim. Optional; the board decides.

### 4.1 Idea M3 worked through (computed)

Pulses per crank revolution: cylinders ÷ 2 for a four-stroke, rotors for a Wankel, pole pairs for an EV (E1); idle and max rpm are typical values for each kind, not a named car. "M3 field of view" is the real width the dish shows when the 36 px wavelength lands on the car's max rpm.

| Engine | pulses per rev | idle | max | fixed 60 mm: cells across idle → max | M3 field of view | M3: cells across idle → max |
|---|---|---|---|---|---|---|
| 4-cyl four-stroke | 2 | 800 | 7000 | 3.4 → 17.6 | 72.0 mm | 4.1 → 21.1 |
| flat-6 | 3 | 850 | 9000 | 5.1 → 21.1 (frozen above 6100 rpm) | 46.1 mm | 3.9 → 21.1 |
| V8 | 4 | 700 | 7500 | 5.5 → 21.1 (frozen above 4580 rpm) | 43.0 mm | 4.0 → 21.1 |
| V10 | 5 | 900 | 8700 | 7.9 → 21.1 (frozen above 3660 rpm) | 33.5 mm | 4.4 → 21.1 |
| V12 | 6 | 750 | 9000 | 7.9 → 21.1 (frozen above 3050 rpm) | 29.0 mm | 3.8 → 21.1 |
| 2-rotor Wankel | 2 | 900 | 9000 | 3.8 → 20.9 | 60.7 mm | 3.9 → 21.1 |
| EV, 4 pole pairs (E1) | 4 | 300 | 16000 | 2.6 → 21.1 (frozen above 4580 rpm) | 25.9 mm | 1.1 → 21.1 |

So a fixed 60 mm dish only works for a four-cylinder (and even then reaches 17.6 cells, not 21, on a 7,000 rpm engine), while M3 gives every engine the same climb from about 4 cells to 21.1 over its own range. Figure: a figure made in a cloud session, now lost (see "Figures" in §1). **Build departure (v16c, 2026-12-09):** the frame or two of flat mirror read as the dish going dark on every upshift (closing panels v15 and v16). The dash now slips every wave's phase by π over the same 80 ms: ζ → cos δ · P − sin δ · Q with δ = 0 → π, which ends at −P like the crossfade but keeps the slope's size through the quadrature pattern Q. **Our reading, not a measured fact (v16d panel R6):** a Faraday layer shows a π phase change across a domain wall between regions (Kudrolli and Gollub §4.4, π-phase defects, F6); the dash makes the whole field pass through that change over time, which no source shows. It is a design step (departure 23, §6); the key light's change of flank still carries it. **v16d:** the new pattern's still front starts at 0.55 of the metal's radius (`REGROW_FROM`), not at the wall, so most of the dish stays waved through the regrowth (departure 24, §6).

### 4.2 The four review states (from `crates/fh6-clusters/src/review.rs`: max 8,700, idle 900; four cylinders, the fallback, since the golden packets carry 0)

| State | rpm, gear, throttle | response | λ | cells across (M3) | px per λ | ε | amplitude ÷ cap | lateral G, long G |
|---|---|---|---|---|---|---|---|---|
| 01_idle | 900, N, 0 | 15.0 Hz | 15.72 mm | 3.9 | 192 | −0.05 | 0 (flat mirror) | 0, 0 |
| 02_mid_cruise | 5,200, 4, 0.42 | 86.7 Hz | 4.18 mm | 14.9 | 51 | 0.37 | 0.62 | 0.18, 0.08 |
| 03_redline_strobe | 8,680, 5, 1.0 | 144.7 Hz | 2.94 mm | 21.1 | 36 | 0.95 | 1.00 (limiter: phases drift, lamps strobe) | 0.05, 0.42 |
| 04_drift_braking | 7,100, 3, 0.30 | 118.3 Hz | 3.38 mm | 18.4 | 41 | 0.25 | 0.51 | −0.96, −0.58 |

With M1's bands in thirds of idle → shift, as the brief says (the kit derives the review car's shift point, 8,439 rpm, `fh6-kit/src/cluster.rs`; fix round 4, 2026-12-08, corrected an earlier idle → max split made on the false premise that the review states carry no shift rpm): idle sits in the squares third (900–3,413 rpm, though flat at zero throttle), mid-cruise in the hexagon third (3,413–5,926), drift-braking and redline in the twelve-fold third (5,926 up; the twelve-fold holds above the shift point). The board draws these four exactly.

## 5. Library parts (pre-build kit, PR #18)

From `assets/clusters/faraday_mandala/prebuild/manifest.json` (branch `claude/project-thread-ib67x9`), all computed on the CPU, masters on the Drive in `faraday_mandala/prebuild/`:
- `liquid_metal_studio_env` (octahedral, 2048 runtime, 4096 master): what the metal mirrors.
- `liquid_metal_env_band` (256 × 1 HDR): the cheap band lookup for 2D metal shading.
- `mercury_matcap` (1024 runtime, 4096 master): one lookup from the wave normal. Mercury stands in for galinstan (no measured galinstan constants in refractiveindex.info).
- `mercury_fresnel` (256 × 1): reflectance over cos θ.
- `chrome_matcap`: the rim and the post.

**What the kit leaves to this dash:** the wave field and its normals (live maths, cheaper than any flipbook), and the rim hardware (its size comes from the layout). The Blender plate (lip, channel, diffuser, crown, lenses, necks, pods) and the ComfyUI etch of the diffuser (seed 73419) are made through `tools/asset-forge/src/recipes/faraday_mandala.rs` on the PC's card (the cloud lane closed on 2026-12-08).

**Render path (settled 2026-11-28).** `Cluster::update` gets no device or queue, so a dash cannot run a compute pass of its own per frame. On this dash's request the kit gained a live standing-wave surface and a conductor mode (main 266f471, PR #26; `docs/specs/optics.md` §2–3, `docs/kit/README.md` §4): `OpticalGlass::metal(Conductor::mercury())` with `glass.standing = StandingWaves::symmetric(center, k, count, amplitude, turn).still(r, w)`, at most `MAX_STANDING_WAVES` = 6 waves, the wavenumber and `waves_mut()` set each frame, and `StandingWaves::sample(p)` as the CPU mirror for the unit tests.

**The crossfades fit in six waves.** The twelve-fold set is six directions 30° apart (0°, 30°, …, 150°). The squares' two directions (0°, 90°) and the hexagons' three (0°, 60°, 120°) are subsets of it. So every band, and every crossfade between bands, is the same six waves with different amplitudes: squares → hexagons uses four (0°, 60°, 90°, 120°), hexagons → twelve-fold fades in the three odd ones. No second draw is needed. An eight-fold option (45° steps) is not a subset and would need its own set; that is one more reason to keep M1's twelve-fold.

**The ring light (settled 2026-11-28).** Also on this dash's request the kit gained `RingLight` (main 295eb41, PR #39; `docs/specs/optics.md` §7): `glass.ring = RingLight::new(angle_off_axis, width, radiance).arc(from, to)`, in radians, azimuth clockwise from 3 o'clock. It is off by default, so the dash sets it every frame. It lights exactly the facets tilted α/2 ± w/4 towards the lit arc, box-filtered over the pixel footprint so a thin ring dims instead of breaking into dots. It is fixed to the screen, not turned with the environment, which suits L1 (the lamps belong to the dish, not to the G-light of L2). CPU mirrors for the tests: `ring.facet_tilt()` and `RingLight::radiance_toward(dir, spread)`. Cost measured by the kit: about +5% GPU on a waved 760 px disc; goldens unchanged. The kit's preview (a figure made in a cloud session, now lost (see "Figures" in §1), kit test scene, not this dash) shows the predicted case (c) of L1: thin warm contours round every cell on black metal, with the key light's glints on the cell caps.

A pre-shaded texture scaled by k stays the fallback only (exact for the periodic squares and hexagons, but not for the amplitude, the phase drift or the crossfades).

## 6. Departures (kept for the handover)

1. The catalog's 800 rpm wavelength corrected to 17.44 mm (§2.2).
2. The pattern bands are the dash's own mapping and do not follow the lab (§2.3, §4).
3. The twelve-fold pattern is shown under single-frequency forcing, which the lab does not produce (P4).
4. The onset is not computed per frequency: ε comes from the throttle, as the brief says, though the real threshold rises about 60-fold from idle to 9,000 rpm (§2.2).
5. The viscous decay (10 s at idle) is far slower than a dash may be; the decay used on screen is a design time, named in the handover.
6. Mercury's optics stand in for galinstan's (§5).
7. The ring is lit fully only over the rpm arc (B1 is a closed ring), so each cell's contour is brightest on the side facing the lit arc: the rev ring and the light source are one object. Since v16 the rest of the diffuser glows at 8% of the lit arc in its colour and the arc's edges roll off over 0.6°, so the contours close faintly and taper instead of ending in hard, constant-width hooks (closing panel v15, finding 5).
8. The lattice is periodic, with no point defects or grain boundaries (B4): the phases are fixed off the limiter (and drift on it), so the pattern reads at a glance.
9. The lamp band and the contours take the palette's primary (fix round 4: the paled primary did not stand apart from the neutral lip), not the board's warm white #FFDDA8, so a user's colour reaches the figure; the shift colour from the frame the shift lamps reach the shift point.
10. The braking moment (K1, K2) is not built: `rpm_rate` is not read, and braking shows as the revs falling.
11. EV idea E1 (pole pairs) is not built: an EV sends no cylinder count, so the dish uses the user's setting or the default count, and the response line ("<Hz> Hz · <n> CYL") shows only when the count is the user's; with the default it would restate the revs, so nothing shows (corrected after the re-panel on f58ac408, checker C1: this line said "the Hz alone", which the code never drew).
12. The gear numeral is Saira Condensed 700, not Exo 2 800: the house display face, and narrow enough that the widest gear ("10") at cap 116 fits the still zone of R 90 at the dish's centre. (An earlier line gave the reason as the kit loading only Exo 2's default instance; the kit loads its 300 to 600 instances.)
13. **The whole ring carries the shift colour** (closing panel, 2026-12-08, item 2). The brief asks that "the rim ring takes the steady shift colour"; the family spec (`fluid-generative.md`) allows only a glow under the redline end. The brief wins here because the ring is the light source the metal mirrors (B1, B2): its colour is the colour of every contour, so a ring that kept its colour at the limiter would leave the figure blind to the shift. The lamp row leads (rank 1): the band stays at a lower luminance than the lit lamps.
14. σ = 0.534 N/m is the measured value of a clean surface (D3b, §2.2), not a departure (corrected 2026-12-22; this line called it a design value).
15. **The layout follows the benchmark, not the shared skeleton** (closing panel item 14, TV6). Board v14 puts the gear in the dish's still zone (the family's "gear knocked out of the pool"), the 11 shift lamps on a crown over the dish (the shift row; B1's ring of lamps is the lamp band, whose lit arc the metal mirrors through the `RingLight`; since v15 the crown is the rev limiter, steady from the shift point and strobing only on the limiter), and the rpm and the speed in two pods joined to the dish, so there is no straight bead row and no floating plain-text speed.
16. The pattern bands run from idle to the shift point (§4.2); out of neutral the gear moment does not flip the surface, because no pattern stands to invert (closing panel, seat 1), so the squares third shows on a pull from rest.
17. The response label (R1) shows "RPM" alone until the cylinder count is the car's or the user's: with the default count the hertz would only restate the revs.
18. **The cell cap is 22 px, not the brief's 36 px** (v15; closing panel v15, finding 24). The brief's 36 px was its "at most 21 cells across" over a Ø760 dish; the board's dish is Ø406, so the same 21-cell bound gives a 22 px cap (18.5 cells at max rpm, 3.5 at idle; review states 3.5, 12.9, 18.5, 16.0). The 36 px figures in §2, §4 and §9 are kept as the record and superseded by this line. A 22 px wavelength is 11 px a half wave, above the 2 px a frame the pattern's slowest crossfade moves, so it does not shimmer; the v16 closing review checks it with `motion` and `flash` over the 60-frame sequence.
19. **The speed is Exo 2 400 at cap 60, not Exo 2 300 at cap 100** (v14 to v16; closing panel v15, finding 27). The cap 100 of the first layout (gear and speed flanking the dish) does not fit the pod window of board v14 (98 px tall); cap 70 (v14, v15) left "KM/H" outside the window, so v16 sets cap 60 with the unit right-aligned inside it. Weight 400, not 300: at cap 60 the 300 strokes fall to about 5 px, under the hero's stroke at the glance gate.
20. **The scale leaves out a numeral that would land on a neck** (v16; closing panel v15, finding 9): the v14e smoked inlay read as a decal on the brushed metal; the ticks still carry that thousand. A "×1000" legend sits under the 0 (finding 15).
21. **Shared stage red before the shift is kept** (closing panel v15, finding 52): the lamps' third stage is the shared `ShiftLights` warning red from 93% of the shift rpm (tokens `revStages.stage3`), which the rev-limiter law allows ("Live red appears only from stage 3", RL18), and the shift frame is still the brightest the ring shows (RL11).

22. **The thin-contour regime for every pattern** (v16d panel, R1). The reference hexagons are a bright web of lit flanks round dark cells (R1 Fig. 1a, R6 Fig. 10); the dash keeps every pattern in the thin-contour regime of R1 Fig. 1b (a ring catching 5° facets, `KEY_SHARE` low), so the lit share stays under the family's limit on the OLED and the gear leads. The coarse comparison with R1 differs in light for that reason.
23. **The gear change slips the phase** (v16c, 2026-12-09). A crossfade of sign through A = 0 read as the dish going dark on every upshift; the dash slips every wave's phase by π over 80 ms at full height instead. Real Faraday layers show π phase changes across space (domain walls, F6), not across the whole dish at once: a design step, not a measured behaviour.
24. **The regrowth front starts at 0.55 of the metal's radius** (v16d, 2026-12-09), not at the wall (G2, C4): a front from the wall left frame 44 11% lit beside the gear against 37.5% before the change.
25. **The wavenumber slews** (v19, gate round 1, DGM7; re-panel on f58ac408, G3). k no longer follows the rpm every frame (§9): it moves toward the rpm's wavenumber at most `K_SLEW`, so no point of the metal sees crests pass faster than 4 Hz (2 Hz under reduced flash). A 20-frame pull with k following the rpm moved the rings past the rim at up to 30 Hz, a flash by WCAG 2.3.1 at every point they crossed. On a fast pull the pattern trails the rpm for a moment, as a stroboscope regains lock; the digits and lamps show the rpm in the frame. There is no snap at the shift point (the v19b snap made a 4.3x motion spike at frame 27).
26. **The limiter flattens the metal** (v20; re-panel on f58ac408, G2 and RL4). C1's melt into chaos (§2.5) is not drawn: on the limiter the cut stops the forcing, so the waves decay (`DECAY_S`, about 0.15 s at the limiter) and the metal lies flat, a black mirror, held while the limiter look holds (the kit's `limiter_held`, 0.5 s past the last limiter frame since v24; the dash's own 0.4 s before) so the bounce does not pump it. The drawn melt kept the shift's picture (the mean slope, so the light, stays put by design), so the shift and limiter stills were one picture against RL4. A real engine on the limiter cuts fuel or spark: the forcing does stop, in bursts, which the hold smooths.
27. **A quarter of the twelve-fold set under the hexagons** (v20; re-panel on f58ac408, G12). The hexagon band carries `QUASI` = 0.25 of the twelve-fold set, so the lattice shows a slow quasi-periodic modulation across the dish, its cells varying in size and light, as a wide real dish shows defects and slow modulations (R6 Fig. 10); a perfect lattice of identical cells read as hex-nut sockets. The hexagons still lead (the share stays under half).
28. **The key light shades the flanks** (v20; G11 and G12). A broad key (GGX 0.14, elevation 42°, 0.16 of the tokens' key) models each wave on its key-facing flank and leaves flat metal a near-black mirror, so the dish reads as liquid relief swinging with lateral G; departure 22's ring contours stay, at 0.6 of their v19 radiance. A meniscus crescent round the rim on the key's side (luminance 0.17, under the static cap) carries the G-driven specular at idle.
29. **No shift lamps: the band is the whole rev instrument** (v22, board r11, 2026-12-16; Lead · Design's lamp-row ruling A of 2026-12-15 under the rev-limiter law of 2026-12-09, "no separate row of dots beside the design"). The 11 lamps on their crown (departure 15's crown, the house rev limiter L3) are gone from the plate and the code. The band round the dish carries all four states: the rpm in the primary at rest; held under the shift colour's own light while the stages fill; the steady shift colour from the shift rpm; white-hot (the shift colour 0.75 of the way to the ink) on the limiter, while the metal lies flat (departure 26). Only the band's last 9° at the limiter end strobes, white, with no glow (10 Hz, 3 on and 3 off, about 38 px tall at most, 27 px measured). The ring the metal mirrors steps down to 0.7 of its light in the build-up and 0.40 from the shift point, as before, so the band leads the waves. TJX's own words on it so far: "Isn't the Rev counter the animation ?" (2026-12-15); he may overrule the ruling. The family spec's FaradayMandala rows are updated in the same commit.

## 7. The cylinder count is in the packet

**Cited:** the official Forza Horizon 6 Data Out documentation lists `NumCylinders` (S32, "Number of cylinders in the engine") right after `DrivetrainType`, which puts it at bytes 228–231 by the field list (the page gives no offsets; its fields add to 323 bytes against a stated 324). It also lists `CarClass`, `CarPerformanceIndex`, `CarGroup` and `Torque`, and says nothing of what `NumCylinders` holds for electric or rotary cars. [support.forza.net, Forza Horizon 6 Data Out Documentation](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation)

**Checked here:** the shared decoder (`crates/fh6-core/src/telemetry.rs`) read 212 (`car_ordinal`) and 224 (`drivetrain_type`) but not 228 on 28 Nov; since `main` `60c99c9` it reads 228 too (`num_cylinders`, `telemetry.rs`). All 20 golden packets in `tests/golden/packets` hold 0 at 216–231 (class, PI and cylinders): they are synthetic, so they cannot verify the field.

**So:** the brief's premise ("the packet has no cylinder count") is wrong for FH6. **Decoded since main 60c99c9** (2026-11-28, on this thread's request): `FH6TelemetryData::num_cylinders` (le_i32 at 228), matrix key `cylinders`. The dash takes it when it is in 1..=16; (v20, re-panel on f58ac408, G24) the OSD setting `FaradayMandalaCylinders` wins when the user set it, and the packet's count is the fallback until the real-game check C confirms bytes 228..231; with neither, 4. The readout shows the count only when it comes from one of the two, never the default 4 (direction-check panel, 2026-12-01). The real-game check C still has to confirm the offset and what EVs and rotaries send; until then the golden packets (all 0 there) exercise only the fallback. `cylinders` joins this dash's row in `docs/TELEMETRY_USAGE_MATRIX.md` with the code, when `dash_gates` can observe it.

## 8. Telemetry mapping (verified fields only, `fh6_kit::Signals`)

| Input | Drives | Range and guard |
|---|---|---|
| `rpm`, `idle_rpm`, `max_rpm`, `shift_rpm` | wavenumber (§2.2), the pattern band, the rpm ring, the lamps, the limiter | `max_rpm` can be 0 and `idle_rpm` can exceed it (decoder note): clamp rpm to [0, max(max_rpm, idle_rpm + 1)] before any division; below 1 rpm the surface is flat |
| cylinders (`num_cylinders` when 1..=16, else the OSD setting, default 4) | f = rpm ÷ 60 × cylinders ÷ 2, and the camera zoom of idea M3 | integer 1..=16; anything else falls back to 4 |
| `throttle` | ε = throttle − 0.05, amplitude ∝ √ε (A1, A2) | ε ≤ 0 gives a flat mirror; amplitude capped so the steepest slope stays below the still-zone's |
| `rpm_rate` | idea K1 (strobe detuning while the revs fall), **not built** (§6 item 10) | beat capped at 1 Hz, eased |
| `gear` | the numeral; a change starts the gear moment (G1/G2) | the surface stands on throttle in any gear, neutral and reverse included (the revs drive the dish, not the gearbox); a still dish needs a shut throttle |
| `speed` + `unit` | the tabular speed | `fh6_kit::Hysteresis` on the raw value |
| `g_lat` | the key light's azimuth | spring from the tokens, no extra smoothing of rpm, speed or gear (closing review line 7) |
| `g_long` | the dish's mean level tilt on `fluidSlosh` | clamped tilt |

Not used: slip, suspension, tyre temperatures, fuel, laps and `Torque` (not verified against golden packets; `Torque` is not decoded).

## 9. Real behaviour and motion notes

- **Strobed, never animated at the wave's own rate.** 13 to 150 Hz responses (4 cylinders, 800 to 9,000 rpm) are 0.2 to 2.5 times the display rate, so drawing the real oscillation would alias into flicker. The surface is drawn at its crest, a design choice (B3's exposures average over two periods, which a still image of the crest stands in for; v17g panel, R8), so on screen only the wavelength, the amplitude and the phases move.
- **Growth and decay.** From A1, τ dA/dt = εA − …: the pattern grows at a rate ε ÷ τ and decays at about 1 ÷ τ once ε < 0. Real τ (viscous, §2.2) runs 10 s at idle to 0.28 s at 9,000 rpm, too slow for a dash at low revs. On screen: growth over about 120 ms and decay over about 250 ms, both faster at high revs, in the same direction as the physics. Named as a departure (§6, item 5).
- **Wavelength changes are instant.** k follows rpm each frame with no smoothing of its own (closing review line 7); the cells shrink and grow smoothly because rpm itself is continuous, and a gear change is the one jump (handled by G1/G2). (Superseded by departure 25, v19: k slews at most 4 Hz of crests at the rim.)
- **Chaos without flash.** (Superseded by departure 26, v20: the limiter flattens the metal.) C1's melt goes ordered → defects → chaos as ε rises; on the limiter the dash drifted the six phases apart at a capped rate (≤ 0.6 rad/s per wave, a design value) with brightness capped. Only the lamp row strobes.
- (Superseded on 2026-12-09 by the phase slip, §4.1 and departure 23.) **Inversion (G1) is a crossfade of sign,** A → −A over about 80 ms, not a cut. **Computed (motion study):** a pure ring light shows only the slope's size, and |∇(−ζ)| = |∇ζ|, so under the benchmark's lighting alone the flip is invisible; and half-way through, A = 0, the dish is a flat mirror for a frame or two. So what the driver sees is the pattern sinking to a mirror and standing again with the key light on the other flanks: the flip only reads through the directional key light and the studio reflection, which the board must show. Figure: a figure made in a cloud session, now lost (see "Figures" in §1).
- **Chaos, computed:** drifting the six phases of the twelve-fold set apart at up to 0.6 rad/s melts the order visibly within about 1 s and fully by about 2 s, while the mean slope (what the ring light turns into brightness) stays within 1% and its 99th percentile within 3% of the ordered state, so the melt adds no flash (same figure).
- **The still zone** round the gear uses the kit's `still(r, w)` ease, so the gear always sits on a flat mirror (blur gate). Built since v14 (2026-12-08) at R 90 round the gear, easing out over one wavelength clamped to 30–90 px (v18; it was 30–60 px in v17, so the zone ends between R 120 and 180) and veiled in black over the ease (v18d), round the gear at the dish's centre: the brief's 1.6 × cap (186 px at cap 116) would take most of the Ø406 dish, so the zone is the widest numeral's half-diagonal plus a margin, and there is no post.

## 10. Edge cases

| Case | What happens | Why |
|---|---|---|
| `max_rpm` = 0 or `idle_rpm` ≥ `max_rpm` | ring and lamps hidden, surface flat, gear and speed still shown | the decoder passes these as sent |
| rpm above `max_rpm` | treated as the limiter; k clamped at the max-rpm wavenumber | k must not exceed the 22 px cap (`CAP_PX`; the brief's 36 px, §6 item 18) |
| Electric car (`num_cylinders` 0, to confirm in check C) | idea E1 (**not built**, §6 item 11): the forcing becomes the motor's own electrical frequency, f = rpm ÷ 60 × pole pairs (an OSD setting, default 4: the 48-slot, 8-pole machine a Chalmers traction-motor thesis calls "a well-established traction motor baseline", read from a summary), so the same physics runs on the motor | an EV has no firing pulses. **Cited:** a PMSM's cogging torque repeats with N_r, "the least common multiple of the slot number NS and 2NP" (Li et al., IEEE TIE 2018, §II-B, eq. 9c, [nsf.gov](https://par.nsf.gov/servlets/purl/10149926)); p and f_e as defined in the Chalmers thesis nomenclature ([chalmers.se](https://odr.chalmers.se/bitstreams/0a345826-631e-439f-824a-f1227a382506/download)). Which harmonic of f_e dominates the ripple was not confirmed by these sources, so E1 uses f_e itself and names the choice |
| Rotary engine | f = rpm ÷ 60 × rotors (a two-rotor fires like a four-cylinder four-stroke); the cylinder field's value for a rotary is unknown (§7), so the OSD setting covers it. The code takes a four-stroke count (f = rpm ÷ 60 × n ÷ 2), so a rotary's owner enters twice the rotor count (4 for a two-rotor; README; test `preflight_engines_each_climb_to_the_cap`; re-panel on f58ac408, G46) | **Cited:** a Wankel rotor's three faces each run their own four-stroke cycle and "one power pulse is produced at each revolution of the shaft" ([Wikipedia, Wankel engine](https://en.wikipedia.org/wiki/Wankel_engine), working principle) |
| Very many cylinders (V12, W16) | idea M3's zoom keeps the climb; without it the pattern freezes from 3,000 rpm (V12) | §3 |
| Throttle feathering at 1–5% | ε ≤ 0: a flat mirror, no flicker at the threshold (hysteresis of 2% on ε) | A2 says the onset itself is not hysteretic; the 2% is a design guard, named |
| Neutral, reverse, paused, stale stream | flat mirror; the app hides the dash as for every dash | closing review line 8 |
| Reduced flash | the limiter's phase drift halves and the lamp strobe follows the kit's reduced-flash rule | house rule |
| No assets (`setup.assets` is `None`) | the kit's studio environment (`Environment::Studio`) instead of the kit map; the metal still reads | closing review line 16 |

## 11. Board brief for the Penpot session (a checklist, no layout)

For page `07 · FaradayMandala`, after LIBRARY DONE. Sizes and positions are decided on the board, not here.

**Pieces to place**
- [ ] The dish: liquid metal (`OpticalGlass::metal(Conductor::mercury())`), standing waves, the one hero piece. Its diameter sets the 36 px cap's meaning (§2, Ø760 px assumed in every figure so far).
- [ ] The post at the centre and its still zone (1.6 × the gear numeral's cap height, `still(r, w)`), so the gear sits on a flat mirror.
- [ ] The rim: chrome or brushed metal (library `chrome_matcap`; Blender rim after the board). Decide whether S1's clear cover glass sits over the metal.
- [ ] The lamp ring (L1): the visible lamps round the rim plus the matching `RingLight`. The lit arc is the rpm. Decide the lamp count (Edwards and Fauve's count, reportedly 30, is unverified) and whether the unlit lamps show as dark glass.
- [ ] The gear numeral on the post; the speed and its unit; R1's micro-label (response frequency in Hz and the pulse setting).
- [ ] The shift cue: the lamp row strobes at the limiter, the metal never flashes (house rule).
- [ ] Housing: Abstract asks for "clean on black", so the default is no slab and the rim belongs to the dish. If the board adds a slab, it gets a `housing::default_for` arm, off by default.
- [ ] The Liquid Glass OSD: the dash's settings (pulses per rev for EV and rotary, M3 zoom on or off, reduced flash).

**States to draw (values from §4.2, exact; superseded: the ring is at 10° and catches 5° facets, and the 22 px cap gives 18.5 cells at max rpm, §6 item 18)**
- [ ] 01_idle: flat mirror, ring dark below idle, 3.9 cells if any throttle.
- [ ] 02_mid_cruise: hexagons, 14.9 cells, tilt 7.4° (just below the 8.25° catching tilt, so the first lit dots only).
- [ ] 03_redline_strobe: twelve-fold, 21.1 cells, tilt 12°, contours split; phases drifting; lamps strobing.
- [ ] 04_drift_braking: twelve-fold, 18.4 cells, tilt 6.2° (black metal, glints only), key light turned by −0.96 g lateral.
- [ ] Extra frames (superseded: the change slips the phase, no flat frame): the gear change half-way (A = 0, flat mirror); G2's regrowth front half-way in from the rim; one EV car at 300 rpm (1.1 cells).

**Motion checklist (for the board's notes and the code's tests)**
- [ ] Strobed: drawn at the crest, never at the wave's own rate (§9).
- [ ] Growth about 120 ms, decay about 250 ms, both faster at high revs.
- [ ] k follows rpm through the slew of departure 25; M3 zoom set once per car.
- [ ] Band crossfades 300 rpm wide, inside the same six waves (§5).
- [ ] Gear change: G2 regrowth from the rim, with G1's sign flip over about 80 ms as the clutch bites.
- [ ] Braking: K1's beat capped at 1 Hz, or K2's decay from the rim (board picks one).
- [ ] Limiter: phase drift at most 0.6 rad/s per wave; halved under reduced flash.
- [ ] Key light azimuth follows lateral G (L2), eased.
- [ ] Flash audit (WCAG 2.3.1) on the redline and gear-change sequences.

### 11.1 What the board settled (28 Nov, Penpot page `07 · FaradayMandala`)

- **The brief's dish does not fit.** The cockpit envelope is 1440 × 560 local px, from y −320 to +240 (`crates/fh6-kit/src/cluster.rs`). Ø760 at (0, −20) runs from −400 to +360, 200 px too tall. The board's dish: liquid metal Ø406 at (0, 0), chrome lip to R 216, the rev ring a frosted lamp band R 222–238 over 270° from 7:30 clockwise, numerals 0–8 at R 266, the 11 shift lamps (Ø28, pitch 70) on a straight line at y −306. **Superseded** by board v14: the lamps sit on a crown arc (R 298, 11.2° apart, `hardware.rs`).
- **(Superseded by board v14, §6 item 15.)** **The gear and the speed flank the dish** (gear Exo 2 800 cap 190 at (−500, −20), speed Exo 2 300 cap 100 at (500, −10), R1 under the gear). A still zone of 1.6 × cap round a centred gear would take two thirds of a Ø406 dish, so the dish keeps no post and no still zone; the blur-gate risk of waves behind the numeral is gone.
- **Cells across the dish:** 406 ÷ 36 = 11.3 at max rpm with the 36 px cap, 2.1 at idle (review states: 2.1, 7.9, 11.3, 9.8). **Superseded in v15** (closing panel v14f: an annulus of large hooks, not the reference's lattice): the brief's 36 px was its "at most 21 cells across" over a Ø760 dish, so over Ø406 the cap is 22 px: 18.5 cells at max rpm, 3.5 at idle (review states 3.5, 12.9, 18.5, 16.0). M3 still sets the field of view per car.
- **S1, the cover glass: none.** The metal's own mirror is the surface; a clear cover over it would add a second, fixed reflection of the ring that the waves never move, and an extra glass layer for nothing the driver reads (closing panel, research F7).
- **Lit share of the dish,** from the board renders: 0, 6.8%, 13.2% and 7.8% for the four states.
- **Colour (superseded: the band and the contours take the family palette's primary, not warm white):** the lamp band and the mirrored contours are warm white (#FFDDA8); at the shift rpm the band holds `shift` (#FF5A1F), so the contours the metal mirrors turn that colour too, the optics carrying the shift cue into the figure.
- Board images of the dish are optics studies from §2's maths and the pre-build matcaps (a figure made in a cloud session, now lost (see "Figures" in §1)); the shipped render is the kit's live surface.

## 12. Speed budget (the estimate; the measured numbers are in `HANDOVER.md`)

From the measured layer costs on the PC's RTX 3070 Ti Laptop at 4K (`docs/perf/render-kit.md`; RetroCyber and glass-trim threads): a glass layer's overhead (backdrop copy and segment) is 0.046 ms, and the optics over a flat 0.77 MP lens 0.083 ms, about 0.11 ms per megapixel. A full-panel fill costs about 0.05 ms per 0.77 MP.

| Part | Pixels | Estimate | Basis |
|---|---|---|---|
| Glass layer overhead | — | 0.046 ms | measured |
| Metal optics with 6 standing waves over the dish (Ø760 assumed; the board's Ø432 with lip is 0.15 MP, about a third) | 0.454 MP for Ø760 (0.15 MP for the board's dish) | 0.10–0.13 ms for Ø760, about 0.04 ms for Ø432 | flat optics × 2 for six sin/cos pairs per pixel and the conductor Fresnel; an assumption, not measured |
| Ring light | same | +5% of the above, under 0.01 ms | kit's measurement |
| Rim, post, lamps, numerals | small | 0.03–0.05 ms | fills scale with covered pixels |
| No bloom layer | — | 0 | lamp glow as local halos (`Emission::SoftHalo`), as RetroCyber did |
| **Total** | | **about 0.19–0.24 ms of 0.5** | |

CPU per frame: the dispersion solve for k from ω (bisection, `physics.rs`; no per-car table is built), six amplitudes and phases, the ring arc and radiance. Well under 10 µs; nothing is allocated per frame (`dash_gates`). The metal is drawn on every frame the host draws; between packets the host draws only while the dash reports `animating`, so a settled dish adds no frames of its own. To confirm at the PC: `preview-export` GPU timings for the four review states.

## 13. Not yet checked

- Faraday 1831, paras 106–110, were not readable verbatim; nothing from them is cited.
- Edwards and Fauve eq. 23, their §5.1 and their apparatus figures (lamp count, ring radius, camera height) come only from a summary of the PDF's pp. 135–148; a full-text read on 28 Nov returned pp. 123–135 verbatim and no more. Nothing the dash computes depends on them. `docs/specs/optics.md` §7 repeats the lamp figures; noted for the kit's owner at handover.
- **Verified verbatim on 28 Nov (pp. 123–135):** the dispersion relation, eq. 2 on p. 125, ω₀² = tanh(kh)(gk + (σ/ρ)k³), the form used in §2 (D1); the apparatus, p. 133, a cylinder of diameter 12 cm and depth 0.29 cm filled with 88% glycerol and 12% water (ν = 1.00 cm²/s, σ = 65 dyn/cm), chosen viscous and shallow to reduce sidewall effects (p. 124); the abstract, p. 123, "Parallel lines, squares, and hexagons are observed" and a twelvefold quasi-pattern "for some even/odd frequency ratios"; p. 130, Milner's single-frequency calculation "found that squares were the preferred pattern". These support F5, P4 and the departure of M1 as written.
