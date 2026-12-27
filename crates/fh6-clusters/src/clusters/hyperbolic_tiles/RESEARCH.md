# HyperbolicTiles: research note

Build #72, catalog row 72, category Abstract, target `concept`, family Fluid / Generative, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used below: **Cited** means read from the named source on 2026-11-28 (link in section 10). **Computed** means worked out here with `python3 -I` and numpy (a tiling generator that builds {p, q} from half-turns about the edge midpoints of the central tile, as 2 × 2 complex Möbius matrices); the inputs and the numbers are given so the dash's unit tests can assert them. **Our reading** is a conclusion or idea for this dash, open to the direction check.

## 1. The real display or benchmark

A `concept` dash names one real object. **Ours is M. C. Escher's woodcut Circle Limit IV (1960), the impression at the National Gallery of Art, Washington, accession 1982.90.9**: "woodcut in black on Japan paper", image 41.91 cm (16 1/2 in.) in diameter, sheet 47.94 × 48.1 cm, Bool 1981 no. 436, a partial proof (**Cited**, NGA object page). The NGA gives no downloadable image ("This object's media is not available for download"), so the visual review measures against Dunham's renditions of the same pattern (section 2). We describe the prints and never reproduce them.

Why this print and not the others (**Cited** unless marked):

| Print | Tiling under it | Fit for this dash |
|---|---|---|
| Circle Limit I (1958, NGA 1974.28.76) | {6,4}: "the {6,4} tessellation in black superimposed on a rendition of Escher's Circle Limit I" (Dunham, md04 paper, fig. 2) | Regular, but Escher himself was unhappy with it: fish "alternate directions every two fish", change colour along a line and are angular (Dunham, isis4 §5). |
| Circle Limit II (1959) | {8,3}; eight 3-fold points at the cross arms form a regular octagon; "the first repeating hyperbolic pattern with perfect 3-color symmetry" (Dunham, isis4 §5) | Regular, the least known of the four. |
| Circle Limit III (1959) | {8,3} (Dunham, md04 paper and isis4 §6), but its white backbones are equidistant curves (hypercycles), not geodesics: they meet the rim at about 80°, exactly arccos((2^(1/4) − 2^(−1/4)) ÷ 2) (Coxeter 1979, via Wikipedia "Circle Limit III"; Dunham isis4 §6) | Not a regular tiling of edges, so not the model the dash draws. **Computed:** arccos(0.174155) = 79.9705°. |
| **Circle Limit IV (1960)** | **{6,4}**: "Figure 2 below shows the tessellation {6,4} superimposed on the Circle Limit IV pattern"; p is twice the number of angels or devils meeting at their feet, q the number of wing tips meeting at a point (Dunham, isis4 §1) | **Chosen.** Regular {6,4}, the same tiling the dash shows in fourth gear, with figure and ground of equal weight, like edges and black. |

The catalog's statement (I and IV on {6,4}, II and III on {8,3}, III's white arcs equidistant curves, shown by Coxeter in 1979) is **confirmed**. Dunham's md04 paper lists symmetry groups [3+,8] for II and [4+,6] for IV; these are the groups of {8,3} and {6,4} written from the dual side, so they agree (**Our reading**).

What makes Circle Limit IV, and the Circle Limit look, recognisable:

| # | Feature | Label and source |
|---|---|---|
| B1 | A disc about 42 cm across, filled to its rim by one repeating motif that shrinks without end toward the rim and never reaches it. | Diameter **Cited** (NGA); shrinking **Cited** (Dunham isis4 §2: the Poincaré model "lies within a bounded region", so "an entire hyperbolic pattern" can be shown) |
| B2 | Every copy keeps its shape while it shrinks: the Poincaré disc is conformal, so "a transformed object has roughly the same shape as the original". | **Cited**, Dunham isis4 §2 |
| B3 | Two figures of equal standing, white angels as the ground and black devils as the figure. | **Cited**, Dunham isis4 §1 caption ("angels (the white background) and devils (foreground)") |
| B4 | Three angels and three devils meet foot to foot (p ÷ 2 = 3), and four wing tips meet at each vertex (q = 4). | **Cited**, Dunham isis4 §1 and §6 |
| B5 | Lines of bilateral symmetry run through the figures as hyperbolic lines, circular arcs that meet the rim at right angles. | **Cited**, Dunham isis4 §1 and §2 |
| B6 | Printed in black only, on Japan paper, in the NGA proof. | **Cited**, NGA. Whether the print is centred on a feet meeting point or on a wing-tip vertex is **unconfirmed**: step 1 checks on Dunham's fig. 2. |

