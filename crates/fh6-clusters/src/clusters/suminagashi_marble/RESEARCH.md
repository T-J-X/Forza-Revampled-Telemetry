# SuminagashiMarble: research note

Build #42, catalog row 62, category Abstract, Target `concept`, family Fluid / Generative, view cockpit. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here from cited formulas and the brief's numbers, with the inputs and results given (Python with numpy, script logic in §4 so the tests can repeat it). **Our reading** is a conclusion or idea for this dash, open to the board and the direction check. Anything that could not be confirmed says "unconfirmed" and what step 1 must check.

## 1. The benchmark

A `concept` dash names one real object for the visual review to measure against. **Ours is a real suminagashi sheet from the Echizen tradition**: the Hiroba workshop sheet photographed by the Asahi Shimbun (R1, public domain), with the 12th-century Nishi Honganji pages (R2, R3) as the historical anchor. Ebru photographs (R6 to R8) are the secondary benchmark for combing only; they are a different craft (thick size, many colours, combs) and the dash must not drift toward them.

What makes a suminagashi print recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | **Alternating rings of ink and clear water.** Two pointed brushes, one with ink and one with a water and surfactant solution, are dipped alternately into a tray of water, making irregular circles of colour and space. | **Cited**, The Met, "Playing with Paper" (2014). Wikipedia: a "negative" drop of plain water with surfactant drives the colour drop into a ring, repeated until the surface is covered with concentric rings. |
| B2 | **Each new drop pushes the earlier rings outward**, so the oldest ink is the outermost and thinnest ring. | **Cited**, Jaffer, "Dropping Paint" (an annulus keeps its area and gets thinner as it expands); **Our reading** that this is what gives the prints their fine outer lines. |
| B3 | **Irregular, wobbling circles, never compass rings.** The Met says "irregular circles"; R1 and R2 show contours that wander like wood grain or a contour map. | **Cited**, Met; **Our reading** of R1, R2 (step 1 confirms on the fetched photos). |
| B4 | **The rings are bent by air, a hand or a hair, not by a comb.** Blowing or fanning (Met, Echizen workshop guide), a hand swished through the water before the ink, a single hair, a fan (TOAST Magazine). The Echizen workshop guide: the artisan blows gently once the pattern fills the surface. | **Cited** |
| B5 | **Spirals from stirring.** A 19th-century Kyoto master used a split piece of bamboo to stir gently, giving concentric spiral designs (Wikipedia). The Japanese Wikipedia method: holes are opened in the ink film with an oiled toothpick and the surface is stirred with bamboo into swirls; the ink film repels oil, so black and clear never mix. | **Cited** |
| B6 | **Few colours**: black sumi, indigo (ai) and safflower red (beni) (JAANUS); crimson, indigo and black from brushes held in both hands (Echizen workshop guide); vermilion and indigo (TOAST). Sumi is made from burnt pine (TOAST). | **Cited** |
| B7 | **Unsized washi lifts the print**: laid on the water and peeled off (Met); ganpishi most often (JAANUS); kozo, unsized and strong (Wikipedia). | **Cited** |
| B8 | **History.** Oldest surviving sample in the early-12th-century Sanjurokuninshu at Nishi Honganji (JAANUS, Wikipedia; presented in 1112 per the Wikipedia caption); the Hiroba family of Echizen claim to have made it since 1151 for 55 generations (Wikipedia, citing Narita). Used on cloth, lacquer, metal and ceramics too (JAANUS, Met). | **Cited** |

**The inversion.** The print is dark lines on pale paper; the dash is light ink on black water. That is the brief's choice for the OLED and the family's low lit area, and it is honest: the tray is seen before the paper is laid, when sumi sits on water (R5 shows inks floating on a dark tank). **Our reading:** the recognisable signature to keep is B1 + B2 + B4 (alternating rings that thin outward, bent by a breath), and B3 is the one the brief's perfect circles lose (idea in §5).

