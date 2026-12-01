# ArcLadderCascade: research note

Build #71, catalog row 44, category Sci-Fi, Target `concept`, family Sci-Fi (FUI / film dialect), view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used throughout. **Cited** means read on 2026-11-28 in the source linked (section 10 lists every URL). **Computed** means worked out here with `python3 -I` and numpy and scipy from cited equations; inputs and outputs are given so step 1 can re-run them. **Our reading** is a conclusion for this dash, open to the direction check. **Unconfirmed** means it was not read in a source today and step 1 must check it.

## 1. The benchmark

A `concept` dash names one real object for the visual review. **Ours is the ten-stage demonstration Marx generator photographed firing at Maker Faire 2009 ("Zap!", the lead image of the Wikipedia article).** Its Commons description: ten round capacitors charged in parallel and connected in series by nine ball spark gaps, and "at this brief moment of discharge, all nine of the metal ball spark gaps in the middle tower spark simultaneously", with the long main spark at the left (**Cited**, Commons file page). It is the picture most people know as "a Marx generator firing", and it is exactly the brief's gesture: one arc in every gap, plus the discharge to the electrode.

What makes it recognisable:
- B1. **A ladder of identical stages, each a capacitor with a ball gap, and one tiny arc per gap all lit at once.** To the eye and the camera the erection is instantaneous (**Cited**, Commons; section 3 gives the real timing). So the visual signature is "every gap lit, in a line", not a travelling spark.
- B2. **Polished spheres everywhere.** The gaps are pairs of metal balls; in a coaxial Marx "the double line of spheres in the middle are the spark gaps, all other spheres are to avoid corona discharge" (**Cited**, Wikipedia, Optimization figure). The brief's 1 px polished sphere rim on the discharge electrode is right; the gap ends should be balls too (departure 3).
- B3. **Gaps aligned in one line facing each other**, so the UV from a firing gap lights the next ones and lowers their jitter: "the traditional Marx generator operating in air has all the gaps in a line" (**Cited**, Lux 1998; Wikipedia, Optimization). A horseshoe whose gaps all face the gear electrode keeps this line of sight (**Our reading**).
- B4. **A big main spark from the top stage to the load**, much longer and brighter than the gap arcs. In the dash the load is the gear electrode (brief).
- B5. **Dark surroundings, light reflected faintly on the hardware.** "The light of the spark gaps firing is faintly visible reflected from the supporting equipment" (**Cited**, Commons). Good for OLED black: the arcs light the plates' rims, nothing else.

Hardware and hall look (secondary references, not the benchmark): the impulse voltage test system at TU Dresden, maker HIGHVOLT (**Cited**, Commons description), the 800 kV Marx at NIT Durgapur, the 1954 Leipzig fair generator and the Dresden Fotothek photographs (section 2). Industrial generators scale the same idea: Haefely's SGVA series runs "20 kV to 10'000 kV" with "20 kJ or 30 kJ as per stage energy" and resistor holding bins "at each stage inside the generator stack" (**Cited**, Pfiffner Group). Sandia's Z machine uses 36 Marx generators, each "sixty 2.6 μF capacitors (43 nF per Marx when erected)", 85 kV charge, 5.1 MV out, 20 MJ for all 36 (**Cited**, Sandia); they sit under oil, so they are never seen firing, which is why Z is a scale reference only (**Our reading**). Check: 60 × 85 kV = 5.10 MV, 2.6 µF ÷ 60 = 43.3 nF, 36 × 60 × ½ × 2.6 µF × (85 kV)² = 20.29 MJ, and 22.74 MJ at 90 kV against Sandia's "23 MJ" (**Computed**). No better real target was found: no car display uses a Marx ladder.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: ten-stage Marx firing, nine gap arcs and the main spark (CC BY 2.0) | https://commons.wikimedia.org/wiki/Special:FilePath/Zap!.jpg | https://commons.wikimedia.org/wiki/File:Zap!.jpg |
| 2 | TU Dresden impulse voltage test system (HIGHVOLT) in its hall (CC BY 3.0) | https://commons.wikimedia.org/wiki/Special:FilePath/High-Voltage_Impulse_Test_System.jpg | https://commons.wikimedia.org/wiki/File:High-Voltage_Impulse_Test_System.jpg |
| 3 | 800 kV Marx, NIT Durgapur: stage stack, gaps, corona rings (CC BY-SA 4.0) | https://commons.wikimedia.org/wiki/Special:FilePath/800_kV_Marx_Generator.jpg | https://commons.wikimedia.org/wiki/File:800_kV_Marx_Generator.jpg |
| 4 | Marx generator at the Leipzig trade fair, 1954 | https://commons.wikimedia.org/wiki/Special:FilePath/Marx_generator_Leipzig_trade_fair_1954.png | https://commons.wikimedia.org/wiki/File:Marx_generator_Leipzig_trade_fair_1954.png |
| 5 | Hobby-built Marx, close view of stages and gaps (CC BY-SA 4.0) | https://commons.wikimedia.org/wiki/Special:FilePath/Marxgeneratorfz.JPG | https://commons.wikimedia.org/wiki/File:Marxgeneratorfz.JPG |
| 6 | Circuit while charging | https://commons.wikimedia.org/wiki/Special:FilePath/Marx_generator_charging.png | https://commons.wikimedia.org/wiki/File:Marx_generator_charging.png |
| 7 | Circuit while discharging (erected) | https://commons.wikimedia.org/wiki/Special:FilePath/Marx_generator_discharging.png | https://commons.wikimedia.org/wiki/File:Marx_generator_discharging.png |
| 8 | Coaxial Marx: the double line of sphere gaps and the corona spheres | https://commons.wikimedia.org/wiki/Special:FilePath/Coaxial_Marx_generator.png | https://commons.wikimedia.org/wiki/File:Coaxial_Marx_generator.png |
| 9 | Historic impulse generator, Dresden (Deutsche Fotothek) | https://commons.wikimedia.org/wiki/Special:FilePath/Fotothek_df_n-29_0000006_VEB_Transformatoren-_und_R%C3%B6ntgenwerk_Hermann_Matern_Dresden.jpg | https://commons.wikimedia.org/wiki/Category:Marx_generators |
| 10 | Million-volt X-ray machine, Bureau of Standards, 1947 | https://commons.wikimedia.org/wiki/Special:FilePath/Million_volt_x-ray_machine_Bureau_of_Standards_1947.jpg | https://commons.wikimedia.org/wiki/Category:Marx_generators |
| 11 | Deutsches Museum high-voltage installation (page photos) | not known | https://www.deutsches-museum.de/en/museum-island/exhibitions/electric-power/high-voltage-installation |
| 12 | Sandia Z machine Marx bank (page figure) | not known | https://www.sandia.gov/z-machine/about-z/how-z-works/ |
| 13 | Ionized-air glow: discharge in air, N2 and O2 spectra (page figures) | not known | https://en.wikipedia.org/wiki/Ionized-air_glow |

