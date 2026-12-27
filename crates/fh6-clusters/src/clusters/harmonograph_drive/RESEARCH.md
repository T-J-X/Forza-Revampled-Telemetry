# HarmonographDrive: research note

Build #41, catalog row 48, category Psychedelic, target `concept`, family Fluid / Generative, view cockpit. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels used below: **Cited** means read from the named source on 2026-11-28 (link in section 10). **Computed** means worked out here with `python3 -I` and numpy/scipy from cited constants; inputs and numbers are given so the unit tests can assert them. **Our reading** is a conclusion or idea for this dash, open to the direction check.

Rechecked 2026-12-01 by the orch-psychedelic pre-build check (section 11): every Cited fact of sections 1 and 4 was opened again at its source, and every Computed value was worked out again (in a scratch script outside the repo, not with python). Corrections are marked "(2026-12-01)" where they stand.

## 1. The real display or benchmark

**The benchmark is Joseph Goold's harmonograph figure RS.11169 (Royal Society archive MM/22/85), ca. 1901**: "Overlapping spiral curves showing interference patterns made by a twin elliptic pendulum harmonograph", ink on paper, 114 mm high by 76 mm wide, one of three specimens sent out in an envelope with Goold's pamphlet "Sound-Curve Tracings" (**Cited**, Royal Society Picture Library). The Royal Society's librarian describes the machine from the pamphlet's sketch: one pendulum guides the pen across paper mounted on a support moved by a second pendulum (**Cited**, Royal Society blog "Swinging art"). Goold co-wrote *Harmonic Vibrations and Vibration Figures* (Newton and Co., 1909) (**Cited**, same two sources). (2026-12-01) The full author list is Joseph Goold, Charles E. Benham, Richard Kerr and L. R. Wilberforce (**Cited**, Baez's harmonograph page, which links a scan of the book). A. Williams, *Things to Make* (1913), shows "Goold's Twin Elliptic Pendulum Hamonograph" as its fig. 169 and describes gimbals "giving motion in all directions" (**Cited**, chestofbooks.com reprint). That each of Goold's two pendulums traces an ellipse, which is what makes the rotary model fit, is **Our reading** from the name and the gimbals; the book's own twin-elliptic chapter was not read (its PDF is over 10 MB and would not load). The build thread can confirm it from the scan's plates. The figure's credit line is "©The Royal Society": it is a reference to look at, not to copy.

**Blackburn pendulum** (the brief's reference, 2026-12-01): a bob hung from a Y (V-shaped) pair of strings, so it swings with two different periods at right angles and traces a Lissajous-like path; named after Hugh Blackburn, who described it in 1844, though James Dean devised it in 1815 and Nathaniel Bowditch analysed it the same year (**Cited**, Wikipedia "Harmonograph"; Whitaker, *Am. J. Phys.* 59 (1991) 330). Blackburn's bob let sand run out through a hole (**Cited**, same). It is one bob, damped by friction, so its figure is only an approximate Lissajous curve (**Cited**, Wikipedia "Lissajous curve"). It is the ancestor, not the benchmark: it cannot draw a rosette.

The hardware reference is the **Newton & Co. harmonograph of 1909** in the Science Museum (object 1909-192): two pendulums on a three-legged wooden stand, a sliding-ball extension on one pendulum, heavy sliding weights with screw clamps, and a glass writing pen, in brass, mahogany, cast iron, ivory and glass, 1180 × 660 × 430 mm; "The pen is lowered carefully to the table", and the swing is tuned by "the number and position of the weights" (**Cited**, Science Museum Group). Goold's machine and this one come from the same firm and book. (2026-12-01) The museum's text also says "the pen and drawing table swing at right angles to each other" (**Cited**): the Newton machine is a **lateral** two-pendulum harmonograph, not a twin elliptic one. Take its materials (brass weights, clamp screws, glass pen) from it, not its figure. Its image is CC BY-NC-SA 4.0 (**Cited**).

What makes the benchmark recognisable (**Our reading**, from the descriptions and checked against the maths in section 4):
1. **One continuous thin line**, never lifted, so every crossing is the same stroke.
2. **Spirals that close in toward the centre** as the swings die away; line spacing widens where the damping is strong (Kenyon: if damping "is too large, the lines drawn by the pen are too far apart, and the figure is uninteresting", **Cited**).
3. **Interference**: where nearly equal frequencies beat, the turns crowd into moiré bands (Goold's caption says "interference patterns", **Cited**; Sims: slightly different frequencies make the pattern "slowly change from circles to lines and back again as it decays, which will give eye-like designs", **Cited**).
4. **Rotational symmetry from the frequency ratio** in rotary and twin-elliptic machines: a 3:2 ratio "often results in 5-pointed stars and a 4:3 ratio tends to give 7-pointed" ones (**Cited**, Sims); Ashton's book shows "the octave as triangle, the fifth as pentagram" (**Cited**, publisher's description).
5. **A small card**: 114 × 76 mm is a 3:2 card (**Computed**, 114/76 = 1.500).

**The light, for an OLED (Our reading, from a cited precedent).** Tisley and Spiller's lecture harmonograph (described by Tisley in 1873) drew with a stylus that "scrapes the carbon from the surface of a smoked glass plate" on a built-in projector, so "the audience saw a black screen on which a white line traced out the harmonic figure" (**Cited**, Kenyon College Early Apparatus). That is the dash's look: a white-to-primary line on true black, with the card's surface as soot on glass rather than white paper. A modern match is the silver gel pen on black paper that Sims recommends (**Cited**).

No better real target was found: an oscilloscope Lissajous (the brief's other reference) is undamped and does not spiral, and a rose-engine guilloché dial is cut, not drawn.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK: Goold harmonograph figure, ca. 1901, MM/22/85 | not known | https://pictures.royalsociety.org/image-rs-11169 |
| 2 | Goold specimens MM/22/84 and /86, and the pamphlet sketch MM/22/83 | not known | https://royalsociety.org/blog/2015/07/swinging-art/ |
| 3 | Two more "Harmonograph figure" entries (not opened) | not known | https://pictures.royalsociety.org/image-rs-11170, https://pictures.royalsociety.org/image-rs-11167 |
| 4 | Newton & Co. harmonograph, 1909 | https://coimages.sciencemuseumgroup.org.uk/128/977/large_1909_0192.jpg | https://collection.sciencemuseumgroup.org.uk/objects/co60159/harmonograph-by-newton-1909 |
| 5 | Donkin's harmonograph, 1871 to 1873 | not known | https://collection.sciencemuseumgroup.org.uk/objects/co60268/donkins-harmonograph |
| 6 | Harmonograph at Questacon (machine) | https://upload.wikimedia.org/wikipedia/commons/c/c9/Harmonograph.jpg | Commons file page |
| 7 | Scan of a lateral harmonograph drawing | https://upload.wikimedia.org/wikipedia/commons/5/57/Harmonograph_2.jpg | Commons file page |
| 8 | Benham's harmonograph, 1913 engraving | https://upload.wikimedia.org/wikipedia/commons/c/ca/Benham_harmonograph.png | Commons file page |
| 9 | "Harmonogram 1, Cosmic Egg" | https://upload.wikimedia.org/wikipedia/commons/8/8d/Harmonogram_1%2C_Cosmic_Egg.jpg | Commons file page |
| 10 | Harmonograph pendulum drawing apparatus (machine) | https://upload.wikimedia.org/wikipedia/commons/d/d3/The_Harmonograph_Pendulum_Drawing_Apparatus.jpg | Commons file page |
| 11 | Blackburn pendulum Lissajous figure in sand | https://upload.wikimedia.org/wikipedia/commons/d/d2/Lissajous_figure_-_sand_on_paper.jpg | Commons file page |
| 12 | Lissajous table by ratio and phase | https://upload.wikimedia.org/wikipedia/commons/1/12/Lissajous_phase.svg | Commons file page |
| 13 | 1:3 Lissajous on an X-Y oscilloscope | https://upload.wikimedia.org/wikipedia/commons/4/46/Lissajous-Figur_1_zu_3_%28Oszilloskop%29.jpg | Commons file page |
| 14 | Lissajous 3:2 and 5:4 | https://upload.wikimedia.org/wikipedia/commons/1/1f/Lissajous_curve_3by2.svg, https://upload.wikimedia.org/wikipedia/commons/4/4a/Lissajous_curve_5by4.svg | https://en.wikipedia.org/wiki/Lissajous_curve |
| 15 | Three-pendulum rotary results (eyes, 5- and 7-point stars, silver on black) | not known | https://karlsims.com/harmonograph/ |

Drive `references` folder: https://drive.google.com/drive/folders/1zMZR4_ZD4xk8jBBjenTqfkBWMUaloqFA (holds `SOURCES.md` with every URL and licence; no image bytes were saved, the PC fetches the direct URLs). Step 1 should get a direct image of RS.11169 (the benchmark) from the picture library viewer.

(2026-12-01) The working list for the board is now `D:\FH6\dashes\harmonograph_drive\references\SOURCES.md`: 12 entries with what each shows, its licence as the source states it, and what the board takes from it. Licences checked there: Harmonograph_2.jpg GFDL / CC BY-SA 3.0 / CC BY 2.5; Questacon Harmonograph.jpg public domain; Benham_harmonograph.png public domain (Williams, *Things to Make*, 1913, fig. 170); the sand Lissajous CC BY-SA 4.0; the 1:3 oscilloscope photo GFDL / CC BY-SA 3.0; Newton & Co. CC BY-NC-SA 4.0. The Royal Society figures and Sims's drawings are all rights reserved: look, never copy. RS.11169's page gives no direct image URL. No openly licensed photo of a rotary rosette was found. No file was downloaded.

## 3. How the real thing behaves, with motion notes

A harmonograph has no car states, so each car state is mapped to what the machine does (**Our reading** unless marked).

| State | The machine | The dash |
|---|---|---|
| Start-up | Weights are set, pendulums pulled aside and released, then the pen is lowered (**Cited**, Newton & Co. page). | The pen touches down: the current gear's figure draws itself outside-in over about 400 ms (real drawings start on the large outer turns and end at the centre, because amplitude only decays). |
| Idle | A finished card: nothing moves. | Frozen figure, arcs at idle fill. Family rule: idle is still. |
| Cruise | Same. | Frozen. The figure moves only when the tyres slip (section 5). |
| Pull to the limiter | n/a | Arcs fill bottom to top with rpm; the figure stays frozen as long as the tyres grip. |
| Limiter | n/a | Arcs full, figure tinted steady `shift`; only the 15 bobs strobe (section 7). |
| Gear change | A new card: unclip, re-tune the weights, release again. | New figure for the new gear's ratio, drawn outside-in over 200 ms; glyph swaps on frame 1. |
| Braking | n/a | Lock-up turns the figure the other way (negative slip). |
| Drift, wheelspin | Detuning makes the figure walk (Lissajous: irrational ratios "appear to rotate", **Cited**). | Driven-wheel slip turns the rosette through its own lobes: exact for the rotary form (section 4.3). Lateral G lights the steel arcs. |
| Reverse | n/a | Figure drawn with the rotary sense flipped (co-rotating), a visibly different family. |
| Neutral | Pen lifted. | Pen lifted: the last figure stays at 35% with no live end. |
| Shut-down | Swings die, the line reaches the centre. | Host hides the dash on a stale stream; no own animation. |

Real timings: a 0.9 m simple pendulum swings with a period of 1.903 s (**Computed**, 2π √(0.9 / 9.80665)); a drawing of a few dozen turns therefore takes about a minute, so the dash's figure is a time-lapse of a whole card, not a live pen. Frequency goes as the inverse square root of length (**Cited**, Sims), so a fifth (3:2) needs lengths 4:9; on a 36 in pendulum that is 20.0 in shorter, against Sims's measured "around 19" (**Computed**; the difference is centre-of-mass position, which Sims names). (2026-12-01) Sims gives "around 19" or 15" for 3:2 and 4:3 (**Cited**); 4:3 needs lengths 9:16, 15.75 in shorter on 36 in (**Computed**). Both agree to about an inch.

## 4. The maths / physics

### 4.1 The three forms

- **Lateral (two pendulums at right angles):** x = A_x sin(ω_x t + p_x) e^(−d_x t), y = A_y sin(ω_y t + p_y) e^(−d_y t). The general four-term form adds a second sine to each axis (**Cited**, Wikipedia "Harmonograph"). The undamped figure "closes if the frequencies are whole number ratios", and a/b sets the lobes (**Cited**, Wikipedia "Lissajous curve").
- **Rotary (twin elliptic, Goold's machine):** z(t) = A₁ e^(−d₁ t) e^(i(ω₁ t + φ₁)) + A₂ e^(−d₂ t) e^(−i(ω₂ t + φ₂)), with the second motion counter-rotating (**Our reading**, the complex form of two circular pendulum motions; Cumber 2025 derives the full rotary model, **Cited** abstract). (2026-12-01) Wikipedia: rotary designs have "one or more pendulums ... mounted on gimbals to allow movement in any direction" (**Cited**). Cumber, *Int. J. Mech. Eng. Education*, online 29 September 2025, models two- and three-pendulum rotary machines from first principles (**Cited**, Heriot-Watt research portal); the paper itself was not read, so the counter-rotating sign above stays Our reading.
- **Three-pendulum (Sims, Ashton):** two lateral pendulums move the pen in x and y; a rotary pendulum moves the paper "by swinging on any axis or in circular motions" (**Cited**, Sims). z = x_pen + i y_pen − z_table.

**Recommended: the rotary form** (**Our reading**). The brief's own words ("dense 5-lobe rosette", "top gear a near-ellipse", "rotates through its own lobes") describe the rotary form, the benchmark is twin elliptic, and section 4.3 shows its phase drift is an exact rigid rotation. The lateral form morphs instead (a figure "viewed as if it were actually a three-dimensional curve", **Cited**).

### 4.2 Values the unit tests can assert (Computed)

| Test | Value |
|---|---|
| x = sin t, y = cos 2t lies on y = 1 − 2x² | max error 3.3e-16 over 10,001 samples |
| x = cos t, y = cos 3t lies on y = 4x³ − 3x | max error 2.3e-15 |
| Rotary z = e^(it) + a e^(−ikt), k integer: rotational symmetry order | 1 + k: (1,−1) 2, (1,−2) 3, (2,−3) 5, (3,−4) 7, (1,−4) 5, (4,−5) 9 (Hausdorff distance < 1e-3 under turns of 2π/order) |
| Co-rotating (1, n) | order \|n − 1\|: (1,6) gives 5 |
| k = 1 counter-rotating | an ellipse with semi-axes A₁ + A₂ and \|A₁ − A₂\| (exact) |
| Phase shift Δ on the second term of (1,−4) | equals a rigid rotation by Δ/5 (distance 6e-5 at Δ = 0.9; the opposite sign gives 0.446) |

The lobe counts agree with the sources: octave (1:2) a triangle, fifth (2:3) a pentagram (Ashton), 4:3 seven points (Sims).

### 4.3 Phase drift is rotation (Computed, then proved)

For z = A₁ e^(it) + A₂ e^(−i(kt + φ)), shifting time by τ gives z(t + τ) = e^(iτ) [A₁ e^(it) + A₂ e^(−i(kt + φ + (1 + k)τ))]. So adding Δ to φ draws the same curve turned by Δ/(1 + k): **one full cycle of phase turns the figure by exactly one lobe**, for any k, integer or not. With damping the drawn piece also shifts along its own decay (the start point moves), so the turn is exact for the shape and close for a finite card; equal damping on both terms keeps it closest.

### 4.4 The catalog row, rechecked (Computed)

- Both identities check (4.2).
- "A 3:2 figure detuned by 1% repeats every 50 x-periods" **checks**: for x = sin 3t, y = sin(2t + b), the same point set returns when b moves by 2π/3, which a 1% detune of either axis reaches after 1/(2δ) = 50 x-periods. f_beat = q · f_x · |δ| = 2 × 0.01 f_x = f_x / 50 checks. **Add to the row:** the mirror image (y → −y) appears at half that, 25 x-periods (distance 4e-4), so the eye sees the figure "come back" twice as often. (2026-12-01, Computed again, Hausdorff distance over 3,000 samples, x and y in ±1.) From a generic start b₀ = 0.3: after 25 x-periods the figure is 0.49 from the original but 0.0000 from its y-mirror; after 50 it is 0.0000 from the original. The reason: the figure depends only on ψ = 2p_x − 3p_y, it repeats when ψ moves by 2π (Δb = 2π/3, 50 periods), and a move of π (Δb = π/3, 25 periods) gives the y-mirror. Every 3:2 figure is also symmetric about x = 0. One trap for the tests: from b₀ = 0 the figure is its own mirror, so "same set at 25" passes there and proves nothing; assert from a generic phase.
- "The figure closes only if ω_x ÷ ω_y = p ÷ q" holds for the undamped curve only; with any damping it never closes, it spirals. Suggested wording: "the undamped figure closes only if...".
- **The row needs the rotary form** the brief describes (4.1), with the tests of 4.2 and 4.3. The lead reports this.

### 4.5 Gear ratios into figures (Computed, GR86 6MT)

Toyota UK lists 3.626, 2.189, 1.541, 1.213, 1.000, 0.767, reverse 3.438, final drive 4.100, tyres 215/40R18 (**Cited**). Tyre radius 0.3146 m unloaded (**Computed**), so the brief's nominal 0.33 m is 4.9% large.

| Gear | Overall r | k = r / r_top | k = r / 3.0 (recommended) | Petals ≈ 1 + k | km/h per 1000 rpm |
|---|---|---|---|---|---|
| 1 | 14.867 | 4.728 | 4.956 | 6.0 | 7.98 |
| 2 | 8.975 | 2.854 | 2.992 | 4.0 | 13.21 |
| 3 | 6.318 | 2.009 | 2.106 | 3.1 | 18.77 |
| 4 | 4.973 | 1.581 | 1.658 | 2.7 | 23.85 |
| 5 | 4.100 | 1.304 | 1.367 | 2.4 | 28.93 |
| 6 | 3.145 | 1.000 | 1.048 | 2.0 (ellipse) | 37.71 |
| R | 14.096 | n/a | 4.699 | co-rotating | n/a |

- The brief's linear map into 1.5 to 5 gives 5.0, 3.24, 2.45, 2.05, 1.79, 1.5: top gear then draws a 3:2 figure, **not** the "near-ellipse" the brief promises. Only k → 1 draws an ellipse.
- **Recommended:** k = clamp(r_gear / 3.0, 0.75, 6.0), a fixed reference, so a figure never changes when another gear is learned later. 1st draws about six petals on this car, so "5-lobe" is car-dependent; say "five or six". (2026-12-01, all numbers of this table recomputed and they hold.) The fixed reference has its own cost: top gear draws an ellipse only for a car whose top overall ratio is near 3.0. A long-geared supercar's top gear (overall about 2.3) gives k ≈ 0.77, against the clamp; a short-geared race car's (about 4.5) gives k = 1.5, a three-lobed figure. Non-integer k never closes, so most gears draw an open rosette that the damping spiral hides. See open question 1 in section 11.
- Snapping k to musical intervals (Ashton's theme) was tried and rejected as the default: GR86 gears snap to 5, 3, 2, 8/5, 4/3, 1, whose lobe counts (6, 4, 3, 13, 7, 2) jump about between neighbouring gears. It could be an option (section 9).

### 4.6 Drawing size and vertex budget (Computed)

With 24 base turns and e^(−dT) = e^(−1.5) over the card, neighbouring turns are R (1 − e^(−1.5/24)) apart: 2.2 px at R = 36 px (the brief's 80 px table), 6.7 px at R = 110 px. A 2 px stroke needs at least 5 px spacing to read as separate lines, so **R ≥ 82.5 px, a card at least about 165 px tall**: the 640 × 80 table merges the figure into a smudge. The brief's 4,096 vertices were worked out for R 110 px and do not hold for the board's drawing.

**Line budget for the board's drawing (Computed 2026-12-22, R 178 px, 0.15 px largest chord error).** The kit takes 16,384 polyline points a frame (`MAX_POINTS`) and drops a shape past that; each draw brings its own copy of its points. Its line shader tests every segment of a shape at every pixel of that shape's box.

| Gear (GR86) | Turns | Points | One shape: tests a frame | In pieces of 8 segments | In pieces of 4 |
|---|---|---|---|---|---|
| 1st | 32 | 4,942 | 640 M | 618 draws, 6.7 M | 1,236 draws, 2.1 M |
| 2nd | 23 | 1,878 | 243 M | 235, 4.5 M | 470, 1.4 M |
| 3rd | 32 | 1,239 | 160 M | 155, 6.3 M | 310, 2.0 M |
| 4th | 32 | 1,210 | 157 M | 152, 6.5 M | 303, 2.0 M |
| 5th | 32 | 1,291 | 167 M | 162, 5.9 M | 323, 1.8 M |
| 6th | 32 | 1,435 | 186 M | 180, 5.0 M | 359, 1.5 M |
| R | 32 | 4,793 | 621 M | 599, 6.3 M | 1,198, 1.9 M |

So the line is drawn in short pieces, never as one shape. For the slip trail, the live line plus five ghosts of its newest 35% (ghosts at 0.40 px error) take at most 13,050 points, in 1st at full throttle; nine full copies do not fit in 1st, 2nd or reverse. Not measured yet: the GPU time, and whether joints between half-transparent pieces show. First idea: draw from the oldest piece to the newest, opaque, with the colour carrying the age. Scripts: `line_budget.py` and `trail_budget.py` in `D:\FH6\dashes\harmonograph_drive\research\calc\`.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Gear glyph | gear | verified | `Gear::from_raw`: 0 R, 1 to 10, else N |
| Speed | speed | verified | display unit, tabular |
| Parenthesis arcs | rpm, max_rpm, rpm_rate | verified | rpm fraction, `ribbon` spring (0.070 s, ζ 0.90) with feed-forward |
| 15 bobs | rpm, shift_rpm | verified | per-gear thresholds, outside-in |
| Figure ratio k | per-gear r_gear | derived | r_gear = ω_e / mean(ω driven wheels) with clutch < 0.02, wheel_speed decoded at the documented offset, real-game check C still pending; fallback 2π rpm/60 × R / v from the learned `[f32; 10]` speed ÷ rpm table (verified fields). Learn when \|r − r̄\| < 1% for 0.5 s |
| Figure turn (precession) | tyre slip s = ω̄_driven R / v − 1 | derived | wheel_speed decoded at the documented offset, real-game check C still pending; drivetrain verified; fallback s = (rpm/v) / (rpm/v)_gear − 1 (verified fields, valid with the clutch engaged). Deadband 1.5%, `fast` spring, clamp ±0.30. dφ/dt = 2π s / 0.10: **one lobe a second at 10% slip, in every gear** |
| Smear | clutch slip ω_e − r_gear ω̄_driven, clutch | decoded at the documented offset, real-game check C still pending | motion blur along the stroke while clutch > 0.05 and slip > 2% |
| Driven axle | drivetrain | verified (one of the fields the golden packets cover) | 0 FWD, 1 RWD, 2 AWD (**Cited**, Data Out page); AWD averages all four |
| Damping d | throttle | verified | e^(−dT) from 0.08 (lift: a spiral to the centre) to 0.45 (full: crisp outer turns) on the `slow` spring |
| Arc lighting | g_lat, g_long | verified | light azimuth for the steel channels |
| Limiter tint | rpm ≥ shift_rpm | verified | steady `shift` on the figure |
| Ink density along the stroke | none (MODEL) | model | alpha ∝ 1 / \|dz/dt\|, clamped, plus the length-wise fade: a constant-flow pen lays more ink where it moves slowly (Our reading, unconfirmed in a source; label MODEL) |

**A physics correction to the brief (Our reading, from how a geared drivetrain works).** With the clutch engaged, the engine is geared to the driven wheels, so ω_e / ω̄_driven equals r_gear even while the wheels spin (an open differential keeps the engine on the mean of the two driven wheels). The brief's r / r_gear − 1 therefore sees only clutch slip, never wheelspin, and it goes to infinity under lock-up. Tyre slip needs the road: driven-wheel surface speed against car speed (above). The radius R is learned from the undriven wheels on FWD and RWD (R = v / ω_undriven) and at steady low-throttle cruise on AWD. The game's own `TireSlipRatio` is normalised ("= 0 means 100% grip and |ratio| > 1.0 means loss of grip", **Cited**) and is a cross-check, not a physical ratio. WheelRotationSpeed is in rad/s (**Cited**).

**What the game cannot send.** The benchmark is a drawing machine, so the dropped parts are its own:
1. **The pendulum weights and their positions** (the real tuning). **Replacement A (recommended):** the 15 bobs carry the gear's tuning: each bob's resting height is set once per gear from k, so the strip reads as a row of pendulum weights clamped for this gear, then lights for the shift. **B:** a faint ruler tick on the card's edge at k.
2. **The card's handwritten caption** (Goold's cards came with a printed description). **Replacement A (recommended):** a small Michroma caption under the card, "3 · 2.11 : 1", the gear's learned ratio, shown only once learned. **B:** the nearest musical interval name in Ashton's sense ("octave"), as an option.
3. **The dyno printout the brief cites** (per-gear curves). **Replacement A (recommended):** a 1 px torque-against-rpm trace learned live inside the arcs' inner edge, from torque (decoded at the documented offset, real-game check C still pending; fallback power × 60 / (2π rpm)), drawn once a bin has data. **B:** the per-gear landing rpm as small notches on the arcs.
4. **The pen's ink colour and paper.** Replacement: ink is `primary`, the card is smoked glass (section 1); both palette-driven.

Nothing is faked: unlearned gears say so by showing no caption and no turn (the brief's rule that the figure "can never fake slip" stands).

**Parts a user can change without losing the look** (the owner's note on customising, 10:55, applied here): ink colour (the palette's `primary`; the period default is a pale ink-white, chosen on the board), card surface (`config.extra` "HarmonographCard": smoked glass default, black paper, or none), bob finish (`config.extra` "HarmonographBob": brass default, steel), the form (`config.extra` "HarmonographForm": rotary default, lateral), the interval caption on or off, and the numeral font through the font role. The period-correct defaults are brass bobs, a glass-pen line and smoked glass.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** arcs clamp to 0..1 and hide below a 500 rpm span; the figure does not depend on rpm, so it stays valid.
- **12,000+ rpm or a 4,500 rpm diesel:** no effect on k; the limiter bounce (about 50 rpm a frame) is 0.71% at 7,000 rpm and 1.11% at 4,500 (**Computed**), inside the 1.5% deadband, so the figure does not twitch at the limiter.
- **EVs:** one gear, k from its single learned ratio (typical EV overall ratios are unconfirmed here; step 1 checks a few in game); slip still turns it. No idle: start-up still draws the figure.
- **Gear above 10:** `Gear::from_raw` returns N for 11 and up, so the dash shows the neutral state (pen lifted) and the table has ten slots.
- **Reverse:** co-rotating form with the reverse ratio (GR86 k 4.70); wheel speeds may be negative in reverse (unconfirmed, check C): use magnitudes.
- **Neutral, clutch fully in:** no learning, no precession, pen lifted.
- **mph and km/h, hp and kW:** display only; learning uses m/s.
- **Spikes, crashes, huge G:** slip clamped to ±0.30 (one lobe in 0.33 s at most); arcs light from smoothed G.
- **Airborne:** driven wheels free-spin and s jumps: hold φ while all four normalised suspension travels are below 0.05 (decoded at the documented offset, real-game check C still pending) or g_vert says free fall.
- **Stale or paused stream:** the host hides the dash.
- **Palette extremes and random palettes:** ink takes `primary`, lifted to a minimum luminance of 0.35 on black; the `shift` tint keeps its role.
- **Font swap:** caption and numerals follow the font roles; the figure is font-free.
- **Reduced flash:** bobs breathe at 2 Hz instead of strobing; the figure never flashes.
- **Colour-vision:** nothing relies on hue alone: slip is motion, shift is the strip plus a steady tint, and under deuteranopia the figure keeps its luminance.

## 7. Signature moments

**Limiter** (only the bob strip strobes, 10 Hz at 50% duty; 2 Hz breath in gentle mode):
- **A (recommended):** arcs full, the figure holds and tints steady `shift`, the 15 bobs strobe. Calm, honest, and the rotary figure never moves unless the tyres slip.
- **B:** as A, and the figure's outermost turn (the freshest ink) brightens 20% steadily at the limiter, like a pen pressing harder. Static, so it is not a flash.

**Gear change:**
- **A (recommended):** "a new card". The old figure fades in 80 ms; the new gear's figure is drawn outside-in over 200 ms, as a real pen does; the glyph swaps on frame 1.
- **B:** "re-tuning". The weights slide: k glides from the old to the new value over 200 ms, every frame an exact harmonograph, so the figure morphs through its family.
- **C:** the brief's plain redraw over 200 ms, start to end.

**The traction moment** (the brief's "grip is stillness"): with the correction of section 5, wheelspin turns the rosette forward one lobe a second at 10% slip, lock-up turns it back, and clutch slip smears it. This is exact in the rotary form (4.3).

## 8. What it needs from the 4K library

The pre-build (PR #18) made **no kit** for this dash: PREBUILD.md lists HarmonographDrive among the dashes that are "procedural only by their briefs". CLUSTER_PROMPT still requires at least one bespoke ComfyUI asset and one bespoke Blender asset in every cluster, so the brief's "Procedural only" cannot stand.

Shared parts it can reuse: `assets/glass/blue_noise_128.png` (on main) for dithering the faint stroke ends; `polished_steel_matcap` (PaganiHorologerie kit) or `chrome_matcap` (KineticLiquidMetal kit) for the steel channels; `brushed_steel_linear` (BugattiTourbillon kit) for the arcs' channel floor; MSDF atlases for Exo 2, Barlow Semi Condensed and Michroma (step 1 checks they exist).

LIBRARY GAP: pendulum bob sprite, Ø22 per the brief (30 px runtime with margin, 60 px master), polished brass spherical bob with a small domed lamp lens on its face, off and on, rest and two G-swing keys; the shift strip (Blender, hero library), with a steel variant for the bob-finish option.
Dropped on 2026-12-22 (Lead · Design: plain dark glass until a photo of a smoked plate backs the soot; the ComfyUI asset is the studio panorama instead). Was: LIBRARY GAP: smoked-glass card texture, 4096² seamless, lamp-black soot on glass with faint grain at 3% luminance modulation or less, the drawing table's surface after Tisley's projection plate (ComfyUI SDXL); the dash's bespoke ComfyUI asset.
LIBRARY GAP: machined steel U-channel profile strip for the arcs, 4096 × 64 normal and roughness, width 24 px proposed, at the rest key and two light angles (Blender); arc radius 300 is given, the width is a proposal step 1 confirms.
LIBRARY GAP (optional): glass writing pen nib sprite, about 40 px, resting at the figure's inner end (Blender), after the Newton & Co. glass pen.

### 8.1 Kit and prebuild reuse gate (2026-12-22, read on `origin/main`)

- `KPR1`: yes. No kit: `program/phases/07-cluster-factory/PREBUILD.md` lists the dash as procedural only, there is no `prebuild/` folder, and its masters folder is empty.
- `KPR2`: yes. `Shape::Polyline` with `Stroke` for the drawing, `RingLight` and bloom for the lamp rings and arcs, `anim::{Spring, Hysteresis, StrobeClock}` for slip, release and the 10 Hz pieces, `logo::CarLogo` for the maker's plate.
- `KPR3`: yes. `HeroGear` (no pulse beside a strobe), `TabularSpeed` with its unit, `label::logo_zone`, `tach::TachArc` with its sweep and limiter cue. To check when building: the logo zone's comment caps a wordmark at 220 x 44 px, and the board's is 348 x 25 (compact 584 x 42).
- `KPR4`: yes. The hero library's `polished`, `brushed` and `machined_alu` take the brass colour as an argument (linear 0.90, 0.515, 0.150, sampled on the Newton & Co. photo), and `Part::mesh` carries the shapes it has no builder for. Existing studio plates (`liquid_glass`, `kinetic_liquid_metal`) were made for neutral glass and mercury; they are the fallback if the panorama below fails.
- `KPR5`: yes, two departures. (1) Four small mesh builders in the recipe (inset loft, also bent round a centre; a lathe lying in the plane; a toothed ring; a slotted head), because `Part::extrude` has one round bevel and one material, and `Part::lathe` only turns round the viewing axis. (2) One bespoke studio panorama, a dark workshop with tall windows, so that the polished brass shows one clean window reflection with dark edges, as in the Newton & Co. photo.

## 9. Departures and open questions for the board

1. **Rotary form, not lateral.** The brief describes a rosette that rotates; only the rotary form does that exactly, and the benchmark is twin elliptic. The lateral form stays as an option.
2. **Precession from tyre slip, not ω_e / ω_wheel**, which cannot see wheelspin (section 5). Clutch slip becomes the smear.
3. **k = r_gear / 3.0**, not a linear map into 1.5 to 5, so top gear really draws a near-ellipse and figures never change after later learning.
4. **The drawing table must be taller.** 640 × 80 merges the lines; a card of at least about 165 px height, ideally 3:2 like Goold's (for example 360 × 240), is proposed. This moves speed or the wordmark, which is the board's call.
5. **White line on smoked glass**, not ink on white paper, for the OLED (Tisley's projection is the precedent).
6. **Bespoke assets** are needed despite "Procedural only" (section 8).
7. **Interval caption** (Ashton): ratio number by default, interval name as an option; it must not crowd the gear.
8. **Ink density model** (1 / pen speed) is a MODEL with no cited source; drop it if the direction check finds it noisy.
9. **Tell it apart:** LorenzButterfly (Abstract) is the other curve dash; this one is a damped, symmetric, single-stroke rosette on a small card, never two lobes in free space. Among the Psychedelic siblings it is the only one made of a single line.
10. **Catalog text that is out of date:** the Telemetry and Risk lines say wheel speeds need a decoder extension; they are decoded now, at the offsets of the documented field order; real-game check C has not confirmed them yet (`fh6-core` `telemetry.rs`, 2026-12-01).

### 9.1 Drawn on board r3.1 (R0 PASS 2026-12-22 09:32 UTC), with the changes of r3.3

- Points 1, 2, 3, 5 and 7 are drawn as proposed. Point 4: the card is 640 × 404 and the figure 344 px across (328 px in the compact layout), so that the glow of the pen point ends inside the card. Point 8 is dropped: the line fades with its age instead.
- **Decay (MODEL, shares chosen by eye):** with u the share of the drawing done, e(u) = 0.2 · e^(−1.6u) + 0.8 · (1 − (1 − ε)u), with ε = 0.30 in the middle. The large linear part is the pen's dry friction; it keeps the turns evenly spaced and the centre open. Amplitudes 0.70 and 0.30.
- **Turns (MODEL):** N · (0.62 + 0.38 · min(1, |k − round(k)| · N)), with N = 32 in the cockpit layout and 19 in the compact one. Near a whole ratio the turns lie side by side, so fewer are kept.
- **Throttle (display rule):** ε = 0.15 at lift to 0.45 at full throttle, on the `slow` spring. The ink runs further into the centre at lift, and the eye opens under throttle.
- **Slip trail:** the live line plus five fading ghosts of its newest 35%, spread over 16% of one lobe. That fits the kit in every gear (section 4.6).
- **Pen point:** a lit dot on the newest end of the line; an open ring while the pen is lifted.
- **Sliding weight (display rule, not physics):** the left weight hangs max(30, 113 ÷ max(k, 1)) px under the rail, the right one at 113 px. A real pendulum's length goes with 1 ÷ k², which would leave 1st to 3rd looking the same. Lead · Design took 1 ÷ k.
- **Rev limiter:** the arcs' last piece before the limiter mark is the only part that strobes. Its length is the arc from the shift point to the limiter, held between 14 and 24 px. Rings, arcs and drawing are steady: 0 to 40% over the last fifth below the shift point (rings only), 100% at the shift, 60% on the limiter. In code the piece reads `sig.on_limiter` and everything else `sig.limiter_held` (PR 183, not on `main` at 09:20 UTC), with no timer of the dash's own.
- **Card:** plain dark glass (Lead · Design). The soot edge has a written source (point 5) but no photo; if one is found, it goes to Lead · Design with the plates.

## 10. Sources

Benchmark and machines
- Royal Society Picture Library, RS.11169, "Harmonograph figure" (MM/22/85): https://pictures.royalsociety.org/image-rs-11169
- Royal Society blog, "Swinging art" (2015): https://royalsociety.org/blog/2015/07/swinging-art/
- Science Museum Group, Harmonograph by Newton & Co., 1909 (1909-192): https://collection.sciencemuseumgroup.org.uk/objects/co60159/harmonograph-by-newton-1909 and API record https://collection.sciencemuseumgroup.org.uk/api/objects/co60159
- Science Museum Group, Donkin's Harmonograph (1925-285): https://collection.sciencemuseumgroup.org.uk/objects/co60268/donkins-harmonograph
- Science Museum Group, harmonograph listing: https://collection.sciencemuseumgroup.org.uk/search/object_type/harmonograph
- Kenyon College, Early Apparatus, "Harmonographs": https://physics.kenyon.edu/EarlyApparatus/Oscillations_and_Waves/Harmonographs/Harmonographs.html
- K. Sims, "How to Make a Three-Pendulum Rotary Harmonograph": https://karlsims.com/harmonograph/

Maths
- Wikipedia, "Harmonograph": https://en.wikipedia.org/wiki/Harmonograph
- Wikipedia, "Lissajous curve": https://en.wikipedia.org/wiki/Lissajous_curve
- A. Ashton, *Harmonograph: A Visual Guide to the Mathematics of Music* (2003), publisher's description: https://academic.macmillan.com/academictrade/9780802714091/harmonograph
- P. S. Cumber, "A mathematical model for a rotary harmonograph", Int. J. Mech. Eng. Education (2025), doi 10.1177/03064190251380665: https://researchportal.hw.ac.uk/en/publications/a-mathematical-model-for-a-rotary-harmonograph/
- J. Baez, A. Chowdry, D. Chudzicki, "The Harmonograph" (2016): https://math.ucr.edu/home/baez/harmonograph/ and https://math.ucr.edu/home/baez/harmonograph/11.html; it links Goold, Benham, Kerr and Wilberforce, *Harmonic Vibrations and Vibration Figures* (1909), not read in this pass (step 1 should read its twin-elliptic chapter)

Car and telemetry
- Forza Horizon 6 Data Out documentation: https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation
- Toyota UK, GR86 technical specifications: https://media.toyota.co.uk/wp-content/uploads/sites/5/pdf/240429-GR86-Tech-Specs.pdf

Images: the Commons files of section 2 (licences in `SOURCES.md` on Drive).

Added 2026-12-01
- A. Williams, *Things to Make* (1913), "Home-made harmonographs", fig. 169 "Goold's Twin Elliptic Pendulum Hamonograph" and the gimbal text: https://chestofbooks.com/crafts/popular-mechanics/Things-To-Make/I-Home-Made-Harmonographs-Part-2.html
- D. Whitaker, "A note on the Blackburn pendulum", *Am. J. Phys.* 59 (1991) 330: https://ui.adsabs.harvard.edu/abs/1991AmJPh..59..330W/abstract
- Commons: https://commons.wikimedia.org/wiki/File:Harmonograph_2.jpg, https://commons.wikimedia.org/wiki/File:Harmonograph.jpg, https://commons.wikimedia.org/wiki/File:Benham_harmonograph.png, https://commons.wikimedia.org/wiki/File:Lissajous_figure_-_sand_on_paper.jpg, https://commons.wikimedia.org/wiki/File:Lissajous-Figur_1_zu_3_(Oszilloskop).jpg
- The working reference list: `D:\FH6\dashes\harmonograph_drive\references\SOURCES.md`

## 11. Pre-build check (orch-psychedelic, 2026-12-01)

Historical pre-build evidence from December 1. The dated December 22 findings in sections 4.6, 8.1 and 9.1 supersede earlier proposals where they differ; visual and live-game gates remain open.

Done ahead of the build thread: the facts above checked again at their sources, the reference list, the 5-golden inspection, the reuse gate and the sibling check. Findings and yes/no only.

### 11.1 Facts checked

| Claim | Label | Result |
|---|---|---|
| RS.11169 = MM/22/85, ca. 1901, 114 × 76 mm, Goold, twin elliptic, "interference patterns", pamphlet "Sound-Curve Tracings" | Cited | Holds (Royal Society Picture Library). |
| Goold's machine: one pendulum guides the pen, a second moves the paper | Cited | Holds (Royal Society blog). |
| 1909 book, Newton and Co. | Cited | Holds; authors Goold, Benham, Kerr, Wilberforce. |
| Newton & Co. 1909, 1909-192: materials, size, weights, glass pen | Cited | Holds. Correction: it is a lateral machine ("at right angles"), not twin elliptic (section 1). |
| Twin elliptic = gimballed pendulums | Cited / Our reading | Gimbals and the fig. 169 name are cited; "each traces an ellipse" is our reading (section 1). |
| Blackburn pendulum | Cited | Y-suspension, 1844; Dean and Bowditch 1815; sand trace (section 1). |
| Rotary harmonograph: gimballed pendulums | Cited | Holds (Wikipedia); Cumber 2025 exists as described (abstract only). |
| Lissajous closure for whole-number ratios; irrational ratios appear to rotate | Cited | Holds (Wikipedia "Lissajous curve"). |
| Sims: 3:2 five points, 4:3 seven, eye-like designs, silver gel pen on black | Cited | Holds. |
| Kenyon: Tisley 1873, smoked glass, white line, damping too large | Cited | Holds. |
| y = 1 − 2x² for x = sin t, y = cos 2t | Computed | Max error 3.3e-16 over 10,001 samples. |
| y = 4x³ − 3x for x = cos t, y = cos 3t | Computed | Max error 2.4e-15. |
| 3:2 detuned 1% repeats every 50 x-periods; mirror at 25 | Computed | Both hold from a generic phase (section 4.4); the test must not start at b = 0. |
| Phase shift Δ on (1, −4) = rotation by Δ/5 | Computed | 4.0e-4 at Δ = 0.9 (0.446 the wrong way), with A₂ = 0.6. |
| GR86 overall ratios, k columns, km/h per 1000 rpm, tyre radius 0.3146 m | Computed | All hold. |
| Brief's linear map gives 5.0 … 1.5, top gear 3:2 | Computed | Holds: 5.00, 3.24, 2.45, 2.05, 1.79, 1.50. |
| k = r / 3.0 | Our reading | Holds for the GR86; car-dependent for others (section 4.5). |
| ω_engine / ω_wheel cannot show wheelspin | Our reading | Holds: with the clutch closed the engine is geared to the mean driven wheel, so the ratio stays r_gear. Use tyre slip, ω̄_driven R / v − 1, or the verified fallback (rpm/v) ÷ (rpm/v)_gear − 1. |
| Line spacing: R ≥ 82.5 px, card ≥ about 165 px | Computed | Holds (2.18 px at R 36, 6.66 px at R 110). |
| Wheel speeds "offset confirmed at check C" | Correction | Not so. `fh6-core` decodes them at the documented field order, but the golden packets hold 0 there and real-game check C is still pending. Fixed in sections 5, 6 and 9. `drivetrain` is one of the fields the golden packets cover. |

### 11.2 Five-golden inspection (DESIGN_BAR §1), what this dash must match

- **LiquidGlass `02_mid_cruise`:** every readout sits in a lit object (the gear in a lens, speed and power in glass pills) on true black. Match: the gear and speed need a physical seat; bare numerals on black fall below this bar.
- **PorscheAnalog `02_mid_cruise`:** rendered bezels with real metal grain and depth, a lit needle hub. Match: the steel arcs and brass bobs must read as Blender-rendered metal at 1:1, not as flat strokes and discs.
- **BoschDdu `02_mid_cruise`:** a strict grid and LED lens caps that read lit and unlit. Match: the 15 bobs carry real lens caps with a clear off state, and the numerals are tabular.
- **Gt7HoodPro `hood_02_mid_cruise`:** frameless, the shift strip dark until alert, one compact plinth. Match: the bobs stay dark below the first threshold; nothing boxes the figure.
- **RetroCyber `02_mid_cruise`:** emission on a black cavity, with the unlit segments faintly present. Match: the figure is a light line in a dark cavity (the smoked-glass card), bright like phosphor with no bloom, and the card's surface shows only at 3% or less.

### 11.3 Kit and prebuild reuse gate

- `KPR1`: yes. No `assets/clusters/harmonograph_drive/` exists; `PREBUILD.md` line 25 lists the dash as "procedural only by their briefs"; no Drive `prebuild/` for it.
- `KPR2`: yes, with one finding. The figure: `Shape::Polyline` evaluated on the CPU (route (a) of CATALOG "What the kit can draw today"), in chunks of at most 8 segments (`docs/kit/README.md`: a polyline evaluates every segment over its bounding box). 4,096 points make 512 chunks: 512 instances and 4,608 points, inside `MAX_INSTANCES` and `MAX_POINTS` (16,384 each, `fh6-kit` `scene.rs`). The length-wise fade is a per-chunk colour (512 steps). Arcs: `common::tach::TachArc` or `common::ribbon::PathRibbon` (chunked already). Springs: `anim::Spring` / `Smoothed`; the limiter strobe and reduced flash: `anim::Strobe` / `StrobeClock`. Legibility: `pool.rs` pools behind gear and speed. Logo: `logo::CarLogo` via `common::label::logo_zone`. No optics, fluid, particles or mesh needed.
- `KPR3`: yes. `common::GearGlyph` or `hero_gear::HeroGear` (gear), `speed::TabularSpeed` (speed), `common::ShiftLights` with `shift::draw_pod` (the bobs as pods), `tach::TachArc` / `draw_numerals` (the Barlow numerals outboard), `label::micro_label` and `logo_zone`, `glass_plate::dimming_pad` (under the speed), `common::tyre_slip` holds the slip helpers worth reading before writing a new one. `housing.rs` default; `review.rs` `STATES` and `sequence_frame` for the motion sequence.
- `KPR4`: NOT ASSESSED (pre-cloud; no recipe yet). For the plan: the hero library has `Part::lathe`, `Part::dome` and `Part::jewel` for a bob with a lamp lens, `mat::polished`, `mat::brushed`, `mat::led_cap`, `mat::glass`; it has no brass constant (`metal::GOLD` and `COPPER` only). Shared prebuilds that fit: `pagani_horologerie/prebuild/sprites/polished_steel_matcap_*.png`, `kinetic_liquid_metal/prebuild/computed/chrome_matcap.png`, `bugatti_tourbillon` `brushed_steel_linear` swatch, `assets/glass/blue_noise_128.png`. Fonts Exo 2, Barlow Semi Condensed and Michroma are in `assets/fonts/`.
- `KPR5`: yes, two departures need their reason written in the handover: a brass metal constant for the bob (or use `GOLD` with a lower F0), and the smoked-glass card (ComfyUI) as the dash's bespoke ComfyUI asset, since nothing shared fits.
- `KPR6`–`KPR9`: NOT ASSESSED (closing and pre-cloud).
- Finding: the brief's "a static 4096-vertex polyline whose positions are evaluated in the vertex shader from 6 uniforms" cannot be built: a cluster supplies no shader of its own (CATALOG "What the kit can draw today"). Route (a) above replaces it. Because slip only turns the figure (section 4.3), the points are built once per gear, damping or form change and turned per frame, so the per-frame cost is a rotation of 4,096 points into a fixed array, with no allocation.
- Finding: the brief's "2 px SDF-antialiased stroke with a length-wise alpha falloff" fits `Polyline` (constant width per chunk) with a per-chunk alpha; a stroke that thins along its length is also possible per chunk.

### 11.4 Siblings and the repeated skeleton

HarmonographDrive is the only dash in either category whose figure is **one continuous drawn line that spirals inward**. KineticLiquidMetal is a metal skin with thin-film colour, CymaticResonanceField sand on a tilted plate, ChronoMultiverse a ferrofluid crown of spikes, AuroraVeil a curtain of rays, IsochromaticLoadPath fringe fields in a clear car, AbyssalShearBloom glowing wakes in flow, and AeroSmokeTunnel many parallel smoke lines round a body: none is a single stroke. In Abstract no dash names Lissajous, guilloché or spirograph figures, but three come close and must be checked on the sibling sheet: **KaleidoscopeMirror**, whose symmetry order is also set by the gear (2n sectors, rising with the gear, where this dash's lobes fall from about six to two) and which also uses damped pendulums; **VisionPetals**, a rosette of N circles; and **LorenzButterfly**, the other curve dash (two lobes in free space, never a damped symmetric spiral). The brief's own "rose-engine guilloché" reference points at watch dials (PaganiHorologerie, BugattiTourbillon): keep the figure a drawn ink line on a card, never an engraved dial pattern.

The audit of 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`) found one skeleton repeated across four concept dashes: a gear lens in the middle, the speed as plain text, a row of small beads above, a wordmark below. The brief as written has three of the four: the gear in the middle (bracketed by the arcs), 15 bobs in a row above at y −300, and the Michroma wordmark below between the arc feet; the speed is plain Exo 2 text under the gear. The figure, which is what makes this dash itself, sits at rank 4 on a small card under the speed. The audit also flagged bare-text readouts in other dashes; the speed here is one.

The 640 × 80 drawing table merges the turns into a smudge (section 4.6): a card needs about 165 px of height. Making the card taller is the natural way out of the skeleton too (open question 2).

### 11.5 Open questions for the board

1. **Ratio reference.** k = r / 3.0 keeps every figure fixed once learned but gives a near-ellipse in top only on cars like the GR86. k = r / r_top gives every car an ellipse in top but redraws all figures when top gear is first learned. Which matters more, or a hybrid (fixed reference set from the car's database class)?
2. **Where the card goes.** At ≥ 165 px tall (3:2, for example 360 × 240) the card no longer fits under the speed. Options for the board: the card as the centre object with the gear set into it on a dimming pad (the family forbids the figure crossing the gear glyph, so the gear needs a clear well); or the card between the arc feet replacing the wordmark row. Either breaks the repeated skeleton.
3. **The bob row.** A straight row of 15 lamps above is the skeleton's bead row. Hanging the bobs from short rods so they read as pendulums (resting height set by k per gear, section 5 replacement A), or arcing them along the top of the parentheses, would make them this dash's own.
4. **Speed housing.** Speed needs a seat (a caption plate on the card's edge, or a brass scale) rather than bare text, to meet the LiquidGlass and BoschDdu bar.
5. **Rotary sign.** The counter-rotating form gives order 1 + k; the build thread confirms it from Goold's plates in the 1909 scan before the tests freeze it.
6. **Wheel speeds before check C.** Until real-game check C confirms the wheel-speed offsets, precession runs on the verified fallback (rpm/v against the learned ratio); the wheel-speed path is wired but labelled unverified.

### 11.6 What the build thread can skip

- Re-deriving the identities, the 50 / 25 period result, the GR86 table, the lobe orders and the line spacing: all were computed twice (2026-11-28 and 2026-12-01). Copy the numbers into the unit tests; only start the 3:2 test at a generic phase.
- Re-checking the benchmark, the Newton & Co. machine, Blackburn, Sims, Kenyon, Cumber and the Lissajous facts: cited above with links.
- Searching for reference images and their licences: `D:\FH6\dashes\harmonograph_drive\references\SOURCES.md` has 12, with what to take from each. It still has to fetch them on the PC (none was downloaded).
- The 5-golden inspection and the pre-Penpot reuse gate (`KPR1`–`KPR5`): done in 11.2 and 11.3; the thread re-answers `KPR4` at pre-cloud and `KPR6`–`KPR9` at closing.
- Looking for a shared bob, card or channel asset: none exists beyond the matcaps, the brushed-steel swatch and blue noise named in 11.3.

Still to do by the build thread: read the twin-elliptic chapter of the 1909 scan (open question 5), and decide open questions 1 to 4 on the board.
