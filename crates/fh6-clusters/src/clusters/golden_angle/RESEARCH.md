# GoldenAngle: research note

Build #60, catalog row 69, category Abstract, target `concept`, family Fluid / Generative, views cockpit and hood, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used below: **Cited** means read from the named source on 2026-11-28 (link in section 10). **Computed** means worked out here with `python3 -I`, numpy and scipy (cKDTree for nearest neighbours) from cited constants; the inputs and the numbers are given so the dash's unit tests can assert them. **Our reading** is a conclusion or idea for this dash, open to the direction check.

## 1. The real display or benchmark

A `concept` dash names one real object. **Ours is the dried sunflower head with 89 clockwise and 144 anticlockwise spirals on Wikimedia Commons** ("Sunflower fibonacci jg 89 144.jpg", 2,500 × 2,200 px, CC BY 2.0 DE, and its unannotated public-domain twin "Sonnenblume fibonacci89 2496px.jpg"). Its file page says the head was picked in autumn 2001, dried for several weeks, its back filled with resin to stabilise it, and the seeds of spirals 1, 11, ..., 81 marked black so the 89 clockwise spirals could be counted reliably; it was photographed on 8 July 2006 and the 144 anticlockwise spirals were then marked and counted too (**Cited**, Commons file pages). It is the best benchmark found for three reasons: it is one specific, documented, counted head; its counts are checked against physical marks on the seeds, not guessed from a photo; and it is the mature seed stage (the "seeds" this dash draws), not the flowering stage.

What makes it, and a sunflower head in general, recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | Two crossing families of spirals (parastichies), one clockwise and one anticlockwise, whose counts are neighbouring Fibonacci numbers: "typically 34 ... and 55", up to 89 and 144 in a very large head. | **Cited**, Wikipedia "Common sunflower"; ABOP ch. 4 ("21 and 34 for a small capitulum, up to 89 and 144 or even 144 and 233 for large ones") |
| B2 | One family is usually more obvious than the other; the counts step up from core to rim, and counters prefer the rim because it is "developmentally the oldest part". | **Cited**, Swinton et al. 2016 §2.2 |
| B3 | Every seed in an annulus lies on exactly one member of each family ("the family foliates the seedhead"). | **Cited**, Swinton et al. 2016 §2.2 |
| B4 | Even packing with no gaps and no rays: the divergence angle is constant "with accuracy of less than a degree" in real heads, and apparent scatter is mostly a mis-placed centre or later deformation. | **Cited**, Okabe 2012 abstract |
| B5 | Real heads are not all perfect: of 768 photo-reviewed counts, 565 were Fibonacci and 632 had Fibonacci structure (Lucas, double Fibonacci, F4); Fibonacci minus one (49) beat plus one (17); some heads were "quasi-regular" with no countable number. | **Cited**, Swinton et al. 2016 abstract and table 1 |
| B6 | Seeds near the core are small and young, outer seeds older; in the dried benchmark the seeds are packed edge to edge with dark shells. | Age order **Cited**, Marshall et al. 2023 digest; look **Our reading** from the file pages, to confirm on the photo at step 1 |

Two figure benchmarks support it: ABOP figure 4.2, "three patterns [that] differ only by the value of the divergence angle α": 137.3°, 137.5° ("the correct value") and 137.6° (**Cited**, ABOP ch. 4), which is this dash's signature in three frames; and the Commons render "Sunflower seed head model, 1000 seeds at the golden angle". **Our reading:** a Romanesco or a pine cone is a 3D spiral on a cone or fractal, harder to read at a glance; the flat seed head stays the benchmark. No better real target was found.

## 2. Reference photos

