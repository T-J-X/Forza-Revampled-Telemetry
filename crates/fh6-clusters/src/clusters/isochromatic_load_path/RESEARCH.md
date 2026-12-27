# IsochromaticLoadPath: research note

Build #50, catalog row 46, category Psychedelic, Target `concept`, family Fluid / Generative, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here with `python3 -I` and numpy (Jones calculus for the polariscope, the Flamant field, a load-transfer model and the kit's own CIE fit for white-light colour); the inputs and results are given so step 1 can re-run them. **Our reading** is a conclusion or proposal for this dash, open to the board and the direction check. "Unconfirmed" marks what step 1 must still check. The orch-psychedelic pre-build check of 2026-12-01 re-read the sources, re-ran the numbers (Jones calculus, the row values and the load model, in a scratch script outside the repo) and corrected §4.4, §4.5 and the telemetry status; its findings are in §11. Frocht's *Photoelasticity* and Dally and Riley's *Experimental Stress Analysis* were not readable online; where this note leans on them it says so and cites a source that quotes them.

## 1. The benchmark

A `concept` dash names one real object. **Ours is a clear disc loaded across a diameter in a dark-field circular polariscope**, the standard calibration specimen of every photoelasticity lab and the single grain of the granular force-chain experiments (Daniels, Kollmer and Puckett 2016, Fig. 7 and Fig. 8a; Majmudar and Behringer 2005). It is the right benchmark because the dash's own figure is the same physics: a disc's field is the superposition of two Flamant point loads plus a uniform term (Daniels et al. eq. 15), exactly what the dash sums at four contact patches.

What makes it recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | **Black where unstressed.** Between crossed polarisers an unloaded disc stays dark; a loaded one lights up. | **Cited**, Softbites summary of Majmudar and Behringer (2005); Abed Zadeh et al. (2019) §2 |
| B2 | **Fringes crowd at the contacts.** "The number of fringes rapidly increases in the vicinity of strong contacts"; at low force "contacts appear as small dim spots near the perimeter". | **Cited**, Daniels et al. (2016) §IV |
| B3 | **The centre is the calibration point.** At the disc centre σ1 − σ2 = 4f ÷ (πR) = 8f ÷ (πD), f per unit thickness, so the fringe count there gives the material fringe value. | **Cited**, Daniels et al. eqs 2, 3, 7 |
| B4 | **A fixed colour order in white light**: black, grey, white, pale yellow, orange, dull red, purple (the tint of passage at 575 nm), deep blue, blue-green, green-yellow, and on, paling with each order until orders above 4 or 5 cannot be told apart by colour. | **Cited**, Measurements Group Model 081 polariscope manual as reproduced in the Marquette Phys 198 notes |
| B5 | **Monochrome on request.** Quantitative work uses one wavelength (green is recommended because the optics are made for it), which turns the colours into black and light bands of one hue. | **Cited**, Abed Zadeh et al. §2, §4.2 |
| B6 | **No crosses in a circular polariscope.** The quarter-wave plates remove the isoclinics and leave the isochromatics. A plane polariscope shows both, and its dark isoclinics move when the polariser pair turns. | **Cited**, Marquette circular polariscope notes; Wikipedia, Photoelasticity; DoITPoMS TLP 13.4 |

**Our reading:** the benchmark gives the dash its test at thumbnail size: pure black, then nested bright loops that pinch to a point where a load bears, and no texture anywhere else. A plan-view car is the frame; the loops are the subject.

**A better target?** Force-chain packings (R10, R11) are the most striking photographs, but a packing of discs would read as a sibling of FaradayMandala's crystal of light. The single loaded disc is kept as the benchmark; the granular images are kept for the "fringes per contact" look only.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| R1 | Isochromatics in a holed disc, circular polariscope, white light (CC BY-SA 3.0) | https://commons.wikimedia.org/wiki/Special:FilePath/Isochromatic.jpg | https://commons.wikimedia.org/wiki/File:Isochromatic.jpg |
| R2 | The same holed disc in a plane polariscope: dark isoclinics (CC BY-SA 3.0) | https://commons.wikimedia.org/wiki/Special:FilePath/Isoclinics.jpg | https://commons.wikimedia.org/wiki/File:Isoclinics.jpg |
| R3 | Beam loaded by two concentrated forces in a polariscope, desaturated: the monochrome look of the contact patches (CC0) | https://commons.wikimedia.org/wiki/Special:FilePath/Isochromatics_in_polariscope.JPG | https://commons.wikimedia.org/wiki/File:Isochromatics_in_polariscope.JPG |
| R4 | Plastic protractor in crossed polarisers: the white-light colour order (Wikipedia caption: tension lines in a plastic protractor) | https://commons.wikimedia.org/wiki/Special:FilePath/Plastic_Protractor_Polarized_05375.jpg | https://en.wikipedia.org/wiki/Photoelasticity |
| R5 | CD case between a polariser and an LCD (public domain): fringes from a screen's own polarised light | https://commons.wikimedia.org/wiki/Special:FilePath/Photoelasticimetry1.JPG | https://commons.wikimedia.org/wiki/File:Photoelasticimetry1.JPG |
| R6 | Plastic utensils in a photoelasticity experiment (matched by file name to the Wikipedia lead image; step 1 confirms) | https://commons.wikimedia.org/wiki/Special:FilePath/BiodegradablePlasticUtensils2.jpg | https://en.wikipedia.org/wiki/Photoelasticity |
| R7 | Clear plastic part on a black background, crossed polarisers (title only; step 1 checks it) | https://commons.wikimedia.org/wiki/Special:FilePath/Photoelasticity_-_TDK_Head_Cleaner_-_Black_background.jpg | https://commons.wikimedia.org/wiki/Category:Photoelasticity |
| R8 | Diametrically compressed discs, observed against computed (Fig. 7), and fringe counting on one disc (Fig. 8a) | page figure | https://arxiv.org/pdf/1612.03525 |
| R9 | Dark-field granular photoelasticity (Fig. 2) and historical glass-cylinder force chains (Fig. 1a) | page figure | https://arxiv.org/pdf/1612.03525 |
| R10 | Force chains under isotropic compression and shear (Fig. 3 of the summary) | page figure | https://softbites.org/2018/07/19/seeing-inside-sand-visualizing-force-chains-with-photoelastic-disks/ |
| R11 | Force-chain review figures (Fig. 1, Fig. 2: the circular polariscope set-up) | page figure | https://arxiv.org/pdf/1902.11213 |
| R12 | Polycarbonate bars in three- and four-point bending: fringes start under the load points | page figures | https://eng.libretexts.org/Bookshelves/Materials_Science/TLP_Library_II/13%3A_Introduction_to_Photoelasticity/13.6%3A_Stress_Patterns |
| R13 | Michel-Lévy interference colour chart | chart image on page | https://micro.magnet.fsu.edu/primer/techniques/polarized/michel.html |