Drive `references` folder: https://drive.google.com/drive/folders/1HN5b-xWnSmlmHBcC7dWyy-Z-y6OzP5LD (holds `SOURCES.md`; no image bytes were saved, the PC fetches the URLs above). The images were not viewed today: step 1 opens 1 to 3 and confirms the descriptions.

## 3. How the real thing behaves, with motion notes

Real facts first, then the dash.
- **Charging takes seconds.** "The charging resistors are chosen to provide a typical charging time constant of several seconds"; Lux's 1 MV example takes "at least 20 seconds to charge the entire stack" (**Cited**, Lux). Stages nearer the supply charge sooner; "if the generator is allowed to charge long enough, all capacitors will attain the same voltage" (**Cited**, Wikipedia).
- **Erection is a sequence that starts at the trigger gap.** The first gap is triggered (or self-breaks), which "places the first two capacitors in series, applying a voltage of about 2VC across the second spark gap", and so on up the stack (**Cited**, Wikipedia). In big machines "usually one or two of the gaps are triggered and the remainder are overvolted", and in a model study "the last seven gaps broke down simultaneously" (**Cited**, Prestwich and Johnson 1969). Each stage switches faster than the one before: the voltage rise "becomes amplified and steepened" (**Cited**, Wikipedia).
- **It is over in nanoseconds to microseconds.** Sandia measured the switch-closing sequence by the light of each gap through fibre optics, and erection jitter "as low as 2.6 ns for a 3.2-MV, 16-stage PBFA-I Marx" (**Cited**, Lockwood et al. 1987); the 6 MV DEMON prototype needed "sub-10 ns Marx jitter" (**Cited**, Schneider 1983). The whole erection time of an air-insulated test generator is **unconfirmed** today (likely tens to hundreds of ns; step 1 reads Kuffel, Zaengl and Kuffel ch. 2 or Bluhm). The output impulse is microseconds: the Deutsches Museum generator reaches "almost one million volts in two millionths of a second", with impulses "50 millionths of a second in duration" (**Cited**), which is the standard 1.2/50 µs lightning impulse shape (**unconfirmed** source today; IEC 60060-1 via Kuffel).
- **Colour.** Discharge in air emits "characteristic blue–purple–violet light", the spectrum of dry-air sparks "dominated by the emission lines of nitrogen" (**Cited**, Wikipedia, Ionized-air glow). The hot spark core photographs near white with a violet fringe (**Our reading** of photos 1 and 3; step 1 confirms on the images).
- **Sound and room.** The museum shows are "quite dark and loud" (**Cited**, Technisches Museum Wien), and include "the loud evaporation of a fine wire" (**Cited**, Deutsches Museum). The dash is silent; loudness becomes a one-frame visual event only.

**The brief's "fires top-down, 50 ms in total" is stylised.** A real erection is around 10⁵ to 10⁶ times faster (50 ms ÷ 100 ns = 5 × 10⁵, **Computed**), so at 60 fps it would be a single frame with every gap lit at once (B1). We keep the 50 ms sequence on purpose as intentional motion, so the eye can follow it, and label it in the handover as stylised. Two corrections keep it honest: the sequence should start at the **trigger gap**, which is the stage next to the supply (stage 1), not the top; and later gaps should fire faster than earlier ones (amplified and steepened). See section 7 for how "top-down" can still be right.

