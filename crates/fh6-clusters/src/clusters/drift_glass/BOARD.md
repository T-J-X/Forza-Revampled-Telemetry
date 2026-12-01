# Drift Glass: the Penpot board (v3, "the judge's line")

The board is the Penpot page `07 · DriftGlass` (page `0642f537-df59-8061-8008-fdd49305139b`) in the master file (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`). It turns [`RESEARCH.md`](RESEARCH.md) §15 into geometry. The board came before any code (CLUSTER_PROMPT "Penpot first"); where the board and this file differ, the board wins and this file is updated to match.

The v2 board (smoked helmet visor, hexagon gear lozenge, light pipe, 180° fan) was rejected by TJX on 2026-11-29: "no do reesarch this design is too ai". Its boards stay on the page, renamed `REJECTED v2 …`, with the 2026-11-23 set above them (`superseded 2026-11-23 …`), as the record.

All coordinates are 4K px on a 3840×2160 board. The cockpit anchor is (1920, 1835). The envelope is 1440×560 from (1200, 1515) to (2640, 2075); every part stays inside it.

## Boards

| Board | ID | State |
|---|---|---|
| `DriftGlass_01_idle · v3` | `93a2be9b-27c0-8018-8009-04dafb23f56c` | Gear `N`, `0` km/h, all LEDs unlit, angle `0°` dimmed, the car still on the tarmac with no line, a flat trace, no card (no run yet). |
| `DriftGlass_02_mid_cruise · v3` | `93a2be9b-27c0-8018-8009-04dafcb6d36a` | Gear `4`, `87` km/h, rpm below the first LED step, angle `2°` dimmed, a straight line one car wide, a quiet trace, the LAST / BEST card at rest. |
| `DriftGlass_03_redline_strobe · v3` | `93a2be9b-27c0-8018-8009-04db00746e45` | Gear `3`, `112` km/h, the bar's lit frame: all 15 LEDs in `shift` (the outer pair steady), angle `0°` dimmed, a straight line. |
| `DriftGlass_04_drift_braking · v3` | `93a2be9b-27c0-8018-8009-04db04f4edaf` | Gear `3`, `74` km/h, LEDs 2 and 14 green (first step), angle `−38°` in primary with `PEAK 41°`, the car rotated 38° nose-left against its curving body and wheelbase lines, full tyre smoke in the band, a kerb hatch at the band's edge, the BEST run's line as a faint ghost, the trace stepping down to the left-hand hold with the peak marked. |
| `DriftGlass · signature v3 (the judge's line at 2×)` | `93a2be9b-27c0-8018-8009-04dc71d68c4c` | Six frames of the window at 2×: straight, entry 14°, hold 34° with ghost, transition, hold −41° with kerb, exit. |
| `DriftGlass · motion v3` | `93a2be9b-27c0-8018-8009-04dd4618ede3` | The motion and hold rules per part (RESEARCH §12 and §15). |

## Palette for the boards

The palette comes from the car's brand at runtime; the boards use the default: `primary` `#2EE6FF` (live angle, drift-line edges), `caution` `#FFB020` (SPIN, over-rotation, kerb hatch), `shift` `#978DFC` (the bar at shift and limiter), stages `#2BE37A` / `#FFB020` / `#FF2D3A`, `ink` `#F4F7FB`. No gradients or glow except the LEDs' own emission.

Type: Saira Condensed 800 (gear), Saira Condensed 600 (values, tabular), Titillium Web 600 caps (labels, letter spacing +3).

## Zones

| # | Part | Geometry (4K px) | Notes |
|---|---|---|---|
| Z1 | Shift-light bar | housing 1000×48 from (1420, 1520), radius 7; 15 LEDs on pitch 62 centred on X 1920 (centres x 1486 to 2354, y 1544), lens Ø22 in a Ø28 bezel | Blender: anodised housing, smoked lens caps. LED 1 = SPIN, LED 15 = over-rotation (caution, win over the shift stages). Steps fill outside-in in pairs from LED 2/14 to the centre LED 8. |
| Z2 | Gear | Saira Condensed 800, size 300 (cap ≈ 210), centred on X 1920, baseline y 1812 | The one oversized figure. No frame. |
| Z3a | ANGLE tile | x 1250 to 1670: label (Titillium 26, baseline 1628), 1 px rule at y 1640, value right-aligned to x 1670 (Saira Condensed 600, size 160, baseline 1790), `PEAK nn°` under it (size 30, baseline 1832) | Signed (left negative). Primary and full ink while sliding; 28% ink otherwise. |
| Z3b | SPEED tile | x 2170 to 2590: label `KM/H` / `MPH` (the unit), rule, value right-aligned to 2590 | Tabular, 1-unit hysteresis. |
| Z4 | The judge's line | window 580×210 from (1630, 1852), radius 10, the car's centre at (1920, 1918), travel up; scale 22 px per metre | Tarmac (ComfyUI, dim), the car (Blender, three key azimuths) rotated by β, body line edges in primary (1.5 px), wheelbase lines dashed ink, smoke tone in the band, kerb hatch, BEST ghost line, smoked cover glass frame. |
| Z5 | Angle trace | 340×170 from (1250, 1872); scale labels R 90 / 0 / L 90 at x 1242 right-aligned; label `ANGLE · 6 s` at baseline 2068 | Right-hand slides up. 1.6 px ink line, peak tick. |
| Z6 | Result card and the driver's name | x 2210 to 2600: the driver's name (`input.logo.custom_name`, set in the OSD; Titillium 22 caps, 50% ink, baseline 1865, added 2026-11-29 for TJX's rule that the custom name must be able to show), header row (PEAK, TIME, LEN, SCORE right-aligned at x 2330, 2420, 2510, 2600; baseline 1892), rule 2210 to 2600 at y 1902, LAST row (baseline 1958), BEST row (2018, 62% ink) | Saira Condensed 600 size 36 values, Titillium labels. The rows are empty until the first scored run; the name line shows for the OSD's "Logo shows: Both" (the 36 px logo zone beside the bar keeps the brand); with "Name" the logo zone itself shows the name, with "Brand" no name is drawn (the shared `LogoZone`, main cdfe6e3). |
| Z7 | Logo zone | x 2436 to 2590, centred on the bar's line (y 1544), the mark right-aligned to x 2590 (the speed tile's edge); the wordmark Titillium 22 caps, 40% ink, baseline 1552 | The car's logo or brand name (`input.logo`), never a literal brand. |
