# FibreOpticCorona: research note

Build #69, catalog row 33, category Liquid Glass, Target `concept`, family Liquid Glass, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here with `python3 -I` and numpy from the stated inputs, with the numbers shown so step 1 can re-run them; **Our reading** is a judgement or proposal of this note, open to the board and the direction check. "Unconfirmed" marks something step 1 must check.

Telemetry is written for the 88-field decoder (main 60c99c9). The glass rule and `docs/specs/optics.md` bind every glass part. The web-fetch budget had run out, so every page here was read in the PC's built-in browser (one tab, read only, closed at the end); no WebFetch call was made. Hecht's *Optics* and Senior's *Optical Fiber Communications*, which the brief names, were not reachable: the fibre equations below are cited to open sources and re-derived, and step 1 should tie each to its textbook section.

## 1. The benchmark

**The benchmark is the 1970s fibre-optic table lamp**: a bundle of fibres held in one collar over a bulb and a turning colour wheel, spraying up and out, with light showing only at the tips. The named instance is the **Fantasia fibre-optic lamp** (US, 1970s): an auction record describes a chrome-plated base with a "central dome with protruding fiber optic cables which rotate and change colors when turned on" (**Cited**, Leland Little lot 1146). Two period lamps of the same kind back it up: the Crestworth Galaxy, made in Poole, England, in the 1970s, with "around 40,000 glass optical fibre" and a motor that turns through seven colours "with a slight whirring sound" (**Cited**, Antiques Atlas listing; Retro to Go), and the Webb lamp in the Museums Victoria collection, "a three-tiered cascade of white fibres" in a ball-shaped body, its base label reading 240 V 10 W with a 12 V 8 W bulb (**Cited**, Museums Victoria item 2095461).

| # | What makes it recognisable | Label and source |
|---|---|---|
| 1 | Many fibres leave one small collar (the ferrule) and fan out under their own stiffness into a dome or fountain | **Cited**, Fantasia lot ("central dome with protruding fiber optic cables"); Webb ("cascade of white fibres inserted into a ball") |
| 2 | Light shows at the tips only: the shafts stay nearly dark because the cladding traps the light by total internal reflection; end-emitting fibre makes "a small spotlight effect (also called 'end glow')" | **Cited**, FOA "Fiber Optic Lighting" |
| 3 | The light source is in the base: a bulb, sometimes with "colored filters ... in a wheel powered by a small electrical motor" | **Cited**, FOA; Crestworth listing (seven colours, motor) |
| 4 | Each tip throws a narrow cone set by the fibre's NA, so a tip pointing at the eye is a bright point and one pointing away is dark; the cloud of tips sparkles as the head turns | **Cited** for the cone (FOA: light "will exit the fiber in a cone that shows the size of the NA"); the sparkle is **Our reading** of rows 1 and 4 together |
| 5 | Colour comes from the source, so every lit fibre carries the same colour at one moment, changing together | **Cited**, FOA ("by automating the filters, vary colors"); Crestworth listing |
| 6 | Decorative fibre today is PMMA, 0.75 mm and 1.0 mm end-glow strands sold in bundles of 50 to 600 | **Cited**, superlightingled end-glow product page |

**Our reading.** A glance must catch: one bright collar, a fan of thin dark strands, and a crown of bright points. That matches the brief's ferrule, unlit cores and bead tips. The rule that makes it real is the second row: the shafts are dark. A 2 px core on the assumed 55-inch C1 is 0.63 mm (**Computed**, 1.2176 m / 3840 = 0.317 mm per px), the size of a real 0.75 mm decorative strand, so the brief's scale is the lamp's scale.

**The faceplate (rank 4) has its own real object**: the fused fibre-optic faceplate, millions of fibres fused into a plate that carries an image from its back face to its front. Recognisable by the hexagonal "chicken-wire" pattern at the boundaries of its fused multifibre blocks and by black absorber (EMA) fibres between the cores that soak up stray light (**Cited**, Teledyne Vision Solutions note on fibreoptic faceplates). The natural version is ulexite, the "TV stone", which shows a printed letter on its top surface (**Cited**, CU Boulder demo page).

