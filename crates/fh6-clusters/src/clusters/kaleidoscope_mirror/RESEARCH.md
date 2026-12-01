# KaleidoscopeMirror: research note

Build #51, catalog row 66, category Abstract, target `concept`, family Fluid / Generative, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used below: **Cited** means read from the named source on 2026-11-28 (link in section 10). **Computed** means worked out here with `python3 -I` and numpy from cited constants; the inputs and the numbers are given so the dash's unit tests can assert them. **Our reading** is a conclusion or idea for this dash, open to the direction check.

## 1. The real display or benchmark

A `concept` dash names one real object. **Ours is the C. G. Bush parlour kaleidoscope** (United States, patents of 1873 and 1874), the instrument in The Henry Ford's collection (object 30.1442.44, stamped on the leg "C. G. BUSH / PATENTED NOV. 17, 1874", 12.25 in high on its stand; **Cited**, The Henry Ford). Kenyon's early-apparatus pages call it "by far the most common 19th century kaleidoscope" and show two more, at Harvard and at St. Mary's College (**Cited**, Kenyon). It is the best match of the period instruments for this dash for one reason: its object cell holds liquid-filled glass ampoules whose bubbles "continued to move even after the object case was at rest" (**Cited**, Brewster Society, "Charles G. Bush"). The figure keeps living after the input stops and then settles, which is exactly what the swinging chips do here.

