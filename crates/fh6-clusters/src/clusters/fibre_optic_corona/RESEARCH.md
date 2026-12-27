# FibreOpticCorona: research note

Build #69, catalog row 33, category Liquid Glass, Target `concept`, family Liquid Glass, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here with `python3 -I` and numpy from the stated inputs, with the numbers shown so step 1 can re-run them; **Our reading** is a judgement or proposal of this note, open to the board and the direction check. "Unconfirmed" marks something step 1 must check.

Telemetry is written for the 88-field decoder (main 60c99c9). The glass rule and `docs/specs/optics.md` bind every glass part. The web-fetch budget had run out, so every page here was read in the PC's built-in browser (one tab, read only, closed at the end); no WebFetch call was made. Hecht's *Optics* and Senior's *Optical Fiber Communications*, which the brief names, were not reachable: the fibre equations below are cited to open sources and re-derived, and step 1 should tie each to its textbook section.

## 0. Step 1 completed ahead (orch-liquid-glass, 2026-12-01)

Done by the Liquid Glass orchestrator ahead of this dash's own thread, so the thread can start at the board, the assets and the code. Labels as in the header: **Cited** (read today, link in §10), **Computed** (inputs given; re-run today with `node`), **Our reading** (a proposal for the board). Sections 1 to 10 below are the 2026-11-28 note; wrong facts there are fixed in place and marked "(corrected 2026-12-01)".

### 0.1 What was checked and changed
- **Benchmark sources re-read today (Cited).**
  - Leland Little lot 1146: "1970s, chrome plated metal, central dome with protruding fiber optic cables which rotate and change colors when turned on, labeled"; 24 in. tall. The name Fantasia is in the lot title; the description only says "labeled". A paper label inside the lamp (photo `05_fantasia_leland_4.jpg`) reads, as far as we can make out, "Fantasia Products" (Our reading).
  - Antiques Atlas, Crestworth Galaxy: "made by Crestworth in Poole, England", "around 40,000 glass optical fibre!", "it turns seven different colours in total", "a slight whirring sound when on as the motor changes the different colours"; 39 × 39 × 36 cm. The base label (photo `04_crestworth_galaxy_6.jpg`) says the fibres are glass ("approx 40,000!") and names a replaceable "disc".
  - FOA "Fiber Optic Lighting": "a small spotlight effect" (end glow); light "will exit the fiber in a cone that shows the size of the NA"; "Typical fibers have acceptance cones of 30-60 degrees, corresponding to NAs of 0.3-0.6"; filters "usually in a wheel powered by a small electrical motor"; side glow from "a rough interface between the core and the cladding"; POF "from 0.1 to 20 mm in diameter".
  - Wikipedia "Numerical aperture": the formula n sin θmax = √(n_core² − n_clad²) and its derivation hold. That article does not itself say light leaves in the same cone; the FOA quote above does.
  - Wikipedia "Plastic optical fiber": PMMA core 1.49, fluorinated cladding "<1.40", EEPOF and SEPOF, a 1 mm IEC core. It gives no NA number.
  - Achenbach and Cobb (ar5iv): "a radius of curvature to fibre radius ratio of greater than 65 results in a light loss of less than 10%", loss in "a transition region at bending angles Φ∼π/8"; core 1.6 and cladding 1.49 (introduction); light leaves on the outer (tensile) side.
  - Teledyne: "about 6% black fibers" (statistical EMA) holds. The "chicken-wire" pattern is a **line blemish** at multi-multi boundaries, a fault, not a design feature (corrected in §1). Its Figs. 5 and 7 draw hexagonal multifibres.
  - CU Boulder: ulexite "transmits images from its base to its top surface via total internal reflection in parallel crystal fibers" (Figs. 1 and 2).
  - superlightingled: PMMA end-glow fibre, 0.75 and 1.0 mm, 50 to 600 strands per bundle, used with an illuminator "to make star ceiling".
- **New sources (Cited).**
  - Rolls-Royce newsroom, "Starlight Headliner" (23 August 2019): leather "perforated with 1,400 to 1,600 holes", the fibres "set into these holes by hand", "hand-trimmed at different angles to achieve a twinkling effect". An automotive display made of fibre tips that face the occupant.
  - Newport, rectangular-to-circular fibre bundles 77538 and 77539: a round ferrule at one end, a slit of "0.8 mm x 9.7 mm" at the other "for coupling to the input or output slit of an Oriel Monochromator"; NA 0.56 (glass) and 0.22 (fused silica). The real round-to-line object behind the new skeleton (§0.7).
