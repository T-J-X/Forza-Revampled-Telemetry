# HopfFibration: research note

Build #67, catalog row 71, category Abstract, target `concept`, family Fluid / Generative, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used below: **Cited** means read on the named page on 2026-11-28 (link in section 10). **Computed** means worked out here with `python3 -I`, numpy 2.5 and scipy 1.18 from the catalog's formulas: fibres sampled at 360 to 2,000 points, projected, and circles fitted by least squares; the inputs and the numbers are given so the dash's unit tests can assert them. **Our reading** is a conclusion or idea for this dash, open to the direction check. Anything not confirmed says "unconfirmed" and what step 1 must check.

## 1. The real display or benchmark

A `concept` dash names one real object. **Ours is Niles Johnson's raytraced image "Hopf Fibration.png"** (Wikimedia Commons, 31 October 2012, re-uploaded at 9,920 × 8,816 px in 2020, CC BY 4.0), the lead picture of the Wikipedia article and a frame of his 2011 animation (**Cited**, Commons file page and nilesjohnson.net/hopf). It is the picture most people mean by "the Hopf fibration", which is why it beats the other candidates. Johnson made it in Sage and raytraced it in Tachyon; the full animation took "24 modern processors about 40 hours" (**Cited**, Commons summary quoting the production notes).

What makes it recognisable (**Cited** where marked, else **Our reading** from the image and the notes):
1. **Fibres drawn as solid, glossy tubes**, not lines, so light, shading and occlusion show which tube passes in front at every crossing. This is what makes the linking legible without any labels.
2. **One colour per fibre, taken from its base point**: the base point's a, b and c coordinates on the two-sphere are the red, green and blue values, scaled to avoid too many light colours (**Cited**, production notes, "Coloring").
3. **A small two-sphere beside the figure** with coloured base points, each matching the fibre drawn over it (**Cited**, the Commons description: "Some points on the two-sphere and their corresponding fibers"). Checked 2026-12-01 on the image: in the lead still the inset is a grey translucent sphere with three dark-blue axes and coloured *arcs* (paths of base points), not dots; the dots are in the animation frames (references 2c and 2e).
4. **Nested tori**: the fibres over circles of latitude form nested tori, and three circles on the sphere give "three linked tori" (**Cited**, nilesjohnson.net/hopf, "Things to look for").
5. **One straight fibre through the centre**, the circle through infinity (**Cited**, same page: "The only fiber that doesn't appear as a circle is the blue vertical line"). Checked 2026-12-01: that line is in the animation frames (reference 2e) but not in the 2012 lead still, whose fibre families are open bands (fibres over arcs), not closed tori (**Our reading** of the image).
6. **Every fibre links every other exactly once** (**Cited**, same page).

One departure is forced by the maths row, and the board must know it: **Johnson's picture is not a stereographic projection.** It uses a "modified stereographic projection to the unit ball", the inverse of the exponential map from the closed unit ball to S³ (**Cited**, production notes). Wikipedia's note on the same image: once space is compressed into a ball, "the loops are homeomorphic to circles, although they are not geometric circles" (**Cited**). This dash uses true stereographic projection from (0, 0, 0, 1), so every ring it draws is an exact circle and every family of rings is an exact torus or Dupin cyclide. The benchmark is therefore measured for its look (tubes, colour by base point, legible over and under, the base-sphere inset), not its geometry. Its light background (the 2020 upload "cropped out some white space", **Cited**, file history; step 1 confirms from the image) becomes OLED true black here.

A better geometric match exists as a diagram, not an object: Commons "Torus-vill-24.svg" (Ag2gaeh, CC BY-SA 4.0), a torus covered by Villarceau circles, is almost exactly this dash's woven torus. Corrected 2026-12-01: it shows **both** families (red and blue; its description reads "Torus mit zwei Scharen von Villarceau-Kreisen"), not one; the dash draws one family only, so compare against one colour of it. It is reference 4, used for the geometry check; Johnson's image stays the benchmark for the look. The key-ring model of the Hopf fibration (public-domain photo, reference 3) is the physical cue for "real rings linked through each other", with metal highlights at the crossings.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | The benchmark: Johnson's tube fibres, nested linked tori, the base-sphere inset, the central line | https://upload.wikimedia.org/wikipedia/commons/thumb/b/b9/Hopf_Fibration.png/3840px-Hopf_Fibration.png | https://commons.wikimedia.org/wiki/File:Hopf_Fibration.png |
| 2 | Johnson's animation page: frames, and three circles on the sphere with their three linked tori | page figures | https://nilesjohnson.net/hopf.html |
| 3 | Key-ring model: metal rings, pairwise linked | https://upload.wikimedia.org/wikipedia/commons/b/ba/Hopfkeyrings.jpg | https://commons.wikimedia.org/wiki/File:Hopfkeyrings.jpg |
| 4 | Torus with Villarceau circles of both families (red and blue; corrected 2026-12-01) | https://upload.wikimedia.org/wikipedia/commons/e/e0/Torus-vill-24.svg | https://commons.wikimedia.org/wiki/File:Torus-vill-24.svg |
| 5 | Both Villarceau families, and their true shape in the section plane | https://upload.wikimedia.org/wikipedia/commons/e/e6/Torus-vill-circles.svg | https://commons.wikimedia.org/wiki/File:Torus-vill-circles.svg |
| 6 | The four circles through one point of a torus | https://upload.wikimedia.org/wikipedia/commons/0/09/Torus-vill-point.svg | https://commons.wikimedia.org/wiki/File:Torus-vill-point.svg |
| 7 | A plane cutting the torus in a Villarceau pair (animated) | https://upload.wikimedia.org/wikipedia/commons/f/f1/Villarceau_circles.gif | https://commons.wikimedia.org/wiki/File:Villarceau_circles.gif |
| 8 | A torus swept by Villarceau circles (animated) | https://upload.wikimedia.org/wikipedia/commons/6/62/VillarceauTorus.gif | https://commons.wikimedia.org/wiki/File:VillarceauTorus.gif |
| 9 | The bitangent plane through a torus | https://upload.wikimedia.org/wikipedia/commons/8/80/Plan_tangent_a_un_tore.png | https://commons.wikimedia.org/wiki/File:Plan_tangent_a_un_tore.png |
| 10 | A Dupin cyclide (the tilted torus) | lead image | https://en.wikipedia.org/wiki/Dupin_cyclide |
| 11 | Clifford torus projected, becoming Dupin cyclides as the hypersphere turns | page figures | https://www.math.brown.edu/tbanchof/Beyond3d/chapter6/section08.html |
| 12 | Link diagrams with gaps for under-crossings | page figure | https://mathworld.wolfram.com/LinkDiagram.html |
| 13 | WOLED RWBG subpixel macro and edge fringing | page figures | https://pcmonitors.info/articles/qd-oled-and-woled-fringing-issues/ |

