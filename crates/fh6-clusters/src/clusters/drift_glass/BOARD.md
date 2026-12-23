# Drift Glass: the Penpot board (v8.5, "the car lights its own road", four layouts)

The board is the Penpot page `07 · DriftGlass` (page `0642f537-df59-8061-8008-fdd49305139b`) in the master file (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`). It turns [`RESEARCH.md`](RESEARCH.md) §16 and §17 into geometry. The board comes before any code (CLUSTER_PROMPT step 2), and every later change starts here ([the shared rules](../AGENTS.md), section 3).

History on the page, all kept and renamed:
- v2 (visor, hexagon gear, 180° fan): rejected by TJX on 2026-11-29, "no do reesarch this design is too ai".
- v3 ("the judge's line", tiles and a 15-LED bar, boards at y 6000): rejected by TJX on 2026-12-09 after the first build, "this kinda sucks", and "remmeber this giant slab, if you can make it not a slab and incorperate the drifiting car cheffs kisss".
- v4 sketch (a semicircle angle gauge, board `b477b883-3ad1-8041-8009-11c46476df30`): rejected by TJX on 2026-12-09, "okay no this is some bs".
- v5 (the first frameless car, one state, board `b477b883-3ad1-8041-8009-11c852bdd978` at y 13200): superseded by v6, which adds the rev-limiter law.
- v6 (six cockpit states at y 15600, IDs below): passed R0 at Orchestrator · Motorsport except two lines, the rank order (the gear roundel read smaller than the speed) and the views (only the cockpit drawn). v7 fixes both and keeps v6 as it was.
- v7 (gear the largest numeral after the angle; hood and chase drawn): passed R0 at Orchestrator · Motorsport on 2026-12-15. Its flat lines on black gave way to v8's lit scene; its reading order stays.
- v8.3 (the lit scene in four layouts): passed R0 at Lead · Design (10:13 UTC) and at Orchestrator · Motorsport (10:40 UTC) on 2026-12-22, with points for one more pass. v8.4 (the rev ring in one violet, y 36300 and 38800): passed at Lead · Design at 11:19 UTC. Both keep their pass. v8.5 passed at Lead · Design at 21:18 UTC in all five layouts, with four points for the code (`TASK.md`, item 4), and at Orchestrator · Motorsport at 21:30 UTC, except the hood's shade over a light bonnet. That shade was drawn again as Lead · Design asked at 21:42 UTC (below); no new R0.
- v8.5 (this one) draws those points in one round. Its drafts at y 40600 to 48600 were never sent.

All coordinates are 4K px on a 3840×2160 board. Cockpit: anchor (1920, 1835), envelope 1440×560. Hood: anchor (1920, 1760), envelope 1760×400, scrim 0. Chase: the cockpit's layout at 0.8 round (3080, 1800), beside the player's car. Compact: 1200×540, corner radius 80, for narrow binnacles (`COMPACT-BOX.md`).

## Boards (v8.5)

The scenes on the boards are composites made with the same layers, order and blends as the kit will draw. Their art is a stand-in: the car is the recipe's own geometry shaded without Blender, and the road, smoke and kerb paint are procedural. The real plates replace them (`tools/asset-forge/src/recipes/drift_glass.rs`).

IDs start with `ec9538fe-75f4-80ed-8009-`. The angle and the gap that each frame shows stand beside its name.

| State | Cockpit, y 51000 | Chase, y 53400 | Hood, y 55800 | Compact, y 58200 | GT-R at 0.438, y 59000 |
|---|---|---|---|---|---|
| 01 idle | `2319d49128f3` | `23203ec14731` | `231c45c88c90` | `231d3d14fe8e` |  |
| 02 cruise, 2° | `2319156c5265` | `231f5c91f17d` | `231b8cb872c0` | `231cc489078f` |  |
| 03a build-up, 5 of 7, 24°, 0.9 m | `2319284fcbe0` | `231f6d48eaf5` | `231b9c418499` | `231cd293fa47` | `231d8fc94391` |
| 03a build-up, 6 of 7 | `2319e7e4d004` |  |  |  |  |
| 03a build-up, 7 of 7 | `2319fc6b1672` |  |  |  |  |
| 03b shift, steady, 31°, 0.7 m | `23193eba17be` | `231f81ba6768` | `231bad47822d` | `231ce26aa0e6` | `231da0b9a773` |
| 03c limiter, lit frame, 35°, 0.6 m | `231de69cf462` | `23235bd1de8d` | `231bbe393ad0` | `231cf248dead` | `231db15f48bb` |
| 03d limiter, dark frame | `231df949e7e7` | `231faa578907` | `231bcef2d097` | `231d0228558b` | `231dc26e06d0` |
| 04 drift and brake, 38°, 0.4 m | `2318456937b0` | `231f34aa6c33` | `231b67fe19fa` | `231c7ee6df86` | `231d4bdc2f53` |
| 04 with the kerb in sharp blocks | `231a1163bdae` |  |  |  |  |
| 38° with the kerb 1.5 m away | `232050b961a9` | `231fbd5c662a` | `232061f96e49` | `232076a8cd1f` | `231d7e4a7ef2` |
| the touch, 38°, 0.0 m | `231f1299ae13` | `231f4859b4db` | `231ea1525099` | `231ed40eb35f` | `231f0172892e` |
| inside kerb, 38°, 0.6 m | `23186bbc18d3` | `231fcf8d1c4d` |  |  |  |
| change of side, 6° after 34° | `23198c5b1bf4` | `231fe3365769` |  |  |  |
| 05 over-rotation, 84° | `231e918deb50` | `231ff5a2aa9d` | `231eb2a8f23a` | `231ee4c03526` |  |
| spin, 118° | `231f246aff3f` | `232007cfc387` | `231ec3fd9a88` | `231ef3306f0f` |  |
| 06 right-hand slide, 31°, 0.6 m | `2319b362a408` | `232018caf601` | `231c215fd848` |  |  |
| left kerb at 104 mph, 31°, 0.9 m |  |  |  | `231ca120b389` | `231d6dc510ae` |
| 07 slide scored | `2319c3bae357` | `23202c65c30a` | `231c3428221d` | `23208b3cfc05` |  |

Hood over a light bonnet `#B9BDC2`: 02 `231c5544dbdc`, 04 `231c6915f603`. Compact in the Subaru Legacy at 0.674: 04 `231dd383aa31`, y 59000.

**The hood's smaller shade (2026-12-22, 22:01 UTC; it replaces the shade of every hood board above).** Over a light bonnet: `DriftGlass_88_02_cruise_over_light_bonnet` `23353c3d0698` and `DriftGlass_88_04_drift_braking_over_light_bonnet` `23354e0db265`; on black: `DriftGlass_88_02_cruise` and `DriftGlass_88_04_drift_braking`; all at y 55800, x 75000 to 87600. One round patch of road under the car (gone at 375 px), and each figure, the logo and the arc in their own soft shade. Darker than half of the bonnet: 206,000 px instead of 432,000. At the glance (this file's own measure) MPH 3.5, logo 2.4, speed 13.7, angle 6.1 at rest and 9.5 in the slide, within 0.2 of v8.5 or better. Exports: `boards\v8\v8.5\hood_shade\`, with before and now in one picture.

**The new letters and TJX's logo, v8.9 (2026-12-23, 02:12 UTC; the letters of every board above change with it, nothing else).** State 04 on page `07 · DriftGlass` at y 62000: cockpit x 12000 (`236e82c45992`), chase x 16200 (`236e9054dc6f`), hood x 20400 (`236e9b7261b3`), hood over a light bonnet x 24600 (`236ebce3da45`). Family, weights, caps and shade: `TASK.md` item 4. At the glance: gear 14.9, 12.2 and 9.0 to 1; angle 13.6, 9.9, 6.6; speed 13.6, 10.3, 6.7; gap 10.0, 8.3, 7.5; mph 2.6, 2.3, 2.0; m 2.3, 2.5, 2.3 (the old boards: mph 2.4 in chase and 2.0 in the hood, m 2.5 and 2.4). Exports `v8_89_<view>_04.png`; sheet `D:\FH6\dashes\drift_glass\boards\v8\v8.9\P2_letters_old_above_new.png`.

Exports: `mockups/DriftGlass/board/v8_86_<view>_<state>.png`, with copies and one sheet a view in `D:\FH6\dashes\drift_glass\boards\v8\v8.5\`.

### Parts (v8.5)

Car px are the scene's own unit, 80 to the metre; box px are local 4K px round the anchor. The scene's origin is the roof's centre, car px (0, 26) from the car's middle: the car, the arc and the gap all turn about it.

| # | Part | Cockpit | Hood | Chase (× 0.8) | Compact |
|---|---|---|---|---|---|
| | box px per car px; box y of the origin | 1.2; 8 | 0.72; 0 | 1.2; 8 | 1.25; 49.5 |
| D1 | The road, lit by the car: half axes of the pool in car px | 330 × 236 | 1200 × 400, ends inside the shade | 640 × 330, ends inside the shade | 330 × 214 |
| D2 | The car from above, 384 × 192 car px, turned by β, on a tight dark ring where it meets the road; both headlamp beams; smoke at the rear tyres, no tyre marks | same | same | same | same |
| D3 | Underglow, the rev light: seven steps from the nose to the exhaust, all in the shift's violet | same | same | same | same |
| D4 | Gear on the roof, upright, Saira Condensed 800 | 230 | 138 | 230 | 276 |
| D5 | Angle arc from the line of travel to the nose: radius in car px, stroke | 240, 6 | 245, 5 | 240, 6 | 216, 6 |
| D6 | Angle figure, right edge x, size, unsigned; PEAK or SPIN under it: size at baseline | 690, 270; 46 at 140 | 640, 230; 42 at 114 | 630, 250; 52 at 128 | 545, 168; 60 at 146 |
| D7 | Speed, left edge x, size; unit (Titillium Web 900, as every unit) | −690, 110; 40 at 94 | −640, 92; 44 at 65 | −630, 130, 24 above the middle; 56 at 67 | −545, 130; none |
| D8 | The learned kerb (MODEL), 44 car px wide (0.55 m). At speed one long streak in the mean of its two paints; sharp blocks of 52 car px up to 3.9 m/s, a soft change up to 8.9 m/s | same | same | same | same |
| | It fades out over 26 car px, up to 5 car px before the figures: box x on the right and on the left | 364, −424 | 362, −374 | 337, −350 | 342, −300 |
| D9 | Gap: a dot on the outermost corner of the tyre nearest to the kerb, a line to the paint, the figure in metres (size at baseline; unit) | 80 at 200, on the left 170; 40 | 66 at the line's own height; 40 | 84 at 172, on the left 206; 50 | 84 at 224; 60 |
| D10 | Score for 4 s after a slide, in the angle's place; its label; LAST and BEST outside a slide | 176; 46 at 140; 40 at 142 and 190 | 150; 42 at 118 | 170; 52 at 112 | 100; 60 at 140 and 202, two lines |
| D11 | The current car's logo at a luminance of 0.20: left edge x, baseline, wordmark height | −690, 227, 20 | −640, −62, 20 | −630, 102, 21 | −545, 124, 17.6 |

Unit and logo never change, so both are an opaque grey of 0.20 (`#7B7B7B`): white at a lower opacity gets brighter where the lit road lies under it.

