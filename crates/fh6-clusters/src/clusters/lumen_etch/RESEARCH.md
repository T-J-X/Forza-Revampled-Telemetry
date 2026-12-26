# LumenEtch: research note

Build #62, catalog row 30, category Liquid Glass, Target `concept`, family Liquid Glass, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here with `python3 -I` and numpy from the stated inputs, with the numbers shown so step 1 can re-run them; **Our reading** is a judgement or proposal of this note, open to the board and the direction check. "Unconfirmed" marks something step 1 must check.

Telemetry is written for the 88-field decoder (main 60c99c9). The glass rule and `docs/specs/optics.md` bind the slab. The web-fetch budget ran out late in this pass; most pages were read in the PC's built-in browser, and the two leads left unread are named in §10.

## 0. Step 1 completed ahead (orch-liquid-glass, 2026-12-01)

Done by the Liquid Glass orchestrator ahead of this dash's own thread, so the thread can start at the board, the assets and the code. Labels as in the header: **Cited** (read today, link), **Computed** (inputs and numbers given; re-run today with node, the script's logic restated where it is new), **Our reading** (a proposal for the board and the direction check).

### 0.1 What was checked and changed
- **Benchmark sources re-read today.** US 6,481,131 (Google Patents): panel lit at its lower border, LEDs "offset slightly toward the front wall" of the base, a reflective cavity floor, the inscription on the rear face and reversed, the lower, side and upper borders frosted to make a glow frame, a switch, a 9 V battery and a mains socket. Cuttle (scored lines "act as light pipes", "closer lines make the image darker and bolder", base slot 70 × 16 mm). The three Glowforge threads (quotes in §1). ACRYLITE (transparent and colourless; "The higher the grade, the further the light travels through the sheet when lit up"; the sheet carries light-diffusing particles). refractiveindex.info (Sultanova 2009 formula, 20 °C, 0.4368 to 1.052 µm). McLamb et al. (abstract). RAB ELX. All **Cited**, links in §10.
- **Two leads closed.** US 5,901,266 (Whitehead, University of British Columbia, granted 1999-05-04) gives the discrete form of the graded etch: the module ranked *i* from the far end emits the share E = 1/i of what reaches it, and the last module emits all of it (**Cited**). **Computed:** with N = 10 modules every module emits 0.100 of the input, and nothing is left. That is κ = 1/(L − h) in steps; the patent also names "a practical lower limit to the emission characteristic", which is this note's cap ε. The Hackaday pendant (two engraved layers, each lit by its own LEDs, the engraved faces together) was read: separate sheets keep separate colours (**Cited**).
- **Better target found for the numerals:** the lightguide (edge-lit) display. It is a stack of clear plates, one engraved character per plate, each lit at its edge by its own lamp, so the lit plate's character glows and the others stay dark (Wikipedia "Lightguide display"; NLS Model 481 voltmeter with incandescent lamps, Hackaday 2017; NLS digits drawn as dotted dimples, Industrial Alchemy; **Cited**). Its modern form is the Lixie (2016): one 1.5 mm clear acrylic pane per digit 0 to 9, 20 WS2812B LEDs, a 1.5 mm black acrylic top cover (Lixie hardware README, **Cited**). The LED plaque stays the benchmark for the light physics; the lightguide display becomes the benchmark for how the dash shows numbers. Industrial Alchemy names its drawback: "the numbers located in the rear of the digit stack are obscured by other digit outlines" (**Cited**).
- **Corrected in place** (each marked "corrected 2026-12-01"): §1 rows 1, 2, 8 and 10 and the "Better target?" paragraph; §2 rows 2 to 12 and the Drive line (what the photos show, where they are); §3 gear change; §4.1 the Abbe number is 53.18, not 53.15; §4.3 the Whitehead patent; §5 the telemetry status of the tyre and lap fields, the gear above 10 and the missing `race_progress`; §6 gear above 10; §8 the PREBUILD line, the shared grain and two LIBRARY GAPs now closed (one new gap added); §9 item 9; §10 the leads and today's sources.
- **Re-computed** (node, Sultanova formula and the closed forms of §4): n_d 1.49062, n(589.3) 1.49054, n_F 1.49710, n_C 1.48788, **V_d 53.18**; channels 611 / 549 / 464 nm: 1.4896 / 1.4926 / 1.4991 (θ_c 42.17° / 42.06° / 41.84°); R0 0.03879, Brewster 56.14°; θ_c 42.155° (n 1.49) and 42.137° (n 1.4905); uniform etch I(500) 0.353 / 0.435 / 0.458 and the 70% height 171.2 / 214.0 / 228.3 px for λ 480 / 600 / 640; capped graded etch B 0.001905, escape 0.0476 (ε 25) and 0.001980, 0.0099 (ε 5); mixing distance 5.53 / 16.58 / 22.11 px for 10 / 30 / 40 px pitch; far-edge exit 0.9213, head-on 0.9612; light crosses 1200 px in 1.89 ns. All match the note except V_d.
- **The kit already holds the maths.** `Dispersion::PMMA` and `critical_angle`, `edge_light_is_trapped`, `etch_step`, `uniform_etch`, `graded_etch`, `graded_etch_top_escape`, `led_mixing_distance`, `opposite_edge_exit` are in `crates/fh6-kit/src/optics.rs` (lines 77 to 83 and 599 to 677), with optics.md §1 and §4 "Light guides" and the tests `pmma_is_the_catalogued_acrylic` and `an_edge_lit_slab_traps_its_light_and_lets_the_etch_take_it`. The note's first two LIBRARY GAPs are closed. One slip for the kit's owner: that test asserts V_d 53.15 ± 0.05; the true value 53.176 passes, but the comment and optics.md §13 should read 53.18.
- **Telemetry checked against `crates/fh6-core/src/telemetry.rs` and `tests/golden/packets`.** Rpm (current, idle, max), gear, speed, throttle, brake, acceleration and velocity are in the 20 golden packets. The tyre slip angle (164 to 176) is decoded but not in the golden packets. Slip ratio (84 to 96), combined slip (180 to 192), tyre temperature (268 to 280) and the lap fields (296 to 304) are decoded "at the documented field order only"; real-game check C has not run, so none is confirmed. Gear: `Gear::from_raw` maps 0 to R, 1 to 10 to the gear and every other byte to N (golden packet 01 sends 11 at idle), so there is no "10+". FH6's own documentation describes combined slip as normalised, 0 for full grip and above 1.0 for lost grip (the support.forza.net page returned 403 today; read through the search engine's extract, so **Cited, secondary**).
- **Bench log** (`D:\FH6\board\bench\LumenEtch.md` and `LumenEtch_2.md`, read only): these are the **scaffold** dash on the RTX card, two 20 s runs, 1163 and 1199 frames, and **0 packets shown**, so `mock-udp` never reached the app. CPU per frame p50 1.146 and 1.220 ms; the scaffold's own build 0.006 to 0.007 ms and draw 0.044 to 0.045 ms; p99 24.2 and 16.9 ms, almost all of it in the `present` call. They are not a valid baseline for the 0.3 ms rule, which needs the stream running; the thread reruns the scaffold bench with packets before its own.