| State | Dash behaviour (Our reading) |
|---|---|
| Start-up | Family sector boot (≤ 1 s, skippable). The ladder charges once from zero along the real transient (section 4.3), compressed to the ignition sweep (350 ms up, TOKENS); gear and speed live from frame 1. |
| Idle | Stage 1 faintly charged (rpm-indexed transient, section 4.4); the rest dark hairlines. Nothing moves. |
| Cruise | Charge front follows rpm through the diffusion profile: glow fades smoothly along the ladder, not a hard bargraph edge. |
| Pull to the limiter | The far stages fill quickly at the end (they bunch near the shift point, section 4.4), like a shift light by physics. Crown strip lights outside-in. |
| Limiter | Only the 36 px crown strip strobes (10 Hz, 50% duty; 2 Hz breath in gentle mode). Gaps hold a steady corona in the shift colour (brief). No arcs. |
| Gear change (up) | The cascade (section 7), then the ladder recharges along the real transient towards the new rpm's profile. |
| Downshift | No cascade (no erection). Charge rises with the rev blip; optional faint "dump" of the top stage only. |
| Braking | Charge drains with rpm (a stage can be emptied by the profile, nothing flashes). |
| Drift / lateral G | Light azimuth on sphere and plates swings with felt G (brief). |
| Reverse / neutral | "R" / "N"; ladder follows rpm; no cascade on N to 1 or R edges. |
| Clutch in | Gaps dim (open circuit, brief): glow × (1 − 0.6 × clutch). |
| Shut-down / stale | Host hides the dash within a frame (AGENTS rule 9); no discharge animation. |

## 4. The maths and physics

### 4.1 Output voltage and energy (catalog row confirmed)
Ideal V_out = n V₀; "in practice the value is less" (**Cited**, Wikipedia). Stored energy ½ C V₀² per stage; erected capacitance C ÷ n (**Cited**, Lux: "the erected capacitance of the bank, equal to the stage capacitance divided by the number of stages"). Twelve stages of 100 nF at 50 kV: **V_out = 600 kV; 125 J per stage; 1,500 J in all; erected capacitance 8.333 nF; ½ × 8.333 nF × (600 kV)² = 1,500 J** (**Computed**; the row is right). A real voltage efficiency below 1 comes from the load capacitance and the wave-shaping resistors; for the simplest part of it, charge sharing with a load C₂, η = C₁ ÷ (C₁ + C₂): 0.943, 0.893 and 0.806 for C₂ = 0.5, 1 and 2 nF (**Computed**, MODEL; the full efficiency formula of the 1.2/50 circuit is **unconfirmed** today, step 1 takes it from Kuffel ch. 2). Cross-check of the scaling on a cited machine: Hermes II, 186 stages of 1 µF (two ½ µF in parallel) "store one MJ" at 103 kV: 186 × ½ × 1 µF × (103 kV)² = 0.987 MJ (**Computed**, against Prestwich and Johnson).

### 4.2 How a real charging chain is wired (catalog row needs one clarification)
Each stage capacitor sits between two rails of resistors; the supply feeds the first stage and the resistors link stage k to stage k + 1 on both rails, so "none of the charging resistors Rc are subjected to more than the charging voltage even when the capacitors have been erected" (**Cited**, Wikipedia). Hermes I had different resistors on the two rails: charge resistors 1.2 kΩ and ground resistors 25 kΩ "between each row" (**Cited**, Prestwich and Johnson, OCR units read as kΩ). With the charging current flowing out along one rail and back along the other, the series path between neighbouring capacitors is R_c + R_g, and Kirchhoff's current law at stage k gives

C dV_k/dt = (V_(k−1) − 2V_k + V_(k+1)) ÷ R, with **R = R_c + R_g, the loop resistance per section** (**Computed** from the wiring; it is an RC transmission line, a discrete diffusion). The row's form is right, but its R is not "the charging resistor": with equal rails R = 2R_c, which doubles every time below. Catalog row fix: "R is the loop resistance per section (both rails)".

Boundary conditions (**Computed**, from the wiring): V₀ = the supply (Dirichlet; ideal stiff supply, no series resistor); the last stage has no neighbour beyond it, so its equation is C dV₁₂/dt = (V₁₁ − V₁₂) ÷ R (open end, Neumann: V₁₃ = V₁₂); all V_k = 0 at t = 0.

### 4.3 "Stage k is half charged after about 1.1 k² RC" (catalog row wrong beyond stage 5)
The 1.1 comes from continuum diffusion in a semi-infinite line: V = V₀ erfc(k ÷ (2√(t ÷ RC))), half charge at erfc⁻¹(0.5) = 0.476936, so t = k² RC ÷ (4 × 0.476936²) = **1.0991 k² RC** (**Computed**). An infinitely long discrete ladder agrees (1.118 k² at k = 1, 1.100 at k = 4 to 12, **Computed**, 120-stage chain). But a real 12-stage ladder has an open end, and the reflection speeds up the far stages. Exact solution of the 12-stage chain with the boundaries above (eigen-decomposition, half times by root finding, **Computed**):