In a spin the word SPIN (Saira Condensed 800) stands in the angle's place: 176, 150, 210 (24 above the middle, level with the speed) and 100.

The gap's colours: ink, a thin line and the metres up to 2.0 m while the car slides; amber (`#FFB020`) within 1.0 m; orange (`#FF7A1A`) within 0.5 m; red (`#FF2D3A`) at the touch and nowhere else. The light lies on the dark road beside the paint, never on it. Letters in red are `#FF4A55`, so that they keep 4.5:1 over the lit road.

The angle's colour is the car brand's, lifted along its own hue to the cyan's luminance (0.64), unless that hue lies within 25° of the kerb's red, orange or amber or within 30° of the shift's violet, or it has no hue; then it is the default cyan `#2EE6FF`. Of the 37 brands 14 keep their own colour ([RESEARCH.md](RESEARCH.md) §17.6). The boards show the cyan, with Porsche's wordmark.

Light, in scene-linear gain: pool 0.10 (hood 0.085); beams 0.30; brake pool 0.55 × 1.6 at full brake; build-up 1.75 × `#978DFC` (compact 2.1); shift 3.81 × (0.75 × `shift` + 0.25 white); limiter ring 0.85 × white (compact 0.9), half of the shift's light; cabin 0.50 at the shift (0.24 compact) and 0.16 grey on the limiter; the kerb's own light 0.085; the gap's light at the paint 0.75, at the touch 1.5 times that, with a core line of 0.9; pops 1.7 in the core and 0.42 in the glow, inside a radius of 17 car px in the cockpit, 26 on the hood, 21.8 in the chase view and 17.6 in the compact layout. The road's texture multiplies all of it. A soft black shade under the gear: 0.62, compact 0.94.