Direct URLs on upload.wikimedia.org follow Commons' hashed path rule and were computed from the file names (**Computed**; the PC confirms each on fetch).

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK: dried head, 89 and 144 spirals marked | https://upload.wikimedia.org/wikipedia/commons/4/40/Sunflower_fibonacci_jg_89_144.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Sunflower_fibonacci_jg_89_144.jpg) |
| 2 | Same head, 89 spirals marked (public domain) | https://upload.wikimedia.org/wikipedia/commons/c/cb/Sonnenblume_fibonacci89_2496px.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Sonnenblume_fibonacci89_2496px.jpg) |
| 3 | Same head, 89/144 alternative crop | https://upload.wikimedia.org/wikipedia/commons/e/e3/Sonnenblume_fibonacci89_144.jpg | [Commons category](https://commons.wikimedia.org/wiki/Category:Fibonacci_numbers_in_nature) |
| 4 | Flowering head, spiral whorl (the Wikipedia article image) | https://upload.wikimedia.org/wikipedia/commons/4/44/Helianthus_whorl.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Helianthus_whorl.jpg) |
| 5 | Vogel model, 1,000 seeds at the golden angle | https://upload.wikimedia.org/wikipedia/commons/5/58/Sunflower_seed_head_model,_1000_seeds_at_the_golden_angle.png | same category |
| 6 | Seed pattern animation (angle sweep) | https://upload.wikimedia.org/wikipedia/commons/5/53/Sunflower_seed_pattern_animation.gif | same category |
| 7 | Mature head, close photo | https://upload.wikimedia.org/wikipedia/commons/a/aa/Pflanze-Sonnenblume1-Asio.JPG | same category |
| 8 | Seed spiral close-up | https://upload.wikimedia.org/wikipedia/commons/8/8a/Espiral_de_semillas_de_Girasol.jpg | same category |
| 9 | Swinton et al. fig. 1, sunflower 167, (68, 42) double Fibonacci with counting guides | page figure | [PMC4892450](https://pmc.ncbi.nlm.nih.gov/articles/PMC4892450/) |
| 10 | Swinton et al. figs 2 and 3, distribution of parastichy numbers | page figures | same |
| 11 | ABOP fig. 4.2, 137.3° / 137.5° / 137.6° | PDF figure | [ABOP ch. 4](https://algorithmicbotany.org/papers/abop/abop-ch4.pdf) |
| 12 | ABOP fig. 4.3 or nearby, Vogel's model and parastichies | PDF figure (to confirm number) | same |
| 13 | Marshall et al., anthesis pseudowhorls on a capitulum (time-lapse stills) | page figures | [eLife 80984](https://elifesciences.org/articles/80984) |

Drive `references` folder: https://drive.google.com/drive/folders/19HQOEVuX284a686AzN6AR6MHwLEpPpOT (`SOURCES.md` lists all of the above; no image bytes were saved from here, the PC fetches them).

## 3. How the real thing behaves, with motion notes

A seed head does not move on a dash's time scale, so the motion comes from the model and the plant's slow life is the vocabulary.

- **Growth order.** Florets "are arranged in spirals around a centre following an age gradient: the oldest flowers are on the outside and youngest flowers on the inside" (**Cited**, Marshall et al. 2023 digest). Vogel's numbering runs from the centre outward, which ABOP notes "is the reverse of floret age in a real plant" (**Cited**, ABOP ch. 4).
- **Anthesis rings.** During flowering, florets mature "in discrete ring-like pseudowhorls with up to hundreds of florets undergoing simultaneous maturation"; a new ring opens every 24 hours, whatever the day length, for five to ten days, moving inward (**Cited**, Marshall et al. 2023 abstract and digest). This is the one real "wave" across a head, and it is the natural source for the start-up and gear-change moments below.
- **Heliotropism.** Young heads face east at dawn and follow the sun west, reorienting overnight; mature heads stop and face east (**Cited**, Wikipedia "Common sunflower").
- **The angle never changes in a plant.** The pattern a driver sees change here is the model's, not the plant's. ABOP fig. 4.2 shows that 0.2° either way already breaks the head into gaps and rays (**Cited**).

States for the dash (**Our reading**, using section 4's numbers):

| State | What moves | What stays still |
|---|---|---|
| Start-up | One anthesis ring sweeps inward from the rim to the core over about 600 ms (seeds rise from 0 to the unlit 6% level as it passes), then the gear and pads fade in. | The field geometry: α is golden, c is 20. |
| Idle, steady cruise | Nothing. A sunflower head at the golden angle, unlit seeds at 6%. | Everything; the deadband (±0.03 g) and the low-pass keep noise off the rim. |
| Pull to the limiter | Lit seeds advance from the core outward in seed-number order (the brief), each fading up over 80 ms; brightness follows throttle. | Geometry, unless G changes. |
| Limiter | Only the ten lamps strobe (10 Hz, 50% duty; 2 Hz breath in gentle mode). Lit seeds hold steady at `shift`. | The field. |
| Gear change | See section 7. | Geometry. |
| Braking / accelerating | c breathes by 6% per g (−6% braking, +6% accelerating, clamped). The field contracts or expands about the core; seeds come into or leave the ellipse at the tips. | α. |
| Cornering (lateral G) | α = golden + 0.25° × g; every seed turns n × 0.25° per g round its own circle; the field combs into spokes and curled arms (section 4, table 4.4). | Radii (c√n) are unchanged by α. |
| Reverse, neutral | No geometric change; see section 6. | |
| Shut-down | Lit seeds fade from the rim inward in 400 ms, then the unlit field dims core-out. | |

## 4. The maths / physics

### 4.1 The model
Vogel's model, ABOP formula 4.1: φ = n × 137.5°, r = c√n, n the floret's number, c a constant (**Cited**, ABOP ch. 4; MathWorld; Vogel 1979). The golden angle is α₀ = 360°/φ² = 360° − 360°/φ = **137.5077640500°** (**Computed**). r ∝ √n because the number of florets inside radius r is proportional to the disc's area (**Cited**, ABOP). MathWorld adds that a Vogel spiral is a Delone set (no holes, no collisions at any scale) if and only if the turn fraction is badly approximable, which the golden angle is (**Cited**, MathWorld, after Akiyama 2020). **Our reading:** that is the exact sense in which "the packing is most even at the golden angle", and why a rational angle (the spokes) leaves growing gaps.

### 4.2 Values the tests can assert (c = 20 px, seed 0 at the centre, field centre (0, −10))
- **Count within radius ρ** is ⌊(ρ/c)²⌋ seeds for n ≥ 1, plus seed 0: 25, 100, 225, 756 and 1,406 seeds within 100, 200, 300, 550 and 750 px (**Computed**; exact, since r_n ≤ ρ ⇔ n ≤ (ρ/c)²). The catalog's "to within one" holds; the one is seed 0.
- **Nearest-neighbour distance** at the golden angle between n = 25 and 756: 33.4 to 34.9 px, median 33.7 px (**Computed**, cKDTree). A Ø26 bead leaves a gap of about 8 px.
- **Contact parastichy pairs** (the two smallest distinct index differences among a seed's nearest neighbours) by radius, computed on 3,000 seeds with a 21-seed rolling majority, and the closed form n = √5 · F_{k−1} · F_{k+1} / (4π) for the change from (F_{k−1}, F_k) to (F_k, F_{k+1}) (**Computed**; the closed form uses ‖F·α₀/360‖ ≈ 1/(√5 F) and density 1/(πc²)):

| Pair | From seed (closed form / measured) | Radius at c = 20 |
|---|---|---|
| (8, 13) | 11.6 / 8 | 68 px (under the core) |
| (13, 21) | 29.9 / 30 | 109 px |
| (21, 34) | 78.6 / 76 | 177 px |
| (34, 55) | 205.5 / 200 | 287 px |
| (55, 89) | 538.4 / 528 | 464 px |
| (89, 144) | 1,409 / 1,390 | 751 px (hood only) |

  The single nearest neighbour changes 13 → 21 at n ≈ 49 (r 140), 21 → 34 at 127 (225), 34 → 55 at 333 (365), 55 → 89 at 871 (590): closed form √5 F_k F_{k+1}/(4π), measured 49, 127, 330, 865. Over seeds 50 to 500 the nearest neighbour is always 21, 34 or 55 apart (76, 203 and 172 seeds), and the contact pair runs (13, 21) to (34, 55). So the cockpit field (r 100 to 550) shows 13/21 round the core, 21/34 in the ring above and below it, 34/55 at the sides and 55/89 only at the tips beyond 464 px. The brief's description holds.

### 4.3 Spokes at rational angles
At α = 360° · p/q (lowest terms) seed n and seed n + q share an angle, so the seeds stand on q straight rays. On a ray the seeds are c(√(n+q) − √n) ≈ c²q/(2r) apart; neighbouring rays are 2πr/q apart; the rays win when c²q/(2r) < 2πr/q, that is **r > c·q/(2√π)**. The catalog's criterion is right (**Computed**, derivation), and it matches the measured radius where more than 90% of seeds have their nearest neighbour q apart: 34 → 192 px (measured band 180 to 200), 21 → 118 (120), 55 → 310 (300), 89 → 502 (480), 47 → 265 (260) (**Computed**).

Two more facts the board needs (**Computed**): with Ø26 beads, the beads along a ray touch and overlap beyond the radius where c²q/(2r) = 26, that is r = c²q/52: **162 px for 21 rays, 262 px for 34, 423 px for 55**. The spokes become solid jewelled rods with black between them (gaps at the rim, r 549, of 138 px for 21 rays, 75 px for 34, 37 px for 55). And because a 34-ray state is only "straight" beyond 192 px, the band above and below the core (r 100 to 200, the ellipse's half-height) still shows short spirals: **131 of the 198 visible seeds (66%) lie beyond 192 px; 187 (94%) lie beyond 118 px for the 21-ray state; 71 (36%) beyond 310 px for 55; 10 (5%) beyond 502 px for 89.**

### 4.4 Which spokes the car makes: continued fractions and Farey neighbours
α₀/360 = 1/φ² = [0; 2, 1, 1, 1, ...]. Its convergents alternate sides (**Computed**):

| p/q | Angle | Offset from α₀ | Lateral g at 0.25°/g | Rays visible beyond (c = 20) |
|---|---|---|---|---|
| 5/13 | 138.461538° | +0.953774° | +3.815 | 73 px |
| 8/21 | 137.142857° | −0.364907° | **−1.460** | 118 px |
| 13/34 | 137.647059° | +0.139295° | **+0.557** | 192 px |
| 21/55 | 137.454545° | −0.053219° | **−0.213** | 310 px |
| 34/89 | 137.528090° | +0.020326° | **+0.081** | 502 px |
| 55/144 | 137.500000° | −0.007764° | −0.031 | 812 px (outside) |
| 89/233 | 137.510730° | +0.002966° | +0.012 | 1,315 px (outside) |

The catalog row's four values (34 at +0.557 g, 89 at +0.081, 55 at −0.213, 21 at −1.460) are **confirmed**. The range of α the car reaches: ±1 g gives 137.2578° to 137.7578°; ±2 g gives 137.0078° to 138.0078°; ±3 g gives 136.7578° to 138.2578° (**Computed**). Every reduced p/q with q ≤ 100 in the ±3 g range, which is every ray state the field can show (rays need q < 97.5 to appear inside r 550) (**Computed**, exhaustive search):

| Left (negative g) | Right (positive g) |
|---|---|
| 21/55 at −0.213 g (beyond 310 px) | 34/89 at +0.081 g (beyond 502 px) |
| 29/76 at −0.557 g (429 px) | 13/34 at +0.557 g (192 px) |
| 37/97 at −0.753 g (547 px, the tips only) | 31/81 at +1.080 g (457 px) |
| 8/21 at −1.460 g (118 px) | 18/47 at +1.458 g (265 px) |
| 35/92 at −2.205 g (519 px) | 23/60 at +1.969 g (339 px) |
| 27/71 at −2.425 g (401 px) | 28/73 at +2.298 g (412 px) |
| 19/50 at −2.831 g (282 px) | 33/86 at +2.527 g, 38/99 at +2.696 g (485, 559 px) |

**Our reading:** the two sides pair up exactly at equal |g|: a Fibonacci q on one side, the Lucas q on the other (13/34 against 29/76 at 0.557 g, 8/21 against 18/47 at 1.46 g, 21/55 against 47/123 at 0.213 g). That is the deeper reason left and right never look alike: the Lucas rays need about twice the radius to appear. The catalog row mentions 29/76 and 47/123; 18/47 at +1.458 g (47 rays beyond 265 px) should be added to it.

Between ray states the families curl. Near p/q with offset δ = α − 360p/q, one arm (seeds n0, n0 + q, ...) turns by δ per seed number, so θ(r) = θ0 + δ(r/c)²: a Fermat-type spiral arm. Its curl across the visible span, in units of the ray spacing 360/q, tells how straight it reads (**Computed**, field to seed 756):

| g | 21-family | 34-family | 55-family | Reading |
|---|---|---|---|---|
| 0 | +15.3 | −8.7 | +4.2 | sunflower: 34 and 55 cross, none straight |
| +0.25 | +18.0 | −4.8 | +9.1 | 34 arms straightening |
| +0.557 | +21.2 | 0.0 | +15.2 | 34 straight rays |
| +1.0 | +25.9 | +6.9 | +23.9 | 34 arms curled the other way; 47 at −8.7 |
| −0.213 | +13.1 | −12.1 | 0.0 | 55 rays at the sides only |
| −0.5 | +10.1 | −16.6 | −5.7 | curled 55 arms; 76 nearly straight at the tips |
| −1.0 | +4.8 | −24.4 | −15.5 | 21 arms curling into place |
| −1.46 | 0.0 | −31.6 | −24.5 | 21 straight rays, whole field |

### 4.5 Layout claims (cockpit ellipse 1100 × 400, hood 1500 × 300, both centred on the field)
- c = 20: **275 seed centres** inside for n ≥ 1 (276 with seed 0), outermost **754**: confirmed. With c 6% smaller (18.8): 313 inside, outermost **843**: confirmed. With c 6% larger (21.2): 247, outermost 627 (**Computed**).
- Visible round the core (Ø200) and the two pads (250 × 130 at ±330): **198 centres**, 176 beads fully clear (13 px margin); "about 200" holds.
- Hood: 279 inside for n ≥ 1 (280 with seed 0), outermost 1,364; at c 18.8, 317 inside, outermost 1,525 (**Computed**).
- **Correction to the build count.** 843 and 1,525 hold only at the golden angle. Over every α in ±3 g at c 18.8, the outermost seed inside reaches **855** (cockpit) and **1,591** (hood), the bound ⌊(a/0.94c)²⌋ (a the semi-major axis) (**Computed**, 3,001 angles). So the field must be built from **856 seeds (n = 0 to 855), not 850, and 1,592 in the hood, not 1,550**, or a tip seed can drop out under braking in a corner. The catalog row and brief need fixing.
- **Rim motion.** Seed 754 turns 188.5° per g; 0.02 g of noise moves it 36.1 px: confirmed. The rim moves 7,227 px per degree of α, so 120 px per frame per °/s. Keeping the rim seed under half a seed spacing (17 px) a frame needs dα/dt ≤ 0.14°/s, that is 0.56 g/s (**Computed**). A critically damped 300 ms spring on a 1 g step peaks at 1.45°/s, 175 px a frame at the rim: the rim seeds cannot be followed and the outer field "boils" for about 0.2 s. **Our reading:** since all seeds are identical the eye sees the pattern morph, not seeds jump; see open question 3.
- Brief's ABOP claim: fig. 4.2 shows 137.3°, 137.5°, 137.6° (**Cited**). "A twentieth of a degree down combs the rim into 55 spokes" is 0.0532°, about one nineteenth (**Computed**); close enough as prose.

### 4.6 Colour law hook
The brief allows hue by n mod 21. **Computed:** at 8/21 (−1.46 g) every ray holds exactly one residue class, so each of the 21 rays is a single colour; at 13/34 each ray steps 34 mod 21 = 13 classes per seed, so the 34 rays are banded. **Our reading:** that makes the 21-ray state a clean colour wheel and is a strong argument for mod 21 over mod 34.

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Gear numeral | `gear` | verified | Gear::from_raw; R and N as glyphs |
| Speed (right pad) | `speed` (speed_ms) | verified | units from config, tabular |
| Power (left pad), peak of the pull held | `power` (power_watts) | verified | kW or hp; peak held until throttle < 10% for 1 s |
| Light bar, ticks, lamps, limiter | `rpm`, `idle_rpm`, `max_rpm` + learned per-gear shift | verified | f = (rpm − idle)/(shift − idle), clamped |
| Count of lit seeds | same | verified | rank among visible seeds = round(f × visible count), so the lit share is linear in rpm (the ellipse cuts radius order unevenly) |
| Brightness of lit seeds | `throttle` (accel) | verified | 20% to 35% of the gear's luminance |
| Divergence angle α | `g_lat` (acceleration_x; Signals: positive = acceleration to the right, smoothed τ 0.06 s) | verified | α = α₀ + 0.25° × clamp(g, −3, 3), deadband ±0.03 g, low-pass then spring |
| Spacing c | `g_long` (acceleration_z) | verified | c = 20 × (1 + 0.06 × clamp(g_long, −1, 1)) |
| Optional: bead highlight direction | `orientation` yaw | decoded, offset confirmed at check C | the "sun" idea below; fallback: the G-light the kit already uses |
| Optional: torque instead of power | `torque` | decoded, offset confirmed at check C | fallback torque = power × 60/(2π rpm) |

**Sign check for step 1:** Signals documents g_lat positive as acceleration to the right, which is a right-hand corner, when the driver feels pushed left. The brief's "positive when the car is pushed to the right" agrees if "pushed" means the car's acceleration. Step 1 confirms the sign on a recorded right-hand corner before fixing which side shows 34 rays.

**What the game cannot send.** The benchmark is a plant, so the "dropped parts" are the parts of a living head the telemetry has no field for:
- **Ray florets (the yellow petals; about 21 on average, Cited, Majumder and Chakravarti via Swinton et al.).** Recommended: **21 thin rays of light at the ellipse rim, one per 8/21 ray angle, that light only as the field approaches the 21-ray state** (|α − 360·8/21| small), so the "petals" are the model's own spokes, not decoration. Second: the ten lamps drawn as ten short petals in a straight row (keeps the brief's lamp line).
- **The sun the head tracks (heliotropism).** Recommended: **a fixed "sun" in world yaw lights the beads' highlight**, so as the car turns through a corner the glint on every bead swings, the way a young head follows the sun (orientation yaw, decoded, offset confirmed at check C; fallback the kit's G-light). Second: the sun's direction from the car's heading drawn as one warm spot on the core's rim.
- **The daily anthesis rings.** Recommended: **one ring per gear change** (section 7). Second: one ring per kilometre of `distance_traveled` (decoded, offset confirmed at check C), a slow living pulse on long drives.
- **Ripening (green disc to black seeds over weeks).** Recommended: **unlit seeds darken from a faint green-tinted primary to neutral over the first minutes of a session as the tyres warm** (tyre_temp, decoded, offset confirmed at check C; fallback distance driven), labelled MODEL. Second: no ripening; keep the field neutral.
- **Pollinators.** Nothing in telemetry; no replacement drawn (never fake data).

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** shift − idle ≤ 100 rpm → no lit seeds, bar empty, lamps off; the field still draws.
- **12,000+ rpm and diesels (4,500):** f is normalised; tick labels from max rpm; nothing in the field depends on absolute rpm.
- **EVs (one gear, no idle, odd rpm):** idle taken as 0; lamps follow the learned speed-based shift; gear shows the drive glyph.
- **Reverse:** α and c unchanged (G still drives them; reversing G is small); the gear shows R; lit seeds off.
- **Neutral:** field at rest, gear N.
- **Gear above 10:** Gear::from_raw clamps; the per-gear table is `[f32; 10]`.
- **mph/km/h, hp/kW:** config units on the pads; tabular figures.
- **Limiter bounce (about 50 rpm a frame):** the lit count uses hysteresis of one seed and 80 ms fades, so the lit edge never flickers; lamps carry the strobe.
- **Spikes and crashes (huge G):** clamp g_lat to ±3 g (no reduced p/q with q ≤ 100 beyond 33/86 and 19/50 matters) and g_long to ±1; a slew limit on α (open question 3) stops a crash spinning the rim.
- **Airborne:** G near 0 → the field relaxes to the sunflower; landing spikes are clamped.
- **Stale or paused stream:** the app hides the dash; on resume the springs restart from the golden angle, not from the last α.
- **Palette extremes and random palettes:** seeds take luminance from the sprite and hue from the palette ramp, so the bead must be neutral (section 8 gap); `shift` reserved for lit seeds at the limiter; red stays reserved.
- **Font swap:** numerals sit on true-black pads and core, so any font reads.
- **Cockpit and hood:** the hood ellipse is 300 high, so with the Ø200 core only one and a half seed rows show above and below it; the arms read only at the sides (half-width 750 reaches seed 1,406 at c 20, the (89, 144) regime beyond 751 px). Step 1 confirms whether the hood core should shrink.
- **Reduced-flash mode:** lamps breathe at 2 Hz; no seed ever flashes.
- **Colour-only cues and colour vision:** the arms are geometry (straight against curled), not colour; mod-21 hue is decoration under the colour law; check deuteranopia views for the lit/unlit step (6% against 20 to 35%).

## 7. Signature moments

**Limiter / shift strobe.** Only the ten lamps strobe (10 Hz, 50% duty; 2 Hz breath in gentle mode).
1. *Recommended:* lamps strobe; the lit seeds hold a steady `shift` colour (the brief), and the outermost lit seed ring holds a steady 10% brighter edge so the limiter state reads even with flash reduced.
2. The lamps are drawn as ten jewel lenses (the HakosukaS20 sprite, section 8) and strobe; the field holds still, the calmest option.

**Gear change.**
1. *Recommended, after the real anthesis wave:* **one pseudowhorl ring** sweeps from the core to the rim in 250 ms on each shift, seeds brightening by 10% as it passes and settling back (Marshall et al.: florets mature in rings; here the ring runs outward because Vogel's numbering does). No geometry moves.
2. **Index step, exact and motionless:** the hue class of every seed steps by one, (n + gear) mod 21, so the coloured spiral family appears to step round by one parastichy per gear while no seed moves. **Computed:** shifting the index leaves the set of positions identical except seed 0, so only the colour moves.
3. The gear numeral cross-fades in 120 ms on the true-black core; nothing else (fallback for reduced motion).

The cornering arms remain the dash's main signature (brief); section 4.4 gives the exact states to show on the board: rest, +0.557 g (34 rays), −1.46 g (21 rays), and the curled ±1 g arms.

## 8. What it needs from the 4K library

From the pre-build (PR #18 branch, `PREBUILD.md` and `kits.rs`, kit `golden_angle`):
- Sprite `seed_bead_26` (Blender, 38 px at 1:1, 76 px master; rest key and two G-swing keys): the domed crystal bead, one sprite for every seed. Seen here: a pale amber-gold bead with baked colour (`mat::jewel([0.6, 0.42, 0.16])`).
- Computed `bead_inner_sparkle` (4096² seamless master): the labelled sparkle grain inside the bead.
- The studio the bead reflects reuses the `liquid_glass` studio plate (seed 77203), per PREBUILD.md.

Shared parts it can reuse: HakosukaS20's `jewel_lamp_28_off` and `_on` (28 px jewel lenses made for ten lamps on 740 × 28; this dash's row is 760 × 28, pitch 76) for the ten lamps.

LIBRARY GAP: a neutral (clear, colourless) variant of `seed_bead_26`, same 38 px sprite, three keys, so the palette ramp and the mod-21 hue tint the bead; the baked amber locks the field to one hue and fights random palettes (Blender, hero library).
LIBRARY GAP: a bespoke ComfyUI texture, since the sparkle came out computed and the studio is shared: a 4096² seamless macro of striped sunflower achene shell (dark grey and black stripes), seen faintly inside each bead at no more than 4% luminance modulation so each jewel reads as a seed in crystal (ComfyUI SDXL).
LIBRARY GAP (optional): an overlap-friendly bead edge, a soft contact shadow ring 38 px, for the ray states where beads overlap along the spokes beyond 162 px (21 rays) and 262 px (34 rays) (asset-forge computed).

The true-black core and pads need no asset; the light bar is procedural.

## 9. Departures and open questions for the board

1. **Build count:** 856 seeds (cockpit) and 1,592 (hood), not 850 and 1,550, to cover every angle in ±3 g with c 6% smaller (section 4.5).
2. **Seed 0:** count from n = 1 (the catalog's 275 and 279 assume it); seed 0 sits under the core anyway.
3. **Rim boiling:** a 300 ms spring makes the rim seeds move up to 175 px a frame on a sharp turn-in. Options: accept it as a morph; slew-limit α to 0.56 g/s (lags about 1.8 s for 1 g); or slew-limit only above 1 g/s. Recommended: spring plus a 2 g/s slew cap, checked in the 60-frame sequence.
4. **Asymmetry at road G:** right corners show 34 rays at 0.557 g; left corners show only the outer 55 rays at 0.213 g and need 1.46 g for 21 rays, which a road car reaches only at its limit. Option: gain 0.38°/g puts 21 rays at −0.96 g and 34 at +0.37 g. Keep 0.25°/g unless the board shows left corners reading as "nothing happens".
5. **Overlapping beads on rays:** beyond 162 px (21) and 262 px (34) beads overlap into rods. Draw order by n (outer on top) or shrink beads by up to 30% with |δ| small; decide on the board.
6. **Lit share:** map rpm to the rank among visible seeds, not to n, so the lit share is linear (section 5).
7. **Hood core:** with a 300 px tall ellipse, a Ø200 core leaves little field above and below; consider Ø160 in the hood.
8. **Bead colour:** neutral bead plus palette tint (gap above), not the baked amber.
9. **Benchmark look:** the dried head's seeds are dark and edge to edge; the dash's beads are lit jewels with 8 px gaps. Departure kept for OLED (black between seeds), listed for the direction check.
10. **Tell it apart:** `KaleidoscopeMirror` is 2n mirror copies of loose chips with straight seams, symmetry order set by the gear; `LorenzButterfly` is one open 3D curve with two holes; `HarmonographDrive` (Psychedelic) is one damped ink line on a small card. This is the only sibling made of hundreds of separate identical points with no line at all, and the only one whose figure changes topology (spirals to rays) with lateral G. `VisionPetals` is a few overlapping glass circles; `HyperbolicTiles` tiles to a rim. Thumbnail test: a dotted disc with two crossing spiral families.
11. **Catalog row text:** add 18/47 at +1.458 g; reword "nearest neighbours ... 13 to 55 over seeds 50 to 500" to "contact pairs (13, 21) to (34, 55) over seeds 50 to 500; the nearest neighbour is 21, 34 or 55 apart".

## 10. Sources

Mathematics:
- H. Vogel, "A better way to construct the sunflower head", Mathematical Biosciences 44 (1979) 179-189, https://doi.org/10.1016/0025-5564(79)90080-4 (publisher page not reachable here; model read through ABOP and MathWorld)
- P. Prusinkiewicz and A. Lindenmayer, *The Algorithmic Beauty of Plants*, ch. 4 "Phyllotaxis" (formula 4.1, fig. 4.2), https://algorithmicbotany.org/papers/abop/abop-ch4.pdf
- E. Weisstein, "Vogel Spiral", MathWorld, https://mathworld.wolfram.com/VogelSpiral.html (cites Akiyama 2020 on Delone sets, Ridley 1982, Okabe 2015)
- P. Prusinkiewicz, "Emergence of the Golden Angle in Flower Heads", American Mathematical Monthly 133 (2026) 303-314, https://www.algorithmicbotany.org/papers/GoldenAngle2026.pdf
- T. Okabe, "Systematic variations in divergence angle", J. Theor. Biol. 313 (2012) 20-41, https://arxiv.org/abs/1212.3377

Botany:
- J. Swinton, E. Ochu and the MSI Turing's Sunflower Consortium, "Novel Fibonacci and non-Fibonacci structure in the sunflower: results of a citizen science experiment", R. Soc. Open Sci. 3 (2016) 160091, https://pmc.ncbi.nlm.nih.gov/articles/PMC4892450/ ; data https://datadryad.org/dataset/doi:10.5061/dryad.f9k77
- J. Swinton, "Disk-stacking models are consistent with Fibonacci and non-Fibonacci structure in sunflowers", arXiv 2407.05857 (2024), https://arxiv.org/abs/2407.05857
- C. M. Marshall, V. L. Thompson, N. M. Creux, S. L. Harmer, "The circadian clock controls temporal and spatial patterns of floral development in sunflower", eLife 12 (2023) e80984, https://elifesciences.org/articles/80984
- Wikipedia, "Common sunflower", https://en.wikipedia.org/wiki/Common_sunflower

Photos:
- https://commons.wikimedia.org/wiki/File:Sunflower_fibonacci_jg_89_144.jpg
- https://commons.wikimedia.org/wiki/File:Sonnenblume_fibonacci89_2496px.jpg
- https://commons.wikimedia.org/wiki/File:Helianthus_whorl.jpg
- https://commons.wikimedia.org/wiki/Category:Fibonacci_numbers_in_nature

Repo: `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row, categories), `CLUSTER_PROMPT.md`, this module's `spec.md` and `README.md`, `docs/design/families/fluid-generative.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/cluster.rs` (`Signals`), `crates/fh6-core/src/telemetry.rs`, PR #18 branch `PREBUILD.md`, `kits.rs` and `assets/clusters/golden_angle/prebuild/manifest.json`; sibling notes `kaleidoscope_mirror`, `lorenz_butterfly`, `harmonograph_drive`; earlier lead `/mnt/project-files/dash-research/webcheck/GoldenAngle.md`.
