# Drift Glass: Penpot board brief

This is the brief for the Penpot page `07 · DriftGlass` in the master file (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`). It turns [`RESEARCH.md`](RESEARCH.md) into geometry. The board comes before any code (CLUSTER_PROMPT "Penpot first"). Where the board and this brief differ after review, the board wins, and this file is updated to match.

All coordinates are 4K px on a 3840×2160 board. The cockpit anchor is (1920, 1835). The envelope is 1440×560 from (1200, 1515) to (2640, 2075). Every part stays inside it.

## Palette for the boards

The palette comes from the car's brand at runtime. The boards use the DriftGlass default:

| Role | Hex | Use here |
|---|---|---|
| primary | `#2EE6FF` | wedge band 8 to 20°, light pipe fill |
| accent | `#D4FF4A` | wedge band 20 to 40° |
| caution (fixed) | `#FFB020` | wedge band over 40°, SPIN, over-rotation end pills |
| shift (token default) | `#978DFC` | the last shift stage, limiter strobe, the visor lip at the limiter |
| go / caution / warning stages | `#2BE37A` / `#FFB020` / `#FF2D3A` | pill stages (`colorRoles.revStages`) |
| warning (fixed) | `#FF2D3A` | the visor lip warming with brake |
| ink / inkMuted / inkLabel / inkGhost | `#F4F7FB` at alpha 255 / 158 / 120 / 16 | digits, units, shy labels, unlit pills |
| rimSpecular / hairline | `#FFFFFF` at 216 / 46 | the visor's 1 px top rim, the fan's rim and creases |

**Edge case for the code:** if a brand's accent is within 20° of hue of `warning` (the DEFAULT brand's `#FF1744` is), the middle band uses `ink` instead, so red stays for limits.

Type: Saira Condensed 800 (gear), Saira Condensed 600 (speed, angle, score), Titillium Web 600 caps (shy labels, letter spacing +6%).

## Zones