| Stage k | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| t_half ÷ RC | 1.118 | 4.419 | 9.914 | 17.569 | 26.693 | 35.437 | 42.719 | 48.463 | 52.836 | 55.992 | 58.040 | 59.047 |
| t_half ÷ (k² RC) | 1.118 | 1.105 | 1.102 | 1.098 | 1.068 | 0.984 | 0.872 | 0.757 | 0.652 | 0.560 | 0.480 | 0.410 |
| 1.1 k² (row) | 1.1 | 4.4 | 9.9 | 17.6 | 27.5 | 39.6 | 53.9 | 70.4 | 89.1 | 110.0 | 133.1 | 158.4 |

Other test values (**Computed**): slowest mode τ₁ = 1 ÷ (4 sin²(π ÷ 50)) RC = **63.409 RC** (the analytic eigenvalue of this chain matches the numerical one to 10 digits); stage 12 reaches 90% at 161.1 RC and 99% at 307.1 RC; stage 1 reaches 90% at 30.85 RC. Profiles V_k ÷ V₀ at t = 10 RC: 0.823, 0.654, 0.502, 0.371, 0.264, 0.180, 0.119, 0.075, 0.046, 0.028, 0.017, 0.012; at t = 40 RC: 0.915 falling to 0.326 at stage 12. A supply series resistor R_s evens the stages out: with R_s = 12R the half times run 86.0 to 160.9 RC (spread 1.87 : 1 against 52.8 : 1 for a stiff supply; τ₁ = 200.6 RC) (**Computed**).

**Catalog correction:** "Stage k is half charged after about 1.1 k² RC for the first five stages; the open far end speeds up the rest, and stage 12 is half charged at 59.0 RC (all stages at 90% by 161 RC; slowest time constant 63.4 RC), with R the loop resistance per section." The unit tests should assert the table row above, τ₁ = 63.409 RC and 1.0991 for the continuum coefficient.

### 4.4 Driving the ladder from rpm (MODEL, Our reading)
At steady state every stage of a real Marx holds the same V₀, so a steady rpm cannot be shown by "how many stages are charged" without inventing physics. Two honest options:
- (a) **Recommended: rpm is the clock of the real transient.** Show the exact profile V_k(t*) with t* = 59.047 RC × f, f = clamp((rpm − idle) ÷ (shift rpm − idle)). Stage k crosses half charge at f_k = t_half(k) ÷ 59.047: **1.9, 7.5, 16.8, 29.8, 45.2, 60.0, 72.3, 82.1, 89.5, 94.8, 98.3, 100%** (**Computed**). The far stages bunch near the shift point, which is how a good shift light behaves. With t* ∝ f² the thresholds are 13.8, 27.4, 41.0, 54.5, 67.2, 77.5, 85.1, 90.6, 94.6, 97.4, 99.1, 100% (more even, **Computed**); the board picks. Glow of each gap = V_k ÷ V₀, continuous, so the front is soft like real diffusion.
- (b) Integrate the chain live with V₀ = rpm fraction and a small leak to ground. Real-time physics, but the far stages lag rpm by hundreds of ms and the profile flattens at steady rpm. Not recommended for the rank-3 read.
After a cascade the real thing starts again from zero, so the recharge (section 7) runs the same transient forwards from t = 0 at 8 to 10 times speed until it meets t*(rpm): the two clocks are one model (MODEL label: the time scale is compressed).

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Stage charge, 12 gaps | `rpm`, `idle_rpm`, `max_rpm`, `Signals.shift_rpm` | verified (shift_rpm derived) | V_k(t*) of section 4.4, from a 12 × 1024 table baked at load |
| Crown strip, 15 pods | `rpm` against `Signals.shift_rpm` | verified | outside-in to centre pod, 0 ms attack; strobe at limiter only |
| Cascade trigger | `gear` rising edge (n to n + 1, both forward), rpm of the frame before | verified | one cascade per edge, rate-limited (section 6) |
| Shift-log tick | rpm before edge minus `Signals.shift_rpm` | verified / derived | go within ±150 rpm, caution if earlier, warning at the limiter (rpm ≥ max − 50) |
| Gear glyph, Saira Condensed 800 | `gear` | verified | R, N, 1 to 10+ |
| Speed, Saira Condensed 700 | `speed`, `Signals.unit` | verified | hysteresis 0.6 (TOKENS) |
| Charge-glow intensity | `boost` (boost_psi) | verified | 0.7 + 0.3 × clamp(boost ÷ peak boost seen); vacuum and NA stay 0.7 |
| Gap dimming | `clutch` | decoded, offset confirmed at check C | glow × (1 − 0.6 × clutch); fallback: none (gear edge alone) |
| Light azimuth on sphere and plates | `g_lat` (felt G) | verified | family G light |
| Arc length per gap (option) | `torque` | decoded, offset confirmed at check C | fallback torque = power × 60 ÷ (2π rpm) (verified power) |
| Stage voltage label (option, MODEL) | `cylinders` | decoded, offset confirmed at check C | see "What the game cannot send", item 1 |