Isochromatics under point, uniform, flat-punch and cylinder loads on a half-plane are in Sadd, *Elasticity* (Fig. 8-28, after K. L. Johnson, *Contact Mechanics*, Cambridge); step 1 finds a lawful copy of that figure. Drive references folder: https://drive.google.com/drive/folders/1mAuZsIoN_Oi2vxkXj86XsiSXGbQrpvzP (`SOURCES.md` lists every URL above for the PC to fetch; no image bytes were saved from the cloud).

## 3. How the real thing behaves, with motion notes

The benchmark is a lab instrument, so its "states" are loading states. Each maps to a car state.

| Car state | What the polariscope does | Label |
|---|---|---|
| Start-up / greeting | The lamp comes up on a black field; nothing shows until load arrives. Our greeting: chassis rims fade in at ≤20% over 400 ms, then the four static loads grow from zero on the `fast` spring, so the loops expand out of their contact points. | Cited (B1); Our reading for timing |
| Idle | Static weight only: four steady patches, no motion. Stress is a function of load alone, so a still car is a still image. | Computed (§4.4) |
| Cruise | Small load changes move the loops by fractions of an order. Fringe order is linear in load, so the motion is gentle and proportional. | Computed |
| Pull to the limiter | The wing's point load rises with rpm; its loops spread outward from the puck and new orders are born at the contact. | Cited (B2) |
| Limiter | Load holds, the pattern freezes. Only the pill strip strobes. | Catalog rule |
| Gear change | Unload and reload: the fan collapses into the contact and grows again at the new rpm. | Our reading (§7) |
| Braking | Load transfers forward: front loops grow, rear loops shrink to small dim knots. | Computed (§4.4) |
| Drift / lateral G | Load moves to the outside wheels; in our corrected sweep (§4.3) dark isoclinic rays fade in and lean. | Computed |
| Reverse / neutral | No new physics; loads follow G as always. | Our reading |
| Shut-down | Loads release to zero on `fast`; the field returns to pure black, then the rims fade. | Our reading |

**Motion facts.** Fringes are born at the point of highest stress and travel outward as load grows (DoITPoMS TLP 13.6: "bands originate at the edges of the sample and travel inwards" in bending; Daniels et al. B2). Unloading runs the same film backwards. There is no lag in the optics: the pattern is an instant function of load, so every smoothing is in our springs, not in the physics.

## 4. The maths and physics

### 4.1 The laws

| # | Law | Label and source |
|---|---|---|
| M1 | Stress-optic law: retardation Δ = 2πtC(σ1 − σ2) ÷ λ, fringe order N = Δ ÷ 2π, so N = t(σ1 − σ2) ÷ f_σ with f_σ = λ ÷ C. | **Cited**, Wikipedia, Photoelasticity; Daniels et al. eq. 6 (F_σ = λ ÷ Ch) |
| M2 | Dark-field circular polariscope: I = I0 sin²(Δ ÷ 2) = I0 sin²(πN). | **Cited**, Abed Zadeh et al. eq. 3; Daniels et al. eq. 5 |
| M3 | Plane polariscope: I = I0 sin²2α sin²(πN), α the angle of a principal stress to the polariser. Dark isoclinics wherever α = 0 or 90°. | **Cited** (dark where a principal direction meets the polariser axis), DoITPoMS TLP 13.4; formula **Computed** by Jones calculus to 1e-16 |
| M4 | Flamant, half-plane: σ_rr = −2(F1 cos θ + F2 sin θ) ÷ (πr), σ_rθ = σ_θθ = 0, F1 normal and F2 tangential, per unit thickness. | **Cited**, Wikipedia, Flamant solution (Flamant 1892; Sadd) |
| M5 | Several contacts: σ_rr summed over contacts i, the field rotated into Cartesian before adding. | **Cited**, Daniels et al. eqs 15, 16 |
| M6 | Polycarbonate: Brewster constant C ≈ 84 (84 × 10⁻¹² Pa⁻¹). Other sources give about 78; grade and temperature move it. | **Cited**, Covestro, "Photoelastic Stress Analysis of Polycarbonate Medical Parts" (2016; its PDF refused a fetch on 2026-12-01, the value read from the search extract). The 78 is from a search extract of a DoITPoMS page that, fetched, gave no number: unconfirmed |
| M7 | Polycarbonate fringe value f_σ = λ ÷ C: 6.87 kN/m per fringe at C = 84 and 577 nm, 7.40 kN/m at C = 78. A US Army report (DTIC ADA088538, 1980) gives 36 psi·in for a 0.12 in Lexan sheet, which is 6.30 kN/m. "About 7 kN/m per fringe" holds. | **Computed** (λ ÷ C; 36 lbf/in × 4.448 N/lbf ÷ 0.0254 m/in). The 36 psi·in is from a search extract (the PDF refused a fetch): unconfirmed |
| M8 | History. Brewster reported stress birefringence in glass in *Phil. Trans.* 106 (1816), pp. 156 to 178, "On the communication of the structure of doubly refracting crystals to glass ... by mechanical compression and dilatation" (read 29 February 1816; DOI 10.1098/rstl.1816.0011); Wikipedia also lists a Brewster paper of 1815. Flamant's half-plane solution is A. Flamant (1892), *Sur la répartition des pressions dans un solide rectangulaire chargé transversalement*. Frocht's *Photoelasticity* is two volumes, Wiley, vol. I 1941 and vol. II 1948. | **Cited**, Royal Society Making Science record PT/10/10 and Scilit; Wikipedia, Flamant solution; TAMU library catalogue and a Springer reference list |