| # | Part | Geometry | Notes |
|---|---|---|---|
| Z1 | Shift pills, `outsideIn15` | 15 pills 44×24, radius 12, pitch 60, span x 1478 to 2362; the row follows the visor's top arc, 16 px above it (centre pill y 1523 to 1547, end pills 40 px lower) | Unlit pills `inkGhost`. The two end pills are warning lamps (SPIN, over-rotation) in `caution`, and win over the shift stages while lit. |
| Z2 | Visor (the housing) | Outline: top arc from (1300, 1610) through (1920, 1563) to (2540, 1610). Bottom arc from (1300, 1790) through (1920, 1863) to (2540, 1790). The flanks taper from 300 px tall at the centre to 180 px at the ends. | Smoke is drawn as black over the scene. On the board, approximate the code's Beer-Lambert and Fresnel with gradients: centre facet top band (the dyed band, top 110 px) at 0.55 opacity, falling to 0.12 by 70 px above the bottom; the lower 40 px fade to 0. The flank facets reach 0.78 at their outer ends (T 0.22 at 75°, RESEARCH §3.1). No fill below the visor. |
| Z2a | Facet creases | Two 1 px `hairline` lines from (1713, 1580) to (1725, 1835) and from (2127, 1580) to (2115, 1835) | They split the visor into three facets. |
| Z2b | Top rim | 1 px `rimSpecular` along the top arc, brightest at the light's azimuth and fading to alpha 60 at the ends | Polished edge. |
| Z2c | Lower lip | 2 px edge glow along the bottom arc, x 1380 to 2460 | Unlit: `hairline`. With brake it warms toward `warning` at up to 0.8 alpha. At the limiter it holds a steady `shift`. |
| Z2d | Light (facet swap) | One soft specular band (about 220 px wide, white at alpha 40, blurred) on the facet opposite the lateral G; centred at rest | The G-driven light. In a left-hand slide it sits on the right facet. |
| Z3 | Light pipe | 12 px tall, 12 px inside the top edge, following the top arc, x 1380 to 2460 | Twin fill from both ends toward the centre (the family's outside-in fusion), `primary`, with a 24 px white meniscus at each head. The two heads meet at the centre at the car's shift rpm. Unlit track `inkGhost`. |
| Z4 | Gear lozenge | Hexagon with pointed sides: (1790, 1735), (1855, 1615), (1985, 1615), (2050, 1735), (1985, 1855), (1855, 1855) | Its own smoke (0.35 opacity), 1 px `rimSpecular` rim on the upper two edges, `hairline` on the rest. Gear glyph Saira Condensed 800, cap 200, centred at x 1920, from y 1635 to 1835, `ink`. |
| Z5 | Speed | Saira Condensed 600, cap 112, centred on x 2220, baseline y 1790, `ink` | Unit `KM/H` Titillium cap 22, `inkLabel`, centred under it at baseline 1826. |
| Z6 | Left slot: angle, then score | Centred on x 1620, same size and baseline as the speed | While the wedge is open: the signed live angle (for example `−34°`) in its band colour, label `ANGLE` under it. When the slide ends: `PEAK 41°` for 1.5 s, then the slide score with two decimals (`87.42`) in `ink`, label `SLIDE`, with the chain total under it (`Σ 214.6`, cap 34, `inkMuted`) when chained. The score stays until the next run starts. SPIN: `SPIN` in `caution`, the score as `—`. Empty at idle with no run yet. |
| Z7 | Drift fan | 180° fan, pivot (1920, 2060), radius 185 (rim from y 1875); 1 px `hairline` rim with ticks every 15° (8 px) and every 45° (16 px) | The travel direction is straight up. |
| Z7a | Slip wedge | A filled sector from the travel axis (up) to the body heading at angle β, radius 175, band colour at 0.55 opacity with a 1 px edge at full colour | The signature moment. Hidden under 8°. |
| Z7b | Peak scribe | A 2 px tick, 24 px long, on the rim at the run's peak angle, `ink` | Held 2 s after the slide. |
| Z7c | Counter-steer tick | A 1 px tick, 14 px long, outside the rim at the steer angle (steer / 127 × 90°), `ink` | Opposite the wedge in a slide. |
| Z7d | G comet | From the pivot: a 3 px line toward the G vector, length 60 px per g, with a round 8 px head and a fading tail, `ink` at alpha 200 | Same pivot as the wedge. |
| Z7e | Ghost wedge | The last slide's angle at the same phase, as a 1 px dashed sector outline in `inkMuted`, no fill | Only while both angles are over 8°. |
| Z7f | Kerb ticks | Two short marks at the fan's feet, (1735, 2060) and (2105, 2060), 18×3, `caution` | Lit while a rear wheel is on a rumble strip. |
| Z8 | Ghost readout | Right of the fan, left-aligned at x 2160: `GHOST 38°` and the transition timing `+0.20 s` on one line, Titillium cap 22, `inkMuted`; a 120×6 speed-delta bar under it at y 2000 (gaining in `primary`, losing in `caution`) | Shows from the next run's start. |
| Z9 | Shy labels | Left of the fan, right-aligned at x 1680: `HB` (lit `ink` above 0.1 handbrake, otherwise `inkGhost`), and the slide length `62 m` with `PEAK`, Titillium cap 22 | |
| Z10 | Frost | A noise layer clipped to the visor, 1.4 px grain, 0 to 3.5% from the rears' combined slip 1.0 to 2.0 | Shown in 04 only. |

Housing off (`Housing` = off in the OSD): the visor (Z2 to Z2d and Z10) is not drawn; the pills, light pipe track, lozenge, readouts and fan float on black.

## Boards

Each board is 3840×2160, black, with the binnacle envelope as a 1 px guide in its own hidden layer. If the master file has a cockpit backdrop that other `07 ·` pages use, put it behind the dash in a locked layer at the bottom; otherwise stay on black.

| Board | State |
|---|---|
| `DriftGlass_01_idle` | Gear `N`, speed `0`, nothing lit, light centred, fan rim only, Z6 empty. |
| `DriftGlass_02_mid_cruise` | Gear `4`, `87` km/h, rpm 55% (pipe heads a quarter of the way in), pills unlit, β 2° (no wedge), G comet 0.2 g forward-left, Z6 shows the last score `78.35` with `SLIDE`, ghost readout hidden. |
| `DriftGlass_03_redline_strobe` | Gear `3`, `112` km/h, at the limiter: the strobe's lit frame (all 15 pills `shift`, the two end pills steady `shift`), the pipe full and fused at the centre, the lip steady `shift`, no wedge. |
| `DriftGlass_04_drift_braking` | Gear `3`, `74` km/h, a left-hand slide at β −38° (wedge to the left, `accent`), peak scribe at 41°, counter-steer tick to the right at 30°, G comet 0.7 g to the right, the light on the right facet, the lip warm with brake 0.6, `HB` lit, a ghost wedge at 35°, `GHOST 35°  +0.20 s` with the bar gaining, the left kerb tick lit, frost at 2.5%, pills at stage 1 (rpm 78%), Z6 `−38°` in `accent`. |
| `DriftGlass_02_mid_cruise_housing_off` | As 02 with the housing off. |
| `DriftGlass · signature` | The fan at 2× in six frames, left to right: entry 12° (`primary`); hold 28° (`accent`, the 150 ms crossfade drawn as a half-and-half wedge); transition through 0 to −22° (the wedge never closes); hold −41° (`caution`, peak scribe); exit (`PEAK 41° · 62 m`, scribe held); score (`87.42`, `Σ 214.6`). A seventh frame: SPIN. |
| `DriftGlass · ideas` | One card per dropped part (RESEARCH §7), each with every option and the pick marked: tsuiso → ghost lead (a, picked) with the phase-aligned timing, match ring (b); course line → kerb tick (c, picked), line ribbon (a), yaw-curvature arc (b); sectors → chain total (a, picked), session best (b); decel lights → brake warms the lip (picked); engine sound → rpm steadiness ripples the meniscus (picked). Plus the own ideas: slip frosts the visor; the over-rotation end pills. |
| `DriftGlass · motion` | The RESEARCH §12 table as notes, with the springs (`snap`, `fast`, `ribbon`, `light`, `gBall`, parallax 0/2/4 px per g). |