What makes it, and the view through it, recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | A black hardboard barrel, a brass eyepiece, and at the far end a spoked brass wheel ("ship's wheel" spokes) that turns the object cell by hand, all on a turned wooden stand. | **Cited**, Brewster Society; Lapada listing |
| B2 | A basic mix of about 35 pieces in the cell, about a third of them liquid-filled; brilliant, well-chosen colours; the patterns "the finest of any 19th century kaleidoscope". | **Cited**, Brewster Society |
| B3 | The ampoule patent (US 143,271, 30 September 1873; reissued as No. 5,649 on 11 November 1873): a hermetically sealed glass vessel likened to a spirit level, in which a second, immiscible liquid of another density (and colour) takes the place of the level's air bubble; gravity moves the liquids as the cell turns, independently of the cell. Air-bubble ampoules are the Brewster Society's description of the shipped pieces, not the patent's claim (corrected 2026-12-01). | **Cited**, US 143,271 (Google Patents); reissue, Historic New England |
| B4 | The object case is two glass plates a brass rim apart, "one of the glasses ... transparent, and the other ground": the light comes through a ground-glass diffuser from the room behind. | **Cited**, Britannica 1860 |
| B5 | The eye sits "as near as possible to the angular point" (the mirrors' meeting edge), the only place where symmetry is perfect and "the uniformity of the reflected light is the greatest". | **Cited**, Britannica 1860 |
| B6 | The view is a round eyepiece field holding the mandala; with two mirrors the mandala has 2n points, more "depending on the narrowness of the angle". | **Cited**, Brewster Society, "The Kaleidoscopic Image" |
| B7 | The mirror junction must be "of the finest possible kind and free from chips", or the image shows the flaw. Seam lines are faint but always present where copies meet. | **Cited**, Britannica 1860; seam visibility **Our reading** |
| B8 | The copies dim with each reflection: "each reflected ray is not so intense as its corresponding incident one", and polarisation adds to the loss. | **Cited**, Britannica 1860 |

**Two precedents for the gear-set angle** (not benchmarks, but they make the brief's central idea period-correct): Brewster's "Polyangular Kaleidoscopes", whose mirrors "move on their connecting edges as on a hinge ... by means of a screw" (**Cited**, Britannica 1860), illustrated as R. B. Bate's polyangular instrument in the 1819 treatise (**Cited**, Wikipedia figure caption); and a Duboscq two-mirror kaleidoscope of about 1875 at Vanderbilt whose mirrors "can be set at various angles by means of setting circles" (**Cited**, Kenyon). **Our reading:** the dash is a polyangular kaleidoscope whose screw is the gearbox, looking into a Bush-style cell. No better real target was found.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark, Bush parlour kaleidoscope on stand | https://collections-media.thehenryford.org/CollectionImages/_detail/photos/thf170263.jpg | [The Henry Ford](https://www.thehenryford.org/collections/explore/artifact/449488) |
| 2 | Same, second view | https://collections-media.thehenryford.org/CollectionImages/_detail/photos/thf170262.jpg | same |
| 3 | Same record, third image (content to confirm) | https://collections-media.thehenryford.org/CollectionImages/_detail/photos/thf170378.jpg | same |
| 4 | Bush instrument at Harvard | https://physics.kenyon.edu/EarlyApparatus/Optics/Kaleidoscope/Harvard14.jpg | [Kenyon](https://physics.kenyon.edu/EarlyApparatus/Optics/Kaleidoscope/Kaleidoscope.html) |
| 5 | Bush instrument without stand | https://physics.kenyon.edu/EarlyApparatus/Optics/Kaleidoscope/StMary21a.JPG | same |
| 6 | Duboscq two-mirror scope with setting circles | https://physics.kenyon.edu/EarlyApparatus/Optics/Kaleidoscope/Garland94a.JPG | same |
| 7 | Bate's polyangular kaleidoscope, 1819 figs 18 to 20 | https://upload.wikimedia.org/wikipedia/commons/e/e9/1819_brewster_-_treatise_on_the_kaleidoscope_fig_18-20.jpg | [Wikipedia](https://en.wikipedia.org/wiki/Kaleidoscope) |
| 8 | 1817 patent figs 4 and 5, positions of the reflectors | https://upload.wikimedia.org/wikipedia/commons/5/5c/1817_brewster_-_kaleidoscope_patent_fig_4-5.jpg | same |
| 9 | 1819 figs 33 to 36, polycentral patterns | https://upload.wikimedia.org/wikipedia/commons/7/7d/1819_brewster_-_treatise_on_the_kaleidoscope_fig_33-36.jpg | same |
| 10 | Views through kaleidoscope tubes (vignette, seams) | https://upload.wikimedia.org/wikipedia/commons/f/f4/Kaleidoscopes.jpg | same |
| 11 | Internal structure (mirrors, cell, eyepiece) | https://upload.wikimedia.org/wikipedia/commons/9/91/Kaleidoscope_construction.svg | same |
| 12 | A toy kaleidoscope tube | https://upload.wikimedia.org/wikipedia/commons/f/f9/Kaleidoscope_tube_1.jpg | same |
| 13 | Second-surface ghost (fig. 2) and metal reflectance curves (fig. 4) | page figures | [Edmund Optics](https://www.edmundoptics.com/knowledge-center/application-notes/optics/metallic-mirror-coatings/) |
| 14 | Bush-type scope: spoked cell wheel, leather barrel, brass eyepiece | page photos | [Lapada](https://lapada.org/art-and-antiques/mid-victorian-charles-bush-kaleidoscope-on-stand) |

Drive `references` folder: https://drive.google.com/drive/folders/1IPoBnzDUSJBR_SGWe4jt-JHpK5hiAINz (holds `SOURCES.md`; no image bytes saved, the PC fetches the URLs). Step 1 should also find one photograph taken through the eyepiece of a Bush scope (none was found with a direct URL today).

## 3. How the real thing behaves, with motion notes

A kaleidoscope has no engine, so the states below pair what the instrument does with what the brief's model does in that car state. Timings are **Computed** from section 4 unless marked.

| State | The real instrument | The dash's model | Motion note |
|---|---|---|---|
| Start-up | Raising the scope to a light: the field goes from black to lit through the ground glass (B4). | Backlight from 0 to the throttle level; mirrors open to the current gear's angle. | One fade, about 400 ms (**Our reading**); no chip motion until the stream moves. |
| Idle, parked | A dry cell "will come to a stationary image when at rest"; a liquid cell keeps "some floating of the image even after the chamber is at rest" (**Cited**, Brewster Society). | |a| ≈ 0: every chip hangs straight down and is still. | Still. Any leftover swing decays with the damping in 4.4 (2.6 s for the shortest chip at ζ = 0.3). |
| Cruise | The viewer turns the wheel slowly; pieces slide. | Small lateral g gives small swings at 0.50 to 0.83 Hz. | The figure breathes slowly; never faster than 1 Hz. |
| Pull to the limiter | (no analogue) | g_long rises: the arms foreshorten (4.3) and every chip speeds up a little. | Chips draw in toward their pivots under hard acceleration. |
| Limiter | (no analogue) | Only the ten lamps strobe; the arc holds `shift`. | The figure never flashes. |
| Gear change | Turning the screw of a polyangular scope: between the aliquot angles the image is "deficient" (angle too large) or "redundant, from a reduplication" (too small), then the "double images coalesce" (**Cited**, Britannica 1860). | θ goes from 180° ÷ n to 180° ÷ (n ± 1). | See section 7: the brief's 150 ms fade, or the true hinge. |
| Braking | (no analogue) | g_long negative: the same foreshortening as acceleration (the projection loses the sign). | Section 9, Q4 offers a depth cue for the sign. |
| Cornering, lateral G | Tilting the cell: pieces tumble, bubbles run up like a spirit level (B3). | Each chip leans to the outside of the corner by atan(a_lat ÷ g); short chips get there first. | The fan opens, overshoots by 37% at ζ = 0.3, and settles within 2.6 to 4.3 s. |
| Reverse, neutral | (no analogue) | Rules in section 6. | |
| Shut-down, stream stops | Lowering the scope: the field goes dark. | The app hides the dash. | Nothing to animate. |

## 4. The maths / physics

### 4.1 Images, sectors and the dihedral group
- Two mirrors at θ show 360° ÷ θ − 1 images about the meeting edge; the images lie on a circle about the projection of that edge (**Cited**, Britannica 1860, its figure 1 construction). Perfect symmetry needs θ an "even aliquot part of 180° or 360°, when the object is irregular" (**Cited**, same). With θ = 180° ÷ n there are 2n − 1 images and 2n sectors, the dihedral group D_n of order 2n (**Cited**, MathWorld).
- Brewster's patent names 18°, 20° and 22½° as the most pleasing angles (**Cited**, Wikipedia, citing the patent): n = 10, 9 and 8. The treatise's primary examples are 45°, 36° and 30° (**Cited**, same): n = 4, 5 and 6.
- Brewster's mirrors are 6 to 10 inches long, 1 to 1½ inches broad at the object end and about half that at the eye end (**Cited**, Britannica 1860).
- **Gear 1 is not a kaleidoscope.** θ = 180° is one flat mirror: one image and the direct view, a bilateral mirror figure (D_1, order 2). The catalog's "a mirror image in first" is right; the board should accept that first gear is the plainest figure.

### 4.2 Light lost per copy (Computed, then checked against the catalog)
In the cross-section unfolded about the edge, the mirror lines are the n lines through the centre at multiples of θ. A ray from the eye (in the direct sector 0) to sector m crosses min(m, 2n − m) of them, so that copy has met k = min(m, 2n − m) mirrors. **Computed** by brute force (counting sign changes of the segment against each line) for n = 1 to 10, it matches the formula every time. The count per n is: one copy at k = 0, two at each k from 1 to n − 1, and **one copy at k = n**, the sector opposite the direct view. That is Brewster's construction too: the last images P and Q of the two series "form a single image" when θ is an aliquot part (**Cited**, Britannica 1860). So the catalog's "a copy that has met k mirrors keeps R^k" is right, and the darkest copy keeps R^n.

| n (gear) | θ | copies | darkest R^n at R 0.92 | at R 0.86 (grazing bare Al, 4.3) | mean of all 2n copies at 0.92 | darkest chip at the 35% cap, R 0.92 |
|---|---|---|---|---|---|---|
| 1 | 180° | 2 | 0.920 | 0.860 | 0.960 | 32.2% |
| 2 | 90° | 4 | 0.846 | 0.740 | 0.922 | 29.6% |
| 3 | 60° | 6 | 0.779 | 0.636 | 0.885 | 27.3% |
| 4 | 45° | 8 | 0.716 | 0.547 | 0.851 | 25.1% |
| 5 | 36° | 10 | 0.659 | 0.470 | 0.818 | 23.1% |
| 6 | 30° | 12 | 0.606 | 0.405 | 0.787 | 21.2% |
| 7 | 25.71° | 14 | 0.558 | 0.348 | 0.758 | 19.5% |
| 8 | 22.5° | 16 | 0.513 | 0.299 | 0.730 | 18.0% |
| 9 | 20° | 18 | 0.472 | 0.257 | 0.704 | 16.5% |
| 10 | 18° | 20 | 0.434 | 0.221 | 0.679 | 15.2% |

The catalog row's "n = 6 gives 12 copies" and "0.92^10 = 0.434" **check**.

### 4.3 What R should be
- **Cited** (Edmund Optics, Table 1): protected aluminium Ravg > 85% over 400 to 700 nm (> 90% over 400 to 2000 nm); enhanced aluminium Ravg > 95% over 450 to 650 nm; protected silver Ravg > 98% over 450 to 800 nm. Edmund also notes that second-surface mirrors give ghost images and lower net reflectance, which is why first-surface mirrors are used (**Cited**).
- **Cited** (RefractiveIndex.INFO, Rakić 1995): aluminium at 587.6 nm has n = 1.1978, k = 7.0488. **Computed** (Fresnel for a metal): normal-incidence R = 0.912, which supports the catalog's 0.92 for a fresh aluminium film.
- **But a kaleidoscope works at grazing incidence.** Brewster asks for long mirrors so "the course of the rays will be more oblique ... and a larger portion of light will reach the eye" (**Cited**, Britannica 1860). **Computed:** with an 8 inch mirror 1.25 inch wide, a ray across the full width meets the mirror at 81° from the normal (85.5° at the narrow eye end). For bare aluminium there Rs = 0.986, Rp = 0.709 (Rp has its minimum, 0.7085, at 81.9°), unpolarised average 0.85 to 0.86. The dielectric overcoat of a protected coating changes these numbers; unconfirmed, step 1 may check a maker's angle curve.
- **Our reading:** keep R a single constant, as the brief does. 0.92 (an enhanced-aluminium value in the visible) gives the gentler falloff and keeps tenth gear's darkest copy at 43%; 0.86 is the more literal grazing value but leaves it at 22%, which under the 35% chip cap is only 7.7% of the gear's luminance. Recommend 0.92, with R exposed in `config.extra` (0.86 to 0.98, "protected silver" at the top). Polarisation between the two mirrors (their planes of incidence differ by θ) is not modelled; label the falloff MODEL.

### 4.4 The chips: damped pendulums in the felt force
- The model (catalog row): f = √(g_eff ÷ L) ÷ 2π, g_eff = √(g² + |a|²), |a| the horizontal acceleration vector clamped to 1 g; hang angle atan(a_lat ÷ g).
- **Our reading, and why the row is consistent:** read each chip as a spherical pendulum seen along the car's long axis (the eyepiece looks forward). It hangs along the felt gravity vector (a_lat, g, a_long) in g units. Small swings about that direction run at √(g_eff ÷ L) with the full |a| (the row's frequency). Projected on the view plane its angle is atan(a_lat ÷ g) (the row's hang angle) and its arm shortens by √(1 + a_lat²) ÷ √(1 + a_lat² + a_long²) (the brief's "how far each chip slides along its arm"). **Sign:** the chip swings to the outside of the corner, opposite the acceleration: with `g_lat` positive to the right, the chip hangs to the left.
- **Computed** (g = 9.80665 m/s²):

| L | rest | at 1 g | at 1.5 g (no clamp) | at 2 g (no clamp) |
|---|---|---|---|---|
| 0.25 m | 0.997 Hz | 1.185 Hz | 1.338 Hz | 1.491 Hz |
| 0.36 m | 0.831 Hz | 0.988 Hz | 1.115 Hz | 1.242 Hz |
| 1 m | 0.498 Hz | 0.593 Hz | 0.669 Hz | 0.745 Hz |

The row's 0.831, 0.498 and 0.988 Hz and its 45.00° at 1 g **check**. The speed-up factor at 1 g is 2^¼ = 1.1892. The shortest length that stays at or under 1 Hz at 1 g is √2 g ÷ (2π)² = **0.351 m**, so 0.36 m has a 2.5% margin, and the clamp matters: a high-downforce car pulling 2 g would take the 0.36 m chip to 1.24 Hz.
- Hang angles: 16.70° at 0.3 g, 26.57° at 0.5 g, 45.00° at 1 g. With the clamp on the vector, 0.707 g lateral plus 0.707 g longitudinal hangs at 35.26° with the arm at 0.866 L; 1 g pure longitudinal leaves the angle at 0° and the arm at 0.707 L.
- **Proposed lengths** (geometric from 0.36 to 1 m, eight chips): 0.360, 0.417, 0.482, 0.558, 0.645, 0.747, 0.864, 1.000 m; at rest 0.831, 0.772, 0.718, 0.667, 0.620, 0.577, 0.536, 0.498 Hz; at 1 g 0.988, 0.918, 0.854, 0.794, 0.738, 0.686, 0.638, 0.593 Hz. No two share a frequency, so the chips drift out of step and the figure never repeats exactly.
- **Damping (the brief gives none).** **Computed:** ζ = 0.2 gives 2% settling in 3.8 s (0.36 m) and 6.4 s (1 m), overshoot 53%, first peak at 0.61 and 1.02 s; ζ = 0.3 gives 2.6 and 4.3 s, overshoot 37%; ζ = 0.5 gives 1.5 and 2.6 s, overshoot 16%. The damped frequency is a little lower (0.792 Hz at rest for 0.36 m at ζ = 0.3). **Recommend ζ = 0.3** (unconfirmed; the motion review decides).
- **Integration:** the exact equation in the car frame is θ'' = −(g sin θ + a_lat cos θ) ÷ L′ − 2ζω θ′, with L′ the projected length. ω peaks at 6.2 rad/s, so a fixed 2 ms substep (semi-implicit Euler or RK4) is far inside stability; use a remainder accumulator so the tests are deterministic.
- **Stacked filters:** where chips overlap, transmittances multiply (Beer-Lambert, T = exp(−Σ A_i)). Build each chip's per-channel absorbance as A_c = −ln(max(c, 0.02)) from its palette colour c, so one chip shows the palette colour and two show the product. The 0.02 floor stops a pure palette colour (a zero channel) from giving infinite absorbance.

### 4.5 Values the unit tests can assert
2n copies for n = 1 to 10; copy depths k = min(m, 2n − m) with exactly one copy at k = n; darkest copy 0.92^n (0.434 at n = 10); f(0.36 m) = 0.831 Hz at rest and 0.988 Hz at 1 g, f(1 m) = 0.498 Hz; no chip above 1 Hz for any |a| (clamped); hang 45.00° at 1 g, to the outside of the corner; projected arm 0.707 L at 1 g longitudinal; the figure unchanged by a turn of 360° ÷ n and by the reflection across either mirror line.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Mirror angle, sector count | `gear` | verified | n = gear (1 to 10); θ = 180° ÷ n; R and N in section 6 |
| Gear numeral | `gear` | verified | `Gear::from_raw`: 0 is R, 1 to 10 forward, 11 and above N |
| Arc and the ten lamps | `rpm`, `idle_rpm`, `max_rpm`, `Signals::shift_rpm` | verified | arc fill (rpm − idle) ÷ (max − idle); shift mark at shift_rpm. `Signals` gives one shift rpm per car, not per gear as the brief says (section 9, Q6) |
| Chip hang angle | `g_lat` | verified | −atan(g_lat), smoothed already (τ 0.06 s) by `Signals` |
| Chip arm foreshortening | `g_long`, `g_lat` | verified | √(1 + a_lat²) ÷ √(1 + a_lat² + a_long²) |
| Chip swing frequency | `g_lat`, `g_long` | verified | g_eff = g √(1 + min(|a|, 1)²) |
| Backlight through the ground glass | `throttle` | verified | brightness, capped so no chip exceeds 35% of the gear's luminance |
| Speed | `speed` | verified | km/h or mph from `AppConfig` |
| Felt force number | `g_lat`, `g_long` | verified | √(g_lat² + g_long²) in g, one decimal, hysteresis 0.05 g |
| EV detection (section 6) | `num_cylinders` | **unverified** (not in AGENTS.md rule 1's list; corrected 2026-12-01) | use the fallback from verified fields only: drivetrain/`car_ordinal` plus gear never leaving 1 after 60 s above 20 km/h; `idle_rpm` is one of the three verified RPMs |
| Object cell turn (idea, below) | `orientation` yaw, or `Signals::yaw_rate` (`angular_velocity_y`) | **unverified** (neither is in rule 1's list; corrected 2026-12-01) | use the fallback from verified fields: heading rate ≈ g_lat × g ÷ v for v > 3 m/s |

**What the game cannot send.** Every readout above comes from verified fields. What the benchmark has and the telemetry cannot drive are the viewer's hands and the room:

- **The hand on the spoked wheel that turns the object cell (B1).** (a) **Recommended:** the object cell is fixed to the world, as if the scope were a compass: it turns against the car's heading change, so a roundabout turns the whole mandala once round, slowly, and a straight road leaves it still. Decoded yaw, offset confirmed at check C, with the heading-rate fallback above. (b) Steering (verified) turns the cell by up to ±15° at full lock through a slow spring.
- **The room light the viewer points the scope at (B4).** (a) **Recommended:** the brief's throttle backlight through a ground-glass disc. (b) Speed sets the colour temperature of that light, from a warm lamp at rest to cool daylight at speed, within the palette ramp (a MODEL tint, never a hue for data).
- **The liquid ampoules with their bubbles (B2, B3).** (a) **Recommended:** two of the eight chips are Bush ampoules: a bubble in each rides up toward the inside of the corner, opposite the chips, as a spirit level does (buoyancy against the felt gravity), and keeps drifting after the corner ends at a heavier damping. (b) Two immiscible liquids in one ampoule whose interface tilts with the felt force (the patent's own idea).
- **Bush's colour-wheel backdrop** (one of his patents, **Cited**, Brewster Society). Replacement: none needed; the arc owns the revs, and a turning colour wheel would add motion at idle.

## 6. Edge cases

- **Neutral.** The brief uses one flat mirror (n = 1), so N looks like first gear. **Alternative (recommended for the board):** neutral takes the mirrors out: the bare object cell seen once, no copies, which says "nothing engaged" without a numeral. Debounce gear changes by 80 ms so a shift passing through N does not open the mirrors (step 1 checks whether FH6 reports N mid-shift).
- **Reverse.** n = 1 per the brief; optionally the single mirror lies horizontal instead of vertical, so R is a top-bottom mirror figure and N is unmirrored. Only shape tells them apart, so the numeral must still carry R.
- **Gear above 10.** `Gear::from_raw` already maps 11 and up to N. Clamp n to 10 in any case (perf cap: 20 copies of eight chips, as the brief budgets).
- **EVs (one gear) and single-speed cars.** n would stay 1 forever. Recommend a virtual gear: 10 speed bands of the car's learned top speed (stored per `car_ordinal`), with 3% hysteresis, labelled MODEL; until learned, n = 6. Alternative: a fixed n = 6.
- **Few-gear classics (4 or 5 speed)** never reach Brewster's 18° to 22½°. Fine: the figure is honest to the gearbox.
- **Max rpm 0 or tiny; idle near max:** the arc uses `Signals`' floored divisors; the figure does not use rpm, so it is unaffected.
- **12,000+ rpm engines and diesels at 4,500:** the arc scales to the car; the figure is the same.
- **Limiter bounce of about 50 rpm a frame:** lamps use the shared hysteresis; nothing in the figure reads rpm.
- **Spikes, crashes, huge G:** clamp |a| to 1 g before both the frequency and the hang angle; reset a non-finite chip state to rest.
- **Airborne:** accelerations near zero, chips relax to hanging straight; nothing special.
- **Stale or paused stream:** the app hides the dash; cap Δt at 0.1 s on return.
- **Palette extremes and random palettes:** chip absorbances from primary, secondary and accent with the 0.02 floor (4.4); the core stays true black; red stays reserved.
- **Font swap:** the numeral sits in the Ø190 core; size by cap height, centred, so a wider font stays inside.
- **Cockpit only:** no hood view is listed.
- **Reduced flash:** only the lamps change (2 Hz breath); the gear-change morph is already a slow fade.
- **Colour only and colour vision:** the sector count (2n) carries the gear without colour; the lamps and the arc carry the revs.

## 7. Signature moments

**Limiter / shift strobe** (only the shift strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode):
- **L1 (recommended, the brief's):** the ten lamps strobe; the arc holds a steady `shift`; the figure keeps swinging under its 35% cap.
- **L2:** as L1, and the seam lines (B7) take a steady `shift` tint at the limiter, thin and unlit otherwise, so the mirrors themselves say "shift" without any flash.

**Gear change:**
- **G1 (the brief's):** the old figure fades out over 150 ms while the new one opens with two more sectors, or two fewer.
- **G2 (recommended), the true hinge:** the mirror angle eases over about 250 ms from 180° ÷ n to 180° ÷ (n ± 1), as a polyangular scope's screw does. In between, the angle is not an aliquot part, so the two series of images overlap ("redundant") or leave a gap ("deficient") at the far sector, and then "coalesce and form one image perfectly symmetrical" (**Cited**, Britannica 1860). It is continuous, so it cannot flicker; draw the copies from both sides out to 180° and cross-fade where they overlap. It is the one moment only a real kaleidoscope can show.
- **G3:** the object cell turns by half a sector (90° ÷ n) on each change, as if the viewer had turned the wheel, while G1 fades. Cheapest, least physical.

## 8. What it needs from the 4K library

From the PR #18 branch (`kits.rs`, `PREBUILD.md`, `assets/clusters/kaleidoscope_mirror/prebuild/manifest.json`):
- Sprite `eyepiece_ring_380` (Blender, Cycles 256, 396 px at 1:1, 792 px master; keys `_0` rest at −135°, `_1` and `_2` swing at −160° and −110°): the knurled black-chrome eyepiece ring round the Ø380 figure, 10 px wide, 4 px knurl pitch proposed. Satisfies the bespoke Blender rule.
- Computed `chip_glass_inclusions` (SeedGlass, seed 510001, 4096² master: seed bubbles in 40% of 110 px cells, radius 7 to 20 px, faint striae): the grain inside the chips. At runtime the chips are small (below), so it must be downsized by about 8 to 16 times; the bubbles then fall to about 1 px, so step 1 checks it still reads.

Shared parts: PREBUILD.md lists this dash among those reusing the `liquid_glass` studio plate (seed 77203) as "the dim studio the mirrors reflect". `jewel_lamp_28_off` and `_on` from the `hakosuka_s20` kit fit the ten lamps on 760 × 28 (made for 740 × 28; only the pitch differs). Exo 2 and Barlow Semi Condensed are in `assets/fonts/`, so the MSDF atlases are a pipeline run, not a gap.

**Chip size, Computed:** the wedge outside the Ø190 core runs from r 95 to 190 px; in tenth gear it is 30 px wide at the core and 60 px at the rim (149 to 299 px in second). Chips must be about 20 to 50 px to fit tenth gear.

LIBRARY GAP: the eight cut-glass chips (the brief's Blender asset), each about 20 to 50 px at runtime and 256 px master, bevelled, baked to normal and thickness maps, in three shapes (rod, faceted lozenge, round bead) so the copies read as loose glass; the kit has the inclusion map but no chip geometry (Blender, hero library).
LIBRARY GAP: two Bush-style liquid ampoules, about 50 × 18 px runtime, 256 px master, clear sealed glass with a meniscus and one air bubble as a separate sprite so the dash can move it (section 5 idea); optional if the board drops the ampoule idea (Blender, hero library).
LIBRARY GAP: the ground-glass diffuser disc behind the object cell (B4), 4096² seamless, fine frosted grain at no more than 3% luminance modulation, lit from behind; a true bespoke ComfyUI asset for this dash, since the reused studio plate is shared (ComfyUI SDXL).

## 9. Departures and open questions for the board

1. **Neutral and reverse** (section 6): the brief's n = 1 for both, or the recommended "no mirrors" neutral and a horizontal mirror for reverse.
2. **EVs and single-speed cars:** a virtual gear from 10 learned speed bands (MODEL), or a fixed n = 6.
3. **R** (4.3): 0.92 recommended, with a `config.extra` range; 0.86 is the literal grazing value for bare aluminium.
4. **Braking against accelerating:** the projection loses the sign of g_long. Option: chips grow up to 4% when they swing toward the eye (braking) and shrink when they swing away, a perspective cue.
5. **Where the direct wedge sits.** The brightest copy is the direct view; the darkest is opposite it. Direct wedge at 12 o'clock under the lamps, or at 6 o'clock so the dimmest copy sits under the lamps and does not compete with them (recommended: 6 o'clock, symmetric about the vertical so the figure stays upright).
6. **One shift rpm:** `Signals` has a single shift rpm per car, not the brief's per-gear thresholds; use it, or learn a per-gear table live.
7. **Chip pivots and the narrow wedge:** in tenth gear a chip hanging at 45° on a long arm leaves the 18° window entirely. Recommend pivots on the wedge's bisector with short drawn arms (20 to 40 px), so at 1 g a chip moves 14 to 28 px sideways and crosses a mirror line, where it meets its own reflection (the most recognisable kaleidoscope moment). The model length L (0.36 to 1 m) sets only the frequency, not the drawn arm.
8. **The gear core hides the centre.** In a real two-mirror scope the copies converge at the centre; here the Ø190 true-black core covers it, so the figure is an annulus. That is the brief's legibility rule and is kept; the seams should still run to the core's edge.
9. **Damping ζ = 0.3** (4.4) is a proposal; a "dry cell" (ζ 0.3) and an "oil cell" (ζ about 1.2, overdamped, slow glide, after the Brewster Society's liquid cells) could be a user option.
10. **The module's `spec.md` is stale:** it gives chip lengths of 0.25 to 1 m "between 1 Hz and 0.5 Hz" and "8% per bounce". The catalog's 0.36 m is correct (0.25 m swings at 0.997 Hz at rest and 1.185 Hz at 1 g, breaking the 1 Hz rule); the catalog wins, and the copy should be refreshed.
11. **Tell it apart.** `VisionPetals` is a rosette of overlapping glass circles, one per gear; this is mirror copies of loose chips, 2n sectors, with straight seams and a polygonal edge. `LorenzButterfly` is one open 3D curve with two holes; `HarmonographDrive` is one damped ink line on a card. This is the only sibling made of mirror copies, and the only one whose symmetry order is the gear. `HyperbolicTiles` and the polycentral patterns (1819 figs 33 to 36) tile to the rim; this figure stops at one centre. Thumbnail test: count the points.
12. **What a user can change** without losing the model: chip colours (palette primary, secondary, accent), mirror metal (R from 0.86 to 0.98, `config.extra`), damping (dry or oil cell, `config.extra`), the backlight's maximum (`config.extra`, capped at the 35% rule), the cell turn on or off.

## 10. Sources

Benchmark and history
- The Henry Ford, "C. G. Bush Kaleidoscope, 1874-1900": https://www.thehenryford.org/collections/explore/artifact/449488
- M. T. Boll, "Charles G. Bush", Brewster Kaleidoscope Society: https://brewstersociety.com/kaleidoscope-university/charles-g-bush/
- Brewster Kaleidoscope Society, "The Kaleidoscopic Image": https://brewstersociety.com/kaleidoscope-university/kaleidoscopic-image/
- US Patent 143,271, "Improvement in Objects for Kaleidoscopes" (1873): https://patents.google.com/patent/US143271
- Kenyon College, Early Apparatus, "Kaleidoscope": https://physics.kenyon.edu/EarlyApparatus/Optics/Kaleidoscope/Kaleidoscope.html
- Lapada, "Mid Victorian Charles Bush Kaleidoscope on Stand": https://lapada.org/art-and-antiques/mid-victorian-charles-bush-kaleidoscope-on-stand
- Wikipedia, "Kaleidoscope" (patent of 10 July 1817, patent angles, Bate's polyangular figure): https://en.wikipedia.org/wiki/Kaleidoscope

Optics and maths
- Encyclopaedia Britannica, 8th ed. (1860), "Kaleidoscope": https://jimclifford.ca/early_encyclopedia_britannica/articles/1860/eb_8th_1860_009705.html
- D. Brewster, The Kaleidoscope: Its History, Theory and Construction, 3rd ed. (1870): https://www.gutenberg.org/ebooks/74417 (down for maintenance on 2026-11-28; step 1 reads the original passages on light loss and the polyangular scope)
- D. Brewster, A Treatise on the Kaleidoscope (1819), scan: https://archive.org/details/b29295440
- MathWorld, "Dihedral Group": https://mathworld.wolfram.com/DihedralGroup.html
- Edmund Optics, "Metallic Mirror Coatings": https://www.edmundoptics.com/knowledge-center/application-notes/optics/metallic-mirror-coatings/
- A. D. Rakić, Appl. Opt. 34, 4755 (1995), via RefractiveIndex.INFO: https://refractiveindex.info/?shelf=main&book=Al&page=Rakic

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row), `crates/fh6-kit/src/cluster.rs` (`Signals`, `Gear::from_raw`), `crates/fh6-core/src/telemetry.rs`, `docs/TELEMETRY_USAGE_MATRIX.md`, `docs/design/families/fluid-generative.md`, PR #18 branch `PREBUILD.md`, `kits.rs` and this dash's prebuild manifest; sibling notes `lorenz_butterfly/RESEARCH.md` and `harmonograph_drive/RESEARCH.md`.

## Research-ahead check (orch-abstract, 2026-12-01)

Done by the orch-abstract research-ahead agent before the build thread starts, following `D:\FH6\orchestrators\abstract\RESEARCH_AGENT_BRIEF.md`. Labels as above: **Cited** (read from the source on 2026-12-01), **Computed** (arithmetic shown), **Our reading**. Findings and yes/no only.

### What changed and why

1. **Bush's instrument is a two-mirror kaleidoscope.** **Cited**, US 151,005 (C. G. Bush of Boston, 19 May 1874, filed 20 Dec 1873; read on the scanned text page):
   - the prism has only two reflecting sides, and its third, upper side is wood;
   - Bush argues that a third mirror makes the figure faint and confused;
   - the same patent covers the rotating object box (one ground glass and one clear) and the "parti-coloured reflector card" on a rod behind the instrument, which is the colour-wheel backdrop of §5.

   **Our reading:** the benchmark draws exactly this dash's figure, two mirrors, D_n, 2n sectors, a lower angle with the eye at its point. §1 is strengthened, not changed.
2. **The dates on the Bush scopes.**
   - **Cited**, US 156,875: the take-apart stand is dated 17 Nov 1874, which is the date stamped on The Henry Ford's leg.
   - **Cited**, The Henry Ford: object 30.1442.44 (THF170263), maker Charles Gustavus Bush (1825–1900), 12.25 × 11 × 9.5 in. The page gives no image licence beyond "From the Collections of The Henry Ford".
   - Kenyon's page spells the maker "G. G. Bush" and gives a patent of 11 Nov 1873. **Cited**, Historic New England: that date is reissue No. 5,649 of the ampoule patent, not the stand.
3. **B3 corrected** (in the table above). US 143,271 claims a sealed vessel with two immiscible liquids of different density, the second liquid taking the place of a spirit level's air bubble. The air bubbles are the Brewster Society's description of the shipped pieces. §5's ampoule idea (a) is still period-correct through the Society; idea (b) is the patent's own.
4. **Brewster's treatise, read at last** (archive.org scan of the 1819 *Treatise*; Gutenberg answered 503 again).
   - **Checks:**
     - the eye sits at the mirrors' junction, in the plane of both (B5 and the brief's eyepiece);
     - for irregular objects only an even aliquot part of the circle gives a symmetric picture (§4.1);
     - the sectors formed by the most reflections are the darkest (§4.2's R^k, qualitatively);
     - the object plate is one transparent and one ground glass a brass rim apart (B4).
   - **New, Cited:** Bate's polyangular instrument has a graduated ring with an index, engraved with the convenient even aliquot parts; setting the index to 12 gives 30°. That is the exact period precedent for "the gear is the index" and is used in the layout below.
   - **Correction 1 (reflector length):** the treatise asks for reflectors of 4 or 5 to 10 or 12 inches, about an inch broad for six inches. The 6 to 10 inches in §4.1 is Britannica 1860's figure. Both are now cited; the §4.3 grazing-angle numbers used 8 in × 1.25 in, which lies inside both.
   - **Correction 2 (pleasing angles):** the treatise names 45°, 36° and 30° and, for small metal instruments, not less than 36° or 45°. It does **not** name 18°, 20° and 22½°. Those three rest only on Wikipedia's account of the 1817 patent (British patent No. 4136, 10 July 1817), whose text was not read. The brief's sentence stays **Cited (secondary)**.
   - **Correction 3 (dates):** Britannica 1860 and the treatise give 1814 for the first idea; Wikipedia adds an improved form in February 1815. The brief's "1814 to 1816" should read "1814, improved 1815, patented 10 July 1817".
5. **Metal against glass.** **Cited**, Britannica 1860: polarisation adds to the loss, which is why metal mirrors were preferred. **Cited**, treatise: Bouguer's figure is about 25 rays in 1000 reflected from plate glass at normal incidence, and a back-silvered glass image is offset by the glass thickness. §4.3's first-surface choice stands.
6. **Aluminium re-derived.** **Cited**, RefractiveIndex.INFO database file (Rakić 1995, CC0): n = 1.0728, k = 6.7839 at 563.57 nm and n = 1.3660, k = 7.4052 at 619.93 nm. **Computed:**
   - Linear interpolation at 587.6 nm uses t = (587.6 − 563.57) ÷ 56.36 = 0.4264. Then n = 1.0728 + 0.4264 × 0.2932 = 1.1978 and k = 6.7839 + 0.4264 × 0.6213 = 7.0488, as §4.3 says.
   - Normal R = ((n − 1)² + k²) ÷ ((n + 1)² + k²) = (0.0391 + 49.686) ÷ (4.8303 + 49.686) = 49.725 ÷ 54.516 = **0.912**.
   - At 81.1°, Rs = 0.986, Rp = 0.710 and the mean is 0.848. At 85.5°, Rs = 0.993, Rp = 0.747 and the mean is 0.870. Rp has its minimum, 0.7085, at 81.9°. All of these check.
   - The ray angles are atan(8 ÷ 1.25) = 81.12° and atan(8 ÷ 0.625) = 85.53°.
   - The Edmund Optics page answered 403 today, so its Table 1 stays as cited on 2026-11-28.
7. **Formula values re-computed** (g = 9.80665 m/s²; all match §4 and the catalog row):
   - **Copies:** 2n copies for n = 1 to 10. The brute-force depth list min(m, 2n − m) has exactly one copy at k = n for every n.
   - **Darkest copy:** 0.92^6 = 0.6064 and 0.92^10 = 0.4344. At R 0.86, 0.86^10 = 0.2213. At the 35% cap, tenth gear's darkest chip is 35% × 0.4344 = 15.2% of the gear.
   - **Swing frequency of the 0.36 m chip:** √(9.80665 ÷ 0.36) = √27.241 = 5.2193 rad/s, so f = 5.2193 ÷ 2π = **0.8307 Hz**. At 1 g the factor (1 + 1²)^¼ = 2^¼ = 1.18921 gives **0.9878 Hz**.
   - **Other chip lengths:** 1 m gives 3.1316 ÷ 2π = **0.4984 Hz**. The stale 0.25 m gives 0.9968 Hz at rest and 1.1854 Hz at 1 g.
   - **Shortest chip under 1 Hz at 1 g:** L = √2 · g ÷ (2π)² = 13.8686 ÷ 39.4784 = **0.3513 m**.
   - **Hang angles:** atan(1) = **45.00°**, atan(0.5) = 26.57°, atan(0.3) = 16.70°. The clamped diagonal (0.707 g each way) hangs at 35.26° with the arm at √1.5 ÷ √2 = 0.866 L.
   - **Proposed lengths:** ratio (1 ÷ 0.36)^(1/7) = 1.1570, giving 0.360, 0.417, 0.482, 0.558, 0.645, 0.747, 0.864 and 1.000 m. At rest they swing at 0.831 … 0.498 Hz and at 1 g at 0.988 … 0.593 Hz.
   - **Damping at ζ 0.3:**
     - overshoot exp(−πζ ÷ √(1 − ζ²)) = exp(−0.9425 ÷ 0.9539) = exp(−0.9880) = 0.372;
     - 2% settling −ln(0.02 · 0.9539) ÷ (ζω) = 3.9591 ÷ 1.5658 = **2.53 s** for 0.36 m and 3.9591 ÷ 0.9395 = **4.21 s** for 1 m;
     - damped frequency 0.8307 × 0.9539 = 0.792 Hz.
   - **Integration step:** the fastest ω, at 1 g on the 0.36 m chip, is √(9.80665 × 1.41421 ÷ 0.36) = 6.207 rad/s, so ω·Δt = 0.0124 at a 2 ms substep.
8. **Telemetry fields (AGENTS.md rule 1), corrected in §5 above.**
   - **Unverified:** `num_cylinders`, and `orientation` yaw or `Signals::yaw_rate` (from `angular_velocity_y`). Both now use only fallbacks from verified fields.
   - **Verified:**
     - `car_ordinal` (the learned top speed per car, §6) and steer (§5 option b);
     - `g_lat` and `g_long`, from acceleration and smoothed at τ 0.06 s in `crates/fh6-kit/src/cluster.rs`;
     - gear, through `Gear::from_raw` (0 is R, 1 to 10 forward, anything else N).
   - **One shift rpm:** `Signals::shift_rpm` is a single value, max_rpm × the tokens' shift % (default 0.97, clamped 0.5 to 1.0, `cluster.rs` line 292), not per gear (Q6 stands).
9. **New references** (D:\FH6\dashes\kaleidoscope_mirror\research\references\, with SOURCES.md and sha256):
   - **Lapada:** twelve photos. Ref 05 shows the cell end: a ground-glass disc in a brass rim, the spoked wheel, and the pieces as shadows through the frosting (B1, B4). Ref 07 shows the eye end: a small brass eyepiece with a black cup, set off the barrel's centre. **Our reading:** the eyepiece sits off centre because the eye belongs at the mirrors' angular point, not on the tube's axis.
   - **Patent scans:** US 151,005, 143,271 and 156,875.
   - **Not fetched:** row 11's SVG (Wikimedia error page twice) and row 13's figures (403).
   - Still no photo taken through a Bush eyepiece.

### 5-golden benchmark inspection (DESIGN_BAR §1; goldens read at 1:1)

- **LiquidGlass** (`LiquidGlass_02_mid_cruise.png`): match its true-black separation and its single bright hero (the gear inside a dark lens with a clear gap round it). Our core must be as black as its lens interior, and no chip may approach the gear's brightness (the 35% cap). Beat it on material: our chips are cut glass with real absorption, not one glass object repeated.
- **PorscheAnalog** (`PorscheAnalog_02_mid_cruise.png`): match its hardware depth on the eyepiece ring (knurl, specular, bevel) and the way its tach numerals sit outside a lit arc. TJX rejected this dash as "amater hour" on 2026-12-01, so it is a floor for depth, not a target. Do not copy its five-dial row: ours is one instrument.
- **BoschDdu** (`BoschDdu_03_redline_strobe.png`): match its shift-light behaviour. Its lamps are a single crown row that fills outside-in, and only the lamps strobe; the big centre tach keeps reading. Beat it on calm: our figure keeps swinging, never flashes at the limiter (L1), and nothing else on screen changes colour except the arc's steady `shift` hold.
- **Gt7HoodPro** (`Gt7HoodPro_hood_04_drift_braking.png`): match its dark-until-alert discipline and its numerals' black keylines with no boxes. Our speed sits in the black core with no pad, so it needs the same keyline against the figure behind the core edge. Cockpit only, so the hood view is not judged.
- **RetroCyber** (`RetroCyber_03_redline_strobe.png`): match its period authenticity. Its VFD reads as real hardware, and ours must read as a real Bush or Bate instrument (knurled eyepiece, graduated index ring, ground-glass light), not as a generic mirror shader. Beat it on lit area: chips are small and sparse, far below its phosphor area.

### Kit & Prebuild Reuse Gate (read-only, pre-Penpot)

- `KPR1`: yes. `assets/clusters/kaleidoscope_mirror/prebuild/manifest.json` lists two items:
  - Sprite `eyepiece_ring_380`: Blender, 396 px at 1:1, keys `_0` to `_2`, and all three runtime PNGs are present.
  - Computed `chip_glass_inclusions`: seed 510001, a 4096² master, with no runtime file yet.

  `PREBUILD.md` #51 matches. Drive masters are mirrored at `D:\FH6\dashes\kaleidoscope_mirror\masters\google-drive\` (`prebuild/`, `hero_prebuild_kaleidoscope_mirror_eyepiece_ring_380/` beauty and emission passes, and `comfyui/hero_chip_glass_inclusions_seam_00001_.png`).
- `KPR2`: yes. Kit primitives map as follows:
  - **Mirror copies:** `Painter::save`/`restore` with `Affine::rotate_about` and `Affine::scale_xy(-1, 1)` (`crates/fh6-kit/src/math.rs`). Each copy is the wedge's chips under one D_n element, all instanced (`painter.rs` merges same-blend draws).
  - **Stacked filters:** `BlendMode::Multiply` (`paint.rs`), with per-copy R^k as opacity.
  - **Chips:** `Shape::Polygon` (`sd_polygon`) or `Piece` from `shape.rs`.
  - **Chip glass:** `paint.rs` `ImagePaint` with the inclusion map, or `OpticalGlass` only if the board wants refraction. The Abstract rule bars frost; the chips are coloured cut glass, so `OpticalGlass` absorption is the honest route.
  - **Seams:** `Shape::Polyline`.
  - **Rpm arc:** see `TachArc` (KPR3).
  - **Springs and limiter:** `anim.rs` `Spring` / `Tween` for the hinge (G2), `Hysteresis` for the force number, `Strobe` / `StrobeClock` for the lamps.
  - **Chip colours:** `color.rs` `Oklch` ramps from palette primary, secondary and accent.
  - **Brand logo:** `logo.rs` `CarLogo`.
  - **Not used:** `fluid.rs` and `particles.rs`; the figure is the closed-form mirror group plus ODE pendulums.
- `KPR2` gap: yes, a finding. `Painter::clip` takes a rounded **rect** only (`painter.rs` line 263); there is no wedge or polygon clip. A chip that crosses a mirror line must be cut to the wedge on the CPU (Sutherland–Hodgman against two half-planes, dash-local, at most 8 chips × 20 copies) or kept inside the wedge by its pivot. That choice is dash-local, not shared code.
- `KPR2` open: SDF shapes under a mirrored (negative-determinant) `Affine` have not been verified to keep winding and anti-aliasing. The build thread tests one reflected polygon before relying on it.
- `KPR3`: yes. From `common/`:
  - `tach.rs` `TachArc` (`with_sweep` for the 270° U, `with_limiter_cue`, `draw_numerals`);
  - `shift.rs` `draw_pod` / `PodShape` / `LimiterCue` for ten lamps placed on an arc;
  - `hero_gear.rs` `HeroGear` and `speed.rs` `TabularSpeed` inside the core;
  - `gball.rs` `felt_force` for the clamped force vector and the number;
  - `label.rs` `micro_label` and `logo_zone`;
  - `housing.rs` (decide `has_housing`; Our reading: no slab, the eyepiece ring is the housing) and `review.rs` (`STATES`, `sequence_frame`).
  - The Hakosuka `jewel_lamp_28_on` / `_off` sprites are on `main`, made for 28 px; ours are 22 px, so either scale them down or draw the pods.
- `KPR3` gap: no. `common/` has no dihedral-copy or pendulum helper. Both are dash-local maths in `kaleidoscope_mirror/`, so no shared change is needed.
- `KPR4`: NOT ASSESSED (no recipe yet). The `hero/` library (`mat.rs`, `part.rs`, `geom.rs`, `rig.rs`, `sdxl.rs`, `texture.rs`) is present. The brief's Blender chips and the ground-glass disc are the §8 LIBRARY GAPs. The `liquid_glass` studio plate (`assets/clusters/liquid_glass/studio_env.png`) is the shared "dim studio".
- `KPR5`: yes, with one departure to record. The layout below draws the field at Ø420, not Ø380, so `eyepiece_ring_380` would have to be scaled 1.11× (soft) or re-rendered at about 436 px from the same hero recipe. The other option is to keep Ø380 and shrink the annulus to 65 px. Dash-local maths only; no new optical effect, so `docs/specs/optics.md` is untouched.
- `KPR8`: partly. `eyepiece_ring_380_0.png` was viewed at 1:1: a dark knurled ring with a clean outer edge, the knurl visible along the right and bottom, and no fringe seen against the viewer's white. The chip inclusion master and the ComfyUI seam tile were not viewed at 1:1 here (the build thread does that). §8 already notes the inclusions fall to about 1 px after downsizing.
- `KPR9`: NOT ASSESSED (no SDXL job yet). A ComfyUI seam tile exists on the Drive; its prompt is checked at the asset step.
- `KPR6`, `KPR7`: NOT ASSESSED (closing review).

### Layout that is not the shared skeleton

The audit's shared skeleton is a centred object, gear and speed as bare text either side, a bead row above and a wordmark below. The brief's starting layout is that skeleton: a straight lamp row at y −300, speed and force at ±390, and the figure in the middle. **Our reading, after Bate's index ring and Bush's eyepiece:** the whole dash is **one round instrument, and every reading lives in it or on its rim**. There is no text on either side and no row above.

All positions are local (4K px at scale 1, anchor (1920, 1835), y down) with the absolute value in brackets. The cockpit envelope is x −720…+720, y −320…+240.

- **The instrument centre** is O = (0, −45) [(1920, 1790)].
- **The core is the mirrors' angular point** (Brewster's and Bush's eye position): true black, Ø250 (R 125).
  - **Gear:** Exo 2 800, cap 130, centred at (0, −75) [(1920, 1760)], spanning y −140…−10 [1695…1825]. **Computed:** at its top, 95 px above O, the core's chord is 2√(125² − 95²) = 162 px, enough for "10" at about 156 px.
  - **Speed:** tabular, Exo 2 300, cap 50, under the gear, from top +10 to baseline +60 [1845…1895], a 20 px gap. **Computed:** at its baseline, 105 px below O, the chord is 2√(125² − 105²) = 136 px against about 93 px for three digits.
  - The gear and the speed are read where the figure converges, so the figure frames them instead of standing between them.
- **The figure** is the annulus from R 125 to R 210 (field Ø420): the 2n mirror copies of the wedge. Its sector count is the gear, readable without the numeral.
  - **Computed** wedge widths, inner to outer: tenth gear 125π ÷ 10 = 39.3 to 66.0 px; sixth gear 65.4 to 110 px; second gear 196 to 330 px.
  - The direct (brightest) wedge sits at 6 o'clock and the darkest copy at 12, under the lamps (Q5).
  - The chips' common lean is the felt lateral force, and their foreshortening is the longitudinal force; throttle is the light behind them.
- **The eyepiece ring** runs from R 210 to R 220, knurled black metal (rank 5).
- **The revs: Bate's graduated index ring as a U.** It is a lit arc of R 234, 10 px thick, 276° long, from 138° (upper left, angles anticlockwise from 3 o'clock with up positive) down the left, across the bottom and up the right to 42° (upper right). It is lit from the left and fills in that direction. The shift mark sits near its right end, and at the shift point it holds a steady `shift` colour.
  - Its ends are at about (−174, −202) [(1746, 1633)] and (+174, −202) [(2094, 1633)].
  - Barlow Semi Condensed numerals stand outside it at R 262, but not in the bottom 60°.
  - **Computed:** the arc's lowest edge is at −45 + 234 + 5 = +194 [2029]. A numeral at R 262 at 6 o'clock would reach +228, which is too near the +240 envelope, so the bottom 60° is left for the force number.
- **The shift lights close the ring.** Ten lamps, Ø22, sit on R 250 across the crown from 50° to 130°, at 8.89° steps (pitch 250 × 0.1551 = 38.8 px). They fill outside-in, from the two ends of the U toward 12 o'clock, so the revs run round the figure and the lamps finish the circle.
  - **Computed:** the outer lamps are at (±160.7, −236.5) [(2080.7 / 1759.3, 1598.5)]. The two inner lamps (85.6° and 94.4°) are at (±19.4, −294.3) [(1939.4 / 1900.6, 1540.7)], with their top edge at −305.3, 14.7 px inside the envelope.
  - Only the lamps strobe on the limiter.
- **The felt force** is a small tabular number (cap 26, one decimal, `g`) at 6 o'clock, centred at (0, +222) [(1920, 2057)], just below the arc in the 60° the numerals leave free (15 px from the arc edge at +194), under the direct wedge whose chips show the same force.
- **Logo and label:** `logo_zone` at (+430, +170) [(2350, 2005)], small and dim. There is no wordmark under the figure.
- **Scrim fit:** the whole instrument lies within x ±262 and y −305…+235. Against the core half-width (592 at local −320, 640 at −75, 541 at +240, `crates/fh6-core/src/fit.rs` test values), it stays at least 279 px inside at every height.

How this differs from each Abstract sibling (from their briefs in `CATALOG.md` and SuminagashiMarble's check):

- **VisionPetals**: a glass flower round a core, a straight bead row at −296, and speed and G-dot at ±370. Ours has no row and nothing at the sides, and it is mirror copies of loose chips with straight seams.
- **LiquidMorph**: three drops in a row, a straight drop strip at −292, and a channel at +170. Ours is one round body with the lamps on its crown.
- **LorenzButterfly**: two trails on a parabola tach in the x–z plane, with a lamp row at −296. Ours is closed, round and dihedral, with the tach a U round the figure.
- **SuminagashiMarble**: an off-centre source at (−300, 0) with lamps on its lip, speed and force stacked downstream on the right, and a lower rim bar. Ours is centred and closed, with speed inside the core, force at 6 o'clock and the revs round the figure.
- **GoldenAngle**: a wide ellipse of beads, a lamp row, and pads at ±330. Ours is compact (Ø about 520), with no pads.
- **HopfFibration**: the gear above the figure at (0, −180), speed and force at ±260, and an arc on the lower half. Ours has the gear inside the figure and the arc running up both sides into the lamps.
- **HyperbolicTiles**: two discs at ±430 with the gear and speed between them. Ours has one disc with the gear and speed inside it.
- **FaradayMandala**: a Ø760 dish with lamps in a straight row above it and speed below it. Ours is Ø about 520, with lamps on an arc and speed inside.

The tells at thumbnail size are one compact round object with black on both sides, a star of 2n straight seams (count the points), and a ring that is lit up the sides and closed by lamps at the top.

### Open questions (97% rule: list, never guess)

1. **Speed at cap 50 inside the core**, against the brief's cap 90 at the side. Is that legible enough for rank 2 in cockpit view `[3]`? The HMI lead decides at the direction check. The fallback is to keep the U and lamps and move speed to 6 o'clock below the ring at cap 70, which needs the instrument centre about 45 px higher and the lamps on a smaller radius (not computed here).
2. **Field Ø420 against the prebuilt Ø380 ring** (KPR5): re-render the ring at about 436 px, or keep Ø380 and accept a 65 px annulus (tenth-gear wedge 39 to 60 px).
3. **A U tach that fills anticlockwise down the left side** is unusual. Is it read correctly at a glance? The alternative is two mirrored half-arcs filling from 6 o'clock up both sides, which is symmetric and matches the outside-in lamps.
4. **Mirrored `Affine` with the SDF shapes** (KPR2 open): untested.
5. **The patent angles 18°, 20° and 22½°** are not in the 1819 treatise. Only Wikipedia's account of the 1817 patent gives them; the patent text itself is unread.
6. **"Metallic images become almost invisible near grazing incidence."** A machine summary of the treatise reported this, which conflicts with metal's high Rs at grazing (§4.3). The passage was not read in the original; the build thread re-reads it before using it.
7. **Kenyon's "G. G. Bush"** is taken as a typo for C. G. Bush (the patents and The Henry Ford agree on Charles G. Bush). Unconfirmed with Kenyon.
8. The open questions of §9 (neutral and reverse, EVs, R, the brake cue, the direct wedge's position, one shift rpm, chip pivots, damping) are unchanged. Q5 is answered as 6 o'clock by the layout above, pending the board.

### What the build thread can skip

- The step-1 fact check of §1 (B1–B8), §4.1 and the brief's References line: done, with the corrections above (B3, the treatise's angles and reflector length, the dates, Bush's two-mirror prism).
- Reading Brewster's treatise on eye position, even aliquot parts, light loss per sector, the object plate and Bate's index ring: done (archive.org 1819 scan). Gutenberg's 3rd edition is still unread.
- Re-computing every value of §4.2 to §4.5 and the catalog row (copies, R^n, frequencies, 0.351 m, hang angles, damping, step size, Al Fresnel from Rakić): done, all check.
- The telemetry-field audit against AGENTS.md rule 1: done. `num_cylinders` and yaw are unverified and §5 is changed to fallbacks; `car_ordinal`, steer, g and gear are verified; there is one shift rpm.
- The reference fetch:
  - rows 1–10 and 12 are on the Drive;
  - the Lapada photos (row 14) and the three Bush patent scans are in `D:\FH6\dashes\kaleidoscope_mirror\research\references\` with `SOURCES.md`;
  - rows 11 and 13 could not be fetched;
  - the through-the-eyepiece photo is still missing.
- The 5-golden inspection lines (DESIGN_BAR §1): done above.
- The pre-Penpot reuse gate (KPR1–KPR3, KPR5, and KPR8 for the ring sprite): done above. KPR4, KPR8 for the chip maps, and KPR9 remain for the asset steps.
- A first non-skeleton layout with absolute px, the envelope and scrim checks, and the sibling tell-apart: done above, open to the board and the direction check.
