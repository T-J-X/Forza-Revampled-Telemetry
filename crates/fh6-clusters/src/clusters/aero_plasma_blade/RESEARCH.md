# AeroPlasmaBlade: research note

Build #55, catalog row 25, category Sci-Fi, Target `concept`, family Sci-Fi (FUI / film dialect), view hood only, a rebuild. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 in the source linked (section 10 lists every URL). **Computed** means worked out here with `python3 -I` and numpy or scipy from cited equations; the inputs and outputs are given so step 1 can re-run them. **Our reading** is a conclusion for this dash, open to the direction check. **Unconfirmed** means it was not read in a source today and step 1 must check it.

## 1. The benchmark

A `concept` dash names one real object for the visual review. **Ours is Henri Werlé's ONERA water-tunnel photograph of the leading-edge vortices over a slender delta wing**, as reproduced in the eFluids gallery ("Vortex break-up on a delta wing at high incidence", from his collection *Courants et Couleurs*, ONERA 1974; **Cited**). ONERA's own history page says his hydrodynamic-tunnel visualisations "are a reference for the description of flows" (**Cited**, ONERA, 1963 to 1983). The NASA F-18 HARV smoke photographs (Dryden with Langley, NIX EC89-0096-149) are the second reference: the eFluids caption itself says the water-tunnel picture "was quite similar to that observed by NASA during flight tests" (**Cited**).

What makes it recognisable:
- B1. **Two tight dye spirals that start at the apex and run along both leading edges**, growing as they go back. On a sharp-edged slender delta "air spills up round the leading edge" and "flows inwards to generate a characteristic vortex pattern over the upper surface" (**Cited**, Wikipedia "Delta wing", vortex lift). The vortex is born at the apex and fed all along the edge, so it is thin at the nose and fat at the trailing edge (**Our reading**, consistent with the conical vortex in the Commons CFD figure, reference 3).
- B2. **A burst point.** At high incidence each core "bursts" into a wider turbulent wake, and the burst point moves upstream from behind the trailing edge toward the apex as incidence grows (**Cited**, Commons CFD file description, which quotes wind-tunnel data: breakdown at about 68% of root chord at 23° on the NASA 65° delta, and first reaching the trailing edge near 19°, Wentz and Kohlman 1968). The burst is the most photographed feature of Werlé's delta pictures (**Our reading**; the eFluids caption says break-up causes a lift drop and buffeting).
- B3. **Coloured dye filaments on a dark field, the wing itself almost invisible.** The model is a thin flat plate and the picture is about the coloured lines, not the skin (**Our reading** of the water-tunnel genre; the exact dye colours of HW009 are not stated on the page, unconfirmed).
- B4. **Planform drawn by its edges.** The outline of a slender delta, or Concorde's ogival delta, which "incorporates this forward extension into the profile of the wing" (**Cited**, Wikipedia "Delta wing"), is what the brief's 1 px rims and three spars stand for.

The brief's plasma "discharge line" is not in the benchmark: it comes from a second real object, the surface dielectric-barrier-discharge (DBD) plasma actuator (section 4.4), whose glow forms "along the border of the electrode that is left exposed" (**Cited**, Portugal et al. 2022). The review measures the vortex figure against Werlé and the edge glow against DBD photographs. No better real target was found: no production car or aircraft display shows vortex lift.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: Werlé, vortex break-up on a delta wing at high incidence (ONERA water tunnel, dye) | not known (the page's image; PC opens the page) | https://efluids.com/efluids/gallery/gallery_pages/HW009/text.jsp |
| 2 | Werlé, wall flows on a delta wing model (ONERA hydrodynamic tunnel) | not known (figure on the page) | https://www.onera.fr/en/history/onera-70-years-1963-1983-expansion |
| 3 | CFD: leading-edge vortex breakdown over a 65° delta at 15°, 25°, 35°; streamlines spiralling in intact cores, tangled after the burst (CC0) | https://upload.wikimedia.org/wikipedia/commons/e/e5/CFD_visualisation_of_leading-edge_vortex_breakdown_over_a_65%C2%B0_delta_wing.png | https://commons.wikimedia.org/wiki/File:CFD_visualisation_of_leading-edge_vortex_breakdown_over_a_65%C2%B0_delta_wing.png |
| 4 | NASA F-18 HARV: smoke marks the vortex along the leading-edge extension at high alpha (public domain) | not known (DVIDS download needs a login; PC uses the page image) | https://www.dvidshub.net/image/711308/f-18-harv-smoke-and-tuft-vortex-flow-visualization-along-leading-edge-extension |
| 5 | F/A-18C: vapour in the LEX and wingtip vortices (public domain) | https://upload.wikimedia.org/wikipedia/commons/a/a8/FA-18C_vapor_LEX_and_wingtip_1.jpg | https://commons.wikimedia.org/wiki/File:FA-18C_vapor_LEX_and_wingtip_1.jpg |
| 6 | NASA Langley Vortex Facility: a model just through a smoke sheet, trailing vortices rolled up (public domain) | https://upload.wikimedia.org/wikipedia/commons/d/da/Model_in_Vortex_Facility_-_GPN-2000-001288.jpg | https://commons.wikimedia.org/wiki/File:Model_in_Vortex_Facility_-_GPN-2000-001288.jpg |
| 7 | DBD plasma actuators for airflow control (CC BY-SA 4.0) | https://upload.wikimedia.org/wikipedia/commons/2/26/DBD_plasma_actuators2.tif | https://commons.wikimedia.org/wiki/File:DBD_plasma_actuators2.tif |
| 8 | "Glow of plasma actuator discharges" on Wikipedia; one of these two files (which one is unconfirmed, PC checks) | https://upload.wikimedia.org/wikipedia/commons/1/1e/Plasma_actuator1.tiff and https://upload.wikimedia.org/wikipedia/commons/e/ef/Power_Plasma.tiff | https://en.wikipedia.org/wiki/Plasma_actuator |
| 9 | Corke, Post and Orlov: Fig. 1 bottom, the blue glow over the covered electrode at 1 atm; Fig. 32, blue plasma in Mach 1.4 flow | not known (figures in the PDF) | https://www3.nd.edu/~tcorke/w.ExpFluidsArticle/ExpFluids_plasma_2.pdf |
| 10 | Portugal et al.: Fig. 2C and 2G, ICCD views of streamers (positive slope) and the diffuse corona-spot glow (negative slope); Fig. 3B, top views with the electrode edge dotted | not known (figures on the page) | https://www.frontiersin.org/articles/10.3389/fphy.2022.923103/full |
| 11 | Lamb-Oseen vortex velocity profile | https://upload.wikimedia.org/wikipedia/commons/7/71/Lamb-Oseen_vortex.svg | https://commons.wikimedia.org/wiki/File:Lamb-Oseen_vortex.svg |
| 12 | Lamb-Oseen vortex animation (core spreading in time) | https://upload.wikimedia.org/wikipedia/commons/0/0d/Lamb%E2%80%93Oseen_vortex_animation.gif | https://commons.wikimedia.org/wiki/File:Lamb%E2%80%93Oseen_vortex_animation.gif |
| 13 | Polhamus TN D-3767: Fig. 6 (K_p against aspect ratio) and Fig. 9 (K_v against aspect ratio) | not known (scanned figures) | https://ntrs.nasa.gov/api/citations/19670003842/downloads/19670003842.pdf |

Drive `references` folder: https://drive.google.com/drive/folders/13-dwByaTrxWv1ZOu41qUroy-1NWqaW3x (holds `SOURCES.md`; no image bytes were saved, the PC fetches the URLs above).

## 3. How the real thing behaves, with motion notes