The smoke lies over the ring's last step, so that step is added once more over the smoke, at 0.55 of its light, in build-up step 7 and at the shift; not on the limiter, where the pops need the dark.

Clear views (hood, chase) stand on one soft shade and no pane, 0.92 black as Penpot blends it (the kit blends in linear light and needs 0.99 for the same look), and all light on the road ends inside it. Super-ellipses in box px, as half width, half height, middle y, exponent and the width of the soft edge: hood 880 × 200 at −20, 2.5, 110; chase 850 × 338 at −35, 2.2, 230. Figures of 40 px and up carry a 5 px black keyline there.

### Measured on the v8.5 exports (`visual-review glance`, 960×540, sigma 1.5)

Lowest to highest over every board of the view; the zones are taken from the board's own text boxes.

| Zone (needs) | Cockpit | Hood | Hood, light bonnet | Chase | Compact at 1.0 | GT-R 0.438 | Subaru 0.674 |
|---|---|---|---|---|---|---|---|
| Gear (7:1) | 12.3 to 15.1 | 7.9 to 11.6 | 10.9 to 11.6 | 10.6 to 13.4 | 13.7 to 16.5 | 8.7 to 11.6 | 12.8 |
| Speed (4.5:1) | 14.7 to 15.2 | 10.3 to 10.8 | 9.2 to 9.6 | 10.1 to 10.9 | 16.1 to 16.4 | 9 to 10.2 | 13.3 |
| Angle while sliding (4.5:1) | 6.2 to 13.7 | 5 to 12.3 | 9.8 | 4.5 to 9.9 | 5.2 to 12.6 | 8.5 to 9 | 10.9 |
| Angle under 10° (4.5:1) | 5.2 to 13.7 | 6 | 5.1 | 5 to 10 | 4.8 to 4.9 |  |  |
| Kerb gap (4.5:1) | 9 to 11.6 | 4.7 to 5.6 | 5.5 | 4.8 to 6.1 | 9.9 to 11.8 | 5.6 to 6.8 | 8.8 |
| Its unit (2.5:1) | 5.4 to 12.9 | 3 to 6.9 | 2.9 | 2.9 to 6.2 | 5.3 to 14.8 | 4.8 to 6.1 | 5.8 |
| PEAK, SCORE, LAST, BEST (2.5:1) | 3.5 to 6.3 | 5 |  | 3.7 | 5.9 to 6.7 |  |  |
| MPH (2.5:1) | 3.3 | 3.3 to 3.5 | 2.7 to 2.8 | 2.6 to 2.9 |  |  |  |
| Logo (no floor; readable at 1:1) | 2.2 | 1.9 to 2 | 1.8 | 1.6 to 2.1 | 2.3 to 4.7 | 1.6 to 1.7 | 1.9 |
| Ring, build-up | 3 to 3.5 | 2.4 to 3.7 |  | 2.7 to 2.9 | 3.7 to 4.7 | 2.7 to 3.6 |  |
| Ring, last step under the smoke | 3.2 |  |  |  |  |  |  |
| Ring at the shift, flank (4.5:1) | 7.2 | 5.2 |  | 5.9 | 7.5 | 4.9 |  |
| Ring on the limiter, flank | 4.4 | 3.1 |  | 3.4 | 4.7 | 3.2 |  |
| Pops, lit (4.5:1) | 5.8 to 6.4 | 5.1 to 7.1 |  | 4.5 to 4.9 | 7 to 12 | 3 to 5.1 |  |
| Pops, dark frame | 1.9 | 2.2 to 2.9 |  | 1.9 to 2.2 | 2.2 to 3.4 | 2 to 2.6 |  |