**Better target?** None found. The Colladon light fountain (1884) is the ancestor of the lamp and a good mood reference, not a target.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK class: a fibre-optic lamp, fan from one collar, lit tips (CC0) | https://commons.wikimedia.org/wiki/Special:FilePath/Fiber_Optic_Lamp.jpg | [Commons file page](https://commons.wikimedia.org/wiki/File:Fiber_Optic_Lamp.jpg) |
| 2 | A bundle of optical fibres: dark strands, bright end faces | https://commons.wikimedia.org/wiki/Special:FilePath/Fibreoptic.jpg | [Commons file page](https://commons.wikimedia.org/wiki/File:Fibreoptic.jpg) |
| 3 | BENCHMARK: Fantasia lamp, chrome dome, rotating colour-changing fibres | lot gallery | [Leland Little lot 1146](https://www.lelandlittle.com/items/254259/fantasia-fiber-optic-lamp?listId=487) |
| 4 | Fantasia rotating lamp, circa 1970 (page text did not load) | dealer gallery | [1stdibs](https://www.1stdibs.com/furniture/lighting/table-lamps/fantasia-fiber-optic-rotating-lamp/id-f_1279502) |
| 5 | Crestworth Galaxy, Poole, 40,000 glass fibres, seven-colour wheel | listing gallery | [Antiques Atlas](https://www.antiques-atlas.com/antique/1970s_crestworth_galaxy_fibre_optic_table_lamp_a5573/as592a5573) |
| 6 | Webb lamp, three-tier cascade in a ball, 12 V 8 W bulb | museum photo | [Museums Victoria](https://collections.museumsvictoria.com.au/items/2095461) |
| 7 | Colladon's light fountain, La Nature, 1884 | https://commons.wikimedia.org/wiki/Special:FilePath/DanielColladon%27s_Lightfountain_or_Lightpipe,LaNature(magazine),1884.JPG | [Commons file page](https://commons.wikimedia.org/wiki/File:DanielColladon%27s_Lightfountain_or_Lightpipe,LaNature(magazine),1884.JPG) |
| 8 | Acceptance-cone diagram of a step-index fibre | page figure | [Wikipedia: Numerical aperture](https://en.wikipedia.org/wiki/Numerical_aperture) |
| 9 | Bend loss: a mode pushed out of a bent fibre (Figure 1) | page figure | [RP Photonics: Bend losses](https://www.rp-photonics.com/bend_losses.html) |
| 10 | Ray-traced loss in curved multimode fibres against bend radius | paper figures | [Achenbach and Cobb](https://ar5iv.labs.arxiv.org/html/nucl-ex/0606024) |
| 11 | Ulexite carrying a letter to its top face (Figure 1) | page figure | [CU Boulder demo](https://physicslabs.colorado.edu/demos/optics/geometrical-optics/total-internal-reflection/ulexite-fiber-optic-rock/) |
| 12 | Faceplate EMA layouts (Figs. 4 to 7) | page figures | [Teledyne note](https://www.teledynevisionsolutions.com/learn/learning-center/scientific-imaging/utilizing-fiberoptics-for-indirect-detection-of-x-rays/) |
| 13 | End-glow PMMA fibre bundles, 0.75 and 1.0 mm | product images | [superlightingled](https://www.superlightingled.com/end-glow-fiber-optic-cable-for-ceiling-star-light-p-2880.html) |

Drive `references` folder: https://drive.google.com/drive/folders/1BYCTehnESJMeUurXuoa_ArxzorkDv9JQ (inside `fibre_optic_corona`, folder ID 1kBUTY4bSqLdfyxrUZabDYzCxrnjZIz-x). It holds `SOURCES.md` with all 13 entries; 3 have direct image URLs, the rest name the page and figure for the PC to fetch. No image bytes were saved from here. The photos inside entries 1 and 3 to 6 were not viewed by this run (no image tool); step 1 checks that each shows what its listing text says.

## 3. How the real thing behaves, with motion notes

The lamp has three behaviours: on, the colour wheel turning, and (Fantasia) the fibres turning. Light in the fibre is instant. Every dash timing below that physics would make instant is labelled **stylised**.

| State | The benchmark | The dash (brief, checked) |
|---|---|---|
| Start-up | Switch on; the small bulb comes up to heat and the tips brighten with it (warm-up time unconfirmed); the wheel motor starts | Show: recommended, the launch flux at the ferrule rises over 200 ms like a warming bulb, and all lit tips rise together (light is instant along the fibres). The family's materialise grows thickness; here only the sapphire disc grows, and the fibres' light follows the bulb |
| Idle | Slow colour cycle, steady sparkle | Fibres below idle unlit (alpha 30, at most 12% luminance), gear lit, faceplate centre cell lit |
| Cruise | n/a | Lit-fibre count follows rpm; nothing moves but light |
| Pull to the limiter | n/a | Fibres fill in rpm order, the pod strip fills over the last stages, throttle raises the launch flux |
| Limiter | n/a | Only the 15-pod strip strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; lit fibres steady; tips warm to the shift colour (CATALOG "Flash and telemetry") |
| Gear change | n/a | Packet out along every lit fibre on an upshift, inward on a downshift (§4.5, §7) |
| Braking | n/a | Caution on the faceplate rim |
| Drift / lateral G | Fantasia's turning fibres are the nearest real motion | Lit faceplate cell follows the felt force; light azimuth on the ferrule rim (`common::VirtualLight`, up to 25° at 1.5 g, optics.md §7) |
| Reverse / neutral | n/a | R or N on the ferrule; fan as usual |
| Shut-down | Switch off: tips go dark as the filament cools | Host hides in 1 frame (family rule) |

**What stays still:** the ferrule, every fibre's path, the tip crown and the faceplate grid. Only light changes. That is the lamp's own character (it is a still object that glows), and it keeps the fan from reading as moving greeble.

## 4. The maths / physics

### 4.1 Acceptance cone (the catalog row)

**Cited:** for a step-index fibre in a medium of index n, $n \sin\theta_{max} = \sqrt{n_{core}^2 - n_{clad}^2}$, derived from Snell's law at the end face and the critical angle $\theta_c = \arcsin(n_{clad}/n_{core})$ at the core wall; NA is defined as $\sqrt{n_{core}^2 - n_{clad}^2}$ (Wikipedia "Numerical aperture", fibre-optics section, which cites the RP Photonics entry). Light also leaves the tip in the same cone (FOA).

**Computed** with the row's n1 = 1.48, n2 = 1.46: NA = 0.24249, acceptance half-angle in air 14.033° (full cone 28.07°). Inside the core the steepest guided ray makes 9.430° with the axis, and it meets the wall at 80.570° from the normal, the critical angle. The relative index step is Δ = (n1 − n2)/n1 = 0.01351. **The catalog row is correct** (0.2425 and 14.03°).

**Our reading on the pair.** 1.48/1.46 is a low-NA glass pair (n2 is close to fused silica, 1.4585 in optics.md §1). The benchmark lamps' fibres are glass or PMMA with a much larger step: PMMA POF has a core of 1.49 and fluorinated cladding below 1.40 (**Cited**, Wikipedia "Plastic optical fiber"), and lighting fibres have NA 0.3 to 0.6 (**Cited**, FOA). **Computed** for 1.49/1.40: NA 0.5100, half-angle 30.66°. §4.3 shows why the board may want the larger NA. The row's values stay asserted either way; adding the PMMA pair is a choice for the lead.

### 4.2 Why the side is dark and the tip glows

Every ray inside the acceptance cone meets the core wall beyond θ_c and is totally reflected, so none leaves through a smooth side (**Cited**, FOA: the cladding "traps the light in the core"; derivation as in §4.1). It leaves only at the end face, in the NA cone. Side-glow fibre is made on purpose with "a rough interface between the core and the cladding to scatter some of the light out" and so has high attenuation (**Cited**, FOA); twisting end-glow fibre also raises side emission (**Cited**, Wikipedia POF, citing Zhang et al. 2024).

**Consequence for the brief (Our reading).** "Carrying light visibly from the ferrule to the tip" is side glow, not end glow. With end-glow physics a lit fibre's shaft stays as dark as an unlit one. Two honest ways to show the lit shaft: (a) **faint side glow**, guided flux $\Phi(s) = \Phi_0 e^{-\alpha s}$ along arc length s with side radiance $\propto \alpha\Phi(s)$, labelled MODEL, with α set so the tip keeps most of the light; for the tip to keep 80% over the longest fibre (481 px, §4.4), **Computed** α = ln(1/0.8)/481 = 4.64 × 10⁻⁴ per px; (b) **bend leaks only** (§4.3): the shaft is dark except where it curves tightly. Recommended: (a) at low level, so a lit fibre reads at a glance, with (b) as the physical accent.

**The tip seen side-on.** The screen view is orthographic along −z (optics.md §0), and the fibres lie in the screen plane, so the viewer stands 90° off every tip's axis, far outside a 14° (or 31°) cone. A plain cleaved tip would look dark. The tip shows only by what the bead scatters. **Our reading:** treat the polished bead as a scattering end whose visible glow is proportional to the flux arriving at the tip, Φ(L); this is a MODEL, stated as such. The real lamp's sparkle (§1 row 4) is the alternative: give each tip a small fixed out-of-plane tilt and light it by the top-hat far field within the NA, which makes a few tips brighter than others. It risks reading as noise; the board decides.

### 4.3 Bend leak (macro-bend loss)

**Cited:** bend losses "rise very quickly once a certain critical bend radius is reached", which is "a few millimeters" for fibres with high NA (RP Photonics, "Bend losses"). Ray tracing of curved multimode plastic fibres (core 1.6, cladding 1.49) finds that a bend radius over 65 times the fibre radius loses under 10%, and the loss happens in a transition region at bend angles near π/8 (**Cited**, Achenbach and Cobb, arXiv nucl-ex/0606024, abstract).

**Computed (2D ray model).** In a bend of radius R (to the axis), a ray at radius r0 and angle ψ to the local axis keeps the invariant b = r0 cos ψ; it meets the outer wall (radius R + a) at sin α = b/(R + a) and escapes if that is below n2/n1. A ray travelling along the axis from the inner wall is the hardest case that is still trapped at large R, which gives the leak-free condition for axial rays:

$$\frac{R}{a} \ge \frac{n_1 + n_2}{n_1 - n_2}$$

For 1.48/1.46 that is **R/a ≥ 147.0**; for PMMA 1.49/1.40, **32.1** (1.4905/1.402: 32.7). Rays near the edge of the cone escape at any finite R, so the loss is gradual. A MODEL of the first-bend loss, uniform entry position and uniform ψ within the guided range, in the plane of the bend only (meridional rays, no skew rays; 400,000 samples, seed 1):

| R/a | 20 | 32.7 | 50 | 64 | 100 | 147 | 300 | 1000 |
|---|---|---|---|---|---|---|---|---|
| Lost, n 1.48/1.46 | 0.905 | 0.848 | 0.769 | 0.706 | 0.545 | 0.332 | 0.135 | 0.038 |
| Lost, n 1.49/1.40 | 0.573 | 0.315 | 0.180 | 0.135 | 0.083 | 0.056 | 0.027 | 0.008 |

Sanity check: the PMMA row at R/a 64 (13.5%) sits near Achenbach and Cobb's under-10% at 65 for an even larger NA (0.583), and their 3D tracing includes skew rays, which this 2D model does not. Use the table for look, not for accuracy.

**What it means on screen.** With 2 px cores, a = 1 px, so the brief's 1.48/1.46 fibres need **R ≥ 147 px** to stay dark at their bends; PMMA needs only 33 px. The leaked light leaves on the **outside** of the bend, over the first part of it. On the natural fan of §4.4, 60 of 96 fibres bend tighter than 147 px somewhere (the tightest, fibre 35, at 63.7 px), and none bends tighter than 32.7 px. So with the row's indices most fibres would glow at their bends and lose up to 70% before the tip; with PMMA indices the fan is dark and clean. **Recommended (Our reading):** PMMA indices for the drawn fibres, and use the leak deliberately as a soft glint on the outside of each fibre's tightest bend, scaled by the model's lost fraction.

### 4.4 The fan's geometry

Assumed for the numbers (the board sets the layout): the ellipse is centred on the ferrule, the 210° arc runs from −15° to 195° (y up), tips are spaced evenly by arc length, the ferrule face has r = 120 px, fibre i leaves the rim at angle −15° + 210° i/95 along the radius and arrives normal to the ellipse, and the cubic's handles are a third of the chord (natural handles).

| Quantity | "600×260" as full size (semi-axes 300, 130) | as semi-axes (600, 260) |
|---|---|---|
| 210° arc length | 773.4 px | 1546.7 px |
| Tip pitch, 96 tips | **8.14 px** | **16.28 px** |
| Most tips at the brief's 14 px minimum | 56 | 111 |

**Computed.** Only the semi-axis reading meets the brief's own "tip spacing ≥ 14 px". At the rim, 96 fibres over 210° are 4.63 px apart (2 px cores with 2.6 px gaps, a moiré risk on WRGB); over the full circle they would be 7.85 px apart. On the semi-axis reading, chords run from 140.1 px (apex) to 480.6 px, and natural arc lengths from 140.1 to 481.1 px (ratio 3.43).

### 4.5 The pulse: light speed, equal length and equal arrival

**Light speed (Computed):** in a 1.48 core light moves at c/n1 = 2.026 × 10⁸ m/s, which is 6.39 × 10¹¹ px/s on the 0.317 mm pixel; it crosses 500 px in 0.78 ns. The brief's 4000 px/s is 1.6 × 10⁸ times slower. The packet is **stylised intentional motion**, and the note on the dash says so.

**Equal optical length is not reachable cleanly.** Each fibre is a cubic with fixed ends and fixed end directions, so two handle lengths (h0, h1) are its only freedom. Equal length means $L_i(h_{0,i}, h_{1,i}) = L^*$ for every i, with $L^* \ge \max_i |P_3 - P_0|$, the longest chord (480.6 px). For a fibre whose ends and end tangents are nearly collinear (the apex fibre), extra length comes only from a cusp or a loop: **Computed**, the apex fibre's length stays at 140 px up to h = 100 px and then grows only through a cusp (minimum curvature radius 0.1 px at h = 150). Any fibre that does reach L* without a loop needs a bend whose radius obeys, for a single arc, $2R\sin(L^*/2R) = c$: with L* = 481 px that gives R = 101 px for the apex chord and 115 px for a 198 px chord, and a leak-free single arc at 147 px needs a chord of at least 293 px. **Constraint:** fibres of different shapes can share an arc length only if every chord is at most L* and every fibre can spend its excess length (L* − c_i) in bends of radius ≥ R_min (147 px for 1.48/1.46, 33 px for PMMA); short-chord fibres would have to wander sideways in S-curves, which breaks the clean fan. Tips on a circle concentric with the ferrule make every chord equal and satisfy it trivially, but the brief chose an ellipse.

**Recommended (Our reading): equal arrival time instead of equal length.** Each packet runs at $s_i(t) = L_i \cdot e(t/T)$ with one easing e and one duration T for all fibres, so all tips flash in the same frame whatever their length. With T set by the longest fibre at the brief's speed, **Computed** T = 481.1/4000 = 120.3 ms (7.2 frames at 60 Hz) and the apex packet moves at 1165 px/s. A real pulse also smears: the steepest guided ray travels n1/n2 = 1.0137 times further than the axial ray (**Computed** from the 9.43° internal angle, 1/cos 9.43° = 1.0137), so the packet's tail can lag by 1.37% of the distance run: 6.6 px over 481 px for 1.48/1.46, and 6.43% (30.9 px) for PMMA (1.49/1.40 = 1.0643). That gives the packet a physically grounded comet tail.

### 4.6 The faceplate

**Computed:** centred hexagonal numbers H(k) = 3k(k − 1) + 1 = 1, 7, 19, 37, 61 for k = 1 to 5. **The row is correct**; the brief's 37 cells are k = 4, a centre and three rings. Circles close-packed on a hexagonal grid fill π/(2√3) = 0.9069 of the plane.

**Felt force to a cell (Our reading, with test values).** Scale the felt-force vector so 1.5 g reaches ring 3 (0.5 g per ring), clamp its length at 1.5 g, convert to axial hex coordinates (pointy-top: r = 2y/√3, q = x − r/2) and cube-round. **Computed:** (0, 0) → cell (0, 0), ring 0; (0.5 g, 0) → (1, 0), ring 1; (1.5, 0) and (3, 0) → (3, 0), ring 3; (−1.0, 1.0) → (−3, 2), ring 3; (0.2, −0.1) → centre. Pure longitudinal force lands on a tie between two cells in this orientation ((0, 0.5) rounds to (−1, 1) against (0, 1)); flat-top moves the tie to pure lateral force. Recommended: pick the orientation by which axis matters more and add hysteresis at cell edges.

**Spread to the neighbours as grip goes.** A faceplate's EMA exists to absorb light that strays into neighbouring fibres (**Cited**, Teledyne). "Grip going, light spreads to the 6 neighbours" is therefore crosstalk: the plate's absorber failing. **Our reading:** neighbour level = 30% × clamp((s − 1)/0.5, 0, 1) above the brief's 30% rest share, where s is the largest combined slip (MODEL thresholds, §5).

### 4.7 Values for the unit tests

| Test | Inputs | Value |
|---|---|---|
| NA, half-angle (row) | n1 1.48, n2 1.46 | 0.2425; 14.03° (full 28.07°) |
| Internal guided angle, critical angle | same | 9.430°; 80.570° |
| PMMA pair (if adopted) | 1.49, 1.40 | NA 0.5100; 30.66° |
| Axial-ray leak-free bend | same pairs | R/a ≥ 147.0; ≥ 32.1 |
| Hex numbers (row) | k 1 to 5 | 1, 7, 19, 37, 61 |
| Modal smear | 1.48/1.46; 1.49/1.40 | 1.37%; 6.43% of distance (n1/n2 − 1) |
| Pulse duration at 4000 px/s | longest natural fibre 481.1 px | 120.3 ms |
| Tip pitch | 210° arc, 96 tips, semi-axes 600 × 260 / full 600 × 260 | 16.28 / 8.14 px |
| Faceplate cells | felt force as in §4.6 | the five pairs listed there |

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Lit fibres, in rpm order (rank 3) | `rpm`, `idle_rpm`, `max_rpm`; `Signals::shift_rpm` | verified | N = round(96 × clamp((rpm − idle)/(shift − idle))), left to right along the arc; `fh6_kit::Hysteresis` on N; a fibre is on or off, never half lit |
| 15-pod strip (rank 1) | `Signals::shift_fraction` | verified | outside-in over the last stages; strobe from the shift point, clock starting lit |
| Launch flux at the ferrule | `throttle` (accel) | verified | Φ0 = 60% to 100% (the brief's core 60→100%); the profile along each fibre follows §4.2 (a), so the gradient is physical and only its level moves |
| Ferrule glyph, pulse direction | `gear` | verified | glyph swap; up or down from the gear delta; R, N, 1 to 10, "10+" above 10 |
| Speed (rank 2) | `speed`, unit | verified | tabular, Hysteresis 0.6 |
| Lit faceplate cell (rank 4) | `g_lat`, `g_long` | verified | §4.6, spring-smoothed (the 60 ms G smoothing of `SignalSmoother`), neighbours at 30% |
| Spread to 6 neighbours | `tyre_combined_slip` (tire_combined_slip_fl … rr, offsets 180 to 192) | decoded, offset confirmed at check C | s = max of four; spread above s = 1 (the field's unit and range are unconfirmed; the threshold 1 follows the LumenEtch note's choice and is a MODEL until check C). Fallback: body slip β = atan2(v_x, v_z) from `velocity` (verified), spread from |β| 6° to 15° |
| Light azimuth on the ferrule rim | `g_lat` (and `g_long` for the lean) | verified | `VirtualLight`, −135° + 25° clamp(g/1.5); the rim line comes from Fresnel on the sapphire profile (optics.md §3, §7), never a painted rim |
| Faceplate rim caution | `brake` | verified | caution role on above 0.6, eased; plus a weight change so it is not colour only |
| Tip colour at the limiter | `Signals::shift_fraction` ≥ 1 | verified | tips ease from white to the shift colour over 120 ms, steady |
| Show | `race_on` | verified | the warming-bulb show (§3) |

**What the game cannot send.** The benchmark's own parts that no telemetry drives, and what replaces each:

1. **The motor-driven colour wheel** (seven colours, Crestworth). Replacement, recommended: **the wheel becomes the rev sweep.** In the lamp a turning filter sector lights a group of fibres in one colour; here one primary-coloured sector of the "wheel" sits behind the ferrule and its edge is the rpm, so the lit fibres are the fibres the sector covers. It is the brief's rank 3, explained by the object. Second idea: **the second filter is the shift colour**, and it turns into the beam only past the shift point, which is why the tips warm (the brief's limiter cue), so the colour change is information, not decoration.
2. **Fantasia's rotating fibres.** Replacement, recommended: **none moves; the light turns instead**: the rim highlight on the ferrule and the bead glints follow the G light (`VirtualLight`), which is the motion the eye reads as the lamp turning, while the fibres stay still (§3). Second idea: **yaw rate** (`yaw_rate`, decoded, offset confirmed at check C; fallback ω ≈ a_lat / v from `g_lat` and `speed`, both verified, valid in a steady turn) tilts the tips' virtual out-of-plane lean by up to 5°, so the sparkle of §4.2 shifts across the crown in a turn. Capped at ±10% tip brightness so it cannot flash.
3. **The bulb, switch and warm-up.** Replacement: the host's show and hide; recommended, the show is a 200 ms warm-up of the launch flux (§3).
4. **The faceplate's image** (a faceplate carries a picture from its back face). Replacement, recommended: **the picture is the felt-force dot**, carried up the plate into one cell, which the brief already does. Second idea: **four tyre images**: the 37 cells split into four 7-cell flowers (H(2) = 7), one per wheel, each lit by its combined slip; it is denser, so only if the board has room.

Decoded now and drawn: combined slip. Decoded and not drawn: tyre temperature, suspension, fuel, laps, torque; the brief has no place for them.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| Max rpm 0 or tiny | No lit fibres, pods dark; shift_rpm clamped ≥ 1 by the smoother, no divide by zero |
| Idle near max | Span (shift − idle) floored at 10% of max, so 96 fibres do not switch in one frame |
| 12,000+ rpm and 4,500 rpm diesels | Scale follows max rpm; the fan has no numerals, so nothing crowds; at 96 fibres a 12,000 rpm span is 125 rpm per fibre, a diesel's 40 rpm per fibre, which needs the Hysteresis band of at least one fibre |
| EVs (single gear, odd rpm) | Fibres follow rpm/shift as sent; no upshift packet if the gear never changes |
| Reverse, neutral, gear > 10 | R, N on the ferrule; "10+"; no packet on R ↔ N |
| mph, km/h, hp, kW | Unit label under the speed only |
| Limiter bounce ~50 rpm a frame | Hysteresis on N (§5) and on the speed digits; the pods strobe on their own clock |
| Spikes and crashes (huge G) | Faceplate clamps at ring 3; springs carry the rest; azimuth clamps at 1.5 g |
| Airborne | Combined slip goes wild: spread rate-limited to 2 cells per 100 ms, decays over 300 ms |
| Stale or paused stream | The app hides the dash |
| Palette extremes, random palettes | Lit fibres primary only, tips white, unlit fibres ≤ 12% luminance; a dark primary still shows by the white tips and the bead glow; red stays reserved |
| Font swap | Gear and speed from the chosen MSDF atlas; the sapphire disc's lensing (optics.md §4) applies to any glyph |
| Cockpit only | No hood variant in the catalog |
| Reduced flash | Pod strobe becomes the 2 Hz breath; the packet becomes a 120 ms rise of all lit tips together, no travelling packet; the one-frame 60% tip flash is dropped |
| Colour-only cues | Grip spread also changes the lit cell count; brake caution also thickens the faceplate rim; the limiter cue is the pod strobe, not the tip colour |
| Colour vision | Shift colour on the tips is not the only limiter cue (pods strobe); check with the `visual-review` colour-vision views |
| Moiré on WRGB | 2 px cores with SDF AA; rim pitch 4.6 px over 210° is the worst spot (§4.4), so cores may thin to 1.5 px in the first 20 px out of the ferrule or the fibres may leave the full circle |

## 7. Signature moments

**Limiter (only the shift strip strobes).**
1. **Recommended: the brief's pod strobe, with warm tips as the steady cue.** The 15 pods strobe at 10 Hz, 50% duty, clock starting lit; the lit fibres hold steady; the tips ease to the shift colour once and stay (§5). In the lamp's terms the shift filter has turned into the beam (§5 item 1).
2. **Overdriven bends.** On the limiter the launch flux is at 100% and the bend glints of §4.3 rise to their model value (a steady glow at the outside of each tight bend), the look of a lamp driven hard. Steady, not strobing; only with PMMA indices, where the glints are small.

**Gear change.**
1. **Recommended: equal-arrival packet.** On an upshift a packet leaves the ferrule rim and runs out along every lit fibre with $s_i = L_i\,e(t/T)$, T = 120 ms, its tail smeared by the modal spread of §4.5; all tips reach 60% in the same frame for one frame, then settle. Downshift: the same packet runs inward and lands on the gear's sapphire disc as a one-frame rise of the disc's rim glint. Stylised, labelled so (§4.5).
2. **Instant launch.** Physics: the new gear's light reaches every tip in the same frame. The ferrule face brightens by 20% for 50 ms and every lit tip follows in the same frame; nothing travels. The calmest option, closest to the object.
3. **Colour-wheel step.** The ferrule's launch sector turns one notch (a 60 ms sweep across the ferrule face behind the glyph), the lamp's own mechanism. Primary only, so the colour budget holds.

## 8. What it needs from the 4K library

**Its kit:** none. `PREBUILD.md` on the PR #18 branch (`origin/claude/project-thread-ib67x9`, read through the GitHub connector) lists FibreOpticCorona under "Dashes with nothing to pre-build" ("procedural only by their briefs"). `kits.rs` was not read in this run (no git commands); `PREBUILD.md` says its list is printed from that code, so no kit is expected, and step 1 confirms with `prebuild --plan`.

**Shared parts it can reuse:** the `liquid_glass` studio plate (seed 77203) and the kit's analytic studio for the sapphire disc and the ferrule's polished rim (dark-field, optics.md §7); `chrome_matcap` and `chrome_fresnel` from the `kinetic_liquid_metal` kit (Cr, Johnson and Christy 1974) if the ferrule is polished metal; MSDF atlases for Saira, Saira Condensed and Titillium Web; `common::VirtualLight`; `fh6_kit::Hysteresis`; `assets/glass/blue_noise_128.png` for dither on the long fibre gradients.

**The bespoke-asset rule.** CLUSTER_PROMPT asks for at least one ComfyUI and one Blender asset, visibly used; the brief's "Procedural only" does not meet it. The gaps below include assets that would.

LIBRARY GAP: a fibre-optic section in `docs/specs/optics.md` with `optics.rs` functions and tests: NA and acceptance angle, internal guided angle, the axial-ray bend criterion R/a ≥ (n1 + n2)/(n1 − n2), the 2D meridional bend-loss model (§4.3 table), the modal path ratio n1/n2, and the side-glow law Φ(s) = Φ0 e^(−αs); no size; optics.md says an effect is added there before a cluster uses it; kit code.
LIBRARY GAP: fibre materials in `Dispersion`: the row's 1.48/1.46 glass pair (no catalogue glass in the kit has n_d 1.48; the cladding is near fused silica) and PMMA core with a fluoropolymer cladding (1.49/1.40, sources in §4.1; the LumenEtch note proposes the same PMMA Sellmeier); no size; kit code.
LIBRARY GAP: Blender Cycles reference render of the fan: 96 PMMA end-glow fibres (0.63 mm at screen scale) from a polished ferrule, bead tips, a tight-bend leak on a few, black studio, 3840 × 1600 master, as the look target that calibrates the side-glow level, bead glow and bend glints, and as the Blender asset the closing review checks.
LIBRARY GAP: a fused-faceplate micro texture, 4096² seamless greyscale: hexagonal multifibre blocks with chicken-wire boundaries and scattered statistical-EMA black fibres (about 6%, Teledyne), used at ≤ 4% inside the 37 cells so the plate reads as fused glass; ComfyUI (SDXL macro of a fibre-optic faceplate under a microscope, refiner, seamless) or computed in asset-forge if SDXL draws the hexagons badly.
LIBRARY GAP: a tip far-field LUT, 256 × 1, the angular output of a fully filled step-index fibre (top hat in sin θ to the NA, edge smoothed) for both index pairs, for the sparkle option of §4.2; asset-forge computed map (CPU, exact).

## 9. Departures and open questions for the board

1. **"600×260"** must mean the semi-axes: read as the full size, 96 tips sit 8.14 px apart and break the brief's own 14 px minimum (§4.4). If full size is meant, the fan carries at most 56 tips.
2. **Equal optical length** cannot hold on an ellipse without loops or tight bends (§4.5). Recommended: equal arrival time, the same visible result. The catalog's maths row ("a pulse travels at s = v·t along true arc length of each Bézier fibre") then reads s_i = L_i·e(t/T); the lead decides if the row changes.
3. **A lit shaft is side glow**, and an end-glow fibre's side is dark (§4.2). Recommended: faint side glow at a labelled MODEL level, so lit and unlit fibres differ along their length, with the tip still the brightest point.
4. **Index pair.** The row's 1.48/1.46 is correct arithmetic but a low-NA glass; on the natural fan 60 of 96 fibres would leak at their bends. PMMA 1.49/1.40, the material of the benchmark's modern fibre, leaks on none (§4.3). Recommended: PMMA for the drawn fibres, with both pairs in the tests.
5. **Tips seen side-on** are dark for a plain cleaved end (§4.2); the bead's glow is a MODEL. The board picks the scattering bead (recommended) or the sparkle tilt.
6. **The sapphire disc's 1 px rim** must be the Fresnel rim of a real piece (optics.md §2, §3), never a painted ring; the glass rule bans a painted rim.
7. **The packet's 4000 px/s** is stylised (§4.5), as is the one-frame 60% flash; keep both as stated intentional motion, dropped in reduced-flash mode.
8. **Rim crowding**: 4.6 px pitch over 210° of a 240 px ferrule (§4.4). Options: fibres leave the full circle (7.85 px), a larger ferrule, or thinner cores near the rim.
9. **Assets**: "Procedural only" against the bespoke-asset rule; §8 proposes the Blender fan render and the faceplate texture.
10. **Combined slip thresholds** wait for check C (unit and range); the β fallback holds until then.
11. **Distinct from siblings.** `LumenEtch` is one flat slab whose light leaves at etched graphics and its top edge; this dash is light in 96 separate guides that shows only at the ends (and leaks only at bends), so the two must not share a look: no etched frost here and no slab. `LiquidGlass` lenses and fuses drops; `VernierLoupe` magnifies a scale; `SapphireMystery` hides a disc and a cabochon; `ApertureNine` shows an iris through lens elements; `DichroicLouvre` colours by thin films. At thumbnail size this dash is a dark fan with a crown of bright points around one bright collar.

No finished or running dash was found that gets fibre optics wrong; no `FINISHED DASH` finding.

## 10. Sources

**Benchmark (period lamps)**
- Leland Little, "Fantasia, Fiber Optic Lamp", lot 1146, June Modern Auction 2017: https://www.lelandlittle.com/items/254259/fantasia-fiber-optic-lamp?listId=487
- 1stdibs, "Fantasia Fiber Optic Rotating Lamp" (photos; text did not load): https://www.1stdibs.com/furniture/lighting/table-lamps/fantasia-fiber-optic-rotating-lamp/id-f_1279502
- Antiques Atlas, "1970's Crestworth Galaxy Fibre Optic table Lamp": https://www.antiques-atlas.com/antique/1970s_crestworth_galaxy_fibre_optic_table_lamp_a5573/as592a5573
- Retro to Go, "1970s Crestworth Galaxy fibre optic table lamp" (2014): https://www.retrotogo.com/2014/03/ebay-watch-1970s-crestworth-galaxy-fibre-optic-table-lamp.html
- Museums Victoria, "Lamp - Fibre Optic, Webb, Silver, circa 1965-1980", item 2095461: https://collections.museumsvictoria.com.au/items/2095461
- Wikimedia Commons, "Fiber Optic Lamp.jpg" (CC0), "Fibreoptic.jpg", Colladon's light fountain (1884): links in §2

**Fibre lighting makers and notes**
- The Fiber Optic Association, "Fiber Optic Lighting": https://www.thefoa.org/tech/lighting/lighting.html
- superlightingled, "End Glow Fiber Optic Cable For Ceiling Star Light": https://www.superlightingled.com/end-glow-fiber-optic-cable-for-ceiling-star-light-p-2880.html
- Wikipedia, "Plastic optical fiber" (PMMA 1.49, cladding below 1.40, EEPOF and SEPOF; cites Zubia and Arrue 2001 and Zhang et al. 2024): https://en.wikipedia.org/wiki/Plastic_optical_fiber

**Optics**
- Wikipedia, "Numerical aperture", fibre-optics section and derivation: https://en.wikipedia.org/wiki/Numerical_aperture
- R. Paschotta, "Bend losses", RP Photonics Encyclopedia (cites D. Marcuse, "Curvature loss formula for optical fibers", JOSA 66, 216, 1976): https://www.rp-photonics.com/bend_losses.html
- R. Paschotta, "Numerical aperture", RP Photonics Encyclopedia (definition; the fibre section did not load): https://www.rp-photonics.com/numerical_aperture.html
- C. P. Achenbach and J. H. Cobb, "Computational studies of light acceptance and propagation in straight and curved multimodal active fibres", arXiv nucl-ex/0606024: https://ar5iv.labs.arxiv.org/html/nucl-ex/0606024
- Not reachable, named by the brief: E. Hecht, *Optics*, 5th ed., Pearson (2017), fibre-optics section of chapter 5; J. M. Senior, *Optical Fiber Communications*, 3rd ed., Pearson (2009), chapters 2 and 3 (step-index NA and multipath dispersion). Step 1 ties §4.1 to §4.5 to their pages.

**Faceplates**
- Teledyne Vision Solutions, "Utilizing Fiberoptics for Indirect Detection of X-rays" (EMA types, about 6% statistical EMA, chicken-wire line blemishes): https://www.teledynevisionsolutions.com/learn/learning-center/scientific-imaging/utilizing-fiberoptics-for-indirect-detection-of-x-rays/
- CU Boulder Physics, "Ulexite: Fiber Optic Rock": https://physicslabs.colorado.edu/demos/optics/geometrical-optics/total-internal-reflection/ulexite-fiber-optic-rock/
- Leads not read: SCHOTT fused imaging fibre optics technical details (site returned 503): https://www.schott.com/en-gb/products/fused-imaging-fiber-optics/technical-details; US 6,487,351 "Fiber optic faceplate" and US 3,536,908 "Fiber optic lighting system" (the patent site asked for a sign-in, which this run does not do): https://patents.google.com/patent/US6487351, https://patents.google.com/patent/US3536908A

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, category, maths row), `CLUSTER_PROMPT.md`, `docs/specs/optics.md`, `docs/design/families/liquid-glass.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, `crates/fh6-clusters/src/clusters/lumen_etch/RESEARCH.md`, `PREBUILD.md` on the PR #18 branch.
