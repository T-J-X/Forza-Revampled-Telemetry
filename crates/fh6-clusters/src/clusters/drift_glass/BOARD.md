# Drift Glass: the Penpot board (v7, "the car is the hero", three views)

The board is the Penpot page `07 · DriftGlass` (page `0642f537-df59-8061-8008-fdd49305139b`) in the master file (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`). It turns [`RESEARCH.md`](RESEARCH.md) §16 into geometry. The board comes before any code (CLUSTER_PROMPT step 2), and every later change starts here (TASK.md, "Review loop").

History on the page, all kept and renamed:
- v2 (visor, hexagon gear, 180° fan): rejected by TJX on 2026-11-29, "no do reesarch this design is too ai".
- v3 ("the judge's line", tiles and a 15-LED bar, boards at y 6000): rejected by TJX on 2026-12-09 after the first build, "this kinda sucks", and "remmeber this giant slab, if you can make it not a slab and incorperate the drifiting car cheffs kisss".
- v4 sketch (a semicircle angle gauge, board `b477b883-3ad1-8041-8009-11c46476df30`): rejected by TJX on 2026-12-09, "okay no this is some bs".
- v5 (the first frameless car, one state, board `b477b883-3ad1-8041-8009-11c852bdd978` at y 13200): superseded by v6, which adds the rev-limiter law.
- v6 (six cockpit states at y 15600, IDs below): passed R0 at Orchestrator · Motorsport except two lines, the rank order (the gear roundel read smaller than the speed) and the views (only the cockpit drawn). v7 fixes both and keeps v6 as it was.

All coordinates are 4K px on a 3840×2160 board. The cockpit anchor is (1920, 1835). The envelope is 1440×560 from (1200, 1515) to (2640, 2075); every part stays inside it. The hood view (`[4]`) uses its own anchor (1920, 1760) and envelope 1760×400 (`tokens.layout.hood_envelope`), with the scrim at 0. The chase view uses the cockpit layout at the chase anchor, default (1920, 1900), and scale, default 0.8 (`chase_anchor_x`, `chase_anchor_y`, `chase_cluster_scale`).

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

## Palette for the boards

The palette comes from the car's brand at runtime; the boards use the default: `primary` `#2EE6FF` (live angle and its arc), `shift` `#978DFC` (the token; the edges and the roundel rim at the shift point), stages `#2BE37A` ×4 and `#FFB020` ×3, ink `#F4F7FB`, kerb red `#D7263D`, gap stages `#FFB020`, `#FF7A1A` and `#FF2D3A`. There is no red in the rev light: red is kept for a kerb that is touched.

Type: Saira Condensed 800 (gear, angle), Saira Condensed 700 (speed, tabular), Titillium Web 600 caps (labels).

## Parts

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

## Measured on the board exports (visual-review, 2026-12-09)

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

- The chase composite over a real FH6 chase frame once one exists (v7 uses a GT7 stand-in).
- RL13 asks for a strobe strip at most 42 px tall. The strobing parts here are two 6 px lines about 300 px long; the flash audit on the build's limiter hold decides whether their area passes.
- The stand-in car becomes a Blender render; the board's proportions hold.
