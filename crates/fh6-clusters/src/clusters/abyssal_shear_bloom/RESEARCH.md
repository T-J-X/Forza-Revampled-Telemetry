# AbyssalShearBloom: research note

Build #66, catalog row 47, category Psychedelic, Target `concept`, family Fluid / Generative, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here with `python3 -I`, numpy and scipy (a CPU replica of the kit's `fluid.wgsl` projection, analytic flows, and a 0-D emission model); the inputs and results are given so step 1 can re-run them. **Our reading** is a conclusion or proposal for this dash, open to the board and the direction check. "Unconfirmed" marks what step 1 must still check. The scripts live only in this thread's scratchpad; every number they gave is written below. **Re-checked 2026-12-01** (orch-psychedelic pre-build check, §11): the web facts were opened again, and the shear-rate values were redone by hand and with `awk` (Python is not installed on the PC, so the 2026-11-28 scripts cannot be re-run there; the build thread asserts the same values in Rust unit tests instead). Where a line says "(2026-12-01)", it was changed or confirmed that day.

## 1. The benchmark

A `concept` dash names one real object. **Ours is the photograph "Lingulodinium polyedrum bioluminescing in surf" (Wikimedia Commons, 25 September 2011, CC BY-SA 3.0, R1; the file page names no beach, only that the species is regularly seen off California: corrected 2026-12-01, Cited)**: a breaking wave at night in a red-tide bloom of the very species whose shear thresholds the lab papers measure (§4.4). It is the right benchmark because it shows exactly the dash's rule: the sea is black, and light exists only along the one line where the water is being torn.

What makes it recognisable (each **Our reading** from viewing R1 and R2 on Commons, with the physics **Cited** in §4.4):

| # | Feature | Where it comes from |
|---|---|---|
| B1 | **Black water everywhere except one thin band.** The lit band is the breaking lip, a few percent of the frame; the swell in front and the wave face behind are unlit. | Light needs shear above a threshold (Latz, Case and Gran 1994; Latz and Rohr 1999) |
| B2 | **Cyan-blue, not white.** The band reads cyan-blue on camera; the emission peak is about 472 to 475 nm, and sRGB cannot show it without desaturating (§4.7). | Latz lab page; Valiadi and Iglesias-Rodriguez 2013 |
| B3 | **Grain, not gradient.** The band is made of countless point flashes, each cell a separate 0.1 to 0.5 s spark; at the edges it breaks into sparse dots. | Latz lab page (flash 0.1 to 0.5 s) |
| B4 | **Brightest where the water scrapes a boundary.** In the Matsu "blue tears" photograph (R3) the glow hugs the rock edges and rings a small rock while open water stays dark; in pipe flow, the cells that flash sit only near the wall. | Latz and Rohr 1999; R3 |
| B5 | **Light leaves with the motion.** The band fades within about a second once the lip has passed (the wave face behind it is dark again). | Flash duration; §3 |

**A better target?** The carrier wake (R4) is the brief's other candidate, but it is a long exposure with aircraft trails and a broad turbulent glow, which reads as a lit area rather than as lines. The two surf photographs (R1, R2) are cleaner. R2 (Carlsbad, 6 s exposure) smears the lip into vertical streaks, so R1 is the one the visual review measures against; R3 is kept for B4 only.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| R1 | Benchmark: L. polyedrum lighting a breaking lip, one thin cyan band on black (CC BY-SA 3.0) | https://commons.wikimedia.org/wiki/Special:FilePath/Lingulodinium_polyedrum_bioluminescing_in_surf.jpg | https://commons.wikimedia.org/wiki/File:Lingulodinium_polyedrum_bioluminescing_in_surf.jpg |
| R2 | L. polyedra red tide at midnight, Carlsbad CA, 26 Jun 2005, 6 s f/5.6 ISO 1600 (CC BY-SA 2.0) | https://commons.wikimedia.org/wiki/Special:FilePath/Dinoflagellate_bioluminescence_2.jpg | https://commons.wikimedia.org/wiki/File:Dinoflagellate_bioluminescence_2.jpg |
| R3 | Noctiluca "blue tears", Matsu: glow along rock edges and round a rock | https://commons.wikimedia.org/wiki/Special:FilePath/Blue_Tears_in_the_Matsu_Islands.jpg | https://commons.wikimedia.org/wiki/File:Blue_Tears_in_the_Matsu_Islands.jpg |
| R4 | Carrier wake lit by bioluminescence, Arabian Sea 2011 (US Navy, public domain) | https://commons.wikimedia.org/wiki/Special:FilePath/US_Navy_110202-N-7981E-805_A_Sailor_stands_watch_on_the_fantail_of_the_aircraft_carrier_USS_Carl_Vinson_(CVN_70)_as_bioluminescent_organisms_and_a.jpg | Commons file page of the same name |
| R5 | Surfing a bioluminescent wave, San Diego 2020 (video, title only) | https://commons.wikimedia.org/wiki/Special:FilePath/Surfing_on_bioluminescent_wave.webm | https://commons.wikimedia.org/wiki/File:Surfing_on_bioluminescent_wave.webm |
| R6 | L. polyedrum at La Jolla beach (title only) | https://commons.wikimedia.org/wiki/Special:FilePath/L_Polyedrum_Bioluminescing_at_La_Jolla_beach.JPG | https://commons.wikimedia.org/wiki/Category:Water_alit_by_bioluminescent_organisms |
| R7 | The bloom by day: red-brown water at Scripps, 29 Sep 2011 (title only) | https://commons.wikimedia.org/wiki/Special:FilePath/Scripps_La_Jolla_Algal_Bloom_2011-09-29.jpg | same category |
| R8 | Noctiluca scintillans (title only) | https://commons.wikimedia.org/wiki/Special:FilePath/Noctiluca_scintillans.jpg | same category |
| R9 | Sea sparkle, Yuigahama, Kamakura, March 2017 (title only) | https://commons.wikimedia.org/wiki/Special:FilePath/Sea_sparkle_at_Kamakura_Yuigahama_Beach,_Japan_on_March_2017.jpg | same category |
| R10 | "Blue Tears and the Milky Way", Nangan (copyright, reference only) | page image | https://science.nasa.gov/image-article/apod-2015-april-24-blue-tears-and-the-milky-way/ |
| R11 | Flash pathway in the cell (Fig. 1) | page figure | https://pmc.ncbi.nlm.nih.gov/articles/PMC5029497/ |
| R12 | Microfluidic latency rig and high-speed frames | page figures | https://escholarship.org/uc/item/49m3z9fd |
| R13 | WebGL Fluid Simulation screenshot (MIT) | https://raw.githubusercontent.com/PavelDoGreat/WebGL-Fluid-Simulation/master/screenshot.jpg | https://github.com/PavelDoGreat/WebGL-Fluid-Simulation |
| R14 | Live demo, for a screen capture of one splat becoming a vortex pair | none | https://paveldogreat.github.io/WebGL-Fluid-Simulation/ |

Drive references folder: https://drive.google.com/drive/folders/15G-yyg-HCsuow5y7TUGP1QfxsjUMSFqV (`SOURCES.md` lists every URL above for the PC to fetch; no image bytes were saved from the cloud). "Title only" rows were not viewed; step 1 checks them.