The benchmark is a flow, so "states" are flow regimes; the dash's states map onto them.

| State | Real behaviour (source) | Dash behaviour (Our reading) |
|---|---|---|
| Start-up | A DBD lights within one AC cycle: the plasma "sweeps out" from the exposed-electrode edge over the covered electrode at roughly 150 to 200 m/s (**Cited**, Orlov 2006, plasma sweep velocity; not the wind speed). | Ignition sweep (TOKENS: 350 ms up, 300 ms down, first `race_on` only): the discharge runs apex to tips and back. Gear and speed live from frame 1. |
| Idle | At a distance the discharge "gives the impression of a steady glow" (**Cited**, Portugal et al.). Low incidence: vortices weak, cores intact. | Discharge at idle steps only, steady. Streamlines still; nothing moves outside telemetry regions. |
| Cruise | Vortex lift is a growing share of lift as incidence rises (section 4.1). | Discharge length follows rpm in 20 discrete steps per side; streamline dashes advect with distance. |
| Pull to the limiter | Breakdown point moves upstream as incidence rises (**Cited**, reference 3). | MODEL option: burst station creeps from behind the trailing edge to a fixed chord station with rpm (section 7). |
| Limiter | Above a threshold voltage the actuator saturates; "the onset of saturation can visually be correlated by the inception of filamentary discharge events" (**Cited**, Wikipedia "Plasma actuator"). | Only the crown strip strobes (10 Hz, 50% duty). The edge switches to a frozen filament texture, steady. Tip spirals steady in the shift colour. |
| Gear change | Not applicable to the benchmark. | Discharge falls back to the new rpm; apex chevron 1-frame 60% rim flash (brief, TOKENS). |
| Braking | Not applicable. | Decelerating airflow: streamline dash speed falls with speed, nothing flashes. |
| Drift / lateral G | A wing in sideslip: the windward leading edge's vortex strengthens and the leeward one bursts first (**Unconfirmed**, step 1 searches delta-wing sideslip vortex asymmetry, for example NASA Langley water-tunnel reports). | Streamlines swing to β; the leeward tip shows dashed separated flow (brief). |
| Reverse / neutral | None. | Neutral: discharge at idle, gear "N". Reverse: streamlines flow the other way (v_z < 0), gear "R". |
| Shut-down | DBD stops within one cycle. | Stale stream: the host hides the dash in one frame (AGENTS rule 9). |

Timescales worth keeping: a streamer forms and dies in "a few to hundreds of nanoseconds" (**Cited**, Portugal et al.), far below one frame, so any visible flicker on the edge would be invented, not physics. Draw the glow steady.

## 4. The maths and physics

### 4.1 Polhamus suction analogy (catalog row confirmed)
C_L = K_p sin α cos²α + K_v cos α sin²α (**Cited**, Polhamus 1966, TN D-3767, Eq. 15, "the sum of the potential- and vortex-lift estimates"). K_p is the small-angle lift-curve slope from lifting-surface theory (his Fig. 6). K_v = (K_p − K_p² K_i) ÷ cos Λ, with K_i the induced-drag factor; with elliptic loading K_i = 1 ÷ (πA) (**Cited**, arXiv 2609.15957, Eq. 3 and Eq. 32, restating Polhamus Eq. 13). K_v rises "from about 3.14 at A = 0 to about 3.45 at A = 4" (**Cited**, Polhamus via the same paper and the NTRS PDF).

