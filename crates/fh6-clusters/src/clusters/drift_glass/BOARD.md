# Drift Glass: the Penpot board (v8.3, "the car lights its own road", four layouts)

The board is the Penpot page `07 · DriftGlass` (page `0642f537-df59-8061-8008-fdd49305139b`) in the master file (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`). It turns [`RESEARCH.md`](RESEARCH.md) §16 and §17 into geometry. The board comes before any code (CLUSTER_PROMPT step 2), and every later change starts here ([the shared rules](../AGENTS.md), section 3).

History on the page, all kept and renamed:
- v2 (visor, hexagon gear, 180° fan): rejected by TJX on 2026-11-29, "no do reesarch this design is too ai".
- v3 ("the judge's line", tiles and a 15-LED bar, boards at y 6000): rejected by TJX on 2026-12-09 after the first build, "this kinda sucks", and "remmeber this giant slab, if you can make it not a slab and incorperate the drifiting car cheffs kisss".
- v4 sketch (a semicircle angle gauge, board `b477b883-3ad1-8041-8009-11c46476df30`): rejected by TJX on 2026-12-09, "okay no this is some bs".
- v5 (the first frameless car, one state, board `b477b883-3ad1-8041-8009-11c852bdd978` at y 13200): superseded by v6, which adds the rev-limiter law.
- v6 (six cockpit states at y 15600, IDs below): passed R0 at Orchestrator · Motorsport except two lines, the rank order (the gear roundel read smaller than the speed) and the views (only the cockpit drawn). v7 fixes both and keeps v6 as it was.
- v7 (gear the largest numeral after the angle; hood and chase drawn): passed R0 at Orchestrator · Motorsport on 2026-12-15. Its flat lines on black gave way to v8's lit scene; its reading order stays.

All coordinates are 4K px on a 3840×2160 board. Cockpit: anchor (1920, 1835), envelope 1440×560. Hood: anchor (1920, 1760), envelope 1760×400, scrim 0. Chase: the cockpit's layout at 0.8 round (3080, 1800), beside the player's car. Compact: 1200×540, corner radius 80, for narrow binnacles (`COMPACT-BOX.md`).

## Boards (v8.3)

The scenes on the boards are composites made with the same layers, order and blends as the kit will draw. Their art is a stand-in: the car is the recipe's own geometry shaded without Blender, and the road, smoke and kerb paint are procedural. The real plates replace them (`tools/asset-forge/src/recipes/drift_glass.rs`).

IDs start with `22c762b5-3bf7-800c-8009-`.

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

Hood 04 over a light bonnet `#B9BDC2`: `2287b9c57948`. Compact over real binnacles at y 32600: GT-R R35 at 0.438, 04 `228bb3a63209`, 03b `228badccff99`, 06 `228c36c95df8`; Subaru Legacy at 0.674, 04 `228c3bf67dd7`.

Exports: `mockups/DriftGlass/board/v8_<view>_<state>.png` and one sheet a view, with copies in `D:\FH6\dashes\drift_glass\boards\v8\`; `v8_ref_vs_board.png` sets the real displays beside the board.

### Parts (v8.3)

Car px are the scene's own unit, 80 to the metre; box px are local 4K px round the anchor. The scene's origin is the roof's centre, car px (0, 26) from the car's middle.

| # | Part | Cockpit | Hood | Chase (× 0.8) | Compact |
|---|---|---|---|---|---|
| | box px per car px; box y of the origin | 1.2; 8 | 0.72; 0 | 1.2; 8 | 1.25; 49.5 |
| D1 | The road, lit by the car: half axes of the pool in car px, and nothing outside it | 330 × 236 | 430 × 306 | 330 × 236 | 330 × 214 |
| D2 | The car from above, 384 × 192 car px, turned by β; both headlamp beams; smoke at the rear tyres | same | same | same | same |
| D3 | Underglow, the rev light: seven steps from the nose to the exhaust | same | same | same | same |
| D4 | Gear on the roof, upright, Saira Condensed 800 | 230 | 101 | 230 | 276 |
| D5 | Angle arc from the line of travel to the nose: radius in car px, stroke | 240, 6 | 245, 5 | 240, 6 | 216, 6 |
| D6 | Angle figure, right edge x, size, unsigned; PEAK under it | 690, 270; 46 at y 140 | 640, 230 | 630, 250 | 545, 168 |
| D7 | Speed, left edge x, size; unit | −690, 110; 27 | −640, 92; 33 | −630, 130; 40 | −545, 130; none |
| D8 | The learned kerb (MODEL), 48 car px wide, stones 52 car px, near edge lit in the gap's colour | same | same | same | same |
| D9 | Gap: line and dot from the nearest rear corner, figure in metres, size and baseline | 80 at 200 (170 on the left) | 66 at 150 | 84 at 206 | 84 at 224 |
| D10 | Score for 4 s after a slide, in the angle's place; LAST and BEST at cruise | 176; 44 at 142 and 192 | 150 | 170 | 100 |
| D11 | The current car's logo: left edge x, baseline, wordmark height | −690, 225, 19 | −640, 102, 19 | −630, 121, 20 | −545, 124, 16 |

Light, in scene-linear gain: pool 0.10; beams 0.30; brake pool 0.55; build-up 2.46 × the stage colour; shift 3.81 × (0.75 × `shift` + 0.25 white); limiter ring 1.12 × white; cabin 0.50 at the shift (0.24 compact) and 0.16 grey on the limiter; kerb edge 0.75 with a core line 0.9; pops 1.7 in the core and 0.42 in the glow, inside a radius of 20 box px. The road's texture multiplies all of it. A soft black shade under the gear: 0.62, compact 0.94.

Clear views (hood, chase) stand on two soft shades and no pane. Super-ellipses of exponent 2.2 in box px, as half width, half height and middle y: hood 330 × 208 at −20 (0.94) and 860 × 186 at 8 (0.84); chase 420 × 290 at −44 (0.94) and 830 × 222 at 42 (0.88). Figures of 40 px and up carry a 5 px black keyline there.

### Measured on the v8.3 exports (`visual-review glance`, 960×540, sigma 1.5)

| Zone (needs) | Cockpit | Hood | Hood, light bonnet | Chase | GT-R 0.438 | Subaru 0.674 |
|---|---|---|---|---|---|---|
| Gear (7:1) | 11.7 to 15.1 | 8.2 to 10.9 | 10.9 | 10.8 to 13.6 | 7.1 to 8.6 | 13.0 |
| Speed (4.5:1) | 7.1 to 15.2 | 13.5 | 6.7 | 4.7 to 9.9 | 6.9 to 7.9 | 12.6 |
| Angle (4.5:1) | 13.7, at rest 5.2 | 13.4 | 6.8 | 9.0 to 11.4, at rest 7.0 | 6.6 to 7.7 | 10.9 |
| Kerb gap (4.5:1) | 8.1 to 11.6 | 9.0 to 11.5 | 5.7 | 5.2 to 7.2 | 6.5 to 6.8 | 8.4 |
| Shift ring (4.5:1) | 5.7 to 7.3 | 4.8 to 6.4 | | 6.9 | 5.2 | |
| Exhaust pops, lit (4.5:1) | 7.6 to 9.5 | | | | | |
| PEAK, LAST, BEST (4.5:1) | 4.9 to 5.9 | | | | | |
| Unit (2.5:1) | 2.6 | 4.9 | 2.7 | 2.7 | none | none |
| Logo (no floor; readable at 1:1) | 3.1 | 3.8 | 2.7 | 3.1 | 1.6 | 2.3 |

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

The palette comes from the car's brand at runtime; the boards use the default: `primary` `#2EE6FF` (live angle and its arc), `shift` `#978DFC` (the token; the edges and the roundel rim at the shift point), stages `#2BE37A` ×4 and `#FFB020` ×3, ink `#F4F7FB`, kerb red `#D7263D`, gap stages `#FFB020`, `#FF7A1A` and `#FF2D3A`. There is no red in the rev light: red is kept for a kerb that is touched.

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