**2026-12-01:** the board's working list is `D:\FH6\dashes\abyssal_shear_bloom\references\SOURCES.md` (ten links, licences opened that day, no files saved). It confirms R1 (CC BY-SA 3.0) and R6 (La Jolla, 28 Sep 2011, public domain), and adds a ship's bow wave (North Sea 2010, CC BY-SA 3.0), a kayak in the Indian River Lagoon (2015, CC BY 4.0), Noctiluca sparks in seagrass at Spiekeroog (2022, CC BY 4.0), a Pyrocystis fusiformis culture poured into a flask (2019, CC BY-SA 4.0) and the Scripps breaking-wave bioluminescence video (reference only).

## 3. How the real thing behaves, with motion notes

The benchmark is a natural event, so its states are flow states, each mapped to a car state.

| Car state | What the sea does, and the dash | Label |
|---|---|---|
| Start-up / greeting | A dark bay shows nothing until it is disturbed. Greeting: rims and lens fade in at ≤20% over 400 ms, then one gentle splat per wing from the gear end (the first stir), which lights and fades. Never a lit fill. | Cited (B1); Our reading for timing |
| Idle | Still water is black. With the engine idling the jet is short and slow; below γ̇0 nothing glows, so the wings show only the analytic jet tip. | Computed (§4.2) |
| Cruise | A steady jet: its flanks hold a steady pair of glowing lines (the jet centre is dark, §4.2); the lagoon is black on smooth tarmac. Real cells deplete under held shear (Latz 1994), so an option is a slow dimming of held flanks (§9, item 4). | Cited; Computed |
| Pull to the limiter | Jet grows centre-out; faster jet, steeper flanks, brighter lines. Above threshold, real light per cell grows about as the square of shear stress. | Cited (Latz 1994) |
| Limiter | The jet meets the wing end and rolls into a recirculating eddy pair (wall impingement); the eddies glow on their rims, not their cores. Only the photophores strobe. | Computed (§4.2); catalog rule |
| Gear change | rpm drops, the jet's forcing moves back: the stopped tip sheds a vortex pair that glows and fades (a real stopping vortex). Plus the upshift burst of §7. | Our reading |
| Braking | Combined slip rises at the loaded wheels; their paddles tear vortex pairs. | Cited (slip semantics, FH6 doc) |
| Drift / lateral G | Rear paddles stir hard; a yaw kick swirls the lagoon's two ends (Euler force, §4.6). | Computed |
| Reverse / neutral | No special physics: slip and yaw still stir; the jet follows rpm. | Our reading |
| Shut-down / stream stops | The app hides the dash; on resume the sim is cleared, never shown stale. | Our reading |

**Timing constants (Cited):** single flash 0.1 to 0.5 s (Latz lab page); response latency 15 ms mean, 12 ms minimum, repeat flashes as close as 5 ms (Latz et al. 2008, L. polyedrum, >300 cells); the whole transduction from membrane to flash "in just 20 ms" (Valiadi and Iglesias-Rodriguez 2013). C. horrida spontaneous flashes last 134 ms (Latz and Lee 1995). The rise time of one flash was not found today: **unconfirmed**; the brief's "rise about 20 ms" matches the transduction time, not a measured rise. **Our reading:** 15 ms is one frame at 60 Hz, so light should appear in the same frame the shear crosses γ̇0, with no added delay.

## 4. The maths and physics

### 4.1 The solver (Stam 1999, and the kit's `Fluid`)

**Cited (Stam, Stable Fluids, SIGGRAPH 1999):** each step adds force, advects by back-tracing (method of characteristics), diffuses implicitly and projects (∇²q = ∇·w, w4 = w3 − ∇q) so "the field is divergent free after the entire simulation step"; walls set the normal velocity to zero; the solver is unconditionally stable ("will never 'blow up'"), and Stam says it "suffers from too much 'numerical dissipation'", acceptable because forces keep the flow alive. The paper states no energy theorem for the projection.

**Cited (repo, `crates/fh6-kit/src/fluid.rs` and `shaders/fluid.wgsl`):** the kit's step runs splat velocity, optional vorticity confinement, divergence (free-slip walls), warm-started pressure (`pressure_decay` 0.8), N Jacobi iterations (default 20), gradient subtraction, then semi-Lagrangian advection of velocity and dye, each divided by (1 + rate·dt). This is Dobryakov's order and his defaults (velocity 0.2, dye 1.0, pressure 0.8, 20 iterations; Cited from his MIT `script.js`), so **the velocity that leaves a kit step has been advected after projection and is not exactly divergence-free.** All fields are `rgba16float`; the dye shares the velocity grid (no separate dye resolution); there is no velocity accessor (`dye_view` only); `MAX_SPLATS` = 16 per step; `dt` is clamped to 1/15 s; edge loads clamp to the border cell. **Re-read 2026-12-01, all still true**, plus: the splat weight is exp(−d²/R²); `clamp_dye` rescales any texel whose alpha passes 1, so dye light saturates at alpha 1 (a flat top, like the lab's flat per-cell maximum above 1 N/m², Our reading); workgroups are 8 × 8.

### 4.2 Shear rate: the catalog row, recomputed

The strain-rate magnitude is γ̇ = √(2 S:S), S = ½(∇u + ∇uᵀ). In 2D, 2 S:S = 2u_x² + 2v_y² + (u_y + v_x)². With u_x = −v_y (incompressible) this is the row's √(4u_x² + (u_y + v_x)²). **Computed:** over 1,000 random gradients with v_y = −u_x the two agree to 8.9e-16. The factor 4 is right.

**Convention (Cited 2026-12-01, Wikipedia "Shear rate" and "Generalized Newtonian fluid"):** √(2 S_ij S_ij), the rheology and Smagorinsky convention, is the one that returns |∂u/∂y| for simple shear. Codes differ: OpenFOAM's `mag()` of a tensor is √(S:S), which is smaller by √2, so a port from such a code must add the factor. **Computed by hand (2026-12-01):** S_xx = u_x, S_yy = v_y, S_xy = ½(u_y + v_x), so S:S = u_x² + v_y² + ½(u_y + v_x)² and 2 S:S is the form above. Rigid rotation u = (−Ωy, Ωx): u_y + v_x = −Ω + Ω = 0 and u_x = v_y = 0, so γ̇ = 0. Pure shear u = (s·y, 0): γ̇ = |s|. Pure strain (a x, −a y): γ̇ = 2a. Lamb–Oseen (Γ = 1, r_c = 1), redone with `awk`: peak 0.0950 at r = 1.339. All rows of the table below hold.

| Flow | γ̇ (Computed) | Row's claim |
|---|---|---|
| Rigid rotation u = (−Ωy, Ωx), Ω = 2 | 0 | holds: an eddy's core is dark |
| Pure shear u = (s·y, 0), s = 3 | 3 = s | holds |
| Pure strain u = (a x, −a y), a = 1.5 (no vorticity) | 3 = 2a | not in the row: stagnation points also light |
| Compressible test, u_x = 1, all else 0 | full form 1.414; row form 2.000 | row form overstates by 41% |
| Lamb–Oseen vortex, Γ = 1, r_c = 1 | 0 at the centre; peak 0.0950 at r = 1.339 r_c; 10% of peak at r = 0.25 r_c | a glowing ring with a dark core |
| Gaussian jet u = U e^(−y²/w²) | 0 on the axis; flank peak 0.8578·U/w at y = w/√2 | the jet's centre line is dark, two lit flank lines |
| One kit splat, force F, radius R (before projection) | peak 1.2131·F/R (analytic 2e^(−½) = 1.21306) with the general form; the row's form gives 4e^(−½)/√2 = 1.7155·F/R, because a fresh splat is not divergence-free (2026-12-01; the kit's weight is exp(−d²/R²), checked in `fluid.wgsl`) | sets γ̇0 relative to forcing |