**Important: `car_profiles.json` has no shift rpm.** The brief (and the RattrapanteSector note) says the log compares against "the car_profiles.json shift rpm", but `CarProfile` in `crates/fh6-core/src/profiles.rs` holds only fit fields (anchors, scales, OEM scrim, night glow), and `data/car_profiles.json` lists four cars with no shift field. The real target today is `Signals.shift_rpm` = max rpm × `ShiftPointPct` from the OSD (0.80 to 1.00), else the token 0.97 (`crates/fh6-kit/src/cluster.rs`). Use that; a per-car or per-gear shift rpm needs a new profile field, which is shared code (ask the coordinator).

### What the game cannot send
1. **Charging voltage and output kV.** **Replacement (recommended): erected kV as an honest MODEL readout,** stages above half charge × a nominal 50 kV, so 600 kV at the shift point, labelled MODEL in micro type. Second: drop the kV and show **engine work in this gear**, ∫ power dt from the last upshift, in kJ (verified power and timestamp; real, not a model), the dash's "stored energy".
2. **The output impulse waveform** (the oscillogram every test hall records). **Replacement (recommended): the shift log drawn as an impulse record:** each tick is a short 1.2/50-shaped mark whose height is the shift rpm error, on a time-ordered baseline, unglowing (rank 4). Second: a 400 ms rpm trace across each upshift (the rpm drop is the "tail").
3. **The test object and its flashover.** **Replacement:** the gear electrode is the load; the main arc of the cascade lands on its sphere rim (brief).
4. **Trigger command, gap spacing.** **Replacement:** the gear edge is the trigger; the OSD `ShiftPointPct` is the "gap setting" (a shorter gap fires earlier), shown as the shift-rpm line in the log.
5. **Sound, ozone, hall lighting.** **Replacement:** one-frame light spill on plate rims during the cascade (B5); nothing else.

## 6. Edge cases
- **Max rpm 0 or tiny:** no charge, no cascade, strip off until max rpm > 1,500. **Idle near max:** use shift − idle ≥ 1,000 rpm, else f from rpm ÷ shift.
- **High-revving (12,000+) and diesels (4,500):** f is a fraction, so the ladder looks the same. The log window is the problem: with the fallback 0.97 the limiter is only 135 rpm above the shift point at 4,500 rpm (go window 4,215 to 4,515 passes the limiter at 4,450) and 270 rpm at 9,000 (**Computed**). Rule: "at the limiter" (warning) wins over go; go is |error| ≤ min(150, 0.5 × (max − shift)).
- **EVs:** one gear, no edges, so no cascade and the log hides; idle 0 gives f = rpm ÷ shift.
- **Reverse, neutral:** no cascade on R or N edges; N to 1 is not an upshift.
- **Gear above 10:** two-digit glyph at 0.8 scale inside the 90 px clearance.
- **Fast upshifts:** paddles can give more than 3 edges a second in low gears. Cascades never closer than 333 ms (WCAG 2.3.1, TOKENS "nothing taller than the strip flashes faster than 3 Hz"); a skipped cascade still logs its tick.
- **Gear glitch or missed shift:** confirm the edge by the rpm drop within 300 ms (rpm falls), else drop the tick; a missed shift may trigger the family's 80 to 120 ms glitch event, never on the gear.
- **Limiter bounce (about 50 rpm a frame):** the profile is continuous, so bounce only ripples the last stage's glow by under 2%; strip stages use 150 rpm hysteresis.
- **Spikes, crashes, airborne:** clamp G for the light; airborne changes nothing.
- **Stale or paused stream:** host hides the dash. A cascade in progress is dropped, not resumed.
- **Palette extremes:** charge on primary, arcs on a near-white core with the primary as halo, shift colour for the limiter corona; red stays reserved. Dark primaries keep a 1 px brighter core.
- **Font swap:** gear and speed swap; the log has no digits.
- **Reduced flash:** the cascade becomes a 150 ms charge drain (brief), with no arc cores; strip breathes at 2 Hz.
- **Colour-only cues:** log ticks differ by position (above or below the shift line) and by mark shape (go: full impulse; early: short; limiter: clipped flat top), not colour alone.
- **Cockpit only:** cockpit anchor (1920, 1835), envelope 1440 × 560. The horseshoe (radius 260, 220°) spans 520 px plus the gaps; arc length 998.3 px, 90.8 px between gap centres (**Computed**).

## 7. Signature moments
**Limiter** (only the strip strobes: 10 Hz at 50% duty, 2 Hz breath in gentle mode):
- L1, the brief: steady corona in every gap in the shift colour. Real corona in air is a faint blue-violet glow (section 3), so the corona is a low-luminance halo, never an arc.
- L2, **recommended with L1: "charged and waiting".** Every stage full, the 1 px plates take a thin steady rim light, and the trigger gap (stage 1) alone holds a brighter corona dot, the one that will fire.