**A better real target?** No. Suminagashi is the only marbling done on plain water (Sun, Bush, Spagnolie and Rycroft 2024 contrast it with ebru on viscous size), which matters for the maths (§4.5). Ebru photographs are useful only to see what a combed tine line looks like (R9, R10).

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| R1 | Benchmark: Hiroba workshop suminagashi sheet, Echizen | https://upload.wikimedia.org/wikipedia/commons/9/9d/Hiroba_Jizaemon_2.JPG | https://commons.wikimedia.org/wiki/File:Hiroba_Jizaemon_2.JPG |
| R2 | Mitsune pages on suminagashi paper, Nishi Honganji, about 1112 (large) | https://upload.wikimedia.org/wikipedia/commons/c/cf/36poets_collection_MITSUNE1L.jpg | https://commons.wikimedia.org/wiki/File:36poets_collection_MITSUNE1L.jpg |
| R3 | The same pages (the Japanese Wikipedia scan) | https://upload.wikimedia.org/wikipedia/commons/3/34/36poets_collection_MITSUNE1.JPG | https://commons.wikimedia.org/wiki/File:36poets_collection_MITSUNE1.JPG |
| R4 | Fan-shaped Lotus Sutra booklet, 12th century, suminagashi under painting | https://upload.wikimedia.org/wikipedia/commons/0/0d/Senmen-kosyakyou.jpg | https://commons.wikimedia.org/wiki/File:Senmen-kosyakyou.jpg |
| R5 | Inks floating on a water tank, rings before the print | https://upload.wikimedia.org/wikipedia/commons/a/a2/Paper_Marbling_Tank.jpg | https://commons.wikimedia.org/wiki/File:Paper_Marbling_Tank.jpg |
| R6 | Ebru demonstration, 2012 | https://upload.wikimedia.org/wikipedia/commons/3/32/Technique_de_l%27ebru_%2812%29.jpg | https://commons.wikimedia.org/wiki/File:Technique_de_l%27ebru_(12).jpg |
| R7 | Ebru artwork (content to check) | https://upload.wikimedia.org/wikipedia/commons/b/b8/Ebru_s%C9%99n%C9%99ti_2.png | https://commons.wikimedia.org/wiki/File:Ebru_s%C9%99n%C9%99ti_2.png |
| R8 | Ebru, Turkish culture exhibition, Aichi | https://upload.wikimedia.org/wikipedia/commons/e/e4/Little_world%2C_Aichi_prefecture_-_Turkish_culture_exhibition_-_Ebru1.jpg | https://commons.wikimedia.org/wiki/File:Little_world,_Aichi_prefecture_-_Turkish_culture_exhibition_-_Ebru1.jpg |
| R9 | Combed endpaper, London 1828 (tine lines) | https://upload.wikimedia.org/wikipedia/commons/c/c5/Combed_marbled_paper.jpg | https://commons.wikimedia.org/wiki/File:Combed_marbled_paper.jpg |
| R10 | Combed endpaper, London 1847 | https://upload.wikimedia.org/wikipedia/commons/e/ee/Combed_Marbled_Design_%28London%2C_1847%29.jpg | https://commons.wikimedia.org/wiki/File:Combed_Marbled_Design_(London,_1847).jpg |
| R11 | French marbled paper 1880, detail (probably Jaffer's "French Curl"; confirm) | https://upload.wikimedia.org/wikipedia/commons/1/19/Paper_Marbling_France_1880_Detail_2.jpg | https://commons.wikimedia.org/wiki/File:Paper_Marbling_France_1880_Detail_2.jpg |
| R12 | Jaffer's figures: single stroke through rings, N-E-S-W combing, circular tines, vortex | figures on the page | https://people.csail.mit.edu/jaffer/Marbling/Mathematics |
| R13 | Jaffer's drop sequence (5 large, then 5, 25, 125 small drops) | figure on the page | https://people.csail.mit.edu/jaffer/Marbling/Dropping-Paint |
| R14 | Lu et al. 2012, Figs 1, 2, 3, 8 | figures in the PDF | https://www.gwern.net/doc/cs/cellular-automaton/2012-lu.pdf |
| R15 | Jaffer's Lamb-Oseen vortex figures (irrot-0 to 3, yinyang, FrenchCurl, curl2) | figures on the page | https://ar5iv.labs.arxiv.org/html/1810.04646 |

Drive `references` folder (holds `SOURCES.md` with all of the above; the PC fetches the 11 direct image URLs): https://drive.google.com/drive/folders/1stlz9NvJzXwvzdReqcD9HP_6aZ5tBtTx

## 3. How the real thing behaves, with motion notes

The benchmark is a craft, not a display, so its "states" are the steps of making a print. Each is mapped to a driving state.

| Real step | What moves, what stays still | Driving state it maps to |
|---|---|---|
| Still water, empty tray | Nothing moves; the surface is dark | Start-up and idle: black water, stones still, no rings until the first revs (§6) |
| Ink brush touches, then clear brush touches (B1) | A ring opens at the touch point and every ring already on the water slides outward, thinning (B2). Rings stop the moment the drop stops spreading. | Pull through a gear: the drop grows with the revs, rings slide out. Cruise at steady revs: nothing moves (brief). |
| The marbler pauses between touches | The pattern rests | Steady cruise: frozen figure |
| Breath, fan, hand or hair (B4) | Rings bend along the air's path into tongues and feathers, most where the air hits, fading away from it | Cornering and braking: the felt force combs the rings (tine-line map) |
| Stirring with bamboo (B5) | Spiral around the stir point | Idea: yaw rate or drift as a vortex (§5, §7) |
| Paper laid and lifted (B7) | The pattern is fixed on the paper; the water is skimmed clean | No driving equivalent; the app hides the dash on a stale stream (§6) |

**Timings.** No source read gives timings for the spreading of a suminagashi drop or the cadence of the two brushes. **Unconfirmed:** step 1 should time a real demonstration video (the Commons video "How to paint on Water for Paper Marbling and Ebru Art" or any suminagashi demonstration) for drop spread time and touch cadence, as a sanity check on the `snap` spring (T 0.102 s, ζ 1.0, `docs/design/TOKENS.md`). **Our reading:** a real drop spreads in well under a second and stops dead, which matches a critically damped spring better than an under-damped one; the family's `fluidSlosh` (ζ 0.35) would look wrong here, since real ink rings do not overshoot.

## 4. The maths

### 4.1 Sources and their exact forms

| # | Map | Label and source |
|---|---|---|
| M1 | **Drop.** A new drop of radius r at C moves P to C + (P − C)·√(1 + r² ÷ ‖P − C‖²). Area of every neighbourhood not containing C is kept; Jaffer shows it with an annulus that keeps area b and becomes thinner as it is pushed out. | **Cited**, Jaffer, "Dropping Paint"; the same formula in Jaffer, "Oseen Flow in Paint Marbling" §2 |
| M2 | **Drop inverse, for raster rendering.** If ‖Q − C‖ < r the point is inside the drop and takes its colour; otherwise map to C + (Q − C)·√(1 − r² ÷ ‖Q − C‖²), then continue. | **Cited**, "Dropping Paint" |
| M3 | **Tine line (Jaffer).** F(P) = P + z·u^d·M, d = ‖(P − B)·N‖, M along the line, 0 < u < 1. Derived for a 2D incompressible laminar fluid on an unbounded plane; the inverse is the forward map with z negated, because the shift is along the line and does not change d. Jaffer: "A rough equivalence is u = 1/2^(1/c)" to his earlier hyperbolic form. | **Cited**, Jaffer, "The Mathematics of Marbling" |
| M4 | **Tine line (Lu et al.).** P′ = P + M·αλ ÷ (d + λ); α sets the maximum shift and λ the sharpness. | **Cited**, Lu, Jaffer, Jin, Zhao and Mao, "Mathematical Marbling", IEEE CG&A 32(6):26–35, Nov/Dec 2012, doi 10.1109/MCG.2011.51 (volume and issue from Jaffer's 2018 reference list; pages and date from the PDF) |
| M5 | **Circular tine and vortex.** Points turn about C by a = l ÷ h with h = ‖P − C‖. Circular tine of radius r: l = z·u^|h − r|. Vortex: l = (z·u^(−r))·u^h, which reduces to l = z′·u^h. | **Cited**, Jaffer, "Mathematics"; Lu et al. give the circular form with αλ ÷ (d + λ) |
| M6 | **Lamb-Oseen vortex**, with momentum: a = Γ·‖t ÷ (2πr²), 1 ÷ (4ν)‖ in an L^p norm with p = −3/4; reversible; "True vortexes are rarely seen in paint marbling" because Re must exceed about 90, so they are only likely on a tank of water. | **Cited**, Jaffer, "The Lamb-Oseen Vortex and Paint Marbling" (arXiv 1810.04646) |
| M7 | **Validity.** The closed forms are exact for slow strokes in a 2D incompressible Newtonian layer ("highly constrained model"); full rakes across the tank are exact in that model, short strokes need Oseen flow. A 2 mm tine at 5 cm/s gives Re ≈ 0.1 on oil-like size and **Re ≈ 100 on a tank of water**. Ebru baths have Re "generally less than one". | **Cited**, Jaffer, "Oseen Flow" abstract and §4; Sun, Bush, Spagnolie and Rycroft, Phys. Rev. Fluids 9, 110506 (2024) |
| M8 | **Rendering.** Forward-mapped outlines give vector output; backward mapping per pixel gives raster output, composed in one shader to avoid blur from repeated resampling. | **Cited**, Lu et al. 2012 (rendering section, Fig. 5) |

**Our reading on M7.** Suminagashi is the one marbling made on plain water, where the creeping-flow model is weakest and true vortices are possible (M6). So the maps are exact for the model, not for real suminagashi. The brief's wording ("the papers present the maps as approximations of the real flow") is close but slightly off: Jaffer presents them as exact within the slow-flow model; the approximation is the model. The dash labels the figure as the mathematical model, which is honest either way.

### 4.2 The rings (brief and maths row), recomputed

**Computed** (stone radius 100 px, ring area π·90² each, edges e_k = √(100² + k·90²)):

| k | 0 (stone) | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| edge px | 100.00 | 134.54 | 161.86 | 185.20 | 205.91 | 224.72 | 242.07 | 258.26 | 273.50 | 287.92 | 301.66 |
| gap to previous px | | 34.54 | 27.33 | 23.34 | 20.71 | 18.81 | 17.35 | 16.19 | 15.23 | 14.43 | 13.74 |

- Every ring holds π·90² = 25,446.9 px². Band centres at equal-area medians √(100² + (k − ½)·90²): 118.5, 148.8, 173.9, 195.8, 215.5, 233.6, 250.3, 266.0, 280.8, 294.9 px. **The catalog row's values (134.5, 301.7, 13.7 px) check.**
- The tray (330 px tall, half-height 165) cuts the edges with k·90² > 165² − 100², k > 2.13: **from ring 3 outward**, as the webcheck said.
- **Side-stone clearance.** The side stones are 260 wide at x ±420, so their inner edges are at x ±290. Ring 9's edge is at 287.9 px: **2.1 px** short of the stone, a near-tangent the board must avoid (soft band, a pebble outline that curves away, or the stone moved out). Ring 10 (301.7) passes under it, as the brief says.
- **The stone is a source at its rim.** The pure drop map from a point source would put edges at √j·90 (127.3 … 284.6 px) and hide the first 100² ÷ 90² = **1.23 gears** of ink under the stone. The brief's edges are exactly the drop map (M1) applied to everything outside the stone, with the convention that the stone's footprint holds the newest ink: for ρ ≥ 100 the map ρ → √(ρ² + r²) is M1 itself, so area is kept (ρ′dρ′ = ρ dρ). In a pullback renderer this is one rule: a pixel whose pulled-back point lands inside radius 100 takes the newest ring's ink. **Our reading**; not a catalog error, but the tests should state the convention.
- Growing ring in gear n with n − 1 full rings: f = clamp((rpm − rpm_entry) ÷ (rpm_shift − rpm_entry), 0, 1), drop radius r = 90·√f, edges at √(100² + (f + j)·90²) for j = 0 … n − 1 (the newest ring innermost).

### 4.3 The maps, checked numerically

**Computed** (2,000 random points in ±600 px, central differences h = 10⁻⁴):
- Drop (r = 90): |Jacobian − 1| ≤ 1.2 × 10⁻⁹; drop then inverse returns the point within 1.7 × 10⁻¹³ px.
- Tine (z = 60, c = 90, away from the line): |Jacobian − 1| ≤ 5.0 × 10⁻¹⁰ (it is a shear, determinant exactly 1); forward then z → −z returns the point within 1.1 × 10⁻¹³ px.
- Vortex (M5, z′ = 200): |Jacobian − 1| ≤ 8.2 × 10⁻¹⁰ (a turn by an angle that depends only on radius).
- Ring area after a 1 g lateral stroke (20,000-point polygons, shoelace): rings 1, 5 and 10 hold 25,446.9 px² before and after.
- Displacement per g of the brief's stroke, 60·2^(−s/90): 60.0 at s = 0, 42.4 at 45, 30.0 at 90, 15.0 at 180, 7.5 at 270 px.
- **The strokes do not commute**: lateral then longitudinal versus the reverse, at 1 g each, moves ring 5's outline by up to **7.8 px**. The code must fix one order (Our reading: lateral first, then longitudinal, so braking, the last stroke, is the most visible, as Jaffer notes the last stroke is), and the tests assert it.
- **192 points per edge** (brief): at rest the polygon loses 0.018% of area at ring 10 (sagitta 0.04 px). Combed, the cusp on the stroke line is a corner (|d| in the exponent), and a vertex spacing of 9.9 px at ring 10 cuts the tip by up to 60·(1 − 2^(−4.94/90)) = **2.2 px per g**. Fix: insert a vertex where each edge crosses a stroke line, or render by pullback (M2, M8).

### 4.4 Correction: the 12 px rule holds only at rest

The maths row says "Neighbouring edges are never closer than 12 px (13.7 px between 9 and 10)". **Computed** (minimum distance between neighbouring combed outlines, 2,000 to 3,000 points each, strokes through the stone centre):

| g_lat | g_long | min gap px | where |
|---|---|---|---|
| 0 | 0 | 13.74 | 9 to 10 |
| 0.5 | 0 | 13.23 | 9 to 10 |
| 1.0 | 0 | 12.48 | 9 to 10 |
| 1.5 | 0 | 11.34 | 9 to 10 |
| 2.0 | 0 | 10.17 | 9 to 10 |
| 1.0 | −1.0 | 12.22 | 9 to 10 |
| 0 | −1.5 | 11.34 | 9 to 10 |

The gap reaches 12 px at **1.213 g** (a peak shift of 72.8 px), the same for either stroke by symmetry. At 1.5 g every pair from 8–9 outward is under 12.6 px. The catalog row needs "at rest" added, and the dash needs a cap: **Our reading**, a soft saturation of the peak shift, z = 72·tanh(60·g ÷ 72) px, keeps every gap at or above 12 px for any force (it never exceeds 72 px), while staying linear (z ≈ 60 px per g) below about 0.6 g.

### 4.5 Values the unit tests will assert (no GPU)

Edges e_1 = 134.54 and e_10 = 301.66 px; gaps e_10 − e_9 = 13.74; ring areas π·90² to 10⁻⁶ relative; drop and tine Jacobians 1 to 10⁻⁶ off the singular set; every map composed with its inverse within 10⁻⁹ px; tine displacement 30.0 px per g at s = 90; first tray-cut ring k = 3; min combed gap ≥ 12 px with the saturated z at 0, 1, 2, 5 g; non-commuting order fixed (lateral then longitudinal).

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Growing drop at the stone | `rpm`, `shift_rpm`, entry rpm learned at each gear change | verified (derived) | f as in §4.2, r = 90√f, rings on `snap` |
| Count of full rings | `gear` | verified | n − 1 full rings in gear n, capped at 10 |
| Ten lamps, outside-in | `shift_fraction` | verified | stages; strobe on the limiter only (§7) |
| Rim light bar, 1100 px, lit from the left | `rpm_fraction` (rpm ÷ max_rpm) | verified | length ∝ rpm ÷ max |
| Gear numeral on the stone | `gear` | verified | R, N, 1 … |
| Tabular speed | `speed`, `unit` | verified | km/h or mph |
| Lateral stroke (horizontal line through the stone) | `g_lat` (Signals, smoothed) | verified | z = 72·tanh(60·g ÷ 72), shift along the line |
| Longitudinal stroke (vertical line) | `g_long` | verified | same; braking (negative) drags toward the front of the tray |
| Felt force number, third stone | `g_lat`, `g_long` | verified (derived) | √(g_lat² + g_long²), one decimal, tabular |
| Newest ring brightness | `throttle` | verified | brightness ramp, capped |
| Idea: stroke angle in a drift | body slip β = atan2(v_x, v_z) (`slip_deg`) | verified (derived) | lateral stroke line tilted by β, capped ±30° |
| Idea: vortex at the stone | `yaw_rate` | decoded, offset confirmed at check C; fallback ω = a_lat ÷ v from verified fields | M5 vortex, angle at the rim ∝ ω, capped |
| Idea: puddle drops at the four corners | `puddle` per wheel | decoded, offset confirmed at check C; no cheap fallback, so the feature is off until then | clear drop (M1) at the tray corner of that wheel, radius on a spring |
| Idea: per-car wobble | `car_ordinal` | decoded, offset confirmed at check C | fixed seeded set of tiny drops at load time, never animated |
| Gear-change twist | `gear` change, `clutch` | gear verified; clutch decoded, offset confirmed at check C | §7 G2 |

**What the game cannot send** (for a `concept` dash, the parts of the benchmark no telemetry field drives):
1. **The marbler's breath and fan (B4).** Replacement: **the felt force combs the rings** (brief's tine lines, recommended). Second: in a drift, the comb line tilts by the body slip angle, so the feather points along the slide.
2. **The bamboo stir (B5).** Replacement: **yaw rate as a Jaffer vortex at the stone** (M5, area-preserving), so a spin or a donut winds the rings into the 19th-century spiral; cap the angle and keep it off below a threshold so cruise stays still (recommended as an option for the board). Second: the vortex only at the gear change (§7 G2).
3. **The hand's irregular circles (B3).** Replacement: **the car's own ink**, a fixed set of 3 to 5 tiny clear drops placed once per car from `car_ordinal`, put through M1 before every ring, so each car's rings wobble in their own way and never move at idle (recommended; MODEL label not needed since nothing pretends to be data). Second: **rain on the tray**, a clear drop at the tray corner of each wheel in a puddle (decoded field), exact M1 maps.
4. **The second brush's clear drops (B1).** Replacement: the black between the soft bands stands in for the clear rings (brief). Second: lifting the throttle (throttle 0 while rpm falls) draws the newest band dimmer, so a clear gap forms where the driver lifted.
5. **Ink colours chosen by hand (B6).** Replacement: the colour law ramp: ring hue by ring age (gear number) from the palette's primary, secondary and accent, with sumi, indigo and beni as the default (§9).
6. **The paper lift (B7).** No driving equivalent; dropped. Not drawn, not faked.

Nothing in the benchmark needs navigation, media, temperatures or warnings, so nothing else is dropped.

## 6. Edge cases

- **Max rpm 0 or tiny**: no drop grows; rings for the gear count only; lamps and bar off.
- **Idle near max, or a tiny entry-to-shift span** (high gears, short ratios): guard the span at a minimum of 300 rpm (Our reading), else f jumps.
- **Revs below the entry rpm** (lugging after an upshift): f clamps at 0, the newest ring stays empty; nothing drains.
- **12,000+ rpm engines and 4,500 rpm diesels**: f is a fraction of each car's own span, so the figure is the same shape.
- **EVs** (one gear, no idle): one ring would fill over the whole speed range and never seal. Idea: virtual rings every 10% of max rpm in single-gear cars, labelled in the handover as a departure.
- **Reverse**: no new ink; the rings hold, the numeral shows R. Idea: the longitudinal stroke sign is unchanged (felt force is felt force).
- **Neutral**: ring count holds; f = 0.
- **Gear above 10**: ring count capped at 10; the oldest ring would sit at 315.0 px, under the side stones and cut by the tray anyway.
- **mph and km/h**: tabular digits keep the width; hp/kW not shown.
- **Limiter bounce (about 50 rpm a frame)**: f is clamped at 1 at the shift point, so the drop does not pulse; the lamps use the strobe rule; digit hysteresis on the felt-force number (change only at 0.05 g).
- **Spikes and crashes** (5 g and more): the tanh cap holds the comb at 72 px, so no ring crosses its neighbour and the figure cannot break; huge spikes are additionally rate-limited by the Signals smoothing.
- **Airborne**: g near 0, the comb relaxes on the spring; nothing else.
- **Stale or paused stream**: the app hides the dash.
- **Palette extremes and random palettes**: ink bands take the ramp; gear, speed and lamps keep their roles; red stays reserved; the newest ring at the limiter in `shift`.
- **Font swap**: gear Exo 2 800 and the tabular numbers follow the user's display font; the felt-force number needs tabular figures.
- **Cockpit only** (listed view).
- **Reduced-flash mode**: lamps breathe at 2 Hz; the gear-change twist (§7) is skipped or halved.
- **Colour-only cues and colour vision**: ring identity is position (inner is newest), never hue alone; the limiter is lamps plus a steady colour.

## 7. Signature moments

**Limiter (house rule: only the lamps strobe, 10 Hz at 50% duty, 2 Hz breath in gentle mode).**
- L1 (brief, recommended): lamps strobe; the newest ring is full and holds a steady `shift` colour; nothing in the tray moves.
- L2: as L1, plus the rim bar's last 5% glows steady in `shift` (no flash).

**Gear change.**
- G1 (brief): at the upshift the newest ring is sealed full and the next drop starts from the stone; a downshift drains the newest ring back on `snap`. The revs falling to the new entry rpm is the moment: every ring stops sliding at once.
- G2, **the bamboo twist** (B5, M5): a Jaffer vortex at the stone, angle a = a₀·u^(h − 100)·100 ÷ h with a₀ about 6° at the rim, eased in and out over about 0.4 s on the `default` spring, anticlockwise on an upshift and clockwise on a downshift. Area-preserving and invertible, so the rings return exactly. Skipped in reduced-flash mode.
- G3, **the clear brush**: at the upshift, the thin black gap between the sealed ring and the new drop is the clear drop of B1, drawn by keeping the new band dark until the clutch re-engages (clutch decoded, offset confirmed at check C).
- **Recommended:** G1 with G2 as the accent. G2 is the one place a real suminagashi gesture (the stir) appears as motion, and it costs one more map per point.

## 8. What it needs from the 4K library

Kit for this dash (`tools/asset-forge/src/prebuild/kits.rs` and `assets/clusters/suminagashi_marble/prebuild/manifest.json`, branch `claude/project-thread-ib67x9`, PR #18), masters in `FH6 WheelDash v2 - 4K Masters/suminagashi_marble/prebuild`:
- `urushi_lacquer` (computed, seed 420001, 4096² master): the tray rim's black lacquer with a warm undertone and brush drag.
- `still_water_sheen` (computed, seed 420002): greyscale height for the water's faint sheen normal; nine whole-wavenumber sines plus capillary fbm. It dresses the water; the marbling stays the maps.
- `washi_paper_fibre` (computed, seed 420003): fibre texture under the labels (kozo fibres, cloudy formation), which also echoes B7.
- Deferred by the kit: the gear stone (Ø200) and side stones (260 × 130), whose pebble geometry is modelled with the layout.

Shared parts it can reuse: `jewel_lamp_28_off` and `jewel_lamp_28_on` from the `HakosukaS20` kit (28 px lenses for 10 lamps on 740 × 28; this dash's row is 760 × 28), if the board wants glass lamps; the fonts Exo 2 and Barlow Semi Condensed are already in `assets/fonts/`.

LIBRARY GAP: a black river-stone surface swatch (nachiguro-style polished black pebble, fine grain and a soft sheen), 4096² seamless with height and roughness, for the three stones whatever their outline; layout-independent material, Blender swatch or ComfyUI texture.
LIBRARY GAP: a 28 px lamp lens in this dash's own idiom (a clear glass bead or a gold-leaf dot on lacquer) at the rest key and both G-swing keys, if the board rejects the Hakosuka jewel lamps as too automotive-retro; Blender sprite.
LIBRARY GAP: a kirikane or sunago gold-leaf flake sprite set (8 to 24 px, straight alpha), for an optional scatter on the lacquer rim, after R2 where gold and silver are laid over suminagashi paper; Blender or computed.

## 9. Departures and open questions for the board

1. **Light on black, not dark on paper**: the inversion of the benchmark (§1); keep it, say so in the handover.
2. **Perfect circles versus the hand's wobble**: pick the per-car wobble (§5, item 3) or accept perfect rings; perfect rings risk reading as a target and as `CymaticResonanceField`.
3. **The comb cap**: adopt z = 72·tanh(60·g ÷ 72) or another cap; the catalog's 12 px rule fails above 1.21 g without one (§4.4).
4. **Stroke order** lateral then longitudinal (§4.3); confirm on the board's combed frames.
5. **Side stone versus ring 9**: 2.1 px clearance at rest (§4.2).
6. **The stone as a source at its rim** (§4.2); the board draws the newest ink emerging from under the stone, not from a point.
7. **Combing is live, not cumulative**: real marbling keeps every stroke; the dash must be a function of now (catalog rule), so the comb relaxes when the force does. A departure from the craft, required by the house.
8. **Vortex option** (yaw rate) and the G2 twist: include, cap and test that cruise is still.
9. **Ink colours**: default ramp sumi (near-white grey on black), indigo, beni over ring age, from palette roles.
10. **Sibling tell-apart**: `CymaticResonanceField` draws grains on Bessel nodal lines on a tilted chrome plate; `HopfFibration` draws linked circles on a torus; `GoldenAngle` seeds; `VisionPetals` overlapping circles. This dash's tells: a wide horizontal tray that cuts the rings top and bottom, equal-area rings that thin outward, and the V cusps of the comb.

**Customising without losing the look** (the owner, 2026-11-28: "you can change for example needle color etc"; written for Retro dashes, applied here in spirit):

| Part | Maps to | Default |
|---|---|---|
| Ink colours per ring age | palette `primary`, `secondary`, `accent` via the colour-law ramp | sumi, indigo, beni |
| Newest ring at the limiter | palette `shift` | family `#FF5A1F` |
| Water | palette background, plus the sheen strength (`config.extra` key, proposed `SuminagashiSheen`) | near-black, faint sheen |
| Comb strength | `config.extra` (proposed `SuminagashiCombGain`, 0.5 to 1.5) | 1.0 (60 px per g) |
| Vortex on yaw | `config.extra` (proposed `SuminagashiVortex`, on or off) | off until check C |
| Numeral font | the user's display font role | Exo 2 800 |
| Rim finish | urushi black or vermilion lacquer (material choice) | black urushi |

## 10. Sources

Craft and history
- The Met, "Playing with Paper: Suminagashi and Orizome" (2014): https://www.metmuseum.org/perspectives/playing-with-paper
- JAANUS, "suminagashi": https://projects.mcah.columbia.edu/jaanus/node/934
- Wikipedia, "Paper marbling": https://en.wikipedia.org/wiki/Paper_marbling
- Japanese Wikipedia, "墨流し": https://ja.wikipedia.org/wiki/%E5%A2%A8%E6%B5%81%E3%81%97
- Echizen washi area guide, stop 28 (a suminagashi workshop): https://qrtranslator.com/0000006976/000028
- TOAST Magazine, "Suminagashi Marbling" (2020): https://www.toa.st/blogs/magazine/suminagashi-marbling-with-natalie-stopka

Mathematics and physics
- A. Jaffer, "The Mathematics of Marbling": https://people.csail.mit.edu/jaffer/Marbling/Mathematics
- A. Jaffer, "Dropping Paint": https://people.csail.mit.edu/jaffer/Marbling/Dropping-Paint
- S. Lu, A. Jaffer, X. Jin, H. Zhao, X. Mao, "Mathematical Marbling", IEEE Computer Graphics and Applications 32(6):26–35, 2012, doi 10.1109/MCG.2011.51: https://ieeexplore.ieee.org/document/5887299 ; PDF https://www.gwern.net/doc/cs/cellular-automaton/2012-lu.pdf
- A. Jaffer, "Oseen Flow in Paint Marbling", arXiv 1702.02106: https://ar5iv.labs.arxiv.org/html/1702.02106
- A. Jaffer, "The Lamb-Oseen Vortex and Paint Marbling", arXiv 1810.04646: https://ar5iv.labs.arxiv.org/html/1810.04646
- Y. Sun, J. W. M. Bush, S. E. Spagnolie, C. H. Rycroft, "Hydrodynamics of Marbling Art", Physical Review Fluids 9, 110506 (2024): https://people.math.wisc.edu/~spagnolie/Papers/sbsr24.pdf

Photos (Wikimedia Commons): R1 to R11 in §2.

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row, rules); `docs/design/families/fluid-generative.md`; `docs/TELEMETRY_USAGE_MATRIX.md`; `crates/fh6-kit/src/cluster.rs` (Signals); `crates/fh6-core/src/telemetry.rs`; `docs/design/TOKENS.md` (springs); PR #18 branch `claude/project-thread-ib67x9` (`PREBUILD.md`, `kits.rs`, the manifest).
