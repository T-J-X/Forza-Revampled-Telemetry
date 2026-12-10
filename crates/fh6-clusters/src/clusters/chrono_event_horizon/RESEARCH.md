# Chrono Event Horizon: research note

Build #19, catalog row 22, category Sci-Fi, Target `concept`, family Sci-Fi (FUI / film dialect), view cockpit only. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 from the source linked. **Computed** means worked out here from cited equations with `python3 -I` and numpy/scipy; inputs and outputs are given so step 1 can re-run them (the scripts are short: the exact Schwarzschild orbit integral, a root find for image positions, nothing else). **Our reading** is a conclusion for this dash, open to the direction check. Anything marked **unconfirmed** was not read in a source today and step 1 must check it.

## 1. The benchmark

A `concept` dash names one real object for the visual review. **Ours is the Gargantua disk image from Interstellar, as published by its makers** in James, von Tunzelmann, Franklin and Thorne, "Gravitational lensing by spinning black holes in astrophysics, and in the movie Interstellar", Classical and Quantum Gravity 32, 065001 (2015), open access under CC BY 3.0 (**Cited**, [IOP supplementary page](https://iopscience.iop.org/article/10.1088/0264-9381/32/6/065001/data)). It is the image most people already picture when they hear "black hole", and its composition (a thin disk seen almost edge-on, lensed over and under a black shadow) is exactly the brief's.

What makes it recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | A razor-thin disk seen nearly edge-on crosses **in front** of the shadow as a straight bright band. | **Cited**: the EHT FAQ calls the film's disk "razor-thin" ([EHT FAQ](https://eventhorizontelescope.org/faq/how-realistic-are-movie-depictions-black-holes-eg-interstellar)); Luminet describes the film's disk "spreading above, below and in front of Gargantua" ([Luminet blog 3/6](https://blogs.futura-sciences.com/e-luminet/2016/01/10/warped-science-interstellar-36-accretion-disk-tidal-stress/)) |
| B2 | The far side of the disk is not hidden: its light is bent **over the top** of the shadow into a broad arch, and the underside shows **below** the shadow as a second, thinner arc. DNEG's own words: thin disks "get warped into rainbows of fire that stretch over and under the black hole". | **Cited**, [DNEG news page](https://www.dneg.com/news/gravitational-lensing-by-spinning-black-holes); Luminet blog 3/6 (secondary image "a highly deformed picture of the bottom of the disk") |
| B3 | A thin bright ring hugs the shadow edge: light that has circled the hole once or more. Successive rings "grow progressively fainter and thinner". | **Cited**, [NASA SVS 13326](https://svs.gsfc.nasa.gov/13326/) (photon ring text); [Johnson et al. 2020](https://arxiv.org/abs/1907.04329) abstract: subrings "becoming exponentially narrower but weaker" |
| B4 | **Symmetric brightness**: the film-makers left out the Doppler and gravitational shifts, so neither side is brighter. "the Doppler effect is switched off in the movie". | **Cited**, EHT FAQ; Luminet blog 3/6 (a conscious decision to leave out the Einstein and Doppler shifts "and have an accretion disk with the right shape but not the right lopsidedness") |
| B5 | Gargantua spins at a/M = 0.6 in the film, slowed from near-maximal; the paper adds the colour shifts and then the intensity shifts as separate steps. | **Cited**, [ar5iv of arXiv:1502.03808](https://ar5iv.arxiv.org/html/1502.03808) §1.2 |

**Our reading, and a better target for one rule.** The brief departs from Gargantua on purpose in one respect: it keeps Doppler **beaming as intensity only**. That matches two other real images better than Gargantua: Luminet's 1979 bolometric (black-and-white) image, "the first computer simulation of a black hole accretion disk", where one side is far brighter, and NASA Goddard's 2019 visualisation, where "the disk looks brighter on the left than it does on the right" (**Cited**, Luminet blog 3/6; NASA SVS 13326). The benchmark stays Gargantua for the **shape** (B1 to B3); Luminet 1979 and NASA 2019 are the reference for the **brightness asymmetry**. Both are Schwarzschild (non-spinning), which matches the catalog's maths row; Gargantua's 0.6 spin barely changes the silhouette at this inclination (**unconfirmed**: step 1 checks against the paper's §4 figures, which the reader could not reach today because the ar5iv text stops in §3.4.1).

**Step-1 check of §1 (2026-12-01, orch-sci-fi).** Each source re-read today unless said otherwise.
- **Correction, licence.** The article's text is CC BY 3.0 (**Cited**, IOP data page: "Content from this work may be used under the terms of the Creative Commons Attribution 3.0 licence"), but the film images are not: the captions of Figures 4, 13 and 16 read "TM & ©Warner Bros. Entertainment Inc." and "may be used under the terms of the Creative Commons Attribution-NonCommercial-NoDerivs 3.0 (CC BY-NC-ND 3.0) license" (**Cited**, [ar5iv full text](https://ar5iv.labs.arxiv.org/html/1502.03808), figure captions). So the Gargantua stills are reference only: never traced, never shipped.
- **Which figure is the film's disk.** Figure 16, "a variant of the accretion disk seen in Interstellar", is Figure 15a (the a/M = 0.6 disk) with lens flare added (**Cited**, same). This closes the "figure number unconfirmed" of §2 row 7.
- **The film's camera is almost in the disk plane.** Figures 13 to 16 use r_c = 74.1 M and θ_c = 1.511 rad, the camera "slightly above the disk plane" (**Cited**, same). **Computed:** θ_c = 1.511 rad = 86.57° from the spin axis, so the benchmark is seen at i ≈ 86.6°, 3.4° above the plane, not at the brief's 78°. This matters for §4 and §11.4: the razor-thin band across the shadow (B1) is the look of i ≈ 85° to 87°.
- **B5 holds:** Nolan and Franklin "slowed the spin to a/M=0.6" for visual reasons; the fully realistic fast-spin disk was "exceedingly lopsided, with the hole's shadow barely discernible" (**Cited**, ar5iv §1). The paper does not describe the a/M = 0.6 shadow outline; it says only that the receding side bulges and the approaching side "squeezes inward and flattens", most at a/M = 0.999 (**Cited**). "0.6 barely changes the silhouette" stays **Our reading** (a D-shaped flattening at 0.6 is small; the paper gives no number).
- **B1, B2, B4 sources re-read:** DNEG "thin accretion discs get warped into rainbows of fire that stretch over and under the black hole" (**Cited**, DNEG page, today); Luminet "spreading above, below and in front of Gargantua's silhouette", "a highly deformed picture of the bottom of the disk", "the right shape but not the right lopsidedness" (**Cited**, Luminet blog 3/6, today). The EHT FAQ returned HTTP 403 today (page and `faq.md`); its "razor-thin" and "Doppler effect is switched off" quotes stay as read on 2026-11-28, not re-checked.
- **B3 re-read:** Johnson et al.: subrings "becoming exponentially narrower but weaker with increasing orbit number" (**Cited**, abstract). The abstract gives no demagnification number; the e^(−π) per half-turn of §4 stays **Computed** (Bozza's log law).
- **NASA 2019 re-read:** "Viewed from the side, the disk looks brighter on the left than it does on the right", knots "constantly form and dissipate", shear "producing light and dark lanes", rings "grow progressively fainter and thinner", "mass invariant", and the asymmetry "disappears when we see the disk exactly face on" (**Cited**, SVS 13326, today). Credit line: "NASA's Goddard Space Flight Center/Jeremy Schnittman".

**Why not the EHT images.** M87* is "an asymmetric bright emission ring with a diameter of 42±3 micro-as" around a central depression with "a flux ratio ~10:1", mass (6.5±0.7) × 10⁹ solar masses, at 1.3 mm; the asymmetry "can be explained in terms of relativistic beaming" (**Cited**, [EHT paper I, arXiv:1906.11238](https://arxiv.org/abs/1906.11238)). Sgr A* is "a bright, thick ring with a diameter of 51.8 ± 2.3 µas" with "modest azimuthal brightness asymmetry", and models disfavour inclinations above 50° (**Cited**, [arXiv:2311.08680](https://arxiv.org/abs/2311.08680)). Both are thick, blurred, near face-on rings: they prove the physics (ring, shadow, beaming) but do not show the disk-over-the-top look. They are the reference for the **Einstein-ring signature** only (§7).

## 2. Reference photos

No image bytes were saved (the lead's instruction of 2026-11-28: list URLs and the PC fetches them). Drive `references` folder: [chrono_event_horizon/references](https://drive.google.com/drive/folders/1aTiO6BvDOC-C2-48axGSlQ0ZkDhUo4cF), holding `SOURCES.md`.

| # | What it shows | Direct image URL where known | Source page |
|---|---|---|---|
| 1 | EHT M87* 2019: asymmetric ring, bright side at the bottom, dark centre | https://cdn.eso.org/images/large/eso1907a.jpg | https://eso.org/public/images/eso1907a |
| 2 | EHT Sgr A* 2022: thick ring with three bright knots | https://cdn.eso.org/images/large/eso2208-eht-mwa.jpg (pattern of #1; PC to confirm) | https://www.eso.org/public/images/eso2208-eht-mwa/ |
| 3 | Luminet 1979: the first simulated image, bolometric, strong one-sided beaming, disk over and under the shadow (CC BY-SA 4.0) | https://upload.wikimedia.org/wikipedia/commons/2/26/BH-JPL-A%26A1979.jpg | https://commons.wikimedia.org/wiki/File:BH-JPL-A%26A1979.jpg |
| 4 | NASA Goddard 2019, first frame of the 360° movie (thin disk, beaming, photon ring) | https://svs.gsfc.nasa.gov/vis/a010000/a013300/a013326/BH_Accretion_Disk_Sim_360_4k_Prores.00001_print.jpg | https://svs.gsfc.nasa.gov/13326/ |
| 5 | NASA Goddard 2019 annotated still ("highlights and explains various aspects") | page only | https://svs.gsfc.nasa.gov/13326/ |
| 6 | NASA Goddard 2019 edge-on loop and the photon-ring zoom GIFs | page only | https://svs.gsfc.nasa.gov/13326/ |
| 7 | Gargantua's disk as used in the film (paper §4 figures, CC BY 3.0) | page only; figure number unconfirmed | https://iopscience.iop.org/article/10.1088/0264-9381/32/6/065001 |
| 8 | Gargantua seen from slightly above the disk plane (film still; reference only, not for reuse) | page only, second figure | https://blogs.futura-sciences.com/e-luminet/2016/01/10/warped-science-interstellar-36-accretion-disk-tidal-stress/ |
| 9 | Marck 1996 colour simulation with Doppler and gravitational shifts (to show what the dash does **not** do: hue shifts) | page only, fourth figure | same Luminet page |
| 10 | Riazuelo's lensed star field (for the star-field idea in §5) | page only, first figure | same Luminet page |
| 11 | Flamm's paraboloid plot (for the G funnel) | page only | https://en.wikipedia.org/wiki/Schwarzschild_metric |
| 12 | DNEG movies of lensed star fields and critical curves | page only | https://www.dneg.com/news/gravitational-lensing-by-spinning-black-holes |

**Fetched 2026-12-01.** The full set is now on the external drive at `D:\FH6\dashes\chrono_event_horizon\references\` with its own `SOURCES.md` (file, URL, licence, what it shows, SHA-256): rows 1 to 3 copied from Drive, plus row 4 (NASA first frame, 1024², the pre-research's 403 is gone), row 5 (`BH_labeled.jpg`, 3851×2166, the annotated still), row 6 (`BH_optics_explained.jpg`, 1920×1305, the ray diagram), row 10 (Riazuelo's lensed LMC, CC BY-SA 2.5, 1280 px copy; the 2560 px original hit HTTP 429 three times) and row 11 (Flamm's paraboloid, CC BY-SA 3.0, 1920 px render of the SVG). Rows 7, 8, 9 and 12 are film stills, DNEG video or unlicensed: recorded by URL only (row 7: Figure 15a and 16, CC BY-NC-ND 3.0, Warner Bros). Commons holds Luminet 1979 at 700×346 only (CC BY-SA 4.0, Jean-Pierre Luminet; checked on the Commons API). These are not yet on Drive: the coordinator copies them if wanted.

**What the NASA annotated still adds (Our reading, from ref_05 at 1:1).** At its near edge-on view the underside image is a broad lower arc of the same brightness family as the far-side arch, separated from the near-side band by a black gap; the photon ring is a 1 to 2 px line inside the shadow edge on both halves; and the brighter (approaching) side shows as a brighter left half of both arch and band, carried mostly by brightness (NASA's orange-to-yellow ramp is its own colour map; the dash uses the palette primary lifted to white instead). This is the composition to copy, mirrored to the dash's palette.

## 3. How the real thing behaves, with motion notes

The benchmark is a film shot and a family of simulations, not a car display, so most car states have no source; those rows are **Our reading**, grounded in the physics.

| State | What the real thing does | What the dash does |
|---|---|---|
| Start-up | No real start-up. NASA's movie orbits the camera; the disk is always there. | Brief: the shadow is live from frame 1 and the disk assembles in 6 angular sectors (Sci-Fi sector boot, ≤ 1 s, skippable). |
| Idle | The disk turns continuously; "Bright knots constantly form and dissipate", and differential rotation "stretches and shears the bright knots, producing light and dark lanes" (**Cited**, NASA SVS 13326). | Parked means frozen: the shear texture advects with distance travelled (§5), so idle is still. The family rule (idle visually still) wins over the real disk's constant motion. |
| Cruise | Inner annuli orbit faster than outer ones. | Texture advection per annulus at Ω(r) ∝ r^(−3/2) (Kepler, **Computed** below), scaled by speed: the inner edge laps the outer 7.9 times faster. |
| Pull to the limiter | No equivalent. | Mass is rpm: the shadow and lensing scale 0.8 → 1.15 while the lit arc grows clockwise from 7 o'clock. |
| Limiter | No equivalent. | Steady full Einstein ring in shift colour; only the curved 15-pod strip strobes (10 Hz, 50% duty; 2 Hz breath in gentle mode). |
| Gear change | Matter inside the innermost stable orbit cannot orbit: "stable circular orbit with r > 3rs" only (**Cited**, Wikipedia, Schwarzschild metric). | See §7: a knot plunges from the inner edge through the photon ring (recommended), or the brief's one-sector step-back. |
| Braking | None. | Felt G moves the test particle up the funnel (§5). |
| Drift / lateral G | Viewing angle changes which side approaches (NASA SVS: the asymmetry "disappears when we see the disk exactly face on"). | Yaw-rate sign picks the bright side; β tilts the funnel. The disk inclination stays fixed (78°): the board must not tilt the hole with G, or the shape stops reading. |
| Reverse / neutral | None. | Gear glyph R / N in the shadow; disk advection runs backwards in reverse (distance falls or the integrated speed is signed by gear). |
| Shut-down / stale | None. | The host hides the dash (AGENTS.md directive 9). |

**Our reading on timing.** The only real motion is shear: knots smear into arcs. Springs: the mass scale on a critical spring (no overshoot: a shadow that bounces reads as a bug); the bright-side swap as a 400 ms crossfade, never a flip.

## 4. The maths and physics

**Model (catalog row, Sci-Fi table): light bending round a Schwarzschild black hole.** All lengths in units of the Schwarzschild radius r_s = 2GM/c² (**Cited**, [Wikipedia, Schwarzschild metric](https://en.wikipedia.org/wiki/Schwarzschild_metric)). Photon orbit equation (u = 1/r): (du/dφ)² = 1/b² − u²(1 − u). The photon sphere is at r = 1.5 r_s (**Cited**, [Wikipedia, Photon sphere](https://en.wikipedia.org/wiki/Photon_sphere)); stable circular orbits need r > 3 r_s, the disk's inner edge (ISCO) (**Cited**, Schwarzschild metric page; also `docs/specs/optics.md` §12.1).

**Computed, the shadow edge.** A photon grazing the photon sphere has b = r/√(1 − r_s/r) at r = 1.5: b_c = 1.5/√(1/3) = (3√3/2) r_s = √27/2 r_s = **2.598076 r_s**, so the shadow is √3 = 1.732051 times the photon sphere. Matches the catalog.

**Computed, the deflection table α(b).** α(b) = 2∫₀^{u₀} du / √(1/b² − u²(1 − u)) − π, with u₀ the largest root of 1/b² = u²(1 − u), integrated with the substitution u = u₀(1 − t²) to remove the endpoint singularity.

| b / r_s | 100 | 50 | 20 | 10 | 5 | 3 | 2.7 | 2.6 |
|---|---|---|---|---|---|---|---|---|
| α (rad) | **0.020300** (0.02029997) | 0.041223 | 0.108104 | 0.236136 | 0.590396 | 1.719388 | 2.919396 | 6.810372 |
| weak field 2r_s/b | 0.020000 | 0.040000 | 0.100000 | 0.200000 | 0.400000 | 0.666667 | | |

- The catalog's α = 0.020300 rad at b = 100 r_s **checks** (the third-order series 2/b + 15π/(16b²) + 16/(3b³) gives 0.020300 too). **No correction to the maths row.**
- **Strong field (Cited form, Computed constant).** Bozza (2002) proves "the deflection angle always diverges logarithmically" at the minimum impact parameter ([arXiv:gr-qc/0208075](https://arxiv.org/abs/gr-qc/0208075)). Fitting the exact table: α + ln(b/b_c − 1) → −0.39985, −0.40019, −0.40023 at b/b_c − 1 = 10⁻⁴, 10⁻⁵, 10⁻⁶, so α ≈ −ln(b/b_c − 1) − 0.4002 near the edge. Each extra half-turn (Δα = π) therefore shrinks b − b_c by e^(−π) = 0.0432: that is why the photon ring is a 1 px line. Check from the table: α = π at b = 2.678479 and α = 3π at 2.598217, ratio of (b − b_c) 0.00175 against e^(−2π) = 0.00187 (still converging).
- **"Mass is rpm" is a zoom, and the paper says so.** The geometry has no scale but M, so one α(b/r_s) table serves every mass; NASA's visualisation is described as "mass invariant" (**Cited**, SVS 13326).

**Computed, where the disk images land (the numbers the board and the tests need).** Observer at infinity, disk inclination i from face-on. A screen point at polar angle a (0 = right, 90° = up) sees the disk point at angle ψ from the line of sight with tan ψ = −cot i / sin a; the primary image solves sweep(b, r) = ψ, the secondary ψ + π, on either orbit branch.

| Disk radius | Image | i = 78° | i = 80.05° |
|---|---|---|---|
| 3 r_s (ISCO) | right, primary | 3.466 | 3.466 |
| | top (far side, over the shadow), primary | 3.354 | 3.334 |
| | bottom (near side, in front), primary | 0.625 | 0.519 |
| | top, secondary (thin ring) | 2.634 | 2.632 |
| | bottom, secondary | 3.135 | 3.153 |
| 12 r_s | right, primary | 12.490 | 12.490 |
| | top, primary | 6.753 | 6.551 |
| | bottom, primary | 2.496 | 2.073 |
| | top / bottom, secondary | 2.677 / 4.830 | 2.674 / 4.956 |

(all b in r_s). Beloborodov's closed form 1 − cos α = (1 − cos ψ)(1 − r_s/r) ([arXiv:astro-ph/0201117](https://arxiv.org/abs/astro-ph/0201117)) is within 0.06% at the sides and front but **3.8% to 8.0% too high for the far-side arch** (b 3.483 vs 3.354 at ISCO, 7.293 vs 6.753 at 12 r_s). Our reading: the arch needs the exact table, so build a second, 2D table b(r, ψ) at load from the same integral (both branches), not the closed form.

**Computed, pixels.** Reading the brief's "230 px shadow" as the diameter at mass scale m = 1: r_s = 115 / 2.598076 = 44.26 px. With the disk's outer edge pinned at 550 px half-width (the 1100 px ellipse):

| m | r_s (px) | shadow Ø | ISCO half-width | outer edge r | top of far-side arch | thin ring at top |
|---|---|---|---|---|---|---|
| 0.80 | 35.4 | 184 | 123 | 15.04 r_s | 272 px | 93 to 95 px |
| 1.00 | 44.3 | 230 | 153 | 11.94 r_s | 298 px | 117 to 118 px |
| 1.15 | 50.9 | 264 | 176 | 10.32 r_s | 316 px | 134 to 136 px |

At m = 1 the outer-edge primary image runs (550, 0), (303, 175), (153, 265), (0, 298) over the top and (179, −104), (63, −109), (0, −110) in front; the ISCO edge (153, 0), (75, 129), (0, 148) over the top and (0, −28) in front.

- **Correction to the brief (not the maths row): 78° and 1100 × 190 disagree.** cos 78° × 1100 = 229 px, and lensing makes the near edge 220 px tall; a 190 px ellipse is i = arccos(190/1100) = **80.05°**. Pick one: 1100 × 220 at 78°, or keep 190 and say 80°. The catalog brief needs this fixed.
- **The arch is broad, not thin.** At 78° the far side's primary image fills 148 to 298 px above centre, a 150 px band, taller than the disk ellipse. The thin arcs are the secondary images (top 117 px, 2 px outside the 115 px shadow; bottom 139 to 214 px). The brief's "thin second arc" over the shadow is physically the n = 1 ring; the big Gargantua arch is the primary far side. The board should draw both (§9).
- **The near side crosses the gear.** The front band runs from 28 to 110 px below centre, over the lower half of a cap-200 numeral centred in the shadow.
- **"Einstein radius" is the wrong word for the scale.** An Einstein radius goes as √M; the shadow goes as M. If the shadow scales 0.8 to 1.15, an Einstein radius would scale 0.894 to 1.072; if the Einstein radius scaled 0.8 to 1.15, the mass would scale 0.64 to 1.32. Our reading: say "shadow radius (mass scale m) 0.8 to 1.15", since the shadow is what the eye measures.

**Computed, Doppler beaming (intensity only).** Circular Keplerian orbit, Ω = √(0.5/r³) in c/r_s; redshift g = √(1 − 1.5/r) / (1 ∓ Ω b sin i) for the approaching and receding sides (the standard thin-disk form; **unconfirmed** against Luminet 1979's equation, step 1 checks). With `docs/specs/optics.md` §12.1's law (D^(3−α)) already tested in the repo:

| r | local orbital speed | g approaching | g receding | I ratio g³ | g⁴ |
|---|---|---|---|---|---|
| 3 r_s | 0.500 c | 1.3128 | 0.4839 | 19.97 | 54.18 |
| 6 r_s | 0.316 c | 1.2461 | 0.6636 | 6.62 | 12.43 |
| 12 r_s | 0.213 c | 1.1808 | 0.7745 | 3.54 | 5.40 |

The brief's "receding side 60%" is a strong compression of a 5:1 to 54:1 effect. Recommended MODEL: brightness ∝ (g / g_app)^p with p = 0.512, which gives exactly 60% at the ISCO (ln 0.6 / ln(0.4839/1.3128)) and keeps the right shape with radius; labelled `MODEL` on the dash. Hue never changes (red stays reserved; Marck's blue-to-red disk is the thing not to do).

**Computed, the disk's own light (for §5).** Radiative efficiency at the ISCO η = 1 − √(8/9) = 0.0572 (binding energy of the last stable orbit; **unconfirmed** source, step 1 cites a textbook). Newtonian thin-disk flux F ∝ r⁻³(1 − √(3/r)) peaks at r = (3.5/3)² × 3 = **4.083 r_s** (MODEL, Newtonian; superseded: the Page-Thorne peak is 4.776 r_s, §4 step-1 check). Luminet: "The maximum brilliance comes from the inner regions close to the horizon" (**Cited**, blog 3/6).

**Computed, Flamm's paraboloid (the G funnel).** w = 2√(r_s(r − r_s)) (**Cited**, Schwarzschild metric page): w(1.5) = 1.4142, w(2) = 2, w(3) = 2.8284, w(5) = 4 r_s; slope dw/dr = √(r_s/(r − r_s)) = 1 at r = 2, 0.5 at r = 5. The same page warns it "should not be confused with a gravity well": no particle's worldline lies on it. The test particle on the funnel is therefore a **MODEL** read-out, not physics.

**Tests the dash can assert (no GPU).** b_c = 2.598076; α(100) = 0.020300 and α(10) = 0.236136, α(5) = 0.590396, α(3) = 1.719388; α + ln(b/b_c − 1) within 0.001 of −0.4002 at b/b_c − 1 = 10⁻⁵; table lookups at m = 0.8 and 1.15 equal the m = 1 table scaled; at 78° the far-side ISCO image at 3.354 and the 12 r_s image at 6.753 r_s (±0.5%); the 60% receding brightness at the ISCO; flux peak at 4.776 r_s (Page-Thorne; 4.083 is the Newtonian MODEL); w(2) = 2, w(5) = 4.

**Checked against the EHT (Computed).** θ_g = GM/(Dc²) for M = 6.5 × 10⁹ M☉ (Cited) and D = 16.8 Mpc (**unconfirmed**, the paper's value) is 3.82 µas; the Schwarzschild shadow 2√27 θ_g = 39.7 µas, against the measured ring of 42 ± 3 µas: the ring sits just outside the shadow edge, as the photon ring should.

**Step-1 check of §4 (2026-12-01, orch-sci-fi).** Re-run with a fresh, independent solver (pure Python 3 in WSL, 96- and 200-node Gauss-Legendre with the u = u₀(1 − t²) substitution, bisection on the monotone direct-then-turning path; scratch script, not in the repo) and checked by a 200,000-step midpoint integral.
- **The image table reproduces** to 4 significant figures: ISCO at 78° top 3.3538, bottom 0.6249, right 3.4661, top secondary 2.6336, bottom secondary 3.1355; 12 r_s top 6.7526, bottom 2.4961 (**Computed**). The midpoint check gives sweep 11.99999° at b = 0.62488, r = 3: the near-side value is right.
- **Doppler g is now Cited.** For a Schwarzschild thin disk, 1 + z = √((1 − 2/r_o*)/(1 − 3/r_e*)) (1 − b* r_e*^(−3/2) sin i sin α), r* = r/M ([arXiv:2210.02164](https://arxiv.org/html/2210.02164) eq. 40, following Luminet 1979). **Computed:** with r_o → ∞ and r_s units (r* = 2r, b* = 2b) this is exactly §4's g = √(1 − 1.5/r) / (1 ∓ Ω b sin i), Ω = √(0.5/r³). The same paper: bolometric flux goes as (1 + z)^(−4) (Luminet), so the "g⁴" column is the 1979 image's law.
- **Disk flux, now Cited, and a correction.** Page-Thorne for Schwarzschild: F = (3Ṁ/8πM²) · 1/((r* − 3) r*^(5/2)) · [√r* − √6 + (√3/2) ln(((√6 − √3)(√r* + √3)) / ((√6 + √3)(√r* − √3)))] (**Cited**, arXiv:2210.02164 eq. 35). **Computed:** a direct Page-Thorne integral (−Ω′/(E − ΩL)² ∫(E − ΩL)L′ dr) has a constant ratio 1.5000 to this form at r* = 7 to 40, so the √3/2 coefficient is right. Its peak is at r* = 9.551, **r = 4.776 r_s**, not the Newtonian 4.083 r_s: **use 4.776 r_s** for the radial brightness (Newtonian kept only as a cheap fallback).
- **Efficiency η = 5.72% is Cited:** E_ISCO = 0.942809 and η = 1 − E_ISCO = 5.72% in the Schwarzschild limit ([arXiv:2606.30195](https://arxiv.org/pdf/2606.30195), via search snippet); 0.942809 = √(8/9) (**Computed**).
- **M87 distance Cited:** D = 16.8 (+0.8, −0.7) Mpc and θ_g = GM/(Dc²) = 3.8 ± 0.4 µas (EHT paper VI, [arXiv:1906.11243](https://arxiv.org/abs/1906.11243), via search result). Paper I's abstract does not give the distance (**Cited**, re-read). The 3.82 µas and 39.7 µas of §4 stand.
- **Beloborodov's validity Cited:** "applies at R≥2r_g only", error 1% at R = 3 r_g, with r_g = 2GM/c² (**Cited**, abstract, re-read). Our 3.8% to 8.0% error on the far-side arch is consistent: that is ψ > π/2 at large r, where the closed form degrades. Keep the exact table.
- **The prebuilt lensing LUT is 0.3% to 3% off** (sampled at 1:1 from the 16-bit master, nearest texel): r = 3, ψ = 168°: 3.363 (exact 3.354); r = 12, 168°: 6.783 (6.753); r = 3, ψ = 12°: 0.643 (0.625, +2.9%); r = 12, 12°: 2.559 (2.496, +2.5%); r = 3 and 12 at 90°: 3.484, 12.497 (3.466, 12.490). Its G channel stores the secondary as b(sweep = 2π − ψ) (G at ψ = 12° is 2.634, our top secondary). At m = 1.15 the error is up to 3 px on the near band. See §11.5.
- **Ringdown constants, for §7 idea C, now Cited:** the dominant Schwarzschild mode (l = 2, n = 0) is Mω = 0.3737 − 0.0890i ([arXiv:1801.07064](https://arxiv.org/pdf/1801.07064), via search snippet). **Computed:** period 16.81 M, e-fold time 11.24 M, amplitude ×0.224 per cycle (exp(−2π·0.0890/0.3737)), so a two-cycle ringdown reads 1 → 0.22 → 0.05: the second cycle is barely visible, which argues for A (the plunge) over C.

## 5. Telemetry mapping

"Long-verified" = verified against the golden packets. "Decoded, check C" = decoded on main 60c99c9, offset confirmed at check C at the PC.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Gear glyph in the shadow | `gear` | long-verified | R / N / 1 to 10; above 10 as digits |
| Speed (Saira, cap 100) | `speed`, unit | long-verified | tabular digits, hysteresis 0.5 unit |
| Lit arc of the disk (rank 3) | `rpm`, `idle_rpm`, `max_rpm`, shift rpm | long-verified | f = (rpm − idle)/(shift − idle), clockwise from 7 o'clock |
| Mass scale m (shadow, lensing, arch) | `rpm` | long-verified | m = 0.8 + 0.35 f, critical spring; r_s px = 44.26 m |
| 15-pod curved strip (rank 1) | `shift_fraction` | long-verified | outside-in fill; per-car, per-gear thresholds |
| Einstein-ring closure | `rpm` ≥ shift rpm | long-verified | lensed arc and photon ring complete, steady, shift colour |
| Bright (approaching) side | `angular_velocity_y` sign | decoded, check C | hysteresis ±0.05 rad/s, 400 ms crossfade; fallback: sign of `g_lat` (long-verified, a_lat = v·r in a steady turn) |
| Disk shear advection | `distance_traveled` | decoded, check C | phase += Δd × k(r), k ∝ Ω(r)/Ω(3); fallback: ∫ speed_ms dt from `timestamp` (long-verified; also covers sessions where the game's distance does not advance, unconfirmed) |
| Disk luminosity (overall gain) | `power` | long-verified | L = clamp(P / P_session_max), floor 0.35 so idle is visible; MODEL (accretion power) |
| Test particle on the funnel | `g_lat`, `g_long` (felt = −a) | long-verified | radius on w(r) from \|G\|, azimuth from the G vector, 500 ms trail |
| Light azimuth | felt G | long-verified | light spring |
| Funnel tilt by β (event) | rear `tire_slip_angle_rl/rr` | decoded, check C | mean of rears, event above 6°; fallback β = atan2(v_x, v_z) (long-verified velocity) |
| Photon ring 1 → 2 px | `boost` | long-verified | 0 to 1 bar maps 1 to 2 px |
| Plunging knot (gear change, §7) | `gear` change, `rpm` drop | long-verified | event only |

**What the game cannot send.** The benchmark is a film shot, so the dropped parts are the parts of Gargantua and the simulations that no field of the 88 drives.

1. **The lensed star field** behind Gargantua (and Riazuelo's lensed sky). There is no sky in the packet. **Replacement (recommended): a sparse star field lensed by the same α table, drifting with distance travelled**, so the hole visibly bends a sky that moves only when the car does (60 to 90 points, alpha ≤ 15%, nothing inside the shadow). Second idea: the stars are the **last lap's speed trace** wrapped round the sky (decoded `best_lap`/`last_lap` timing gates the sweep), rejected for rank creep.
2. **The hole's spin and the D-shaped Kerr shadow** (B5). No field is an angular momentum, and the maths row is Schwarzschild. **Replacement (recommended): the disk's rotation sense from yaw rate** (above), which is the one thing spin changes that a viewer reads. Second idea: throttle as frame-dragging, swirling the inner-edge texture faster (MODEL), not recommended because it fights the frozen-when-parked rule.
3. **The disk's temperature and colour** (Marck's colours, Luminet's "hottest" inner rings). **Replacement (recommended): engine power is the accretion luminosity**, and the radial brightness follows F(r) with its peak at 4.776 r_s (Page-Thorne, §4 step-1 check), all in palette primary. Second idea: tyre temperatures (decoded, check C) as a hot spot that orbits at the ISCO when a tyre leaves its window, MODEL, event only.
4. **The jet and the EHT's knots** (M87*'s jet; Sgr A*'s three bright knots). **Replacement (recommended): surface rumble and rumble strips (decoded, check C) as short-lived bright knots** born in the disk that then shear into arcs, as NASA describes. Second idea: boost as a faint polar jet, rejected (a large glowing area breaks the flash and lit-area rules).

## 6. Edge cases

- **max_rpm 0 or tiny:** `Signals` clamps max to 1; f = 0, m = 0.8, no strip, no ring; the hole still draws (the shadow is not telemetry).
- **Idle near max:** f's denominator is shift − idle; guard ≥ 200 rpm, else use rpm/max.
- **12,000+ rpm and diesels (4,500):** f is a fraction, so the disk and mass scale span the same range; pods follow per-car shift.
- **EVs:** single gear, idle 0: f = rpm/shift; the plunge event never fires on a gear change, so it fires on nothing (no fake shifts).
- **Reverse:** glyph R, advection runs backward. **Neutral:** N, mass scale still follows rpm (blipping in neutral visibly swells the hole).
- **Gear above 10:** digits fit the 230 px shadow at m = 0.8 (184 px): check two-digit width at cap 200 on the board.
- **mph / km/h, hp / kW:** only speed digits change; power is normalised, so units never matter.
- **Limiter bounce (~50 rpm a frame):** ring closure with hysteresis (close at shift, open at shift − 150 rpm); m on its spring so the shadow does not throb.
- **Crashes and spikes (huge G):** the particle clamps at the funnel rim (2.5 g) and the trail shortens; β event capped.
- **Airborne:** G near zero puts the particle at the rim (weightless reads right); advection continues with speed.
- **Stale or paused stream:** the host hides the dash.
- **Palette extremes:** Doppler lifts primary toward white, so a white or very light primary loses the cue: then the receding side falls to 60% and the approaching side holds at 100% with no lift. A red primary hands structural roles to accent (red stays reserved).
- **Font swap:** gear and speed from the user's font; the shadow pad keeps 7:1 whatever the glyph.
- **Cockpit only:** no hood variant.
- **Reduced-flash mode:** strip breathes at 2 Hz; the Einstein ring is steady anyway; the plunge knot keeps its 150 ms.
- **Colour-only cues and colour vision:** the bright side is a luminance difference, not a hue, so it survives every colour-vision view; the ring closure changes geometry (an arc becomes a full ring), not only colour.
- **0% scrim:** the shadow is transparent on this overlay; only the feathered pad (alpha up to 140 × (1 − scrim)) makes it read, and it must hold the gear at 7:1 (blur gate).

## 7. Signature moments

**Limiter / shift.**
- A (brief, recommended): at shift the lensed arc and photon ring close into a full Einstein ring, steady in shift colour, while only the curved strip strobes at 10 Hz, 50% duty (2 Hz breath in gentle mode). Grounded in the EHT images: a complete ring around a dark centre is what a real black hole looks like (Cited, EHT papers).
- B: the ring is drawn as three nested subrings with spacing exaggerated from e^(−π) (MODEL: at true scale subring 2 sits 0.2 px from the edge), lighting one per 2% over shift. Richer, but it competes with the strip.
- C: the far-side arch thickens toward the shift as m approaches 1.15 (316 px top) and the disk's inner edge brightens to white. No new element, but weaker at a glance.

**Gear change.**
- A (recommended): **the plunge.** Matter cannot orbit inside 3 r_s (Cited). On each upshift one bright knot leaves the disk's inner edge, spirals once through the photon ring and vanishes into the shadow over 150 ms on the fast spring, while m falls with the rpm. It reads as the hole swallowing the old gear.
- B (brief): the shear texture steps back one sector on the fast spring as rpm falls. Subtle; good as a companion to A.
- C: photon-ring ringdown, a damped brightness oscillation of the ring for two cycles, after the way a disturbed black hole rings down (quasi-normal modes; constants **unconfirmed**, step 1 cites a review before using them).

## 8. What it needs from the 4K library

From PR #18 (`origin/claude/project-thread-ib67x9`, `PREBUILD.md` and `kits.rs`, `assets/clusters/chrono_event_horizon/prebuild/manifest.json`): one item.
- Texture `accretion_shear_filaments` (ComfyUI, SDXL, seed 190001, 4096², seamless, greyscale): the disk's material grain, wrapped polar onto the disk and tinted by the dash. The manifest's note: "Only the disk's material grain; the black-hole optics are the dash's maths." No runtime copy: the dash's recipe downsizes it.

Shared parts: `star_field_tile` (Gt3RsApogee kit, seed 200003) is a reflection environment, not usable for idea 5.1 because the lensed stars must be points the α table moves. MSDF atlases for Saira and Saira Condensed exist in `assets/fonts/`. The Phase 6 `assets/scifi/plate_accretion_disk.png` is a 2048 px SDXL picture of a whole black hole with an orange lensing arc: it draws the figure (forbidden: noise never draws the figure), it is not 4K and its hue is fixed, so it must not be used.

The shadow, lensing tables, photon ring, Doppler and funnel are analytic. Building b(r, ψ) at load is a few hundred thousand integrals; if that proves too slow on the PC, a precomputed table is the fallback:

LIBRARY GAP: `schwarzschild_image_table`, a 16-bit linear look-up of the primary and secondary image impact parameter b/r_s over disk radius 3 to 16 r_s and ψ 0 to 2π (about 512 × 512 × 2 channels), layout-independent because the geometry is scale-free; for the far-side arch where the closed form is 8% off; asset-forge `prebuild` computed map (CPU, exact, like the liquid-metal tables), tested against §4's values.

LIBRARY GAP: a flow map for `accretion_shear_filaments` (4096², RG, tangential flow with Keplerian shear Ω ∝ r^(−3/2) baked in polar form) so the grain shears like NASA's lanes instead of rotating rigidly; asset-forge computed map (CPU), not SDXL. Optional if the dash advects per annulus in code.

## 9. Departures and open questions for the board

1. **Inclination vs ellipse (§4):** 78° gives 1100 × 220; 1100 × 190 is 80°. The board picks one; the catalog brief gets fixed.
2. **The arch:** draw the far side's primary image as the broad Gargantua arch (148 to 298 px above centre) plus the thin n = 1 ring, or keep the brief's single thin arc. Recommended: both, the arch at the disk's brightness, the ring at 1 px. Without the arch it reads as Saturn, not Gargantua.
3. **Envelope height:** the arch top reaches 298 px (m = 1) to 316 px (m = 1.15) above centre; the cockpit envelope gives 320 px above the anchor. The strip "along the lensed arc" would sit outside it. Options: centre the hole about 60 px below the anchor, or cap the outer edge so the arch stays under about 260 px, or run the strip along the near-side band below.
4. **The lensing pass:** the brief's 1200 × 520 pass is 260 px tall each side; the arch needs about 640 px. Re-size the pass or clip the arch.
5. **Gear vs the front band:** the near side crosses 28 to 110 px below centre, through the numeral. Options: raise the gear in the shadow, let the band pass behind the dimming pad, or fade the band across the gear's box. Rank 1 legibility decides.
6. **Doppler exponent:** p = 0.512 for the brief's 60%, labelled MODEL; or show the true g³ with a floor. The visual review decides on the benchmark's look.
7. **The particle is a MODEL:** Flamm's surface is a picture of space, not a well (Cited); the funnel's label should say G, not "orbit".
8. **Sibling:** `GeodesicWell` (Apple Vision) also draws a gravity well and an "event-horizon ring". The funnel here must stay small (rank 4) and the hole's arch must lead, so the two cannot be mistaken at thumbnail size.
9. **The idle rule vs the real disk:** a real disk never stops; the dash freezes when parked (brief). Kept, and listed as a departure.

## 10. Sources

Papers: James, von Tunzelmann, Franklin, Thorne 2015, [IOP](https://iopscience.iop.org/article/10.1088/0264-9381/32/6/065001), [supplementary data and licence](https://iopscience.iop.org/article/10.1088/0264-9381/32/6/065001/data), [ar5iv](https://ar5iv.arxiv.org/html/1502.03808); EHT Collaboration 2019, [arXiv:1906.11238](https://arxiv.org/abs/1906.11238); EHT Collaboration 2022, [arXiv:2311.08680](https://arxiv.org/abs/2311.08680); Johnson et al. 2020, [arXiv:1907.04329](https://arxiv.org/abs/1907.04329); Bozza 2002, [arXiv:gr-qc/0208075](https://arxiv.org/abs/gr-qc/0208075); Beloborodov 2002, [arXiv:astro-ph/0201117](https://arxiv.org/abs/astro-ph/0201117) (equation from the search result title; step 1 reads the paper); Luminet 1979, A&A 75, 228, [ADS](https://ui.adsabs.harvard.edu/abs/1979A&A....75..228L/abstract).

Makers and agencies: [DNEG news page](https://www.dneg.com/news/gravitational-lensing-by-spinning-black-holes); [EHT FAQ on Interstellar](https://eventhorizontelescope.org/faq/how-realistic-are-movie-depictions-black-holes-eg-interstellar); [NASA SVS 13326](https://svs.gsfc.nasa.gov/13326/) and [its API record](https://svs.gsfc.nasa.gov/api/13326); [ESO eso1907a](https://eso.org/public/images/eso1907a); [ESO eso2208-eht-mwa](https://www.eso.org/public/images/eso2208-eht-mwa/).

Added 2026-12-01: [arXiv:2210.02164](https://arxiv.org/html/2210.02164) (redshift eq. 40, Page-Thorne flux eq. 35, after Luminet 1979); EHT paper VI, [arXiv:1906.11243](https://arxiv.org/abs/1906.11243) (distance, θ_g); [arXiv:1801.07064](https://arxiv.org/pdf/1801.07064) (Schwarzschild QNM); [arXiv:2606.30195](https://arxiv.org/pdf/2606.30195) (E_ISCO, η); [ar5iv full text of James et al.](https://ar5iv.labs.arxiv.org/html/1502.03808) (θ_c, Figure 16, figure licences); NASA SVS stills `BH_labeled.jpg` and `BH_optics_explained.jpg`; Wikimedia Commons [BH_LMC.png](https://commons.wikimedia.org/wiki/File:BH_LMC.png) and [Flamm's paraboloid.svg](https://commons.wikimedia.org/wiki/File:Flamm%27s_paraboloid.svg).

Commentary and reference: [Luminet, The Warped Science of Interstellar 3/6](https://blogs.futura-sciences.com/e-luminet/2016/01/10/warped-science-interstellar-36-accretion-disk-tidal-stress/); [Wikimedia, Luminet 1979 image](https://commons.wikimedia.org/wiki/File:BH-JPL-A%26A1979.jpg); [Wikipedia, Schwarzschild metric](https://en.wikipedia.org/wiki/Schwarzschild_metric); [Wikipedia, Photon sphere](https://en.wikipedia.org/wiki/Photon_sphere).

Repo: `program/phases/07-cluster-factory/CATALOG.md` (brief, Sci-Fi maths row); `docs/design/families/sci-fi.md`; `docs/specs/optics.md` §12.1; `docs/TELEMETRY_USAGE_MATRIX.md` and `crates/fh6-core/src/telemetry.rs` on origin/main; PR #18 kit and manifest.

## 11. Ahead-of-build status (orch-sci-fi, 2026-12-01)

Done by the orchestrator's Sci-Fi R&D pass before the build thread starts. No code, no GPU work, no Penpot.

### 11.1 What is done
- **Sources checked.** Every Cited point of §1 and §4 was re-read today, except the EHT FAQ (HTTP 403 today; its two quotes stand as read on 2026-11-28). New checks are in the "Step-1 check" blocks under §1 and §4. Corrections: the film images are CC BY-NC-ND 3.0 (Warner Bros), not CC BY 3.0; the film's camera is at i ≈ 86.6°, not 78°; the disk's flux peak is 4.776 r_s (Page-Thorne), not 4.083 r_s. Closed "unconfirmed" items: the Doppler g formula, Page-Thorne, η, the M87 distance, Beloborodov's range, the ringdown constants, the film figure number. Still open: the a/M = 0.6 silhouette (the paper gives no number; Our reading stands).
- **Photos fetched.** 9 image files at `D:\FH6\dashes\chrono_event_horizon\references\` with `SOURCES.md` (3 copied from Drive, 6 fetched; one of the copies, `ref_03b`, is byte-identical to `ref_03`). 5 rows recorded by URL only (film stills, DNEG video, Marck 1996). See §2.
- **Five-golden inspection** (§11.3), **reuse gate** (§11.5) and **board geometry** (§11.4) below.

### 11.2 What the build thread can skip
- Re-reading the sources marked Cited in §1, §4 and §10, and fetching the photos: both are done; read `D:\...\references\SOURCES.md` and look at ref_04, ref_05 and ref_03 before the board.
- Recomputing the image table, the Doppler, the flux peak and the pixel geometry: §4 and §11.4 hold the checked numbers and the tests to assert.
- The pre-Penpot part of step 2: the five-golden inspection and `KPR1` to `KPR5` are answered below. Open the five goldens once more only to put them beside the board.
- It cannot skip: the board, the four states, the frozen expectations, the direction check, `KPR6` to `KPR9` at closing, and the decisions of §11.6.

### 11.3 Five-golden inspection (DESIGN_BAR §1)
Looked at `tests/golden/images/` on this branch: `LiquidGlass_02_mid_cruise`, `PorscheAnalog_02_mid_cruise`, `BoschDdu_03_redline_strobe`, `Gt7HoodPro_hood_02_mid_cruise`, `RetroCyber_03_redline_strobe` (read as downscaled images; no 1:1 detail judged).

| Golden | Take | Avoid |
|---|---|---|
| `LiquidGlass` | Detached pieces on true black with no backing panel; the gear centred in one round optic with clear air round it; a light ribbon whose lit head reads at a glance. | Glass drops, pill tiles and sapphire rims (the Liquid Glass family's language); a straight ribbon with dashed pods above it (ours is one curved strip on the arch); RPM as text. |
| `PorscheAnalog` | Depth from light on form; the hub glyph framed by light that moves round it (our disk orbiting the gear is the same hierarchy). | Rendered bezels, metal rings, dial numerals and a row of five gauges: the hole has no hardware, the photon ring is light, not chrome. |
| `BoschDdu` | Tabular digits and exact numbers; dark-until-lit pods; the gear sitting on a lit perspective wedge (our near-side band under the gear must not read as that wedge: keep it thin and dimmed behind the gear). | The housing, labelled data tiles (PEDALS, ENGINE), and any grid of tiles. |
| `Gt7HoodPro` | Dark-until-alert strip; legibility from keylines, not boxes; minimal ink. | Its plinth and bar layout; hood geometry (this dash is cockpit only). |
| `RetroCyber` (family pattern-setter) | Sector boot; accent only at the limiter; ghost parts at low alpha; everything outside the lit figure off. | The VFD dialect: cavity, scanlines, 7-segment digits, chamfer bezel and the cyan-yellow-magenta stepped bar. This dash is the FUI/film dialect. |

### 11.4 Board geometry: fixes for the three pre-research findings (Computed)
Same solver as the §4 check. Local px, y up from the cockpit anchor (1920, 1835); the envelope is x ±720, y +320 to −240.

Options compared (top of the outer far-side arch / near band, px from the hole centre):

| i | outer half-width | arch top at m 0.8 / 1.0 / 1.15 | near band at m = 1 | unlensed ellipse |
|---|---|---|---|---|
| 78° | 550 | 272 / 298 / 316 | −28 to −110 | 1100 × 229 |
| 80.05° | 550 | 263 / 289 / 307 | −23 to −91 | 1100 × 190 |
| 84° | 500 | 233 / 260 / 278 | −14 to −50 | 1000 × 105 |
| 86.56° (film) | 500 | 224 / 251 / 270 | −8 to −29 | 1000 × 60 |

Proposed for the board (recommended):
1. **Inclination 84°**, stated as such; the disk's unlensed ellipse is 1000 × 105. It sits between the brief's 78° and the film's 86.6°: a thin band across the shadow like Gargantua (36 px at m = 1) while the disk still reads as a disk. This replaces "78°, 1100 × 190" (finding 1). Option B: 86.6°, the film's own angle, if the board wants the razor-thin band.
2. **Disk outer edge pinned at 500 px half-width** (was 550), so r_out = 12.80 / 10.81 / 9.34 r_s at m = 0.85 / 1.0 / 1.15.
3. **Mass scale m = 0.85 to 1.15**, r_s = 44.26 m px: shadow Ø 195.5 / 230 / 264.5. **Gear cap 170** (was 200): at idle the 195.5 px shadow holds a 170 px numeral with 12 px clear each side; at cap 200 the brief's m = 0.8 shadow (184 px) is smaller than the gear.
4. **Hole centre 20 px below the anchor**: 4K (1920, 1855).
5. **Arch** (outer far-side primary) at m = 1.15, from the centre: (±500, 0), (±326, 87), (±259, 149), (±203, 203), (±141, 244), (±72, 269), (0, 278); at m = 1: (0, 260), (±132, 228), (±244, 141). Top 258 px above the anchor at m = 1.15 (finding 2: was 316 above the centre, 4 px short of the envelope).
6. **Strip**: 15 pods, 34 px, on the m = 1.15 arch offset 12 px outward, between screen angles 30° and 150°; inner edge 290, outer 324 above the centre, so 304 above the anchor, 16 px inside the envelope. The strip path is fixed (it does not breathe with m). `ShiftLights::draw_at` takes the pod centres from this path (`arc_centers` is circular only).
7. **Underside (secondary) image drawn for r = 3 to 6 r_s only** (the brightest part, around the 4.78 r_s peak): bottom −207 below the centre at m = 1.15, −227 from the anchor, 13 px inside. Drawing the whole disk's secondary would reach −242 − 20 = −262, past −240. Secondary bottom by radius at m = 1.15: 4 r_s −179, 5 r_s −194, 6 r_s −207, 8 r_s −229.
8. **Gear and near band** (finding 3): the band runs −14 to −50 px at every m (−12 to −50 at 0.85, −16 to −49 at 1.15), so it always crosses the lower half of a centred numeral (±85). No placement inside the shadow avoids it (the shadow above the band is only 110 px tall at idle). So: the gear draws over a glyph-shaped dimming pad (`dimming_pad` plus `legibility_halo`, 10 px), and the band inside the gear's box plus 10 px drops to at most 15% of its luminance, keeping 7:1. Physically the disk is in front; the gear is an overlay, which the board labels.
9. **Lensing pass**: x ±524, y +348 to −251 from the centre (arch, strip and 24 px bloom): **1056 × 600**, 633.6 k px against the brief's 1200 × 520 (624 k), +1.5%, so the 0.15 ms estimate stands (Our reading until measured).
10. Free space for ranks 2 and 4: right of the arch, x 330 to 720 and y +90 to +300 from the anchor for the speed (cap 100, three tabular digits ≈ 165 px wide); x 520 to 720, y −20 to −240 for the funnel. The left side mirrors it for the logo zone and the name.

Tests to add (no GPU): at 84°, r_out such that the right primary is 500/(44.26 m) r_s; arch top 260 px at m = 1 (±1 px); near band −14 and −50 px; secondary at 6 r_s −180 px at m = 1.

### 11.5 Kit & Prebuild Reuse Gate (pre-Penpot)
- `KPR1`: yes. Repo `assets/clusters/chrono_event_horizon/prebuild/manifest.json` (on this branch and on `origin/main`) lists one item, `accretion_shear_filaments`. The Drive manifest (`chrono_event_horizon/prebuild/manifest.json`, 2026-11-29) and `D:\FH6\dashes\chrono_event_horizon\masters\prebuild-worktree\` list four: that texture, `black_chrome_ring_swatch` (Blender), `schwarzschild_lensing_lut` (512², 16-bit) and `keplerian_shear_flow` (4096² master, 1024² runtime). The two computed maps answer both LIBRARY GAP lines of §8, but their runtime files are in no git branch, and the code the manifest names (`prebuild::luts`, a Schwarzschild solver in `fh6_kit::optics`) is not in the repo: `fh6-kit` and `asset-forge` have no `schwarzschild` or `keplerian` symbol.
- `KPR2`: yes. Kit mapping: shadow pad → `kit` pools (`Pool`, `MAX_POOLS` 6) via `common::glass_plate::dimming_pad`; arch, band, photon ring, underside arc → `shape.wgsl` `sd_polyline` / `PathRibbon`; three-term light → bloom pyramid (`bloom.wgsl`); approaching side → `optics::doppler_factor` and `beaming_gain` (§12.1 of `docs/specs/optics.md`) plus the gravitational factor of §4; primary lifted to white → `color::Oklch`; grain fallback → `noise::fbm2`; springs → `anim::Spring` (mass, critical), `Hysteresis` (ring closure), `Strobe`/`StrobeClock` (10 Hz strip); funnel → `sd_polyline` wireframe (the mesh pass only if the board makes it a solid). Missing: the Schwarzschild image table (see `KPR5`).
- `KPR3`: yes. `common::shift` (`ShiftLights::draw_at`, `PodStyle`, `LimiterCue`), `hero_gear::HeroGear`, `speed::TabularSpeed`, `label::logo_zone` and `micro_label`, `glass_plate::dimming_pad` and `legibility_halo`, `ribbon::PathRibbon` (lit arc), `gball::felt_force` (the particle's input; `GBall`'s drawing is not used). `housing::default_for` returns `None` for this theme: no housing, which is right for a concept on black. `review.rs`: `STATES` and the sequence; `RACE_PAGE` and `LapTracker` are not on this branch.
- `KPR4`: NOT ASSESSED (no recipe yet). Finding: no ComfyUI or Blender job is needed for the shape; the hero library's metal parts do not apply (no hardware).
- `KPR5`: yes, with the justification to carry into the handover: the lensing table is new maths (exact Schwarzschild sweep and its inverse), needed because the closed form is 8% off on the arch (§4); put it in the dash module, or in `fh6_kit::optics` with a `docs/specs/optics.md` section and its sources first if a sibling will reuse it.
- `KPR6`, `KPR7`: NOT ASSESSED (closing review).
- `KPR8`: no.
  - `accretion_shear_filaments` (Drive master, 4096², 24-bit RGB) at 1:1: the wrap-seam tile shows faceted, painterly patches and a hatched lattice rectangle near the top seam, a dark blob, faint green and pink tints (not greyscale), and the filaments curl and run vertically rather than "in one horizontal direction"; the centre crop has smoke whorls and a glassy shard. Reject for the disk; use `noise::fbm2` advected by the Keplerian shear (the brief's own fallback), or a new run.
  - `schwarzschild_lensing_lut`: smooth, no artefacts, but its values are 0.3% to 2.9% off the exact table (§4 check), it is 16-bit RGB, not the RGBA the manifest says, and its generator is not in git, so it cannot be rebuilt or tested. Do not ship it; build the table at load by tabulating the forward sweep(b, r) on a grid and inverting each row (no per-cell bisection), or have the pre-build thread fix and commit the generator.
  - `keplerian_shear_flow`: the corner crop at 1:1 is clean (flat outside the disk, a smooth boundary); usable as a reference, but it is one line of maths (Ω ∝ r^(−3/2)) that the dash can compute per annulus, and its generator is not in git either.
  - `black_chrome_ring_swatch`: flat, featureless dark grey at 1:1; nothing in this design is chrome. Not used.
- `KPR9`: no. The texture's prompt is raw material only (no gauge words: yes), but the 1:1 tile shows the lattice artefact above, so it fails the "zero artefacts" half.
- Findings: (1) the Drive and repo manifests disagree (four items against one); the coordinator should ask the pre-build thread where `prebuild::luts` went. (2) The Phase 6 plate ban of §8 stands.

### 11.6 Open questions for the board
1. Inclination: 84° (recommended), the film's 86.6°, or keep 78° with a 1100 × 229 ellipse and move everything else.
2. Gear cap 170 with m 0.85 to 1.15 (recommended), or keep cap 200 and raise the idle mass (shadow Ø ≥ 224 at idle pushes the arch top past the envelope at m = 1.15 unless the disk shrinks again).
3. The near band behind the gear: the 15% knockout (recommended), or let it pass in front at full strength and rely on the pad alone (fails 7:1 at 0% scrim, Our reading).
4. The disk grain: procedural FBM with Keplerian shear (recommended) or a new SDXL run with a horizontal-streak prompt; then what the Blender step makes for a dash with no hardware (a Cycles render of the lit disk as the reference plate only, Our reading), which the tech artist decides.
5. The lensing table: build at load (recommended) or a fixed prebuilt LUT with its generator in git.
6. Doppler exponent p (0.512 for 60%) against the true g⁴ with a floor: still open (§9 item 6).
7. Sibling `GeodesicWell`: the funnel stays rank 4 and small; check at thumbnail size on the sheet.
8. Riazuelo's original 2560 px image and the EHT FAQ page: fetch again later (rate limit and 403 today).

## 12. Board decisions (orch-sci-fi, board round 3, 2026-12-01)

These answer orch-reviewers' round 2 findings (`D:\FH6\dashes\chrono_event_horizon\boards\R2_review_orch-reviewers\FINDINGS.md`). Where they differ from the brief or §9, this section wins until the direction check.

| # | Decision | Why |
|---|---|---|
| 1 | Inclination 84°: unlensed disk 1000 × 105, outer edge pinned at ±500 px | §11.4; a thin band across the shadow like the references, and the underside image fits the envelope (at 78° it needs −189 to −264 px, past −240) |
| 2 | Mass scale m = 0.85 + 0.30 f, with f = rpm ÷ max rpm; r_s = 44.26 m px; shadow Ø 195.5 to 264.5 | §11.4 item 3; replaces the board's 0.80 and the brief's "Einstein radius 0.8 to 1.15" |
| 3 | Gear cap 170 (Saira Condensed 700), centred in the shadow | 12 px clear of the photon ring at idle (finding: the N met the ring at cap 200) |
| 4 | Hole centre 20 px below the anchor, 4K (1920, 1855) | §11.4 item 4 |
| 5 | One rpm mapping: the lit arc sweeps 300° clockwise from 7 o'clock, d = 300° × f, on the disk's own image (the arch above, the near band below) | The scout found two mappings stated; this is the only one |
| 6 | The arch is the computed lensed hump of §11.4 item 5 (scaled by the arch top at each m), not an ellipse | Scout: the board's ellipse was 74 to 95 px off |
| 7 | Underside (secondary) image drawn for r = 3 to 6 r_s only, bottom at most −227 px from the anchor | §11.4 item 7; missing in round 2 |
| 8 | Near band: the disk's real light at a static intensity of at most 0.18, dropped to 15% inside the gear's box plus 10 px; colour by intensity, never by alpha (OOP1) | Physically in front of the shadow; replaces round 2's alpha 0.06 dead zone |
| 9 | Strip: 15 pods 34 px on a fixed path (the m = 1.15 arch offset 12 px outward), from 22° to 158°, path length ≥ 720 px; it does not breathe with m | §11.4 item 6, widened from 30°–150° so the row meets `shiftRowSpanMinPx` |
| 10 | Strip stages from the tokens' `revStages` as fractions of shift rpm (max rpm × `ShiftPointPct` 0.97): 0.75 / 0.85 / 0.93, outside-in, in the family's cyan → yellow → magenta; at shift the whole row is magenta and strobes 10 Hz | The scout found no source for "dark until 75%": it is `data/design_tokens.json` `revStages` |
| 11 | The disk dims to at most 60% of its luminance once stage 1 lights | HMI/UX: at shift the inner disk (0.333) out-shone the pods (0.252) |
| 12 | Rpm scale: a major tick every 1000 rpm (every 2000 when the maximum is over 10,000), 4 × 24 px outside the outer edge, and 4 × 12 notches under the strip; ink numerals with a black 3 px keyline on the band's outer rim, static at an intensity of at most 0.18, lifted to 0.9 once the rpm passes them | Reviewers: black-cut numerals were 1.2 to 1.8:1 and vanished on the unlit side; there is no room outside the band under the strip, so the keyline keeps them readable on both sides |
| 13 | Redline ticks are ink like the others, and turn magenta only while the rpm is at or above shift | Ruling on the director's question: in `sci-fi.md`, magenta marks the shift state, so static magenta never appears |
| 14 | One crisp radial lit edge, 3 px, with a 10 px bead on the outer rim | Reviewers: round 2's 25 to 40 px feathered edge could not be read to a value |
| 15 | The disk is drawn as sheared filament segments (Keplerian shear), brightest at 4.776 r_s, with the inner edge lifted to white-hot; the approaching side lifts to near white | Reviewers: 40 concentric hairlines read as record grooves; Doppler only reached mint |
| 16 | The start of the lit arc ramps from 40% to 100% over its first 25°, so the always-lit origin stays under the 0.20 static cap | Static check: 0.227 at the 7 o'clock origin |
| 17 | The G funnel is a shaded surface, not a wireframe, raised 25 px into the envelope; MPH and G labels at an intensity of at most 0.18; the logo zone mirrors the speed on the left | Reviewers: "0.36 G" ended at y 2091 against the 2075 envelope; labels at 0.262 |
| 18 | Yaw fallback: until a real capture verifies the sign of AngularVelocityY, the approaching (bright) side is fixed on the left and does not flip; board 04 shows the flip as the verified behaviour | Scout: the golden packets do not cover the yaw sign or rear slip |

### 12.1 Round 4 changes (after orch-reviewers' round 3 re-check, `boards\R3_review_orch-reviewers\FINDINGS.md`)
These replace the rows of section 12 they name.
- **#2, #3:** m = 0.90 + 0.25 f (shadow Ø 207 to 265 px); gear cap 160 (Saira Condensed 700). Idle cleared the photon ring by only 1 to 2 px at cap 170 and m 0.85.
- **#5 (rpm mapping, restated):** the lit fraction is s ≤ f, where s is the normalised arc length along each annulus's outline. The outline runs from u = −0.8 on the near band's left, out to the left tip, over the arch, to the right tip, and back to u = +0.8. The 0 and 8 marks therefore sit near the disk tips. The near band between u = ±0.8 is not part of the tach. The old "300° clockwise from 7 o'clock" no longer applies.
- **#8 (near band):** the near band is drawn at disk intensity everywhere (static intensity ≤ 0.52 of primary, under the 0.20 luminance cap). The gear cuts it with a 6 px black keyline (a black copy of the glyph with a 12 px stroke behind it). The 15% gear-box dimming and its stubs are gone.
- **#7 (underside image):** one continuous band for r = 3 to 6 r_s, faded at its ends.
- **#9 (strip):** the angle range widens until the strip's chord is at least 730 px: 13° to 167° on the fixed m = 1.15 arch. The token `shiftRowSpanMinPx` is read as the chord.
- **#10:** lit shift pods and the closed Einstein ring use #FF6BB5, the shift colour lifted to 7:1 on black (the palette's #FF2E97 measured 6.1:1). This is a palette proposal for the build thread.
- **#12 (scale):** each numeral sits on a black 38 × 40 pad on the band's outer rim (the pad is the keyline). Passed numerals are ink 0.95 and the others ink 0.47. The 8 sits outside the outer rim. Tick 0 is never lit.
- **#14 (lit edge):** a 28 px cut along the rim's inward normal plus a 11 px bead on the outer rim. Never a line across the whole band, which near the tips is about 330 px and read as a needle.
- **#15 (finish):** unlit disk intensity 0.10 to 0.16, so the whole disk shows. The lit intensity floor is 0.35, the inner two annuli are white-hot, and the approaching side lifts to near white.
- **#17 (funnel):** shells shaded black to primary, the rim lit from the G side. Under braking (felt −0.3 g or harder) the rim and trail turn caution yellow and the G value shows `BRK` (board 04). The G value is live data, at ink 0.85.

### 12.2 Round 5 changes (orch-reviewers' round 4 "smallest fixes" 1–12)
- Near band ×0.9 (static under the 0.20 cap).
- Numerals: Chakra Petch 600 at cap 30, with a glyph-shaped 3 px black keyline (no pads); passed ink 1.0, unpassed 0.5.
- The lit edge and bead are drawn above the numerals.
- Strip offset 37 px (8 px further out); ticks under the strip 8 px.
- Strip stages: stage 1 cyan at 0.70 and stage 2 yellow at 0.68 intensity, capped below shift; shift lifted to #FF8CC6 so it is the brightest stage.
- Underside image: seeded segments with the disk's Doppler law.
- Approaching side lifted toward white by 0.35 + 0.6 × the approach factor.
- Live G value at ink 1.0; braking rim 3 px.
- Pods: lit caps with a radial gradient, unlit smoked lenses.
- Ticks and numerals at exact arc-length positions on a dense path, so the 0–1 and 7–8 spacing equals the rest.
- The accretion-disk plate (the flat-finish finding) is asset work for the build thread: ComfyUI raw-material grain (rejected prebuilt texture, §11.5 KPR8) or procedural FBM sheared by Ω ∝ r^(−3/2), on the local card.

### 12.3 Round 6 changes (orch-reviewers' round 5 noes)
- Numeral legibility: the filaments and unlit lines are cut geometrically round each numeral (an ellipse of 26 × 30 px half-axes); no keyline copies or pads. A text stroke and a text spread shadow both render as rectangles in a Penpot export, so the build should cut the disk's light in its shader (a signed-distance mask round each numeral), not draw a keyline.
- The approaching side and the underside lift toward white more strongly (see the round 6 request for the numbers); the braking rim is a solid 3 px caution line; the lit-edge stem is 14 px.
- The 8 sits on the band's rim line like the others; its short screen distance from the 7 is the outline's turn round the disk tip.

### 12.4 Round 7 changes (orch-reviewers' round 6 noes, `boards\R6_review_orch-reviewers\FINDINGS.md`)
- Numerals: every numeral gets a feathered knockout (a black ellipse 1.5 × glyph width + 12 px by 1.12 × glyph height, layer blur 8) between the lit disk and the type, on top of the round 6 cuts; the 8 now has one too. The passed 7 and 8 in the shift colour use a lighter tint of it, `#FFAAD4` (luminance 0.55), for the numerals only; the strip keeps `#FF8CC6`. Board 03: the 7 and 8 measure about 12:1 against their knockout.
- Approaching side and underside: the lit runs on the approaching side are raised to a peak of 150 + 95 t (t the approach factor, 0 at the centre line, 1 at 420 px out) and mixed toward white by 0.55 t; under them a soft body (copies of the same runs, `#D6F1EC`, 4 × width + 16 px, opacity 0.30 + 0.30 t, layer blur 16) fills the gaps between filaments, so the whole approaching side glows whiter, as Doppler beaming does, not only its peaks. The approaching side is the left on boards 01, 02, 03, 05 and 06 and the right on 04 (drift). Board 02 medians: reviewers' left-arch probe 0.089 (was 0.005), on the body 0.53; reviewers' underside probe 0.017 (it lies mostly below the arcs), on the arcs 0.22; the receding side's mirror probe 0.000.
- Bead on the 5: the lit-edge stem is 8 px on every board (was 14), clear of the 5's corner on board 04.
- MPH and the logo zone: `#767676` (luminance 0.18, was 0.147).
- The build: the body is the dash's own light (a blurred copy of the lit runs, or the bloom pyramid over them), and the knockout is a signed-distance mask round each numeral, as in 12.3. The disk plate (ComfyUI grain, then Blender) is asset work; the recipe `tools/asset-forge/src/recipes/chrono_event_horizon.rs` makes the grain candidates.

### 12.5 Round 8 changes (orch-reviewers' round 7 re-check, `boards\r7_review_orch-reviewers\FINDINGS.md`)
- The 5 moves 16 px away from the rim (8 px toward the centre line, 14 px down) on every board, with its knockout, so the lit-edge bead at 62.5% no longer meets it.
- MPH and the logo zone are larger, not only brighter: font size × 1.5, `#8A8A8A`.
- Board 04 (drift), answered without a change: the right side is the approaching side, but the disk is lit only up to the rpm (62.5%, the bead), so the right half past the bead is unlit by design and its median stays dark. The lit approaching runs between the 4 and the bead do carry the body.
- The underside median stays mixed: the arcs are whiter (0.22 on the arcs); the space below them is black by the lensing geometry.
- The passed pink 7/8 at 3.4–3.5:1 pass on the project manager's interim static-print basis (about 2.5:1), pending TJX's static print rule.

### 12.6 Round 9 (orch-reviewers' round 8 re-check: 4, 2 and 3 yes)
- MPH and the logo zone: `#7B7B7B` (luminance 0.198, under the 0.20 static cap), weight 600, size kept at 1.5x. Round 8 measured 2.6:1 and 3.0:1 at the gate at `#8A8A8A`.
- Open for TJX: the static print rule for the passed shift-colour 7/8 (round 8: s02 7 at 2.2:1, 8 at 2.7:1; s03 8 at 1.4:1).

### 12.7 Disk grain, first ComfyUI run (2026-12-09, local RTX 3070 Ti)
`asset-forge --masters chrono_event_horizon build --set chrono_event_horizon` made both candidates (masters in `D:\FH6\dashes\chrono_event_horizon\masters\comfyui\`). Vetted at 1:1, both are rejected:
- `disk_grain_a` (seed 190101): curling, vertical wisps and soft blobs, not lanes; the seam-repaint cross shows as a hard rectangle at the centre (tile seam score 28.3).
- `disk_grain_b` (seed 190102): perspective rays fanning from a vanishing point, which draws a figure; the centre cross shows as hard-edged panels (seam score 13.4).
- Decision: SDXL does not give a flat, horizontal, seamless lane texture from text alone. The disk grain is procedural instead (RESEARCH §11 item 4, the recommended route): `noise::fbm2` stretched along the orbit and sheared by Ω ∝ r^(−3/2) per annulus in the dash, with no baked texture. The recipe stays, as the record of this run; the Blender step for this dash is the reference plate of the lit disk only.