Drive `references` folder (with `SOURCES.md`; no image bytes saved, the PC fetches the URLs): https://drive.google.com/drive/folders/1ciYN60P1BwI8_iH9ffHdAJl-QlEfBc8d (parent `hopf_fibration`: https://drive.google.com/drive/folders/1FmoTQtScqUDaqQcxAy1Fx8Es3BQRyQ6v).

## 3. How the real thing behaves, with motion notes

The benchmark is a still frame of a choreographed animation: base points move along arc-length-parametrised paths on the sphere at uniform speed, and their fibres move with them (**Cited**, production notes, "Paths on the two-sphere"). Nothing in it reacts to input, so every state below is the brief's, made precise by the maths (**Our reading**, numbers **Computed** in section 4).

| State | What moves | What stays still | Timing |
|---|---|---|---|
| Start-up / greeting | Idea: θ eases from 0° to the idle 40°, so the sixteen rings unfold out of the unit circle (the near-pole fibre, which every torus encloses) into the thin idle torus | lamps dark, numerals fade in | 600 ms on `default` (T 0.237 s, ζ 0.9); proposal |
| Idle | nothing | everything: θ = 40°, no tilt, rings at their rest phase | static frame; the brief's "nothing moves" |
| Cruise | θ follows the revs; tilt follows the felt force | the 16-fold weave (no spin) | θ on `ribbon` (T 0.07 s, ζ 0.9); tilt on `gBall` (T 0.168 s, ζ 0.9) |
| Pull to the limiter | θ 40° to 110°: tube 0.364 to 1.428 units, ring 1.064 to 1.743, outer radius 1.428 to 3.172; the zoom follows θ | the box the figure fits (720 × 330) | live |
| Limiter | only the ten lamps strobe (10 Hz, 50% duty; 2 Hz breath in gentle mode); the rim arc holds steady `shift` | the figure (θ is clamped at 110°, so the limiter bounce does not move it) | TOKENS.md limiter rule |
| Gear change | every ring slides one place round the torus, a 22.5° turn of the sphere about the circle's axis | the torus's shape; the last frame equals the first | 300 ms on `snap` (T 0.102 s, ζ 1) |
| Braking, drift, lateral G | the circle tilts 25° per g toward the computed direction: the torus swells on one side; rings stay exact circles | ring count, ring colours | `gBall` spring |
| Reverse, neutral | θ from the revs as usual; no slide on N; R slides the other way (section 7) | | |
| Shut-down | θ eases back to 0°: the torus folds into the unit circle, then fades | | 600 ms, mirror of start-up |

## 4. The maths