### 4.2 The catalog row, recomputed

- **Circles tangent at the load (Computed).** With the normal load only, σ1 − σ2 = |σ_rr| = 2P cos θ ÷ (πr). On a circle of diameter d tangent to the edge at the load, r = d cos θ, so σ1 − σ2 = 2P ÷ (πd) at every point: the isochromatics are those circles. Checked at seven points round d = 0.5: all 1.273240 P.
- **Row values check.** d = 1, 1/2, 1/3 give 0.636620, 1.273240 and 1.909859 × P. N = 0.5 gives sin²(π/2) = 1, so I = I0. Correct.
- **"Circular polarisers show no isoclinics" checks.** Jones calculus (polariser 90°, quarter-wave plates at ±45°, analyser 0°) gives I = sin²(δ/2) with zero spread over α at δ = 0.6, π and 2.0.
- **"The four wheel loads sum to m·g for every G": correction needed.** The linear transfer model sums to m·g exactly (§4.4, every case 1.000000), but at large G it drives wheels negative (−5 g braking gives rear loads of −0.963 × static). A physical dash clamps loads at zero (a lifted wheel), and then the sum is no longer m·g. The row should read "sum to m·g for every G at which no wheel lifts", or the model clamps G first. **The lead should report this to the coordinator.**
- **Order-1 diameter for each load (Computed).** d_N = 2F ÷ (π f_σ N). For polycarbonate at 577 nm, f_σ = 577e-9 ÷ 84e-12 = 6,869 N/m per fringe; a 500 N line load puts the order-1 circle at 46.3 mm, 1,000 N at 92.7 mm. A 50 mm disc under 500 N shows N = 3.707 at its centre. These are test values, not screen sizes.

### 4.3 The isoclinic contradiction, resolved

The brief says "Lateral G rotates the analyser ±10°, so dark isoclinic bands sweep across the chassis". The maths row says a circular polariscope shows no isoclinics. **The row is right and the brief's mechanism is wrong.**

- **Rotating the analyser alone (Computed).** In the circular set-up, I = ½[1 − cos δ cos 2β − sin δ sin 2β cos 2α] (fit to 7e-16). At β = 10° the unstressed background lifts to sin²β = 0.0302: 3% grey everywhere, which breaks "unstressed material is optically black". Where α = 0 the fringes shift by β ÷ π = 0.056 of an order: that is Tardy compensation, which the lab uses to read fractional orders (**Cited**, Marquette notes: the analyser rotation divided by 180° is the fractional order). The α-dependent term only shades fringes up or down by up to ±17% at quarter orders; it makes no dark bands. Rotating one quarter-wave plate alone does the same (background 0.0302 at 10°).
- **Where dark isoclinic bands really come from.** Only a plane polariscope (M3), with polariser and analyser turned together, shows dark bands that sweep: they sit where a principal direction lines up with the polariser.
- **For Flamant loads the isoclinics are straight rays.** The principal directions are radial and tangential (Computed: at (0.3, 0.4) the principal axis is at −36.87°, perpendicular to the radial line at 53.13°). So a plane polariscope at angle φ shows, at every contact, a dark ray through the contact at φ and another at φ + 90°. Turning the polariser pair turns the rays about the contact like clock hands. With four contacts summed (M5) the rays bend.
- **Recommended replacement (Computed): turn both quarter-wave plates together by ε.** With Q1 at 45° + ε and Q2 at −45° + ε, the exact result is I = sin²(πN) · [1 − sin²2ε · sin²2(α − ε)] (fit to 2e-16 at ε = 10°, 30° and 45°). The background stays exactly black for every ε. At ε = 0 it is the circular polariscope (no isoclinics, the row holds); at ε = 45° it becomes the plane polariscope (Wikipedia: the device "functions as a plane polariscope when quarter wave plates are ... rotated so their axes parallel to polarization axes"). The isoclinic depth is sin²2ε: 0.030 at 5°, 0.117 at 10°, 0.5 at 22.5°, 1.0 at 45°, and the dark rays sit at α = ε + 45°, so they turn as ε grows. Map ε = 45° × clamp(g_lat ÷ 1.2, −1, 1) on the `light` spring: straight and at idle there are no isoclinics; in a 0.6 g corner half-depth rays appear and lean with the turn; at 1.2 g they are full plane-polariscope crosses. Every frame is a real polariscope setting.
- **Alternative: a plane-polariscope view.** Draw the chassis in a plane polariscope at φ = φ0 + 10° × g_lat. Physically exact and closest to the brief's ±10° sweep, but the isoclinics are always present, even at idle, and they cut every contact loop: busier and less like the benchmark.

### 4.4 Wheel loads (Computed; MODEL)

Linear steady-state transfer with mass cancelled: F_i ÷ (mg/4) from g_long and g_lat with assumed CG height 0.50 m, wheelbase 2.6 m, track 1.6 m, 52% front static and 55% of the lateral transfer at the front (all MODEL defaults; the game sends none of them):

| Case | FL | FR | RL | RR | Sum ÷ mg |
|---|---|---|---|---|---|
| Static | 1.040 | 1.040 | 0.960 | 0.960 | 1.000000 |
| Braking 1.0 g | 1.425 | 1.425 | 0.575 | 0.575 | 1.000000 |
| Right turn 1.0 g | 1.728 | 0.353 | 1.522 | 0.398 | 1.000000 |
| Trail-brake 0.8 g + 0.8 g right | 1.898 | 0.798 | 1.102 | 0.202 | 1.000000 |
| Full throttle 0.5 g | 0.848 | 0.848 | 1.152 | 1.152 | 1.000000 |