**Correction for the row (the lead reports it):** the row's form is exact only for a divergence-free field. **Computed with a CPU replica of `fluid.wgsl`:** for a fresh splat (F = 100, R = 6) on 160×48, 12 Jacobi iterations leave 66% of the largest divergence (13.90 → 9.17), 20 leave 53%. So the shear pass should use the general form √(2u_x² + 2v_y² + (u_y + v_x)²), one more multiply-add, which equals the row's form whenever u_x = −v_y.

**Discrete tests (Computed, kit-style central differences, 16×12 grid):** rigid rotation gives exactly 0 in the interior and pure shear exactly s, because central differences are exact on linear fields; but at the border the kit's clamped loads give spurious values (rotation Ω = 2: 1.0 on the edge cells; shear s = 3: 1.5 on the top and bottom rows). The shear pass must treat walls explicitly (§4.5), and the unit tests assert interior cells only plus a separate wall test.

### 4.3 Emission, and what the brief's timings really give

Row: ∂e/∂t + u·∇e = k·max(γ̇ − γ̇0, 0) − e/τ. Steady state at a held shear is e* = k·τ·(γ̇ − γ̇0). The kit's dye advection already does u·∇e and a decay of 1/(1 + dt/τ) per step. **Computed:** at 60 Hz and τ = 0.25 s that is 0.9375 per frame against exp(−dt/τ) = 0.9355, an effective τ of 0.258 s; after 1 s, 0.0208 against 0.0183. Close enough; a test can assert the kit form.

**Correction for the brief (the lead reports it):** "spirals and fades over 400 ms" cannot come from τ 250 ms and the kit's default velocity dissipation 0.2/s. **Computed** (0-D model: shear held 0.3 s at R × γ̇0, then decaying as e^(−d_v t); time until emission is under 5% of its held value):

| R = peak/γ̇0 | d_v (1/s) | τ = 0.10 s | τ = 0.25 s |
|---|---|---|---|
| 2 | 2 | 0.55 s | 1.02 s |
| 4 | 2 | 0.78 s | 1.22 s |
| 4 | 5 | 0.48 s | 0.95 s |
| 8 | 5 | 0.55 s | 1.00 s |
| any | 0.2 | over 3 s | over 3 s |

Even with the source cut at once, the light alone needs τ·ln 20 = 0.75 s at τ = 0.25. At d_v = 0.2/s a vortex at 4× threshold stays above threshold for ln 4/0.2 = 6.9 s, so "with no forcing the lagoon goes black" takes many seconds. **Recommended (Our reading):** τ = 0.10 s in the lagoon, the real single-flash time (0.1 to 0.5 s, Cited), with lagoon velocity dissipation about 5/s: a slip vortex then fades in about 0.5 s. The wings can keep τ = 0.25 s and d_v ≈ 2/s so the jet's flank lines hold steady without smearing. Rise to 90% of steady state takes τ·ln 10: 0.23 s at τ = 0.10, 0.58 s at 0.25 (a cap on how fast a flank can light).

**Our reading, from the lab:** above threshold, light per cell went as about the second power of shear stress (Latz 1994). A source k·max(γ̇ − γ̇0, 0)^p with p = 2 thins the lit lines and is closer to the lab; the row has p = 1. Open question for the board (§9).

### 4.4 Real thresholds, and how γ̇0 is set honestly

| Species and flow | Threshold | Source |
|---|---|---|
| L. polyedrum (as Gonyaulax polyedra), laminar Couette | 1 dyn/cm² = 0.1 Pa; light ∝ about stress² above it; output then decays exponentially at a rate ∝ stress | **Cited**, Latz, Case and Gran 1994 (abstract) |
| L. polyedrum, laminar and turbulent pipe flow | wall shear stress about 0.3 N/m² = 0.3 Pa; responding cells only near the wall; above 1 N/m² the per-cell maximum is flat | **Cited**, Latz and Rohr 1999 (abstract) |
| Field plankton (dolphin study), pipe flow | about 0.1 N/m² | **Cited**, Rohr et al. 1998 (abstract) |
| Several species, Couette (as quoted) | 0.1 to 0.3 N/m² | **Cited**, Cussatlegras and Le Gal 2005, quoting Latz 1994 |
| P. noctiluca, accelerated shear | mean 0.7 N/m², s.d. 0.27; the response curve fits an error function, i.e. a Gaussian spread of per-cell thresholds, and only part of the cells flash at a given stress | **Cited** (full text read 2026-12-01), Cussatlegras and Le Gal 2005, NPG 12:337 |
| P. noctiluca, steady laminar Couette | "stationary homogeneous laminar shear does not trigger massive bioluminescence"; acceleration and shear together are needed; acceleration alone does nothing | **Cited** 2026-12-01, same paper (abstract and conclusion) |
| Several species, pipe flow (as quoted) | 0.6 N/m² (Blaser et al.) | **Cited** as quoted by Cussatlegras and Le Gal 2005 |
| L. polyedrum, Couette, viscosity varied at fixed shear rate | higher stress at the same rate raised intensity and decay rate: cells sense **stress**, not rate | **Cited**, Maldonado and Latz, Biol. Bull. 212:242–249 (2007) (authors confirmed 2026-12-01 from the ResearchGate and search records) |
| P. lunula, single cells, flow or indentation | light depends on both the amplitude and the **rate** of deformation (stretch-activated channels) | **Cited** 2026-12-01, Jalaal et al., Phys. Rev. Lett. 125, 028102 (2020), arXiv 2003.08427 abstract |
| Model cells in simulated turbulence | flashes depend on the extent and rate of deformation; intermittent bursts of extreme **straining** give brighter, rarer flashes | **Cited** 2026-12-01, Kumar and Picardo, Phys. Rev. Fluids (2025), arXiv 2509.13273 abstract |

**What the 2026-12-01 sources add (Our reading):** (1) The cells answer to deformation and its rate, so the strain-rate magnitude γ̇ (which also lights pure strain at stagnation points) is the right field, not vorticity. (2) A held, steady laminar shear is the weakest stimulus: for L. polyedrum the light decays exponentially under it (Latz 1994), and for P. noctiluca it barely triggers at all. The brief's "wings hold a steady glowing jet" is therefore a departure from the lab (§9, item 11). (3) The per-cell thresholds spread as a Gaussian with s.d. about 0.39 × the mean (0.27/0.7), so the threshold jitter should be Gaussian, not uniform (§4.7).

So the brief's "0.1 to 1 dyn/cm², 0.01 to 0.1 Pa" is **an order of magnitude low** for L. polyedrum (and a round "about 1 Pa" overstates it: the Pyrocystis values, 0.6 to 0.7 Pa, are the ones near 1 Pa): the cited values are 1 to 3 dyn/cm² (0.1 to 0.3 Pa), up to 7 dyn/cm² for P. noctiluca. **Computed** with seawater viscosity μ ≈ 1.08 mPa·s (20 °C, a textbook value, unconfirmed today): γ̇0 = τ0/μ = 93 s⁻¹ at 0.1 Pa, 278 s⁻¹ at 0.3 Pa, 648 s⁻¹ at 0.7 Pa.