Values for a 55° delta (A = 2.8008):
- Anchor: for a 60° delta (A = 2.31) the chart reading is K_p = 2.45, K_v = 3.21 (**Cited**, PSAS canard aerodynamics page, read from Polhamus's reference). Check: (2.45 − 2.45² ÷ (π × 2.3094)) ÷ cos 60° = 3.245 (**Computed**), within 1% of 3.21.
- **K_p(55°) ≈ 2.81, K_v(55°) ≈ 3.33** (**Computed**, an estimate, not a chart reading). Method: the DATCOM / Helmbold lift slope 2πA ÷ (2 + √(4 + A²(1 + tan²Λ_c/2))), with tan Λ_c/2 = tan Λ_LE − 2/A, gives 2.5675 at 60° and 2.9426 at 55°; scaling by the 60° chart ratio 2.45 ÷ 2.5675 = 0.9542 gives 2.8079; then K_v = (2.8079 − 2.8079² ÷ (π × 2.8008)) ÷ cos 55° = 3.3332. A linear read of Polhamus's K_v trend at A = 2.8 gives 3.357, so 3.33 is consistent. **Step 1 reads Fig. 6 and Fig. 9 of the TN** and replaces these if they differ by more than 0.05.
- Test values with K_p = 2.81, K_v = 3.33 (**Computed**): α = 10°: C_L = 0.5721 (vortex share 17.3%); α = 15°: 0.8940 (24.1%); α = 20°: 1.2147 (30.1%); α = 25°: 1.5145 (35.6%).

### 4.2 Aspect ratio (catalog row confirmed, but the drawing does not match it)
A pure delta has AR = 4 ÷ tan Λ. Λ = 55° gives **2.80083** (**Computed**; the row's 2.801 is right).

**Geometry conflict (catalog correction needed).** The brief says the planform is 1700 × 380 px with a 55° sweep, seen from above. A top-down 55° delta with an 850 px semi-span needs a root chord of 850 × tan 55° = **1213.9 px**; a 55° delta 380 px deep spans only **532.2 px** (**Computed**). The 1700 × 380 box drawn flat has an edge angle of atan(380 ÷ 850) = **24.09°**, an AR of 8.95: a gently swept wing, not a slender delta, and the Polhamus model would not describe it (**Computed**). Two honest ways out (**Our reading**, departure 1):
- (a) **Recommended: a 55° delta seen in perspective from behind and above**, like a delta flying ahead of the car down the road. Foreshortening of 380 ÷ 1213.9 = 0.3130 is a camera elevation of **18.24°** (**Computed**, sin ε = 0.3130). The model stays 55° and AR 2.801, the box stays 1700 × 380, apex up and tips low as the brief says, and the hood view gets a real vanishing direction (HMI rule 5).
- (b) Keep it flat and write the true sweep (24.1°) into the brief; the maths row then has to change to a high-AR wing. Not recommended.

### 4.3 Vortex figures (catalog row confirmed, one wording fix)
- **Lamb-Oseen core.** v_θ(r) = Γ ÷ (2πr) × (1 − exp(−r² ÷ (4νt))). dv/dr = 0 gives exp(x) = 1 + 2x with x = r² ÷ (4νt), so x* = 1.256431, **r_max = 1.120906 √(4νt)** (= 2.241813 √(νt)), and v_max = 0.715332 × Γ ÷ (2π r_max) (**Computed**, scipy brentq; the row's 1.1209 is right). Test: Γ = 1, ν = 1, t = 1 gives r_max = 2.241813, v_max = 0.0507842.
- **Wound line.** A point vortex turns fluid at radius r at ω = Γ ÷ (2πr²), so a dye line laid along a radius at t = 0 is at θ = Γt ÷ (2πr²) after time t, that is **r = √(Γt ÷ (2πθ))**, a lituus (r²θ constant) (**Computed** from the point-vortex field). Test: Γ = 2π, t = 1: θ = 1 gives r = 1.00000; θ = π gives 0.56419; θ = 2π gives 0.39894; θ = 4π gives 0.28209. **Wording fix:** the row calls it "a streak", but a streakline from a fixed dye port in a steady point vortex is just a circle; the lituus is a **material line (timeline)** released along a radius. The row should say "a dye line released along a radius". (**Our reading**; the lead reports it.)
- **Regularised spiral.** At r → 0 the point-vortex winding is infinite. Inside a Lamb-Oseen core θ(r) = Γt ÷ (2πr²) × (1 − exp(−r² ÷ (4νt))) tends to Γ ÷ (8πν), finite (**Computed**: Γ = 2π, ν = 0.01, t = 1 gives θ(0) = 25.0 rad, θ(0.1) = 22.12, θ(0.5) = 3.992 against the point-vortex 4.000). The dash should draw this form so the spiral centre does not alias into a blob at 4K.

### 4.4 DBD plasma actuator: what is physics and what is palette
| Fact | Source | Physics or palette |
|---|---|---|
| Plasma forms along the exposed-electrode edge and spreads over the covered electrode, never beyond its end | **Cited**, Portugal et al.; Corke, Post and Orlov; Orlov 2006 | Physics: the glow is a thin band on one side of a sharp edge, so one-sided halo, not a symmetric neon tube |
| Extent about 2 to 12 mm, growing roughly linearly with voltage, not with frequency | **Cited**, Orlov 2006 (Fig. 2.7) and Corke et al. (Fig. 9) | Physics: band width can follow a drive (boost or rpm) |
| Typical drive 5 to 20 kV peak-to-peak at 3 to 15 kHz; optimum near 5 kHz on Kapton, 1 to 2 kHz on thick dielectrics | **Cited**, Orlov 2006; Corke et al. | Physics, and invisible: kHz is far above any frame rate |
| "The ionized air appears blue", uniform to the eye, very faint ("requiring a darkened space to view by eye") | **Cited**, Corke et al. | Physics: blue to violet, low luminance. Corona in air in general is "a bluish or magenta glow" (**Cited**, Wikipedia "Corona discharge"). The emitting bands (nitrogen second positive system, near UV) are **unconfirmed** today |
| Streamers on the rising voltage slope, a diffuse glow of many corona spots on the falling slope | **Cited**, Portugal et al. | Physics: filaments are a time-resolved (ICCD) view; the eye sees the average |
| Induced wall jet 1 to 10 m/s; "still less than 10 m/s" at the maximum | **Cited**, Portugal et al.; Wikipedia "Plasma actuator" | Physics: it nudges the boundary layer; it cannot make the big vortices |
| 6 px core, neon halo, 24 px bloom at 0.12 | Family spec (three-term neon) | Palette and family style. The brief's discharge colour is a palette role, so a red or green palette is allowed; the "true blue" is an option (departure 4) |

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Discharge length, 20 steps per side | `rpm`, `idle_rpm`, `max_rpm` | verified | n = floor(20 × clamp((rpm − idle) ÷ (max − idle))), with a 1-step hysteresis (section 6) |
| 1000-rpm ticks on each edge | `max_rpm` | verified | floor(max ÷ 1000) ticks along each edge; every 5th long when max ≥ 12,000 |
| Crown strip, 16 pods | `rpm` against `Signals.shift_rpm` | verified | standard shift-light ladder; strobes at the limiter only |
| Gear glyph | `gear` | verified | R, N, 1 to 10+ |
| Speed (B612 Mono) | `speed` with `Signals.unit` | verified | 0.6 hysteresis (TOKENS) |
| Streamline angle β | `velocity` (v_x, v_z) via `Signals.slip_deg` | verified (local velocity) | β = atan2(v_x, v_z); hidden below 5 m/s with a 120 ms fade |
| Streamline dash advection | `race_progress` (`distance_traveled`) | decoded, offset confirmed at check C | phase = distance mod dash pitch; fallback ∫ speed_ms dt (verified) |
| Tip droop, up to 12 px (aero-load proxy, labelled MODEL) | `suspension` (normalised travel, left pair and right pair) | decoded, offset confirmed at check C | droop_L = 12 × mean(fl, rl) normalised to the car's resting value; fallback: roll proxy from `g_lat` (verified) |
| Which side separates | `tyre_slip` front against rear | decoded, offset confirmed at check C | rear |α| > front |α| + 2°: oversteer, the leeward tip peels; else understeer; fallback: countersteer test, sign(β) ≠ sign(steer) with |β| > 5° (verified) |
| Discharge core brightness | `boost` | verified | 0.7 + 0.3 × clamp(boost ÷ peak boost seen); NA cars stay at 0.7 |
| Light azimuth on rims and spars | `g_lat` (felt G) | verified | family G light |
| Tip vortex spirals (shift) | `rpm` ≥ shift rpm | verified | lituus of section 4.3, regularised, steady |
| Incidence α for the vortex model (new, MODEL) | `rpm` fraction | derived | α = 5° + 20° × rpm fraction; spiral tightness and burst station from α (section 7) |

Spare decoded inputs that suit the figure (all "decoded, offset confirmed at check C"): `pitch_roll_rate` and `orientation` pitch could tilt the perspective camera by a degree or two in a crest; `torque` (fallback power × 60 ÷ (2π rpm)) could drive the discharge band width (more torque, wider plasma, as more voltage widens a real DBD).

### What the game cannot send
The benchmark is a flow picture, so the missing parts are flow quantities, not car menus.
1. **Angle of attack of a wing.** A car has no wing incidence in the packet (body pitch is a few degrees at most). **Replacement (recommended): incidence as an rpm-driven MODEL** (α = 5° to 25°), so the vortex share of lift grows 9% to 36% (section 4.1) and the spirals tighten toward the limiter; labelled MODEL. Second: incidence from longitudinal G (verified), nose-up under acceleration.
2. **Air density, Mach number and Reynolds number.** **Replacement: Mach = speed ÷ 343 m/s** as a shy micro-label under the speed (derived, labelled as sea-level standard; the 343 m/s constant is unconfirmed today and step 1 cites it). Second: none needed.
3. **Wind.** The game sends no wind. **Replacement:** the streamlines show car-relative flow only, honestly from v_x and v_z; an optional rumble-strip or puddle "turbulence" (decoded, check C) briefly roughens the leeward streamlines.
4. **Actuator voltage and frequency.** **Replacement (recommended): boost or torque as "voltage"** for the band width (section 4.4: extent grows with voltage). Second: throttle.
5. **Dye colour.** Water-tunnel dye has no telemetry. **Replacement:** dye colour = palette secondary at rank 4 luminance, never glowing (family rule: don't glow ranks 4 and 5).

## 6. Edge cases
- **Max rpm 0 or tiny, idle near max:** guard the division; if max − idle < 500, show idle steps only and hide the ticks.
- **12,000+ rpm:** up to 12+ ticks per edge; keep 1000 rpm spacing, make every 5th long. **Diesel at 4,500:** 4 ticks per edge, steps still 20.
- **EVs:** single gear, idle 0, odd rpm: steps from rpm ÷ max; gear "1" or "D" as the kit decides; boost 0 keeps the core at 0.7.
- **Reverse:** β flips past 90° (v_z < 0): clamp the streamline swing to ±60° and draw flow from the trailing edge; gear "R". **Neutral:** "N", discharge at idle.
- **Gear above 10:** two-digit glyph fits the cap-190 fuselage at 0.8 scale (board checks).
- **mph and km/h, hp and kW:** units from `Signals`; no power readout in this brief.
- **Limiter bounce of about 50 rpm a frame:** 1-step hysteresis on the discharge (a step drops only when rpm is a half step below it), so the tip never twitches.
- **Spikes and crashes:** clamp β to ±60°, droop to 12 px, and smooth G for the light; a crash may trigger the family's 80 to 120 ms glitch event, never on the gear.
- **Airborne:** suspension goes to full extension: both tips droop fully; read it as unloaded wing, fine. Vertical G does nothing.
- **Stale or paused stream:** the host hides the dash; no fade-out animation.
- **Palette extremes:** discharge on the primary role; red stays reserved for the limiter; a dark primary keeps a 1 px brighter core. Random palettes: dye at rank-4 luminance whatever its hue.
- **Font swap:** gear and speed swap; B612 Mono stays tabular, the fallback must be tabular too.
- **Hood view only:** the envelope is (1920, 1760) with local box −880, −220, 1760, 400 (TOKENS). The 1700 × 380 planform leaves 30 px each side and 20 px in height, so the 24 px bloom and the tip spirals must sit inside the planform's box, not beyond the tips. At user scale 1.40 the planform is 2380 px wide (x 730 to 3110), inside the 160 px side margins (**Computed**).
- **Reduced flash:** strip strobe becomes a 2 Hz breath; the 1-frame apex flash becomes a 150 ms ease.
- **Colour-only cues:** oversteer and understeer differ by which tip peels (position), not colour; the shift state is spirals plus strip, not hue alone.

## 7. Signature moments
**Limiter** (only the crown strip strobes, 10 Hz at 50% duty; a 2 Hz breath in gentle mode):
- L1, the brief: both tips spin up steady wingtip-vortex spirals in the shift colour. Note that on a delta the big vortices are leading-edge vortices born at the apex (B1), so "wingtip" spirals are really the leading-edge vortices leaving the trailing edge.
- L2, **saturation (recommended with L1):** at the limiter the discharge band changes from smooth glow to a frozen filamentary texture (seeded once, steady, re-seeded at most every 500 ms), the real sign of a saturated actuator (section 3). Steady, so it adds no flash area.
- L3, **vortex burst:** with the incidence MODEL, the burst station moves upstream with rpm; at the limiter it holds at a fixed chord station (the CFD reference puts breakdown near 67% of chord at 25° on a 65° delta), the cores widen into dashed turbulence behind it.

**Gear change** (TOKENS: old glyph to 0.92 and fade in 50 ms, new from 1.12 with a 24 px slide, 1-frame 60% rim flash):
- G1, the brief: discharge falls back to the new rpm, apex chevron flashes once.
- G2, **re-strike (recommended):** the discharge goes out and re-lights from the apex edge to its new length in 80 ms, the way a real DBD sweeps out from the electrode edge each cycle (section 3).
- G3, **starting vortex:** a change of lift sheds a starting vortex at the trailing edge (Kelvin's circulation theorem; **unconfirmed** source today, step 1 cites a textbook). One small lituus curl leaves the trailing-edge centre and drifts down 60 px over 300 ms at rank-4 luminance.

## 8. What it needs from the 4K library
From the pre-build (PR #18 branch, `PREBUILD.md`, read through the GitHub connector): AeroPlasmaBlade is listed under "Dashes with nothing to pre-build" as procedural only by its brief, and there is no `assets/clusters/aero_plasma_blade/` on that branch. But the asset rules ask every dash for at least one bespoke ComfyUI and one bespoke Blender asset, visibly used, and "procedural-only clusters are not accepted" (`CLUSTER_PROMPT.md`). So the dash still needs bespoke assets.

Shared parts it can reuse: `antiglare_matte_grain` (SimInputTrace, SimPitWall) is not suitable (no screen face); ChronoEventHorizon's `accretion_shear_filaments` greyscale filaments could be trialled as a dressing inside the discharge band, never the figure; `shift_led_32_off` / `_on` for the 34 px crown strip only if the board accepts the size; B612 Mono and Saira Condensed in `assets/fonts/` (check B612 Mono is there; unconfirmed).

LIBRARY GAP: `dbd_filament_band_luma`, ComfyUI (SDXL base and refiner), seamless 4096 × 512 greyscale: a long-exposure surface-discharge band, a bright edge on one side fading into fine branching streamer filaments on the other, no hard frame; tinted by the palette in the kit and used for the limiter's saturated state (section 7, L2). Dressing only; the edge geometry stays SDF.

LIBRARY GAP: `delta_planform_kapton_strip`, Blender sprite set, the leading-edge electrode seen at the 18.24° view: a thin copper electrode on amber Kapton tape over a black glossy dielectric, rest plus the two G-swing keys, about 900 × 40 px per edge at 1:1 (2× master), straight so the kit can place it along each edge. Makes the "discharge line" a real piece of hardware. Blender hero library (copper and polyimide film materials; the library has no polyimide yet).

LIBRARY GAP: `lamb_oseen_winding_lut`, computed (CPU, exact), 1024 × 1, 16-bit linear: θ(r) ÷ θ(0) for the regularised winding of section 4.3, so the spiral SDF reads a table instead of an exp per pixel. asset-forge `prebuild` computed map, tested against the section 4.3 values.

LIBRARY GAP: `dye_filament_luma`, ComfyUI, seamless 2048 × 256 greyscale: one soft water-tunnel dye filament with slight diffusion at its edges, for dressing the nine streamlines at rank-4 luminance. Dressing only.

## 9. Departures and open questions for the board
1. **55° sweep in a 1700 × 380 box** is impossible top-down (section 4.2). Recommended: the 18.24° perspective view, which also gives the hood view its depth. The catalog brief needs its wording fixed ("seen from behind and above at 18°").
2. **Catalog maths row wording:** "a streak wound by a vortex" should read "a dye line released along a radius"; the numbers stand (section 4.3).
3. **Wingtip versus leading-edge vortices.** The physics puts the vortices along the leading edges from the apex. Recommended: draw the spirals as the leading-edge vortex cores leaving the trailing edge near each tip, so the brief's look stays and the physics is right.
4. **Discharge colour.** Real DBD is faint blue-violet; the brief's neon is palette. Recommended: palette primary by default, with an optional "true plasma" setting (blue-violet, lower luminance) in `config.extra`.
5. **One-sided halo.** Real plasma lies on one side of the electrode edge. Recommended: halo biased inboard (over the wing), a crisp 1 px edge outboard.
6. **Bespoke assets.** PREBUILD lists no kit, but the asset rules require one ComfyUI and one Blender asset (section 8).
7. **Crown strip span.** TOKENS asks for a strip span of at least 720 px. In the perspective planform the fuselage under the apex is narrower than that near the apex; the board decides whether the strip sits above the apex or lower down.
8. **Sibling distance.** SolarisWarpCore is two vertical columns with coil hoops and a bridge; NeuralCyberSynapse is one organic branching tree; ArcLadderCascade is a horseshoe of spark gaps. This dash is one wide, flat, symmetric arrowhead of light across the hood: at thumbnail size it reads as a glowing V. **Outside the category, AeroSmokeTunnel (Psychedelic) also swings smoke streamlines to β with dashes advected by distance**; to stay distinct, our streamlines stay rank 4 and short (over the wing chord only), and the vortex spirals and the discharge edge carry the identity. The direction check compares the two.
9. **Aviation HUD strokes** in the brief's references overlap F35HelmetHmd's look; keep only the stroke weights, no HUD symbology.
10. **Incidence MODEL** (section 5, item 1) is new; the board decides whether the burst station (L3) is drawn or left out for clarity.

## 10. Sources
Aerodynamics and maths
- Polhamus, E. C. (1966), NASA TN D-3767: https://ntrs.nasa.gov/api/citations/19670003842/downloads/19670003842.pdf
- An analysis of aerodynamic properties of delta wings (arXiv 2609.15957): https://arxiv.org/pdf/2609.15957
- PSAS, Canard aerodynamics (K_p, K_v for a 60° delta): https://archive.psas.pdx.edu/CanardAerodynamics/
- Wikipedia, Delta wing: https://en.wikipedia.org/wiki/Delta_wing
- Commons, CFD vortex breakdown over a 65° delta (with Furman and Breitsamter 2006 and Wentz and Kohlman 1968 cited in it): https://commons.wikimedia.org/wiki/File:CFD_visualisation_of_leading-edge_vortex_breakdown_over_a_65%C2%B0_delta_wing.png
- Commons, Lamb-Oseen vortex figures: https://commons.wikimedia.org/wiki/File:Lamb-Oseen_vortex.svg

Flow visualisation
- eFluids gallery, Werlé, vortex break-up on a delta wing: https://efluids.com/efluids/gallery/gallery_pages/HW009/text.jsp
- ONERA history, 1963 to 1983 (Werlé's hydrodynamic tunnels): https://www.onera.fr/en/history/onera-70-years-1963-1983-expansion
- DVIDS / NASA, F-18 HARV smoke along the LEX: https://www.dvidshub.net/image/711308/f-18-harv-smoke-and-tuft-vortex-flow-visualization-along-leading-edge-extension
- Commons, F/A-18C LEX vapour: https://commons.wikimedia.org/wiki/File:FA-18C_vapor_LEX_and_wingtip_1.jpg
- Commons, Langley Vortex Facility: https://commons.wikimedia.org/wiki/File:Model_in_Vortex_Facility_-_GPN-2000-001288.jpg

Plasma actuators
- Corke, T. C., Post, M. L., Orlov, D. M., SDBD plasma enhanced aerodynamics, Experiments in Fluids: https://www3.nd.edu/~tcorke/w.ExpFluidsArticle/ExpFluids_plasma_2.pdf
- Orlov, D. M. (2006), PhD dissertation, University of Notre Dame: https://www3.nd.edu/~tcorke/OrlovD102006.pdf
- Portugal, S., Choudhury, B., Cardenas, D. (2022), Frontiers in Physics 10:923103: https://www.frontiersin.org/articles/10.3389/fphy.2022.923103/full
- Kourtzanidis, K., Dufour, G., Rogier, F. (2021), streamers and the ionic wind, J. Phys. D 54 26LT01: https://arxiv.org/abs/2007.01614
- Wikipedia, Plasma actuator: https://en.wikipedia.org/wiki/Plasma_actuator
- Wikipedia, Corona discharge: https://en.wikipedia.org/wiki/Corona_discharge
- Commons, DBD plasma actuators: https://commons.wikimedia.org/wiki/File:DBD_plasma_actuators2.tif
- Not read today (leads for step 1): Benard and Moreau (2014), Experiments in Fluids, https://link.springer.com/article/10.1007/s00348-014-1846-x (the site refused the fetch); Corke, Enloe and Wilkinson (2010), Annual Review of Fluid Mechanics 42; Enloe et al. (2004), AIAA Journal, plasma morphology.

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row, Flash and telemetry, siblings), `CLUSTER_PROMPT.md` (the bar, asset rules), `docs/design/families/sci-fi.md`, `docs/design/TOKENS.md` (hood envelope, motion), `.claude/skills/fh6-hmi-design-rules/SKILL.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, PR #18 `PREBUILD.md`, sibling notes `solaris_warp_core/RESEARCH.md` and `neural_cyber_synapse/RESEARCH.md`, and `aero_smoke_tunnel/spec.md`.

## 11. Ahead-of-build status (orch-sci-fi) — complete (orch-sci-fi, 2026-12-08)

Step 1 only (no board, no code, no assets). 11.1 to 11.6 were done on 2026-12-01; the paused items were finished on 2026-12-08 and are in 11.7 (checks), 11.8 (board geometry, final) and 11.9 (what is left). Where 11.8 differs from the draft in 11.5, 11.8 holds.

### 11.1 Sources checked

| Point | Result on 2026-12-01 |
|---|---|
| K_p, K_v (4.1) | **Read from Polhamus TN D-3767** (PDF on D:, Fig. 6 p. 7 and Fig. 9 p. 10, measured on the 300 dpi scan): at A = 2.8008 **K_p = 2.75, K_v = 3.28** (±0.02). Calibration: at A = 2.309 (60°) the same reading gives K_p 2.45, K_v 3.23 against PSAS's 2.45 and 3.21; K_v at A = 0 reads 3.15 against the text's 3.14. They replace the estimates 2.81 and 3.33 (K_p differs by 0.06). Check (Computed): Eq. 13 with K_i = 1 ÷ (πA) gives K_v = 3.296, within 0.5% of the chart. Eqs. 5, 12, 13 and 15 re-read word for word. |
| C_L test values (4.1) | Recomputed with 2.75 / 3.28 (Computed): α 5°: 0.2627 (vortex 9.4%); 10°: 0.5605 (17.4%); 15°: 0.8763 (24.2%); 20°: 1.1911 (30.3%); 25°: 1.4856 (35.7%). |
| AR, Lamb-Oseen r_max, lituus (4.2, 4.3) | AR 2.80083 holds (Computed). Lamb-Oseen formula Cited (Wikipedia "Lamb–Oseen vortex"); the 1.1209 factor is ours (Computed, not stated there). Lituus Cited: Wikipedia "Lituus (mathematics)" defines θ ∝ 1 ÷ r², r = a ÷ √θ. |
| Benchmark B1 to B4 (1) | Werlé HW009 caption Cited word for word via the Wayback snapshot of 2026-01-21 (live site 503, expired certificate): "the upper surface vortices break up naturally at high angle of attack", "quite similar to that observed by NASA during flight tests"; it adds the source Werlé, *Leonardo* 8(4), 1975, pp. 329–331. ONERA page Cited ("His photographs are a reference for the description of flows"; figure "Wall flows observed at the surface of a delta wing model"). Wikipedia "Delta wing" quotes hold. Commons CFD file holds (68% at 23°, Furman and Breitsamter 2006; trailing edge near 19°, Wentz and Kohlman 1968; CC0). |
| DBD facts (4.4) | Corke, Post, Orlov re-read (Wayback copy of the ND PDF; the live server gives 403): "The ionized air appears blue", "extremely low, requiring a darkened space to view by eye", maximum extent "varies linearly with the voltage amplitude", 5 kHz optimum on 0.15 mm Kapton, 1–2 kHz on thick dielectrics. Orlov 2006: the plasma "exists only above the encapsulated electrode, appearing as the blue glow". Orlov's 150–200 m/s sweep velocity: not re-found in the text (it sits in a figure); stays Cited 2026-11-28. Portugal et al. 2022 quotes hold (steady glow at a distance; streamers "a few to hundreds of nanoseconds"; wall jet 1–10 m/s; corona spots "originate at the edge of the exposed electrode"); its licence is not confirmed. Wikipedia "Plasma actuator": saturation and "filamentary discharge" quote holds; "less than 10 m/s" holds. |
| Reference 8 (which file is the glow) | Neither candidate: `Plasma_actuator1.tiff` and `Power_Plasma.tiff` are schematics. The Wikipedia caption "Glow of plasma actuator discharges" is `Streamwise.JPG` (Xunger, CC BY-SA 3.0): 12 parallel blue-violet lines with a visible filament grain. Reference 7 also shows the glow: violet, hugging the exposed electrode edge, on amber Kapton. |
| Emission bands (was unconfirmed) | Cited via search results (Phys. D 47 485201 and others): SDBD emission in 300–800 nm is mainly the N₂ second positive system (337.1 nm, C→B) with the N₂⁺ first negative 391.4 nm line. Our reading: the visible blue-violet is the 360–430 nm part of those bands. |
| Sideslip (3, drift row; was unconfirmed) | **Pre-research corrected.** Cited (search excerpts of NATO STO-MP-AVT-307-20, TUM mediaTUM 1639864, DTIC ADA361146; PDFs not readable by the fetcher): in sideslip the effective sweep falls on the **windward** side and rises on the leeward side, so the windward vortex is stronger and **bursts first** (further upstream); the leeward vortex is more stable. The note's "leeward one bursts first" is wrong. For the brief ("peel off the leeward tip"): physics says the windward side separates. Open question 1. |
| Starting vortex (G3; was unconfirmed) | Cited: Wikipedia "Starting vortex" (forms "adjacent to the trailing edge" whenever speed or angle of attack changes; the bound vortex is "equal but opposite"); Kelvin's theorem derivation in MIT 16.01 notes (search result). |
| Mach constant (5, item 2) | 343 m/s is air at 20 °C; sea-level standard (15 °C) is 340.3 m/s (Wikipedia "Speed of sound", table). The label "sea-level standard" must use 340.3, or the label says 20 °C. |
| arXiv 2609.15957 | Exists: Ożański, "An analysis of aerodynamic properties of delta wings", 14 Sep 2026. |

### 11.2 Reference photos

`D:\FH6\dashes\aero_plasma_blade\references\` (created) with `SOURCES.md` (file, URL, licence, hash, what it shows): 17 files. The 5 Drive photos copied; the listed URL rows fetched (8a, 8b, 11, 13 Polhamus PDF; 4 via the Commons HARV forebody photo); 7 new (8c, 8d `Streamwise.JPG`, 14 Zanin delta-wing vortex topology, 15 NASA F-16XL laser-sheet vortex slices, 17 MARHy actuator, 18 Concorde from below, 19 F-16XL top view). Copyrighted, URL only: Werlé HW009, the ONERA delta-wing figure. Nothing written to the Drive.

### 11.3 Five-golden inspection (DESIGN_BAR §1)

| Golden | This dash takes | It avoids |
|---|---|---|
| `Gt7HoodPro` (hood) | the hood rule: everything floats on the bonnet with no box, every glyph and line carries a black keyline (its handover: a 2 px keyline was not enough for thin digits; it used a soft outer ring); dark-until-alert strip; gear and speed the two brightest masses | the plinth, grey slots, lamps, car chip: hardware pieces |
| `LiquidGlass` (hood) | its hood order: a 16-pod strip at the crown over a wide swept light line, gear centred; true-black separation | glass lenses, pills, refraction |
| `RetroCyber` (hood) | one emissive language, discrete stepped rev segments, only the strip strobes | the VFD cavity, scanlines, bezel, 7-segment digits |
| `BoschDdu` | tabular discipline for the speed digits | housing, tiles, two accent colours |
| `PorscheAnalog` | clear rank order gear > speed > rev | rendered hardware, needles, dial faces |

The current `AeroPlasmaBlade` goldens are the scaffold; nothing is kept.

### 11.4 Kit & prebuild reuse gate (pre-Penpot)

- `KPR1`: yes. No `assets/clusters/aero_plasma_blade/` on this head, on `origin/main` or on `origin/claude/prebuild-followup-batch-a`; `PREBUILD.md` lists the dash as procedural only; Drive `aero_plasma_blade\` holds only `references\`; `D:\FH6\dashes\aero_plasma_blade\masters\` and `boards\` are empty; `recipes/aero_plasma_blade.rs` is the empty stub.
- `KPR2`: yes. Edges, rims, spars, ticks: `Shape::Line` / `Shape::Polyline` (`sd_polyline`); filled steps: `Shape::Polygon`; apex chevron: `Shape::Chevron`; neon core, halo and bloom: `Painter::glow` (`shape::Glow`, tokens `glow.hot` three lobes) and the bloom pyramid; spirals: `Shape::Polyline` from the section 4.3 formula; type: `text.rs` MTSDF with B612 Mono and Saira Condensed ExtraBold (both in `assets/fonts/`); motion: `anim::Hysteresis` (steps), `Strobe` / `StrobeClock`, `Tween` (re-strike, flash), `Smoothed` (β, droop); `perspective::Camera25` only if the perspective option is chosen. Not needed: optics, fluid, particles, mesh, pools.
- `KPR3`: yes. `common::ShiftLights` + `shift::PodStyle` / `LimiterCue` (crown strip, `draw_at` for two banks), `hero_gear::HeroGear`, `speed::TabularSpeed`, `VirtualLight` (G light), `label::micro_label`, `shy`, `logo_zone`, `glass_plate::legibility_halo` (keyline backing over a daylight bonnet). `housing.rs`: none for this theme (right). `review.rs`: `STATES`, `Driver`, `sequence_frame`; `RACE_PAGE` / `LapTracker` not on this head. `FH6TelemetryData::car_slip_angle_rad` already gives β with a low-speed taper.
- `KPR4`: NOT ASSESSED (pre-cloud, no recipe).
- `KPR5`: no. The four LIBRARY GAP lines of section 8 have no justification yet against the kit (`lamb_oseen_winding_lut` duplicates a closed form the CPU can evaluate for 9–60 polyline points per frame; `dye_filament_luma` dresses rank-4 hairlines that a 1 px stroke already draws). Hero library gap is real: `mat.rs` has `COPPER` but no polyimide (Kapton) material for the electrode sprite.
- Findings: library gaps as listed; nothing duplicated yet.

### 11.5 Board geometry (draft of 2026-12-01; superseded by 11.8 where they differ; hood-anchor-relative 4K px, + down; envelope x −880…880, y −220…180)

Computed with the orthographic oblique view; the numbers stand, the composition is Our reading for the board.
- **Planform:** apex (0, −214); tips (±850, +160) at rest, droop to +172; trailing edge y +160. Screen sweep 23.75°; 55° plan sweep needs root chord 850 × tan 55° = 1213.9, so sin ε = 374 ÷ 1213.9, **ε = 17.94°** (the note's 18.24° was for 380 px; 374 leaves the apex inside the strip band). Edge length 928.6 px, unit vector (±0.9154, 0.4028).
- **Crown strip:** two 8-pod banks either side of the apex, y −220…−186 (34 px), pods 36 wide, 8 gaps, x ±120…±464 (overall span 928 ≥ 720). The apex pierces the gap like an arrowhead. Pods start at ±120 so the first edge tick (k = 1) clears them.
- **Discharge:** 20 equal steps per edge, 46.4 px each (42 lit + 4 gap); halo inboard only (one-sided, section 9 item 5), crisp 1 px outboard edge. 1000-rpm ticks outboard, perpendicular to the edge, 10 px (every 5th 16 px), at d_k = 928.6 × k × 1000 ÷ max_rpm from the apex (103.2 px per 1000 rpm at 9000).
- **Gear:** Saira Condensed 800, cap 190, centre (0, −73), top −168 (the triangle half-width there is 105 px), baseline +22.
- **Speed:** B612 Mono, cap 96, top +52, baseline +148 (12 px above the trailing edge), centred on the spine.
- **Streamlines:** 9 stations x = 0, ±170, ±340, ±510, ±680, from the leading edge (y = −214 + 0.44|x|) to the trailing edge; the centre one is the spine, hidden behind the gear and speed pads. **β swing is amplified by the view:** a plan angle β shows at atan(tan β ÷ sin ε) from vertical: 10° → 29.8°, 20° → 49.8°; so smooth β and clamp at ±35° plan (66° screen), not ±60°.
- **Vortex spirals (limiter):** centred on the trailing edge stations x ±560 (about 0.66 of semi-span; Our reading, core position unconfirmed), 50 px above the trailing edge (y +110), radius ≤ 60, inside the envelope bottom.
- **Hood legibility:** at 0% scrim over a daylight bonnet, every 1 px rim, spar, tick and streamline needs a dark underlay (2–3 px black keyline), gear and speed a `legibility_halo`; Gt7HoodPro found 2 px too thin for thin digits.
- **Siblings:** one wide symmetric arrowhead of light across the hood, unlike ChronoEventHorizon's black-hole disc, F35HelmetHmd's boxes and ladder, SolarisWarpCore's twin columns, NeuralCyberSynapse's tree, EvaBioSync's hex wings and ArcLadderCascade's horseshoe. AeroSmokeTunnel: its car-in-a-tunnel smoke field is a cockpit box under the gear; ours are short rank-4 hairlines over the wing chord only, and the edge discharge and spirals carry the identity.

### 11.6 What the build thread can skip (2026-12-01 list; the full list is in 11.9)

Reading Polhamus Figs 6 and 9; re-checking the Cited points in 11.1; the reference 8 question; fetching photos (17 files on D:); the five-golden inspection and the pre-Penpot reuse gate (except KPR5's justification); the sideslip, emission-band, starting-vortex and Mach look-ups.

### 11.7 Checks finished 2026-12-08 (orch-sci-fi)

Scripts and outputs are in `D:\FH6\dashes\aero_plasma_blade\research\` (`font_advances.py`, `perspective_check.py`, `geometry_final.py`, `geometry_final_output.txt`). All are Computed unless marked.

**Font fit (item 1).** Method: the advance widths and cap heights were read from the font files in `assets/fonts/` (the `hmtx`, `cmap` and `OS/2` tables, parsed with a short Python script), then scaled to the cap heights of the brief. Assumption (Our reading): the figures are as tall as the caps; the glyph outlines were not measured.
- Saira Condensed ExtraBold: 1000 units per em, cap 688, so cap 190 px is a 276.2 px em. Digit advances run from 319 ("1") to 489 ("9"), so one digit is 88 to 135 px wide; "R" 499 (138 px), "N" 523 (144 px); "10" is 798 units, **220 px at full size and 176 px at 0.8 scale**. The kit forces fixed MSDF advances (TOKENS `tnumCheck`); if it forces the widest digit (489), "10" is 270 px, or 216 px at 0.8.
- Room for the gear (the wing's inner width at the glyph top; edge y = −214 + 0.44 |x|): at the top of a cap-190 glyph (y −168) the width is 209 px. Widest single glyph "N" is 144 px, plus the gear keyline outer ring (`gearOuterPx` 24) on each side is 192 px, so it fits with 17 px spare. "10" at 0.8 scale has its top at y −130, where the width is 382 px: fits at 176 px, or 254 px with both rings, even with forced advances. Two digits at full size (220 px) would not fit with the ring, so the 0.8 scale for gears 10 and up is required, as 11.5 assumed.
- B612 Mono (Regular and Bold alike): 2000 per em, cap 1500, every glyph advances 1300, so cap 96 px is a 128 px em and **every character is 83.2 px wide**: 3 digits 249.6 px, 4 characters 332.8 px. Pad of the speed: x ±125 (digits) and ±143 with its keyline outer ring (`outerPx` 18); the nearest streamline station is x ±170, so 27 px clear. At the speed's rows (y +52 to +148) the wing is 1209 to 1645 px wide: fits with room for a unit label right of the digits (x +140…+215, baseline +148).
- Cap ratio speed ÷ gear = 96 ÷ 190 = 0.505, inside the 0.40 to 0.56 band of the tokens.

**Perspective option (item 2), settled.** Under any projective view the leading edge stays a straight line and the apex, tips and trailing edge are fixed by the envelope, so **the planform vertices are the same in every option**; only the spacing of things placed along the chord changes. Tested with a pinhole camera behind the trailing edge, the tip half-width held at 850 and the screen height held at 374 (the planform of 11.5):
| Eye distance behind the trailing edge | Eye height | Step length at tip → at apex (20 equal plan steps) | Ratio |
|---|---|---|---|
| 2400 | 1168 | 64.8 → 33.1 | 0.51 |
| 3500 | 1525 | 59.4 → 36.2 | 0.61 |
| 6000 | 2335 | 54.2 → 39.7 | 0.73 |
| 12000 | 4279 | 50.4 → 42.8 | 0.85 |
| orthographic oblique (11.5) | n/a | 46.4 → 46.4 | 1.00 |
Edge length stays 929 px in all of them. At 6000 a plan chord fraction of 0.50 draws at 54% of the height from the trailing edge, 0.25 at 28%, 0.75 at 78%. **Decision (Our reading, recommended): orthographic oblique at ε = 17.94°.** It fits the envelope with the numbers of 11.8, gives equal-length steps, so a step is read as an equal rpm slice, and costs no camera. The `Camera25` option fits too (same vertices) but compresses the apex steps to 0.73 of the tip steps at its mildest sensible setting and gains only a depth cue; keep it only if the board shows a need.

**Leading-edge vortex core position (item 3).** Cited: Pao and Lan, NASA CR-165847, "A vortex-filament and core model for wings with edge vortex separation" (University of Kansas, February 1982; NTRS 19820011292), section 3.7 and Fig. 27(a). Spanwise: the core model starts "at least at a location equal to 60 percent of the local semi-span of the wing (see references 4 and 22)", and their Fig. 27(a) at 24° on a 74° delta has the pressure peak "at about 60 percent of the local semispan", which "matches the vortex core location". So **the core lies at about 0.6 of the local semispan, a straight (conical) line from the apex** (the 0.6 is Cited; the straightness along the chord is Our reading from that model's conical start and the Commons CFD figure). Height, Cited from the same section (Eq. 83, which takes "the experimental values summarized by Smith", their reference 4; Smith not read): z_v ÷ local semispan = 0.154 a' + 0.1 for a' < 1.2, with a' = tan α ÷ tan ε and ε = 90° − sweep. For our 55° leading-edge sweep ε = 35° and a' < 1.2 up to α = 40°. **Computed:** z_v = 0.119 (α 5°), 0.139 (10°), 0.159 (15°), 0.180 (20°), 0.203 (25°) of the local semispan. Not found: a figure for the core's diameter (a search excerpt of an NTRS paper on breakdown gave about 30% of the local semispan, but the scanned PDF could not be read, so it is **Unconfirmed**; the board's spiral radius of at most 60 px is a design size, Our reading). Mapped to the board (11.8): at the trailing edge the core stands at x = ±510 and, at the limiter's 25°, 172 px above the wing plane, which is 164 px on screen.

### 11.8 Board geometry (final; hood-anchor-relative 4K px, + down, x right; envelope x −880…880, y −220…180)

Everything here is Computed from the 11.5 planform and the tokens; the composition is Our reading. Draw the left half and mirror it. Unit scale 1.0; at the user scale 1.40 the box is 2380 px wide, inside the 160 px side margins.

**Planform (orthographic oblique, ε = 17.94°, 55° plan sweep, AR 2.801)**
- Apex (0, −214). Tips (±850, +160) at rest, droop to (±850, +172). Trailing edge the line y = +160 between the tips (1700 px, straight; the model has no cut-out). Leading edges are the lines y = −214 + 0.44 |x|; edge length 928.6 px, unit vector (±0.9153, 0.4027); screen sweep 23.75° from horizontal.
- Fuselage / spine: the vertical line x = 0 from the apex to the trailing edge, 2 px, hidden behind the gear and speed pads (11.5). It is the only interior line besides the three spars of the brief, which the board places (not fixed here).
- Bloom and tip keylines: the 24 px bloom reaches x = ±874, inside ±880; the tip droop to +172 plus a 3 px keyline is +175, inside +180.

**Discharge: 20 steps per leading edge, apex to tip.** Step boundaries are P_i = (42.5 i, −214 + 18.7 i), i = 0…20: P_1 (42.5, −195.3), P_10 (425, −27), P_19 (807.5, 141.3), P_20 (850, 160). Each step is 46.4 px long: 42 lit and a 4 px gap at its outboard end. Halo on the inboard side only, a crisp 1 px edge outboard.
- 1000-rpm ticks on the outboard side, perpendicular to the edge, 10 px long (every 5th 16 px): tick k at distance d_k = 928.6 × k × 1000 ÷ max_rpm from the apex, point (0.9153 d_k, −214 + 0.4027 d_k). For max 9000 (k = 1…9): d = 103.2, 206.4, 309.5, 412.7, 515.9, 619.1, 722.3, 825.5, 928.6; points (94.4, −172.4), (188.9, −130.9), (283.3, −89.3), (377.8, −47.8), (472.2, −6.2), (566.7, 35.3), (661.1, 76.9), (755.6, 118.4), (850, 160, the tip). Tick 1 is the one nearest the crown strip: at max 9000 its 10 px tick ends at (98.5, −181.7), reaching y within 2 px of the strip's bottom line but 21 px left of the first pod, so it clears; at max 7000 tick 1 is at (121.5, −160.6) and ends at (125.5, −169.8), 14 px below the strip.

**Crown strip: 16 pods in two banks of 8, around the apex.** y −218…−184 (34 px; moved down 2 px from the draft so the keyline stays inside the envelope), pods 36 wide with 8 px gaps, banks x ±120…±464, pod centres at |x| = 138, 182, 226, 270, 314, 358, 402, 446. The row spans 928 px (at least 720) with the 240 px gap at the centre, where the apex chevron (top −214, keyline to −217) pierces. The pods light outside-in toward the apex. Wing edge under the strip: y = −161 at x 120 and −10 at x 464, so the strip floats 23 px above the wing at its nearest point. Only the strip strobes at the limiter.

**Gear and speed**
- Gear: Saira Condensed ExtraBold (800), cap 190, centre (0, −73), top −168, baseline +22. Gear 10 and up: 0.8 scale, same baseline (top −130). Black keyline `gearInnerPx` 8 and `gearOuterPx` 24.
- Speed: B612 Mono Bold, cap 96, top +52, baseline +148, three digits x −125…+125 centred on the spine; unit label (micro, rank 5) left-aligned at x +140, baseline +148. Keyline `innerPx` 6, `outerPx` 18.
- Gap between gear baseline and speed top 30 px; the two black rings overlap, which is fine (both black).

**Nine streamlines, default (β = 0) positions**, vertical on screen, from the leading edge to the trailing edge (y +160): x = 0 (spine, hidden), ±170 (from y −139, 299 px long), ±340 (from −64, 224 px), ±510 (from +10, 150 px), ±680 (from +85, 75 px). Plan-angle swing clamp ±35° (66° on screen, 11.5). Dye lines at rank-4 luminance, 1 px with a 3 px keyline, no glow. Clear of the gear (±88 + 24 at most) and the speed pad (±143).

**Limiter spirals (leading-edge vortex cores), 11.7:** centres at (±510, −4), at the limiter's modelled α = 25°, radius at most 60 px, so x 450…570 and y −64…+56: clear of the strip (bottom −184) and the gear. The core stands above the wing plane, so the spiral overlaps the leading edge there (the edge at x = 510 is y +10); draw it over the edge with its own keyline, and hide the ±510 streamline while the spirals show. Core line for other stations (α 25°): (128, −161) at a quarter of the chord, (255, −109) at half, (382, −56) at three quarters, (510, −4) at the trailing edge. At lower α the spiral sits lower: y +14 at 20°, +31 at 15° (not drawn below the shift rpm).

**Hood legibility, scrim 0%, daylight bonnet.** The Gt7HoodPro lesson (its handover, "Over a bright road"): a 2 px keyline is too thin for thin glyphs; it used a soft outer ring. Here:
- Black keylines needed on: every 1 px rim, spar, the spine, the ticks and the streamlines (a 3 px black underlay, line centred; 4 px on the 1000-rpm ticks since they are short); the apex chevron; the spirals; the discharge's crisp outboard edge (its inboard halo is glow and needs none, but a black underlay behind the halo's first 12 px keeps the bright bonnet from washing it); every pod of the crown strip (a 2 px black rim, pods off are dark on black already but the rim is what shows on daylight).
- Gear and speed: the token keylines (`keyline` in `design_tokens.json`) plus `glass_plate::legibility_halo` behind them; speed is the thin one, so give it the soft outer ring (12 copies at 1.7 widths, alpha 0.25) the Gt7HoodPro handover used.
- Bloom and glow add nothing over a bright bonnet; the black keylines carry it. Keep the 24 px bloom at 0.12 as the family says.

### 11.9 Left, and what the build thread can skip (as of 2026-12-08)

Left (none needs more research before the board):
1. Which tip separates in a slide: the brief says leeward, the physics says windward bursts first. Board decision (11.1, sideslip row).
2. Discharge mapping: rpm ÷ max (idle shows 2 lit steps, ticks start at the apex as 0 rpm) or (rpm − idle) ÷ (max − idle) (idle dark). Board decision.
3. Crown strip: two banks around the apex is fixed in 11.8 (the one-row alternative needs a 342 px planform and ε 16.4°); the board confirms or reverts.
4. Mach label constant: 340.3 m/s "standard sea level" or 343 m/s "20 °C".
5. KPR5: drop or justify the LUT and dye-filament gaps; the Kapton electrode gap stands.
6. Spirals overlap the leading edge at the trailing end (11.8): the board decides to keep that (physically right, the core stands above the wing) or lower them to y +60 (then they no longer sit on the core).
7. Core diameter is Unconfirmed (11.7); the board's radius is a design size.
8. The figure height equals the cap height was assumed (11.7); the build thread checks the glyph boxes once the kit lays out the text.

The build thread can skip: everything in 11.6; the font-width check (11.7); the perspective decision and the step-length ratio (11.7, orthographic oblique chosen); the vortex core position source (11.7); the planform, strip, gear, speed, streamline and tick coordinates (11.8), which the board can be drawn from directly; the hood keyline list (11.8).

### 11.9 Board round 2 (orch-reviewers' round 1 findings, 2026-12-09)
- Daylight: a dark ogive-nosed fuselage (black 0.86 to 0.92) sits behind gear, speed and MPH, so they read on any sky.
- Planform: ogee leading edges (y = 1550 + 366 t + 24 sin 2πt, t = half-span fraction), a smoked wing body with a depth gradient, a rim and three vortex-sheet streaks per side. The rpm segments, ticks and numerals sit on the new edge. The straight hairlines are gone, except the sideslip flow lines in the drift state.
- MPH 38 px bold at `#7B7B7B`, beside the speed. Redline spirals moved 42 px inboard, inside x 1040 to 2800. Crown pods are rounded lozenges.
- Still open: the pods and discharge are painted (the build gives them real emitters). Exports `r2_*.png`.

### 11.10 Board round 3 (orch-reviewers' round 2 findings, 2026-12-09)
- Ogee amplitude 24 → 44 px: y = 1550 + 366 t + 44 sin 2πt; each rpm segment is turned to the curve's tangent.
- Wing: smoked glass, dark blue at the leading edge and clearing toward the trailing edge, with one reflection band per side.
- Unlit lamp pills: faint tinted glass with a thin rim, so they no longer outweigh the gear over a bright sky.
- Exports `r3_*.png`.
- Re-check of round 3: ogee and pills pass; glass partly (tinted panel: no visible reflection band, sky does not show through). Build item: draw the wing with `fh6_kit::OpticalGlass`, not a painted fill.
