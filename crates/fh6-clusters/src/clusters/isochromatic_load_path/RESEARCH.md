# IsochromaticLoadPath: research note

Build #50, catalog row 46, category Psychedelic, Target `concept`, family Fluid / Generative, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here with `python3 -I` and numpy (Jones calculus for the polariscope, the Flamant field, a load-transfer model and the kit's own CIE fit for white-light colour); the inputs and results are given so step 1 can re-run them. **Our reading** is a conclusion or proposal for this dash, open to the board and the direction check. "Unconfirmed" marks what step 1 must still check. Frocht's *Photoelasticity* and Dally and Riley's *Experimental Stress Analysis* were not readable online; where this note leans on them it says so and cites a source that quotes them.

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
| M6 | Polycarbonate: Brewster constant C ≈ 84 (84 × 10⁻¹² Pa⁻¹). | **Cited**, Covestro, "Photoelastic Stress Analysis of Polycarbonate Medical Parts" (2016) |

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
| Right turn 1.0 g | 1.384 | 0.696 | 1.241 | 0.679 | 1.000000 |
| Trail-brake 0.8 g + 0.8 g right | 1.623 | 1.073 | 0.877 | 0.427 | 1.000000 |
| Full throttle 0.5 g | 0.848 | 0.848 | 1.152 | 1.152 | 1.000000 |

### 4.5 How many loops a patch can show (Computed)

The spacing between orders n and n + 1 along the load axis is d_1 ÷ (n(n + 1)). With the brief's rule "fade fringes thinner than 3 px", the resolvable orders are floor((−1 + √(1 + 4 d_1 ÷ 3)) ÷ 2): d_1 = 36 px gives 3, 60 gives 4, 90 gives 5, 126 gives 6, 180 gives 7, 216 gives 8. With d_1 = 90 px at static load and d_1 ∝ load: static 5 loops, braking 1.0 g 6 (128 px), trail-brake outside front 6 (146 px), inside rear 3 tiny loops in a 38 px knot. Lit area goes as d_1², so the outside front carries about 14 times the light of the unloaded rear. **Our reading:** linear load is enough to read; no exaggeration of the physics is needed. The brief's "6 to 8 loops" needs d_1 of 126 to 216 px.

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

All fields from the FH6 Data Out list (**Cited**, Forza Support). "Decoded, offset confirmed at check C" means the decoder reads it since main 60c99c9 and the real-game check at the PC confirms the offset.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Contact-patch load F_i (four) | `g_long`, `g_lat` | Verified | §4.4 transfer model, normalised to mg/4, clamped ≥ 0 (MODEL); `fast` spring, 2% deadband |
| Load detail (kerbs, bumps, aero squat) | `suspension` (0 = full stretch, 1 = full compression) | Decoded, offset confirmed at check C | deviation from a rest value learned at \|G\| < 0.05 g, ±15% of F_i at most (MODEL); fallback: none, the G model alone |
| Patch loop size d_1 | F_i | Derived | d_1 = 90 px × F_i (§4.5), loops via sin²(πN) |
| Patch tilt (contact force angle) | `g_long`, `g_lat`, `drivetrain` (0 FWD, 1 RWD, 2 AWD) | Verified G; drivetrain decoded, offset confirmed at check C | circle family rotated about the contact by ψ = atan(F_t ÷ F_n), F_t from the wheel's share of m·a (driven axle under throttle, all four under braking with 60/40 bias, MODEL); ψ ≤ atan μ (μ = 1.2 MODEL). Flamant with F2 ≠ 0 (M4) |
| Patch caution / warning outline | `tyre_combined_slip` per wheel | Decoded, offset confirmed at check C | normalised: \|slip\| > 1 means loss of grip (Cited, Forza Support). Steps at 0.8 and 1.0, not the brief's 0.08 and 0.18; fallback: body slip β = atan2(v_x, v_z) on all four |
| Patch smear direction | `tyre_slip` (slip angle) per wheel | Decoded, offset confirmed at check C | sign of slip angle picks the side the tilt leans to; fallback: sign of β |
| Isoclinic sweep | `g_lat` | Verified | ε = 45° × clamp(g_lat ÷ 1.2, −1, 1), `light` spring (§4.3) |
| Wing point load (tach puck) | `rpm`, `max_rpm`, shift rpm | Verified | puck x from rpm ÷ max_rpm on `ribbon` with feed-forward from `rpm_rate`; wing load P ∝ rpm ÷ shift_rpm, cap order 6 |
| Pills (13) | rpm, per-gear thresholds | Verified | outside-in; strobe 10 Hz at 50% at the limiter, 2 Hz breath in gentle mode |
| Gear glyph | `gear` | Verified | R, N, 1 to 10+ |
| Speed | `speed` | Verified | tabular, unit from `Signals::unit` |
| Torque reaction scale (option) | `torque` (N·m) | Decoded, offset confirmed at check C | normalises driven-axle F_t; fallback torque = power × 60 ÷ (2π rpm) |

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

**Load transfer (the brief's main moment), kept and corrected:** trail-braking grows the outside-front loops to 6 (§4.5) while the inside-rear shrinks to a dim 3-loop knot; it does not go fully black, because a loaded tyre always shows some fringes (B2). In the corner the corrected isoclinic rays of §4.3 fade in and lean.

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