Below its line in three places: the shift's ring at the nose has 4.3:1 on the hood and 3.6:1 in the GT-R, where the angle's arc and the nose tick lie over it (flank and tail pass); in the GT-R the right-hand pop has 3.0:1 beside the kerb's light, the left one 5.1:1. `check.py board` says yes for all five layouts, `vr static` for cockpit, hood and compact.

## Boards (v8.3 and v8.4)

Passed, and kept as they were. The sizes, the lights and the measurements of v8.3 stand in this file at `10fc2ef4`. IDs start with `22c762b5-3bf7-800c-8009-`.

| State | Cockpit, y 27000 | Hood, y 29400 | Chase, y 33900 | Compact, y 31800 |
|---|---|---|---|---|
| 01 idle | `228555c3906d` | `2287d177399d` | | `228c60bd9779` |
| 02 cruise | `22855b33dd75` | `2287d69e0365` | `228a9754e05d` | |
| 03a build-up, 5 of 7 | `2284eec7095a` | `22879f4482d6` | `228bd5e307fb` | `228c50bb79e6` |
| 03b shift, steady | `22844185a6f8` | `2287900ea75f` | `228b3245f022` | `228c466fa813` |
| 03c limiter, lit frame | `2284e0d0063f` | `2287ad0d89d0` | `228bdbfac1f2` | `228c5629cb78` |
| 04 drift and brake | `2284149bd72d` | `228789636c5f` | `228b3cca9029` | `228c418c3886` |
| 05 over-rotation | `2284e8e98dad` | | | |
| 06 right-hand slide | `22862694b6b7` | `22879776941d` | `228bc5410e02` | `228c4bb7122f` |
| 07 slide scored | `22855006d67e` | `2287b3db6eae` | `228be25d11b4` | `228c65bbaa8a` |