**Corrected 2026-12-01 (Computed).** The 2026-11-28 table moved only half the lateral transfer. The total lateral transfer is m·g_lat·h ÷ T = 0.3125 mg at 1 g; the front axle takes 55% of it (0.172 mg), and the outside front gains that whole amount while the inside front loses it. In units of mg/4 that is ±0.6875 at the front and ±0.5625 at the rear per g. The longitudinal rows were right (0.1923 mg per g moves between axles, ±0.385 per wheel). With these defaults the inside front lifts at 1.51 g of pure lateral G and the inside rear at 1.71 g, so lifted wheels are in reach of a grippy car in the game: the clamp at zero of §4.2 is needed in normal driving, not only in crashes.

### 4.5 How many loops a patch can show (Computed)

The spacing between orders n and n + 1 along the load axis is d_1 ÷ (n(n + 1)). With the brief's rule "fade fringes thinner than 3 px", the resolvable orders are floor((−1 + √(1 + 4 d_1 ÷ 3)) ÷ 2): d_1 = 36 px gives 3, 60 gives 4, 90 gives 5, 126 gives 6, 180 gives 7, 216 gives 8. With d_1 = 90 px at a load of mg/4 and d_1 ∝ load (loads from the corrected table of §4.4): static front 94 px, 5 loops; braking 1.0 g outside front 128 px, 6 loops; trail-brake outside front 171 px, 7 loops; trail-brake inside rear 18 px, 2 orders in a dot. Lit area goes as d_1², so in the trail-brake case the outside front carries about 88 times the light of the inside rear (14 times in the uncorrected 2026-11-28 figures). **Our reading:** linear load is enough to read; no exaggeration of the physics is needed, and the brief's "6 to 8 loops at the outside front while the inside rear all but goes black" is what the physics gives. The patches need room for d_1 up to about 200 px (2.2 × static) before the clamp.

### 4.6 White-light colour (Computed, with the kit's CIE fit)

I(λ) = sin²(πR ÷ λ) for retardation R, summed over 380 to 780 nm in 5 nm steps with the Wyman, Sloan and Shirley fit as `fh6_kit::optics::spectrum_to_linear_srgb` does, flat white:

| Colour (manual) | R nm | N at 577 nm | Computed sRGB |
|---|---|---|---|
| Black | 0 | 0.00 | #000000 |
| Grey | 160 | 0.28 | #B7D1EB |
| White | 260 | 0.45 | #F6FFF7 |
| Pale yellow | 345 | 0.60 | #FFE8A7 |
| Orange | 460 | 0.80 | #D37F00 |
| Dull red | 520 | 0.90 | #941888 |
| Purple (tint of passage) | 575 | 1.00 | #152BD1 |
| Blue-green | 700 | 1.21 | #00D0FD |
| Purple (second tint) | 1150 | 1.99 | #2177F9 |
| Red/green transition | 1730 | 3.00 | #4CADA7 |

- The luminance minimum of the first order falls at R = 555 nm (Y = 0.053) and the hue passes through violet (282 to 273°) at 540 to 550 nm under flat white; under a 3200 K lamp the violet is at 530 to 540 nm. Nikon gives first-order red at about 550 nm (**Cited**); the polariscope manual gives the tint of passage at 575 nm (**Cited**). The 20 to 30 nm spread is the light source and the eye; the dash should use 577 nm as the reference wavelength (N = 1 at the tint of passage, the photoelastic convention) and bake its colours from the spectrum, not from a hand-picked table.
- Fringe orders by the manual: 1.00 at 575 nm, 2.00 at 1,150, 3.00 at 1,730, 4.00 at 2,300 (**Cited**). Our computed transitions sit at N = 1.00, 1.99, 3.00, 3.99 of 577 nm: consistent.
- Dispersion of birefringence is ignored here (unconfirmed for polycarbonate; step 1 can look for a value).

## 5. Telemetry mapping

All fields from the FH6 Data Out list (**Cited**, Forza Support). "Decoded, check C open" means the decoder reads it since main 60c99c9 at the offset of the official field order, and the real-game check (C) at the PC has not yet confirmed it (CATALOG "Flash and telemetry" still lists tyre slip, suspension and torque as not verified; corrected 2026-12-01, the older wording said "confirmed").

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Contact-patch load F_i (four) | `g_long`, `g_lat` | Verified | §4.4 transfer model, normalised to mg/4, clamped ≥ 0 (MODEL); `fast` spring, 2% deadband |
| Load detail (kerbs, bumps, aero squat) | `suspension` (0 = full stretch, 1 = full compression) | Decoded, check C open | deviation from a rest value learned at \|G\| < 0.05 g, ±15% of F_i at most (MODEL); fallback: none, the G model alone |
| Patch loop size d_1 | F_i | Derived | d_1 = 90 px × F_i (§4.5), loops via sin²(πN) |
| Patch tilt (contact force angle) | `g_long`, `g_lat`, `drivetrain` (0 FWD, 1 RWD, 2 AWD) | Verified G; drivetrain decoded, check C open | circle family rotated about the contact by ψ = atan(F_t ÷ F_n), F_t from the wheel's share of m·a (driven axle under throttle, all four under braking with 60/40 bias, MODEL); ψ ≤ atan μ (μ = 1.2 MODEL). Flamant with F2 ≠ 0 (M4) |
| Patch caution / warning outline | `tyre_combined_slip` per wheel | Decoded, check C open | normalised: \|slip\| > 1 means loss of grip (Cited, Forza Support). Steps at 0.8 and 1.0, not the brief's 0.08 and 0.18; fallback: body slip β = atan2(v_x, v_z) on all four |
| Patch smear direction | `tyre_slip` (slip angle) per wheel | Decoded, check C open | sign of slip angle picks the side the tilt leans to; fallback: sign of β |
| Isoclinic sweep | `g_lat` | Verified | ε = 45° × clamp(g_lat ÷ 1.2, −1, 1), `light` spring (§4.3) |
| Wing point load (tach puck) | `rpm`, `max_rpm`, shift rpm | Verified | puck x from rpm ÷ max_rpm on `ribbon` with feed-forward from `rpm_rate`; wing load P ∝ rpm ÷ shift_rpm, cap order 6 |
| Pills (13) | rpm, per-gear thresholds | Verified | outside-in; strobe 10 Hz at 50% at the limiter, 2 Hz breath in gentle mode |
| Gear glyph | `gear` | Verified | R, N, 1 to 10+ |
| Speed | `speed` | Verified | tabular, unit from `Signals::unit` |
| Torque reaction scale (option) | `torque` (N·m) | Decoded, check C open | normalises driven-axle F_t; fallback torque = power × 60 ÷ (2π rpm) |