**The model** (the catalog's row, checked against sources). Write a point of S³ as (z₁, z₂) with |z₁|² + |z₂|² = 1 and x₁ + ix₂ = z₁, x₃ + ix₄ = z₂. The Hopf map p(z₁, z₂) = (2z₁z̄₂, |z₁|² − |z₂|²) is Wikipedia's "Direct construction" formula exactly, and p⁻¹(m) is a circle because a common unit factor λ cancels (**Cited**, Wikipedia). Lyons uses the same map up to a permutation of coordinates and gives Hopf's original 1931 form in his 2022 errata (**Cited**, Lyons preprint). The catalog's fibre z₁ = cos(θ/2) e^(i(ξ+φ)), z₂ = sin(θ/2) e^(iξ) maps to (sin θ cos φ, sin θ sin φ, cos θ) for every ξ (**Computed**: largest error 5.6e-16 at θ 40° and 110°). Stereographic projection from (0, 0, 0, 1) is (x₁, x₂, x₃) ÷ (1 − x₄).

**Which pole gives the line.** θ = 0 (the "near pole", (0, 0, 1) on S²) has z₂ = 0, so its fibre is (cos, sin, 0, 0) and projects to the unit circle in the plane z = 0. θ = 180° (the "far pole", (0, 0, −1)) has z₁ = 0, so its fibre is (0, 0, cos ξ, sin ξ), which contains (0, 0, 0, 1) at ξ = 90° and projects to the z axis (**Computed**). The catalog's wording ("from a point on the fibre over the far pole") is right.

**Fibres and tori, all confirmed** (**Computed**, circle-fit residual below 3e-15 in every case):

| θ | fibre radius = ring R = 1 ÷ cos(θ/2) | tube r = tan(θ/2) | fibre centre's distance from axis | fibre's lean | outer R + r | inner R − r |
|---|---|---|---|---|---|---|
| 40° | 1.0642 | 0.3640 | 0.3640 | 20.000° | 1.4281 | 0.7002 |
| 90° | 1.4142 | 1.0000 | 1.0000 | 45.000° | 2.4142 | 0.4142 |
| 110° | 1.7434 | 1.4281 | 1.4281 | 55.000° | 3.1716 | 0.3153 |

- The ring radius is the distance from the axis to the centre of the tube's cross-section (the major radius): the fitted meridian circle in the (ρ, z) half-plane is centred at ρ = R, z = 0. R² − r² = 1 exactly.
- Each fibre is a Villarceau circle: radius R, centre offset r from the axis, plane turned by asin(r ÷ R) = θ/2. This is Wikipedia's Villarceau parametrisation (±r + R cos ϑ, √(R² − r²) sin ϑ, r sin ϑ) (**Cited**), with r ÷ R = sin(θ/2).
- New closed forms for tests: outer radius = tan(45° + θ/4) and inner = tan(45° − θ/4), so outer × inner = 1 (each torus is its own inverse in the unit sphere). At θ 40° the outer radius 1.4281 equals the tube radius at 110°, because both are tan 55°.
- The unit circle lies inside every untilted tube: its distance from the tube centre, R − 1, is below r for every θ in (0°, 180°) since 1 − cos(θ/2) < sin(θ/2). At 40° it sits 0.064 from the tube's centre line, deep inside, not "just inside". Under tilt it leaves the tube once τ > θ (possible at idle above 1.6 g); harmless, since it is a unit and not drawn.
- **The brief's numbers hold:** tube 0.36 and ring 1.06 at 40°, tube 1.43 and ring 1.74 at 110°, outer radius 1.43 to 3.17. No catalog correction is needed for this row.

**Tilt (Dupin cyclide), confirmed.** The circle of angular radius θ about a centre P that sits τ from the pole lifts to the tube of S³ radius θ/2 about the fibre over P (all points within 2e-4° of 20.000° at θ 40°, τ 25°, **Computed**), and Banchoff describes exactly this: turning the hypersphere under a fixed light gives "cyclides of Dupin" (**Cited**). Its meridian circles, projected and fitted, run from sin(θ/2) ÷ (cos(θ/2) + sin(τ/2)) to sin(θ/2) ÷ (cos(θ/2) − sin(τ/2)) to four decimals in six cases (**Computed**):

| θ, τ | thin | fat | ratio |
|---|---|---|---|
| 40°, 25° | 0.2958 | 0.4729 | 1.599 |
| 110°, 20° | 1.0963 | 2.0482 | 1.868 |
| 90°, 30° | 0.7321 | 1.5774 | 2.155 |
| 40°, 56.05° (cap) | 0.2426 | 0.7280 | 3.000 |
| 110°, 33.33° (cap) | 0.9519 | 2.8578 | 3.002 |

Why the formula holds (**Our reading**, consistent with the numbers): the fibre over P has x₄ = sin(τ/2) sin ξ, and a small sphere of angular radius α about a point with x₄ = c projects to a sphere of radius sin α ÷ (cos α − c); the extremes are c = ±sin(τ/2). The fat side is the meridian whose centre has x₄ = +sin(τ/2), the one nearest the projection point, so "the swollen side is where the circle comes nearest the far pole" is right. Wikipedia's elliptic-cyclide form agrees in kind: the two circles in the symmetry plane have radii d ∓ c (**Cited**).

- **Cap:** 2 asin(cos(θ/2) ÷ 2) gives 56.05° at idle and 33.33° at the shift point, ratio exactly 3. The circle's nearest approach to the far pole is 180° − θ − τ: 83.95° at idle and **36.67°** at the shift point, so the catalog's "at least 36°" holds. `spec.md` still says 15°: it is stale (the catalog wins).
- **Swell direction, now a constant:** with this parametrisation, tilting P toward azimuth ψ on S² puts the fat side at azimuth ψ + 90° in space, for θ 40° and 110° and ψ 0°, 90°, 180°, 270° (**Computed**). So to swell toward the felt force at azimuth ψ_f in the torus plane, tilt toward ψ_f − 90°. The sign depends on the orientation of ξ; the unit test pins it.
- **The 22.5° turn:** the lift (z₁, z₂) → (e^(iβ) z₁, z₂) fixes (0, 0, 0, 1), so untilted it is exactly a rotation of space by β about the axis (fibre 0 turned 22.5° lands on fibre 1 within 6e-16, **Computed**). Prefer it to the symmetric lift diag(e^(iβ/2), e^(−iβ/2)), which maps fibres to the same fibres but skates the sample points along each ring. Tilted, the lift is U D U† (U taking the pole to P), a Möbius map of space: fibre k lands on fibre k + 1 exactly (Hopf-map error 1e-15) but distances change (defect 0.16 at θ 40°, τ 25°). Rings on the fat side slide farther: mean point displacement fat ÷ thin is 1.17 at θ 40°, τ 25° and 2.42 at θ 110°, τ 33.3°.
- **Linking:** the Gauss linking integral (1,500-point polygons) gives +1.0000 for fibres (40°, 0°) and (40°, 180°), (40°, 0°) and (110°, 90°), (10°, 0°) and (170°, 0°), (90°, 0°) and (90°, 22.5°), with ξ increasing (**Computed**). Sources: "Each fiber is linked with each other fiber exactly once" (Johnson, **Cited**); the Hopf invariant is "an integer equal to the linking number of the inverse images of any two points", equal to 1 here (Urbantke, J. Geom. Phys. 46 (2003) 125-150, Appendix A.4, **Cited**); Urbantke also states the fibres are "Villarceau circles" on "a nested family of coaxial concentric tori" (section 2, **Cited**).

**On screen** (orthographic, 25° above the torus plane, 16 rings of 48 segments, fit to 720 × 330; **Computed**):

| State | 16-ring extent (units) | scale | ring radius | 48-gon sagitta | crossings |
|---|---|---|---|---|---|
| θ 40°, τ 0 | 2.856 × 1.626 | 203.0 px/unit | 216 px | 0.46 px | 282 |
| θ 75°, τ 0 | 4.056 × 2.585 | 127.7 | 161 px | 0.34 px | 288 |
| θ 110°, τ 0 | 6.343 × 4.330 | 76.2 | 133 px | 0.28 px | 294 |
| θ 110°, τ 33.3° | 7.996 × 6.171 | 53.5 | 68 to 170 px | 0.36 px | 294 |

The fit is always height-limited. Linking forces at least two crossings per pair (240 for 120 pairs); the figure has 282 to 306.

**Two findings for the brief's zoom** ("the zoom uses the figure's real extent, tilt included"):
1. During the slide the 16 rings' extent breathes (width 6.243 to 6.343 untilted at the shift point, 7.838 to 8.106 tilted), so a zoom fitted to the rings pumps on every gear change. Fit the continuous envelope instead (2.856 × 1.627 and 6.343 × 4.330 untilted), which the slide does not change.
2. Fitting the tilted figure changes the scale with the direction of the force: at 1 g (τ 25°) the scale runs from 77% to 120% of the untilted value at idle and from 73% to 91% at the shift point; at the cap it falls to 54% to 61%. A hard corner would shrink the torus by a quarter and fight the swell. Section 9, question 1.

**Values for the unit tests:** the Hopf map identity; near pole to the unit circle and far pole to the z axis; the table above (R, r, lean θ/2, centre offset r, R² − r² = 1, outer × inner = 1); the tilt table; caps 56.05° and 33.33° and nearest approach 36.67°; the swell at ψ + 90°; the turn maps fibre k to fibre k + 1 and is an isometry only at τ = 0; Gauss linking ±1.0000; every projected fibre a circle (residual below 1e-9) in both plain and tilted states.

**Drawing (knot gaps, depth, anti-aliasing, cost).**
- **Over and under:** a link diagram is "a sequence of segments with gaps representing undercrossings and solid lines overcrossings" (**Cited**, MathWorld). The brief's black edge under each light stroke makes that gap for free, if the strokes are drawn far to near. Sorting chunks of 8 segments by their mean depth puts the wrong strand on top at 12 of 282 crossings at idle and at 1 to 6 in the other states; chunks of 2 segments, or single segments, gave none in all six states tested (**Computed**).
- **Cost:** `Shape::Polyline` evaluates every segment over its whole bounding box (**Cited**, `docs/kit/README.md` and `sd_polyline` in `shape.wgsl`), so cost goes as bounding-box area × segments. As pixel-segment evaluations per pass, relative to the brief's 96 chunks of 8 at idle: chunks of 4 cost 0.34 ×, chunks of 2 cost 0.14 × (384 instances), single segments 0.07 × (768 instances); with a 24 px glow pad, chunks of 2 cost 0.45 ×; 24 rings in chunks of 2 cost 0.20 ×, 32 rings of 64 segments 0.26 × (**Computed** proxy). So finer chunks are both correct and cheaper; two passes of 384 instances and 2,304 points are far inside `MAX_INSTANCES` 16,384 and `MAX_POINTS` 16,384. The brief's 0.2 ms estimate is unconfirmed: step 1 measures with `--stats` against the 0.5 ms budget.
- **Joins:** round joins overlap where chunks meet; an additive glow pass would bead at every joint. Draw the light pass with a blend that does not add (max, or opaque over the black edge), and the glow as one soft pass per ring (**Our reading**).
- **WOLED:** the LG panels use a white subpixel and an RWBG order, and thin bright edges on black show a slender coloured fringe (**Cited**, PC Monitors). Keep ring cores at 3 px or more at 4K, the black edge 2 to 3 px wider each side, coverage computed in linear light, and avoid fully saturated primaries on the thinnest far strands (**Our reading**). Far strands dimmed toward black need the visual-review near-black stretch: WOLED steps near black.
- **Depth cues:** the brief's near-brighter and near-wider rule; add a gentle fall-off of the black edge's width with depth, so near crossings show the widest gap, as in a hand-drawn knot (**Our reading**).

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| θ (fatness, zoom) | `rpm`, `idle_rpm`, `Signals::shift_rpm` | verified | θ = 40° + 70° × clamp((rpm − idle) ÷ (shift − idle), 0, 1); `Signals` has one shift rpm (max × shift %), not per-gear thresholds as the brief says |
| Tilt τ and its direction | `g_lat`, `g_long` (felt force = minus the acceleration) | verified | τ = min(25° × \|g\|, cap(θ)); direction ψ_f − 90° (section 4); right = +x, forward = into the screen (far side) |
| Number beside the gear | `g_lat`, `g_long` | verified | \|g\| to one decimal, tabular |
| Near/far parallax | `g_lat`, `g_long` | verified | 4 px per g (`parallax` token) |
| Ring slide | `gear` | verified | ±22.5° on a change, 300 ms `snap` |
| Gear numeral | `gear` | verified | R and N as `Signals` encodes them |
| Speed | `speed` | verified | km/h or mph from `AppConfig` |
| Ring brightness | `throttle` | verified | brief's mapping, capped at 35% of the gear's luminance |
| Lamps, rim arc, limiter | `rpm`, `shift_rpm` | verified | shared shift stages and hysteresis |
| Ring hue (idea) | base longitude φ of each ring | computed from the model | colour law: hue for a model quantity; ramp from primary, secondary, accent |
| Optional | `orientation` (pitch, roll), `yaw_rate`, `tyre_combined_slip` | **unverified** under AGENTS.md rule 1 (not among the fields the golden packets cover; corrected 2026-12-01) | not needed; replacement: `g_lat` / `g_long` (verified, from acceleration); section 9 question 6 |

**What the game cannot send.** The benchmark is a picture, so no data is missing; the parts of it that are not car data are:
- **The base-sphere inset** (Johnson's small sphere of coloured dots). **Replacement ideas:** (a) **recommended:** a small rank-5 base sphere showing the actual circle (θ from the revs, tilted by the force) with sixteen dots in the rings' hues; it is the honest G-ball of this dash, and it explains the figure; (b) a single dot on that sphere for the felt force direction only.
- **Colour per base point** (RGB from a, b, c). **Ideas:** (a) **recommended:** hue by base longitude φ from the palette ramp, which the colour law allows, and which keeps the last frame of a slide equal to the first; (b) one palette hue, brightness by depth only, for the calm variant.
- **The line through infinity.** Not drawn: the tilt cap keeps every ring 36.67° or more from that fibre. **Idea:** draw the unit circle (the near-pole fibre) as a faint fixed hairline: it never moves, every ring links it, and it gives the eye a still reference in a moving figure.
- **The choreography** (base points gliding along paths). **Replaced** by telemetry: the revs move the circle's latitude, the force tilts it, and the gear slides the points along it.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** divide by max(shift − idle, 1); with shift ≤ idle hold θ at 40°.
- **12,000+ rpm and 4,500 rpm diesels:** θ is a fraction of the range, so the figure is the same; only the lamps' thresholds change.
- **EVs** (idle 0, one gear): θ starts at 40° with the car stopped; no slide ever; the start-up greeting still runs.
- **Reverse, neutral, gear above 10:** slide only on a real change between numbered gears or into R (backwards); none on N; gears above 10 slide as usual.
- **Units:** mph and km/h change the speed numeral only; hp or kW are not shown.
- **Limiter bounce of about 50 rpm a frame:** θ is clamped at the shift point, so the figure is still; lamps use the shared hysteresis.
- **Spikes, crashes, huge G:** clamp \|g\| at the cap's equivalent (2.24 g at idle, 1.33 g at the shift point) through the spring; NaN or infinite input holds the last good frame.
- **Airborne:** g near 0 lets the tilt relax; fine.
- **Stale or paused stream:** the app hides the dash; on return snap θ and τ to the new values, no slide.
- **Palette extremes and random palettes:** the hue ramp is built from the palette; red stays off the rings; the black edge is true black whatever the palette.
- **Font swap:** gear, speed and the g number sit on fixed centres, clear of the figure.
- **Cockpit only:** no hood variant in the catalog.
- **Reduced-flash mode:** only the lamps change (2 Hz breath); the slide is motion, not flash.
- **Colour-only cues and colour vision:** fatness and lean carry the information; hue is a bonus. The rim arc's `shift` colour is backed by the lamps' count.

## 7. Signature moments

**Limiter / shift strobe** (only the shift strip strobes: 10 Hz at 50% duty, 2 Hz breath in gentle mode):
- **L1 (recommended, the brief's):** the ten lamps strobe; the rim arc holds a steady `shift` colour; the figure stays still at its fattest.
- **L2:** L1, and the ring nearest the far pole (the fattest, at the swell) takes a steady `shift` edge while on the limiter, so the edge of the figure says "at the top" without flashing.

**Gear change:**
- **G1 (the brief's):** every ring slides one place, 22.5° about the circle's axis, 300 ms on `snap`.
- **G2 (recommended):** G1 with direction: upshifts slide forward, downshifts and R slide back; under tilt the Möbius slide runs up to 2.42 times faster on the fat side, which reads as the weave being pushed by the force.
- **G3:** G1 plus a Hopf band: each ring leaves two faint intermediate fibres for 150 ms. The fibres over an arc form an annulus "whose boundary circles are linked", a Hopf band (**Cited**, Johnson), so the after-image is exact maths, not a motion blur.

## 8. What it needs from the 4K library

From the PR #18 branch (`tools/asset-forge/src/prebuild/kits.rs`, read through the GitHub connector, since git commands were not available to this pass): **HopfFibration has no kit**; it is listed with the dashes that have "nothing layout-independent to make", "procedural only". There is no `assets/clusters/hopf_fibration/prebuild/manifest.json`.

Shared parts it can reuse: `jewel_lamp_28_off` and `_on` from the `hakosuka_s20` kit (28 px lenses made for 10 lamps on 740 × 28; this dash's strip is 760 × 28, so only the pitch differs), or `shift_led_32_*` if the board wants LED caps (32 px, too tall for a 28 px strip as drawn). The Exo 2 and Barlow Semi Condensed fonts are in `assets/fonts/`, so the MSDF atlases are a pipeline run.

LIBRARY GAP: soft glow sprite for the near side of a ring, 512 px master (128 px runtime), radially exact falloff with straight alpha, tinted by the kit; the brief gives it to ComfyUI, but a computed Gaussian with a halo is exact and cheaper (asset-forge computed).
LIBRARY GAP: the dim studio the rings "catch" (brief), a 4096 × 1024 seamless low-contrast softbox and floor environment band at no more than 3% luminance, so the near arcs pick up a faint reflection like the benchmark's glossy tubes; this is the dash's bespoke ComfyUI asset (ComfyUI SDXL).
LIBRARY GAP: a bespoke Blender asset, which the asset rules require while the brief says "Blender: none": a glossy tube cross-section lookup, 256 × 64, a lit cylinder rendered across its width at the rest key and two G-swing keys, so each ring shades as a solid tube like Johnson's raytrace (Blender, hero library). It needs the kit to map an image across a stroke's width; if `Paint::Image` cannot, a 512 px tube matcap is the fallback.

## 9. Departures and open questions for the board

1. **Zoom policy** (section 4). The brief's fit-with-tilt changes the scale by 73% to 120% at 1 g. Options: (a) **recommended:** scale from θ only, fitted to the untilted envelope, and give the swell 30% of headroom inside the 1440 × 560 envelope; (b) scale from θ and \|τ\| (worst direction), so direction never changes it; (c) halve the tilt gain to 12.5° per g (then 88% to 114% at idle and 89% to 103% at the shift point, at 1 g).
2. **Chunk size.** Chunks of 2 segments instead of 8: correct over and under at every crossing tested, and cheaper (section 4).
3. **Swell direction.** Tilt toward the force's azimuth minus 90°; the test pins the sign.
4. **Turn lift.** Use the lift that fixes the projection point, so the untilted slide is a pure rotation.
5. **Benchmark departures.** True stereographic projection (exact circles) instead of Johnson's ball projection; OLED black instead of a light ground; strokes with a tube lookup instead of raytraced tubes.
6. **Optional inputs.** Roll and pitch (decoded, offset confirmed at check C) could tilt the view instead of the parallax; lateral and longitudinal G are verified and read the same in steady corners.
7. **Ring hue by φ and the base-sphere inset** (section 5): the board checks the ramp against the colour budget and that red stays reserved.
8. **Stale `spec.md`:** it says the rim arc follows the figure and the tilt keeps rings 15° from the far pole; the catalog's fixed ellipse and 36° win.
9. **Per-gear thresholds.** The brief's "per-gear thresholds" need a learned table; `Signals` gives one shift rpm.
10. **Sibling separation.** `GoldenAngle` is a flat field of seeds in Fibonacci spirals; `KaleidoscopeMirror` is a dihedral mirror field of glass chips; `LorenzButterfly` is one open trajectory with two eyes; `HarmonographDrive` (Psychedelic) is a 2D ink curve on a table; `GeodesicWell` (Apple Vision) is a lattice dipping into a well in space. This dash is the only closed, woven, ring-shaped solid of interlinked circles. Thumbnail test: a doughnut of crossing rings with a dark hole, still at idle.

## 10. Sources

Mathematics
- D. W. Lyons, "An Elementary Introduction to the Hopf Fibration", Mathematics Magazine 76(2), 2003, 87-98; preprint with errata (2022): https://ar5iv.labs.arxiv.org/html/2212.01642 and https://arxiv.org/abs/2212.01642
- H. K. Urbantke, "The Hopf fibration - seven times in physics", J. Geom. Phys. 46 (2003) 125-150: https://users.fuw.edu.pl/~suszek/pdf/Urbantke2003.pdf
- Wikipedia, "Hopf fibration": https://en.wikipedia.org/wiki/Hopf_fibration
- Wikipedia, "Villarceau circles": https://en.wikipedia.org/wiki/Villarceau_circles
- Wikipedia, "Dupin cyclide": https://en.wikipedia.org/wiki/Dupin_cyclide
- T. Banchoff, Beyond the Third Dimension, ch. 6 s. 8, "Stereographic Projection from Four-Space": https://www.math.brown.edu/tbanchof/Beyond3d/chapter6/section08.html
- E. W. Weisstein, "Link Diagram", MathWorld: https://mathworld.wolfram.com/LinkDiagram.html
- Not opened: Penrose and Rindler, Spinors and Space-Time vol. 2 (Robinson congruence); arXiv:0808.3089 (Hopf fibration conventions): https://arxiv.org/pdf/0808.3089; 3D-XplorMath linked tori: https://www.math.uci.edu/~vmm/Surface/hopf_fibered/hopf_fibered.html

Benchmark and figures
- N. Johnson, "Hopf Fibration Video" (2011): https://nilesjohnson.net/hopf.html; production notes: https://nilesjohnson.net/hopf-production.html; talk slides: https://nilesjohnson.net/notes/Hopf-fib-vis.pdf
- Wikimedia Commons: https://commons.wikimedia.org/wiki/File:Hopf_Fibration.png, https://commons.wikimedia.org/wiki/File:Hopfkeyrings.jpg, https://commons.wikimedia.org/wiki/Category:Hopf_fibration, https://commons.wikimedia.org/wiki/Category:Villarceau_circles

Display
- A. Simmons, "QD-OLED and WOLED Fringing Issues", PC Monitors: https://pcmonitors.info/articles/qd-oled-and-woled-fringing-issues/

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, Abstract note, maths row), `CLUSTER_PROMPT.md`, this module's `spec.md`, `docs/design/families/fluid-generative.md`, `data/design_tokens.json` (springs), `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/cluster.rs` (`Signals`), `crates/fh6-kit/src/scene.rs` (limits), `crates/fh6-kit/src/shaders/shape.wgsl` (`sd_polyline`), `docs/kit/README.md`, PR #18 branch `tools/asset-forge/src/prebuild/kits.rs`.

## Research-ahead check (orch-abstract, 2026-12-01)

Run by the Abstract orchestrator's research agent before the dash thread starts, under `D:\FH6\orchestrators\abstract\RESEARCH_AGENT_BRIEF.md`. Findings and yes/no only. The arithmetic was re-run independently in Node (double precision, script kept outside the repo); no cargo build, no GPU, no Penpot.

### What changed and why

1. **Benchmark description (section 1, items 3 and 5), corrected in place.** The lead still (Commons, 9,920 × 8,816, opened at 3840 px) shows a grey translucent base sphere with three dark-blue axes and coloured **arcs** on it, not dots, and no vertical line; its fibre families are open bands over arcs, not closed tori. The dots and the straight fibre are in the animation frames (references 2c, 2e). **Cited** (the image and the Commons page, 2026-12-01).
2. **Production facts, re-sourced.** "Sage", "Tachyon" and "24 modern processors about 40 hours" are quoted on the Commons file page from an older text of `hopf.html`; neither the current `hopf.html` nor `hopf-production.html` carries the render-time sentence or the word Tachyon (checked 2026-12-01). **Cited** (Commons, quoting Johnson). The projection is confirmed on `hopf-production.html`: f = r ÷ √(1 − w²) · (x, y, z) with r = arccos(w) ÷ π, the inverse of the exponential map from the ball to S³, and the Hopf map is q k q⁻¹ on unit quaternions. **Cited.**
3. **Licences.** Commons file: CC BY 4.0 on the page (its structured data also lists CC BY-SA 3.0). Upload history: 737 × 665 on 31 Oct 2012; 10,800 × 10,800, then 9,920 × 8,816 ("cropped out some white space") on 6 Jul 2020. **Cited.** Johnson's site is **CC BY-NC 4.0**, so frames 2a to 2e are reference only, never shipped or traced.
4. **Reference 4 (Torus-vill-24) shows both Villarceau families**, red and blue, not one (its own description; corrected in sections 1 and 2). **Cited.**
5. **Optional telemetry marked unverified** (section 5): orientation, yaw rate and tyre slip are not among the AGENTS.md rule 1 fields; replacement `g_lat` / `g_long`. Every input the brief uses is verified: rpm, idle rpm and max rpm (the three RPMs), `shift_rpm` (derived in `Signals` from max rpm and the config's shift %), `g_lat` / `g_long` (from acceleration), speed, gear and throttle. `docs/TELEMETRY_USAGE_MATRIX.md` (line 193) lists only `rpm`, `max_rpm`, `gear`, `speed` for this dash; the build thread adds idle and shift rpm, acceleration and throttle in its own commit (G2, G3).
6. **Section 4, "Joins": the kit has no max blend.** `BlendMode` is `Normal`, `Add`, `Screen` or `Multiply` (`crates/fh6-kit/src/paint.rs`). The light pass is therefore `Normal` (opaque over the black edge), the only non-additive choice; the glow stays one soft pass per ring.
7. **Section 8, the studio gap is partly closed.** `PREBUILD.md` (line 25) says HopfFibration reuses the `liquid_glass` studio plate (seed 77203; `assets/clusters/liquid_glass/studio_env.png`), so the "dim studio" is not a new ComfyUI asset unless the board finds the plate wrong at no more than 3% luminance. The tube-shading fallback can be `assets/clusters/kinetic_liquid_metal/prebuild/computed/chrome_matcap.png` instead of a new 512 px matcap.
8. **Every maths number re-computed; no change.** Hopf identity error 1.05e-15. Projected fibres fitted as circles, residual at most 2.4e-15 (**Computed**):

| θ | fibre R = 1 ÷ cos(θ/2) | centre offset = tan(θ/2) | lean | inner = tan(45° − θ/4) | outer = tan(45° + θ/4) | R² − r² |
|---|---|---|---|---|---|---|
| 40° | 1.0642 | 0.3640 | 20.000° | 0.7002 | 1.4281 | 1.000000 |
| 90° | 1.4142 | 1.0000 | 45.000° | 0.4142 | 2.4142 | 1.000000 |
| 110° | 1.7434 | 1.4281 | 55.000° | 0.3153 | 3.1716 | 1.000000 |

   - Tilt: (40°, 25°) thin 0.2958, fat 0.4729, ratio 1.599; (110°, 20°) 1.0963, 2.0482, 1.868; (90°, 30°) 0.7321, 1.5774, 2.155. Worked: sin 20° = 0.34202, cos 20° = 0.93969, sin 12.5° = 0.21644; 0.34202 ÷ (0.93969 + 0.21644) = 0.2958 and 0.34202 ÷ (0.93969 − 0.21644) = 0.4729.
   - Caps: 2 asin(cos 20° ÷ 2) = 2 asin(0.46985) = 56.05°, fat ÷ thin 3.000; 2 asin(cos 55° ÷ 2) = 2 asin(0.28679) = 33.33°, 3.000. Nearest approach to the far pole 180 − 110 − 33.33 = 36.67°. The cap in g at 25° per g: 56.05 ÷ 25 = 2.24 g and 33.33 ÷ 25 = 1.33 g.
   - The 22.5° lift on z₁ maps fibre 0 onto fibre 1 (error 4.6e-16). Gauss linking with 600-point polygons: (40°, 0°)–(40°, 180°), (40°, 0°)–(110°, 90°) and (90°, 0°)–(90°, 22.5°) all give +1.0000.
9. **Formulas checked against sources.** Wikipedia's direct construction p(z₀, z₁) = (2z₀z̄₁, |z₀|² − |z₁|²), the same map as section 4 with indices shifted; the fibre through the projection point becomes a straight line; fibres over a latitude are linking Villarceau circles on nested tori. The Villarceau parametrisation (±r + R cos ϑ, √(R² − r²) sin ϑ, r sin ϑ): radius R, offset r, turned asin(r ÷ R). **Cited** (Wikipedia "Hopf fibration" and "Villarceau circles", 2026-12-01).

### 5-golden benchmark inspection (`tests/golden/images`, opened at 1:1)

- **LiquidGlass** (`03_redline_strobe`): the gear lens is the one large bright object, and the shift row is a separate lit strip. Match: the gear brighter and larger than any ring (rings at most 35% of the gear), and the lamps an element that is never mistaken for the figure.
- **PorscheAnalog** (`02_mid_cruise`): one reading per pod, tabular figures, a lit needle hub, true black between the pods. Beat its density: one figure, and at least 30 px of black between the gear, speed and the figure.
- **BoschDdu** (`03_redline_strobe`): only the LED row strobes; everything else holds. Match: on the limiter only the ten lamps strobe; the figure and the tach arc hold still (θ clamped at 110°).
- **Gt7HoodPro** (`hood_04_drift_braking`): frameless, thin elements on black, gear and speed read as one pair. Match: gear and speed side by side at one height, no housing round the figure.
- **RetroCyber** (`02_mid_cruise`): the display technology drawn as it really looks (VFD segments, ghost 888). Match it in material honesty for this dash's own technology, the raytraced tube: rings shaded as solid glossy tubes with true over/under gaps, not flat hairlines.

### Kit & Prebuild Reuse Gate (pre-Penpot, read-only)

- `KPR1`: yes. No `assets/clusters/hopf_fibration/` folder and no `manifest.json` on this head; `tools/asset-forge/src/prebuild/kits.rs` lists HopfFibration among the dashes with no kit; `PREBUILD.md` line 25 says it reuses the `liquid_glass` studio plate (seed 77203). The Drive `hopf_fibration/references/` folder was read (the same files as `D:\FH6\dashes\hopf_fibration\research\references\` before this pass).
- `KPR2`: yes. Rings: `Shape::Polyline` (`painter.rs`; `sd_polyline` in `shape.wgsl`). Glow: `bloom.wgsl`, or one soft polyline pass. Blend: `Normal` and `Add` (`paint.rs`; no max). Springs `ribbon`, `gBall`, `snap`, `default` and the limiter: `anim.rs` (`Spring`, `Hysteresis`, `Strobe`, `StrobeClock`). Hue ramp: `color.rs` (`Oklch`) with the palette. Camera: a fixed orthographic 25° view needs only a 3 × 3 rotation, so `perspective.rs` (`Camera25`) is not needed. Logo: `logo.rs` (`CarLogo`) through `common/label.rs` `logo_zone`. Real tube meshes: the mesh pass exists (`mesh.rs`, `mesh.wgsl`); whether it takes geometry rebuilt each frame is NOT ASSESSED (open question 4).
- `KPR3`: yes. `common/mod.rs` `ShiftLights`; `common/hero_gear.rs` `HeroGear`; `common/speed.rs` `TabularSpeed`; `common/tach.rs` `TachArc` (whether it takes an elliptic path is not checked; else `common/ribbon.rs` `PathRibbon`); `common/gball.rs` `felt_force` and `GBall` (its spring and force vector feed the tilt; its `draw_meter` look is not used); `common/label.rs` `micro_label` and `logo_zone`; `common/type_sets.rs` `ABSTRACT`; `housing.rs` `default_for` (no housing); `review.rs` `STATES`, `sequence_frame`, `Driver`.
- `KPR5`: yes for this stage. Departures that will need a written justification: a tube lookup mapped across a stroke's width (no stroke-width mapping for `ImagePaint` was found; NOT ASSESSED in code). No new optical term is proposed.
- `KPR4`, `KPR8`, `KPR9`: NOT ASSESSED (pre-cloud step).
- Finding: `assets/clusters/hakosuka_s20/prebuild/sprites/jewel_lamp_28_on_0.png` and `jewel_lamp_28_off_0..2.png` exist if the board wants lens lamps (open question 6).

### Layout that is not the shared skeleton

The skeleton is a centre object, gear and speed as bare text either side, a bead row above and a wordmark below. The brief's start (a straight lamp row at −300, gear and speed above the figure, the felt force as a bare number at the left) already keeps the readings off the figure's flanks, but its straight lamp row and bare number are skeleton parts. **Our reading, proposed for the board:** take the benchmark's own composition, Johnson's figure plus its base-sphere inset (a fibre bundle and its base), and make the frame round the figure the instrument.

Local px from the cockpit anchor (1920, 1835), y down; envelope x ±720, y −320 to +240. Absolute positions in the 3840 × 2160 frame in the second column.

| Part | Local | Absolute | What it reads |
|---|---|---|---|
| Gear (rank 1), Exo 2 800 cap 150 (or the Abstract set, question 2) | centre (0, −205), y −280 to −130 | (1920, 1630), y 1555 to 1705 | on the torus's axis, above the figure on true black |
| Speed (rank 2), tabular, cap 84 | x +172 to +328, centred on y −205 | x 2092 to 2248, y 1588 to 1672 | beside the gear at the same height: the GT7 glance pair |
| Base sphere (Ø170) | centre (−260, −205), x −345 to −175 | (1660, 1630), x 1575 to 1745 | Johnson's inset made an instrument: the live circle on S² at θ from the revs, tilted by τ from the felt force, its 16 base points in the rings' hues; the honest G-ball. \|g\| to one decimal, cap 36, right-aligned at x −370 (abs 1550) |
| Torus (rank 4), untilted envelope fitted to 640 × 280 | centre (0, +30), y −110 to +170 | (1920, 1865), x 1600 to 2240, y 1725 to 2005 | fatness is the revs, the swell is the felt force, the slide is the gear change. Height-limited: 172 px per unit at idle (491 × 280) and 64.7 at the shift point (410 × 280) |
| Instrument ellipse | centre (0, +30), a 540, b 200 | centre (1920, 1865) | one fixed ellipse round the figure that never follows it |
| Tach (rank 3) | the lower half of the ellipse, 9 → 6 → 3 o'clock, 1,225 px long, bottom at y +230 | bottom (1920, 2065) | lit from the left; numerals cap 24 inside the arc, only in its lower third, clear of the torus |
| Shift lamps (rank 1), Ø28, two brackets of five | the upper ends of the same ellipse, φ 180° → 135° at equal arc length (pitch 56.0 px): (−540, +30), (−521, −22), (−481, −61), (−433, −89), (−382, −111), mirrored on the right | left (1380, 1865), (1399, 1813), (1439, 1774), (1487, 1746), (1538, 1724); right at x 2460, 2441, 2401, 2353, 2302, same y | fill from 9 and 3 o'clock up toward the gear, both sides at once; only they strobe. Arc and brackets close round the figure except at the top, where the readings sit |
| Logo zone (rank 5) | x +470 to +690, y −300 to −250 | x 2390 to 2610, y 1535 to 1585 | no wordmark under the figure |

Clearances (**Computed**): gear bottom to the torus fit box 20 px (raise the gear to −215 if the blur gate wants 30); top lamp centre to the base sphere's centre 154 px, so 55 px between their edges (154 − 85 − 14); the outer lamp's inner edge at x ±526 against a 30% swell of the 320 px half-width (416 px) at the torus's widest row, 110 px.

How it differs from each sibling (their briefs in CATALOG.md, and the layout sections already in their RESEARCH.md):
- `VisionPetals` (brief): gear on a core in the flower's middle, a straight bead row at −296, an arc of radius 246 over the top. Here the gear is outside the figure, the lamps are brackets on an ellipse, and the tach runs under the figure.
- `LiquidMorph` (proposed): a strand of drops across the top that is both tach and lamps, with the readings hanging from it. Here the lamps rise from the sides and the tach is underneath.
- `LorenzButterfly` (proposed): gear in the butterfly's waist, lamps on a V over the wings, speed above the gear. Here gear and speed share one line above the figure, and the lamps are the ends of an open ellipse.
- `SuminagashiMarble` (proposed): gear stone at (−300, 0) as the ink's source, lamps as a collar on it, speed downstream at the right. Here everything is symmetric about the axis except the small base sphere.
- `KaleidoscopeMirror` (brief): a Ø380 eyepiece with the gear on its core, an arc over the top, speed and force at ±390. Here no circle frames the figure, and the force is a sphere, not a number.
- `GoldenAngle` (brief): an elliptic seed field with the gear on a core and pads at ±330. Here the ellipse is an instrument line round empty black, and nothing sits on the figure.
- `HyperbolicTiles` (brief): two discs at ±430 with the gear between them. Here one figure and one small sphere, at different sizes and heights.
- `FaradayMandala` (brief): one Ø760 dish, the gear on its post, a rim tach, a straight lamp row. Here the gear is above, the tach is an open lower arc and the lamps are side brackets.
- Thumbnail tells: a woven doughnut on black, a small sphere at upper left, a bright gear-and-speed pair at top centre, and a lit lower arc whose ends turn up into lamp brackets.

### Open questions (97% rule: listed, not guessed)

1. **Zoom policy** (section 9, question 1) is still open; this layout assumes option (a), θ only, with 30% swell headroom.
2. **Typefaces:** the brief's Exo 2 and Barlow Semi Condensed against the Abstract type set in `common/type_sets.rs` (Jost, IBM Plex Sans Condensed, IBM Plex Mono, STIX Two Text, Syne). Which wins?
3. **Lamp brackets** depart from the brief's straight row at −300: the HMI lead confirms that two side brackets read as one shift strip in peripheral vision, and the fill direction (from 9 and 3 o'clock up toward the gear).
4. **Tubes:** polylines with a tube lookup, or real tube meshes through the mesh pass (the category's rule 6, "complex geometry is real geometry")? Whether `mesh.rs` takes geometry rebuilt every frame without per-frame allocation is not checked.
5. **Base sphere:** may it replace the brief's felt-force number at the left, and may its dots carry the rings' hues, given that the colour law limits hue changes to the rank-4 figure?
6. **Borrowing `hakosuka_s20`'s jewel lamps** across dashes, or procedural lamps.
7. **Elevation:** at 25° the fit is height-limited (the figure is 410 to 491 px wide in a 640 px box). A lower view, for example 18°, widens it; the board picks, and the over/under chunk test of section 4 is re-run at that angle.
8. **Three stray files:** `ref_04_torus_villarceau_24.svg`, `ref_05_torus_villarceau_circles.svg` and `ref_06_torus_villarceau_point.svg` in the D: references folder are Wikimedia "429 Too many requests" pages (3,512 bytes each) from a failed fetch in this pass. Nothing is deleted without TJX's yes, so they stay, marked in that folder's `SOURCES.md`; use the `.png` renders of the same files.

### What the build thread can skip

- Re-checking the benchmark's facts, dates, licences and projection against Commons, `hopf.html` and `hopf-production.html` (done; corrections in sections 1 and 2 and above).
- Re-checking the Wikipedia formulas: the Hopf map, the line through the projection point, the Villarceau parametrisation (done).
- Re-computing section 4 and the catalog's maths row: radii, offsets, leans, inner and outer radii, the tilt table, caps, nearest approach, the 22.5° turn and Gauss linking (done; no change).
- Labelling every telemetry input against rule 1 (done; the optional inputs are unverified and not needed).
- Fetching the reference images (done: `D:\FH6\dashes\hopf_fibration\research\references\`, nine new image files, logged in its `SOURCES.md` and `FETCHED.md`).
- The 5-golden benchmark inspection (lines above).
- The pre-Penpot reuse gate `KPR1` to `KPR3` and `KPR5` (above); `KPR4`, `KPR8` and `KPR9` remain for the pre-cloud step.
- Proposing a layout that is not the shared skeleton (above; the board still decides it).
- Still to do in the thread: the open questions above, the `--stats` perf measurement (section 4), the matrix row update, and the unit test that pins the swell direction's sign.