### 0.2 Findings that change the design
1. **New skeleton: lightguide stacks on a lit sill** (the catalog's arch is dropped; see 0.7 for why and what keeps it apart). It follows the physics: light enters each sheet at an edge, stays inside by total internal reflection, and leaves only where that sheet is engraved. So a dash made of sheets shows a number by choosing which sheet gets light, and its rev scale is the row of LEDs that feeds the light in.
2. **A stack needs air between its sheets** (**Computed**). Rays that enter an edge meet the faces at 90° − θ_c = 47.86° or more, so a gap material keeps them trapped only if its index is at most n sin 47.86° = √(n² − 1) = **1.105** for PMMA. Air works. A fluoropolymer cladding of 1.40 needs 69.93° and would leak every sheet's light into its neighbours. So each sheet is a separate pane with an air gap, as in every lightguide display, and its polished edges are real (photos 17 and 18 show them as a fan of parallel lines).
3. **Only the top edge of a sheet glows.** Guided rays meet polished side edges past θ_c and stay in, so polished sides are dark; light leaves the far (top) edge (92.1%, §4.4). Laser-cut or frosted edges scatter and glow all round (photos 01 and 09; the patent frosts its borders on purpose). **Our reading:** polish every side edge, so no instrument gets a box outline. Each one shows only its engraving and, faintly, its top edge.
4. **Light from a short run of LEDs spreads into a fan of ±42.14°** (photos 04 to 06 show it above the narrow base). **Computed:** inside the sheet the light from a Lambertian LED fills a cone of half-angle θ_c with even radiance; projected onto the sheet's plane, its radiance at in-plane angle φ is L(φ) ∝ √(1 − cos²θ_c / cos²φ) for |φ| < θ_c. Above a run of lit LEDs that ends at x = 0, the share of full light at height h and distance d beyond the end is F(d/h) = ∫ L from atan(d/h) to θ_c, over the whole integral: F = 0.914, 0.736, 0.582, 0.500, 0.418, 0.264, 0.086, 0 at d/h = −0.6, −0.3, −0.1, 0, 0.1, 0.3, 0.6, 0.9. 90% is reached at d/h = −0.570 and 10% at +0.570, so the edge of the lit region blurs by **1.14 h** (10 to 90%), symmetric about the last LED, and is sharp at the LEDs. This is the rev scale's real behaviour: keep its etched lines short (44 px gives a 50 px blur, under two 30 px LED pitches).
5. **Etch each glyph with the capped graded law** (κ = 1/(L + ε − h) inside the glyph, ε = 5% of its height, so 4.76% of its light leaves the top edge) instead of the brief's exp(−h/λ) with a 70% floor. The glyph then glows evenly, which is what sign makers do (§1 row 5) and what the Whitehead patent does in steps. **Computed:** gear cap 210, ε 10.5 px, B = Φ0/220.5 = 0.004535 Φ0 per px; speed cap 112, ε 5.6 px, B = 0.008503 Φ0 per px. Rank brightness is set by each sheet's own LED flux Φ0, never by alpha.
6. **Gear change is a lamp moving between sheets.** That is exactly what a lightguide display does. The physical transient is the lamp's: the NLS display's incandescent lamps warm and cool in tens of milliseconds (Our reading; no lamp datasheet read), an LED switches at once. The brief's side-edge glint is dropped: polished side edges stay dark (finding 3).
7. **Telemetry statuses corrected** (0.1): no tyre or lap field is confirmed yet, no "10+" exists, and `race_progress` is not a field. The shared `common::tyre_slip::TyreSlipQuad` uses °C edges (70, 100, 112) and physical slip-ratio edges (0.08, 0.18); FH6 sends normalised slip and an unstated temperature unit, so its steps cannot take FH6 values unchanged (for the coordinator: shared code).

### 0.3 What stays open
- Tyre slip, slip ratio, combined slip, temperatures and lap times: offsets and units wait for real-game check C (97% rule). The tyre plan stays neutral (outline only) while they are unconfirmed, with the body slip β from verified velocity as the fallback on the rear axle.
- The FH6 Data Out page (403 today): the "normalised slip" wording is from a search extract, not the page.
- Not re-read today: PlaqueMaker (HTTP 429 twice), the PLEXIGLAS brochure (a PDF this PC cannot render), the cast-acrylic data sheets, Bodmer et al., Kang et al., and McLamb's full text (abstract only). Their §1 and §4 lines keep the 2026-11-28 date.
- Four Wikimedia Commons images (TIR in acrylic, TIR zig-zag in glass, two light-guide plates) answered HTTP 429; their URLs and licences are in `SOURCES.md` for the next pass.
- Whether "crystal" awards are optical glass (K9) and whether that matters: still unconfirmed; the recommendation stays PMMA.
- The material for the board: PMMA (benchmark, θ_c 42.14°) recommended; the family default sapphire (θ_c 34.44°) also traps every ray and narrows the fan to ±34.44° (tan 0.686), which would change finding 4's numbers.
- The lamp transient of finding 6 is a design value until a lamp datasheet is read.
- Kit: the fan function of finding 4 and the gap index of finding 2 are not yet in `optics.rs` (0.6).
- No valid live-bench baseline exists yet (0.1).

### 0.4 Photos fetched
24 images in `D:\FH6\dashes\lumen_etch\references\` with `SOURCES.md` (file, URL, licence, size, what it shows). Each was opened and its description checked against the note: the Cuttle examples and base (01, 02), the Glowforge sign being engraved, lit three colours and unlit (03 to 07), cast against extruded unlit (08), the three-hot-spot cat panel (09), lit acrylic ring edges (10), four sheets of US 6,481,131 (12 to 15), and the new target: a lightguide display unlit (16, Commons, CC BY-SA 3.0), the Lixie lit with ghost digits and its fan of plate edges (17), the NLS 481 lit (18), a 2024 stacked-sheet seven-segment display (19, 20), the RAB exit sign (21), the two-layer pendant (22) and three NLS digit photos (23 to 25). Corrections from looking: photo 2 is the base without a panel, the cast/extruded close-up is unlit, and the "hot spots" headphone-stand photo was the unlit wooden stand (removed; photo 09 replaces it). Editorial and maker photos are reference only, never shipped. Copy the folder to the Drive `references` folder when the Drive is reachable.

### 0.5 Golden inspection (DESIGN_BAR §1)
Looked at the `02_mid_cruise` golden of each benchmark in `tests/golden/images/`.
- **LiquidGlass:** take the dark-field restraint, true black between pieces, the gear as the brightest thing and the strip that only strobes. Do not copy its capsules, the rod with 16 cabochons, the gear dome lens or a rim round every piece: LumenEtch has no lens and no outlines.
- **PorscheAnalog:** take real hardware depth: here the engraved sheets, their edges and the black base must read as made objects in the Blender look target. Do not copy bezels, dial faces, needles or anything round.
- **BoschDdu:** take tabular figures, a strict grid and exact data. Do not copy the housing, the tiles or the arc tach round the rpm readout.
- **Gt7HoodPro:** take the frameless restraint and a cue that stays dark until it means something. Do not copy the hood bar, its plinth or the car icon's style for the tyre plan.
- **RetroCyber:** take glowing emission with faint ghosts behind it (the lightguide display's unlit plates are the physical cousin of its ghost segments). Do not copy segments, the cavity, the VFD teal or its rising stepped bar ramp, which is why the sill's lines are all one height.

### 0.6 Reuse gate (`kit-and-prebuild-reuse-gate`)
- `KPR1`: yes. No `assets/clusters/lumen_etch/` folder or `prebuild/manifest.json` exists on this branch; `program/phases/07-cluster-factory/PREBUILD.md` line 25 lists LumenEtch under "Dashes with nothing to pre-build". `tools/asset-forge/src/recipes/lumen_etch.rs` is the empty registered recipe.
- `KPR2`: yes. Mapped to `crates/fh6-kit`:
  - material and laws: `Dispersion::PMMA`, `critical_angle`, `edge_light_is_trapped`, `etch_step`, `uniform_etch`, `graded_etch`, `graded_etch_top_escape`, `led_mixing_distance`, `opposite_edge_exit` (`optics.rs`) — yes;
  - the sheets' polished edges and faces: `OpticalGlass::new(&Dispersion::PMMA)` with `aim` from the light, one `LayerOptions::glass(0.0)` layer (`paint.rs`, `painter.rs`) — yes; a face-on flat sheet mirrors black (dark-field), so only edges show;
  - the etch fill: `Painter::text` and `Painter::number` take any `Paint`, so a vertical linear `Gradient` built from `uniform_etch` or flat from `graded_etch` does the glyphs — yes; the frost grain as a second pass with `ImagePaint` of `assets/glass/blue_noise_128.png` (present) — yes;
  - LED hot spots: radial `Gradient` per LED (the family's halo rule) — yes;
  - bloom on gear, strip and sill only (`bloom.wgsl`) — yes;
  - `anim::Spring`, `Hysteresis`, `StrobeClock`, `Strobe`, `Tween` — yes;
  - the lightguide display's black rear plate behind each stack: `pool::Pool` or `common::glass_plate::dimming_pad` — yes;
  - MTSDF atlases Saira, Saira Condensed, Titillium Web in `assets/fonts/` — yes; logo through `logo::CarLogo` — yes;
  - **missing (kit code, optics.md first):** (a) the fan share F(d, h, n) of finding 4, a pure function with the values above as its test; (b) optionally `stack_gap_max_index(n) = √(n² − 1)` (1.105 for PMMA) beside `edge_light_is_trapped`.
- `KPR3`: yes. From `crates/fh6-clusters/src/common/`: `VirtualLight` (light azimuth); `HeroGear` for its state (`since_change`, `was_upshift`), drawn by the module because `draw_with` takes a colour, not a paint; `TabularSpeed` for value and hysteresis, drawn with `Painter::number`; `ShiftLights` and `shift::LimiterCue` for the 17-dot logic (outside-in, 10 Hz, breath), with the dots drawn by the module; `label::micro_label` and `label::logo_zone`. `tyre_slip::TyreSlipQuad` only after its edges are made unit-correct (finding 7). Not used: `tach`, `ribbon`, `needle_dial`, `bezel`, `seg7`, `adas_road`, `liquid`. `housing.rs`: no housing. `review.rs`: the standard four states.
- `KPR4`: yes for planning. `tools/asset-forge/src/hero/` has `mat::led_cap` (PMMA lens, IOR 1.49, over a die), `mat::piano_black`, `mat::glass` (IOR 1.5, to be set to 1.4905), `Part::extrude`, the hero rig and `texture::make_texture`. Shared prebuild: HyperbolicTiles' computed `etched_glass_grain` (4096², Worley 14 px cells, ±0.03; master on Drive only, `assets/clusters/hyperbolic_tiles/prebuild/manifest.json`) — compare it with a ComfyUI engraving texture before queuing a cloud job.
- `KPR5`: yes. Departures written here: the new skeleton, the stack model, the fan function, the graded etch in place of the floor, the dropped side-edge glint.
- `KPR6` to `KPR9`: NOT ASSESSED (closing-review items; no code or assets yet).
- Bespoke assets the rule needs (CLUSTER_PROMPT asset rules): **ComfyUI:** a 4096² seamless texture of CO2-laser raster-engraved cast acrylic (raw material only in the prompt, KPR9), used visibly as the scored-line texture inside every engraving, as photo 01 shows it. **Blender:** the sill hardware sprite (a piano-black base lip with 40 `led_cap` LEDs seen in its slot, 1:1 at 1240 × 40) and a Cycles reference render of one lit stack (PMMA 1.4905, air gaps, rear engraving, black studio) as the look target that calibrates Φ0, the fan and the edge lines.

### 0.7 Sibling check (CATALOG "Tell it apart") and the new skeleton
The catalog briefs of DichroicLouvre, LumenEtch, ApertureNine and FibreOpticCorona share one skeleton, an arc round a centred gear, which the catalog forbids. The coordinator's decisions today, and this dash's proposal:

| Dash | Skeleton (where ranks 1 to 3 sit) and hero object | Shares a skeleton with LumenEtch's proposal? |
|---|---|---|
| LiquidGlass | horizontal row of glass capsules: rod with 16 cabochons at the crown, gear dome at the centre, speed capsule left, data capsule right | no: no lens, no capsule outlines, and its rev scale is at the crown |
| VernierLoupe | straight tick rail across the crown with a gliding round loupe; gear lens below | no: nothing glides, nothing magnifies, no rail at the crown |
| ShibuyaChromaticPrisma | asymmetric line: slit, beam, prism, colour fan | no |
| SapphireMystery | empty round dial at X 1920, gear under a centre cabochon, a lance hand | no: nothing is round |
| DichroicLouvre | two louvre towers at x ±480..700 filling bottom-up, gear row between, tyre fins under the gear | closest in its gear row (speed left, gear centre, strip above); told apart by where the rpm lives: two vertical columns at the sides against one band along the floor |
| ApertureNine | an iris round the gear | no |
| FibreOpticCorona | fibres carrying light to bright tips (new skeleton pending) | no, provided it does not take a floor band or a row of lit tips along the bottom; tell the coordinator |
| VisionSpatialGlass | triptych of panes at four depths, ribbon behind, blade on top | no: its depth is separate outlined panes, toed in by a homography and sheared 0 to 6 px per g; LumenEtch's sheets coincide at rest, show no outline and part only by a few pixels |
| VisionPetals | a flower of glass petals | no |

**The proposal: lightguide stacks on a lit sill (Our reading).**
- **The sill (rank 3).** One black base runs along the bottom of the envelope, invisible on OLED black. In its slot, 40 LEDs feed one shallow tach sheet, and rpm switches them on left to right. Above each LED is one etched vertical line, all of one height. The rev scale is the row of hot spots plus the light rising from them, with the fan's real blur at its front (finding 4).
- **The gear (rank 1).** A lightguide stack of 12 engraved sheets (R, N, 1 to 10) behind one window. Only the fed sheet's glyph glows.
- **The speed (rank 2).** Three 10-sheet stacks, one per tabular cell.
- **The strip (rank 1).** 17 etched dots in a thin sheet at the crown, fed from its own top edge.
- **The tyre plan (rank 4).** A small stack of sheets right of the gear, one colour per sheet.
- **The name plate (rank 5).** The car's logo or the driver's name, engraved as the plaque's inscription.

What keeps it apart:
1. **The rev scale is the light source on the floor.** Every sibling draws its rpm as a figure round the gear or across the crown; here it is the LED row that feeds the slab.
2. **Numbers are selected by light, not drawn.** Every glyph is engraved in place, and changing a number moves the light to another sheet. No sibling has stacks.
3. **No outlines, lenses or round forms.** The only lines are the sheets' top edges and, under G parallax, the fan of their polished edges.
4. **Brightness has one direction across the whole dash,** from the lit edges inward.

At thumbnail size its signature is glowing numerals with no frames, standing over a band of light that rises from a row of points. No two Liquid Glass dashes then share a skeleton; DichroicLouvre is the one to put beside it at the direction check.

### 0.8 Board brief
Units are local 4K px around the cockpit anchor (1920, 1835), x right, y down. The envelope is **1440 × 560**, x −720..720, y −320..240 (tokens `layout.cockpit.envelope`, `Layout::from_config`); the brief's 1440 × 420 is superseded by the tokens. Cockpit only.

| Rank | Zone | Size and place (local) | Notes |
|---|---|---|---|
| 1 | Shift strip | 17 dots Ø16 on a 46 px pitch, strip 752 × 40, centre (0, −300), y −320..−280 | its own sheet, fed from its top edge by 17 LEDs, one per dot. A neighbour's light reaches a dot's depth only below 46 / tan θ_c = 50.8 px, so the dots never bleed. Outside-in; the only part that strobes (10 Hz from the shift point, starting lit; 2 Hz breath when reduced) |
| 1 | Gear stack | window 340 × 250 centred (0, −70), x −170..170, y −195..+55; Saira Condensed 800, cap 210, centred (0, −70), y −175..+35 | 12 sheets (R, N, 1 to 10); graded etch, ε 10.5 px; crisp 1 px cut line; black rear plate (alpha ≤ 0.92) behind the window; "10" measured to fit the window (DGM14) |
| 2 | Speed stacks | three tabular cells, Saira 300, cap 112, centred (−420, −70), about 240 × 112, x −540..−300; unit label Titillium Web 600 caps 22 px at (−420, +20) | 10 sheets per cell; `Hysteresis` 0.6; ghosts are the unlit sheets' outlines at ≤ 2.5% of the lit digit (the physical stack), or the house ghost 8 if the blind glance read fails; 420 px from the gear |
| 3 | Sill | tach sheet 1200 × 52, x −600..+600, y +176..+228; lit edge y +228; black base y +228..+240 | 40 LEDs on a 30 px pitch, left to right: LEDs 1 to 37 span idle to the shift rpm in `primary`, LEDs 38 to 40 span the shift rpm to the limiter in `warning` (the redline). `Hysteresis` on the lit count. 40 etched lines 3 px wide and 44 px tall, uniform etch λ ≈ 160 px (tops at 0.76). Hot spots in the bottom 16.6 px; fan blur 50 px at the line tops. Throttle sets the sill's LED flux, 85 to 100% |
| 4 | Tyre plan stack | 140 × 170 centred (+420, −70), x +350..+490, y −155..+15 | sheets: body outline, four tyre fills (thermal step colour), four slip rings (`caution`, `warning`, also different widths). Brake caution tick on the front axle above 0.6. Neutral (outline only) until check C |
| 5 | Name plate | 260 × 56 centred (+420, +100), x +290..+550, y +72..+128 | the car's logo or the custom name, engraved as one line (`label::logo_zone`, brand, name or both); static parts ≤ 20% luminance; a square emblem at least 56 px (AHP11) |

Every stack stands in its own black base, which is invisible on OLED black; only the sill shows its LEDs. Side edges are polished and dark.

States to draw:
1. **Idle:** at most one sill LED lit at the left end; strip dark; gear N; speed 0; tyre plan outline only. Nothing moves.
2. **Mid cruise** (about 4,200 rpm on an 800 to 8,000 car, shift 7,760): 18 of 40 sill LEDs lit (37 × 3,400 / 6,960), their hot spots and rising light, with the fan's blur at the front; gear lit on its sheet with a faint line on the gear window's top edge; speed lit; strip dark.
3. **Redline strobe:** all 40 LEDs lit, the last three in `warning`; the sill sheet's top edge holds a steady 1 px exit line in the `shift` colour (the light the etch cannot use leaves there); strip on its lit frame; the gear keeps its colour.
4. **Drift braking:** rpm falling, the sill part lit; the light swung 25° at 1.5 g; each stack's sheets spread up to 6 px (±2 px per g), so their polished edges show as fine parallel lines catching the swung light; slip rings (MODEL until check C) and the front caution tick.

Signature moments for the board: **show** ramps every sheet's LED flux from 0 to full over 200 ms with the light rising from the sill (stylised, labelled; a plain fade when reduced). **Gear change** moves the lamp: the new sheet at 70% or more in the same frame and 100% within 50 ms, the old one fading over about 30 ms. **Limiter:** only the strip strobes.

**The glass rule applied:** every sheet is clear PMMA `OpticalGlass` (`Dispersion::PMMA`, n 1.4905). No frost over the glass, no flat tint, no painted rim and no fresnel band. Edges show only by the studio's dark-field reflection and by the light that really leaves a top edge. Colour comes only from the light under the glass: each sheet's LEDs, scattered out by its engraving. The engraving is the light source, never a layer over the glass (§9 item 2, for the lead to confirm).

### 0.9 What the build thread can skip
- The reference pass and the photo fetch: done (24 photos and `SOURCES.md`). Copy them to the Drive.
- Re-reading the patent, the maker threads and the material pages, and re-running §4's numbers: done today (one fix, V_d).
- The PMMA and light-guide LIBRARY GAPs: already in the kit with tests.
- Telemetry status of every field this dash reads: done (0.1).
- The 5-golden inspection, `KPR1` to `KPR5` and the sibling check: done above; redo them only if the board changes the skeleton.
- The open choices in §9 items 3, 5 and 6 are answered: PMMA, the graded etch instead of the floor, and no side-edge glint.

Still for the thread: the lead's ruling on §9 item 2 (etched frost under the glass rule); the board (0.8); the fan function in the kit; the ComfyUI engraving texture and the Blender sill and look target; a valid live-bench baseline; and everything from step 2 on.

## 1. The benchmark

**The benchmark is the LED-base edge-lit engraved acrylic plaque**: a clear cast-acrylic panel standing in a slot in a base whose upward-pointing LEDs feed its bottom edge, with the graphic engraved into the rear face so that only the engraving glows. The form is described exactly in US patent 6,481,131, "LED illuminated plaque" (filed 2001, granted 19 November 2002), and it is the light-up award and desk sign sold today on a round LED base with a 70 mm slot (the Cuttle "LED Edge Lit Sign" template is drawn for that base). It is the one object whose whole look is this dash's idea: a clear slab, invisible except at its edges, lit from one edge, drawing only with etched light.

| # | What makes it recognisable | Label and source |
|---|---|---|
| 1 | Clear panel, light entering at the bottom edge from LEDs in a cavity of the base below, the LEDs "offset slightly toward the front wall" of the base, over a reflective cavity floor (corrected 2026-12-01: it is the LEDs, not the panel, that sit toward the front; the lower border is frosted to diffuse the light) | **Cited**, US 6,481,131 (re-read 2026-12-01) |
| 2 | The engraving is on the **rear** face, reversed, and read through the slab (laser-cut, rotary engraved, sandblasted or burnished). One maker found a deep engraving "looks way better when viewed from the back" and planned to back-engrave the next sign (corrected 2026-12-01: the quote is about one engraving, not a general rule) | **Cited**, US 6,481,131; Glowforge forum thread "Edge-Lit Acrylic Rocks On" |
| 3 | Only the engraving glows: its rough surfaces "capture and radiate the light", the uncarved face stays unlit | **Cited**, US 6,481,131 |
| 4 | The engraving takes the LED's colour: "the color of the light strip you choose will be reflected in the frosted engraving" | **Cited**, PlaqueMaker product page; also "glow in the color of the LEDs", PLEXIGLAS LED brochure |
| 5 | Light fades with distance from the lit edge; images near the LEDs "tend to shade those above", so makers engrave "shallow at the bottom and deeper as you progress higher" | **Cited**, Glowforge forum thread above. This is the graded etch of §4 done by hand |
| 6 | Engraving density sets brightness: tighter scored lines "make the image darker and bolder", wider ones softer; scored lines "act like light pipes" | **Cited**, Cuttle template notes |
| 7 | Bright spots at each LED near the lit edge; direct contact between LED and edge lights more; a sanded or unpolished entry edge softens the spots | **Cited**, Glowforge forum thread "Looking for tips ... uniform way" |
| 8 | The far (top) edge glows: light the engraving did not use leaves through it. Cut edges that are rough (laser-cut, frosted) glow all round as thin lines; the patent frosts the side and upper borders on purpose, "creating a glow frame" (corrected 2026-12-01: added; photos 01 and 09) | **Computed**, §4.4, 92% of guided light that reaches it exits; **Cited**, US 6,481,131 |
| 9 | Cast acrylic engraves to a stark white frost; extruded acrylic engraves greyer and fainter | **Cited**, Glowforge forum thread "Cast vs Extruded Acrylic in Edge Lit Signs" |
| 10 | Unlit, the sheet is "transparent, colorless"; "The higher the grade, the further the light travels through the sheet when lit up". Such sheets glow evenly because they carry light-diffusing particles in the bulk, which is the no-etch contrast case (corrected 2026-12-01: quote and particles from today's read) | **Cited**, ACRYLITE LED edge-lit sheet page (2026-12-01); PLEXIGLAS LED brochure (grade SM lights 150 mm from one edge, XXL 600 to 1000 mm; 2026-11-28 reading, not re-checked) |

**Our reading.** What a glance must catch: a slab you cannot see, glowing glyphs that are brighter near the lit edge, a bright thin line along the top edge, and LED hot spots along the bottom. A sign or award never has a frame around the clear area, which matches the brief's "frameless".

**Better target?** Edge-lit exit signs were checked and set aside: the RAB ELX has a clear acrylic panel hanging below a top housing (product render, photo 21) and red or green letters set by a dip switch; the page lists "Screen Print" for the arrows only and does not say how the letters are made (corrected 2026-12-01: "screen-printed letters" was not on the page), so it is not shown to be an engraved light guide. The LED plaque stays the benchmark for the light. **For the numerals, a better real target exists (added 2026-12-01): the lightguide (edge-lit) display**, a stack of clear plates with one engraved character each, lit at its edge by its own lamp, used in 1950s to 1970s instruments such as the NLS Model 481 voltmeter and revived in 2016 as the Lixie (§0.1, photos 16 to 18, 23 to 25). Real awards sold as "crystal" are often optical glass rather than acrylic (still unconfirmed 2026-12-01; step 1 checks a maker's datasheet if the board wants "crystal" literally, see §9).

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK: LED-base edge-lit signs, scored-line engraving, several makes | https://cuttle-uploads.imgix.net/156/96d45ab8f5e504944fa291a2ac77915b55e531275dd9b7acfde06935d9ecb0f2.png | [Cuttle LED Edge Lit Sign](https://cuttle.xyz/@bwente/LED-Edge-Lit-Sign-5dtFbRLu5OlQ) |
| 2 | The round black LED base with its slot, cable and RGB remote; no panel in it (corrected 2026-12-01: the note said "panel in the base"). The 70 × 16 mm slot is from the page text | https://cuttle-uploads.imgix.net/156/8162715059368b7d26bd4d0350c9045498f44249e4cb5c51d2d7fa2600e81419.png | same page |
| 3 | A large sign on a narrow base: the letters above the base glow brightest, the far corners and top are dimmer (the fan of §0.2 finding 4); also the sign engraved on the laser bed and unlit in daylight (corrected 2026-12-01: fetched as 03 to 07) | image11, image4, imagea2, imagea1, image6 originals (URLs in `SOURCES.md`) | [Glowforge: Edge-Lit Acrylic Rocks On](https://community.glowforge.com/t/edge-lit-acrylic-rocks-on-and-things-i-learned/14246) |
| 4 | Cast (left) against extruded (right) engraving, **unlit** close-up; the thread's lit picture is a video thumbnail of an oval panel over three bare LEDs, three hot spots and a glowing cut outline (corrected 2026-12-01) | 08 and 09 in `SOURCES.md` | [Glowforge: Cast vs Extruded](https://community.glowforge.com/t/cast-vs-extruded-acrylic-in-edge-lit-signs/7600) |
| 5 | Acrylic ring layers glowing green at their cut edges in a wooden stand; no hot spots. The 816 × 612 photo the note named is the stand unlit in daylight (corrected 2026-12-01; photo 09 is the hot-spot reference) | 10 in `SOURCES.md` | [Glowforge: uniform glow](https://community.glowforge.com/t/looking-for-tips-on-how-to-make-edge-lit-acrylic-glow-in-a-uniform-way/2404) |
| 6 | Patent figures: FIG. 1 front, FIG. 2 base from above with three LEDs in the cavity, FIG. 3 end view, FIG. 5 exploded with five LEDs and the reversed inscription; FIG. 4 is the circuit (corrected 2026-12-01: figures 1 to 5, five sheets) | `https://patentimages.storage.googleapis.com/pages/US6481131-<sheet>.png` | [US 6,481,131](https://patents.google.com/patent/US6481131) |
| 7 | Commercial engraved clear edge-lit sign, white, red and green strips | product gallery (not fetched 2026-12-01: HTTP 429) | [PlaqueMaker](https://www.plaquemaker.com/led-edge-lit-acrylic-signs) |
| 8 | Edge-lit sheet glowing evenly from an LED strip (the "no etch" contrast case) | the page holds no image URL (checked 2026-12-01) | [ACRYLITE LED edge lit](https://www.acrylite.co/led-light-guiding-edge-lit-0e010.html) |
| 9 | Edge-lighting diagrams: LED at the edge, reflective covered edges, one- and two-sided feed | brochure figures (PDF; not re-checked 2026-12-01) | [PLEXIGLAS LED edge lighting (PDF)](https://igepa.ee/wp-content/uploads/2017/06/212-15-PLEXIGLAS-LED-edge-lighting-en.pdf) |
| 10 | Zigzag TIR of a 405 nm laser beam between the faces of a glass plate | Commons `Total_internal_reflection_by_fluorescence.jpg`, CC BY 2.0 (corrected 2026-12-01: file name; Wikipedia's figure numbers move; HTTP 429 today) | [Wikipedia: Total internal reflection](https://en.wikipedia.org/wiki/Total_internal_reflection) |
| 11 | TIR of a laser beam in an acrylic plate (replaces the semicircular block, whose Commons file could not be looked up today) | Commons `Acrylglas_Totalreflexion01_2009-05-07.jpg`, CC BY-SA 3.0 (HTTP 429 today) | [Commons](https://commons.wikimedia.org/wiki/File:Acrylglas_Totalreflexion01_2009-05-07.jpg) |
| 12 | Edge-lit exit sign: clear panel below a top housing, red or green letters (what this dash is not) | product render, 21 in `SOURCES.md` | [RAB ELX](https://www.rablighting.com/product/ELX) |

Drive `references` folder: https://drive.google.com/drive/folders/14ViEWQ5Aw5EjogepX3-y3emt1fc03YvT (inside `lumen_etch`, folder ID 1c8GwFQn5ydmcQgim_8iEsbY3z_ZCKG2q). It holds `SOURCES.md` with all 12 entries; 2 have direct image URLs, the rest name the page and figure for the PC to fetch. No image bytes were saved from here. (Corrected 2026-12-01: 24 photos are now in `D:\FH6\dashes\lumen_etch\references\` with a new `SOURCES.md`, including the lightguide-display photos; they still need copying to this Drive folder.)

## 3. How the real thing behaves, with motion notes

The real plaque has almost no motion: light in acrylic is instant, and the only events are the LED driver's. The dash's motion is therefore its own, and each timing below is labelled stylised where physics would make it instant.

| State | The benchmark | The dash (brief, checked) |
|---|---|---|
| Start-up | LEDs switch on; the whole etch lights in nanoseconds (**Computed**: light crosses a 0.38 m slab in 1.9 ns, §4.6). A PWM driver may fade in; RGB bases cycle colours | Brief: λ ramps 0 to 600 px over 200 ms, so light "pours in" bottom up. **Stylised**, kept as intentional motion; it is the family's 200 ms materialise, done with light instead of thickness |
| Idle | Static glow, hot spots at the base, bright top edge | Arch LEDs dark below idle; gear and speed at their floor; tyre plan neutral |
| Cruise | n/a | Arch fills outside-in with rpm; nothing else moves |
| Pull to the limiter | n/a | Arch and 17-dot strip fill; throttle deepens the glow (§5) |
| Limiter | n/a | Only the top dot strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode (CATALOG "Flash and telemetry") |
| Gear change | On a plaque, swapping a panel is the only real "gear change". A lightguide display does it electrically: the lamp of the old plate goes out and the lamp of the new plate comes on (corrected 2026-12-01, §0.1) | Brief: new gear at 70% in the same frame, to 100% bottom up in 50 ms; surplus light runs up the side edges as a 1 px glint at 4000 px/s. Both **stylised** (§4.6) |
| Braking | n/a | Caution tick on the tyre plan's front axle |
| Drift / lateral G | n/a | Face-edge parallax and the light azimuth on the polished edges (`common::VirtualLight`, up to 25° at 1.5 g, optics.md §7) |
| Reverse / neutral | n/a | Etched R or N; arch as usual |
| Shut-down | LEDs off: the etch goes dark at once, the slab vanishes | Host hides in 1 frame (family rule) |

**What stays still:** the slab, its edges at rest and every etched glyph's outline. Only light changes. That is the benchmark's own character and the strongest way to tell this dash from `LiquidGlass` (which ripples and fuses).

## 4. The maths / physics

### 4.1 The material

**Cited:** the refractiveindex.info entry for PMMA (Sultanova, Kasarova and Nikolov, Acta Physica Polonica A 116, 585 to 587, 2009, 20 °C) gives the one-term Sellmeier form $n^2 - 1 = 1.1819\,\lambda^2/(\lambda^2 - 0.011313)$, λ in µm, and lists n = 1.4906 and V_d = 53.18. Cast acrylic data sheets give the nominal n = 1.49 (ASTM D542; Curbell and Interstate data sheets, found by search, not opened: unconfirmed which grade).

**Computed** from that formula: n(589.3 nm) = 1.4905, n_d (587.6 nm) = 1.4906, n_F = 1.4971, n_C = 1.4879, V_d = 53.18 (corrected 2026-12-01: 53.15 was a slip; (1.49062 − 1) / (1.49710 − 1.48788) = 53.176 with the F and C lines at 486.13 and 656.27 nm, which matches the 53.18 read from refractiveindex.info on 2026-11-28; today's fetch of that page showed the formula, 20 °C and 0.4368 to 1.052 µm but no V_d); at the kit's channel wavelengths 611, 549 and 464 nm, n = 1.4896, 1.4926, 1.4991. Normal reflectance R0 = 0.0388 (refractiveindex.info's calculator shows 0.038803; Brewster 56.14°). Bulk absorption is negligible at dash scale: acrylic has "excellent transmittance at wavelengths greater than 550 nm" (**Cited**, Bodmer et al. 2014), and the slab is 0.38 m, so κ comes from the etch alone (**Our reading**).

### 4.2 Total internal reflection

θ_c = asin(1/n). **Computed:** n = 1.49 gives 42.155°, which the catalog rounds to 42.16° (correct for its input). For cast acrylic at 589.3 nm, n = 1.4905 gives **42.14°**; at 464 and 611 nm, 41.84° and 42.17°. For comparison, N-BK7 (1.5168) 41.25° and sapphire (1.7682) 34.44°.

Light entering the bottom edge from air refracts into a cone of half-angle θ_c about the edge normal. It then meets the faces (and the side edges) at 90° − θ_c = 47.86° or more, which exceeds θ_c, so **every ray that enters is trapped** by TIR; this holds for any n > √2 = 1.414 (**Computed**). It stays trapped until it meets an etched feature or the far edge. Face reflections keep the ray's angle to the bottom-edge normal, so it meets the top edge within θ_c of its normal and can leave there (§4.4).

### 4.3 Extraction: the guided-flux model

With h the height above the lit edge, Φ(h) the guided flux per unit width and κ(h) the fraction scattered out per pixel by the etch:

$$\frac{d\Phi}{dh} = -\kappa(h)\,\Phi, \qquad B(h) = \kappa(h)\,\Phi(h), \qquad \Phi(h) = \Phi_0\,e^{-\int_0^h \kappa}$$

This is the continuous form of the light-guide-plate design rule: each region must extract a growing share of what is left. McLamb et al. (2019) set equal output per grating patch and derive the patch efficiency from the light remaining after the earlier patches, $I^0_N = I^0_1[1 - (N-1)p]$ with p the share each patch takes (**Cited**, arXiv 1909.12955; the extraction model's printed Eq. 5 drops a sign, restored here). LCD backlights do the same with dot patterns whose density varies with distance from the LED; Kang et al. (2010) reached 89.3% luminance uniformity that way (**Cited**, Wolfram Library abstract). US 5,901,266 (Whitehead, 1999) states the discrete rule: the module ranked *i* from the far end emits 1/i of what reaches it (1/10, 1/9 … 1/2, 1 for ten modules), so every module emits the same share and the last emits all it receives; it also names "a practical lower limit to the emission characteristic" (corrected 2026-12-01: this lead is now read, **Cited**; **Computed**: ten modules each emit 0.100 of the input). Makers' "deeper as you go up" and "tighter lines are bolder" (§1, rows 5 and 6) are κ(h) set by depth and density.

**Uniform etch** (constant κ = 1/λ): Φ = Φ0 e^(−h/λ) and B = (Φ0/λ) e^(−h/λ). The brief writes I = exp(−h/λ), which is B normalised to its value at the lit edge.

**Graded etch** κ = 1/(L − h) for a slab of height L: Φ = Φ0 (L − h)/L and **B = Φ0/L, the same at every height**. With L = 500 px and Φ0 = 1, B = 0.002 per px everywhere (**Computed**, closed form and a 500,000-step Euler integration: min = max = 0.002000).

**Catalog correction (units).** The row's "B = 0.002 everywhere" is right only with Φ0 = 1: it should read "B = Φ0/L, 0.002 Φ0 per px for L = 500". Also, κ = 1/(L − h) diverges at the top edge, where the last pixel must take everything. A real etch cannot, so the dash caps it: κ = 1/(L + ε − h) gives B = Φ0/(L + ε) everywhere and leaves Φ0 ε/(L + ε) to leave through the top edge. **Computed:** ε = 25 px gives B = 0.001905, κ_max = 0.04 per px and 4.76% escaping the top; ε = 5 gives 0.001980, 0.2 and 0.99%.

### 4.4 Values for the unit tests

| Test | Inputs | Value |
|---|---|---|
| PMMA index | Sellmeier above, 589.3 nm | n = 1.4905 (n_d 1.4906, V_d 53.18 (corrected 2026-12-01), R0 0.0388) |
| Critical angle | n = 1.49 / 1.4905 | 42.155° / 42.14° |
| Trapping | n = 1.4905 | 90° − θ_c = 47.86° > θ_c; any n > 1.4142 |
| Uniform etch, top of slab | L 500, λ 480 / 600 / 640 | I(L) = 0.353 / 0.435 / 0.458; B(0) = 1/λ = 0.00208 / 0.00167 / 0.00156 |
| Uniform etch, light out of the top edge | same | 35.3% / 43.5% / 45.8% of Φ0 reaches the top edge |
| Graded etch | L 500, h 0, 100, 250, 400, 499 | Φ = 1, 0.8, 0.5, 0.2, 0.002; B = 0.002 at all five |
| Capped graded etch | L 500, ε 25 | B = 0.001905; top escape 0.0476 |
| 70% floor | I = 0.7 | reached at h = λ ln(1/0.7): 171.2 / 214.0 / 228.3 px for λ 480 / 600 / 640 |
| Across the gear glyph | cap 210 px | top/bottom = 0.646 / 0.705 / 0.720 for λ 480 / 600 / 640 |
| Top-edge exit | Lambertian LED, unpolarised Fresnel in and out | 92.1% of guided light that reaches the top edge leaves; 96.1% head-on |
| LED mixing distance | LED pitch p | the cones from neighbouring LEDs meet at d = p / (2 tan θ_c) = 0.553 p (5.5 px for 10 px pitch, 22.1 px for 40 px) |

**Our reading on the floor.** With λ = 600, the uniform etch already falls to 70% at 214 px, and across one 210 px gear glyph it loses 30%. So the 70% floor is not a corner case: it is active over most of the slab. The graded etch is the physical way to get even ranks 1 and 2 with no floor at all, which is what real makers do (§1 row 5). Recommended: graded etch (capped, ε 25) inside the gear and speed masks, uniform etch on the arch and tyre plan, so the fade reads where it does no harm.

### 4.5 Throttle and λ

λ = 1/κ is a property of the etch, fixed once engraved, so throttle changing λ (brief: 480 to 640 px) has no real counterpart, and in the energy-honest model a longer λ *dims* the lit edge (B(0) falls 25% from λ 480 to 640) while brightening the top. The physical knob is the LED flux Φ0 (drive current). **Our reading:** keep the brief's normalised I(h) and its λ range as a labelled MODEL, or (recommended) map throttle to Φ0 between 85% and 100% and keep λ fixed at 600, which gives the "glows deeper under load" read without breaking §4.3.

### 4.6 Light speed and the stylised timings

**Computed** on the assumed 55-inch LG C1 (1.2176 m wide, 0.317 mm per 4K px): light in PMMA travels at c/n = 2.01 × 10⁸ m/s, which is 6.3 × 10¹¹ px/s, and crosses the 1200 px slab in 1.9 ns. The brief's 4000 px/s glint is 1.6 × 10⁸ times slower than light, and its 50 ms bottom-up fill is instant in reality. Both are **stylised** and are kept only as stated intentional motion. Physically the side edges stay dark (§4.2: guided rays meet them past θ_c); only light scattered by the etch reaches them, faintly. The physically bright line is the **top edge** (§4.4).

## 5. Telemetry mapping

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| 40 arch lines, one LED each | `rpm`, `max_rpm`, `idle_rpm`, `shift_rpm` (`Signals`) | verified | (rpm − idle)/(shift − idle) × 40, outside-in, each LED a soft on/off (no partial line); Hysteresis on the count |
| 17-dot strip (top LED bar) | `shift_fraction` | verified | dots fill outside-in over the last stages; strobe from the shift point |
| Gear glyph | `gear` | verified | glyph swap; R, N, 1 to 10. The kit's `Gear::from_raw` maps every byte above 10 to N (golden packet 01 sends 11 at idle), so there is no "10+" (corrected 2026-12-01) |
| Speed | `speed_ms`, `unit` | verified | tabular, Hysteresis 0.6 |
| Glow depth | `throttle` (accel) | verified | recommended Φ0 85 to 100%; or the brief's λ 480 to 640 px as MODEL (§4.5) |
| Edge parallax, light azimuth | `g_lat`, `g_long` | verified | `VirtualLight` (−135° + 25° clamp(g/1.5)); face-edge offset 6 px ± 2 px per g, spring-smoothed |
| Tyre-plan etch colour, 4 steps | `tire_temp_fl` … `rr` (268 to 280) | decoded at the documented field order only; not in the golden packets; unconfirmed until real-game check C, which has not run (corrected 2026-12-01: "offset confirmed at check C" was wrong) | 4 thermal steps on palette roles; the unit is not stated ("Forza titles have sent Fahrenheit", `telemetry.rs`), so the step edges are MODEL until check C. No cheap fallback: if the four read 0 or non-finite, hold the plan neutral. `common::tyre_slip` uses °C edges (70, 100, 112), so it cannot take these values unchanged |
| Slip outlines (amber, red) | `tire_slip_ratio_*` (84 to 96), `tire_slip_angle_*` (164 to 176), `tire_combined_slip_*` (180 to 192) | decoded; slip angle is in the original decoder but not in the golden packets, the others at the documented field order only; all unconfirmed until check C (corrected 2026-12-01) | FH6's documentation calls combined slip normalised: 0 full grip, above 1.0 grip lost (search extract, the page answered 403). So combined slip > 1 amber, > 1.5 red (MODEL thresholds). `common::tyre_slip`'s 0.08 and 0.18 edges assume a physical slip ratio and do not fit normalised values. Fallback: body slip β = atan2(v_x, v_z) from `velocity` on the rear axle only |
| Front-axle caution tick | `brake` | verified | on above 0.6, eased |
| Show | `race_on` | verified | the light-pour show (§3) |

**What the game cannot send.** The benchmark's own parts with no telemetry behind them, and what replaces each:

1. **The engraved inscription** (the award's title, name, date). Replacement, recommended: **the car is the inscription**: the car's logo or the custom name engraved as one Titillium plaque line, lit by the same bottom bar (logo rule of "The bar"). Second idea: **an engraved record line**: the session's best lap (`best_lap` at 296; there is no `race_progress` field, and the lap fields are decoded at the documented order only and unconfirmed until check C, corrected 2026-12-01) engraved under the tyre plan, re-engraved by a raster sweep when a new best is set; hidden in free roam where it reads 0.
2. **The RGB colour remote and colour-cycling modes.** Replacement, recommended: the LED colour is the palette's primary, and **the colour temperature of the bar follows load**: throttle moves the bar from 85% to 100% Φ0 only, never the hue (colour budget). Second idea: the bar's hue steps to `warning` only for the last arch LED past the shift point, so the colour change is information.
3. **The power switch and battery** (US 6,481,131 has both). Replacement: none needed; the host's show and hide are the switch.

Decoded now and drawn: tyre temperatures and per-wheel slip (the brief's rank 4). Decoded and not drawn: fuel, lap data beyond idea 1b, torque; the brief has no place for them.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| Max rpm 0 or tiny | Arch and strip hold dark; no divide by zero (the smoother clamps shift_rpm ≥ 1) |
| Idle near max | Arch span (shift − idle) floored at 10% of max, so the 40 lines do not all flick at once |
| 12,000+ rpm engines, 4,500 rpm diesels | The scale follows max rpm; no numerals on the arch, so nothing crowds |
| EVs (single gear, odd rpm) | Gear shows 1 or D as the game sends; the arch still follows rpm/shift |
| Reverse, neutral, gear > 10 | Etched R and N; a byte above 10 arrives as N from `Gear::from_raw`, so no "10+" sheet is needed; "10" must fit the gear window (corrected 2026-12-01) |
| mph and km/h, hp and kW | Unit label etched under the speed; no other change |
| Limiter bounce ~50 rpm a frame | Hysteresis on the lit-LED count and the speed digits |
| Spikes and crashes (huge G) | Parallax and azimuth clamp at 1.5 g; springs carry the rest |
| Airborne | Slip and temps go wild: outlines rate-limited, tick eased |
| Stale or paused stream | The app hides the dash |
| Palette extremes, random palettes | The etch takes the primary at the luminance the model gives; the floor (or the graded etch) keeps rank 1 and 2 over the blur gate; red stays reserved |
| Font swap | Etch masks are MSDF from the chosen atlas; the cut line is drawn from the same SDF, so any font etches |
| Cockpit view only | No hood variant |
| Reduced flash | Strip strobe becomes the 2 Hz breath; the glint and the light pour are dropped (show is a 200 ms fade of Φ0 instead) |
| Colour-only cues | Slip outlines also change weight (2 px amber, 3 px red); temp steps also change etch density (§4 κ), so they read in grey |
| Colour vision | Amber against red separated by weight as above; check with `visual-review` colour-vision views |
| Moiré on WRGB | Etched lines ≥ 3 px with SDF AA (brief); arch line pitch checked at 1:1 |

## 7. Signature moments

**Limiter (only the shift strip strobes).**
1. **Recommended: the brief's strip strobe, with the top edge as the steady cue.** The 17 dots strobe at 10 Hz, 50% duty, starting lit. The top edge of the slab holds a steady 1 px exit line in the shift colour: physically, the light the arch can no longer use leaves through the top edge (§4.4), so "the slab is full" is told by real optics. It is reflected light from an edge, not a flashing area.
2. **Hot spots flare.** On the limiter the bottom bar's LEDs show their individual hot spots (the mixing distance of §4.4 shortened by narrowing each LED's cone), a steady change at the base that real edge-lit signs show when driven hard. Steady, not strobing.

**Gear change.**
1. **Recommended: the brief's light-pour.** The new gear lights at 70% in the same frame and fills bottom up to 100% in 50 ms (stylised, §4.6), the old glyph's LED column going dark at once. The surplus runs out along two etched hairlines; keep the side-edge glint only as a faint, labelled stylised accent, and put the brighter cue on the top edge, which is where real light leaves.
2. **Re-engrave.** A laser raster line sweeps the new glyph top to bottom in 80 ms and the frost appears behind it, the way a CO2 engraver draws it (§1 row 9 for the frost look). Real process, no light-speed issue.
3. **Two etch zones.** The slab carries the old and the new glyph in separate LED zones; one zone dims as the other lights over 60 ms, so nothing moves and only light changes. The calmest option, closest to the benchmark.

## 8. What it needs from the 4K library

**Its kit:** none. `PREBUILD.md` on the PR #18 branch (`origin/claude/project-thread-ib67x9`, read through the GitHub connector) lists LumenEtch under "Dashes with nothing to pre-build" ("procedural only by their briefs"), and no `assets/clusters/lumen_etch/prebuild/manifest.json` exists there. (Corrected 2026-12-01: the same holds on the current branch, `program/phases/07-cluster-factory/PREBUILD.md` line 25, and there is no `assets/clusters/lumen_etch/` folder.)

**Shared parts it can reuse:** `assets/glass/blue_noise_128.png` (the brief's frost tile at ≤ 4%); MSDF atlases for Saira, Saira Condensed and Titillium Web in `assets/fonts/`; the `liquid_glass` studio plate and the kit's analytic studio for the 1 px polished face edges (dark-field, optics.md §7); `common::VirtualLight`; `fh6_kit::Hysteresis`. HyperbolicTiles' computed `etched_glass_grain` (PR #18) is a candidate frost grain to compare against (corrected 2026-12-01: it is on this branch's `assets/clusters/hyperbolic_tiles/prebuild/manifest.json`, a 4096² Worley grain of 14 px cells at ±0.03, master on the Drive only).

**The bespoke-asset rule.** CLUSTER_PROMPT requires at least one ComfyUI and one Blender asset, visibly used; the brief's "Procedural only" does not meet it. The gaps below include the two assets that would.

~~LIBRARY GAP: PMMA~~ Closed (corrected 2026-12-01): `Dispersion::PMMA` is in `fh6_kit::optics` and optics.md §1, tested by `pmma_is_the_catalogued_acrylic` (its V_d value should read 53.18; it passes either way).
~~LIBRARY GAP: a light-guide section~~ Closed (corrected 2026-12-01): optics.md §4 "Light guides" and `critical_angle`, `edge_light_is_trapped`, `etch_step`, `uniform_etch`, `graded_etch`, `graded_etch_top_escape`, `led_mixing_distance`, `opposite_edge_exit`, tested by `an_edge_lit_slab_traps_its_light_and_lets_the_etch_take_it`.
LIBRARY GAP (added 2026-12-01): the fan share of light above a run of lit LEDs, F(d/h, n) (§0.2 finding 4: 0.5 above the last LED, 10 to 90% over ±0.570 h, zero beyond tan θ_c), and optionally the stack gap limit √(n² − 1) (§0.2 finding 2); optics.md §4 first, then `optics.rs` with those values as tests; no size; kit code.
LIBRARY GAP: laser-engraved cast-acrylic frost micro-texture, 4096² seamless greyscale height plus a scatter-weight channel, for the etch's sparkle and the cut-line roughness at ≤ 4% amplitude; ComfyUI (SDXL, macro photo of CO2-engraved cast acrylic, refiner, seamless) with the normal baked in Blender.
LIBRARY GAP: Blender Cycles reference render of an edge-lit engraved PMMA slab (n 1.4905, rear-face engraving, LED bar in the bottom edge, black studio), 3840 × 1600 master, as the look target that calibrates κ, λ, the hot spots and the top-edge line, and as the Blender asset the closing review checks.
LIBRARY GAP: LED-into-PMMA angular profile, a 256 × 1 computed LUT (Lambertian LED, Fresnel entry, cone 42.14°), for the hot-spot pattern along the lit edge; asset-forge computed map (CPU, exact), like the liquid-metal tables.

## 9. Departures and open questions for the board

1. **A slab, in a family that bans "a slab with blobs".** TJX rejected the first pilot as "a dark slab with blobs". This slab is invisible except for its 1 px edges and its etched light, so it is not a dark slab; the board must prove that at thumbnail size (the category's "tell it apart" line). Ask the lead if in doubt.
2. **"No frost" in the glass rule against an etched-frost dash.** Our reading: the etch is the light source, the family's "light lives under the glass", and the slab between the etch stays clear and follows optics.md. The frost is never a tint over the glass. The lead should confirm this reading.
3. **Material.** The brief says "untinted crystal slab"; the family default is sapphire, the benchmark is cast acrylic. Recommended: PMMA (θ_c 42.14°), the real material of every source here. N-BK7 (41.25°, already in the kit) is the fallback if "crystal" means glass.
4. **Throttle to λ** is not physical (§4.5); recommend throttle to LED flux, or label the brief's mapping MODEL.
5. **The 70% floor** is active over most of the slab with λ 600 (§4.4); recommend the capped graded etch inside ranks 1 and 2 instead.
6. **Side-edge glint at 4000 px/s and the 50 ms fill** are stylised (§4.6); keep them as stated intentional motion and move the bright cue to the top edge.
7. **Assets:** the brief's "Procedural only" against the bespoke-asset rule; §8 proposes the ComfyUI frost and the Blender reference render.
8. **Tyre-temperature steps** need the unit and real ranges from check C before their edges are fixed.
9. **Distinct from siblings:** `LiquidGlass` lenses and fuses drops; `VernierLoupe` magnifies; `SapphireMystery` hides a disc; `ApertureNine` shows an iris through lenses; `DichroicLouvre` colours by thin films; `FibreOpticCorona` is the closest, with light in 96 separate fibres reaching bright tips. LumenEtch is one flat sheet with no lensing, whose light leaves only along its etched graphics and its top edge. (Corrected 2026-12-01: the hero objects differ, but the catalog arch round the gear was shared by DichroicLouvre, LumenEtch, ApertureNine and FibreOpticCorona, which "Tell it apart" forbids. The arch is dropped; §0.7 gives the new skeleton, lightguide stacks on a lit sill, and the comparison with each sibling as decided on 2026-12-01.)

## 10. Sources

**Benchmark and makers**
- US 6,481,131 B2, "LED illuminated plaque" (granted 2002-11-19): https://patents.google.com/patent/US6481131
- Cuttle, "LED Edge Lit Sign" template and notes: https://cuttle.xyz/@bwente/LED-Edge-Lit-Sign-5dtFbRLu5OlQ
- Glowforge forum, "Edge-Lit Acrylic Rocks On (and things I learned)": https://community.glowforge.com/t/edge-lit-acrylic-rocks-on-and-things-i-learned/14246
- Glowforge forum, "Cast vs Extruded Acrylic in Edge Lit Signs": https://community.glowforge.com/t/cast-vs-extruded-acrylic-in-edge-lit-signs/7600
- Glowforge forum, "Looking for tips on how to make edge lit acrylic glow in a uniform way": https://community.glowforge.com/t/looking-for-tips-on-how-to-make-edge-lit-acrylic-glow-in-a-uniform-way/2404
- PlaqueMaker, engraved clear acrylic edge-lit LED signs: https://www.plaquemaker.com/led-edge-lit-acrylic-signs
- RAB Lighting ELX edge-lit exit sign: https://www.rablighting.com/product/ELX
- Epilog Laser sample club, LED-lit acrylic sign (a backlit, painted design, not edge-lit; read and set aside): https://www.epiloglaser.com/en-uk/resources/sample-club/laser-cut-engraved-acrylic-led-sign/

**Material makers**
- ACRYLITE LED light guiding edge lit sheet: https://www.acrylite.co/led-light-guiding-edge-lit-0e010.html
- PLEXIGLAS LED edge lighting brochure (PDF): https://igepa.ee/wp-content/uploads/2017/06/212-15-PLEXIGLAS-LED-edge-lighting-en.pdf
- Cast acrylic data sheets, n 1.49 (found by search, not opened; unconfirmed): https://www.curbellplastics.com/wp-content/uploads/2022/11/Curbell-Plastics-Acrylic-Data-Sheet.pdf, https://www.interstateplastics.com/materialspecs/cast-acrylic-product-info-062718.pdf

**Optics and light-guide papers**
- PMMA refractive index (Sultanova, Kasarova, Nikolov 2009, fit by M. Polyanskiy): https://refractiveindex.info/?shelf=3d&book=plastics&page=pmma
- M. McLamb et al., "Diffraction Gratings for Uniform Light Extraction from Light Guides" (2019): https://arxiv.org/abs/1909.12955
- M.-W. Kang et al., "Dot Pattern Designing on Light Guide Plate of Backlight Module ...", J. Display Technol. 6(5), 166 to 169 (2010): https://library.wolfram.com/infocenter/Articles/8326/
- J.-W. Pan and Y.-W. Hu, "Light-guide plate using periodical and single-sized microstructures ...", Opt. Lett. 37, 3726 (2012), abstract only: https://ir.lib.nycu.edu.tw/handle/11536/16875
- M. Bodmer et al., "Measurement of Optical Attenuation in Acrylic Light Guides ...", JINST 9 P02002 (2014): https://arxiv.org/abs/1310.6454
- Wikipedia, "Total internal reflection" (figures 2 and 3): https://en.wikipedia.org/wiki/Total_internal_reflection

**Leads not read (budget):** US 5,901,266, "Uniform light extraction from light guide, independently of light guide length" (https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5901266), likely the continuous κ = 1/(L − h) law in patent form; Hackaday, edge-lit pendants (https://hackaday.com/2017/07/28/edge-lit-pendants-show-two-layers-are-better-than-one/). (Corrected 2026-12-01: both read. The patent gives the discrete law E = 1/i and no closed continuous form, read at https://patents.google.com/patent/US5901266A/en; the pendant article is in §0.1.)

**Read 2026-12-01 (step 1 done ahead)**
- Wikipedia, "Lightguide display": https://en.wikipedia.org/wiki/Lightguide_display
- Hackaday, "Before there were Nixie tubes there were edge lit displays" (NLS Model 481, 2017): https://hackaday.com/2017/03/23/before-there-were-nixie-tubes-there-were-edge-lit-displays/
- Industrial Alchemy, "NLS Edge-Lit Display": https://industrialalchemy.org/articleview.php?item=1080
- Lixie hardware repository README (1.5 mm clear acrylic digits, 20 WS2812B LEDs, black acrylic cap): https://github.com/connornishijima/Lixie-Display
- Hackaday, "Smoothly modernized Nixie display" (Lixie): https://hackaday.com/2017/01/14/smoothly-modernized-nixie-display/
- Hackaday, "An easy transparent edge-lit display" (2024, one sheet per segment): https://hackaday.com/2024/06/24/an-easy-transparent-edge-lit-display/
- US 5,901,266 on Google Patents: https://patents.google.com/patent/US5901266A/en
- Forza Horizon 6 Data Out documentation (HTTP 403 today; read through a search extract): https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation
- Wikimedia Commons, `File:Edge_lit.JPG` (CC BY-SA 3.0): https://commons.wikimedia.org/wiki/File:Edge_lit.JPG
- Photo files, URLs and licences: `D:\FH6\dashes\lumen_etch\references\SOURCES.md`

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, category, maths row), `CLUSTER_PROMPT.md`, `docs/specs/optics.md`, `docs/design/families/liquid-glass.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-core/src/telemetry.rs`, `crates/fh6-kit/src/cluster.rs`, `PREBUILD.md` on the PR #18 branch.