**Our reading on honesty:** the dash's lagoon has no physical length scale (a cell is 3.75 px), so those numbers cannot be copied into the shader. What carries over is the **form**: a hard threshold, a steep power above it, a short flash and a flat top. γ̇0 is set in sim units (1/s on a grid in cells): above the fp16 and advection noise floor, and below the flank shear of the slowest jet that should glow. A proposal for step 1: γ̇0 = 0.25 × the flank shear 0.8578·U/w of the jet at idle throttle, so idle sits just under and any throttle lights the flanks. The ratio 2.6 between the two lab thresholds (0.7/0.27 s.d.) is a fair spread for the blue-noise per-cell threshold jitter (§4.7). **2026-12-01:** read as the paper does, that is a coefficient of variation of 0.39: per-cell threshold γ̇0·(1 + 0.39·Φ⁻¹(n)), with n the blue-noise rank and Φ⁻¹ the inverse normal CDF (clamped to ±2.5 s.d. so no cell has a threshold at or below 0). The lit fraction over a region then follows the paper's erf curve (Our reading). All of this is **MODEL** and labelled so.

### 4.5 Walls: why the glow should hug the rims

**Cited:** in pipe flow the flashing cells sit only near the wall, where the stress is highest (Latz and Rohr 1999); the Matsu photograph shows the same (R3). The kit's walls are free-slip, so a jet sliding along a rim has no wall shear, and the clamped edge loads add the spurious values of §4.2. **Proposal (Our reading):** in the shear pass only, treat walls as no-slip: a ghost tangential velocity of −u_t outside the wall, so the wall-normal derivative is (u_t − (−u_t))/2 = u_t per cell. Then a jet scraping a rim lights a thin line just inside the 1 px glass, the benchmark's B4, while the solver itself stays free-slip and cheap.

### 4.6 What the forcing can and cannot do in an incompressible box

**Computed** (CPU replica of the kit projection, energy kept after projecting an impulse; "exact" is a direct sparse solve of the same discrete Poisson problem):

