# LorenzButterfly: research note

Build #33, catalog row 60, category Abstract, target `concept`, family Fluid / Generative, views cockpit and hood. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used below: **Cited** means read from the named source on 2026-11-28 (link given). **Computed** means worked out here with `python3 -I` and numpy from cited constants; the inputs and numbers are given so the dash's unit tests can assert them (scripts: fourth-order Runge-Kutta, step 0.005 unless stated). **Our reading** is a conclusion or idea for this dash, open to the direction check.

## 1. The real display or benchmark

A `concept` dash names one real object. **Ours is the Wikimedia Commons plot "Lorenz attractor yb.svg"** (a featured picture on English Wikipedia; corrected 2026-12-01: its lines run from yellow to brown on black, not yellow on blue), derived from Wikimol's "Lorenz system r28 s10 b2-6666.png" (computed in Fractint with a time step of 0.001, public domain, now in the Wikipedia article's gallery; the article's lead image is an animated GIF) and Dschwen's "Lorenz attractor.svg" (**Cited**, both Commons file pages, read 2026-12-01). Its file page calls it "An icon of chaos theory", a projection of one trajectory with the "canonical" values r = 28, σ = 10, b = 8/3 (**Cited**, [Commons file page](https://commons.wikimedia.org/wiki/File:Lorenz_attractor_yb.svg)). It is the picture most people mean by "the butterfly", which is why it beats the original 1963 figure as the measuring stick.

What makes it recognisable (**Our reading**, from the plot and checked against the maths in section 4):
1. **Two lobes, two holes.** Each wing is a tight spiral round an empty eye. The eyes are the resting points C±; the trajectory never comes nearer to them than about 3.5 units (**Computed**, closest approach in 8,000 samples of the attractor), so each wing has a clean dark hole of about 100 px at this dash's 30 px per unit. (Rechecked 2026-12-01 with every step of 64 × 500 units sampled: the rare closest approach is 2.0 units, so the guaranteed hole radius is about 52 px at 26 px per unit; the 3.5 unit figure holds for sparse samples only. **Computed**.)
2. **One line, never crossing itself in 3D.** It is a single thin curve; the apparent crossings are projection. A glowing trail with depth sorting (the brief's "far to near") keeps that honest.
3. **Proportions.** In x-z the figure is about 38 units wide (x from -19.3 to +19.3) and 46 units tall (z from 1.7 to 47.4), with a waist at x = 0 near z = 15 to 25 where the two wings hand over (**Computed**, 64 trajectories, 500 time units each).
4. **Dense outer rings, sparse switching strands.** Most loops stay on one wing; the handovers are fewer and wider. Lorenz's own Figure 1 shows the same irregular lobe switching in time (**Cited**, Lorenz 1963 p. 137).

The **historical anchor** is Lorenz's Figure 2 of 1963: projections on the X-Y and Y-Z planes of the trajectory from iteration 1400 to 1900, integrated with a step of 0.01 from (0, 1, 0) (**Cited**, [Lorenz 1963](https://scispace.com/pdf/deterministic-nonperiodic-flow-1k20vjsax3.pdf) pp. 136-137). The **physical twin** is the Malkus waterwheel, a leaking-bucket wheel whose motion obeys the Lorenz equations: at low inflow it turns steadily one way, at higher inflow it reverses chaotically (**Cited**, [Wikipedia, Malkus waterwheel](https://en.wikipedia.org/wiki/Malkus_waterwheel)); Illing et al. built one from a 16.5 inch BMX wheel and 56 syringes with a magnetic brake and synchronised a Lorenz model to it (**Cited**, [arXiv 1202.5508](https://ar5iv.labs.arxiv.org/html/1202.5508) §II). **Our reading:** the waterwheel is a lovely story (steady rotation at cruise, reversals near the shift point) but its look is a wheel, not the figure; the plot stays the benchmark. No better real target was found.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | The benchmark: "Lorenz attractor yb.svg" | https://upload.wikimedia.org/wikipedia/commons/5/5b/Lorenz_attractor_yb.svg (to confirm) | [Commons](https://commons.wikimedia.org/wiki/File:Lorenz_attractor_yb.svg) |
| 2 | Its source PNG, the Wikipedia lead image | to confirm | [Commons](https://commons.wikimedia.org/wiki/File:Lorenz_system_r28_s10_b2-6666.png) |
| 3 | Lorenz 1963 Fig. 2, X-Y and Y-Z projections | PDF p. 137 | [scispace](https://scispace.com/pdf/deterministic-nonperiodic-flow-1k20vjsax3.pdf) |
| 4 | Lorenz 1963 Fig. 4, the map of successive z maxima | PDF p. 138 | same |
| 5 | Lorenz 1963 Fig. 1, Y against time | PDF p. 137 | same |
| 6 | Solutions at ρ = 13, 14, 15, 28 (spiral versus butterfly) | in the article gallery (to confirm) | [Wikipedia](https://en.wikipedia.org/wiki/Lorenz_system) |
| 7 | Bifurcation diagram with 13.926, 24.06, 24.74 | https://arxiv.org/html/2009.11017/x1.png (to confirm) | [arXiv 2009.11017](https://arxiv.org/html/2009.11017) |
| 8 | Basins of C± at r = 20 | .../x2.png (to confirm) | same |
| 9 | Basins at r = 24.5, three attractors | .../x4.png (to confirm) | same |
| 10 | x(t) while r drifts down through 24.06 | .../x6.png (to confirm) | same |
| 11 | Malkus waterwheel simulation figure | to confirm | [Wikipedia](https://en.wikipedia.org/wiki/Malkus_waterwheel) |
| 12 | A real Malkus-Lorenz waterwheel (photo, Fig. 1) | to confirm | [ar5iv 1202.5508](https://ar5iv.labs.arxiv.org/html/1202.5508) |
| 13 | Y-Z phase plot of the Lorenz 1963 model | [Physiome PNG](https://models.physiomeproject.org/w/randall/Lorenz_1963/file/c8321a0c35604ad741c146993945a20baf087223/Phase%20space%20trajectory%20yz.png) | [Physiome](https://models.physiomeproject.org/w/randall/Lorenz_1963) |

Drive `references` folder: https://drive.google.com/drive/folders/1Zlaim1FFMNR8x27A8unePgbKMQXrAe3J (holds `SOURCES.md`; no image bytes saved, the PC fetches the URLs).

## 3. How the real thing behaves, with motion notes

The benchmark is a still plot, so "behaviour" here is the flow's own, at the brief's mapping ρ = 28 × rpm ÷ shift rpm and clock of one model unit per 50 m (floor 0.5 unit/s). All times **Computed** unless marked.

| State | ρ | What the equations do | Motion note |
|---|---|---|---|
| Engine off / start-up | 0 | Origin is the only attractor (**Cited**, Lorenz 1963 p. 135: all roots negative for r < 1). Points slide to the origin. | One still light at (0, +215). On start-up at idle (e.g. 800 of a 6,790 rpm shift point, ρ = 3.30), a point held 1e-6 off the z axis needs ln(10⁶) ÷ λ₊ to lift off, λ₊ = 1.80: **7.7 units = 385 m, or 15 s parked**. See section 6. |
| Idle | 1.35 to 5 | Eyes appear at ρ = 1; spirals from ρ = 1.3456. Decay of a spiral: Re λ = -0.93 at ρ = 5, 0.71 turns per e-fold, loop period 1.51 units. | Eyes near the origin; anything that moves settles within about 5 units (250 m or 10 s parked). Still. |
| Cruise | 8 to 14 | Re λ = -0.60 at ρ = 10 (1.65 turns per e-fold, period 1.02 units); e-fold length 84 m. | When the revs change, the eyes slide along the parabola and the points chase them in a few loops. Two still lights at steady cruise. |
| Mid to high revs | 14 to 24 | Transient chaos from 13.926 (**Cited**, Doedel et al.: ρ_hom ≈ 13.9265; "preturbulence"). Re λ = -0.155 at ρ = 20 (8.95 turns per e-fold), -0.023 at ρ = 24 (67 turns). | Settling slows sharply: at ρ = 20 a 0.5 unit offset needs about 17 units (875 m) to fall below 1 px; at ρ = 24 about 120 units (6 km). The spirals are the figure here. |
| Shift window | 24.06 to 24.74 | Chaotic attractor born at 24.0579 beside the stable eyes; about 20% of a sphere of starts ends in an eye at r = 24.5 (**Cited**, Cantisán et al. §2, Fig. 4). | A point already flying stays flying; a point near its eye stays there. |
| Pull to the limiter | 24.74 to 28 | Eyes become unstable in a subcritical Hopf at 470 ÷ 19 = 24.7368 (**Cited**, Lorenz 1963 p. 136; Doedel et al.). Outward e-fold at the eye: 126 units at ρ = 25, 10.6 units (532 m) at ρ = 28. | **The wings are slow to appear** (section 4.4): from a settled eye, the first switch to the other wing comes after 13 to 58 units (0.65 to 2.9 km) of driving. |
| Limiter | 28 (clamped) | Butterfly; largest Lyapunov exponent 0.906 per unit. | Only the lamps strobe; eyes steady `shift`. |
| Upshift / lift | falls below 24 | Catch rule of the brief: each point set 0.5 units from its eye, trail fades over 300 ms. Without it, the median capture at ρ = 20 is 19 units (0.97 km) and at ρ = 24 only 20 of 300 points are captured in 2,000 units. | Wings fold in about one loop; spirals then decay at that ρ's rate. With the parameter drifting, chaos outlives the bifurcation: drifting down at 10⁻³ per unit, capture comes at a mean r = 23.07 (**Cited**, Cantisán et al. §3, Fig. 7), which supports catching on the gear change rather than waiting. |
| Braking / downshift | rises | A downshift raises ρ; same physics as a pull. | Blip on downshift may cross 24.74 briefly; the slow onset means no wing flicker. |
| Lateral G | any | The view turns about the vertical (z) axis, 12° per g. | A turn never changes a height, so the rpm numerals stay put. |
| Reverse / neutral | from rpm | ρ follows the revs; revving in neutral at rest runs the clock at its floor. | See section 6. |

## 4. The maths / physics

### 4.1 The model and constants
- x′ = σ(y − x), y′ = x(ρ − z) − y, z′ = xy − βz; Lorenz printed X′ = −σX + σY, Y′ = −XZ + rX − Y, Z′ = XY − bZ (equations 25 to 27), with σ = 10 and b = 8/3 "following Saltzman (1962)" and r = 28 "the slightly supercritical value" (**Cited**, Lorenz 1963 pp. 135-136). σ is the Prandtl number, ρ the Rayleigh number ratio, β a geometric factor (**Cited**, [Wikipedia](https://en.wikipedia.org/wiki/Lorenz_system)).
- Resting points C± = (±√(β(ρ − 1)), ±√(β(ρ − 1)), ρ − 1); Lorenz gives (6√2, 6√2, 27) at r = 28 (**Cited**). **Computed:** x = ±8.485281, z = 27 at ρ = 28; (4.898979, 4.898979, 9) at ρ = 10.
- Stability bound ρ_H = σ(σ + β + 3) ÷ (σ − β − 1) = 470 ÷ 19 = 24.736842 (**Cited**, Lorenz eq. 34 "r = 470/19 = 24.74"; **Computed** 24.736842105).
- ρ_hom = 13.9265, ρ_het = 24.0579 (**Cited**, Doedel, Krauskopf and Osinga; they credit the homoclinic explosion to Sparrow 1982 and the 24.06 estimate to Kaplan and Yorke). Sparrow's book itself was not opened: step 1 may confirm the values there.
- Lyapunov exponents at ρ = 28: 0.90563, 0, −14.57219, Kaplan-Yorke dimension 2.06215 (**Cited**, [Sprott](https://sprott.physics.wisc.edu/chaos/lespec.htm)). **Computed** (QR method, 1,000 units): 0.9008, −0.0037, −14.5637, sum −13.66666 against the exact −(σ + 1 + β) = −13.66667, dimension 2.0619. The tests should assert the sum exactly and λ₁ within 0.02.
- Tucker proved, by interval arithmetic and normal forms, that the classical Lorenz system has a strange attractor (Smale's 14th problem), Found. Comput. Math. 2 (2002) 53-117 (**Cited**, [MathWorld news](https://mathworld.wolfram.com/news/2002-02-13/smale14th/), [Tucker's page](https://www2.math.uu.se/~watuc425/main/rodes.html)); his sanity check integrates with standard fourth-order Runge-Kutta, as this dash does.

### 4.2 Eigenvalues the tests can assert (Computed)
| ρ | origin λ₊ | eye: real λ | eye: complex pair | turns per e-fold | e-fold in metres |
|---|---|---|---|---|---|
| 5 | 2.882 | −11.809 | −0.92872 ± 4.1476i | 0.71 | 54 |
| 10 | 5.466 | −12.476 | −0.59550 ± 6.1742i | 1.65 | 84 |
| 14 | 7.160 | −12.878 | −0.39449 ± 7.3270i | 2.96 | 127 |
| 20 | 9.341 | −13.357 | −0.15479 ± 8.7087i | 8.95 | 323 |
| 24 | 10.632 | −13.622 | −0.02253 ± 9.4896i | 67.0 | 2,219 |
| 28 | 11.828 | −13.855 | +0.09396 ± 10.1945i | (outward) | 532 |

Spirals begin at ρ = 1.34562. The catalog's "9 turns at ρ = 20, 67 at ρ = 24" and "spirals from 1.35" check.

### 4.3 The catalog row, rechecked (Computed)
- ρ_H = 24.7368 = 470 ÷ 19: **checks**. Eyes at x = ±8.4853, z = 27 at ρ = 28: **checks**. Butterfly over the last 1 − 24.7368 ÷ 28 = 11.65% of the revs: **checks** (11.7%); 24.0579 ÷ 28 = 85.9%: **checks** ("from 86%").
- Mirror symmetry bit for bit: two points (x, y, z) and (−x, −y, z) in float32 stayed exact negatives after 200,000 steps (1,000 units). **Our reading:** round-to-nearest is sign-symmetric, so this holds with or without fused multiply-adds as long as both points run the same instruction sequence. **Our reading:** the safest form is to integrate one point and draw the other as its mirror; the brief's "no FMA" is then unnecessary.
- Settling from 0.5 units off the eye in any direction: 60 of 60 at ρ = 5, 14, 20, 23 and 24 (**checks**), and still 60 of 60 at 24.3, 24.5 and 24.7 (very slowly).
- Transient capture times from points on the ρ = 28 butterfly (capture = within 0.5 of an eye, 300 points): median 6.9 units (0.34 km) at ρ = 14.5, 11.6 units at 18, 19.4 units (0.97 km) at 20, 49 units (2.45 km) at 22; at 24 only 20 of 300 in 2,000 units. The catalog's "median of 1 km at ρ = 20, most never settle at 24": **checks**.
- Gear pad: 14.5% of trail samples fall inside the Ø200 pad at (0, −40): **checks** ("about 14%").
- **Superseded 2026-12-01 (section "Research-ahead check"):** with every RK4 step sampled the extents are larger: |x| 19.60, |y| 27.25, z 0.87 to 47.90; at 30 px per unit ±588 at rest, ±713 at 12°, bound ±745; 29 px per unit gives a bound of exactly ±720 (no margin); in the hood 36 px per unit gives a bound of ±894, still outside ±880 (35 px gives ±869). The two bullets below keep the pre-research numbers for the record.
- **Width at rest and turned: needs a small fix.** With 64 trajectories of 500 units, |x| reaches 19.34, so the figure spans **±580 px** at rest (catalog ±565), **±703 px** at 12° (catalog ±683), and the bound x_max cos 12° + y_max sin 12° = 24.47 units gives **±734 px** (catalog ±715), which is 14 px outside the ±720 cockpit envelope. Rare excursions only, but the catalog row should carry the new numbers and the dash should either use 29 px per unit or fade the trail over the last 20 px of the envelope.
- **Hood: needs a fix.** At the brief's 40 px per unit the figure spans ±773 px at rest, ±883 at 8° and ±937 at 12° (bound ±979), outside the hood envelope's ±880. Either **36 px per unit** (bound ±881 at 12°, at the edge; 35 px gives ±857) or a hood turn limit of about 7.5°. Vertically the hood figure is 7 × 45.6 = 320 px of the 400 available: fine.
- Cockpit heights: z from 1.7 to 47.4 maps to Y = +200 to −206 at 8.9 px per unit about +215, inside the envelope (−320 to +240) and clear of the lamps at −296. About 10% of trail samples sit below Y = +100, near the speed pad.

### 4.4 Integration step and the clock (Computed)
- **Stability.** The largest Jacobian eigenvalue modulus on the attractor is 21.8 (at the origin it is 22.8 at ρ = 28). RK4's real-axis limit is 2.785, so h must stay below about 0.12; empirically no point blew up at h = 0.13 and 40 of 200 did at 0.15. The brief's h = 0.005 sits 25 times inside the limit.
- **Accuracy.** Against h = 0.000625: error 5.4e-6 after one unit at h = 0.005, 1.5e-4 at 0.01, 4.7e-3 at 0.02. Any step departs from the reference by a whole unit after 6 to 15 units (that is chaos, λ₁ = 0.906, not error); the figure's shape does not depend on it.
- **Steps per frame** (clock = max(v ÷ 50 m, 0.5 unit/s)): 0 to 90 km/h: 0.5 u/s, 1.67 steps a frame at 60 Hz, 0.83 at 120 Hz; 200 km/h: 3.7 and 1.85; 300 km/h: 5.6 and 2.8; 500 km/h: 9.3 and 4.6. Use a fixed step with a remainder accumulator, never a variable step, so the mirror and the tests stay deterministic. A whole frame as one step (up to 0.046 units) would still be stable but visibly less accurate.
- **The trail's chord.** 1,000 samples over 20 units is one sample per 0.02 units; on the butterfly the chord between samples is 21 px median and up to 92 px, so a polyline of raw samples looks faceted on the fast outer loops. Store the vector field with each sample (it is free from RK4's k₁) and draw cubic Hermite segments, or keep every step (4,000 samples). **Our reading:** Hermite.
- **The wings come late (the main finding).** At ρ = 28 a point rests on an unstable eye and leaves it by only e per 10.6 units. Ramping ρ from a settled eye to 28 and holding it: first switch to the other wing after 5.6 to 8.1 units from ρ = 10 with a fast ramp (0.5 to 1 unit), 13 to 58 units from ρ = 18 or 22. With the brief's clock a pull lasts about 1 to 2 units (2 to 4 s at 100 km/h), so **during a normal pull and shift the butterfly is never drawn**: the point only loops, widening, round its eye, and the upshift catches it. The butterfly appears only after long running at 86% revs or more (a top-speed run). Section 7 gives fixes; the catalog's Signature line describes a figure the driver would rarely see, and the lead should know.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| ρ (eyes, figure, lamps) | `rpm`, `Signals::shift_rpm` (= max rpm × the shift % setting, default 0.97) | verified | ρ = clamp(28 × rpm ÷ shift_rpm, 0, 28); note `Signals` has one shift rpm, not one per gear as the brief says |
| Eyes on the parabola, numerals | ρ | verified | closed form x = ±√(β(ρ − 1)), z = ρ − 1; numerals at the height of their rpm |
| Model clock | `speed`, `timestamp` | verified | Δt_model = max(v × Δt ÷ 50 m, 0.5 × Δt), Δt from the packet timestamp (u32 ms, wraps after 49.7 days) |
| Clock, alternative | `race_progress.distance_traveled` | **unverified** under AGENTS.md rule 1 (not one of the fields the 20 golden packets cover); replacement: speed × Δt, already the primary clock | Δdistance ÷ 50 m; fall back to speed × Δt when it does not advance (free roam may not count it) |
| Catch | `gear` | verified | gear change, or ρ < 24 with a point more than 3 units from its eye |
| Gear numeral | `gear` | verified | R and N as `Signals` encodes them (step 1 confirms) |
| Speed | `speed` | verified | km/h or mph from `AppConfig` |
| View turn | `g_lat` | verified | 12° per g, clamped to ±1 g, through a `ribbon` spring; hood limit per 4.3 |
| Curve brightness | `throttle` | verified | the brief's mapping; capped at 30% of the gear's luminance |
| Wing hue (idea) | sign of x of each point | computed from the model | colour law allows hue for sense of rotation: x is the convection roll's speed and its sign the roll's direction (**Cited**, Cantisán et al. §2: C± "correspond to convection rolls with the two possible directions of rotation") |
| Optional | `yaw_rate`, `torque`, `cylinders` | **unverified** under AGENTS.md rule 1; replacements: lateral acceleration for the turn, nothing for the others | not needed; section 9 Q5 |

**What the game cannot send.** The benchmark is a plot, so nothing on it is missing data, but its physical meaning is: the convection cell's temperature field (y and z are temperature modes, **Cited**, Cantisán et al. §2) and the waterwheel's inflow.
- **The convection cell. Replacement ideas:** (a) **recommended:** the two wings take two hues from the palette ramp, one per sense of rotation of the roll, so a switch of wing is a visible reversal of the convection, as the Malkus wheel reverses; (b) a faint ghost of the Lorenz map (Lorenz Fig. 4: each new z maximum against the last) as rank-5 dots under the speed pad, filling only in the butterfly. Both are the model, not data: labelled MODEL.
- **The waterwheel's inflow. Replacement idea:** the throttle already sets the curves' brightness; nothing more is needed.

## 6. Edge cases

- **Max rpm 0 or tiny:** shift_rpm ≤ 1 gives ρ = 0 (one still light); `Signals` already floors the divisor at 1.
- **Idle near max (shift % high, rpm range narrow):** ρ at idle may be above 14; the figure then rests in slow spirals at idle. Fine, it is still.
- **12,000+ rpm engines and diesels at 4,500:** ρ is a fraction of shift rpm, so the figure is the same; only the numeral column changes.
- **EVs** (idle 0, single gear): no gear change ever catches the points; the "ρ < 24 and more than 3 units out" rule does it on a lift. The start-up lift-off (15 s parked) is worse with idle 0: ρ = 0 until moving.
- **Start-up lift-off:** seed each point 0.5 units from its eye whenever ρ first exceeds 1.5 (the same rule as the catch), rather than relying on the 1e-6 nudge, so the eyes are lit at once.
- **Reverse, neutral, gear above 10:** ρ comes from rpm only; a change into or out of R or N counts as a gear change for the catch.
- **mph and km/h, hp and kW:** the clock uses metres internally; display units only change the speed numeral.
- **Limiter bounce of about 50 rpm a frame:** ρ jitters by about 0.2 at the top, harmless to the integration; the lamps use the shared hysteresis.
- **Spikes, crashes, huge G:** clamp the turn to ±1 g through a spring; a huge speed spike could ask for many steps: cap at 64 steps a frame and drop the remainder.
- **Airborne:** speed holds, clock runs; nothing special.
- **Stale or paused stream:** the app hides the dash; on return, do not integrate the missing time (cap Δt at 0.1 s).
- **Palette extremes, random palettes:** the figure's hue ramp comes from primary, secondary and accent; eyes use `shift` only at the limiter; true-black pads stay black.
- **Font swap:** numerals sit in a fixed column, so a wider font needs the column's right edge fixed, not its left.
- **Cockpit and hood:** hood at 36 px per unit or a 7.5° turn limit (4.3).
- **Reduced flash:** only the lamps change (2 Hz breath); the figure never flashes.
- **Colour only and colour vision:** the wing hues are a bonus; the eyes' height on the parabola and the lamps carry the revs without colour.
- **NaN:** reset a non-finite point to 0.5 units from its eye.

## 7. Signature moments

**Limiter / shift strobe** (only the shift strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode):
- **L1 (recommended, the brief's):** the ten lamps strobe; both eyes hold a steady `shift` glow; the figure keeps drawing, capped at 30% of the gear.
- **L2:** as L1, and at the limiter the trail's head (the newest 0.5 units) takes the `shift` hue, steady, so the newest loops read as "past the shift point" without any flash.

**Gear change:**
- **G1 (the brief's):** the catch: each point set 0.5 units from its eye along the line to where it was, the trail fades over 300 ms, the wings fold in about one loop (0.62 to 0.72 units).
- **G2 (recommended, adds a release):** G1, plus a **release** when ρ rises through 24.74: each point is set 10 units from its eye in the eye's unstable plane (the real and imaginary parts of the outward eigenvector). **Computed:** both wings are then drawn within a median of 2.3 to 3.1 units (p90 3.5 to 5.7) at ρ = 24.8 to 28, against 13 to 58 units without it; a 6 unit kick gives 5.5 units. Pair it with a faster clock in the shift window, one unit per 50 engine revolutions capped at 3 units/s (2.3 u/s at 7,000 rpm, a wing loop every 0.27 s, both wings in about 1 s). Release and catch are mirror rules: the equations draw everything in between. It needs the catalog's maths row amended.
- **G3:** keep the distance clock and no release (honest and calm), and accept that the butterfly appears only on long runs above 86% revs; the pull itself is shown by widening spirals. Least risk, weakest signature.

## 8. What it needs from the 4K library

From the PR #18 branch (`kits.rs`, `assets/clusters/lorenz_butterfly/prebuild/manifest.json`): one computed item, `pad_rim_powder_coat` (PowderCoat surface, seed 330001, 4096² master with height and normal), the labelled grain on the rims of the gear pad and the speed pad. Nothing else; the attractor is the dash's RK4.

Shared parts it can reuse: `jewel_lamp_28_off` and `_on` from the `hakosuka_s20` kit (28 px jewel lenses, made for 10 lamps on 740 × 28; this dash's lamps are 10 on 760 × 28, so the lens fits, only the pitch differs). The Exo 2 and Barlow Semi Condensed fonts are in `assets/fonts/` (variable `Exo2[wght].ttf`), so the MSDF atlases are a pipeline run, not a gap.

LIBRARY GAP: soft glow sprite for the two eyes, 512 px master (128 px runtime), a radially exact falloff with straight alpha, tinted by the kit; the brief assigns it to ComfyUI, but a computed Gaussian-plus-halo is exact and cheaper (asset-forge computed).
LIBRARY GAP: a bespoke Blender asset, which CLUSTER_PROMPT's asset rules require of every cluster while the brief says "Blender: none"; the gear pad's rim bevel at Ø200 (216 px sprite, rest and two G-swing keys) in powder coat over true black is layout-independent because the brief states its size (Blender, hero library).
LIBRARY GAP: the fine grain for the black pads' rims that the brief gives to ComfyUI is covered by the computed `pad_rim_powder_coat`, but a ComfyUI asset is still required by the same rule; a 4096² seamless soft-grain plate for the pads' faces at 2% modulation would satisfy it (ComfyUI SDXL).

## 9. Departures and open questions for the board

1. **The clock and the release (4.4, 7 G2).** The brief's distance clock makes the signature butterfly almost never visible during a pull. The board picks G2 (release plus a faster window clock) or G3; the catalog's maths row and Signature line change with G2.
2. **Hood scale.** 36 px per unit, or a 7.5° turn limit, to stay inside ±880 px (4.3). The cockpit's rare ±734 px bound wants 29 px per unit or an edge fade.
3. **One shift rpm.** `Signals` gives one shift rpm for the car, not one per gear; the brief's "for the gear" needs either that or a learned per-gear table.
4. **Mirror by construction.** Integrate one point and mirror it, instead of two points and a no-FMA rule.
5. **Optional inputs.** `distance_traveled` as the clock (decoded, offset confirmed at check C) only if free roam advances it; yaw rate could drive the turn instead of lateral G, but lateral G is verified and reads the same in steady corners.
6. **Wing hues** by sense of rotation (5): allowed by the colour law; the board checks the ramp at ρ = 28 and that red stays reserved.
7. **Sibling separation.** `HarmonographDrive` (Psychedelic, build #41) draws a closed or slowly precessing Lissajous-like ink figure on a 640 × 80 table under the speed; this dash's figure is open, three-dimensional, fills the envelope and is mostly still at cruise (two lights). `GoldenAngle` and `HopfFibration` are not curves in time. Thumbnail test: two holes and two lights.
8. **What a user can change** without losing the model: trail hue ramp (palette primary, secondary, accent), eye glow colour (`accent`, `shift` at the limiter), trail width (2 to 4 px, `config.extra`), trail length (10 to 20 units, `config.extra`), the turn per g (`config.extra`, 0 to 12°). Defaults are the brief's.

## 10. Sources

Primary maths
- E. N. Lorenz, "Deterministic Nonperiodic Flow", J. Atmos. Sci. 20 (1963) 130-141: https://scispace.com/pdf/deterministic-nonperiodic-flow-1k20vjsax3.pdf
- E. J. Doedel, B. Krauskopf, H. M. Osinga, "Global invariant manifolds in the transition to preturbulence in the Lorenz system" (preprint): https://research-information.bris.ac.uk/ws/files/3021048/dko_preturb_preprint.pdf
- J. Cantisán, J. M. Seoane, M. A. F. Sanjuán, "Transient dynamics of the Lorenz system with a parameter drift", arXiv:2009.11017: https://arxiv.org/html/2009.11017
- J. C. Sprott, "Lyapunov Exponent Spectrum Software": https://sprott.physics.wisc.edu/chaos/lespec.htm
- W. Tucker, "A Rigorous ODE Solver and Smale's 14th Problem", Found. Comput. Math. 2 (2002) 53-117: https://www2.math.uu.se/~watuc425/main/rodes.html; MathWorld news: https://mathworld.wolfram.com/news/2002-02-13/smale14th/
- C. Sparrow, The Lorenz Equations (Springer, 1982), not opened: https://link.springer.com/book/9780387907758

Benchmark and figures
- Wikimedia Commons, "Lorenz attractor yb.svg": https://commons.wikimedia.org/wiki/File:Lorenz_attractor_yb.svg
- Wikipedia, "Lorenz system": https://en.wikipedia.org/wiki/Lorenz_system
- Physiome Model Repository, Lorenz 1963: https://models.physiomeproject.org/w/randall/Lorenz_1963

Waterwheel
- Wikipedia, "Malkus waterwheel": https://en.wikipedia.org/wiki/Malkus_waterwheel
- L. Illing et al., "Experiments with a Malkus-Lorenz water wheel", arXiv:1202.5508: https://ar5iv.labs.arxiv.org/html/1202.5508

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row), `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/cluster.rs` (`Signals::shift_rpm`), PR #18 branch `PREBUILD.md`, `kits.rs` and this dash's prebuild manifest.

## Research-ahead check (orch-abstract, 2026-12-01)

Step 1 finished ahead of the dash thread by the Abstract orchestrator's research agent. Sources were re-read on 2026-12-01; computations were re-run in a scratch script (fourth-order Runge-Kutta, h = 0.005, 64 trajectories of 500 units after 20 units of transient, every step sampled), outside the repo. Nothing was built, no GPU was used, Penpot was not touched.

### What changed and why

1. **The benchmark's look** (section 1). "Lorenz attractor yb.svg" is yellow-to-brown lines on black, not yellow on blue; it is a featured picture on English Wikipedia (the Commons page does not call it featured on Commons); it derives from Wikimol's PNG and Dschwen's SVG; licence GFDL 1.2+ / CC BY-SA 3.0, 2.5, 2.0, 1.0 (**Cited**, Commons file page). The PNG was computed in Fractint at a step of 0.001 and is public domain; it now sits in the Wikipedia article's gallery, and the lead image is an animated GIF (**Cited**, Commons and Wikipedia, 2026-12-01). **Our reading:** the benchmark is already a hue-ramped line on black, which fits the colour law (hue across the figure only) and OLED black.
2. **Figure size** (4.3). Sampling every step finds rarer excursions than the 8,000-sample pass: |x| ≤ 19.60, |y| ≤ 27.25, z from 0.87 to 47.90 (**Computed**). Bounds of the turned figure, x cos θ + |y| sin θ at θ = 12°: 19.60 × 0.9781 + 27.25 × 0.2079 = 19.17 + 5.67 = 24.83 units. At 30 px per unit: ±588 at rest, ±713 as integrated at 12°, ±745 bound (pre-research ±580, ±703, ±734). 29 px gives 24.83 × 29 = 720.1, so 29 px has no margin. **26 px per unit** gives ±510 at rest, ±618 at 12° and a ±646 bound.
3. **Hood scale** (4.3). 36 px per unit does not fit: 24.83 × 36 = 894 > 880. 35 px gives 869. With the turn limited to 8° the bound is 19.60 × 0.9903 + 27.25 × 0.1392 = 23.20 units, so **32 px per unit** gives ±742 (±717 as integrated) and leaves room for the numeral column.
4. **Vertical extent** (4.3). At 8.9 px per unit about +215 the figure spans Y = 215 − 47.90 × 8.9 = −211 to 215 − 0.87 × 8.9 = +207 (pre-research −206 to +200). The trail fraction behind a Ø200 pad at (0, −40) is 14.2% and below Y = +100 is 10.3%: both **check**.
5. **Hole size** (section 1): closest approach to an eye is 2.0 units, not 3.5 (**Computed**), so the guaranteed hole radius is 52 px at 26 px per unit.
6. **arXiv figure links** (section 2, rows 7 to 10). The `x1.png` style links 404; the real files are `https://arxiv.org/html/2009.11017v1/<name>.png` (names in the D: `SOURCES.md`). Cantisán et al. at r = 24.5: of 10⁵ starts, 10,348 go to C+, 10,130 to C− and 79,522 to the chaotic attractor, so 20.5% to the eyes (**Cited**). Mean capture value under drift ε = 10⁻³ from r₀ = 24.5: ⟨r_cr⟩ = 23.071 (σ 0.287); 23.3 is the single example trajectory of their Fig. 6 (**Cited**). The note's "23.07" **checks**.
7. **Doedel, Krauskopf and Osinga** (preprint, Bristol portal, 2011): ρ_H = 470/19 ≈ 24.7368, ρ_hom ≈ 13.9265, ρ_het ≈ 24.0579, and Kaplan and Yorke's r₁ ≈ 24.06 (Commun. Math. Phys. 67 (1979) 93-108, p. 107) quoted for the end of preturbulence (**Cited**, text read 2026-12-01). **Checks.**
8. **Sprott**: 0.90563, 0, −14.57219, Kaplan-Yorke dimension 2.06215 (**Cited**). **Checks.**
9. **Malkus waterwheel**: Willem Malkus, 1960s; steady one-way rotation at low inflow, chaotic reversals at higher inflow, and a return to periodic back-and-forth swinging at still higher inflow (**Cited**, Wikipedia). The last point was missing. Illing et al.: 16.5 inch BMX wheel, fifty-six 50 cm³ syringes, magnetic eddy-current brake (**Cited**, ar5iv). **Checks.**
10. **Telemetry** (section 5). `distance_traveled`, `yaw_rate`, `torque` and `cylinders` are now marked unverified (AGENTS.md rule 1); none is needed. `Signals::shift_rpm` = max rpm × shift %, clamped to 0.5 to 1.0, default 0.97 (`crates/fh6-kit/src/cluster.rs` line 292): **checks**. Every input the layout below uses is verified: rpm, max rpm, idle rpm, speed, timestamp, gear, throttle, acceleration (lateral G).
11. **Lorenz 1963 page facts** (Δt 0.01, start (0, 1, 0), iterations 1400 to 1900, pages 135 to 138) were **not re-read**: the scanned PDF has no text layer and no PDF renderer is installed. They stay Cited by the 2026-11-28 pass; 470/19 and σ = 10, b = 8/3, r = 28 are confirmed through Doedel et al. and Wikipedia.

Re-computed values (all **Computed** 2026-12-01, matching the note unless said):
- ρ_H = 10 × (10 + 8/3 + 3) ÷ (10 − 8/3 − 1) = 10 × 15.6667 ÷ 6.3333 = 24.736842 = 470 ÷ 19.
- Eyes at ρ = 28: x = √(8/3 × 27) = √72 = 8.485281, z = 27; at ρ = 10: √24 = 4.898979, z = 9.
- Eye eigenvalues (cubic λ³ + (σ+β+1)λ² + β(σ+ρ)λ + 2σβ(ρ−1) = 0): the table in 4.2 is reproduced to every printed digit (ρ = 5: −0.92872 ± 4.1476i; 20: −0.15479 ± 8.7087i; 24: −0.02253 ± 9.4896i, 67.05 turns per e-fold; 28: +0.09396 ± 10.1945i, e-fold 10.64 units).
- Spiral onset ρ = 1.345617.
- Start-up lift-off at 800 of 6,790 rpm: ρ = 28 × 800 ÷ 6790 = 3.299; λ₊ = (−11 + √(121 + 40 × 2.299)) ÷ 2 = 1.797; ln 10⁶ ÷ 1.797 = 13.8155 ÷ 1.797 = 7.69 units.
- Butterfly share of the revs: 1 − 24.7368 ÷ 28 = 11.65%; 24.0579 ÷ 28 = 85.9%.
- Steps per frame at h = 0.005: clock 0.5 u/s to 90 km/h (1.67 steps at 60 Hz); 200 km/h: 200 ÷ 3.6 ÷ 50 = 1.111 u/s, 3.70 steps; 300 km/h 5.56; 500 km/h 9.26.
- The late wings (4.4), re-run with a linear ramp to ρ = 28 from a settled eye: first switch of wing after 5.61 units (ramp 0.5 u) and 8.09 (ramp 1 u) from ρ = 10; 13.1 to 58.6 from ρ = 18; 19.3 to 44.6 from ρ = 22. **Checks.** Release kick G2 (10 units in the eye's unstable plane at ρ = 28, 60 phases): first switch after a median 1.47 units, p90 2.06.

### 5-golden benchmark lines

Read at 1:1 from `tests/golden/images/`.
- **LiquidGlass** (`_03_redline_strobe`): every lit element sits on clean black with a soft dark-field halo and no box; the gear lens is the brightest object. This dash must match that black separation with no panel at all: the trail is the only light outside the pads, the eyes are the only steady points, and the gear outshines the figure (figure ≤ 30% of the gear).
- **PorscheAnalog** (`_02_mid_cruise`): real hardware depth and one honest material (machined bezels, lume). Here the honesty is mathematical: the parabola, the eyes and the trail are exact, and the two pads' powder-coat rims are the only material; no faux metal on the figure.
- **BoschDdu** (`_03_redline_strobe`): strict tabular discipline, LED caps with a clear lit/off state, numerals never move. Match it: tabular speed, fixed rpm numeral column (a turn never moves a height), lamps that read as off/on caps.
- **Gt7HoodPro** (`hood_03_redline_strobe`): hood daylight legibility with black keylines and a dark-until-alert shift strip. Beat it in the hood: the ten lamps stay dark until the shift window and only they strobe; gear and speed get black keylines over any trail.
- **RetroCyber** (`_02_mid_cruise`): emission that reads as a light source (phosphor) with ghost segments. Match it: the trail is emissive with additive glow on black, the newest samples brightest, older ones fading, like a phosphor persistence trace.

Current state of this dash's goldens: the shared scaffold (`D:\FH6\dashes\lorenz_butterfly\renders\goldens-main\`), so no own render exists to compare yet.

### Kit & Prebuild Reuse Gate (read-only, pre-Penpot)

- `KPR1`: yes — `assets/clusters/lorenz_butterfly/prebuild/manifest.json` lists one item, `pad_rim_powder_coat` (computed PowderCoat, seed 330001, 4096² colour, height and normal masters in Drive `lorenz_butterfly/prebuild/computed/`); Drive also holds `comfyui/hero_pad_rim_powder_coat_seam_00001_.png`; `PREBUILD.md` section #33 and `tools/asset-forge/src/prebuild/kits.rs` (`"lorenz_butterfly" => Kit`) agree.
- `KPR2`: yes — the trail maps to `Shape::Polyline` (`crates/fh6-kit/src/shape.rs`, constant width, round joins; `sd_polyline` in `shape.wgsl`) drawn as short chunks so each chunk carries its own alpha and hue; budget `MAX_POINTS = 16_384` (`scene.rs`), so two trails of 1,000 samples (or 2 × 4,000 if every step is kept) fit; glow through `bloom.wgsl`; true-black pads through `pool.rs` (`Pool`, max 6) or a filled shape; lamps `Strobe::LIMITER` (10 Hz, 50%), `Hysteresis` and `Spring` from `anim.rs`; hue ramp from `palette.rs` / `color.rs` (`Oklch`). No fluid, mesh, optics or particles needed.
- `KPR3`: yes — `common/hero_gear.rs` (`HeroGear`), `common/speed.rs` (`TabularSpeed`), `common/label.rs` (`logo_zone`, `micro_label`), `common/shift.rs` (`draw_pod`, `PodStyle`, `LimiterCue`) for the lamp caps, `common/type_sets.rs` (`ABSTRACT`), `housing.rs` (no housing: `has_housing` false expected), `review.rs` (`ReviewState`, `STATES`, `sequence_frame`, `Driver`). `common/mod.rs` `ShiftLights` assumes a straight row; the V layout below needs only its per-lamp state, not its geometry.
- `KPR4`: no — `tools/asset-forge/src/recipes/lorenz_butterfly.rs` is the empty re-cut stub (`build` returns `Ok(())`); the hero library (`hero/rig.rs`, `mat.rs`, `part.rs`, `geom.rs`, `sdxl.rs`, `texture.rs`) is available for the Blender pad-rim bevel and the ComfyUI soft-grain plate the note's section 8 lists as gaps.
- `KPR5`: NOT ASSESSED — no departure is built yet; the one custom helper this dash will need is the Lorenz RK4 integrator with its mirror and Hermite trail (section 4.4), which has no kit equivalent, and the V lamp placement.
- `KPR6`, `KPR7`: NOT ASSESSED (closing checks; the module is still the scaffold).
- `KPR8`: NOT ASSESSED — the computed powder coat and the ComfyUI seam tile were not inspected at 1:1 in this pass.
- `KPR9`: NOT ASSESSED — no SDXL prompt exists yet in the recipe.
- Findings:
  - `hakosuka_s20/prebuild/manifest.json`: `jewel_lamp_28_off` / `_on` exist (28 px lens) and fit the V lamps below if the dash may borrow another dash's prebuild (see open question 6).
  - `common/type_sets.rs` `ABSTRACT` lists Jost, IBM Plex Sans Condensed, IBM Plex Mono, STIX Two Text and Syne; the brief names Exo 2 and Barlow Semi Condensed (open question 5).

### Layout that is not the shared skeleton

The audit's skeleton is a centre object, gear and speed as bare text either side, a bead row above and a wordmark below. The brief's starting layout is close to it (straight ten-lamp row at y −296, speed pad under the gear) and, worse, its speed pad at (0, +130) covers the idle eyes (at ρ = 3.3 the eyes are at z = 2.3, Y = +195, x = ±64 px). **Our reading:** every reading sits on the figure's own geometry.

**Cockpit** (local px about the anchor (1920, 1835); absolute in brackets). Model to screen: X = 26 × x', Y = 215 − 8.9 × z, x' the turned x (±12° per g).
- **RPM = the eyes on the parabola** (rank 3). Eyes at X = ±26√(β(ρ−1)), Y = 215 − 8.9(ρ − 1); at the shift point (±221, −25) [(1699, 1810), (2141, 1810)]. The ticked parabola runs from the origin (0, +215) [(1920, 2050)]. The rpm numerals (×1000) stand in a fixed column right-aligned at X = −662 [x 1258], each at its rpm's height (Y +215 for 0 to −25 at the shift rpm); the worst-case trail bound is −646, so the column never meets the figure.
- **Gear = the butterfly's body** (rank 1). True-black pad Ø200 at (0, −20) [(1920, 1815)], covering the waist where the wings cross (z 15 to 25 → Y +82 to −7). No eye ever passes under it (closest centre distance 194 px at ρ = 14).
- **Shift lights = the leading edge of the wings** (rank 1). Ten lamps Ø28 on a V that follows the top of the two wings 23 to 48 px above the turned figure's highest trail: five per side at X = ±130, ±230, ±330, ±430, ±530 with Y = −175, −197.5, −220, −242.5, −265 [left arm (1790, 1660) to (1390, 1570); right arm (2050, 1660) to (2450, 1570)], pitch 102.5 px. They fill from the wing tips inwards to the body; only they strobe. At the limiter the trail draws the butterfly inside the outline the lamps have just lit.
- **Speed = above the body, in the notch of the V** (rank 2). Tabular speed, cap 84, centred (0, −200) [(1920, 1635)]; the figure never reaches above Y −120 within |X| < 120, so it needs no pad (a black keyline only); the numeral spans X ±75, Y −242 to −158, 38 px above the gear pad's top (−120) and 41 px inside the first lamps.
- **Logo zone** (rank 5): lower right, X +470 to +700, Y +160 to +225 [x 2390 to 2620, y 1995 to 2060], where the trail's lowest point is above Y +61 for X ≥ 480.

**Hood** (anchor (1920, 1760), envelope ±880 × −220 to +180). X = 32 × x' with the turn limited to ±8°, Y = 175 − 7z.
- Eyes at the shift point (±272, −14) [(1648, 1746), (2192, 1746)]; origin (0, +175) [(1920, 1935)]; figure from Y −160 to +169; numeral column right-aligned at X −790 [x 1130] (bound −742).
- Gear pad Ø150 at (0, −10) [(1920, 1750)], over the waist (Y +70 to 0).
- Lamps Ø24 on the V: X = ±150, ±250, ±350, ±450, ±550, Y = −120, −138.75, −157.5, −176.25, −195 [left (1770, 1640) to (1370, 1565); right (2070, 1640) to (2470, 1565)]; clearance to the turned figure 20 to 26 px.
- Speed cap 64 at (0, −150) [(1920, 1610)], 33 px over the gear pad.
- Logo zone X +600 to +860, Y +100 to +170 [x 2520 to 2780, y 1860 to 1930].

**How it differs from each sibling** (from their briefs in CATALOG.md; only SuminagashiMarble has its own skeleton-free layout so far):
- `VisionPetals`: a centred flower with the gear core in it, a straight bead row at −296 and an arc tach of radius 246. Here: no ring or arc; the tach is two moving eyes on an open parabola, the lamps a V.
- `LiquidMorph`: three drops in a row (speed and power at ±330), a straight lamp row, a channel at +170. Here: nothing beside the gear; speed above it.
- `SuminagashiMarble`: gear stone off centre at (−300, 0) with the lamps as a collar on the stone. Here: gear centred in the waist, lamps on the wings' edge.
- `KaleidoscopeMirror`: stacked centre, Ø380 eyepiece, arc tach, speed at (+390, −30). Here: no circle anywhere except the gear pad.
- `GoldenAngle`: an elliptic seed field with pads at ±330. Here: one open line, empty black between its loops.
- `HopfFibration`: gear on top at (0, −180) with speed beside it and the figure below. Here: speed on top, gear inside the figure.
- `HyperbolicTiles`: two filled discs at ±430 with the gear between. Closest risk at thumbnail size (two lobes either side of a centre gear); here the lobes are open loops round empty holes, joined at a waist, with a V of lamps over them.
- `FaradayMandala`: one Ø760 dish, a rim tach ring, a straight lamp row. Here: no dish, no ring.
- Against its own brief: the straight lamp row and the speed pad under the gear are both replaced.

### Open questions (97% rule: listed, not guessed)

1. **Scale:** 26 px per unit in the cockpit (instead of 30) and 32 px with an 8° turn limit in the hood (instead of 40 at 12°): the board confirms, or keeps 30 with a fade over the last 20 px of the envelope and no numeral column.
2. **The V lamps** depart from the brief's straight row at y −296; the board checks the outside-in fill reads as one shift strip at a glance, and the 20 to 26 px hood clearance.
3. **Speed above the gear** departs from the brief's (0, +130): needed so the idle eyes stay visible. Confirm the glance order (gear, then speed above) with the HMI lead.
4. **G2 or G3** (section 9 Q1) is still open; the layout works with either.
5. **Typefaces:** the brief's Exo 2 / Barlow Semi Condensed against the Abstract type set (Jost, IBM Plex Sans Condensed, IBM Plex Mono, STIX Two Text, Syne). Which wins?
6. **Borrowing `hakosuka_s20`'s `jewel_lamp_28` sprites**: allowed across dashes, or should this dash draw its lamps procedurally?
7. **Thumbnail at cruise** (two still eyes): may the lamps' dark V and the parabola carry the silhouette, or is a faint precomputed ρ = 28 ghost (the same model) allowed at rank 5?
8. **Lorenz 1963 page-level facts** (Δt 0.01, start (0, 1, 0), iterations 1400 to 1900) need one reader with a text copy of the paper.

### What the build thread can skip

Step 1 items now done:
- Every Cited fact in sections 1, 3, 4 and 5 re-read against its source, except the Lorenz 1963 page-level details (open question 8).
- Every Computed value in sections 3, 4.1 to 4.4 and the catalog maths row re-run, with the corrections above.
- Telemetry check against AGENTS.md rule 1.
- Reference images fetched (16 files, `D:\FH6\dashes\lorenz_butterfly\research\references\`, listed in `SOURCES.md` there); arXiv links corrected.
- The 5-golden benchmark inspection (DESIGN_BAR §1).
- The pre-Penpot `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR3`).
- A layout proposal for cockpit and hood that is not the shared skeleton, with sibling separation.
