# SuminagashiMarble: research note

Build #42, catalog row 62, category Abstract, Target `concept`, family Fluid / Generative, view cockpit. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28. **Computed** means worked out here from cited formulas and the brief's numbers, with the inputs and results given (Python with numpy, script logic in §4 so the tests can repeat it). **Our reading** is a conclusion or idea for this dash, open to the board and the direction check. Anything that could not be confirmed says "unconfirmed" and what step 1 must check.

## 1. The benchmark

A `concept` dash names one real object for the visual review to measure against. **Ours is real suminagashi from the Echizen tradition**: the Hiroba workshop photographed by the Asahi Shimbun (R1, public domain; checked 2026-12-01: R1 is not a finished sheet but the master at work over a pale, rounded tray, the brush touching left of centre and the pattern streaming round the tray, see "Research-ahead check"), with the 12th-century Nishi Honganji pages (R2, R3) as the historical anchor. Ebru photographs (R6 to R8) are the secondary benchmark for combing only; they are a different craft (thick size, many colours, combs) and the dash must not drift toward them.

What makes a suminagashi print recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | **Alternating rings of ink and clear water.** Two pointed brushes, one with ink and one with a water and surfactant solution, are dipped alternately into a tray of water, making irregular circles of colour and space. | **Cited**, The Met, "Playing with Paper" (2014). Wikipedia: a "negative" drop of plain water with surfactant drives the colour drop into a ring, repeated until the surface is covered with concentric rings. |
| B2 | **Each new drop pushes the earlier rings outward**, so the oldest ink is the outermost and thinnest ring. | **Cited**, Jaffer, "Dropping Paint" (an annulus keeps its area and gets thinner as it expands); **Our reading** that this is what gives the prints their fine outer lines. |
| B3 | **Irregular, wobbling circles, never compass rings.** The Met says "irregular circles"; R1 and R2 show contours that wander like wood grain or a contour map. | **Cited**, Met; **Our reading** of R1, R2 (step 1 confirms on the fetched photos). |
| B4 | **The rings are bent by air, a hand or a hair, not by a comb.** Blowing or fanning (Met, Echizen workshop guide), a hand swished through the water before the ink, a single hair, a fan (TOAST Magazine). The Echizen workshop guide: the artisan blows gently once the pattern fills the surface. | **Cited** |
| B5 | **Spirals from stirring.** A 19th-century Kyoto master (Tokutaro Yagi, per Wikipedia, checked 2026-12-01) used a split piece of bamboo to stir gently, giving concentric spiral designs (Wikipedia). The Japanese Wikipedia method: holes are opened in the ink film with an oiled toothpick and the surface is stirred with bamboo into swirls; the ink film repels oil, so black and clear never mix. | **Cited** |
| B6 | **Few colours**: black sumi, indigo (ai) and safflower red (beni) (JAANUS); crimson, indigo and black from brushes held in both hands (Echizen workshop guide); vermilion and indigo (TOAST). Sumi is made from burnt pine (TOAST). | **Cited** |
| B7 | **Unsized washi lifts the print**: laid on the water and peeled off (Met); ganpishi most often (JAANUS); kozo, unsized and strong (Wikipedia). | **Cited** |
| B8 | **History.** Oldest surviving sample in the early-12th-century Sanjurokuninshu at Nishi Honganji (JAANUS, Wikipedia; presented in 1112 per the Wikipedia caption); the Hiroba family of Echizen claim to have made it since 1151 for 55 generations (Wikipedia, citing Narita). Used on cloth, lacquer, metal and ceramics too (JAANUS, Met). | **Cited** |

**The inversion.** The print is dark lines on pale paper; the dash is light ink on black water. That is the brief's choice for the OLED and the family's low lit area, and it is honest: the tray is seen before the paper is laid, when sumi sits on water (R5 shows inks floating on a dark tank). **Our reading:** the recognisable signature to keep is B1 + B2 + B4 (alternating rings that thin outward, bent by a breath), and B3 is the one the brief's perfect circles lose (idea in §5).