**Supporting line-drawing benchmark:** Coxeter's Figure 7 in "Crystal Symmetry and its Generalizations" (1957), which "shocked" Escher: right triangles of 30°, 45° and 90°, the (6,4,2) triangle group, with 4, 8 or 12 triangles at a vertex and 12 at the origin (**Cited**, Casselman 2010; Wikipedia "Circle Limit III"). It is the closest real figure to what the dash draws (lines only, no motif), and its fundamental triangles are exactly the halves of the isosceles triangles of a {6,4} hexagon. **Our reading:** no better real target exists; the Klein disc has no Escher print, but Wikipedia's "Heptagonal tiling" page shows {7,3} in both discs side by side, the dash's two-disc idea as published reference figures.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK record: Circle Limit IV, NGA 1982.90.9 (no image download offered) | none | https://www.nga.gov/artworks/61282-circle-limit-iv |
| 2 | Circle Limit IV rendition (Dunham fig. 1) and with {6,4} superimposed (fig. 2) | page figures | https://www.d.umn.edu/~ddunham/isis4/section1.html |
| 3 | Circle Limit I with the six isosceles triangles of a {6,4} hexagon (fig. 3), and a {4,6} transform (fig. 4) | page figures | https://www.d.umn.edu/~ddunham/isis4/section4.html |
| 4 | Circle Limit II rendition, {8,3} (fig. 7) | page figure | https://www.d.umn.edu/~ddunham/isis4/section5.html |
| 5 | Circle Limit III rendition (fig. 9); {10,3} variant (fig. 10) | page figures | https://www.d.umn.edu/~ddunham/isis4/section6.html |
| 6 | {6,4} and {8,3} superimposed on Circle Limit I and III (figs 2 and 6) | PDF figures | https://www.d.umn.edu/~ddunham/md04paper.pdf |
| 7 | Circle Limit I record, NGA 1974.28.76 | none | https://www.nga.gov/artworks/54281-circle-limit-i |
| 8 | (6,4,2) triangle tiling in Poincaré's disc, 4096², public domain (Coxeter's Figure 7 type) | https://upload.wikimedia.org/wikipedia/commons/6/60/Hyperbolic_domains_642.png | https://commons.wikimedia.org/wiki/File:Hyperbolic_domains_642.png |
| 9 | {8,3} octagonal tiling, public domain SVG | https://upload.wikimedia.org/wikipedia/commons/1/11/H2-8-3-dual.svg | https://commons.wikimedia.org/wiki/File:H2-8-3-dual.svg |
| 10 | {3,8} order-8 triangular tiling, public domain SVG | https://upload.wikimedia.org/wikipedia/commons/d/d0/H2-8-3-primal.svg | https://commons.wikimedia.org/wiki/File:H2-8-3-primal.svg |
| 11 | {7,3} in the Poincaré disc and in the Beltrami–Klein disc (the dash's pair) | page figures | https://en.wikipedia.org/wiki/Heptagonal_tiling |
| 12 | Triheptagonal tiling in the Klein disc; the Klein-to-Poincaré projection figure | page figures | https://en.wikipedia.org/wiki/Beltrami%E2%80%93Klein_model |
| 13 | Redrawn Coxeter Figure 7 and Escher's ruler-and-compass steps | page figures | https://www.ams.org/samplings/feature-column/fcarc-circle-limit |
| 14 | Circle Limit III with the alternated octagonal tiling overlaid; the (6,4,2) tiling | page figures | https://en.wikipedia.org/wiki/Circle_Limit_III |
| 15 | WOLED RWBG subpixel macro (for anti-aliasing, section 6) | page figures | https://pcmonitors.info/articles/qd-oled-and-woled-fringing-issues/ |

Direct Commons URLs follow the hashed path rule and were computed from the file names, whose pages were opened (**Computed**; the PC confirms each on fetch). Drive `references` folder: https://drive.google.com/drive/folders/1im9h1NP06YTtvqwkeb7VSeWnhv2NFANO (`SOURCES.md` lists all of the above; no image bytes were saved from here, the PC fetches them).

## 3. How the real thing behaves, with motion notes

A print does not move. The motion vocabulary comes from how the figure was made and from the model.

- **Construction order.** Escher built Coxeter's figure by hand ring by ring: the central triangles first, then rotations of them for the first layer, then each next group of arc centres by halves and thirds, until the method ran out and he asked Coxeter how to go on (**Cited**, Casselman 2010). The start-up uses this order.
- **The motion of the plane.** A hyperbolic translation by t, z → (z + a) ÷ (1 + āz) with |a| = tanh(t ÷ 2), keeps every tile congruent; tiles ahead shrink toward the rim, tiles behind grow out of the opposite rim (section 4).

States (**Our reading**, with section 4's numbers):

| State | What moves | What stays still |
|---|---|---|
| Start-up | The gear's tiling grows out from the middle tile, ring by ring as Escher built it, the cutoff moving at constant hyperbolic speed for 600 ms, so on screen it slows as it nears the rim and both discs finish together. Then the lamps and numerals fade in. | The rims. |
| Idle, steady cruise | Nothing: zero force, the middle tile centred. A steady force holds the plane still at its offset. | Everything. |
| Pull to the limiter | Tile edges brighten with throttle (up to 30% of the gear's luminance); the rim arcs fill; the plane slides back under the felt force of the launch. | The tiling's shape. |
| Limiter | Only the ten lamps strobe (10 Hz, 50% duty; 2 Hz breath in gentle mode). Both rims hold a steady `shift` colour. | Tiles, discs, numerals. |
| Gear change | The tiling changes {p, q} (section 7). | The plane's offset (same force, same t). |
| Braking | The felt force points forward, so the plane slides toward the top of each disc. | |
| Cornering, drift | The plane slides sideways along the felt force, the leading tiles shrinking into the rim. Optional: hypercycles bow with body slip (section 5). | |
| Reverse, neutral | First gear's tiling {3,7}; the numeral shows R or N. | |
| Shut-down | The cutoff recedes to the middle tile in 400 ms, then the discs fade to black. | |

## 4. The maths

**Model** (**Cited**: Dunham isis4 §3 for the condition; Wikipedia Poincaré and Beltrami–Klein pages for the models, the Klein distance artanh r and the chords; formulas recomputed here). A regular tiling {p, q} (p-gons, q at a vertex) is hyperbolic when (p − 2)(q − 2) > 4. The central tile's corners lie at hyperbolic distance R_h with cosh R_h = cot(π ÷ p) cot(π ÷ q), at radius tanh(R_h ÷ 2) in Poincaré's disc and tanh R_h in Klein's (k = 2z ÷ (1 + |z|²)). Distance from the middle is 2 artanh|z| (Poincaré) or artanh|k| (Klein). Tile area π(p − 2 − 2p ÷ q). Inradius: cosh r_in = cos(π ÷ q) ÷ sin(π ÷ p); edge: cosh(e ÷ 2) = cos(π ÷ p) ÷ sin(π ÷ q).

**Per gear** (**Computed**; q is the least q with (p − 2)(q − 2) > 4, so "seven triangles, five squares, four pentagons, four hexagons, then three" is confirmed; {6,3} gives exactly 4 and is Euclidean):

| Gear | {p,q} | R_h | Poincaré corner | Klein corner | Area ÷ π | r_in | Edge e | Edges in 3.2 at rest | Max during slide |
|---|---|---|---|---|---|---|---|---|---|
| 1, R, N | {3,7} | 0.620672 | 0.300743 | 0.551596 | 1/7 | 0.2831 | 1.0906 | 150 | 172 |
| 2 | {4,5} | 0.842482 | 0.397975 | 0.687121 | 0.4 | 0.5306 | 1.2537 | 56 | 74 |
| 3 | {5,4} | 0.842482 | 0.397975 | 0.687121 | 0.5 | 0.6269 | 1.0613 | 60 | 79 |
| 4 | {6,4} (Circle Limit I, IV) | 1.146216 | 0.517638 | 0.816497 | 1 | 0.8814 | 1.3170 | 48 | 48 |
| 5 | {7,3} | 0.620672 | 0.300743 | 0.551596 | 1/3 | 0.5453 | 0.5663 | 182 | 202 |
| 6 | {8,3} (Circle Limit II, III) | 0.860706 | 0.405616 | 0.696621 | 2/3 | 0.7643 | 0.7270 | 104 | 113 |
| 7 | {9,3} | 1.035886 | 0.476111 | 0.776258 | 1 | 0.9275 | 0.8192 | 72 | 81 |
| 8 | {10,3} | 1.177332 | 0.528936 | 0.826608 | 4/3 | 1.0613 | 0.8792 | 60 | 67 |
| 9 | {11,3} | 1.297264 | 0.570748 | 0.861017 | 5/3 | 1.1759 | 0.9210 | 44 | 58 |
| 10 | {12,3} | 1.401994 | 0.605000 | 0.885782 | 2 | 1.2767 | 0.9516 | 48 | 52 |

The catalog's values are **confirmed**: corner radius 0.300743 for {3,7} and {7,3}, areas π ÷ 7 and π ÷ 3, 0.397975 for {4,5}, 0.605 for {12,3}, 3.2 + R_h from 3.82 to 4.60, and the edge counts at rest (150, 56, 60, 48, 182, 104, 48). **Correction:** the count with both ends within 3.2 depends on where the screen centre sits inside its tile, so while the plane slides it rises to the last column: **202 for {7,3}, not 182**. The perf line should read "at most 202 edges in each disc". Gears 7 to 9 (72, 60, 44 at rest) are not in the catalog row; add them.

**The slide.** A translation by t moves the middle to tanh(t ÷ 2) in Poincaré's disc and tanh t in Klein's (**Computed**: Klein of tanh(0.6) is 0.833655 = tanh 1.2). t = 1.2 gives **0.5370 and 0.8337**, confirmed. The brief's "1.2 units per g, eased into a limit of 1.8 above 1.2 g" gives those values at 1 g only if the ease starts at 1.2 g. A global ease such as t = 1.8 tanh(1.2 g ÷ 1.8) would give t = 1.049 at 1 g, so 0.481 and 0.781, and break the test. **Proposed exact form** (C¹ at the join, slope 1.2 on both sides): t = 1.2 g for g ≤ 1.2; t = 1.44 + 0.36 tanh((g − 1.2) ÷ 0.3) above.

| Felt force | t | Poincaré | Klein |
|---|---|---|---|
| 0.25 g | 0.300 | 0.1489 | 0.2913 |
| 0.5 g | 0.600 | 0.2913 | 0.5370 |
| **1.0 g** | **1.200** | **0.5370** | **0.8337** |
| 1.2 g | 1.440 | 0.6169 | 0.8937 |
| 1.5 g | 1.714 | 0.6948 | 0.9372 |
| 2.0 g | 1.797 | 0.7155 | 0.9464 |
| limit | 1.800 | 0.7163 | 0.9468 |

g is the magnitude of the felt-force vector −(g_lat, g_long), so braking in a corner adds both.

**Never stack.** **Computed:** a step of 0.6 to the right followed by 0.6 upward is a translation plus a turn of 9.70°, so frames built on the last would drift round. Building T(a) fresh from the present force each frame, as the brief says, avoids it.

**Re-centring, verified.** **Computed:** for {3,7}, {7,3}, {4,5} and {12,3}, 60 random slides each (t up to 1.8, any direction): taking the tile whose centre is nearest the plane point under the screen centre, mapping it to the middle with its stored tiling symmetry g_c and then applying T(a) gives exactly the same set of edges within 3.2 as the true translated tiling (60 of 60 each). The leftover offset never exceeded R_h (largest seen 0.553, 0.599, 0.724, 1.296 against R_h 0.621, 0.621, 0.842, 1.402). Store an orientation-preserving matrix per tile (products of the p half-turns about the central edge midpoints), so g_c never mirrors the patch. At 1 g a fixed patch cut at 3.2 would end at tanh 1.0 = 0.7616 on its trailing side, confirmed.

**Geodesics.** **Computed** over every edge within 3.2 for gears 1, 2, 4, 5, 6 and 10: each Poincaré edge's circle satisfies |c|² = 1 + r² to 2 × 10⁻¹³ (it meets the rim at 90°) or the edge is a diameter (6, 4, 0, 14, 8 and 12 diameters at rest); each Klein edge holds the image of its hyperbolic midpoint to 3 × 10⁻¹⁶ (straight). For drawing: the circle through u and w orthogonal to the rim also passes through 1 ÷ ū, which gives its centre without a midpoint.

**What the tiles look like in Klein's disc.** The central tile is a regular Euclidean polygon with straight sides, corners at tanh R_h, so it looks larger than in Poincaré's disc ({3,7}: 0.552 against 0.301) and its corner angles are the Euclidean (p − 2)180° ÷ p, not the true 360° ÷ q: 60° against 51.43° for {3,7}, 90° against 72° for {4,5}, 128.6° against 120° for {7,3}, 150° against 120° for {12,3} (**Computed**). Further out the q angles at a vertex still sum to 360° but split unevenly: at the first {3,7} vertex ring they range 44.4° to 60.0°, at d = 1.71 from 20.2° to 108° (**Computed**). Tiles near the rim become thin slivers squeezed radially: at distance d the Klein disc scales radial lengths by 1 − k² and tangential ones by √(1 − k²), against (1 − r²) ÷ 2 for both in Poincaré's. On a disc of radius 200 px: at d = 2.8, 21.6 px per unit in Poincaré against 2.9 radial and 24.2 tangential in Klein; at d = 3.2, 15.1 against 1.3 and 16.3 (**Computed**). The Klein disc is where Dunham's own program does its work: it maps a motif to Klein's disc, rescales the isosceles Euclidean triangles there and maps back (**Cited**, Dunham isis4 §4). That is the dash's honest reason for showing it.

**Optional hypercycle (Circle Limit III) relation.** A curve at constant distance δ from a geodesic meets the rim at ω with cos ω = tanh δ (**Computed**, derived in the half-plane and checked numerically in the disc). Escher's 79.97° backbones are δ = 0.17595.

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Tiling {p, q} | `gear` | verified | p = gear + 2 for gears 1 to 10, q from section 4; R, N and raw gear above 10 (`Gear::from_raw` makes it Neutral) give {3,7} |
| Slide of the plane (both discs) | `g_lat` (acceleration_x), `g_long` (acceleration_z); Signals smooth with τ 0.06 s | verified | felt force F = −(g_lat, g_long) on screen (x right, y up for forward); t from section 4's ease; a = tanh(t ÷ 2) along F |
| Edge brightness | `throttle` (accel) | verified | 12% to 30% of the gear's luminance, linear |
| Rim arcs (270°, mirrored), lamps, limiter | `rpm`, `idle_rpm`, `max_rpm` and the learned per-gear shift | verified | f = (rpm − idle) ÷ (shift − idle), clamped |
| Gear numeral, speed | `gear`, `speed` (speed_ms) | verified | units from config, tabular figures |
| Optional hypercycle bow | `slip_deg` (Signals, from velocity_x and velocity_z) | derived from verified | δ = 0.176 × min(|β| ÷ 15°, 1.5), sign by β |

**Sign check for step 1:** Signals documents g_lat positive as acceleration to the right (a right-hand corner), when the driver feels pushed left. The brief's "the tiles slide toward the side the car is pushed" is ambiguous. **Recommended:** slide with the felt force, so in a right-hand corner the tiles run to the left, as the family's mercury pool tilts with −gLat (`fluid-generative.md`).

**What the game cannot send.** The benchmark is a print, so the "dropped parts" are what the print has and the telemetry does not drive:
- **The figures (angels and devils, fish, crosses).** No field draws a motif, and a motif would be texture drawing the figure (colour law rule 5). **Recommended: the hypercycle bow.** In a drift, white equidistant curves leave each straight geodesic line of the tiling and bow to distance δ set by the body slip angle, so at about 15° of slip they meet the rim at Escher's 80° and the tiling turns into the backbones of Circle Limit III; at zero slip they lie on the edges and vanish (exact, section 4; β from verified velocity). Second: draw nothing in the tiles, keep the edges only, as Coxeter's Figure 7.
- **Figure and ground (white angels, black devils).** **Recommended:** fill alternate tiles at 4% luminance where the tiling is two-colourable (q even: {5,4} and {6,4}, gears 3 and 4), so fourth gear reads as Circle Limit IV's checker of figure and ground; the re-centring must then use only colour-preserving symmetries (choose g_c from the even subgroup). Second: no fills, edges only.
- **Escher's colours (Circle Limit III's four colours per string).** **Recommended:** under the colour law, hue by the edge's direction class within the central tile's p-fold rotation (a quantity of the model), baked from primary, secondary and accent; it must also survive re-centring (open question 4). Second: one hue, primary.
- **The paper and woodblock.** Nothing in telemetry; the disc faces stay true black with the etched grain as a labelled sparkle map.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** shift − idle ≤ 100 rpm leaves the rims empty and the lamps off; the tiling still draws and slides.
- **12,000+ rpm, diesels at 4,500:** f is normalised; rim numerals from max rpm; nothing in the tiling depends on rpm.
- **EVs (one gear, no idle):** idle taken as 0; the tiling stays {3,7}; the slide still works. Open question 6 offers speed bands instead.
- **Reverse, neutral, gear above 10:** {3,7}, numeral R or N.
- **mph and km/h, hp and kW:** units from config; only speed is shown.
- **Limiter bounce (about 50 rpm a frame):** rim arcs fade over 80 ms with one-tick hysteresis; only the lamps strobe.
- **Spikes and crashes:** the ease caps t at 1.8 (centre at most 0.716 of the radius in Poincaré, 0.947 in Klein), so even 10 g cannot push the middle tile into the rim band; add a slew limit of 4 units per second on t so a crash jolt does not whip the plane.
- **Airborne:** felt force near 0, the plane returns to centre on the 0.06 s smoothing; consider a 250 ms critically damped spring on a so landings do not snap.
- **Stale or paused stream:** the app hides the dash; on resume a is rebuilt from the present force.
- **Shimmer at the rim (WOLED):** the LG C1 is RWBG WOLED (**Cited**, pcmonitors), and thin bright lines on black show coloured fringes one pixel wide. The kit's stroke draws any line under 1 px at 1 px with coverage scaled by its width (`shape.wgsl`, M_STROKE), so sub-pixel edges dim instead of breaking up. **Our reading:** taper each edge's width with the metric at its ends (Line takes width_a and width_b), from 2.5 px at the middle to 1 px, and fade each edge's alpha by its on-screen length, smoothstep from 3 px to 6 px, computed every frame from the transformed ends so nothing pops while the plane slides. Keep edges at no less than about 2% luminance where visible, to stay clear of near-black crush.
- **The 6 px rule and the 3.2 cut (finding).** With edges cut at 3.2, no Poincaré edge is shorter than 11.0 px ({7,3}; 18.9 px for {3,7}), so the 6 px rule never acts in Poincaré's disc, while Klein edges go down to 3.7 px. The cut, not the size rule, sets the look, and it stops at 0.92 of the radius, far from Escher's rim. See open question 1.
- **Palette extremes, random palettes:** edges in primary under the 30% cap; `shift` only on the rims at the limit; red reserved.
- **Font swap:** numerals sit on true black between the discs, clear of the tiles.
- **Reduced flash:** lamps breathe at 2 Hz; nothing else flashes.
- **Colour-only cues, colour vision:** the gear is also told by the polygon's side count (gear + 2), a shape cue; the rev level is an arc length.
- **Floating point:** f32 holds 1 − |z|² to about 10⁻⁶ relative at the 6 px radius (|z| up to 0.988 Poincaré, 0.99993 Klein); compose the Möbius matrices in f64 on the CPU and renormalise g_c to determinant 1.

## 7. Signature moments

**Limiter / shift strobe.** Only the lamps strobe (10 Hz, 50% duty; 2 Hz breath in gentle mode).
1. *Recommended (the brief):* lamps strobe; both rims hold a steady `shift` colour; the tiling holds still.
2. The ideal boundary lights: at the limiter a steady 1 px `shift` line appears on the rim circle itself, the "circle at infinity" the tiles never reach, drawn once in both discs.

**Gear change.**
1. *Recommended, after Escher's construction:* the new tiling grows out from the middle at constant hyperbolic speed while the old one is cut back from the rim inward, both over 150 ms; on screen the front slows as it nears the rim (Poincaré front at tanh(d ÷ 2), Klein at tanh d) and both discs finish together. No tile ever crosses the rim.
2. *The brief:* the old tiling fades out over 150 ms under the new one (cheapest; both tilings draw for 150 ms, at most 202 + 182 edges a disc).
3. *Dunham's transform:* the central isosceles triangles are rescaled in Klein's disc from one {p, q} to the next and mapped back (**Cited**, isis4 §4), so the middle tile morphs while its ring is redrawn. It changes p, so the outer rings must still cross-fade; a board test only.

The slide stays the dash's main signature; the board shows both discs at rest, at 0.5 g, at 1 g and at the 1.8 limit in fourth gear ({6,4}, the benchmark's tiling).

## 8. What it needs from the 4K library

From the pre-build (PR #18 branch, `PREBUILD.md` and `kits.rs`, kit `hyperbolic_tiles`, `assets/clusters/hyperbolic_tiles/prebuild/manifest.json`):
- Sprite `disc_rim_ring_400` (Blender, 416 px at 1:1, 832 px master, machined aluminium, rest key and two swing keys): the thin rim of each disc (8 px width proposed), one render mirrored for both.
- Computed `etched_glass_grain` (4096² seamless master, Worley cells of 14 px, luminance 0.5 ± 0.03): the labelled sparkle map on the two disc faces; it has no runtime file yet, the dash downsizes it.

Shared parts it can reuse: none needed for the figure, which is all procedural (one `Shape::Arc` per Poincaré edge, a `Shape::Line` for diameters and for every Klein edge; use a Line whenever the arc's sagitta, chord² ÷ 8r, is under 0.25 px).

**Drawing cost (Our reading from Computed counts).** Under the brief's 3.2 cut: at most 202 edges a disc. Under open question 1's 6 px rule: 237 to 605 edges a disc by gear (605 for {7,3}), 1,210 instances for both discs, far under the kit's 16,384. The kit's arc bounds hug the arc, so fill work is small: the summed bounding boxes of all edges at rest are 0.15 Mpx (Poincaré) and 0.22 Mpx (Klein) for {3,7}, 0.06 and 0.07 Mpx for {7,3}, against 0.126 Mpx per disc; the extra small rim edges add little. Estimated well under 0.1 ms GPU against the 0.5 ms budget; step 1 measures with `--stats`.

LIBRARY GAP: a bespoke ComfyUI texture, because the pre-build's grain came out computed and the asset rule asks for at least one ComfyUI asset: a 4096² seamless macro of fine etched or acid-frosted glass with faint concentric lathe marks (matching a machined disc face), used only as a labelled sparkle map at no more than 4% luminance modulation (ComfyUI SDXL).
LIBRARY GAP: ten 28 px lamp lenses in clear neutral glass, off and on keys, for the straight 760 × 28 row; the only 28 px lamp in the library is HakosukaS20's period jewel, which fights a mathematical dash (Blender, hero library).

The lit 270° rev arcs on the rims are procedural; the rims' final width depends on the board, so it is not a gap.

## 9. Departures and open questions for the board

1. **Cut-off radius.** The brief cuts at 3.2 (0.92 of the radius), where the smallest Poincaré edge is still 11 px, so the discs look like two or three rings of tiles, not an endless tiling. Proposal: cut each gear where the tile's in-circle is 6 px across in Poincaré's disc, d = 3.58 ({3,7}) to 5.13 ({12,3}), that is 0.946 to 0.988 of the radius, fading over the last 0.4 units, and draw the same tiles in Klein's disc with coverage-scaled strokes (its rim becomes a soft band of converging chords, as in the reference figures). Edge counts in section 8. Decide on the board against Dunham's renditions.
2. **"Both discs show the same tiles" against "the 6 px rule removes more in Klein":** the brief says both. Recommended: one shared set of tiles chosen in hyperbolic terms, and per-edge alpha from Poincaré's on-screen size applied to both, so the discs always agree.
3. **Direction of the slide:** with the felt force (recommended), or with the acceleration (section 5).
4. **Colour and re-centring:** any per-tile or per-edge colouring must be invariant under the re-centring symmetry, or a colour jumps when g_c changes; restrict g_c to the colouring's subgroup (Dunham's perfect colour symmetry) or keep one hue.
5. **Ease formula:** adopt section 4's explicit C¹ form so the 1 g test values hold.
6. **EVs:** a single gear always shows {3,7}; option: speed bands choose the tiling for one-gear cars.
7. **Hypercycle bow and figure-ground fills:** optional ideas from section 5; the direction check decides whether they add or clutter.
8. **Tell it apart.** `KaleidoscopeMirror` also uses a reflection group, but a finite one, D_n of order 2n in flat space: 2n mirror copies of loose chips in a wedge with straight seams, stopping at a polygonal edge. This is an infinite hyperbolic group (the (p, q, 2) triangle group), edges only, no copied content, shrinking toward a circular rim, and shown twice. `HopfFibration` is sixteen linked circles of one torus in perspective, with crossings in depth; `GoldenAngle` is hundreds of points with no line; `FaradayMandala` is one large reflective dish whose cells are standing waves. This is the only sibling of two flat discs side by side, and the only one whose cells change shape (side count) with the gear. At thumbnail size the risk is FaradayMandala's hexagons in third band: keep edges thin and the faces black.
9. **Catalog row text:** "at most 182 edges" becomes "at most 202 while the plane slides" (or section 8's counts if question 1 passes); add {9,3} 72, {10,3} 60, {11,3} 44; state the ease formula.

## 10. Sources

Escher and Coxeter:
- National Gallery of Art, Circle Limit IV, 1982.90.9, https://www.nga.gov/artworks/61282-circle-limit-iv
- National Gallery of Art, Circle Limit I, 1974.28.76, https://www.nga.gov/artworks/54281-circle-limit-i
- National Gallery of Art, Circle Limit II and III records (search results, not opened): https://www.nga.gov/artworks/54283-circle-limit-ii, https://www.nga.gov/artworks/64563-circle-limit-iii
- D. Dunham, "Hyperbolic Patterns" (transformation of Escher's patterns), sections 1 to 6, https://www.d.umn.edu/~ddunham/isis4/section1.html (and section2 to section6.html)
- D. Dunham, "Computer Design of Repeating Hyperbolic Patterns", https://www.d.umn.edu/~ddunham/md04paper.pdf (read through one WebFetch summary; venue and year not on the page)
- B. Casselman, "How did Escher do it?", AMS Feature Column, June 2010, https://www.ams.org/samplings/feature-column/fcarc-circle-limit
- Wikipedia, "Circle Limit III" (Coxeter 1979 angle, printing, Coxeter's 1957 figure), https://en.wikipedia.org/wiki/Circle_Limit_III
- H. S. M. Coxeter, "Crystal Symmetry and its Generalizations", Trans. Royal Society of Canada (1957), and "The non-Euclidean symmetry of Escher's picture Circle Limit III", Leonardo 12(1), 1979, 19 to 25, doi:10.2307/1574078 (not read directly; cited through Casselman and Wikipedia)

Mathematics:
- Wikipedia, "Beltrami–Klein model", https://en.wikipedia.org/wiki/Beltrami%E2%80%93Klein_model
- Wikipedia, "Heptagonal tiling" ({7,3} in both discs), https://en.wikipedia.org/wiki/Heptagonal_tiling
- Wikipedia, "Poincaré disk model" (catalog reference, not re-read; formulas recomputed), https://en.wikipedia.org/wiki/Poincar%C3%A9_disk_model
- "hypertiling: a high performance Python library for the generation and visualization of hyperbolic lattices", arXiv 2309.10844 (catalog reference, not re-read; its circumradius and distance formulas recomputed here), https://arxiv.org/abs/2309.10844

Figures: https://commons.wikimedia.org/wiki/File:Hyperbolic_domains_642.png, https://commons.wikimedia.org/wiki/File:H2-8-3-dual.svg, https://commons.wikimedia.org/wiki/File:H2-8-3-primal.svg

Display: A. Simmons, "QD-OLED and WOLED Fringing Issues", PC Monitors, https://pcmonitors.info/articles/qd-oled-and-woled-fringing-issues/

Repo: `program/phases/07-cluster-factory/CATALOG.md` (brief, maths row, categories), `CLUSTER_PROMPT.md`, this module's `spec.md` and `README.md`, `docs/design/families/fluid-generative.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/cluster.rs` (`Signals`, `Gear::from_raw`), `crates/fh6-kit/src/shape.rs` and `shaders/shape.wgsl` (Arc, Line, stroke coverage), `crates/fh6-core/src/telemetry.rs`, PR #18 branch `PREBUILD.md`, `kits.rs` and this dash's prebuild manifest; sibling notes `golden_angle/RESEARCH.md` and `kaleidoscope_mirror/RESEARCH.md`.

## Research-ahead check (orch-abstract, 2026-12-09)

Run by the Abstract orchestrator's research agent before the dash thread starts, under `D:\FH6\orchestrators\abstract\RESEARCH_AGENT_BRIEF.md`. Findings and yes/no only. The arithmetic was re-run in Node (double precision; the scripts `tiles.mjs` and `misc.mjs` are kept in `D:\FH6\dashes\hyperbolic_tiles\research\recheck\`, outside the repo). No cargo build, no GPU, no Penpot, no git. The Drive folder was mounted, but the dash's material was read from `D:\FH6\dashes\hyperbolic_tiles\` (`research\`, `references\`, `masters\google-drive\`).

### What changed and why

1. **Every number of section 4 re-computed; no change.** Labels: **Computed** = this pass; **Cited** = a named source read; **Our reading** = a conclusion for the board.
   - **The fundamental triangle** (**Computed**): a {p, q} tile splits into 2p congruent right triangles with corners at the tile centre C (angle π/p), a tile vertex V (angle π/q) and an edge midpoint M (angle π/2). The hyperbolic law of cosines for angles, cosh a = (cos A + cos B cos C) ÷ (sin B sin C), gives each side:
     - CV = R_h, opposite the right angle: cosh R_h = (0 + cos(π/p) cos(π/q)) ÷ (sin(π/p) sin(π/q)) = cot(π/p) cot(π/q).
     - CM = r_in, opposite π/q: cosh r_in = (cos(π/q) + cos(π/p) · 0) ÷ (sin(π/p) · 1) = cos(π/q) ÷ sin(π/p).
     - VM = e ÷ 2, opposite π/p: cosh(e ÷ 2) = cos(π/p) ÷ sin(π/q).
     - Check by the Pythagorean form (the law of cosines with C = 90°): cosh R_h = cosh r_in × cosh(e ÷ 2). For {6,4}: 1.414214 × 1.224745 = 1.732051 = cot 30° · cot 45° = 1.732051 × 1. Held to six places for all ten gears.
     - Triangle area = π − π/p − π/2 − π/q (the angle deficit); the tile is 2p of them: π(p − 2 − 2p ÷ q). For {6,4}: triangle area = π(½ − 1/6 − 1/4) = π ÷ 12, tile = 12 × π ÷ 12 = π, area ÷ π = 1.0000 (table).
   - **Poincaré and Klein corner radii:** tanh(R_h ÷ 2) and tanh R_h. {3,7}: cot 60° = 0.577350, cot(π/7) = 2.076521, product 1.198880 = cosh R_h, R_h = 0.620672, tanh(0.310336) = 0.300743, tanh(0.620672) = 0.551596. {6,4}: R_h = arccosh 1.732051 = 1.146216, 0.517638 and 0.816497.
   - **The per-gear table of section 4 is confirmed on all ten rows** (R_h, both corner radii, area ÷ π, r_in, e). The angle table (**Computed**, π/p, π/q in degrees): {3,7} 60.0000 and 25.7143; {4,5} 45 and 36; {5,4} 36 and 45; {6,4} 30 and 45; {7,3} 25.7143 and 60; {8,3} 22.5 and 60; {9,3} 20 and 60; {10,3} 18 and 60; {11,3} 16.3636 and 60; {12,3} 15 and 60. (p − 2)(q − 2) is 5, 6, 6, 8, 5, 6, 7, 8, 9, 10: all above 4.
   - **Edge lengths** e = 2 arccosh(cos(π/p) ÷ sin(π/q)): {3,7} cos 60° ÷ sin(π/7) = 0.5 ÷ 0.433884 = 1.152382, e = 1.09055 (the note's 1.0906 is the same, rounded); {7,3} 0.900969 ÷ 0.866025 = 1.040349, e = 0.56626 (note 0.5663); {6,4} 0.866025 ÷ 0.707107 = 1.224745, e = 1.3170; {12,3} 0.965926 ÷ 0.866025 = 1.115355, e = 0.9516. All match.
2. **Edge counts re-computed by an independent tiler** (**Computed**: BFS of half-turns about edge midpoints on the hyperboloid, edges with both ends within 3.2): at rest 150, 56, 60, 48, 182, 104, 72, 60, 44, 48 for gears 1 to 10, exactly the note's. During a slide (6 force levels t = 0.3 to 1.8 × 24 directions, a coarse search) the maximum seen is 172, 74, 79, 48, **200**, 113, 80, 66, 57, 51. The note's exhaustive 202 for {7,3} is not contradicted (a coarse search finds 200); keep 202 as the test bound.
3. **Slide and ease values re-computed; no change.** 1 g: t = 1.2 gives tanh 0.6 = 0.5370 and tanh 1.2 = 0.8337 (Klein by 2z ÷ (1 + z²) = 1.074099 ÷ 1.288389 = 0.833655). The global ease 1.8 tanh(1.2 ÷ 1.8) = 1.0490 gives 0.4812 and 0.7814 and fails the 0.537 test, as the note says. The explicit C¹ ease has slope 1.2 on both sides of 1.2 g (0.36 ÷ 0.3 = 1.2); 0.25 g 0.1489/0.2913, 1.2 g 0.6169/0.8937, 1.5 g t = 1.7142 0.6948/0.9372, 2 g t = 1.7965 0.7155/0.9464, limit 0.7163/0.9468. Stacking 0.6 right then 0.6 up leaves a turn of 9.701° (the note's 9.70°). Circle Limit III's angle arccos(0.174155) = 79.9705° and δ = artanh(cos ω) = 0.17595. At 15° of slip the proposed δ = 0.176 gives ω = 79.968°. Pixel scales on a Ø400 disc: at d = 2.8, 21.62 px per unit in Poincaré's against 2.94 radial and 24.23 tangential in Klein's; at d = 3.2, 15.05 against 1.32 and 16.28. All match.
4. **Sources re-checked on 2026-12-09.** Dunham, isis4 section 1: Circle Limit IV is built on {6,4}; p is twice the number of angels or devils meeting at their feet, q the number of wing tips meeting at a point (**Cited**, re-read). The NGA page (accession 1982.90.9, 41.91 cm) returned HTTP 403 to an automated fetch today, so those dimensions are **Cited** from the 2026-11-28 reading and not re-verified; the build thread opens the page in a browser if it needs the number. Coxeter 1979 and Casselman are cited through the pages named in section 10, unchanged.
5. **References.** `D:\FH6\dashes\hyperbolic_tiles\research\references\` already holds 38 files: Dunham isis4 figures 1 to 11, the AMS Casselman figures (Coxeter's Figure 7), Wikimedia tilings ({6,4,2}, {8,3}, {3,8}, {7,3} in both discs, {5,4}, {3,7}, the Klein-to-Poincaré figure) and a fair-use Circle Limit III overlay. Nothing new was fetched in this pass: every row of RESEARCH.md section 2 that offers an image is already on D:. The NGA, md04 PDF and pcmonitors rows have no downloadable image and stay unfetched.
6. **Facts of the brief and the catalog row checked, nothing wrong found.** The pre-research corrections already in the catalog brief (202, {9,3} 72, {10,3} 60, {11,3} 44, the ease, 605) stand. Telemetry: every field the dash uses (gear, rpm, idle rpm, max rpm, the learned shift rpm, acceleration for g_lat and g_long, speed, throttle) is on the verified list of AGENTS.md rule 1; `slip_deg` (optional hypercycle bow) is derived from velocity, also verified. `docs/TELEMETRY_USAGE_MATRIX.md` still carries the scaffold row (`rpm`, `max_rpm`, `gear`, `speed`); the build thread adds idle and shift rpm, acceleration and throttle in its commit (G2, G3).
7. **Prebuild on main read** (`assets/clusters/hyperbolic_tiles/prebuild/`): `manifest.json` lists `disc_rim_ring_400` (416 × 416 at 1:1, 832 master, three keys: rest at −135°, swings −160° and −110°, plus `_emission` in the Drive copy) and `etched_glass_grain` (4096² computed master, seed 720001, Worley cells of 14 px, luminance 0.5 ± 0.03, no runtime file). The Drive folder also has a ComfyUI `hero_etched_glass_grain_seam_00001_.png` (the library gap's candidate; whether it passes the 1:1 vetting is not checked here, it is for the build thread's `kit-and-prebuild-reuse-gate` vetting).

### 5-golden benchmark inspection (`tests/golden/images`, goldens opened at 1:1)

- **LiquidGlass** (`03_redline_strobe`): the gear lens is the one large bright object; the shift row is a separate lit strip. Match: the gear is brighter and larger than anything in either disc (tile edges at most 30% of the gear's luminance), and the lamps are a separate element never mistaken for the figure.
- **PorscheAnalog** (`02_mid_cruise`): one reading per pod, tabular figures, true black between pods, a lit hub. Beat its density: the discs hold no needle or scale; at least 30 px of black between the gear, the speed and each disc's lamp bracket (this layout: 34 px at the gear, section below).
- **BoschDdu** (`03_redline_strobe`): only the LED row strobes. Match: on the limiter only the ten lamps strobe; both rims hold a steady `shift` colour; tiles and the slide hold still.
- **Gt7HoodPro** (`hood_04_drift_braking`): frameless thin elements on black; gear and speed read as one pair. Match: gear and speed stand in one column on the centre line, no housing, no pad edge.
- **RetroCyber** (`02_mid_cruise`): the display technology drawn as it is (VFD segments, scanlines). Match it in material honesty for this dash: the rims are rendered machined rings and the tile edges are tapered lines that thin with the metric, never a flat uniform stroke.

### Kit & Prebuild Reuse Gate (read-only, pre-Penpot)

- `KPR1`: yes. `assets/clusters/hyperbolic_tiles/prebuild/` holds `manifest.json`, `README.md`, `sheet.png` and `sprites/disc_rim_ring_400_0..2.png`; `tools/asset-forge/src/prebuild/kits.rs` (line 794) has the `hyperbolic_tiles` kit; `mod.rs` still has `Scaffold::new` (line 23), so the dash is not started.
- `KPR2`: yes. `crates/fh6-kit/src/shape.rs` has `Shape::Arc`, `Shape::Line` and `Shape::Circle` (the tiling needs no more); `painter.rs`, `paint.rs` (blends `Normal`, `Add`, `Screen`, `Multiply`; no max), `anim.rs` (`Spring`, `Hysteresis`, `Strobe`), `math.rs`, `images.rs` for the rim sprite and the grain, `logo.rs` (`CarLogo`), `noise.rs`. The Möbius and tiling maths (f64 on the CPU) is new code, in the dash module.
- `KPR3`: yes. `common/mod.rs`: `ShiftLights` (with `draw_arc`, which the lamp brackets below use), `GearGlyph`, `SpeedReadout`; `common/tach.rs` `TachArc`, `common/hero_gear.rs`, `common/speed.rs`, `common/gball.rs` `felt_force`, `common/label.rs` (`micro_label`, `logo_zone`), `common/type_sets.rs` (`ABSTRACT`); `review.rs` states and sequence. Whether `TachArc` takes a 270° mirrored arc on a Ø416 rim is NOT ASSESSED; else `common/ribbon.rs`.
- `KPR4`: no for the rim ring beyond the sprite: the sprite is 416 px (a Ø400 face plus 8 px of ring each side); the 8 px width and the three keys are what main holds. Whether the swing keys are enough for the glance-to-glance light change is a board question.
- `KPR5`: yes for this stage. No new optical term is proposed; the disc faces are not glass.
- `KPR8`, `KPR9`: NOT ASSESSED (pre-cloud step).
- Missing, so the build thread must supply: the tiling generator and the Möbius re-centring (new code, section 4); a bespoke 4096² ComfyUI etched-glass macro (section 8's first gap; a candidate is on Drive); ten 28 px lamp lenses (section 8's second gap; `assets/clusters/hakosuka_s20/prebuild/sprites/jewel_lamp_28_*` exist but the note rejects the period jewel).

### Layout that is not the shared skeleton

The audit's skeleton is a centre object, gear and speed as bare text either side, a bead row above and a wordmark below. The brief's start (two discs at ±430, the gear between, a straight 760 × 28 lamp row at y −296, a wordmark/logo zone) keeps the lamp row and the pad-less gear and speed from that skeleton. **Our reading, proposed for the board:** the two discs are the figure and carry the revs (the 270° rims) and the shift lights (brackets hugging each disc); the gear is the tiling's own side count, so the numeral in the lane repeats what the discs show; there is no straight row and no wordmark.

Local px about the cockpit anchor (1920, 1835), y down; envelope x ±720, y −320 to +240; absolute positions in the 3840 × 2160 frame.

| Part | Local | Absolute | What it reads |
|---|---|---|---|
| Poincaré disc (rank 4), face Ø400 with the rim sprite (Ø416) | centre (−430, −40), x −630 to −230, y −240 to +160 | (1490, 1795), x 1290 to 1690, y 1595 to 1995 | the tiling in true angles; the plane slides in it |
| Klein disc (rank 4), same size, mirrored | centre (+430, −40) | (2350, 1795), x 2150 to 2550 | the same tiles as straight chords |
| Rev arcs (rank 3), 270° on each rim at R 200, lit from 6 o'clock up the outer side | the arc ends at the lane side, 3 o'clock | left from (−430, +160) abs (1490, 1995) | rpm by arc length, mirrored on both discs; the open 90° (lower lane-side quadrant) faces the gear |
| Rev numerals (Barlow Semi Condensed, cap 22), left disc only | on R 226 round (−430, −40), outer 180° and the crown, none within 20° of 6 o'clock | leftmost x −668 (abs 1252) | the car's scale; none on the right disc |
| Shift lamps (rank 1), Ø28, two brackets of five | on R 232 round each disc centre at 24° steps from the lane side (φ −48, −24, 0, +24, +48): left x −274.8, −218.1, −198, −218.1, −274.8 at y −212.4, −134.4, −40, +54.4, +132.4; right mirrored in x | left abs (1645, 1623), (1702, 1701), (1722, 1795), (1702, 1889), (1645, 1967); right x 2195, 2138, 2118, 2138, 2195 | a pair of parentheses ") (" round the gear lane; fill from both ends of each bracket toward the middle lamp at gear height; only they strobe |
| Gear (rank 1), Exo 2 800 cap 170 | centre (0, −70), y −155 to +15 | (1920, 1765), y 1680 to 1850 | the numeral; the same gear picks {p, q} in both discs |
| Speed (rank 2), tabular, Exo 2 300 cap 96 | (0, +110), y +62 to +158 | (1920, 1945), y 1897 to 1993 | one column with the gear, 47 px under it |
| Model labels (cap 16, Titillium Web) | (−430, +226) and (+430, +226), y +218 to +234 | (1490, 2061), (2350, 2061) | "Poincaré" and "Klein" |
| Logo zone (rank 5) | (0, +205), 160 × 36 | (1920, 2040) | brand or custom name, in the lane under the speed |

Clearances (**Computed**): rim sprite outer radius 208, so the lane-side rims stand at x ±222; the lamp at φ = 0 sits at x ±198 with edges ±184 to ±212, 10 px from the rim (232 − 14 − 208); the clear lane is x ±184, 368 px wide. A two-digit gear ("10") at cap 170 is about 300 px wide (estimate: digit about 0.62 em, em = 170 ÷ 0.7 = 243 px, 2 × 150) so 34 px stay to each lamp edge: **Our reading, to be measured with the font on the board**. Three-digit speed at cap 96 is about 250 px, ±125, 59 px clear. Lamp pitch: chord 2 × 232 × sin 12° = 96.5 px (arc 97.2). The rim sprite and rings reach x ±638; the numerals reach x −668 (left) while the core half-width at this height is about 640 (`fit.rs` values quoted in the Kaleidoscope section: 592 at −320, 640 at −75, 541 at +240), so the numerals can lie 28 px outside the scrim's dome: open question 3. Labels and logo lie within y +240.

How it differs from each sibling (briefs in CATALOG.md and the layout sections already in their RESEARCH.md):
- `VisionPetals` (brief): one centred glass flower round a core, a bead row at −296, an arc tach of R 246. Here: two flat discs of fine lines, no central figure, no row.
- `LiquidMorph` (proposed): a strand across the top at y −240 that is both tach and lamps, drops of Ø250 and 280 × 150 at (0, −40) and (±306, +70). Here: lamps are two brackets at the lane, nothing hangs from them, the readings are one column.
- `LorenzButterfly` (proposed): gear in the waist at (0, −20), a V of lamps over the wings, speed above the gear at −200. Here: two separate round figures, gear above speed, lamps as parentheses at the sides of the gear. Its own note names this dash as its closest thumbnail risk (two lobes about a centre gear); the tell is that the lobes here are filled discs of a fine mesh with a machined rim, not open loops.
- `SuminagashiMarble` (proposed): gear stone off centre at (−300, 0), lamps as a collar on the stone, speed at (+300, −30). Here: everything is symmetric about the centre line except the numerals.
- `KaleidoscopeMirror` (proposed): one Ø420 round body about (0, −45), gear in the core, a U arc at R 234 and a crown of lamps. Here: two bodies at ±430, the gear stands in the black between them, not in a figure.
- `GoldenAngle` (proposed): an elliptic seed field 1120 × 400 with a keyhole core at (0, −40), and florets on the upper rim. Here: two circles with a clear lane, no keyhole, lamps beside the gear.
- `HopfFibration` (proposed): gear and speed above one torus at (0, +30), a small base sphere at (−260, −205) and ellipse brackets at x ±540 to ±382. Here: two figures of equal size, gear and speed below each other, brackets that curve toward the lane (x ±198 to ±275), not around the figure.
- `FaradayMandala` (brief): one Ø760 dish, the gear on its post, a rim tach ring, a straight lamp row. Here: two Ø400 discs, no post, no straight row; the thumbnail risk is its hexagonal cells in third band, so keep the edges thin and the faces black.
- Thumbnail tells: two round meshes side by side, the left with curved lines and the right with straight ones, a bright gear and speed pair between them, framed by a ")" and a "(" of lamps, a lit rim arc rising on the outside of each disc.

### Open questions (97% rule: list, never guess)

1. **Rim arc geometry.** The brief says a 270° lit arc "filling from the bottom up the outer side"; where its open 90° sits, and whether the arc ends at 3 o'clock (assumed), is not stated. The board decides against the lamp brackets at the lane side.
2. **Gear and speed widths** (the 34 px clear on each side of "10" at cap 170) are estimated from a digit-width guess, not measured with the shipped font; the build thread measures them in Penpot.
3. **Scrim fit.** The numerals at R 226 reach x −668 against a core half-width of about 640: does the cockpit scrim cover them, or do they move inside the face? Check with `crates/fh6-core/src/fit.rs`.
4. **The lamp brackets** depart from the brief's straight row at −296: does the HMI lead confirm that two side brackets at gear height read as one shift strip in peripheral vision, and that filling from the bracket ends to the middle is outside-in?
5. **Rim sprite size.** The 416 px sprite fits a Ø400 face with an 8 px ring; confirm that the ring width and swing keys read at thumbnail size.
6. **Cut-off radius, ease, direction of the slide, colour, EVs and hypercycle** stay as in section 9 questions 1 to 7.
7. **NGA record.** The page gave HTTP 403 to an automated fetch on 2026-12-09, so its dimensions are not re-verified.
8. **`TachArc` reuse** for a 270° mirrored arc on a rim: not checked in code.

### What the build thread can skip

- Re-checking the benchmark's facts and Dunham's {p, q} statements for Circle Limit I to IV (done; section 1 and the note above).
- Re-computing section 4 and the catalog's maths row: R_h, corners, area, inradius, edge, angles, edge counts at rest, the slide ease table, the stacking angle, the Circle Limit III angle and the pixel scales (done; no change).
- Labelling every telemetry input against rule 1 (done).
- Fetching reference images (done: 38 files on D:, nothing new needed).
- The 5-golden benchmark inspection (lines above).
- The pre-Penpot reuse gate `KPR1` to `KPR3` and `KPR5` (above); `KPR4`, `KPR8` and `KPR9` remain.
- Proposing a layout that is not the shared skeleton (above; the board still decides it).
- Still to do in the thread: the open questions above, the `--stats` perf measurement, the matrix row update, the unit tests of section 4 (with the 202 bound), the ComfyUI texture and lamp lenses, and the Penpot board.