| Impulse | 12 Jacobi | 200 Jacobi | exact |
|---|---|---|---|
| Uniform lateral push in the 224×20 lagoon (the brief's gLat "slosh") | 0.978 | 0.902 | 0.002 |
| Radial ring from the gear (the brief's "pressure ring"), 160×48 | 0.601 | 0.033 | (0.003 at 1,000) |
| One directional splat, R = 6 (kit `splat`) | 0.876 | | 0.504 at 1,000 |
| Vortex dipole (two opposite swirls) | 1.000 | 1.000 | 1.000 |
| Yaw-acceleration (Euler) push Ω̇ ẑ×r, 224×20 | 0.758 | 0.122 | 0.055 (max speed 58 of 112, at the two ends) |
| Same, 160×48 wing | | | 0.278 |

**Findings for the brief (the lead reports them):** (1) A uniform body force from gLat or gLong is a pure gradient in a closed, full box: the converged projection removes it, so the "slosh" exists only as solver error at 12 iterations. A filled tank does not slosh; that needs a free surface. Replacement: **yaw acceleration**, whose Euler force has curl −2Ω̇ and survives, swirling the lagoon's two ends (real spin-up physics). Coriolis does nothing here (in 2D incompressible flow it is a gradient). (2) A radial splat ring is also a gradient and is removed; the upshift burst must be built from directional splats, each of which becomes a self-propelling vortex pair (half its energy kept, the classic "mushroom" of R14). (3) **The projection never added energy** in any trial: white noise on 160×48 and 224×20, 20 seeds each, n from 12 to 2,000, worst ratio 0.749; exact solve, worst 0.741. The kit's operators (central-difference divergence and gradient with a compact 5-point Laplacian) are not an exact orthogonal projection, so this is an observed property, not a theorem; the test should assert it on the CPU replica with fixed seeds. **Computed by hand (2026-12-01):** for the exact, continuous projection it is a theorem. Write w = u + ∇q with ∇·u = 0 and u·n = 0 on the walls; then ∫u·∇q = −∫q ∇·u + ∮q u·n = 0, so ‖w‖² = ‖u‖² + ‖∇q‖² ≥ ‖u‖². The projection can only remove energy. The discrete kit step keeps that only approximately, as the trials show.

### 4.7 Colour, and what is palette

**Cited:** emission peak about 472 nm (Latz lab page, re-read 2026-12-01, which also gives the single flash as 0.1 to 0.5 s and says most dinoflagellates glow much less by day) or 475 nm (Valiadi and Iglesias-Rodriguez; the Cambridge P. lunula work, Jalaal et al. 2020, also says blue, about 475 nm, as quoted in a 2026-12-01 search summary, not read in full). **Computed** with the kit's CIE fit (`optics.rs`, Wyman, Sloan and Shirley 2013): 472 nm sits at xy (0.1180, 0.0671), linear sRGB (−0.187, 0.067, 1.253), out of gamut; desaturated into gamut and normalised it is #0074FF; 475 nm gives #008BFF. A Gaussian spectrum peaking at 474 nm with an assumed 60 nm FWHM (width unconfirmed) gives #00A0FF, the cyan the photographs show. **Our reading:** the plankton light is the palette's `primary` (as the brief says), and the colour law allows a model colour only where the maths row says so; it does not today. Option for the board: a factory palette whose primary is the 474 nm spectrum colour (#00A0FF), so the default is the real sea while any palette still recolours it. The grain (B3) comes from a 128² blue-noise tile that jitters each cell's threshold, so light appears as sparks at the edges of a lit region. That grain is dressing on the model's emission, never the figure.

### 4.8 Values the unit tests can assert (no GPU)

γ̇(rigid rotation) = 0 and γ̇(pure shear s) = s in interior cells; γ̇(pure strain a) = 2a; general and row forms agree when u_x = −v_y; Gaussian jet flank peak 0.8578·U/w at y = w/√2; one splat's peak shear 1.2131·F/R; Lamb–Oseen peak at r = 1.339 r_c; steady emission k·τ·(γ̇ − γ̇0); kit decay 0.9375 per 60 Hz frame at τ = 0.25; emission is 0 everywhere when all forcing is 0 after the settle time; projection energy ratio ≤ 1 on fixed seeds; a uniform impulse keeps under 1% of its energy after an exact projection; a vortex dipole keeps 100%.

## 5. Telemetry mapping

| Visual part | Input (Signals or packet) | Status | Transform |
|---|---|---|---|
| Jet tip (exact reading, rank 3) | rpm, idle, max | verified | (rpm − idle)/(max − idle), `ribbon` spring with feed-forward; drawn analytically, never read off the sim |
| Jet forcing in the wing sim | rpm, throttle | verified | 4 to 6 directional splats along the channel up to the tip; throttle sets splat speed U |
| Flank brightness | throttle (through U) | verified | flank γ̇ = 0.8578·U/w; emission per §4.3 |
| Photophores (13, outside-in) | rpm, gear | verified | per-gear thresholds; `shift` role; strobe per house rule |
| Gear, speed | gear, speed | verified | Exo 2 800 / 300, tabular |
| Upshift burst | gear | verified | edge on gear up; fan of directional splats (§7) |
| Wheel paddles | tire_combined_slip_fl..rr; tire_slip_angle_fl..rr | decoded, offset confirmed at check C | normalised slip (0 = full grip, above 1 = loss of grip, Cited FH6 doc); splat force ∝ clamp(|slip| − 0.6, 0, 1.4), direction from slip angle sign; fallback: body slip β = atan2(v_x, v_z) from verified local velocity, split front and rear by yaw |
| Rumble stir | surface_rumble_fl..rr; wheel_on_rumble_strip_fl..rr | decoded, offset confirmed at check C | small splats at the paddle, rate limited to 8 per second; strip flag doubles them; fallback: none (stir off) |
| Plankton density | wheel_in_puddle_fl..rr | decoded, offset confirmed at check C | **a 0/1 flag per wheel, not a depth** (Cited FH6 doc and decoder); `wheels_in_puddle()` 0 to 4 gives density steps; fallback: none (dry density) |
| Lagoon swirl | yaw_rate (angular_velocity_y) | decoded, offset confirmed at check C | Euler impulse −Ω̇ ẑ×r per step, Ω̇ from a filtered derivative; fallback Ω ≈ g_lat·9.81/speed above 5 m/s |
| Lagoon settle | all of the above at 0 | n/a | d_v ≈ 5/s, τ = 0.10 s: black within about 1 s |

**Brief correction:** the brief's "decoder extension needed" for combined slip, surface rumble and puddle is out of date: all are decoded since main 60c99c9 (label "decoded, offset confirmed at check C"). And puddle "depth" does not exist in FH6: it is a flag.

### What the game cannot send

The benchmark is a sea, not an instrument, so the real "display" has no parts the dash drops. What the phenomenon depends on and the game does not send:

1. **Plankton concentration, species and season.** Replacement A (recommended): density from the puddle count, a wet track gives a brighter sea (brief). Replacement B: density rises with `distance_traveled` since the last stop as a **MODEL** "fresh water" recharge, so a long run brightens the lagoon and a stop lets it settle.
2. **Night (circadian rhythm).** Real cells barely glow by day (Latz lab page). The game sends no time of day. Replacement A (recommended): none needed, the dash is always "night"; Replacement B: the app's own clock could dim emission by local daylight, which is the user's world, not the game's (open question).
3. **Luciferin depletion.** Real light under held shear decays exponentially (Latz 1994). Replacement: a **MODEL** reserve field (0 to 1) that the source consumes and that recharges over a few seconds, lagoon only (§9, item 4).
4. **Water temperature and viscosity** (which set stress from rate). Replacement: tyre temperature (decoded, offset confirmed at check C) could lower γ̇0 slightly as the tyres warm, so a hot-lapped car glows more readily: **MODEL**, optional.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** jet length 0, forcing off, wings dark except the rims; photophores off. Guard the divide when max − idle < 100.
- **12,000+ rpm and diesels (4,500):** the scale is the fraction, so jet length is fine; splat speed comes from throttle, not raw rpm, so a diesel at full throttle glows as much as a screamer.
- **EVs:** no idle, single gear: jet fraction from rpm/max; no upshift burst; photophores use learned speed thresholds.
- **Reverse, neutral, gear above 10:** gear glyph per house rules; reverse does not reverse the jet (it still runs centre-out).
- **mph/km/h, hp/kW:** speed display only; no physics depends on units.
- **Limiter bounce (about 50 rpm a frame):** the tip rides the `ribbon` spring; photophore thresholds use hysteresis of 1.5% of max rpm; the jet forcing is low-passed (40 ms) so the flanks do not flicker.
- **Spikes and crashes:** clamp slip at 2.0, Ω̇ at 20 rad/s², splat force at a fixed cap; clamp emission alpha to 1 (the kit already does).
- **Airborne:** slip and rumble go to 0, paddles stop; landing spikes are clamped as above.
- **Stale or paused stream:** the app hides the dash; on resume, clear velocity, pressure and dye (one clear pass) so no stale light shows.
- **Palette extremes and random palettes:** plankton light from `primary` with a luminance floor (proposal: relative luminance ≥ 0.07) so a dark primary still reads. Red stays reserved (colour law), so a random primary in the red family needs a rule (shift the hue out of red, or fall back to the factory primary); step 1 checks what TOKENS.md and the palette code already do.
- **Font swap:** gear and speed only; the sim never crosses the glyphs (family rule).
- **Reduced-flash mode:** photophores breathe at 2 Hz; emission source rate halved and τ raised to 0.2 s so slip vortices bloom gently; no large lit area changes faster than 3 times a second (WCAG 2.3.1 check with `visual-review`).
- **Colour-only cues and colour vision:** every cue is luminance (light versus black), so it survives every colour-vision view; photophores add position (outside-in).
- **fp16 noise:** `rgba16float` has an 11-bit mantissa (relative step 4.9e-4); γ̇0 must sit well above the shear of that noise so idle never sparkles. Test: after 3 s with no forcing, max emission is 0.

## 7. Signature moments

**Limiter (house rule: only the shift strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode).**
- A (recommended): photophores strobe; in the wings the jet keeps running into the end wall, where it rolls into a steady recirculating eddy pair whose rims glow and whose cores stay dark (Lamb–Oseen, §4.2). The eddies are the sim's own answer to a held jet, so nothing flashes.
- B: at the limiter the end-wall rims light by no-slip wall shear (§4.5), a thin line along the glass at the wing tips, steady.

**Gear change.**
- A (recommended): on an upshift, 6 directional splats per wing fan outward from the gear end at ±40° (within the 16-splat budget), each becoming a vortex pair that self-propels outward and lights on its rims. This keeps the brief's "expanding band of plankton light" with physics that survives the projection (§4.6), where a radial ring would vanish once the solver converges.
- B: the stopping vortex: when rpm drops, the forcing at the old tip stops and the tip sheds one glowing vortex pair that drifts and fades in about 0.5 s; the new tip grows from there.
- C: inject a ring of emission (no flow) around the lens that the flow then carries: a labelled MODEL shortcut, cheaper, less honest.

## 8. What it needs from the 4K library

**Kit:** none. PREBUILD.md and `kits.rs` on the PR #18 branch list AbyssalShearBloom among dashes that "draw their figure from the model", with nothing pre-built. No `assets/clusters/abyssal_shear_bloom/prebuild/manifest.json` exists on that branch.

**Shared parts it can reuse:** `still_water_sheen` (SuminagashiMarble, computed greyscale water height) or `wet_asphalt_ripple` (ShibuyaChromaticPrisma) for a faint surface normal on the lagoon under its light (2026-12-01: both manifests list `"runtime": []`, so only the Drive masters exist; the dash makes its own downsized runtime file from one of them); the kit's computed clear glass for the gear lens and the 1 px rims (`docs/specs/optics.md`); Exo 2 MSDF.

**Kit code (not library) the dash needs, through the coordinator:** a velocity view on `Fluid`, and a shear-emission source. Cheapest route (Our reading): fold the source into `advect_dye`, which already binds the velocity, as `d = (sample + dt·k·max(γ̇ − γ̇0, 0)^p) / (1 + d·dt)` with γ̇ from four extra loads: zero extra dispatches. A separate dye resolution (Dobryakov uses sim 128 with dye 1024) does not exist in the kit; the brief's "emission at half resolution" needs it or is dropped.

**Performance (Computed counts; time is Our reading until the PC bench):** wing 160×48 is 7,680 cells, 120 workgroups; lagoon 224×20 is 84 workgroups with 17% idle threads (224×24 would fill them). At 12 Jacobi iterations a step is 19 dispatches (21 with vorticity, 22 with a separate shear pass). The wings' forcing is symmetric, so **one wing sim drawn mirrored** serves both: 2 sims, about 42 to 44 dispatches. The kit's own doc says about 30 dispatches at 256×128 cost "well under 0.1 ms"; scaling gives about 0.15 ms, in line with the brief's 0.12 to 0.18 ms and under the 0.5 ms budget. **Corrected 2026-12-01:** that doc comment is not the measurement. `docs/perf/render-kit.md` (RTX 3070 Ti Laptop, DX12) measured the 256×128 step with 20 Jacobi iterations and vorticity, about 31 dispatches, at **0.281 ms p50 and 0.694 ms p99**, timed from submit to GPU idle (an upper bound that includes submission overhead), and `docs/kit/README.md` says "about 0.3 ms". On grids this small the cost follows the number of dispatches, not cells, so the 0.15 ms above is not safe; §11 gives the corrected estimate. Record both sims into one encoder and submit once (`Fluid::step`, not two `step_submit` calls), which today needs a host hook (§11). The draw area is 0.288 MP. The flipbook fallback stays the same model at lower resolution.

LIBRARY GAP: photophore lozenge sprite, 12×30 at 4K (master 24×60 at 2 px per px, plus margin), unlit and lit states at the rest key and both G-swing keys: a clear lens over a silvered reflector cup with a dark pigment collar, after deep-sea photophore anatomy (anatomy not researched today; step 1 sources it). Blender. For the 13-lozenge shift strip and the dash's mandatory bespoke Blender asset.
LIBRARY GAP: plankton sparkle grain, 4096² seamless greyscale (sparse point cells of varied size and soft halo, ≤3% luminance contribution) used to modulate the model's emission into sparks, never to draw it. ComfyUI (SDXL from macro photographs of a dinoflagellate bloom). The dash's mandatory bespoke ComfyUI asset.
LIBRARY GAP: 128² tileable blue-noise threshold map, 16-bit (void-and-cluster), for per-cell threshold jitter. Computed (CPU, exact) in asset-forge. **Closed 2026-12-01:** `assets/glass/blue_noise_128.png` already exists (128 × 128, 8-bit rank map, void-and-cluster, `asset-forge` `procedural::blue_noise` seed 41, MIT, in `assets/ASSETS.md`). 256 levels are enough for a threshold jitter on a 160 × 48 grid; reuse it.

## 9. Departures and open questions for the board

1. **Slosh replaced by yaw spin-up** (§4.6): a uniform G force does nothing in a closed, full lagoon once the solver converges. Recommend yaw acceleration; keep G out of the lagoon.
2. **Upshift ring built from directional splats** (§7 A): a radial ring is a gradient and is projected away.
3. **τ and dissipation:** τ = 0.10 s and d_v ≈ 5/s in the lagoon, τ = 0.25 s and d_v ≈ 2/s in the wings, so a slip vortex fades in about 0.5 s and the lagoon goes black within about 1 s (§4.3).
4. **Depletion (MODEL, optional):** a lagoon reserve field that held shear consumes, as the lab shows; it makes a held drift fade at its corner over a few seconds. It would contradict the brief's "steady glowing jet" if applied to the wings, so wings never deplete.
5. **p = 1 or p = 2** above threshold (§4.3): p = 2 follows Latz 1994 and gives thinner lines; it changes the row's emission law, so the lead decides.
6. **No-slip wall shear in the emission pass** (§4.5): the rims glow where flow scrapes them, the benchmark's B4.
7. **Puddle is a flag:** density steps from 0 to 4 wheels in puddles, not "depth in 3 steps".
8. **Emission at sim resolution** unless the kit gains a separate dye grid; blue-noise grain supplies the fine detail.
9. **Default palette:** primary #00A0FF (474 nm, FWHM 60 nm assumed) as a factory palette, or the family's own primary.
10. **Siblings:** IsochromaticLoadPath draws nested fringe loops; SuminagashiMarble ink rings on still water (Abstract); KineticLiquidMetal a chrome oil-slick blob; FaradayMandala a crystal of reflected light from a ring of lamps; AeroSmokeTunnel smoke streamlines round a plan-view car. This dash must read as **thin emissive cyan lines and sparks on black, with dark eddy cores**: no closed contour families, no reflections, no streamlines drawn as lines, no chrome. At thumbnail size: two glowing wings and a dark strip that lights only at four corners.
11. **Steady flanks or flanks that answer to change (2026-12-01):** the lab says held, steady laminar shear dims (L. polyedrum) or barely triggers (P. noctiluca), and that the rate of deformation matters (§4.4). Option A keeps the brief: the wing flanks glow steadily at a steady throttle, a labelled departure. Option B follows the lab: the wings deplete too (a reserve, item 4), so at a steady cruise the flanks fade to a faint line and relight on every throttle change and every shift. B is calmer on the OLED and is the real behaviour; the analytic jet tip (rank 3) stays lit either way. The lead decides.
12. **Gaussian threshold jitter (2026-12-01):** per-cell thresholds spread with s.d. 0.39 × the mean (§4.4), through the inverse normal CDF of the blue-noise rank, instead of a uniform spread.

## 10. Sources

**Physics and solver**
- Stam, "Stable Fluids", SIGGRAPH 1999: https://cgweb.informatik.uni-freiburg.de/intern/seminar/gridFluids_StableFluids.pdf; listing https://history.siggraph.org/?p=116411
- WebGL Fluid Simulation (Dobryakov, MIT), `script.js` defaults and README: https://github.com/PavelDoGreat/WebGL-Fluid-Simulation; demo https://paveldogreat.github.io/WebGL-Fluid-Simulation/
- Repo: `crates/fh6-kit/src/fluid.rs`, `crates/fh6-kit/src/shaders/fluid.wgsl`, `crates/fh6-kit/src/optics.rs` (CIE fit of Wyman, Sloan and Shirley 2013)

**Bioluminescence**
- Latz Laboratory abstracts (Latz, Case and Gran 1994, L&O 39:1424; Latz and Rohr 1999, L&O 44:1423; Rohr et al. 1998, JEB 201:1447; Rohr et al. 1997, Phys. Lett. A 228:408; Latz and Lee 1995, J. Phycol. 31:120): https://www-archiv.fdm.uni-hamburg.de/b-online/library/bioluminescence/Abstracts.html
- Latz Laboratory, "Dinoflagellate Bioluminescence": https://www-archiv.fdm.uni-hamburg.de/b-online/library/bioluminescence/Dino_bl.html
- Cussatlegras and Le Gal 2005, NPG 12:337: https://npg.copernicus.org/articles/12/337/2005/npg-12-337-2005.pdf
- "Shear-stress dependence of dinoflagellate bioluminescence", Biol. Bull. 212:242 (2007): https://pubmed.ncbi.nlm.nih.gov/17565113/
- Latz et al. 2008, microfluidic latency: https://escholarship.org/uc/item/49m3z9fd
- Valiadi and Iglesias-Rodriguez 2013, Microorganisms 1:3: https://pmc.ncbi.nlm.nih.gov/articles/PMC5029497/
- Maldonado and Latz 2007, Biol. Bull. 212:242–249 (authors confirmed 2026-12-01): https://www.researchgate.net/publication/6272174_Shear-Stress_Dependence_of_Dinoflagellate_Bioluminescence
- Jalaal, Schramma, Dode, de Maleprade, Raufaste and Goldstein 2020, Phys. Rev. Lett. 125, 028102: https://arxiv.org/abs/2003.08427
- Kumar and Picardo 2025, Phys. Rev. Fluids (Letter): https://arxiv.org/abs/2509.13273
- Stokes, Deane, Latz and Rohr 2004, "Bioluminescence imaging of wave-induced turbulence", J. Geophys. Res. 109, doi:10.1029/2003JC001871 (record only: https://earthref.org/ERR/74119)
- Shear-rate convention: https://en.wikipedia.org/wiki/Shear_rate and https://en.wikipedia.org/wiki/Generalized_Newtonian_fluid
- Repo, measured fluid cost: `docs/perf/render-kit.md`, `docs/kit/README.md` (Fluid line)
- Not read today (leads): Latz et al. 2004 pipe-flow paper on four species (ResearchGate PDF returned 403); Eckert and Reynolds 1967, "The wave form of luminescence emitted by Noctiluca", J. Gen. Physiol. 50:2211 (bot check); Biggley et al. 1969, J. Gen. Physiol. 54:96 (abstract only).

**Telemetry**
- Forza Horizon 6 Data Out documentation: https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation
- Repo: `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs` (`Signals`), `docs/TELEMETRY_USAGE_MATRIX.md`

**Photographs**
- Wikimedia Commons, "Water alit by bioluminescent organisms": https://commons.wikimedia.org/wiki/Category:Water_alit_by_bioluminescent_organisms (R1 to R9 file pages as listed in §2)
- NASA APOD 2015 April 24: https://science.nasa.gov/image-article/apod-2015-april-24-blue-tears-and-the-milky-way/

## 11. Pre-build check (orch-psychedelic, 2026-12-01)

Done for the build thread before step 2. Findings and yes/no only.

### 11.1 Facts corrected or confirmed today
- **Corrected:** R1's location. The Commons page names no beach (§1).
- **Corrected:** the fluid cost. The measured cost of a 256 × 128 kit step is 0.281 ms p50 and 0.694 ms p99 (submit to idle, an upper bound), not "well under 0.1 ms" (§8, §11.4).
- **Corrected:** the splat's peak shear in the row's form is 1.7155·F/R, not 1.2131·F/R; 1.2131 is the general form (§4.2).
- **Corrected:** blue noise is not a library gap; `assets/glass/blue_noise_128.png` exists (§8).
- **Confirmed, Cited:** the thresholds of Latz 1994 (1 dyn/cm² = 0.1 Pa, light ∝ about stress²), Latz and Rohr 1999 (0.3 Pa), Rohr 1998 (0.1 Pa) and Cussatlegras and Le Gal 2005 (0.7 ± 0.27 Pa). The 2007 paper is Maldonado and Latz. Flash 0.1 to 0.5 s and peak about 472 nm (Latz lab page); about 475 nm (Valiadi and Iglesias-Rodriguez; Jalaal et al. 2020 as quoted).
- **Added, Cited:** steady laminar shear barely triggers P. noctiluca; the response follows an erf, a Gaussian spread of thresholds; the light depends on the rate of deformation (Jalaal 2020; Kumar and Picardo 2025) (§4.4).
- **Confirmed, Computed by hand:** γ̇ = √(2 S:S) is the convention that gives s for simple shear; the factor 4 holds when the field is divergence-free; rigid rotation gives 0, pure shear s, pure strain 2a; Lamb–Oseen peak 0.0950 at 1.339 r_c. The exact projection cannot add energy (a theorem); the discrete kit projection only approximately (§4.6).
- **Task brief's "about 1 Pa":** right for Pyrocystis (0.6 to 0.7 Pa), about 3 to 10 times high for Lingulodinium (0.1 to 0.3 Pa). The catalog brief's 0.01 to 0.1 Pa stays 10 times low.

### 11.2 Five-golden inspection (DESIGN_BAR §1)
Read at 1:1 from `tests/golden/images/` on 2026-12-01 (mid cruise).
- **LiquidGlass_02_mid_cruise:** the gear lens is the brightest, largest object, with a crisp dark-field rim and black all round. Ours must match that lens: thin rims, a dark inside, the light under the glass, nothing behind the numeral.
- **PorscheAnalog_02_mid_cruise:** every part is real hardware with depth and material. The 13 photophores are the one place this dash can show material: a lens over a silvered cup at 12 × 30, never grey beads (the audit's finding).
- **BoschDdu_02_mid_cruise:** strict grid and labelled tiles; nothing floats. Ours must put gear, speed and the two wings' scales on one centre axis with mirrored, equal tick spacing, and labels in Titillium caps.
- **Gt7HoodPro_hood_02_mid_cruise:** dark until alert and a small lit area. Ours must keep the lagoon black at a cruise and the photophores dark (but shaped) until the shift band.
- **RetroCyber_02_mid_cruise:** emission reads as light from a cavity (glow, ghost segments). The plankton light must read as emission with grain, not as painted colour, and only the wings may bloom.

### 11.3 Kit & Prebuild Reuse Gate
- `KPR1`: yes. No `assets/clusters/abyssal_shear_bloom/` folder and no `manifest.json`; `PREBUILD.md` line 25 lists the dash among those that "draw their figure from the model". The Drive `prebuild/` folder was not opened.
- `KPR2`: yes. Mapping: `fh6_kit::Fluid` (two instances: one wing sim drawn mirrored, one lagoon; each its own `FluidConfig`), `Images::register_view` for the emission texture, `OpticalGlass` for the gear lens (computed from the outline), `Pool` for the gear and speed dimming pads, `anim::Spring`/`Hysteresis`/`Strobe` for the tip, photophores and limiter, `logo::CarLogo` for the logo zone. Not used: `particles` (the sparks come from the threshold, not particles), `noise` (noise never draws the figure).
- `KPR3`: yes. `HeroGear` (gear), `TabularSpeed` (speed), `ShiftLights` with `shift::draw_pod` (`PodShape::Pill`, vertical) for the photophores, `ribbon::PathRibbon` for the exact jet tip along each wing's centre line, `bezel::lit_rim`, `bezel::over_clear` and `bezel::level_alpha` for the 1 px rims over transparent pixels, `VirtualLight` for the G-driven rim light, `label::micro_label` and the logo zone, `housing::shown` for the rims, `review::Driver` for the sequence. `liquid.rs` is not used: it draws a metal surface, and this dash has no surface.
- `KPR4`: NOT ASSESSED (no recipe yet). The photophore lens and cup should come from `tools/asset-forge/src/hero/` materials (sapphire, LED cap and polished metal in the `blender-hero-assets` cookbook) and `part.rs`, not new bpy strings.
- `KPR5`: yes, with these departures written down: (1) a read-only velocity view on `Fluid`; (2) a host hook so the step records into the frame's encoder; (3) the dash's own emission pass. Reasons in the findings.
- `KPR6` to `KPR9`: NOT ASSESSED (closing and pre-cloud stages).
- Findings:
  - `crates/fh6-clusters/src`: no dash on `main` uses `Fluid` or any compute pass yet. Route (c) has never run inside a dash.
  - `crates/fh6-kit/src/cluster.rs`: `FrameInput` carries no device, queue or encoder; `Setup` lends `&Device` and `&Queue` only while the cluster is built. So `update` can only step the sim by keeping its own device and queue and calling `step_submit`, which creates a command encoder every frame. That is a heap allocation inside wgpu, and `dash_gates`' `warm_frames_do_not_allocate` measures `update` and `draw`. Expected: the gate fails. Smallest fix (shared code, coordinator): a host hook such as `Cluster::encode(&mut self, queue, encoder)` that the host calls with the frame's encoder before drawing.
  - `crates/fh6-kit/src/fluid.rs`: only `dye_view` is public; the velocity ping-pongs between two textures. The shear needs the velocity. Smallest fix (shared, coordinator): read-only access to both velocity views and the current index. Then the rest stays in the dash (route c): one pass per sim computes γ̇ with no-slip ghost cells at the walls, advects and decays its own emission field, and one pass writes a draw-resolution emission texture (600 × 180 for the wing, drawn mirrored; 900 × 80 for the lagoon) with the blue-noise sparks at native pixels. The other route, folding the source into `advect_dye`, saves those dispatches but changes the shared shader and its `Params` (only two spare floats; a test asserts the size).
  - `assets/glass/blue_noise_128.png`: reuse; no new blue-noise asset.
  - `still_water_sheen` and `wet_asphalt_ripple`: masters only (`"runtime": []`); a runtime file is the dash's own job if it uses one.

### 11.4 GPU cost against 0.5 ms per cluster at 3840 × 2160
- **Dispatches (Computed):** one step at 12 Jacobi iterations, no vorticity = 1 splat + 1 divergence + 1 warm start + 12 + 1 gradient + 1 advect velocity + 1 splat dye + 1 advect dye = 19 per sim. Wing (160 × 48, 120 workgroups) and lagoon (224 × 24, 84 workgroups) = 38, plus about 4 for the dash's emission passes: about 42.
- **Work:** 12,160 sim cells plus about 180,000 emission pixels. The ALU is negligible; on grids this small the cost follows the dispatch count.
- **Time (Our reading, from the measured 31-dispatch step):** 0.281 ms / 31 ≈ 9 µs per dispatch as an upper bound (it includes submission), about 3 to 4 µs as a guess for small back-to-back dispatches. So the sims cost **0.13 to 0.38 ms**. The kit samples draw at 0.17 to 0.26 ms GPU at 4K. **Total 0.30 to 0.64 ms: the budget is not met on paper at the upper end.**
- **Levers, in order:** (a) skip a sim's step when it has had no forcing and its emission is 0 for 1 s, so the lagoon costs nothing at a steady cruise and both sims cost nothing when parked or dimmed (the DESIGN_BAR §5 parked check); (b) 8 Jacobi iterations with the warm start, 15 dispatches per sim; (c) step the lagoon at 30 Hz; (d) bloom on the wings' tips only. With (a) and (b), a cruise is about 17 dispatches, 0.06 to 0.15 ms.
- **Proof needed:** `bench-render` GPU timestamps (not submit-to-idle) at active, cruise and parked, p50 and p99, before the board is frozen.

### 11.5 Siblings, and the repeated skeleton
This is the catalog's only live Navier–Stokes simulation. Its figure is thin emissive lines and sparks on black, with dark eddy cores, that exist only while the water is torn. `KineticLiquidMetal` is one solid chrome drop with a computed rainbow film: a surface that reflects, many hues, always visible. `ChronoMultiverse` is a black solid (ferrofluid spikes) seen only by its highlights along a crown arc: geometry that stands, not flow that moves. `AeroSmokeTunnel` draws closed-form streamlines in dim ink round a car; this dash never draws a streamline. `IsochromaticLoadPath` draws closed fringe loops, `HarmonographDrive` one pen curve, `AuroraVeil` vertical rays, `CymaticResonanceField` grains on still nodal lines. In Abstract, `SuminagashiMarble` pushes concentric rings with exact area-preserving maps on still water, `FaradayMandala` stands a symmetric wave crystal in a round dish and `LiquidMorph` joins glass drops: all symmetric and calm at a steady input, where this dash is asymmetric and goes black. The thumbnail risk is the strip of water under the gear, which `AeroSmokeTunnel` (flow window) and `SuminagashiMarble` (tray) also have; the upswept gull wings are what must carry the thumbnail, so they stay the largest lit object.

**The skeleton (audit, 2026-12-01: centre lens, plain speed right, bead row above, wordmark below).** The brief repeats two of the four: a gear lens in the centre and a 13-lozenge row above at y −296. Speed below the gear and the paddles already differ. Proposal for the board (Our reading):
- **Photophores on the wings, not above them.** Six lozenges along each wing's upper rim and one at the apex over the lens, filling from the wing tips inward: real photophores sit in rows along a fish's flank, and the separate bead row disappears.
- **The gear lens is the jets' source.** Both jets leave from the lens, so the lens is part of the figure, not an object floating in black.
- **Tach numerals on each wing's lower rim,** mirrored, so the wings are the instrument.
- **Speed in the lagoon.** Speed sits in the lagoon's middle on a dimming pad, over water that is usually still and black; the four paddles sit at the lagoon's ends (front pair at the top of each end, rear pair below), so slip lights the ends while the speed stays over black.
- **The logo zone etched into the lagoon's lower glass rim,** not floating below it.

### 11.6 Open questions
1. The host encoder hook and the allocation gate (coordinator; §11.3).
2. A read-only velocity view on `Fluid` (coordinator; §11.3).
3. If no hook comes: are `wgpu::Device` and `wgpu::Queue` `Clone` in wgpu 30, so a cluster can keep them? Unverified; check with context7.
4. Steady flanks or flanks that answer to change (§9, item 11).
5. Emission law: p = 1, p = 2 or the erf of Gaussian thresholds (§9, items 5 and 12).
6. Photophore anatomy (lanternfish rows, lens, reflector, pigment collar) still has no source.
7. Budget fallback: the brief's flipbook breaks rule 5 unless it is the same model; a closed-form point-vortex lagoon (Lamb–Oseen pairs, γ̇ computed exactly) would be the same physics at lower cost. The lead decides.
8. Default palette primary #00A0FF, and what a red-family random primary does (§6).

### 11.7 What the build thread can skip
- Re-deriving γ̇, its convention, and the test values of §4.2 and §4.8: done twice (2026-11-28 numerically, 2026-12-01 by hand and `awk`). Put them straight into Rust unit tests.
- Re-checking the thresholds, flash time and wavelength: all Cited on 2026-12-01 (§4.4, §4.7).
- The reference search: ten links with licences are in `D:\FH6\dashes\abyssal_shear_bloom\references\SOURCES.md`; the benchmark stays R1.
- The five-golden inspection for step 1 (§11.2).
- The prebuild and blue-noise inventory (§11.3): there is no prebuild, and the blue noise exists.
- The telemetry status of slip, rumble and puddle: decoded at check C (§5).
- Do not skip: the bench of §11.4, and asking the coordinator for the two kit changes before step 6.