- **Re-computed today (Computed, `node`).** Every number in §4 holds: NA 0.24249, 14.033°, 9.430° inside, wall at 80.570°; R/a ≥ 147.00; PMMA 0.51000, 30.664°, 32.11; modal spread 1.370% and 6.429%; H(k) = 1, 7, 19, 37, 61 (then 91); packing 0.9069; 0.3171 mm per px; c/n 2.0256 × 10⁸ m/s, 0.783 ns per 500 px; α 4.639 × 10⁻⁴ per px; the ellipse's 773.4 and 1546.7 px arcs, 8.14 and 16.28 px pitch, 56 and 111 tips at 14 px; rim pitch 4.63 and 7.85 px. The bend-loss table, integrated again with the kit's formula: 0.905/0.573, 0.848/0.316, 0.707/0.136, 0.332/0.056, 0.038/0.008 (within 0.001 of the Monte Carlo). PMMA's d-line index from its Sellmeier: 1.4906.
- **Kit checked in code.** The fibre LIBRARY GAP of §8 is closed: `docs/specs/optics.md` §4 "Fibres" and `crates/fh6-kit/src/optics.rs` `numerical_aperture`, `acceptance_half_angle`, `guided_internal_angle`, `bend_leak_free_ratio`, `bend_loss`, `modal_spread`, `side_glow_attenuation`, tested in `a_fibre_accepts_its_cone_and_leaks_at_tight_bends` (commit f7a35e17), plus `Dispersion::PMMA`.
- **Corrected in place** (each marked): §1 row 5 (a split wheel shows two colours at once), §1 faceplate (chicken-wire is a blemish), §1 "Better target", §2 (local files), §4.1 (FOA's NA range), §4.2 (tips seen side-on: solved by the skeleton), §4.3 (PMMA is not fully dark), §4.4 and §4.5 (the arc is dropped; s = v·t holds), §5 (check C labels, gear above 10, yaw rate), §6, §7, §8, §9.

### 0.2 Findings that change the design
1. **New skeleton: the slit lamp (Our reading, from the physics).** The catalog arc round the ferrule and gear is the shared, forbidden skeleton. The new one follows the object: a fibre lamp whose spray ends in a straight slit instead of a dome. One chrome collar sits low at X 1920, in the steering-column gap; 96 fibres rise out of it and fan left and right; their tips are set in a straight sapphire bar that runs under the readouts, like the slit end of a round-to-line bundle (Newport, above). The gear, the speed and the logo stand on that bar; the 15-pod strip is at the crown. Geometry in §0.8, siblings in §0.7.
2. **The tips face the driver.** Each fibre turns out of the screen where it meets the bar and ends flush with the bar's top face, as headliner stars are set through perforated leather (Rolls-Royce, above). The driver then sits on every tip's axis, inside its 30.7° cone, so a lit tip shows its full end glow. The 2026-11-28 problem (tips seen 90° off axis look dark, §4.2) is gone. A small per-tip cleave tilt gives the headliner's twinkle as a fixed ±10% brightness spread (MODEL, optional): a 5°, 10° or 15° cleave turns the exit cone by 2.46°, 5.00° or 7.68° in PMMA (**Computed**, δ = asin(n sin φ) − φ).
3. **The catalog's maths row holds as written.** The fibres now have different lengths (137 to 735 px), so "a pulse travels at s = v·t along true arc length" needs no equal-length trick. At the brief's 4000 px/s the packet reaches the centre tips after 34 ms and the outermost after 184 ms: a wave that runs out along the bar from the centre on every upshift (**Computed**, §4.8). The "equal optical length" claim of the brief is dropped.
4. **PMMA indices for the drawn fibres.** On the new fan the tightest bend is 69 px. With PMMA (1.49/1.40) no fibre is under the 32.1 px axial limit, and the model loses 1.1% to 12.4% at each fibre's tightest bend (median 8.9%): a faint glint on the outside of the bend, as the lamp photos show. With the catalog's glass pair (1.48/1.46), 84 of 96 fibres bend tighter than 147 px and lose 5% to 68% (**Computed**, §4.8). The glass pair stays in the unit tests.
5. **The shafts glow faintly in the lamps.** Every lit lamp photo shows a faint glow along the shafts in the lamp's colour and a bright knot where the bundle leaves its collar; a telecom cable (photo `09`) stays dark. So the faint side glow of §4.2 (a), with the tip keeping 80%, is the lamp's real look: α = ln(1/0.8)/735 = 3.04 × 10⁻⁴ per px for the longest fibre (**Computed**).
6. **The colour wheel can show two colours at once.** Fantasia photo `05_fantasia_leland_6.jpg` shows the left half of the spray red and the right half cyan; the Crestworth photos show one colour at a time. This supports §5 item 1's "second filter": at the shift point the shift colour enters the beam and the tips warm to it, steady.
7. **The faceplate moves onto the collar's face.** In the lamp the shortest central fibres point straight up at the viewer. Here the 37 central fibres end flush in the collar's face, under a sapphire window, and form the rank-4 hex faceplate directly under the gear.
8. **No "10+" glyph.** `Gear::from_raw` maps raw 0 to R, 1 to 10 to the number and anything else to N; the golden packets send 11 for neutral.
9. **Gear on a flat disc, not a dome.** Cap 160 under a flat sapphire disc (r 106, 6 px bevel): the flat top bends nothing (optics.md §4), and it keeps this dash apart from LiquidGlass's magnifying gear dome. At cap 160 the widest glyph's half-diagonal is about 95 px, inside the 100 px flat top (**Computed** with 0.642 cap, the widest glyph of Saira Condensed ExtraBold as measured for ShibuyaChromaticPrisma; the Bold weight used here is taken as no wider, and the board measures it).

### 0.3 What stays open
- **Telemetry (97% rule).** `tire_combined_slip_fl..rr` (offsets 180 to 192) and `angular_velocity_y` (48, `Signals::yaw_rate`) are decoded at the documented field order only; the golden packets do not cover them, so both wait for real-game check C. The combined-slip unit and the spread threshold stay MODEL; the fallback is body slip β from `velocity` (golden-covered). Everything the core of the dash reads (rpm, idle, max, gear, speed, throttle, brake, acceleration, velocity, the race flag) is golden-covered.
- **Not re-read today:** RP Photonics "Bend losses" and "Fiber bundles" (403 to scripts), Museums Victoria's Webb lamp (bot check), Retro to Go (403), 1stdibs, the FH6 Data Out page (403), Hecht and Senior (not reachable). Their lines keep their 2026-11-28 date.
- **Leads not used:** the 1968 to 1971 Corvette console fibre-optic lamp monitor (fibre ends facing the driver) is known from forum and parts-seller search results only; no photo or primary source was found. The Spectre "Starlight Doors" count (4,796) is reported as fibre by some outlets and LED by others.
- **The bulb's warm-up time** (§3) stays unconfirmed; the 200 ms show stays stylised.
- **The skeleton is Our reading** for the board. The fallback, a one-sided sheaf from a lower-left collar to a rising row of tips, is not recommended: it echoes RetroCyber's rising stepped tach and ShibuyaChromaticPrisma's one-sided fan.
- **Assets:** the Blender fan reference render needs a swept tube in the hero library (§0.6); the faceplate micro texture stays optional.

### 0.4 Photos fetched
29 images in `D:\FH6\dashes\fibre_optic_corona\references\` with `SOURCES.md` (file, URL, licence, size, what it shows). Each was opened. They cover the Fantasia lamp at full resolution off and lit in four colourings (`05_*`, the best look target is `05_fantasia_leland_12.jpg`), the Crestworth Galaxy in four colours and its base label (`04_*`), the Commons lamp and strands (`01`, `02`), Colladon's fountain (`03`), the Rolls-Royce Starlight Headliner (`06`, new), Newport's round-to-slit bundles (`07`, new), a hand-made lamp (`08`), a TOSLINK cable throwing its exit cone onto its own coil (`09`, new, the clearest dark-shaft and bright-tip proof), the NA diagram (`10`), ulexite (`11`, `13`), Teledyne's faceplate figures (`12`) and PMMA end-glow bundles (`14`). The Webb lamp (bot check) and the RP Photonics figures (403) were not fetched. Commons originals were rate-limited, so three Commons files are 1280 or 1920 px thumbnails; the Commons lamp is the full original, copied from the Drive folder (same SHA256 as its 2026-11-28 fetch).

### 0.5 Golden inspection (DESIGN_BAR §1)
Looked at each benchmark's `02_mid_cruise` golden in `tests/golden/images/`.
- **LiquidGlass:** take the dark-field rims on clear sapphire, true black between pieces, the black core under the gear and the logo or name at the static cap. Do not copy its crown rod with 16 cabochons, the speed and data capsules, the magnifying gear dome or the G lens.
- **PorscheAnalog:** take Blender-rendered hardware depth and real polished metal: the chrome collar must read like its bezels at 1:1. Do not copy dials, needles, bezels, numbered scales or the satellite row.
- **BoschDdu:** take tabular digits that never move and one strip that only strobes, with pods that look like real lit hardware (here the faces of thick fibres). Do not copy the housing, the tiles, the labels or the arc tach round the centre.
- **Gt7HoodPro:** take restraint: nothing boxed, dark until alert. Do not copy its filled horizontal bar with the readouts under it; here the readouts stand on a row of points.
- **RetroCyber:** take light from a dark cavity with ghost elements (the unlit fibres at ≤12% are the ghost segments). Do not copy the VFD cavity, the 7-segment digits, the scanlines or its rising stepped tach.

### 0.6 Reuse gate (`kit-and-prebuild-reuse-gate`)
- `KPR1`: yes. There is no `assets/clusters/fibre_optic_corona/` folder, so no `prebuild/manifest.json`. `program/phases/07-cluster-factory/PREBUILD.md` line 25 and the header of `tools/asset-forge/src/prebuild/kits.rs` list FibreOpticCorona as procedural only, with no kit. The Drive `fibre_optic_corona/` folder holds only the two 2026-11-28 references.
- `KPR2`: yes, mapped to `crates/fh6-kit`:
  - fibre optics numbers: `optics::numerical_aperture`, `acceptance_half_angle`, `guided_internal_angle`, `bend_leak_free_ratio`, `bend_loss`, `modal_spread`, `side_glow_attenuation`, `uniform_etch` (the Φ0 e^(−αs) law), `Dispersion::PMMA` — yes;
  - the fibres: each Bézier sampled once at load into a fixed array and drawn as `Shape::Polyline` chunks with round joins (96 fibres × about 24 segments is about 2,300 points, under `MAX_POINTS` 16,384), with the light along each fibre from the law above; or the brief's route (b), a distance and arc-length texture baked at load — yes, inside the dash;
  - tips and halos: `Shape::Circle` with radial `Gradient` halos (the family's rule for halos on black) and bloom — yes;
  - the tip bar, the pod carrier, the gear disc and the collar window: `OpticalGlass` (`paint.rs`) on a flat `Profile` (small bevel), `Dispersion::SAPPHIRE`, `materialize`, `aim` — yes;
  - the collar: `OpticalGlass::metal` with `Conductor::chromium()` (`Metal::Chromium`, Johnson and Christy) — yes;
  - the environment: the analytic studio, or the `liquid_glass` studio map `assets/clusters/liquid_glass/studio_env.png` — yes;
  - springs, digits and strobe: `anim::Spring`, `Hysteresis`, `StrobeClock` — yes;
  - text: MTSDF Saira, Saira Condensed, Titillium Web from `assets/fonts/` — yes;
  - logo: `logo::CarLogo` — yes; dither for long faint gradients: `assets/glass/blue_noise_128.png` — yes;
  - missing in the kit: nothing required.
- `KPR3`: yes. From `crates/fh6-clusters/src/common/`: `VirtualLight`, `HeroGear` and `GearGlyph`, `TabularSpeed` (Saira 300), `ShiftLights` with `shift.rs` (`draw_at` with 15 custom centres, `PodShape::Jewel` for round faces, the outside-in order, strobe and breath), `gball::felt_force` (the faceplate cell), `glass_plate::dimming_pad` (the gear's core), `label::logo_zone` and `micro_label`. Not used: `ribbon.rs` (`arch_270` is the forbidden arc), `tach.rs`, `needle_dial.rs`, `bezel.rs`. `housing.rs`: no housing (`default_for` off). `review.rs`: the standard four states; no race page.
- `KPR4`: yes for planning. `tools/asset-forge/src/hero/` has `mat::sapphire`, `mat::polished`, chromium in `mat`, `Part::lathe` (the collar), `Part::crystal` (the window and disc) and `Part::mesh`. It has no swept tube: LIBRARY GAP, `geom::tube(path, radius, segs) -> Mesh` for `Part::mesh`, so the fan reference render (§8) comes from the library instead of hand-written bpy. No ComfyUI job is needed.
- `KPR5`: yes. Departures written: the new skeleton (§0.2 item 1), PMMA indices (item 4), the flat gear disc (item 9), the faceplate on the collar (item 7), and the dropped equal-length claim (item 3).
- `KPR6` to `KPR9`: NOT ASSESSED (closing-review items; no code or assets yet).

### 0.7 Sibling check (CATALOG "Tell it apart")
| Dash | Skeleton (rank 1 to 3) and hero object | Shares a skeleton with FibreOpticCorona? |
|---|---|---|
| LiquidGlass | horizontal triptych: rod and 16 cabochons at the crown, gear dome at the centre, speed and data capsules | no: its tach is a lit rod at the crown above the gear |
| VernierLoupe | straight rail across the crown with a gliding loupe, gear lens below | no |
| ShibuyaChromaticPrisma | asymmetric line: slit at the left, prism at X 1920, three-band fan to the right | no: its fan leaves the gear's object sideways and on one side |
| SapphireMystery | empty round dial at X 1920, gear under a centre cabochon, lance hand | no |
| DichroicLouvre | two louvre towers at x ±480..700, gear row between | no: nothing stands at the sides |
| LumenEtch | an edge-lit etched slab | no: no slab; the light rises in separate strands |
| ApertureNine | an iris round the gear at X 1920 | no |
| VisionPetals (Abstract, Liquid Glass family) | a flower of petals round the gear, an arc over the top | no |
| VisionSpatialGlass (Apple Vision, Liquid Glass family) | a triptych of panes at depth, a blade on top | no |
| Old FibreOpticCorona brief | 210° arc of tips round the ferrule that holds the gear | the forbidden shared skeleton (with the old DichroicLouvre, LumenEtch and ApertureNine briefs); dropped |

What keeps FibreOpticCorona apart: it is the only one whose rank-3 figure lies **below** the readouts and **converges to one point**, the collar in the steering-column gap. Its tach is a straight, level row of points (the slit) that the gear and the speed stand on; nothing wraps the gear, and nothing but the pod strip sits at the crown. It follows the physics: light enters at one collar, is guided unseen through dark strands, and shows only where each strand ends, facing the driver. At thumbnail size it reads as a lamp: one bright collar low in the centre, a fan of faint threads rising from it, a straight row of bright points across the top of the fan, and the readouts on that row. Across categories, Gt7HoodPro also has a horizontal bar with the readouts on the other side of it; it is a filled bar in the Motorsport category, so the rule does not apply, but the board keeps the tips as points.

### 0.8 Board brief
Local 4K px around the cockpit anchor (1920, 1835), x right, y down. The envelope is **1440 × 560**, x −720..+720 and y −320..+240 (tokens `layout.cockpit.envelope`, `fh6-kit` `Layout`; the brief's 1440 × 420 is superseded by the tokens). Angles clockwise from 3 o'clock. Geometry **Computed** (`node`, §4.8); sizes are proposals.

| Rank | Zone | Size and place (local px) | Notes |
|---|---|---|---|
| 1 | Shift strip | 15 round pods Ø26, the polished faces of 8 mm PMMA rods seen end-on, 53 px apart in a clear sapphire carrier 768 × 36 at x −384..+384, y −316..−280 | Outside-in; the only part that strobes (10 Hz from the shift point, starting lit; a 2 Hz breath in reduced-flash mode). 36 px ≤ 42; span 768 ≥ 720. |
| 1 | Gear | Saira Condensed 700, cap 160, centred (0, −166), glyph y −246..−86; black core (alpha 0.92) under a flat sapphire disc r 106 (bevel 6, H 6, b 0), y −272..−60 | 8 px clear of the strip and of the bar. Flat top r 100 covers the widest glyph (half-diagonal about 95). Brightest thing on the dash. |
| 2 | Speed | Saira 300, cap 112, tabular, ghost 8s, centred (−400, −166), 3 cells about 210 wide (x −505..−295); unit Titillium Web 600, 22 px, at (−400, −84) | 400 px from the gear (limit 460); on true black. |
| 5 | Logo or name | 220 × 44 wordmark or ≤ 96 crest centred (+400, −166) | `label::logo_zone` (brand, name or both); ≤ 20% luminance. |
| 3 | Tip bar (the slit) | Clear sapphire bar 1360 × 24 at x −680..+680, y −52..−28; 96 tips at y −40, x = ±(7 + 14k), k = 0..47, pitch 14 | Tips flush with the bar's face, pointing at the driver; core 2 px with a polished bead r 4. Lit centre-out by rpm, 48 per side mirrored (129 rpm a tip for idle 800 and shift 7,000; 222 for idle 1,000 and a 12,000 rpm limiter at the 97% shift point; 74 for idle 800 and a 4,500 rpm diesel). |
| 3 | Fan | 96 PMMA fibres (n 1.49 / 1.40), 2 px cores, cubic Béziers from the collar's upper rim (right half leaving at −82° to −8°, left half mirrored at −98° to −172°) up into the bar's underside, arriving vertical | Lengths 137 to 735 px; tightest bend 69 px (fibre k = 14, the tip at x ±203); every fibre stays between y −28 and +190, never above the bar. Unlit ≤ 12% luminance; lit in primary with faint side glow (tip keeps 80%); bend glints at the model's 1% to 12%. The first ~20 px out of the collar drawn as one bundle root (exits are 1.76 px apart there). |
| 4 | Collar and faceplate | Polished chrome ferrule r 64 centred (0, +172), y +108..+236; its face a clear sapphire window r 52 over a 37-cell hex faceplate, pitch 14 (96 × 85 px), cells Ø12 | Directly under the gear. Lit cell = felt force (0.5 g per ring, clamp at ring 3); neighbours at 30%, spreading with slip (MODEL until check C, β fallback). Brake > 0.6: the window's rim takes the caution role and thickens. |

Everything sits inside x ±680, y −316..+236.

States to draw (cockpit only):
- **01 idle (about 800 rpm):** no tips lit; every fibre a faint unlit hairline; the collar face's centre cell lit; strip dark; gear N, speed 0; the collar and disc rims show the key light at rest (upper left).
- **02 mid cruise (4,000 rpm, idle 800, shift 7,000):** 25 tips lit each side (48 × 3,200 / 6,200 = 24.8), centre-out to x ±343; their fibres primary with faint side glow, tips white but below the gear's ink; strip dark; faceplate cell one ring forward.
- **03 redline strobe:** all 96 lit, tips eased to the shift colour and steady; the strip on its lit frame; bend glints at their model value; the gear's colour unchanged.
- **04 drift braking:** the light swung 25° (rims on the collar, the disc and the bar moved together); faceplate cell forward and to the side at ring 2 to 3 with its neighbours lit; the window rim in caution and thicker; lit tips falling back towards the centre.
- **Signature frame:** an upshift wave half way: centre tips just flashed (60% for one frame), the packet running out along the outer lit fibres with its 6.4% modal tail.

The glass rule, applied: clear `OpticalGlass` only. Sapphire for the bar, the pod carrier, the gear disc and the collar window; the collar is chrome by the conductor Fresnel, not paint. No frost, no flat tint, no painted rim, no fresnel band. The fibres are light guides drawn as light under the glass. Colour comes only from the light in the fibres (primary; the shift colour on the tips at the limiter), from the faceplate cell's light, and from the studio mirrored in the rims; the glass adds none (sapphire absorption over these depths is nil).

### 0.9 What the build thread can skip
- The reference pass and the photo fetch: done (29 photos and `SOURCES.md` in `D:\FH6\dashes\fibre_optic_corona\references\`). Copy them to the Drive `references` folder when Drive is in use.
- Re-reading the sources marked as re-read in §0.1, and re-running §4 and §4.8: done today.
- The fibre optics kit work (closed in commit f7a35e17), the tip far-field LUT (not needed: the tips face the driver), and any equal-optical-length work (dropped: s = v·t holds).
- The 5-golden inspection, `KPR1` to `KPR5` and the sibling check: done above; redo them only if the board changes the skeleton.
- Choosing the index pair: PMMA for the drawn fibres, the glass pair kept in the tests.

Still for the thread: the Penpot board from §0.8, the hero library's swept tube and the Blender fan reference render, the optional faceplate texture, the check C items, and everything from step 2 on.

## 1. The benchmark

**The benchmark is the 1970s fibre-optic table lamp**: a bundle of fibres held in one collar over a bulb and a turning colour wheel, spraying up and out, with light showing only at the tips. The named instance is the **Fantasia fibre-optic lamp** (US, 1970s): an auction record describes a chrome-plated base with a "central dome with protruding fiber optic cables which rotate and change colors when turned on" (**Cited**, Leland Little lot 1146). Two period lamps of the same kind back it up: the Crestworth Galaxy, made in Poole, England, in the 1970s, with "around 40,000 glass optical fibre" and a motor that turns through seven colours "with a slight whirring sound" (**Cited**, Antiques Atlas listing; Retro to Go), and the Webb lamp in the Museums Victoria collection, "a three-tiered cascade of white fibres" in a ball-shaped body, its base label reading 240 V 10 W with a 12 V 8 W bulb (**Cited**, Museums Victoria item 2095461; not re-read 2026-12-01, the page now answers scripts with a bot check).

| # | What makes it recognisable | Label and source |
|---|---|---|
| 1 | Many fibres leave one small collar (the ferrule) and fan out under their own stiffness into a dome or fountain | **Cited**, Fantasia lot ("central dome with protruding fiber optic cables"); Webb ("cascade of white fibres inserted into a ball") |
| 2 | Light shows at the tips only: the shafts stay nearly dark because the cladding traps the light by total internal reflection; end-emitting fibre makes "a small spotlight effect (also called 'end glow')" | **Cited**, FOA "Fiber Optic Lighting" |
| 3 | The light source is in the base: a bulb, sometimes with "colored filters ... in a wheel powered by a small electrical motor" | **Cited**, FOA; Crestworth listing (seven colours, motor) |
| 4 | Each tip throws a narrow cone set by the fibre's NA, so a tip pointing at the eye is a bright point and one pointing away is dark; the cloud of tips sparkles as the head turns | **Cited** for the cone (FOA: light "will exit the fiber in a cone that shows the size of the NA"); the sparkle is **Our reading** of rows 1 and 4 together |
| 5 | Colour comes from the source. With a one-colour wheel every lit fibre carries the same colour at one moment, changing together (Crestworth photos `04_2` to `04_5`). (corrected 2026-12-01) A wheel whose filter covers only part of the bundle's input face lights two groups in two colours at once: Fantasia photo `05_fantasia_leland_6.jpg` shows the left half red and the right half cyan | **Cited**, FOA ("by automating the filters, vary colors"); Crestworth listing; photos in `D:\FH6\dashes\fibre_optic_corona\references\` |
| 6 | Decorative fibre today is PMMA, 0.75 mm and 1.0 mm end-glow strands sold in bundles of 50 to 600 | **Cited**, superlightingled end-glow product page |

**Our reading.** A glance must catch: one bright collar, a fan of thin dark strands, and a crown of bright points. That matches the brief's ferrule, unlit cores and bead tips. The rule that makes it real is the second row: the shafts are dark. A 2 px core on the assumed 55-inch C1 is 0.63 mm (**Computed**, 1.2176 m / 3840 = 0.317 mm per px), the size of a real 0.75 mm decorative strand, so the brief's scale is the lamp's scale.

**The faceplate (rank 4) has its own real object**: the fused fibre-optic faceplate, millions of fibres fused into a plate that carries an image from its back face to its front. Recognisable by its fused multifibre blocks and by black absorber (EMA) fibres between the cores that soak up stray light, about 6% of the fibres in statistical EMA (**Cited**, Teledyne Vision Solutions note on fibreoptic faceplates). (corrected 2026-12-01) Teledyne calls the "chicken-wire patterns at the multi-multi boundaries" a line blemish, a manufacturing fault, not a feature to copy; its Figs. 5 and 7 draw the multifibres as hexagons of close-packed fibres (photo `12_teledyne_faceplate_fig2.png`). The natural version is ulexite, the "TV stone", which shows a printed letter on its top surface (**Cited**, CU Boulder demo page).

**Better target?** None found. The Colladon light fountain (1884) is the ancestor of the lamp and a good mood reference, not a target. (corrected 2026-12-01) The lamp stays the benchmark, and two real objects now back the new skeleton (§0.2): the Rolls-Royce Starlight Headliner, an automotive display of fibre tips set through perforations and facing the occupant, "hand-trimmed at different angles to achieve a twinkling effect" (**Cited**, Rolls-Royce newsroom, 2019), and the round-to-slit fibre bundle, a round ferrule at one end and a straight slit of fibre ends at the other (**Cited**, Newport 77538 and 77539).

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK class: a fibre-optic lamp, fan from one collar, lit tips (CC0) | https://commons.wikimedia.org/wiki/Special:FilePath/Fiber_Optic_Lamp.jpg | [Commons file page](https://commons.wikimedia.org/wiki/File:Fiber_Optic_Lamp.jpg) |
| 2 | A bundle of optical fibres: dark strands, bright end faces | https://commons.wikimedia.org/wiki/Special:FilePath/Fibreoptic.jpg | [Commons file page](https://commons.wikimedia.org/wiki/File:Fibreoptic.jpg) |
| 3 | BENCHMARK: Fantasia lamp, chrome dome, rotating colour-changing fibres | lot gallery | [Leland Little lot 1146](https://www.lelandlittle.com/items/254259/fantasia-fiber-optic-lamp?listId=487) |
| 4 | Fantasia rotating lamp, circa 1970 (page text did not load) | dealer gallery | [1stdibs](https://www.1stdibs.com/furniture/lighting/table-lamps/fantasia-fiber-optic-rotating-lamp/id-f_1279502) |
| 5 | Crestworth Galaxy, Poole, 40,000 glass fibres, seven-colour wheel | listing gallery | [Antiques Atlas](https://www.antiques-atlas.com/antique/1970s_crestworth_galaxy_fibre_optic_table_lamp_a5573/as592a5573) |
| 6 | Webb lamp, three-tier cascade in a ball, 12 V 8 W bulb | museum photo | [Museums Victoria](https://collections.museumsvictoria.com.au/items/2095461) |
| 7 | Colladon's light fountain, La Nature, 1884 | https://commons.wikimedia.org/wiki/Special:FilePath/DanielColladon%27s_Lightfountain_or_Lightpipe,LaNature(magazine),1884.JPG | [Commons file page](https://commons.wikimedia.org/wiki/File:DanielColladon%27s_Lightfountain_or_Lightpipe,LaNature(magazine),1884.JPG) |
| 8 | Acceptance-cone diagram of a step-index fibre | page figure | [Wikipedia: Numerical aperture](https://en.wikipedia.org/wiki/Numerical_aperture) |
| 9 | Bend loss: a mode pushed out of a bent fibre (Figure 1) | page figure | [RP Photonics: Bend losses](https://www.rp-photonics.com/bend_losses.html) |
| 10 | Ray-traced loss in curved multimode fibres against bend radius | paper figures | [Achenbach and Cobb](https://ar5iv.labs.arxiv.org/html/nucl-ex/0606024) |
| 11 | Ulexite carrying a letter to its top face (Figure 1) | page figure | [CU Boulder demo](https://physicslabs.colorado.edu/demos/optics/geometrical-optics/total-internal-reflection/ulexite-fiber-optic-rock/) |
| 12 | Faceplate EMA layouts (Figs. 4 to 7) | page figures | [Teledyne note](https://www.teledynevisionsolutions.com/learn/learning-center/scientific-imaging/utilizing-fiberoptics-for-indirect-detection-of-x-rays/) |
| 13 | End-glow PMMA fibre bundles, 0.75 and 1.0 mm | product images | [superlightingled](https://www.superlightingled.com/end-glow-fiber-optic-cable-for-ceiling-star-light-p-2880.html) |

Drive `references` folder: https://drive.google.com/drive/folders/1BYCTehnESJMeUurXuoa_ArxzorkDv9JQ (inside `fibre_optic_corona`, folder ID 1kBUTY4bSqLdfyxrUZabDYzCxrnjZIz-x). It holds `SOURCES.md` with all 13 entries; 3 have direct image URLs, the rest name the page and figure for the PC to fetch. No image bytes were saved from here. The photos inside entries 1 and 3 to 6 were not viewed by this run (no image tool); step 1 checks that each shows what its listing text says.

(corrected 2026-12-01) Step 1 fetched and opened 29 images into `D:\FH6\dashes\fibre_optic_corona\references\` with a new `SOURCES.md` (§0.4). Rows 1, 2, 3, 5, 7, 8, 11, 12 and 13 above are there (row 1 = `01`, row 2 = `02`, row 3 = `05_*`, row 5 = `04_*`, row 7 = `03`, row 8 = `10`, row 11 = `13*`, row 12 = `12_*`, row 13 = `14*`); rows 4, 6, 9 and 10 were not fetched (§0.3). What the photos show matches the listings, with two corrections: row 2's strands show a faint shaft glow, and row 3's lamp also shows two colours at once (§1 row 5). New: `06` Rolls-Royce Starlight Headliner, `07` Newport round-to-slit bundles, `08` a hand-made fibre lamp, `09` a TOSLINK cable throwing its exit cone onto its own coil, `11` ulexite.

## 3. How the real thing behaves, with motion notes

The lamp has three behaviours: on, the colour wheel turning, and (Fantasia) the fibres turning. Light in the fibre is instant. Every dash timing below that physics would make instant is labelled **stylised**.

| State | The benchmark | The dash (brief, checked) |
|---|---|---|
| Start-up | Switch on; the small bulb comes up to heat and the tips brighten with it (warm-up time unconfirmed); the wheel motor starts | Show: recommended, the launch flux at the ferrule rises over 200 ms like a warming bulb, and all lit tips rise together (light is instant along the fibres). The family's materialise grows thickness; here only the sapphire disc grows, and the fibres' light follows the bulb |
| Idle | Slow colour cycle, steady sparkle | Fibres below idle unlit (alpha 30, at most 12% luminance), gear lit, faceplate centre cell lit |
| Cruise | n/a | Lit-fibre count follows rpm; nothing moves but light |
| Pull to the limiter | n/a | Fibres fill in rpm order, the pod strip fills over the last stages, throttle raises the launch flux |
| Limiter | n/a | Only the 15-pod strip strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; lit fibres steady; tips warm to the shift colour (CATALOG "Flash and telemetry") |
| Gear change | n/a | Packet out along every lit fibre on an upshift, inward on a downshift (§4.5, §7) |
| Braking | n/a | Caution on the faceplate rim |
| Drift / lateral G | Fantasia's turning fibres are the nearest real motion | Lit faceplate cell follows the felt force; light azimuth on the ferrule rim (`common::VirtualLight`, up to 25° at 1.5 g, optics.md §7) |
| Reverse / neutral | n/a | R or N on the gear disc (corrected 2026-12-01: the gear is no longer on the ferrule, §0.2); fan as usual |
| Shut-down | Switch off: tips go dark as the filament cools | Host hides in 1 frame (family rule) |

**What stays still:** the ferrule, every fibre's path, the tip crown and the faceplate grid. Only light changes. That is the lamp's own character (it is a still object that glows), and it keeps the fan from reading as moving greeble.

## 4. The maths / physics

### 4.1 Acceptance cone (the catalog row)

**Cited:** for a step-index fibre in a medium of index n, $n \sin\theta_{max} = \sqrt{n_{core}^2 - n_{clad}^2}$, derived from Snell's law at the end face and the critical angle $\theta_c = \arcsin(n_{clad}/n_{core})$ at the core wall; NA is defined as $\sqrt{n_{core}^2 - n_{clad}^2}$ (Wikipedia "Numerical aperture", fibre-optics section, which cites the RP Photonics entry). Light also leaves the tip in the same cone (FOA).

**Computed** with the row's n1 = 1.48, n2 = 1.46: NA = 0.24249, acceptance half-angle in air 14.033° (full cone 28.07°). Inside the core the steepest guided ray makes 9.430° with the axis, and it meets the wall at 80.570° from the normal, the critical angle. The relative index step is Δ = (n1 − n2)/n1 = 0.01351. **The catalog row is correct** (0.2425 and 14.03°).

**Our reading on the pair.** 1.48/1.46 is a low-NA glass pair (n2 is close to fused silica, 1.4585 in optics.md §1). The benchmark lamps' fibres are glass or PMMA with a much larger step: PMMA POF has a core of 1.49 and fluorinated cladding below 1.40 (**Cited**, Wikipedia "Plastic optical fiber"), and lighting fibres have NA 0.3 to 0.6 (**Cited**, FOA). (corrected 2026-12-01) FOA's exact words pair "acceptance cones of 30-60 degrees" with "NAs of 0.3-0.6"; a full cone of 30° to 60° is NA 0.26 to 0.50 (**Computed**, sin 15° and sin 30°), so read FOA's range as loose. **Computed** for 1.49/1.40: NA 0.5100, half-angle 30.66°. §4.3 shows why the board may want the larger NA. The row's values stay asserted either way; adding the PMMA pair is a choice for the lead.

### 4.2 Why the side is dark and the tip glows

Every ray inside the acceptance cone meets the core wall beyond θ_c and is totally reflected, so none leaves through a smooth side (**Cited**, FOA: the cladding "traps the light in the core"; derivation as in §4.1). It leaves only at the end face, in the NA cone. Side-glow fibre is made on purpose with "a rough interface between the core and the cladding to scatter some of the light out" and so has high attenuation (**Cited**, FOA); twisting end-glow fibre also raises side emission (**Cited**, Wikipedia POF, citing Zhang et al. 2024).

**Consequence for the brief (Our reading).** "Carrying light visibly from the ferrule to the tip" is side glow, not end glow. With end-glow physics a lit fibre's shaft stays as dark as an unlit one. Two honest ways to show the lit shaft: (a) **faint side glow**, guided flux $\Phi(s) = \Phi_0 e^{-\alpha s}$ along arc length s with side radiance $\propto \alpha\Phi(s)$, labelled MODEL, with α set so the tip keeps most of the light; for the tip to keep 80% over the longest fibre (481 px, §4.4), **Computed** α = ln(1/0.8)/481 = 4.64 × 10⁻⁴ per px; (b) **bend leaks only** (§4.3): the shaft is dark except where it curves tightly. Recommended: (a) at low level, so a lit fibre reads at a glance, with (b) as the physical accent. (corrected 2026-12-01) The lamp photos support (a): every lit lamp shows a faint glow along its shafts and a bright knot at the collar (`04_2` to `04_5`, `05_6` to `05_12`, `14b`), while a telecom cable stays dark along its length (`09`). On the new fan the longest fibre is 735 px, so α = ln(1/0.8)/735 = 3.04 × 10⁻⁴ per px keeps 80% for its tip (**Computed**).

**The tip seen side-on.** The screen view is orthographic along −z (optics.md §0), and the fibres lie in the screen plane, so the viewer stands 90° off every tip's axis, far outside a 14° (or 31°) cone. A plain cleaved tip would look dark. The tip shows only by what the bead scatters. **Our reading:** treat the polished bead as a scattering end whose visible glow is proportional to the flux arriving at the tip, Φ(L); this is a MODEL, stated as such. The real lamp's sparkle (§1 row 4) is the alternative: give each tip a small fixed out-of-plane tilt and light it by the top-hat far field within the NA, which makes a few tips brighter than others. It risks reading as noise; the board decides. (corrected 2026-12-01) The new skeleton removes the problem: each tip turns out of the screen at the tip bar and points at the driver, as headliner stars do, so the viewer is on its axis and inside the cone, and a lit tip shows its full end glow (§0.2 item 2). The scattering-bead MODEL is no longer needed; the sparkle becomes an optional fixed ±10% spread from small cleave angles.

### 4.3 Bend leak (macro-bend loss)

**Cited:** bend losses "rise very quickly once a certain critical bend radius is reached", which is "a few millimeters" for fibres with high NA (RP Photonics, "Bend losses"). Ray tracing of curved multimode plastic fibres (core 1.6, cladding 1.49) finds that a bend radius over 65 times the fibre radius loses under 10%, and the loss happens in a transition region at bend angles near π/8 (**Cited**, Achenbach and Cobb, arXiv nucl-ex/0606024, abstract).

**Computed (2D ray model).** In a bend of radius R (to the axis), a ray at radius r0 and angle ψ to the local axis keeps the invariant b = r0 cos ψ; it meets the outer wall (radius R + a) at sin α = b/(R + a) and escapes if that is below n2/n1. A ray travelling along the axis from the inner wall is the hardest case that is still trapped at large R, which gives the leak-free condition for axial rays:

$$\frac{R}{a} \ge \frac{n_1 + n_2}{n_1 - n_2}$$

For 1.48/1.46 that is **R/a ≥ 147.0**; for PMMA 1.49/1.40, **32.1** (1.4905/1.402: 32.7). Rays near the edge of the cone escape at any finite R, so the loss is gradual. A MODEL of the first-bend loss, uniform entry position and uniform ψ within the guided range, in the plane of the bend only (meridional rays, no skew rays; 400,000 samples, seed 1):

| R/a | 20 | 32.7 | 50 | 64 | 100 | 147 | 300 | 1000 |
|---|---|---|---|---|---|---|---|---|
| Lost, n 1.48/1.46 | 0.905 | 0.848 | 0.769 | 0.706 | 0.545 | 0.332 | 0.135 | 0.038 |
| Lost, n 1.49/1.40 | 0.573 | 0.315 | 0.180 | 0.135 | 0.083 | 0.056 | 0.027 | 0.008 |

Sanity check: the PMMA row at R/a 64 (13.5%) sits near Achenbach and Cobb's under-10% at 65 for an even larger NA (0.583), and their 3D tracing includes skew rays, which this 2D model does not. Use the table for look, not for accuracy.

**What it means on screen.** With 2 px cores, a = 1 px, so the brief's 1.48/1.46 fibres need **R ≥ 147 px** to stay dark at their bends; PMMA needs only 33 px. The leaked light leaves on the **outside** of the bend, over the first part of it. On the natural fan of §4.4, 60 of 96 fibres bend tighter than 147 px somewhere (the tightest, fibre 35, at 63.7 px), and none bends tighter than 32.7 px. So with the row's indices most fibres would glow at their bends and lose up to 70% before the tip; with PMMA indices the fan is dark and clean. (corrected 2026-12-01) Not fully dark: by this note's own table PMMA still loses 5.6% at R/a 147 and 13.6% at 64, because steeper rays leak at any radius. On the new fan (§4.8) PMMA loses 1.1% to 12.4% at each fibre's tightest bend, a faint glint and not a glow; the glass pair loses 5% to 68%. **Recommended (Our reading):** PMMA indices for the drawn fibres, and use the leak deliberately as a soft glint on the outside of each fibre's tightest bend, scaled by the model's lost fraction.

### 4.4 The fan's geometry

(corrected 2026-12-01) This section and the next measure the catalog's 210° arc round the ferrule, which step 1 drops as the shared sibling skeleton (§0.7). The numbers below are checked and still true for that layout; the new skeleton's numbers are in §4.8.

Assumed for the numbers (the board sets the layout): the ellipse is centred on the ferrule, the 210° arc runs from −15° to 195° (y up), tips are spaced evenly by arc length, the ferrule face has r = 120 px, fibre i leaves the rim at angle −15° + 210° i/95 along the radius and arrives normal to the ellipse, and the cubic's handles are a third of the chord (natural handles).

| Quantity | "600×260" as full size (semi-axes 300, 130) | as semi-axes (600, 260) |
|---|---|---|
| 210° arc length | 773.4 px | 1546.7 px |
| Tip pitch, 96 tips | **8.14 px** | **16.28 px** |
| Most tips at the brief's 14 px minimum | 56 | 111 |

**Computed.** Only the semi-axis reading meets the brief's own "tip spacing ≥ 14 px". At the rim, 96 fibres over 210° are 4.63 px apart (2 px cores with 2.6 px gaps, a moiré risk on WRGB); over the full circle they would be 7.85 px apart. On the semi-axis reading, chords run from 140.1 px (apex) to 480.6 px, and natural arc lengths from 140.1 to 481.1 px (ratio 3.43).

### 4.5 The pulse: light speed, equal length and equal arrival

**Light speed (Computed):** in a 1.48 core light moves at c/n1 = 2.026 × 10⁸ m/s, which is 6.39 × 10¹¹ px/s on the 0.317 mm pixel; it crosses 500 px in 0.78 ns. The brief's 4000 px/s is 1.6 × 10⁸ times slower. The packet is **stylised intentional motion**, and the note on the dash says so.

**Equal optical length is not reachable cleanly.** Each fibre is a cubic with fixed ends and fixed end directions, so two handle lengths (h0, h1) are its only freedom. Equal length means $L_i(h_{0,i}, h_{1,i}) = L^*$ for every i, with $L^* \ge \max_i |P_3 - P_0|$, the longest chord (480.6 px). For a fibre whose ends and end tangents are nearly collinear (the apex fibre), extra length comes only from a cusp or a loop: **Computed**, the apex fibre's length stays at 140 px up to h = 100 px and then grows only through a cusp (minimum curvature radius 0.1 px at h = 150). Any fibre that does reach L* without a loop needs a bend whose radius obeys, for a single arc, $2R\sin(L^*/2R) = c$: with L* = 481 px that gives R = 101 px for the apex chord and 115 px for a 198 px chord, and a leak-free single arc at 147 px needs a chord of at least 293 px. **Constraint:** fibres of different shapes can share an arc length only if every chord is at most L* and every fibre can spend its excess length (L* − c_i) in bends of radius ≥ R_min (147 px for 1.48/1.46, 33 px for PMMA); short-chord fibres would have to wander sideways in S-curves, which breaks the clean fan. Tips on a circle concentric with the ferrule make every chord equal and satisfy it trivially, but the brief chose an ellipse.

**Recommended (Our reading): equal arrival time instead of equal length.** Each packet runs at $s_i(t) = L_i \cdot e(t/T)$ with one easing e and one duration T for all fibres, so all tips flash in the same frame whatever their length. With T set by the longest fibre at the brief's speed, **Computed** T = 481.1/4000 = 120.3 ms (7.2 frames at 60 Hz) and the apex packet moves at 1165 px/s. A real pulse also smears: the steepest guided ray travels n1/n2 = 1.0137 times further than the axial ray (**Computed** from the 9.43° internal angle, 1/cos 9.43° = 1.0137), so the packet's tail can lag by 1.37% of the distance run: 6.6 px over 481 px for 1.48/1.46, and 6.43% (30.9 px) for PMMA (1.49/1.40 = 1.0643). That gives the packet a physically grounded comet tail.

(corrected 2026-12-01) On the new skeleton the fibres differ in length (137 to 735 px), and the catalog row's s = v·t along each fibre's true arc length applies as written: the packet reaches the centre tips first and the outer tips last, a centre-out wave along the tip bar (34 to 184 ms at 4000 px/s, §4.8). Equal arrival is no longer needed, and the brief's "equal optical length" is dropped. The PMMA tail is 6.43% of the distance run: 8.8 px on the shortest fibre, 47.2 px on the longest (**Computed**).

### 4.6 The faceplate

**Computed:** centred hexagonal numbers H(k) = 3k(k − 1) + 1 = 1, 7, 19, 37, 61 for k = 1 to 5. **The row is correct**; the brief's 37 cells are k = 4, a centre and three rings. Circles close-packed on a hexagonal grid fill π/(2√3) = 0.9069 of the plane.

**Felt force to a cell (Our reading, with test values).** Scale the felt-force vector so 1.5 g reaches ring 3 (0.5 g per ring), clamp its length at 1.5 g, convert to axial hex coordinates (pointy-top: r = 2y/√3, q = x − r/2) and cube-round. **Computed:** (0, 0) → cell (0, 0), ring 0; (0.5 g, 0) → (1, 0), ring 1; (1.5, 0) and (3, 0) → (3, 0), ring 3; (−1.0, 1.0) → (−3, 2), ring 3; (0.2, −0.1) → centre. Pure longitudinal force lands on a tie between two cells in this orientation ((0, 0.5) rounds to (−1, 1) against (0, 1)); flat-top moves the tie to pure lateral force. Recommended: pick the orientation by which axis matters more and add hysteresis at cell edges.

**Spread to the neighbours as grip goes.** A faceplate's EMA exists to absorb light that strays into neighbouring fibres (**Cited**, Teledyne). "Grip going, light spreads to the 6 neighbours" is therefore crosstalk: the plate's absorber failing. **Our reading:** neighbour level = 30% × clamp((s − 1)/0.5, 0, 1) above the brief's 30% rest share, where s is the largest combined slip (MODEL thresholds, §5).

### 4.7 Values for the unit tests

| Test | Inputs | Value |
|---|---|---|
| NA, half-angle (row) | n1 1.48, n2 1.46 | 0.2425; 14.03° (full 28.07°) |
| Internal guided angle, critical angle | same | 9.430°; 80.570° |
| PMMA pair (if adopted) | 1.49, 1.40 | NA 0.5100; 30.66° |
| Axial-ray leak-free bend | same pairs | R/a ≥ 147.0; ≥ 32.1 |
| Hex numbers (row) | k 1 to 5 | 1, 7, 19, 37, 61 |
| Modal smear | 1.48/1.46; 1.49/1.40 | 1.37%; 6.43% of distance (n1/n2 − 1) |
| Pulse duration at 4000 px/s | longest natural fibre 481.1 px | 120.3 ms |
| Tip pitch | 210° arc, 96 tips, semi-axes 600 × 260 / full 600 × 260 | 16.28 / 8.14 px |
| Faceplate cells | felt force as in §4.6 | the five pairs listed there |
| Bend loss, first bend (added 2026-12-01) | R/a 64, 147; both pairs | glass 0.707, 0.332; PMMA 0.136, 0.056 (kit `bend_loss`, within 0.004) |
| Side glow for the new fan (added 2026-12-01) | 80% at the tip over 734.7 px | α 3.04 × 10⁻⁴ per px |
| Upshift wave (added 2026-12-01) | 4000 px/s; lengths 136.9 and 734.7 px | 34.2 ms and 183.7 ms |
| Tip positions (added 2026-12-01) | 48 per side, pitch 14 | x = ±(7 + 14k), k 0..47; span 1330 px |
| Cleave tilt (added 2026-12-01) | PMMA n 1.49; φ 5°, 10°, 15° | exit axis turns 2.46°, 5.00°, 7.68° |

### 4.8 The new skeleton's numbers (Computed 2026-12-01)

Inputs, for the slit-lamp skeleton of §0.2 and §0.8 (local px, y down): the collar centred at (0, +172) with radius 64; 48 fibres per side; fibre k (0 at the centre) leaves the collar's rim at angle −82° + 74° × k/47 on the right (mirrored on the left), heading straight out from the rim; it ends at the tip bar's underside at (7 + 14k, −28), arriving vertically. Each fibre is a cubic Bézier whose two handle lengths (a and b times the chord, each searched from 0.15 to 0.9 in steps of 0.025) are chosen to give the largest smallest radius of curvature without rising above the bar. Lengths and radii by 2,000-step sampling; bend loss by the kit's `bend_loss` integration (ported to `node`, 1,000 steps).

| k (tip x) | Length px | Tightest radius px | PMMA loss there | Glass-pair loss there |
|---|---|---|---|---|
| 0 (7) | 136.9 | 304.1 | 2.6% | 13.2% |
| 5 (77) | 152.9 | 113.1 | 7.3% | 48.5% |
| 10 (147) | 194.7 | 72.5 | 11.8% | 66.8% |
| 14 (203) | 240.7 | 69.4 (the tightest) | 12.4% | 68.2% |
| 20 (287) | 320.8 | 73.2 | 11.7% | 66.5% |
| 30 (427) | 452.6 | 93.7 | 8.9% | 57.3% |
| 40 (567) | 608.4 | 125.9 | 6.5% | 42.7% |
| 47 (665) | 734.7 | 156.7 | 5.2% | 29.9% |

Over all 96 fibres: lengths 136.9 to 734.7 px; tightest radius 69.4 px; PMMA loss 1.1% (fibre k = 1, radius 734) to 12.4% (median 8.9%); 0 fibres under PMMA's 32.11 px axial limit; 84 fibres under the glass pair's 147 px; glass-pair loss 5.2% to 68.2%. Every fibre stays between y −27.6 and +189.6, so none crosses the readouts. Exits on the collar rim are 1.76 px apart, so the first ~20 px are drawn as one bundle root. Arrival at 4000 px/s: 34.2 ms (centre) to 183.7 ms (ends); at 6000 px/s, 22.8 to 122.5 ms. If the board moves the collar or the bar, rerun the same search (a 10 px move changes the lengths by a few percent).

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Lit fibres, in rpm order (rank 3) | `rpm`, `idle_rpm`, `max_rpm`; `Signals::shift_rpm` | verified | N = round(96 × clamp((rpm − idle)/(shift − idle))), left to right along the arc; `fh6_kit::Hysteresis` on N; a fibre is on or off, never half lit. (corrected 2026-12-01, new skeleton) N = round(48 × clamp(…)) per side, lit centre-out along the tip bar, both sides together; the hysteresis band at least one tip |
| 15-pod strip (rank 1) | `Signals::shift_fraction` | verified | outside-in over the last stages; strobe from the shift point, clock starting lit |
| Launch flux at the ferrule | `throttle` (accel) | verified | Φ0 = 60% to 100% (the brief's core 60→100%); the profile along each fibre follows §4.2 (a), so the gradient is physical and only its level moves |
| Ferrule glyph, pulse direction | `gear` | verified | glyph swap; up or down from the gear delta; R, N, 1 to 10, "10+" above 10. (corrected 2026-12-01) No "10+": `Gear::from_raw` gives R for raw 0, the number for 1 to 10 and N for anything else, and the golden packets send 11 for neutral. The glyph now sits on the gear disc, not the ferrule |
| Speed (rank 2) | `speed`, unit | verified | tabular, Hysteresis 0.6 |
| Lit faceplate cell (rank 4) | `g_lat`, `g_long` | verified | §4.6, spring-smoothed (the 60 ms G smoothing of `SignalSmoother`), neighbours at 30% |
| Spread to 6 neighbours | `tyre_combined_slip` (tire_combined_slip_fl … rr, offsets 180 to 192) | decoded at the documented field order only; the golden packets hold 0 there, so it waits for real-game check C (corrected 2026-12-01: "offset confirmed at check C" meant "to be confirmed") | s = max of four; spread above s = 1 (the field's unit and range are unconfirmed; the threshold 1 follows the LumenEtch note's choice and is a MODEL until check C). Fallback: body slip β = atan2(v_x, v_z) from `velocity` (verified), spread from |β| 6° to 15° |
| Light azimuth on the ferrule rim | `g_lat` (and `g_long` for the lean) | verified | `VirtualLight`, −135° + 25° clamp(g/1.5); the rim line comes from Fresnel on the sapphire profile (optics.md §3, §7), never a painted rim |
| Faceplate rim caution | `brake` | verified | caution role on above 0.6, eased; plus a weight change so it is not colour only. (corrected 2026-12-01) The faceplate is now the collar's face, so this is the rim of the collar's sapphire window |
| Tip colour at the limiter | `Signals::shift_fraction` ≥ 1 | verified | tips ease from white to the shift colour over 120 ms, steady |
| Show | `race_on` | verified | the warming-bulb show (§3) |

**What the game cannot send.** The benchmark's own parts that no telemetry drives, and what replaces each:

1. **The motor-driven colour wheel** (seven colours, Crestworth). Replacement, recommended: **the wheel becomes the rev sweep.** In the lamp a turning filter sector lights a group of fibres in one colour; here one primary-coloured sector of the "wheel" sits behind the ferrule and its edge is the rpm, so the lit fibres are the fibres the sector covers. It is the brief's rank 3, explained by the object. Second idea: **the second filter is the shift colour**, and it turns into the beam only past the shift point, which is why the tips warm (the brief's limiter cue), so the colour change is information, not decoration.
2. **Fantasia's rotating fibres.** Replacement, recommended: **none moves; the light turns instead**: the rim highlight on the ferrule and the bead glints follow the G light (`VirtualLight`), which is the motion the eye reads as the lamp turning, while the fibres stay still (§3). Second idea: **yaw rate** (`yaw_rate`, decoded, offset confirmed at check C (corrected 2026-12-01: `Signals::yaw_rate` comes from `angular_velocity_y` at offset 48, which the golden packets do not cover, so it waits for real-game check C); fallback ω ≈ a_lat / v from `g_lat` and `speed`, both verified, valid in a steady turn) tilts the tips' virtual out-of-plane lean by up to 5°, so the sparkle of §4.2 shifts across the crown in a turn. Capped at ±10% tip brightness so it cannot flash.
3. **The bulb, switch and warm-up.** Replacement: the host's show and hide; recommended, the show is a 200 ms warm-up of the launch flux (§3).
4. **The faceplate's image** (a faceplate carries a picture from its back face). Replacement, recommended: **the picture is the felt-force dot**, carried up the plate into one cell, which the brief already does. Second idea: **four tyre images**: the 37 cells split into four 7-cell flowers (H(2) = 7), one per wheel, each lit by its combined slip; it is denser, so only if the board has room.

Decoded now and drawn: combined slip. Decoded and not drawn: tyre temperature, suspension, fuel, laps, torque; the brief has no place for them.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| Max rpm 0 or tiny | No lit fibres, pods dark; shift_rpm clamped ≥ 1 by the smoother, no divide by zero |
| Idle near max | Span (shift − idle) floored at 10% of max, so 96 fibres do not switch in one frame |
| 12,000+ rpm and 4,500 rpm diesels | Scale follows max rpm; the fan has no numerals, so nothing crowds; at 96 fibres a 12,000 rpm span is 125 rpm per fibre, a diesel's 40 rpm per fibre, which needs the Hysteresis band of at least one fibre. (corrected 2026-12-01, new skeleton) The bar lights 48 steps per side, mirrored: 222 rpm a step for idle 1,000 and a 12,000 rpm limiter, 74 rpm for idle 800 and a 4,500 rpm diesel (shift at 97%) |
| EVs (single gear, odd rpm) | Fibres follow rpm/shift as sent; no upshift packet if the gear never changes |
| Reverse, neutral, gear > 10 | R, N on the ferrule; "10+"; no packet on R ↔ N. (corrected 2026-12-01) Raw values above 10 read as N (`Gear::from_raw`; the goldens use 11 for neutral), so there is no "10+"; the glyph is on the gear disc |
| mph, km/h, hp, kW | Unit label under the speed only |
| Limiter bounce ~50 rpm a frame | Hysteresis on N (§5) and on the speed digits; the pods strobe on their own clock |
| Spikes and crashes (huge G) | Faceplate clamps at ring 3; springs carry the rest; azimuth clamps at 1.5 g |
| Airborne | Combined slip goes wild: spread rate-limited to 2 cells per 100 ms, decays over 300 ms |
| Stale or paused stream | The app hides the dash |
| Palette extremes, random palettes | Lit fibres primary only, tips white, unlit fibres ≤ 12% luminance; a dark primary still shows by the white tips and the bead glow; red stays reserved |
| Font swap | Gear and speed from the chosen MSDF atlas; the sapphire disc's lensing (optics.md §4) applies to any glyph |
| Cockpit only | No hood variant in the catalog |
| Reduced flash | Pod strobe becomes the 2 Hz breath; the packet becomes a 120 ms rise of all lit tips together, no travelling packet; the one-frame 60% tip flash is dropped |
| Colour-only cues | Grip spread also changes the lit cell count; brake caution also thickens the faceplate rim; the limiter cue is the pod strobe, not the tip colour |
| Colour vision | Shift colour on the tips is not the only limiter cue (pods strobe); check with the `visual-review` colour-vision views |
| Moiré on WRGB | 2 px cores with SDF AA; rim pitch 4.6 px over 210° is the worst spot (§4.4), so cores may thin to 1.5 px in the first 20 px out of the ferrule or the fibres may leave the full circle. (corrected 2026-12-01, new skeleton) The tips are 14 px apart on a straight bar; the crowded spot is the collar rim, where exits are 1.76 px apart, so the first ~20 px are drawn as one bundle root, as the lamp photos show a bright knot there |

## 7. Signature moments

**Limiter (only the shift strip strobes).**
1. **Recommended: the brief's pod strobe, with warm tips as the steady cue.** The 15 pods strobe at 10 Hz, 50% duty, clock starting lit; the lit fibres hold steady; the tips ease to the shift colour once and stay (§5). In the lamp's terms the shift filter has turned into the beam (§5 item 1).
2. **Overdriven bends.** On the limiter the launch flux is at 100% and the bend glints of §4.3 rise to their model value (a steady glow at the outside of each tight bend), the look of a lamp driven hard. Steady, not strobing; only with PMMA indices, where the glints are small.

**Gear change.**
1. **Recommended: equal-arrival packet.** On an upshift a packet leaves the ferrule rim and runs out along every lit fibre with $s_i = L_i\,e(t/T)$, T = 120 ms, its tail smeared by the modal spread of §4.5; all tips reach 60% in the same frame for one frame, then settle. Downshift: the same packet runs inward and lands on the gear's sapphire disc as a one-frame rise of the disc's rim glint. Stylised, labelled so (§4.5). (corrected 2026-12-01, new skeleton) Recommended instead: the true-length wave. On an upshift the packet leaves the collar and runs up every lit fibre at s = v·t (4000 px/s), so the tips flash to 60% for one frame in order of length: the centre tips at 34 ms, the outermost lit tips by 184 ms, a wave running out along the bar to the new rpm's edge, with the 6.4% modal tail. Downshift: the time-reversed wave, outer tips first, landing in the collar as a one-frame rise of its chrome rim glint. Stylised speed, labelled so; reduced-flash mode keeps the 120 ms rise of all lit tips together.
2. **Instant launch.** Physics: the new gear's light reaches every tip in the same frame. The ferrule face brightens by 20% for 50 ms and every lit tip follows in the same frame; nothing travels. The calmest option, closest to the object.
3. **Colour-wheel step.** The ferrule's launch sector turns one notch (a 60 ms sweep across the ferrule face behind the glyph), the lamp's own mechanism. Primary only, so the colour budget holds.

## 8. What it needs from the 4K library

**Its kit:** none. `PREBUILD.md` on the PR #18 branch (`origin/claude/project-thread-ib67x9`, read through the GitHub connector) lists FibreOpticCorona under "Dashes with nothing to pre-build" ("procedural only by their briefs"). `kits.rs` was not read in this run (no git commands); `PREBUILD.md` says its list is printed from that code, so no kit is expected, and step 1 confirms with `prebuild --plan`. (corrected 2026-12-01) Confirmed by reading the code: the header of `tools/asset-forge/src/prebuild/kits.rs` lists FibreOpticCorona among the dashes with no kit, `PREBUILD.md` line 25 calls it procedural only, and there is no `assets/clusters/fibre_optic_corona/` folder (no build was run, so `prebuild --plan` was not).

**Shared parts it can reuse:** the `liquid_glass` studio plate (seed 77203) and the kit's analytic studio for the sapphire disc and the ferrule's polished rim (dark-field, optics.md §7); `chrome_matcap` and `chrome_fresnel` from the `kinetic_liquid_metal` kit (Cr, Johnson and Christy 1974) if the ferrule is polished metal; MSDF atlases for Saira, Saira Condensed and Titillium Web; `common::VirtualLight`; `fh6_kit::Hysteresis`; `assets/glass/blue_noise_128.png` for dither on the long fibre gradients.

**The bespoke-asset rule.** CLUSTER_PROMPT asks for at least one ComfyUI and one Blender asset, visibly used; the brief's "Procedural only" does not meet it. The gaps below include assets that would.

LIBRARY GAP: a fibre-optic section in `docs/specs/optics.md` with `optics.rs` functions and tests: NA and acceptance angle, internal guided angle, the axial-ray bend criterion R/a ≥ (n1 + n2)/(n1 − n2), the 2D meridional bend-loss model (§4.3 table), the modal path ratio n1/n2, and the side-glow law Φ(s) = Φ0 e^(−αs); no size; optics.md says an effect is added there before a cluster uses it; kit code.
LIBRARY GAP: fibre materials in `Dispersion`: the row's 1.48/1.46 glass pair (no catalogue glass in the kit has n_d 1.48; the cladding is near fused silica) and PMMA core with a fluoropolymer cladding (1.49/1.40, sources in §4.1; the LumenEtch note proposes the same PMMA Sellmeier); no size; kit code.
LIBRARY GAP: Blender Cycles reference render of the fan: 96 PMMA end-glow fibres (0.63 mm at screen scale) from a polished ferrule, bead tips, a tight-bend leak on a few, black studio, 3840 × 1600 master, as the look target that calibrates the side-glow level, bead glow and bend glints, and as the Blender asset the closing review checks.
LIBRARY GAP: a fused-faceplate micro texture, 4096² seamless greyscale: hexagonal multifibre blocks with chicken-wire boundaries and scattered statistical-EMA black fibres (about 6%, Teledyne), used at ≤ 4% inside the 37 cells so the plate reads as fused glass; ComfyUI (SDXL macro of a fibre-optic faceplate under a microscope, refiner, seamless) or computed in asset-forge if SDXL draws the hexagons badly.
LIBRARY GAP: a tip far-field LUT, 256 × 1, the angular output of a fully filled step-index fibre (top hat in sin θ to the NA, edge smoothed) for both index pairs, for the sparkle option of §4.2; asset-forge computed map (CPU, exact).

(corrected 2026-12-01) Status of the gaps above, checked in the code:
- The fibre-optic section: **closed.** `docs/specs/optics.md` §4 "Fibres" [S43, S44] and `crates/fh6-kit/src/optics.rs` (`numerical_aperture`, `acceptance_half_angle`, `guided_internal_angle`, `bend_leak_free_ratio`, `bend_loss`, `modal_spread`, `side_glow_attenuation`), tested in `a_fibre_accepts_its_cone_and_leaks_at_tight_bends` (commit f7a35e17).
- Fibre materials: **closed for PMMA** (`Dispersion::PMMA`, [S41]). The 1.48/1.46 glass pair is not a `Dispersion`, and it does not need to be: the fibre functions take the two indices directly.
- The Blender reference render: **open**, re-aimed at the new skeleton (collar, fan, tip bar; 3840 × 1600 master). The hero library has no swept tube: LIBRARY GAP: `geom::tube(path, radius, segs) -> Mesh` in `tools/asset-forge/src/hero/geom.rs`, used through `Part::mesh`, so the fibres come from the library and not from hand-written bpy. The collar is `Part::lathe` with chromium; the bar, window and disc are `Part::crystal` in `mat::sapphire`.
- The faceplate micro texture: **open, optional.** Drop the chicken-wire boundaries from its recipe (Teledyne calls them a blemish, §1); keep hexagonal multifibres and about 6% black fibres.
- The tip far-field LUT: **not needed.** The tips now face the driver (§0.2 item 2); the optional twinkle is a fixed per-tip spread.
- The chrome collar uses the kit's `OpticalGlass::metal(Conductor::chromium())` rather than the `chrome_matcap` and `chrome_fresnel` images named above; those stay available as a fallback look.

## 9. Departures and open questions for the board

1. **"600×260"** must mean the semi-axes: read as the full size, 96 tips sit 8.14 px apart and break the brief's own 14 px minimum (§4.4). If full size is meant, the fan carries at most 56 tips. (corrected 2026-12-01) Superseded: the arc is dropped (§0.7); the new tip bar holds 96 tips at exactly 14 px.
2. **Equal optical length** cannot hold on an ellipse without loops or tight bends (§4.5). Recommended: equal arrival time, the same visible result. The catalog's maths row ("a pulse travels at s = v·t along true arc length of each Bézier fibre") then reads s_i = L_i·e(t/T); the lead decides if the row changes. (corrected 2026-12-01) Answered by the new skeleton: the fibres differ in length, the row's s = v·t holds as written, and the brief's "equal optical length" is dropped (§4.5, §4.8). The catalog row needs no change.
3. **A lit shaft is side glow**, and an end-glow fibre's side is dark (§4.2). Recommended: faint side glow at a labelled MODEL level, so lit and unlit fibres differ along their length, with the tip still the brightest point. (corrected 2026-12-01) The lamp photos show exactly this faint shaft glow (§4.2); recommended, with the tip keeping 80%.
4. **Index pair.** The row's 1.48/1.46 is correct arithmetic but a low-NA glass; on the natural fan 60 of 96 fibres would leak at their bends. PMMA 1.49/1.40, the material of the benchmark's modern fibre, leaks on none (§4.3). Recommended: PMMA for the drawn fibres, with both pairs in the tests. (corrected 2026-12-01) "Leaks on none" means no fibre is under the axial-ray limit; the model still loses a little at every bend. On the new fan: PMMA 1.1% to 12.4%, the glass pair 5.2% to 68.2% with 84 of 96 fibres under 147 px (§4.8). PMMA stays recommended.
5. **Tips seen side-on** are dark for a plain cleaved end (§4.2); the bead's glow is a MODEL. The board picks the scattering bead (recommended) or the sparkle tilt. (corrected 2026-12-01) Solved: on the new skeleton the tips point at the driver (§0.2 item 2).
6. **The sapphire disc's 1 px rim** must be the Fresnel rim of a real piece (optics.md §2, §3), never a painted ring; the glass rule bans a painted rim.
7. **The packet's 4000 px/s** is stylised (§4.5), as is the one-frame 60% flash; keep both as stated intentional motion, dropped in reduced-flash mode.
8. **Rim crowding**: 4.6 px pitch over 210° of a 240 px ferrule (§4.4). Options: fibres leave the full circle (7.85 px), a larger ferrule, or thinner cores near the rim. (corrected 2026-12-01) On the new skeleton the collar exits are 1.76 px apart: draw the first ~20 px as one bundle root, as the lamps look (§6).
9. **Assets**: "Procedural only" against the bespoke-asset rule; §8 proposes the Blender fan render and the faceplate texture. (corrected 2026-12-01) The Blender render is re-aimed at the new skeleton and needs a swept tube in the hero library (§8 status list).
10. **Combined slip thresholds** wait for check C (unit and range); the β fallback holds until then.
11. **Distinct from siblings.** `LumenEtch` is one flat slab whose light leaves at etched graphics and its top edge; this dash is light in 96 separate guides that shows only at the ends (and leaks only at bends), so the two must not share a look: no etched frost here and no slab. `LiquidGlass` lenses and fuses drops; `VernierLoupe` magnifies a scale; `SapphireMystery` hides a disc and a cabochon; `ApertureNine` shows an iris through lens elements; `DichroicLouvre` colours by thin films. At thumbnail size this dash is a dark fan with a crown of bright points around one bright collar. (corrected 2026-12-01) That crown round the gear is the skeleton DichroicLouvre, LumenEtch and ApertureNine also had, which CATALOG "Tell it apart" forbids. Step 1 replaces it with the slit lamp: the fan lies below the readouts, converges to one collar low at X 1920, and ends in a straight row of tips that the gear and speed stand on (§0.7).

No finished or running dash was found that gets fibre optics wrong; no `FINISHED DASH` finding.

## 10. Sources

**Benchmark (period lamps)**
- Leland Little, "Fantasia, Fiber Optic Lamp", lot 1146, June Modern Auction 2017: https://www.lelandlittle.com/items/254259/fantasia-fiber-optic-lamp?listId=487
- 1stdibs, "Fantasia Fiber Optic Rotating Lamp" (photos; text did not load): https://www.1stdibs.com/furniture/lighting/table-lamps/fantasia-fiber-optic-rotating-lamp/id-f_1279502
- Antiques Atlas, "1970's Crestworth Galaxy Fibre Optic table Lamp": https://www.antiques-atlas.com/antique/1970s_crestworth_galaxy_fibre_optic_table_lamp_a5573/as592a5573
- Retro to Go, "1970s Crestworth Galaxy fibre optic table lamp" (2014): https://www.retrotogo.com/2014/03/ebay-watch-1970s-crestworth-galaxy-fibre-optic-table-lamp.html
- Museums Victoria, "Lamp - Fibre Optic, Webb, Silver, circa 1965-1980", item 2095461: https://collections.museumsvictoria.com.au/items/2095461
- Wikimedia Commons, "Fiber Optic Lamp.jpg" (CC0), "Fibreoptic.jpg", Colladon's light fountain (1884): links in §2

**Fibre lighting makers and notes**
- The Fiber Optic Association, "Fiber Optic Lighting": https://www.thefoa.org/tech/lighting/lighting.html
- superlightingled, "End Glow Fiber Optic Cable For Ceiling Star Light": https://www.superlightingled.com/end-glow-fiber-optic-cable-for-ceiling-star-light-p-2880.html
- Wikipedia, "Plastic optical fiber" (PMMA 1.49, cladding below 1.40, EEPOF and SEPOF; cites Zubia and Arrue 2001 and Zhang et al. 2024): https://en.wikipedia.org/wiki/Plastic_optical_fiber

**Optics**
- Wikipedia, "Numerical aperture", fibre-optics section and derivation: https://en.wikipedia.org/wiki/Numerical_aperture
- R. Paschotta, "Bend losses", RP Photonics Encyclopedia (cites D. Marcuse, "Curvature loss formula for optical fibers", JOSA 66, 216, 1976): https://www.rp-photonics.com/bend_losses.html
- R. Paschotta, "Numerical aperture", RP Photonics Encyclopedia (definition; the fibre section did not load): https://www.rp-photonics.com/numerical_aperture.html
- C. P. Achenbach and J. H. Cobb, "Computational studies of light acceptance and propagation in straight and curved multimodal active fibres", arXiv nucl-ex/0606024: https://ar5iv.labs.arxiv.org/html/nucl-ex/0606024
- Not reachable, named by the brief: E. Hecht, *Optics*, 5th ed., Pearson (2017), fibre-optics section of chapter 5; J. M. Senior, *Optical Fiber Communications*, 3rd ed., Pearson (2009), chapters 2 and 3 (step-index NA and multipath dispersion). Step 1 ties §4.1 to §4.5 to their pages.

**Faceplates**
- Teledyne Vision Solutions, "Utilizing Fiberoptics for Indirect Detection of X-rays" (EMA types, about 6% statistical EMA, chicken-wire line blemishes): https://www.teledynevisionsolutions.com/learn/learning-center/scientific-imaging/utilizing-fiberoptics-for-indirect-detection-of-x-rays/
- CU Boulder Physics, "Ulexite: Fiber Optic Rock": https://physicslabs.colorado.edu/demos/optics/geometrical-optics/total-internal-reflection/ulexite-fiber-optic-rock/
- Leads not read: SCHOTT fused imaging fibre optics technical details (site returned 503): https://www.schott.com/en-gb/products/fused-imaging-fiber-optics/technical-details; US 6,487,351 "Fiber optic faceplate" and US 3,536,908 "Fiber optic lighting system" (the patent site asked for a sign-in, which this run does not do): https://patents.google.com/patent/US6487351, https://patents.google.com/patent/US3536908A

**Added by step 1 (read 2026-12-01)**
- Rolls-Royce Motor Cars newsroom, "Starlight Headliner" (23 August 2019): https://newsroom.rolls-roycemotorcars.com/starlight-headliner
- Newport (MKS), "Rectangular to Circular Fiber Bundles" 77538 and 77539: https://www.newport.com/f/rectangular-to-circular-fiber-bundles
- Wikimedia Commons, "Fiber optic illuminated.jpg" (CC BY-SA 3.0), "Lamp with illuminated optic fibers.jpg" (CC BY-SA 4.0), "Pietra di Ulexite.jpg" (CC BY-SA 4.0), "Optic fibre-numerical aperture diagram.svg" (CC BY-SA 3.0): https://commons.wikimedia.org/wiki/File:Fiber_optic_illuminated.jpg, https://commons.wikimedia.org/wiki/File:Lamp_with_illuminated_optic_fibers.jpg, https://commons.wikimedia.org/wiki/File:Pietra_di_Ulexite.jpg, https://commons.wikimedia.org/wiki/File:Optic_fibre-numerical_aperture_diagram.svg
- Leland Little lot 1146 originals (`/images/inventory/original/254/254259_{2,4,6,8,10,12}.jpg`) and Antiques Atlas full-size photos: URLs in `D:\FH6\dashes\fibre_optic_corona\references\SOURCES.md`
- Re-read today: FOA lighting page, Wikipedia "Numerical aperture" and "Plastic optical fiber", Achenbach and Cobb (ar5iv), Teledyne, CU Boulder, superlightingled, Leland Little, Antiques Atlas. Not re-read (403 or bot check): RP Photonics, Museums Victoria, Retro to Go, the FH6 Data Out page.
- Repo: `docs/specs/optics.md` §4 "Fibres", `crates/fh6-kit/src/optics.rs` (fibre functions and their test), `crates/fh6-kit/src/cluster.rs` (`Gear::from_raw`, `Signals`), `data/design_tokens.json` (`layout.cockpit.envelope`), `tools/asset-forge/src/prebuild/kits.rs`, `tools/asset-forge/src/hero/`, `crates/fh6-clusters/src/common/`, and the step 1 sections of the DichroicLouvre, SapphireMystery and ShibuyaChromaticPrisma notes.

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, category, maths row), `CLUSTER_PROMPT.md`, `docs/specs/optics.md`, `docs/design/families/liquid-glass.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, `crates/fh6-clusters/src/clusters/lumen_etch/RESEARCH.md`, `PREBUILD.md` on the PR #18 branch.
