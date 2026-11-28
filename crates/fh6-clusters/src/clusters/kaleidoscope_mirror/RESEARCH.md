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
| B3 | The ampoule patent (US 143,271, 30 September 1873): a sealed glass vessel "resembling a miniature glass spirit level", with two immiscible coloured liquids or a liquid and a bubble, made to fall into new positions under gravity as the cell turns. | **Cited**, US 143,271 |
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
| EV detection (section 6) | `num_cylinders` | decoded, offset confirmed at check C | 0 cylinders means electric; fallback: idle_rpm 0 and no gear other than 1 after 60 s of driving |
| Object cell turn (idea, below) | `orientation` yaw | decoded, offset confirmed at check C | fallback from verified fields: heading rate ≈ g_lat × g ÷ v for v > 3 m/s |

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