**Gear change (upshift cascade)**, one 50 ms event, under 3,000 px² of arc (at most 125 px of 2 px arc per gap, **Computed**), then the recharge:
- G1, the brief: top-down through the gaps into the gear electrode, 50 ms.
- G2, **recommended: trigger-first, accelerating.** The trigger gap fires first and the sequence speeds up as it climbs (each gap sees a larger overvoltage, section 3): at 60 fps that is 3 frames, gaps 1 to 3, 4 to 8, 9 to 12, then one main arc to the electrode. If the board puts stage 1 at the top of the horseshoe, the real order is also "top-down", so the brief and the physics agree. Each stage's charge empties as its gap fires, and the ladder recharges by the real transient (section 4.4).
- G3, **all at once, like the photograph:** every gap lit for one frame (B1), then a 150 ms afterglow fade on the plate rims. Closest to the benchmark, but less to watch; good as the reduced-motion option.
Each arc is one jagged polyline per gap generated at load (brief), re-seeded per shift so no two cascades look alike.

## 8. What it needs from the 4K library
From the pre-build (PR #18 branch, `PREBUILD.md`): ArcLadderCascade has **no kit**. Its insulators are listed as "optional profile strips", with the brief's analytic bevel as the default; there is no `assets/clusters/arc_ladder_cascade/prebuild/manifest.json`. The asset rules still ask for at least one bespoke ComfyUI and one bespoke Blender asset, visibly used (`CLUSTER_PROMPT.md`).

Shared parts it can reuse: `chrome_matcap` and `chrome_fresnel` (KineticLiquidMetal, computed) for the polished discharge sphere and the gap balls; `polished_steel_matcap` (PaganiHorologerie) as an alternative; `shift_led_32_off` / `_on` (SimInputTrace) only if the board accepts 32 px caps in the 36 px strip; `fuse_sparks` (AmgMbuxSupersport) is ember-like, not an air arc, so not suitable. Saira Condensed is in `assets/fonts/saira-condensed`.

LIBRARY GAP: `marx_ball_gap_pair`, Blender sprite set, a pair of polished brass or nickel gap balls on short stems with the gap between them, about 40 × 20 px per pair at 1:1 (2× master), rest key plus the two G-swing keys, so each of the 12 gaps is real hardware. Blender hero library.

LIBRARY GAP: `ceramic_insulator_sheds_normal`, Blender tile, seamless 512 × 4096 (the brief's 512 strip, made 4K tall) of a glazed brown or grey porcelain insulator with sheds, normal plus rough passes, for the hairline insulators if the board draws them as strips. Blender hero library.

LIBRARY GAP: `air_arc_core_luma`, ComfyUI (SDXL base and refiner), seamless 2048 × 128 greyscale: a long-exposure spark channel in air, white core with branching violet-edged filaments, no frame; dressing along each jagged polyline, tinted by the palette in the kit. The geometry stays SDF.

LIBRARY GAP: `marx_charge_profile_lut`, computed (CPU, exact), 12 × 1024, 16-bit linear: V_k(t) ÷ V₀ of section 4.3 for t from 0 to 59.047 RC, so the dash reads a table; tested against the section 4.3 values. asset-forge `prebuild` computed map.

## 9. Departures and open questions for the board
1. **Stylised timing.** The 50 ms sequence is about 5 × 10⁵ times slower than a real erection; kept as intentional motion and labelled (section 3).
2. **Firing order.** Real erection starts at the trigger gap next to the supply. Recommended G2, with stage 1 placed at the top of the horseshoe so "top-down" stays true.
3. **Gap ends as balls**, not only 1 px plates (B2): the plates stay the capacitors, the gaps become sphere pairs (library gap 1).
4. **Catalog maths row:** R is the loop resistance per section, and 1.1 k² RC holds only to stage 5; stage 12 is half charged at 59.0 RC (section 4.3).
5. **Shift target source:** `car_profiles.json` has no shift rpm; use `Signals.shift_rpm` (section 5). The catalog brief needs its wording fixed.
6. **rpm as the transient's clock (MODEL)**, linear or squared time map (section 4.4).
7. **Shift log window** narrower than 150 rpm on low-revving cars (section 6).
8. **Arc colour.** Real air arcs are white-cored with blue-violet nitrogen light; the brief uses palette roles. Recommended: near-white core always, palette primary as the halo, optional "true air" violet in `config.extra`.
9. **Sibling distance.** SolarisWarpCore is two straight vertical columns ringed by hoops; NeuralCyberSynapse a branching tree; AeroPlasmaBlade a wide glowing V across the hood; EvaBioSync a patient monitor with hexagon cells; this dash is a horseshoe ladder of twelve small gaps round a sphere. Outside the category, RattrapanteSector also scores each upshift against the shift rpm, as a split hand and a five-dot shot group on a dial. To stay distinct, our log is a straight, time-ordered row of twelve impulse marks against one horizontal shift line, unglowing, with no dial, no dots and no hands.
10. **Bespoke assets** are required although PREBUILD lists no kit (section 8).

## 10. Sources
Marx generators
- Wikipedia, Marx generator: https://en.wikipedia.org/wiki/Marx_generator
- Jim Lux, Marx Generators, High Voltage Experimenter's Handbook (1998), mirror: https://pe2bz.philpem.me.uk/Power/-%20-%20Power-Design%20-%20-/HighVoltage/marx.htm
- Prestwich, K. R., Johnson, D. L. (1969), Development of an 18-megavolt Marx generator, PAC 1969: https://proceedings.jacow.org/p69/PDF/PAC1969_0064.PDF
- Lockwood, G. J., Schneider, L. X., Neyer, B. T., Ruggles, L. E. (1987), Diagnosing high-reliability, low-jitter Marx generators, Rev. Sci. Instrum. 58: https://www.osti.gov/biblio/6488646
- Lockwood et al. (1985), Photon diagnostics leading to an improved Marx: https://www.osti.gov/biblio/5641467
- Schneider, L. X. (1983), Development of a high-reliability 6.0-MV, 390-kJ Marx generator: https://www.osti.gov/biblio/6078674
- Sandia, How does the Z machine work: https://www.sandia.gov/z-machine/about-z/how-z-works/ and https://sandia.gov/z-machine/?p=84
- Pfiffner Group (Haefely), SGVA: https://www.pfiffner-group.com/products-solutions/details/sgva
- Not read today (step 1 leads): Kuffel, Zaengl and Kuffel, High Voltage Engineering: Fundamentals (2000), impulse generator chapter (efficiency, erection, 1.2/50); Bluhm, Pulsed Power Systems (2006); Marx (1924), Elektrotechnische Zeitschrift 45, 652 to 654.

Photographs and halls
- Commons, Zap!.jpg: https://commons.wikimedia.org/wiki/File:Zap!.jpg
- Commons, High-Voltage Impulse Test System.jpg (TU Dresden): https://commons.wikimedia.org/wiki/File:High-Voltage_Impulse_Test_System.jpg
- Commons, 800 kV Marx Generator.jpg: https://commons.wikimedia.org/wiki/File:800_kV_Marx_Generator.jpg
- Commons, Marxgeneratorfz.JPG: https://commons.wikimedia.org/wiki/File:Marxgeneratorfz.JPG
- Commons, Category Marx generators: https://commons.wikimedia.org/wiki/Category:Marx_generators
- Deutsches Museum, high-voltage installation: https://www.deutsches-museum.de/en/museum-island/exhibitions/electric-power/high-voltage-installation
- Technisches Museum Wien, high-voltage demonstration: https://www.technischesmuseum.at/event/high-voltage_demonstration&No=00125890&Event_No=undefined

Light of discharges
- Wikipedia, Ionized-air glow: https://en.wikipedia.org/wiki/Ionized-air_glow

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row, Flash and telemetry, siblings), `CLUSTER_PROMPT.md` (the bar, asset rules), `docs/design/families/sci-fi.md`, `data/design_tokens.json` (motion.limiterStrobe, gearChange, ignitionSweep), `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-core/src/profiles.rs`, `data/car_profiles.json`, `crates/fh6-kit/src/cluster.rs`, PR #18 `PREBUILD.md`, sibling notes `solaris_warp_core`, `neural_cyber_synapse`, `aero_plasma_blade`, `eva_bio_sync` and `rattrapante_sector` `RESEARCH.md`.

## 11. Ahead-of-build status (orch-sci-fi, 2026-12-01)

**Partial, paused 2026-12-01 (pace rule).** Step 1 was started ahead of the dash thread by the orch-sci-fi conductor's research pass and stopped by the coordinator before it finished. Nothing was committed by that pass. Labels as in the header.

### 11.1 Done, and what the build thread can skip

| Item | State | The build thread |
|---|---|---|
| Fact check of sections 1, 3 and 4.1 (11.2) | partly done | skips the rows in 11.2; still checks Prestwich and Johnson (scanned PDF, no text layer here), Kuffel ch. 2, AiM and MoTeC primary manuals |
| Reference photos on `D:\FH6\dashes\arc_ladder_cascade\references\` | 3 saved (`ref_01` Zap!, `ref_06`, `ref_08`) with `SOURCES.md`; 13 more listed there with checked URL, licence and author, not saved (Wikimedia HTTP 429) | fetches the 13 listed rows, one every 10 s or more |
| 5-golden inspection | goldens viewed (LiquidGlass 03, PorscheAnalog 02, BoschDdu 03, Gt7HoodPro hood 03, RetroCyber 02); table not written | writes the take/avoid table |
| Kit and prebuild reuse gate | not run | runs `KPR1` to `KPR5`. Seen so far: no `assets/clusters/arc_ladder_cascade/`; `D:\FH6\dashes\arc_ladder_cascade\` has empty `boards\` and `masters\`, four scaffold goldens in `renders\goldens-main\`, a `research\` copy of this file |
| Board geometry, sibling separation | not done | does it |

### 11.2 Fact check (2026-12-01)

| Fact | Label | Source or working |
|---|---|---|
| Zap!.jpg: ten round capacitors, nine ball gaps all sparking at once, long spark at left, Maker Faire 2009 San Mateo; author Steve Jurvetson, CC BY 2.0, taken 2009-05-31; 499 × 481 px | Cited | Commons file page and API. **New:** the same description says the machine makes "six hundred thousand volts", so 600 kV is also the benchmark's own figure |
| "If the generator is allowed to charge long enough, all capacitors will attain the same voltage"; "about 2VC across the second spark gap"; "amplified and steepened"; "in practice the value is less"; Rc never above the charging voltage; Marx 1924 | Cited | Wikipedia, Marx generator |
| "The traditional Marx generator operating in air has all the gaps in a line", UV from the bottom gap lowers the upper gaps' jitter | Cited | **Lux 1998 only.** Wikipedia does not have this sentence; it says gaps are placed close "for maximum UV light exchange" (coaxial section). Fix in B3 |
| "Several seconds" charging time constant; "at least 20 seconds" for the 1 MV example (10 stages of 100 kV, 1 µF, 50 mA); erected C = stage C ÷ n | Cited | Lux 1998 (3 May 1998) |
| Z: 36 Marx, sixty 2.6 µF, 43 nF erected, 85 kV → 5.1 MV, 20 MJ (90 kV → 5.4 MV, 23 MJ) | Cited | Sandia, How Z works |
| Z Marx banks under oil | Cited, other source | Not on the Sandia page cited in section 1; Sandia/OSTI reports found by search say the Marxes sit in a circular oil tank. Keep as cited only once the build thread opens one of them |
| Lockwood et al. 1987: switch closing seen by fibre optics; jitter 2.6 ns, 3.2 MV, 16-stage PBFA-I Marx | Cited | OSTI 6488646 |
| Schneider 1983: 6 MV, 390 kJ DEMON prototype, "sub-10 ns Marx jitter" | Cited | OSTI 6078674 |
| Haefely SGVA: "20 kV to 10'000 kV", "20 kJ or 30 kJ as per stage energy", resistor bins at each stage | Cited | Pfiffner page; note the page title says 400 kV to 10,000 kV (inconsistent lower bound) |
| Deutsches Museum: "almost one million volts in two millionths of a second", impulses "50 millionths of a second", fine-wire evaporation; running since 1953 | Cited | museum page |
| Air discharge "blue–purple–violet"; dry-air spectrum "dominated by the emission lines of nitrogen" | Cited | Wikipedia, Ionized-air glow. Precision: the nitrogen sentence is about lightning, not sparks |
| Paschen: V_B = B p d ÷ ln(A p d ÷ ln(1 + 1/γ)); air A = 112.50 (kPa·cm)⁻¹, B = 2737.50 V/(kPa·cm); minimum 327 V at 7.5 µm; a 1 m gap about 3.4 MV; fails for large gaps (streamers, Meek) | Cited | Wikipedia, Paschen's law. Use: a 50 kV stage gap is centimetres long; gap length on the board is stylised |
| Erection time of an air test generator | Unconfirmed | one patent found by search gives about 10 ns for full erection of its design; Kuffel not read |
| 1.2/50 µs tolerances ±30% front, ±20% tail, ±3% peak | Unconfirmed | textbook via search, not IEC 60060-1 itself |
| AiM: LED colour and the rpm that turns each LED on or off, "also depending on the gear number"; the Shift Light Module has ten RGB LEDs | Cited | aim-sportline.com Shift Light Module page |
| MoTeC: gear-dependent shift-light tables (gear as an axis, rpm thresholds per stage) | Unconfirmed | search summary of CTN0031; the PDF text could not be read here |
| `Signals.shift_rpm` = max rpm × `ShiftPointPct` (OSD, clamped 0.80 to 1.00), else tokens `revStages.shiftPct` (0.97 in code default) | Cited (code) | `crates/fh6-kit/src/cluster.rs` lines 288 to 309; `crates/fh6-core/src/config.rs` `SHIFT_POINT_MIN`/`MAX`; `crates/fh6-osd/src/model.rs` `RowId::ShiftPoint` |
| Prestwich and Johnson 1969 quotes (triggered plus overvolted gaps, last seven simultaneous, Hermes I resistors, Hermes II 1 MJ) | Cited 2026-11-28, not re-read | scanned PDF, no text layer |

### 11.3 Left to do

1. Fetch the 13 listed photos (11.1).
2. Write the 5-golden take/avoid table.
3. Run `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`).
4. Board geometry: 220° horseshoe, 12 stages at radius 260, sphere at the gear, 36 px 15-pod strip, speed, 12-tick log, arc area under 3,000 px²; fit under y −320 and the 90 px gear clearance; sibling separation at thumbnail size.
5. Fix B3's citation (Lux only) in section 1.