**A better real target?** No. Suminagashi is the only marbling done on plain water (Sun, Bush, Spagnolie and Rycroft 2024 contrast it with ebru on viscous size), which matters for the maths (§4.5). Ebru photographs are useful only to see what a combed tine line looks like (R9, R10).

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| R1 | Benchmark: the Hiroba master making suminagashi at the tray, Echizen (a working photo, not a sheet) | https://upload.wikimedia.org/wikipedia/commons/9/9d/Hiroba_Jizaemon_2.JPG | https://commons.wikimedia.org/wiki/File:Hiroba_Jizaemon_2.JPG |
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
| Idea: vortex at the stone | `yaw_rate` | **unverified** (angular velocity is not in AGENTS.md rule 1's list); use the fallback ω = a_lat ÷ v from verified fields | M5 vortex, angle at the rim ∝ ω, capped |
| Idea: puddle drops at the four corners | `puddle` per wheel | **unverified** (not in AGENTS.md rule 1's list; 2026-12-01); no cheap fallback, so the feature is off until then | clear drop (M1) at the tray corner of that wheel, radius on a spring |
| Idea: per-car wobble | `car_ordinal` | verified (AGENTS.md rule 1 lists car ordinal; corrected 2026-12-01) | fixed seeded set of tiny drops at load time, never animated |
| Gear-change twist | `gear` change, `clutch` | gear verified; clutch **unverified** (not in AGENTS.md rule 1's list; 2026-12-01): replace with the gear change plus the revs settling (`rpm_rate` near 0, from verified rpm) | §7 G2 |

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

## Research-ahead check (orch-abstract, 2026-12-01)

Done by the orch-abstract research-ahead agent before the build thread starts, following `D:\FH6\orchestrators\abstract\RESEARCH_AGENT_BRIEF.md`. Labels as above: **Cited** (read from the source on 2026-12-01), **Computed** (arithmetic shown), **Our reading**. Findings and yes/no only.

### What changed and why

1. **R1 is not a sheet.** **Cited** (the photo itself, read at full size): R1 shows the Hiroba master at work. A pale tray with a sloped, rounded rim, the brush touching the water **left of centre**, the dark new ink spreading under it, and the older pattern streaming round the tray in long bent tongues rather than closed rings, with the free hand open as if to fan. Fixed in §1 and §2. **Our reading:** the benchmark supports an off-centre touch point and the flow that bends the rings, and argues against a centred bullseye (see the layout below).
2. **Where Wikipedia says it.** **Cited**, Wikipedia "Paper marbling": the negative surfactant drop (B1) and blowing, fanning or a hair (B4) come from the article's general Procedure section, not its suminagashi section. They still hold for suminagashi through the Met and the Echizen guide (B1, B4), but the §1 table should not credit them to Wikipedia's suminagashi text. The split-bamboo master is Tokutaro Yagi (fixed in B5). Other points check: the *Sanjūrokunin Kashū* was presented to Emperor Shirakawa for his 60th birthday in 1112. The Hiroba family claim the paper since 1151 over 55 generations, citing Narita, and the article gives that as their claim. The paper is washi, often kozo, unsized.
3. **JAANUS checks.** **Cited**: sumi with indigo (ai) and safflower red (beni). Ganpishi is the paper used most often, not the only one. The earliest example is in the early-12th-century *Sanjūrokuninshū*, Nishi Honganji. The technique is also used on cloth, and similar work appears on lacquer and ceramics.
4. **Jaffer's maps check.** **Cited**, "Dropping Paint": the drop formula, its inverse for ‖Q − C‖ ≥ r, and the annulus that keeps its area and thins. The page states no exactness claim; it notes the map is not differentiable at C. "The Mathematics of Marbling": the tine line F(P) = P + z·u^d·M, u = 1 ÷ 2^(1/c) as a "rough equivalence", maximum displacement capped so the map stays invertible, the straight stroke's inverse is z negated, composition order matters, and the last stroke is the most visible. That confirms §4.3's ordering rule. The circular tine is a = z·u^d ÷ ‖P − C‖. The vortex form in §4.1 M5 is kept as written; the page text as fetched was garbled at the exponent.
5. **Oseen-flow numbers.** **Cited**, arXiv 1702.02106 (ar5iv): Re = U·D ÷ ν with a 2 mm stylus at 5 cm/s. **Computed:** on 10W-40 engine oil (ν ≈ 10⁻³ m²/s), Re = 0.05 × 0.002 ÷ 10⁻³ = 0.1. On water (ν ≈ 10⁻⁶), Re = 0.05 × 0.002 ÷ 10⁻⁶ = 100. M7's "oil-like size" means a tank of 10W-40 engine oil in Jaffer's estimate. The abstract calls full rake strokes "exact closed form homeomorphisms" *within the slow-flow model*. That supports §4.1's reading, and the brief's "approximations of the real flow" stays true for plain water.
6. **Lu et al. 2012.** **Cited** (IEEE Xplore record, Jaffer's list): IEEE CG&A 32(6):26–35, Nov–Dec 2012, doi 10.1109/MCG.2011.51. It was published online on 16 June 2011, which is why the doi says 2011. The authors are Shufang Lu, Aubrey Jaffer, Xiaogang Jin, Hanli Zhao and Xiaoyang Mao.
7. **Sun, Bush, Spagnolie and Rycroft.** **Cited**: Phys. Rev. Fluids 9, 110506 (2024) is a Gallery of Fluid Motion paper (22 Nov 2024), from a 2023 APS DFD video that won a Milton Van Dyke Award. The full text could not be read (the PDF came back as raw binary), so §1's contrast of suminagashi with ebru rests on the gallery abstract and the other sources. **Unconfirmed** in the paper's own words.
8. **Drop spreading time (§3's open timing).** **Cited**, arXiv 1712.03192 (Marangoni spreading on a deep bath): early spreading follows L(t) ≈ 0.6·Δσ^½·(ρμ)^(−¼)·t^¾. **Computed** with water, ρμ = 1000 × 10⁻³ = 1, and an assumed surface-tension drop Δσ = 0.03 N/m (Our reading; a typical surfactant). Then L = 0.6 × 0.173 × t^¾ = 0.104·t^¾ m, so a drop reaches 2 cm in (0.02 ÷ 0.104)^(4/3) = 0.11 s and 5 cm in 0.38 s. **Our reading:** this backs the `snap` spring (T 0.102 s, critically damped) for the ring areas. No source ties the t^¾ law to suminagashi itself; a timed video is still the check.
9. **Telemetry fields corrected (AGENTS.md rule 1).**
   - `car_ordinal` is a verified field (§5 had it as decoded, unconfirmed).
   - `clutch`, `yaw_rate` (angular velocity) and `puddle` are **unverified**. G3 (§7) must not wait for the clutch: it uses the gear change plus `rpm_rate` settling. The vortex uses the fallback ω = a_lat ÷ v from verified fields.
   - `shift_rpm` in `Signals` is one value (limiter × the tokens' shift %, `crates/fh6-kit/src/cluster.rs`), not "the car's per-gear thresholds" as the brief's Telemetry line says. The growing ring's f uses that one shift rpm.
   - Every other input in §5 (rpm, idle, max, gear, speed, throttle, `g_lat` and `g_long` from acceleration, `slip_deg` from velocity) is verified or derived from verified fields.
10. **New near-tangent in the brief's tray.** **Computed:** the brief's tray is 330 tall, so its half-height is 165, and ring 2's edge is at √(100² + 2·90²) = √26,200 = 161.86. Ring 2 grazes the top and bottom rims by **3.1 px** at rest (165 − 161.86), worse once a rim lip is drawn. This adds to §4.2's 2.1 px at the side stones. The layout below picks every tray edge between two ring edges.
11. **Formula values re-computed** (the brief and the maths row):
    - Ring edges √(100² + k·8100): k = 1 → √18,100 = 134.54; k = 10 → √91,000 = 301.66. The 9 → 10 gap is 301.66 − 287.92 = 13.74.
    - Ring area π·90² = 8100π = 25,446.9 px².
    - Stroke at s = 90: 60·2^(−90/90) = 30.0 px per g.
    - First tray-cut ring: k > (165² − 100²) ÷ 8100 = 17,225 ÷ 8100 = 2.13, so k = 3.
    - Ring 9 against the side stones: 290 − 287.92 = 2.08 px.

    All of these agree with §4.2 to §4.4 and the catalog row.

### 5-golden benchmark inspection (DESIGN_BAR §1; goldens read at 1:1)

- **LiquidGlass** (`LiquidGlass_02_mid_cruise.png`): match its true-black separation. Every lit object floats on #000 with a clear dark gap, and the gear is the brightest thing on screen. Beat it on material honesty: our water must read as a surface (faint sheen only at the rim light) without a grey panel, as its glass does without frost.
- **PorscheAnalog** (`PorscheAnalog_02_mid_cruise.png`): match its hardware depth on the lacquered tray rim and the stones (rendered bevels, a real specular). Do not copy its overall finish: TJX rejected this dash as "amater hour" on 2026-12-01, so it is a floor for depth, not a target.
- **BoschDdu** (`BoschDdu_03_redline_strobe.png`): match its glance hierarchy and its shift-light behaviour. Lamps fill outside-in, and only the lamps strobe on the limiter. Beat it on calm: nothing else on our screen may flash, and the figure stays still at the limiter (L1).
- **Gt7HoodPro** (`Gt7HoodPro_hood_04_drift_braking.png`): match its dark-until-alert discipline and its numerals' black keylines with no boxes. Our speed sits on open black water with no pad, so it needs the same keyline. This dash is cockpit only, so the hood is not judged.
- **RetroCyber** (`RetroCyber_03_redline_strobe.png`): match its period authenticity. Its VFD cavity reads as real hardware; our urushi tray and ink must read as real suminagashi (R1, R2), not as a generic ring shader. Beat it on lit area: thin soft ink bands only, far below its large phosphor area.

### Kit & Prebuild Reuse Gate (read-only, pre-Penpot)

- `KPR1`: yes. `assets/clusters/suminagashi_marble/prebuild/manifest.json` lists three computed 4096² masters: `urushi_lacquer` (seed 420001), `still_water_sheen` (420002) and `washi_paper_fibre` (420003). The stones are deferred. `README.md` and `sheet.png` are present, and the Drive holds `prebuild/` (masters), `comfyui/` and `references/`.
- `KPR2`: yes. Kit primitives map as follows:
  - Ring edges are `Shape::Polyline` (closed) with `Stroke` and `Glow`, encoded as `kind::POLYLINE` in `painter.rs` (`sd_polyline` in `shape.wgsl`).
  - The ink fill between edges is `Shape::Polygon` (`sd_polygon`).
  - The stones and the tray are `Shape::round_rect` or `circle` plus `Piece::section` and `dome` for the bevel.
  - Black legibility backing behind the speed uses `pool.rs` (`Pool`, at most 6).
  - Springs are `anim.rs` `Spring` (`snap`) and `Hysteresis` (the force number's 0.05 g step); the limiter is `Strobe` / `StrobeClock`.
  - Ink colours come from the `color.rs` `Oklch` ramp; the rim and sheen use `paint.rs` `ImagePaint` with `Environment` for the lacquer specular.
  - The fluid solver (`fluid.rs`) is not used: the figure is the closed-form maps, by the family rule.
- `KPR3`: yes. From `common/`:
  - `shift.rs` (`draw_pod`, `PodShape`, `LimiterCue`), placed on an arc for the lamp collar.
  - `hero_gear.rs` `HeroGear` for the gear, and `speed.rs` `TabularSpeed` for the speed.
  - `gball.rs` `felt_force` for the force number.
  - `tach.rs` `TachBar` for the lower-rim light bar.
  - `label.rs` `micro_label` and `logo_zone`.
  - `housing.rs` (the tray is the dash's own housing: decide `has_housing`) and `review.rs` (`STATES`, `sequence_frame`).
- `KPR3` gap: no. `common/` has no ring-map helper. The drop map, the tine map and their inverses are dash-local maths in `suminagashi_marble/` (no shared change needed).
- `KPR4`: NOT ASSESSED (no recipe yet). The `hero/` `mat.rs` cookbook has `piano_black`, `polished`, `enamel`, `glass` and `jewel` but no urushi or river-stone material. `prebuild::surf Urushi` exists as a computed texture to feed `Mat::new` or `piano_black` with a texture. `part.rs` `Part::dome` or `extrude` covers the stones and the tray rim. The Hakosuka `jewel_lamp_28_on` and `_off` sprites (`assets/clusters/hakosuka_s20/prebuild/sprites/`) are on `main`.
- `KPR5`: yes. The departures are recorded: dash-local marbling maths (no kit primitive is a map), and, under the layout below, a stone lip radius of 130 instead of 100. Both are justified in this note. No new optical effect, so `docs/specs/optics.md` is untouched.
- `KPR8`: partly. `sheet.png` was viewed: urushi is a deep warm black, still water is a flat mid grey (a height map, fine as normal input), and washi is **pale cream**. Finding: washi under the labels would be the brightest large area on the OLED. Use it only as a faint normal or emboss on black, never as a lit colour. The masters have not been seen at 1:1 here; the build thread does that.
- `KPR9`: NOT ASSESSED (no SDXL job yet). For the brief's ComfyUI items, the prompts describe raw lacquer, water and paper only.
- `KPR6`, `KPR7`: NOT ASSESSED (closing review).

### Layout that is not the shared skeleton

The audit's shared skeleton is a centred object, gear and speed as bare text either side, a bead row above and a wordmark below. The brief's own starting layout is that skeleton: a centred stone, speed and force stones at ±420, a lamp row at y −185 and a rim bar below. **Our reading**, after R1 (the brush touches off centre and the ink streams away from it):

- **The source is the gear, off centre.**
  - The drop point and gear stone sit at C = (−300, 0), local units (4K px at scale 1). That is absolute (1620, 1835) in the 3840×2160 frame, anchor (1920, 1835).
  - The stone is Ø200 (Exo 2 800, cap 160, numeral −80…+80, absolute y 1755…1915). The ink rings grow from it and are centred on it, so the gear is the figure's origin, not a label beside it.
- **The shift lights are the brush tips on the stone's lip.**
  - Ten lamps, Ø20, sit on a collar of radius 118 round C, over the top from 165° to 15° (150°, 34.3 px pitch: 118 × 2.618 ÷ 9). They fill from both ends to 12 o'clock (outside-in), and only they strobe at the limiter.
  - The top lamp is centred at absolute (1620, 1717) and clears the numeral by 28 px.
  - This needs the ink's source radius R0 = 130 (the lip) instead of 100. **Computed:** edges are √(130² + k·8100), giving 158.11, 181.93, 202.98, 222.04, 239.58, 255.93, 271.29, 285.83, 299.67 and 312.89. Gaps fall from 28.11 to 13.22 (the 9 → 10 gap), still ≥ 12 at rest, and every ring keeps π·90².
  - The §4.4 comb cap must be re-run for R0 = 130. A rough fit of §4.4's table (gap loss ≈ 3.5 × 10⁻⁴·z²) puts the cap near z ≈ 55 to 59 px instead of 72, with the same tanh form.
- **The rings are the rpm in this gear.**
  - The newest band's fill f = (rpm − entry) ÷ (shift − entry) is the per-gear tach. Every older ring visibly slides outward as it grows, and the ring count is the gear.
  - The absolute rpm is the lower rim's light bar, which runs downstream from the source side: x −540…+540 at y +192 (absolute x 1380…2460, y 2027), lit from the left. Barlow Semi Condensed numerals are under it, baseline +232 (absolute 2067).
- **The water and the tray.**
  - The water is x −578…+578 and y −170…+170 (absolute 1342…2498 × 1665…2005), with a 10 px urushi lip.
  - Every edge sits between two ring edges. **Computed:** the left water edge is 278 from C, between ring 7 (271.29, 6.7 px clear) and ring 8 (285.83, 7.8 px clear). The top and bottom are 170 from C, between ring 1 (158.11) and ring 2 (181.93), 11.9 px clear each.
  - The tray cuts rings 2 to 10 top and bottom and rings 8 to 10 on the left, as a real tray does (R1). Ring 10 reaches x −300 + 312.9 = +12.9, plus at most about 59 px of comb.
- **Speed rides the open water downstream.**
  - Tabular speed (Exo 2 300, cap 90) is centred at (+300, −30), absolute (2220, 1805), with the unit at (+300, +40) and the felt force (cap 40, tabular, one decimal) at (+300, +105), absolute (2220, 1940).
  - No stone or pad: black water with the GT7 keyline. Its left edge (about +190) is at least 118 px from the furthest combed ink.
  - The comb's feather points toward or away from it, so the right half of the tray is where the force shows.
- **Wordmark and logo.** A small `logo_zone` and label on the upper lip at the right end, (+470, −200), absolute (2390, 1635). There is no wordmark under the figure.

How this differs from each Abstract sibling (from their briefs in `CATALOG.md`):

- **VisionPetals**: its centred glass flower round a core, with a bead row at y −296. Ours is off centre, opaque ink and not glass, has no straight lamp row, and its rings are cut by a tray.
- **LiquidMorph**: its three glass drops in a row with a straight drop strip at −292. Ours is one source with rings flowing right and lamps on an arc.
- **LorenzButterfly**: its two trails and parabola eyes in the x–z plane from (0, +215). Ours has nested closed bands, no trails, and a horizontal flow.
- **KaleidoscopeMirror**: its centred eyepiece (Ø380), lamps at −300, and speed and force at ±390. Ours is asymmetric, with speed and force stacked downstream on the right only.
- **GoldenAngle**: its centred ellipse of beads, lamp row −296, and pads at ±330. Ours has continuous bands (no dots) and no pads.
- **HopfFibration**: its gear on top at (0, −180) over a figure seen from above. Ours has the gear inside the figure as its source.
- **HyperbolicTiles**: its two discs at ±430 with the gear between them. Ours has one source disc at the left third.
- **FaradayMandala**: its centred Ø760 dish with lamps above and speed below. Ours has a wide, low tray, an off-centre source, and lamps on the source.

The tells at thumbnail size are a lit lower rim, a left-heavy ring stack cut flat by the tray, and a large numeral alone on black at the right.

### Open questions (97% rule: list, never guess)

1. Is an **off-centre gear** (300 px left of the column-gap anchor) acceptable for peripheral glance in cockpit view `[3]`? DESIGN_BAR and the HMI lead normally centre rank 1. If not, mirror the layout (source right) or bring C to −200, re-picking the water edges between ring edges.
2. **R0 = 130** (the lamp lip) changes the catalog maths row (stone 100). This is the board's and TJX's call; the alternative is the brief's lamp row at y −185 with R0 = 100.
3. **Scrim fit at the tray's lower corners.** A linear estimate from `crates/fh6-core/src/fit.rs` (core half-width 640 at local −75 and 541 at +240) gives about 560 at y +180, against the rim's ±588. Check with `ScrimFit::dome_distance` and round the corners (about R 90) or narrow the tray. The same applies to the brief's 1240-wide tray.
4. The comb cap for R0 = 130: re-run §4.4's minimum-gap script (estimate 55 to 59 px, not computed exactly here).
5. Sun et al. 2024: the full text was not read; the suminagashi-versus-ebru contrast rests on its gallery abstract.
6. Drop-spreading time: the t^¾ estimate (0.11 to 0.38 s) assumes Δσ = 0.03 N/m. A timed suminagashi video is still unchecked.
7. Jaffer's vortex formula as fetched was garbled at the exponent. §4.1 M5's l = z′·u^h is kept, and the build thread re-reads the page before coding G2.
8. Washi texture use: only as an emboss on black (KPR8 finding), or drop it.

### What the build thread can skip

- The step-1 fact check of §1 (B1–B8), §4.1 (M1–M8) and the References line of the brief: done, with the corrections above.
- Re-computing the brief's and maths row's numbers (ring edges, gaps, areas, first tray-cut ring, stroke displacement, side-stone clearance): done, plus the new ring-2 near-tangent.
- Lu et al. 2012's volume, issue, pages and doi: done.
- The Oseen Re numbers and their inputs: done.
- The telemetry-field audit against AGENTS.md rule 1: done (car_ordinal verified; clutch, yaw_rate and puddle unverified, with replacements; one shift rpm).
- The reference fetch: R1–R6 and R8–R11 are on the Drive. R7 was fetched to `D:\FH6\dashes\suminagashi_marble\research\references\` (with its `SOURCES.md`). R12–R15 stay as links.
- R1 read and re-described.
- The 5-golden inspection lines (DESIGN_BAR §1): done above.
- The pre-Penpot reuse gate (KPR1–KPR3, KPR5): done above. KPR4, KPR8 at 1:1 and KPR9 remain for the asset steps.
- A first non-skeleton layout with absolute px and the sibling tell-apart: done above, open to the board and the direction check.