### What the game cannot send

| Dropped part | Why | Replacement ideas (★ recommended) |
|---|---|---|
| Car mass, CG height, wheelbase, track, weight split, roll-stiffness split, brake bias, downforce | Not in the 88 fields | ★ **Normalised loads**: mass cancels (§4.4), so only ratios are drawn, honestly labelled MODEL. Second: learn the static front/rear split from `suspension` at rest (front versus rear travel under the car's own weight) and refine the 52% default. |
| The lab's load-cell reading (newtons on the press dial) | No wheel force in the packet | ★ **A fringe-order count at each patch**: the order at the contact edge (N = F_i ÷ static × N_static), shown as a tiny tabular figure on the patch rim. Second: a Tardy-style half-circle scale of 100 divisions beside the wing (Cited: polariscopes index a half-circle scale in 100 divisions) whose index is the wing's fractional order. |
| The calibration label (material, f_σ, thickness) | Not telemetry | ★ **Car class sets the stiffness of the plate**: `car_class` (0 D to 7 X, Cited) picks d_1 at static, so faster classes show finer, denser loops. Second: `num_cylinders` sets the wing's fringe cap (four-cylinder 4, V12 6), so the limiter fan says what engine it is. |
| White-light lamp colour and warm-up | Not telemetry | ★ **Monochrome by default** (B5: the quantitative lab look), white-light Michel-Lévy colour as a board option (§9 item 3). Second: `tyre_temp` warms the lamp from a cool green monochromatic source to white light as tyres reach temperature, a real choice of source, never a colour from noise. |
| Stress freezing (a lab technique that locks a load pattern into the plastic) | Not telemetry | **Last-corner memory**: when `race_progress` lap timing or a hard stop ends, the last peak pattern stays at 10% for 3 s (Our reading; step 1 finds a source on stress freezing before using the name). |

## 6. Edge cases

- **Max rpm 0 or tiny (< 500):** the wing carries no load and the puck parks at the left end; pills off. **Idle near max:** clamp the wing load at the cap order; no strobe until rpm ≥ shift rpm.
- **12,000+ rpm and diesels at 4,500:** everything is normalised to shift rpm, so the fan looks the same at the limiter. **EVs** (one gear, no idle, odd rpm): the wing load follows speed ÷ top speed seen this session when `num_cylinders` is 0 (MODEL); pills still follow rpm if it moves.
- **Reverse, neutral, gear above 10:** glyph only; loads follow G as always. **mph and km/h:** from `Signals::unit`. Power is not shown (hp and kW do not arise) unless the torque scale is used, which is unitless on screen.
- **Limiter bounce (about 50 rpm a frame):** 2% hysteresis on the frozen cap so the fan does not flicker between orders.
- **Spikes and crashes:** clamp g_long and g_lat at ±2.5 g before the model, loads at 0 below, the order cap at 8 (brief) and ε at ±45°. **Airborne:** all four `suspension` below 0.05 for 3 frames fades every patch to black over 150 ms (the physics of an unloaded plate); landing reloads on `fast`.
- **Stale or paused stream:** the app hides the dash; on return, start from the current loads without a greeting.
- **Palette extremes and random palettes:** sin²(πN) is drawn in `primary`; if primary's luminance is below 0.35, use the lighter of primary and secondary so the loops stay visible. White-light mode ignores the palette only inside the rank-4 figure, as the colour law allows when the maths row says so.
- **Font swap:** gear and speed are the user's font; patch order figures use the tabular role.
- **Cockpit only** (no hood view in the catalog).
- **Reduced-flash mode:** pills breathe at 2 Hz; the frozen wing never pulses.
- **Colour-only cues:** caution and warning outlines change weight too (1 px to 2 px, dashed at warning), never colour alone. **Colour vision:** monochrome loops are pure luminance and survive every type; in white-light mode, the order is still readable by the dark tint-of-passage bands.

## 7. Signature moments

**Limiter (only the pill strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode):**
- L1 ★ **Frozen fan.** At the shift rpm the wing load reaches its cap and stops changing; the fan holds still in a steady `shift` tint while the pills strobe. Grounded in M1: fixed load, fixed fringes.
- L2 **Tardy walk.** Over the last 5% of rpm before the shift point the fan's outer fringe walks the last quarter order into place, the way a Tardy compensation brings a fringe onto a point (Cited, §4.3), then freezes. Exact: the order is the rpm's.

**Gear change:**
- G1 ★ **Release and reload** (the brief's idea, kept): the puck jumps at once; the wing load drops to zero on `snap` so every loop shrinks into the contact point, then grows out again at the new rpm. Exactly the unloading film of §3.
- G2 **Torque gap shows at the driven axle:** the real dip in g_long during the shift relaxes the driven patches' tilt ψ toward zero and back. Nothing is added; it is drawn from G.

**Load transfer (the brief's main moment), kept and corrected:** trail-braking grows the outside-front loops to 7 (§4.5, corrected 2026-12-01) while the inside-rear shrinks to a dim dot of 2 orders about 18 px across; it does not go fully black, because a loaded tyre always shows some fringes (B2). In the corner the corrected isoclinic rays of §4.3 fade in and lean.

## 8. What it needs from the 4K library

**The kit for this dash:** none. PR #18 lists IsochromaticLoadPath among the dashes that "draw their figure from the model" (PREBUILD.md, "Dashes with nothing to pre-build"; kits.rs header).

**Shared parts it can reuse:** `assets/glass/blue_noise_128.png` (the brief's 128² blue noise for low-alpha fringe tails, in the repo now); Exo 2 (`assets/fonts/exo-2/Exo2[wght].ttf`) for the MSDF atlas; the ADAS meshes (`assets/adas/*.glb`: coupe, sedan, supercar, hypercar, SUV) for an orthographic top-view outline of the GT and SUV classes. None is an open-wheel single-seater.

**Mandatory bespoke assets** (CLUSTER_PROMPT: at least one ComfyUI and one Blender asset visibly used): proposals below.

LIBRARY GAP: plan-view outlines of an open-wheel single-seater (plus GT, SUV and truck), closed 1 px-rim SVG paths with wheel and wing contours as separate layers, scalable to about 1,200 px long; the chassis frame the brief draws at ≤20% luminance; Blender orthographic top view with a line-art pass, or hand-built SVG in asset-forge.
LIBRARY GAP: white-light isochromatic colour table, 1024×1, 16-bit linear, retardation 0 to 2,300 nm (orders 0 to 4 at 577 nm), from the spectral sum of §4.6 under flat white and a 3200 K variant; only needed if the board picks white light; computed on the CPU in asset-forge like the liquid-metal tables.
LIBRARY GAP: engraved polariscope angle scale as a 4096² Blender disc swatch (black anodised aluminium, a half circle of 100 divisions with white-filled engraving, normal and roughness passes) for the Tardy-scale readout of §5; Blender.
LIBRARY GAP: polycarbonate surface wear, 4096² seamless (hairline scratches and polishing swirl, roughness and normal only, ≤3% luminance contribution) so the G-driven light glints along the chassis rims as clear plastic does; ComfyUI (SDXL) master, converted to normal and roughness in Blender.

## 9. Departures and open questions for the board

1. **The isoclinic sweep** is redone as rotating both quarter-wave plates (§4.3), because rotating the analyser makes no dark bands and lifts the black field by 3%. Board picks this or the plane-polariscope view.
2. **Slip thresholds** move from 0.08 / 0.18 to 0.8 / 1.0, because the packet's slip is normalised with loss of grip above 1 (Forza Support). The brief's "decoder extension needed" for combined slip is out of date: it is decoded since 60c99c9.
3. **Monochrome or white light.** The brief says primary only; the benchmark's most recognisable look is the colour order (B4). The colour law allows model colours only when the maths row says so (as AuroraVeil's does). Recommended: monochrome default, white light as a setting; the lead asks the coordinator to add "white-light isochromatic colours (Michel-Lévy order, 577 nm reference) may be used" to the row if the board wants it.
4. **The maths row's "every G"** needs the qualifier of §4.2.
5. **Order 6 on the wing** needs d_1 ≥ 126 px of fan below the wing. The fan grows downward from the wing at y −235 toward the gear glyph (cap 200 at y −30, so its top near y −130): about 105 px are free, enough for 5 resolvable orders. Board choice: cap at 5, shorten the gear, or let the fan pass behind the gear's dimming pad.
6. **Which way the in-plane load points.** Flamant needs a force in the plate's plane; a real tyre load is vertical, out of the plan view. Proposed: the load acts inward from the chassis edge at each patch, tilted by the real contact-force angle ψ (§5). The board confirms the base direction.
7. **"The inside rear goes black"** becomes "shrinks to a dim knot", because a loaded wheel always shows fringes; it goes black only when the wheel lifts or the car is airborne.
8. **Bespoke assets** for a procedural dash: the polycarbonate wear (ComfyUI) and the angle scale (Blender) of §8, to be confirmed against the family's low lit area.
9. **Siblings.** SuminagashiMarble shows concentric ink rings round a drop centre carried by flow; ours are nested circles all tangent at one point, crowding toward it, fixed to a car plan. DichroicLouvre's colours change with viewing angle on slats; ours change only with stress. FaradayMandala is a lattice of light cells; ours has no lattice. CymaticResonanceField draws nodal lines of a free plate; ours has no nodes, only loops pinched at loads. At thumbnail size the tell is four pinch points on a car outline.

## 10. Sources

**Photoelasticity and polariscopes**
- Marquette University Phys 198, "Isochromatic fringes" (table from the Measurements Group Model 081 manual): https://academic.mu.edu/phys/matthysd/isochromatics.htm
- Marquette University Phys 198, "Circular polariscope" and Tardy compensation (cites Dally and Riley pp. 441 to 442): https://academic.mu.edu/phys/matthysd/L1980205.htm
- Wikipedia, Photoelasticity: https://en.wikipedia.org/wiki/Photoelasticity
- DoITPoMS TLP "Introduction to Photoelasticity" (via LibreTexts), 13.4 and 13.6: https://eng.libretexts.org/Bookshelves/Materials_Science/TLP_Library_II/13%3A_Introduction_to_Photoelasticity
- K. E. Daniels, J. E. Kollmer, J. G. Puckett, "Photoelastic force measurements in granular materials" (2016): https://arxiv.org/pdf/1612.03525
- A. Abed Zadeh et al., "Enlightening force chains: a review of photoelasticimetry in granular matter" (2019): https://arxiv.org/pdf/1902.11213
- Softbites on Majmudar and Behringer, Nature 435, 1079 (2005): https://softbites.org/2018/07/19/seeing-inside-sand-visualizing-force-chains-with-photoelastic-disks/ ; paper DOI https://www.doi.org/10.1038/NATURE03805
- P. A. A. Magalhães Júnior et al., analyser-only phase shifting in a circular polariscope (2012): https://scielo.br/j/jbsmse/a/F4hdCrJRwW6fC6C9FDc9KZf/?lang=en
- Covestro, "Photoelastic Stress Analysis of Polycarbonate Medical Parts" (2016): https://solutions.covestro.com/-/media/covestro/solution-center/whitepapers/photoelastic-stress-analysis-of-polycarbonate-medical-parts.pdf
- IIT Madras polariscope lab manual excerpts (checked; no formulas extractable): https://home.iitm.ac.in/kramesh/P_Scope_Lab%20Manual%20Excerpts.pdf

**Elasticity**
- Wikipedia, Flamant solution: https://en.wikipedia.org/wiki/Flamant_solution
- M. H. Sadd, *Elasticity: Theory, Applications, and Numerics*, §8.4.9 and Fig. 8-28 (after K. L. Johnson, *Contact Mechanics*); book, lawful copy to be found at step 1.
- M. M. Frocht, *Photoelasticity* (1941); J. W. Dally and W. F. Riley, *Experimental Stress Analysis*: not read online; unconfirmed beyond the quotes above.

**Colour**
- Wikipedia, Interference colour chart: https://en.wikipedia.org/wiki/Interference_colour_chart
- FSU Molecular Expressions, Michel-Lévy chart: https://micro.magnet.fsu.edu/primer/techniques/polarized/michel.html
- Nikon, "first order red" (about 550 nm): https://www.microscope.healthcare.nikon.com/resources/glossary/first-order-red

**Telemetry**
- Forza Support, Forza Horizon 6 Data Out documentation: https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation

**Images**
- Wikimedia Commons, Category:Photoelasticity: https://commons.wikimedia.org/wiki/Category:Photoelasticity (R1 to R7)
- Andrew Davidhazy, "Stress patterns in a glass disk caused by pressure of jaws of a C clamp" (CC BY-SA 4.0): https://commons.wikimedia.org/wiki/File:Polarization-clamp-9917.jpg (added 2026-12-01; the new reference list is `D:\FH6\dashes\isochromatic_load_path\references\SOURCES.md`)

**Added 2026-12-01**
- Royal Society Making Science, PT/10/10 (Brewster 1816): https://makingscience.royalsociety.org/items/PT_10_10
- DTIC ADA088538 (US Army, 1980, polycarbonate fringe value; refused a fetch, search extract only): https://apps.dtic.mil/sti/pdfs/ADA088538.pdf

## 11. Pre-build check (orch-psychedelic, 2026-12-01)

### 11.1 Facts checked

| Claim | Result | Label |
|---|---|---|
| σ1 − σ2 on circles of diameter 1, 1/2, 1/3 is 0.636620, 1.273240, 1.909859 × P | Holds: 2 ÷ (πd). Seven points on d = 0.5 all give 1.273240 | **Computed** |
| N = 0.5 gives I = I0 in the dark field | Holds: sin²(π ÷ 2) = 1 | **Computed** |
| Wheel loads sum to m·g | Holds only while no wheel lifts (−5 g braking gives −0.963 at the rear). With the corrected lateral transfer the inside front lifts at 1.51 g lateral, so the clamp matters in normal driving | **Computed** |
| Lateral load transfer in the §4.4 table | Was half the right value; corrected in §4.4 and §4.5 | **Computed** |
| Flamant (1892) | Holds; σ_rr = −2(F1 cos θ + F2 sin θ) ÷ (πr), the other stresses zero | **Cited**, Wikipedia, Flamant solution |
| Brewster (1816) | Holds: *Phil. Trans.* 106, 156 to 178, read 29 February 1816. A 1815 Brewster paper also exists | **Cited**, Royal Society record; Wikipedia, Photoelasticity |
| Frocht, *Photoelasticity* (1941) | Holds for vol. I; vol. II is 1948 (Wiley) | **Cited**, library catalogues |
| Polycarbonate f_σ about 7 kN/m per fringe | Holds as an order: 6.87 (C = 84) to 7.40 (C = 78) kN/m at 577 nm; 6.30 kN/m from a 1980 Lexan calibration | **Computed** from cited C; the 78 and the Lexan value are search extracts, unconfirmed |
| White-light colour order | Holds: black 0, grey 160, white 260, pale yellow 345, orange 460, dull red 520, purple (tint of passage) 575, deep blue 620, blue-green 700, green-yellow 800 nm, and on | **Cited**, Model 081 table (Marquette) |
| A circular polariscope shows no isoclinics | Holds: the quarter-wave plates "remove the isoclinic lines, leaving the isochromatics unchanged". Jones check: spread over α is 1e-15 at δ = 0.6, π and 2.0 | **Cited**, Marquette; **Computed** |
| Rotating the analyser 10° greys the black | Holds: background 0.030154 = sin²10°. Tardy compensation (rotation ÷ 180° = fractional order) is what an analyser turn is for | **Computed**; **Cited**, Marquette |
| Turning both quarter-wave plates by ε gives a correct sweep that keeps black | Holds: I = sin²(πN)[1 − sin²2ε sin²2(α − ε)] to 4e-16 for ε = 0, 5, 10, 30, 45°; background 5e-32. At ε = 45° the device is a plane polariscope, as Wikipedia's caption says | **Computed**; **Cited**, Wikipedia |
| Suspension, combined slip, slip angle, torque "offset confirmed at check C" | Wrong: decoded since 60c99c9 from the official field order, but check C has not run. Corrected in §5 | **Cited**, `docs/PROGRESS.md` decision log; CATALOG "Flash and telemetry" |

### 11.2 Five-golden benchmark inspection (DESIGN_BAR §1)

Read at `tests/golden/images/*_02_mid_cruise.png`.
- **LiquidGlass:** pure black between parts, light only where there is an object, and thin bright rims. This dash must match its true-black separation: no grey anywhere between the patches and the 1 px chassis.
- **PorscheAnalog:** hardware depth and fine tick work at 1:1. The wing's fringe fan and any Tardy scale must be as finely drawn as these ticks, not a soft glow.
- **BoschDdu:** a strict grid and a clear rank order (gear, speed, rpm). The tub gear and cover speed must still read first though they sit inside a car outline.
- **Gt7HoodPro:** dark until alert, and a small plan-view car chip with four tyre lenses. Our car must be far larger and drawn only as rims and fringes, so it is not read as GT7's tyre diagram grown big.
- **RetroCyber:** emission from a black cavity with no slab. The fringes are emitted light in a black plate in the same way; the plate itself is never a filled shape.

### 11.3 Kit and prebuild reuse gate (pre-Penpot)

- `KPR1`: yes. No `assets/clusters/isochromatic_load_path/` folder and no prebuild manifest; `PREBUILD.md` line 25 and `tools/asset-forge/src/prebuild/kits.rs` list it among the dashes that "draw their figure from the model".
- `KPR2`: yes. `fh6_kit::Paint` is `Solid`, `Gradient`, `Image`, `Glass` or `OpticalGlass` only; no paint evaluates a stress field. Route (a), CPU into shapes: no for the fringe field (four tensor sums per pixel over about 0.25 MP is a field, not shapes), yes for the wing fan if drawn as Flamant circles (each isochromatic is an exact circle, so a fan of up to 8 circles is `Shape` work). Route (b), a texture at load: yes for the white-light colour table (1024 × 1) only. Route (c), the dash's own compute pass writing a texture registered with `Images::register_view`, as `fh6_kit::Fluid` and `common::liquid` do: yes, the recommended route for the four patches (four tensor sums, then N, then sin²(πN) or a table lookup). Route (d), a new kit paint: no, not needed. Also from the kit: `anim::Spring`, `Hysteresis` and `Strobe` for loads, limiter and pills; `optics::spectrum_to_linear_srgb` for the white-light table; `palette` roles; MSDF text.
- `KPR3`: yes. `common/mod.rs` `GearGlyph`, `SpeedReadout` and `ShiftLights` (or `shift.rs` `draw_pod`) for gear, speed and the 13 pills; `glass_plate::dimming_pad` behind the gear; `label::logo_zone` and `micro_label`; `tyre_slip::TyreSlipQuad` only for its slip steps (its drawing is not used); `VirtualLight` for the rim glints; `review.rs` states and sequence. `housing.rs`: no housing. `scaffold.rs` is what `mod.rs` holds today and goes.
- `KPR4`: NOT ASSESSED (pre-cloud; no recipe yet). The hero library is in `tools/asset-forge/src/hero/` (`geom`, `mat`, `part`, `rig`, `sdxl`, `texture`); there is no plan-view car part in it.
- `KPR5`: yes, with one departure to justify: a per-dash compute pass (route c). Justification: the field is a closed-form sum per pixel that no paint draws, and the Fluid precedent keeps it inside the dash.
- Plan-view car assets: no single-seater anywhere. `assets/adas/*.glb` and `*_sprite.png` are road cars seen from behind (coupe, sedan, supercar, hypercar, SUV); `assets/clusters/tesla_adas/ego*.png` is a rear view; Gt7HoodPro's car chip is baked into its plate. LIBRARY GAP of §8 stands: a single-seater plan outline (Blender ortho line-art, or SVG built in asset-forge), with the SDF capsule-and-box fallback of the brief.
- Shared parts in the repo: `assets/glass/blue_noise_128.png` (yes); `assets/fonts/exo-2/` (yes).

### 11.4 Siblings

The other Psychedelic dashes each have one central figure: KineticLiquidMetal a liquid blob, CymaticResonanceField nodal lines on a plate, ChronoMultiverse a ferrofluid crown, AuroraVeil curtains, HarmonographDrive a pendulum line drawing, AbyssalShearBloom two wake wings and AeroSmokeTunnel streamlines round a small car. IsochromaticLoadPath has no central figure: its light sits at four corner pinch points and one wing fan, on a dim 1 px car. Against the plan-view cars: AeroSmokeTunnel's car is a small (180 px), brand-tinted silhouette that the air flows round; Gt7HoodPro's is a carbon chip about 70 px tall with four tyre lenses; TeslaAdas shows a rear 3D view. Ours is the whole layout (about 1,100 px wide), with no fill and no tint, and the light is inside its material. Its readouts live in the car: the tach on the front wing, the gear in the tub, the speed on the engine cover. That avoids the audit's repeated skeleton (centre lens, plain speed on the right, a row of beads above, a wordmark below), with one caution: the 13 pills on the wing's leading edge are still a row of lights above the gear. They are the shift strip every dash needs, but the board should keep them part of the wing (on its edge, curved with it), not a free-floating row.

### 11.5 Open questions

1. White light or monochrome as the default (§9 item 3). The maths row still needs the line that allows white-light colours; the coordinator adds it if the board picks white light.
2. The maths row's "every G" needs "while no wheel lifts" (§4.2). Still not in CATALOG's row on 2026-12-01.
3. The patch size: d_1 = 90 px at static means up to about 200 px at the outside front in a hard trail-brake. Patches at (±400, −170) and (±400, +175) have room only if the loops may cross the chassis rims; the board confirms.
4. Wing fan room: order 6 needs d_1 of at least 126 px below the wing, and about 105 px are free above the gear (§9 item 5).
5. Check C: suspension, combined slip, slip angle and torque are decoded but not confirmed on a real capture. Until it runs the dash uses the G model alone, which is verified.
6. The base direction of each patch's in-plane load (§9 item 6).

### 11.6 What the build thread can skip

- Re-checking the row values, the Jones results (circular, analyser-only, both plates), Flamant, Brewster, Frocht and the colour order: done above with sources.
- Re-deriving the load model: §4.4 is corrected; use it as is (MODEL label).
- Looking for a kit paint or a plan-view car in the repo: neither exists (11.3).
- Searching for reference photos: `D:\FH6\dashes\isochromatic_load_path\references\SOURCES.md` lists 12 with licences; only fetching them at the PC is left.
- The isoclinic question: the both-plates sweep is the physically correct one; the board only chooses it or the plane-polariscope view.