Hood 04 over a light bonnet: `2287b9c57948`. Compact over real binnacles at y 32600: GT-R R35 at 0.438, 04 `228bb3a63209`, 03b `228badccff99`, 06 `228c36c95df8`; Subaru Legacy at 0.674, 04 `228c3bf67dd7`. v8.4 is twelve boards named `· v8.4`: six cockpit states at y 36300 and the same six in the GT-R at y 38800.

## Boards (v7)

v7 passed R0 at Orchestrator · Motorsport on 2026-12-15, with five items carried into code (`TASK.md`). v7 changes two things from v6 and nothing else: the gear is the largest numeral after the angle (Saira Condensed 800 at 140 in a roundel of radius 74, up from 120 in 64), and the speed drops from 200 to 110. The angle and the car lead, as TJX asked (RESEARCH.md §16.5).

| Board | ID | View |
|---|---|---|
| `DriftGlass_01_idle · v7 cockpit` | `d8fc39d6-5f27-8012-8009-19b941900ca8` | cockpit, states as in v6 |
| `DriftGlass_02_cruise · v7 cockpit` | `d8fc39d6-5f27-8012-8009-19b945241dfd` | cockpit |
| `DriftGlass_03a_buildup · v7 cockpit` | `d8fc39d6-5f27-8012-8009-19b948b54db6` | cockpit |
| `DriftGlass_03b_shift · v7 cockpit` | `d8fc39d6-5f27-8012-8009-19b94e0f5385` | cockpit |
| `DriftGlass_03c_limiter · v7 cockpit` | `d8fc39d6-5f27-8012-8009-19b953f3ba26` | cockpit |
| `DriftGlass_04_drift_braking · v7 cockpit` | `d8fc39d6-5f27-8012-8009-19b95a0fd4a3` | cockpit |
| `DriftGlass_01_idle_hood · v7 hood` | `d8fc39d6-5f27-8012-8009-19b9605adc7a` | hood, anchor (1920, 1760), car and lines at 0.72, figures at ±860 |
| `DriftGlass_02_cruise_hood · v7 hood` | `d8fc39d6-5f27-8012-8009-19b964a06102` | hood |
| `DriftGlass_03c_limiter_hood · v7 hood` | `d8fc39d6-5f27-8012-8009-19b96aa574d6` | hood |
| `DriftGlass_04_drift_braking_hood · v7 hood` | `d8fc39d6-5f27-8012-8009-19b971d02396` | hood |
| `DriftGlass_04_drift_braking_chase · v7 chase composite` | `9828b164-e942-809f-8009-19bcb8ffbced` | chase, at the default anchor and scale over a stand-in frame |

The chase composite's stand-in frame is the Gran Turismo 7 manual's Chase View picture (gran-turismo.com, already on the FH6 drive under `gt7_cockpit_pro/research/references/`), because no FH5 or FH6 chase frame is on disk. It is scaled so that its own meter band falls below the frame. Two things only the chase view has:

- D0, the chase backing: a soft black ellipse (90%, layer blur 70) behind the car and the lines, so the dash reads over the scene with no box. It is drawn in the chase view only.
- Over the scene, the figures of 40 px and up carry a thin black outline (the design tokens' hood-and-bright-scene rule: a black ring around the strokes, never a box).

At the default chase anchor the dash sits over the game car's rear. The anchor is the player's setting; the composite shows the default.

Exports: `mockups/DriftGlass/board/v7_<view>_<state>.png`, the sheets `v7_views_sheet.png` (one state in three views), `v7_hood_states_sheet.png` and `v7_cockpit_states_sheet.png`, with copies in `D:\FH6\dashes\drift_glass\boards\`.

### Measured on the v7 exports (2026-12-15)

| Check | Cockpit | Hood | Chase |
|---|---|---|---|
| Gear glyph height (state 04) | 98 px | 70 px | 75 px |
| Speed glyph height | 75 px | 62 px | 57 px |
| Angle glyph height | 161 px | 140 px | 123 px |
| Gear contrast at the glance (needs 7:1) | as v6 | 12.8:1 | 13.0:1 |
| Speed / angle (need 4.5:1) | as v6 | 13.6:1 / 13.5:1 | 10.1:1 / 11.8:1 |
| Kerb gap figure | as v6 | | 10.2:1 |
| Rev edge alone, 04 (3 stages lit) | | | 4.3:1: no. At scale 0.8 the 9 px stroke thins to 7 px. The build keeps the rev edges' stroke widths unscaled in the chase view, so they match the cockpit's 4.5:1. |

## Boards (v6, at y 15600, kept)

| Board | ID | State |
|---|---|---|
| `DriftGlass_01_idle · v6` | `fb841ab2-9a5e-8070-8009-11e713b6d1bf` | Gear `N` on the roof, `0` MPH, the car straight, two short tyre lines, no stage lit, angle `0°` dimmed. |
| `DriftGlass_02_cruise · v6` | `fb841ab2-9a5e-8070-8009-11e715adea65` | Rest. Gear `4`, `63` MPH, no stage lit, angle `−2°` dimmed, a learned kerb 1.6 m away shown dim with no gap figure. |
| `DriftGlass_03a_buildup · v6` | `fb841ab2-9a5e-8070-8009-11e71746665a` | Build-up. Stages 1 to 5 of 7 lit on both edges from the tail end toward the car, angle `−24°`, kerb gap `0.9 m` (amber). |
| `DriftGlass_03b_shift · v6` | `fb841ab2-9a5e-8070-8009-11e71a0d4735` | Shift, steady. Both edges whole in `shift` with an ink core, the roof roundel's rim lit, angle `−31°`, gap `0.7 m`. |
| `DriftGlass_03c_limiter · v6` | `fb841ab2-9a5e-8070-8009-11e71cd1a572` | Limiter, the strobe's lit frame. Both edges thin white with no glow, the roundel's rim off, angle `−35°`, gap `0.6 m`. |
| `DriftGlass_04_drift_braking · v6` | `fb841ab2-9a5e-8070-8009-11e72052a784` | Gear `3`, `74` MPH, stages 1 to 3 lit, brake lamps on, angle `−38°` with `PEAK 41°`, gap `0.4 m` (orange). |

Exports are in `mockups/DriftGlass/board/` (`v6_<state>.png`, the 1:1 crops `v6_<state>_crop.png`, and the sheets `v6_rev_states_sheet.png` and `v6_idle_drift_sheet.png`), with a copy in `D:\FH6\dashes\drift_glass\boards\`.

## Palette for the boards (all versions)

The palette comes from the car's brand at runtime; the boards use the default: `primary` `#2EE6FF` (live angle and its arc), `shift` `#978DFC` (the token, never the brand's: the whole rev light since v8.4), ink `#F4F7FB`, kerb red `#D7263D`, the gap's `#FFB020`, `#FF7A1A` and `#FF2D3A`. Up to v8.3 the build-up had stages in `#2BE37A` ×4 and `#FFB020` ×3. There is no red in the rev light: red is kept for a kerb that is touched, for the brake lamps and for a spin.

Type: Saira Condensed 800 (gear, angle), Saira Condensed 700 (speed, tabular), Titillium Web 600 caps (labels).

## Parts (v6 and v7)

Local coordinates are relative to the anchor: board x = 1920 + x, board y = 1835 + y.

| # | Part | Geometry (4K px) | Notes |
|---|---|---|---|
| D1 | The car | centre (0, −40); 80 px per metre; 4.5 × 1.9 m, so 360 × 152 px; turned by the body slip angle β | A flat stand-in on the board. The build uses a Blender render (top-down, three key azimuths), kept at or below 0.20 relative luminance because it is still on a straight. Brake lamps light with the brake. |
| D2 | The drift lines | the path behind the car: 5.2 m on an arc of radius R (from yaw rate and speed), β easing in over the last 4 m; half-width (4.5·\|sin β\| + 1.9·\|cos β\|)/2 + 0.22 m; cut at local y 238 | A faint tone between the edges while sliding (ink at 0.035), a dashed wheelbase line (ink at 0.22), and the BEST run's line as a ghost (ink at 0.14). No frame, no tarmac tile. |
| D3 | The rev light | the two edges of D2, 7 stages each, lit from the tail end toward the car | Unlit: 2.5 px ink at 0.26. Build-up: 9 px core with an 18 px glow at 0.30. Shift: 13 px `shift` with a 6 px ink core and a 26 px glow at 0.45, steady. Limiter: 6 px white with no glow, strobing at 10 Hz, lit on its first frame. Stage thresholds are fractions of the live `shift_rpm` (Signals), so nothing sits at a fixed numeral (RL15). |
| D4 | The gear | a roof roundel, radius 74 (v6: 64), at the car's centre; Saira Condensed 800, size 140 (v6: 120), baseline local y 10, always upright | The car carries its gear the way a race car carries its roof number. The rim is ink at 0.22 at rest, lit in `shift` at the shift point, and off on the limiter (RL20: the fill lands on the car, the steady cue is at the gear, and the strobe sits beside it, so no gear pulse is drawn). |
| D5 | The angle | a dashed travel line straight up from the car with an arrow (ink at 0.40 and 0.42); an arc at radius 245 from the travel line to the nose in `primary`, 5 px; a nose tick from radius 196 to 272; a peak tick from 232 to 260 in ink | Shown from 8° of slip. |
| D6 | The angle figure | right-aligned to local x 690, baseline 40, size 230; `PEAK nn°` under it, Titillium 30 at 0.60, baseline 92 | Signed (left negative). `primary` from 8° of slip, ink at 0.55 below it. |
| D7 | The speed | left-aligned to local x −690, baseline 40, size 110 (v6: 200); unit Titillium 24 at 0.44, baseline 84 | Tabular, 1-unit hysteresis. |
| D8 | The learned kerb | a strip 0.55 m wide beside the path, red and ink blocks about 0.65 m long, at the gap from the rear outer corner | A MODEL: the dash learns where kerbs are from the four rumble-strip flags and world position, and shows the strip only where a wheel has touched before. Beyond 1.0 m the strip is at 45% and no gap figure shows. |
| D9 | The kerb gap | a dimension line from the car's rear outer corner to the kerb's edge with a dot at the corner, and the figure beside it, Titillium 30 | Amber from 1.0 m, orange from 0.7 m, red under 0.4 m. A wheel on the kerb (live flag) lights that wheel's corner red. |
| D10 | LAST / BEST | right-aligned to local x 690, baseline 225, Titillium 24 at 0.55 | The last and best run scores. |
| D11 | Logo zone | right-aligned to local x 690, baseline −280, Titillium 22 at 0.40 | The car's logo or brand name, or the driver's name (`input.logo`), never a literal brand. |

## Measured on the v6 exports (visual-review, 2026-12-09)

| Check | Result |
|---|---|
| Gear at the 960×540 glance (needs 7:1) | 14.2:1 to 15.1:1 in every state |
| Speed (needs 4.5:1) | 17.7:1 to 18.4:1 |
| Angle (needs 4.5:1) | 13.5:1 while sliding, 5.6:1 dimmed at rest |
| Rev edge alone, rest | nothing lit |
| Rev edge alone, build-up (5 of 7) | 4.5:1, bright level 0.175 |
| Rev edge alone, shift | 7.3:1, bright level 0.318: the brightest the rev light shows (RL11) |
| Rev edge alone, limiter lit frame | 5.4:1, bright level 0.223 |
| Static parts (01, 02, 03b, 04) | the car body 0.179 (max 0.198), the logo 0.124; every part that is not a digit is at or under 0.20 |
| Colour-vision views of 03b | in the luminance-only view the shift still reads by the edges' width and glow and the roundel's rim |

## Still to draw or decide

- The chase composite over a real FH6 chase frame once one exists (v7 and v8 use a GT7 stand-in).
- The flash audit on the build's limiter hold decides RL13: each pop fits in 42 px, and the two are apart.
- The stand-in art gives way to the recipe's plates; the board's proportions hold.
