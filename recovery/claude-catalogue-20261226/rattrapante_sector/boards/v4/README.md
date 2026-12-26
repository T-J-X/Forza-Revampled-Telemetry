# RattrapanteSector board v4

Build RattrapanteSector dash, 2026-12-22. What changed from v3, what was measured on the photos, the questions, the departures and the motion are in `R0_REQUEST.md`; this page has what is needed to use or rebuild the board.

## Files

- 4K frames over #000000: `full_<view>_<state>.png`; 1:1 crops `crop_<view>_<state>.png`. Views: `cockpit` (anchor 1920,1835), `hood` (anchor 1920,1760).
- The board's car: idle 900, shift point 7,760, limiter 8,000 rpm.

| State | rpm | Shows |
|---|---|---|
| `01_idle` | 900, N | rest |
| `02_mid_cruise` | 4,600, 4th | rest, both hands as one; also `_DIM` and `_DARK` (Face light) |
| `03_build_up` | 7,350 (from 0.9 of the shift point) | the fill behind the hand |
| `04_shift` | 7,800 | amber track, amber gear frame, steady |
| `05_limiter`, `05b_limiter_off` | 8,000 | the flash lit, and dark |
| `06_drift_braking` | 5,600, 3rd, 1.5 g | blue hand held at 7,500, coach marks, the light swung |
| `f0` to `f5`, `late` | an upshift | the catch-up, frame by frame, and a shift that came late |
| `x1` to `x6` | sweep | other gears and speeds, for the still-parts check |
| `low_`, `high_`, `ev_` | | a diesel to 4,500, a race engine, an electric car to 16,000 (no shift cue) |
| `name_TJX` | | a driver's name in the logo zone |

- Sheets: `P1_sheet.png`, `sheet_<view>_states.png`, `sheet_<view>_cars.png`, `filmstrip_cockpit.png`, `housing_<state>.png`.
- `check\`: the output of every check, and `cold_review.md`: a fresh reader's findings and what was done with each. `proto\`: the source.

## Rebuild

Blender parts: `proto\job6.sh` in the local lane (it renders only what is missing). Everything else, on the processor: `bash proto/make4.sh <sprites> <pictures> <this folder>`, about four and a half minutes, checks included; then `node proto/fill4.mjs <this folder> proto/R0_template.md <out>` fills the request from the logs.

## Geometry (px at 4K, y down, radii from the hidden pivot)

| | Cockpit | Hood |
|---|---|---|
| Pivot under the anchor | 640 | 644 |
| Rail, outer radius and width | 878, 22 | 844, 20 |
| Track | 826 to 852 | 796 to 820 |
| Gold markers, radius and width | 794 to 822, 14 | 766 to 792, 12 |
| Double marker, bar and gap; its lume is the outer 8 px, then a dark seam of 1 px | 12, 4 (to radius 824) | 10, 4 (to 794) |
| Numerals, cap; two figures at 0.86 | 31 | 31 |
| Main hand, root to tip; the blue one ends 11 px earlier | 380 to 842 | 444 to 812 |
| `RPM × 1000` on the track's free end, cap, centred at 37.5 degrees | 15 | 14 |
| Gear lens, radii and half angle; gear cap | 500 to 730, 13 degrees; 196 | 510 to 702, 13 degrees; 158 |
| Speed (centre x, y; cap) | 412, 75, 100 | 366, 52, 80 |
| Unit (centre y) | 152.5 | 119 |
| Logo zone (left, top, w, h) | 343, 171.5, 224, 42 | 276, 137.7, 218, 42 |
| Shift counter (x, y) | -455, 170 | -385, 112 |
| Split-seconds wheel | rim 480, teeth to 471, ring to 410 | none |

Scale: idle at -55 degrees, the gear's live shift point at 12 o'clock, the limiter at +20; the rail runs on to +55.

## Penpot

File "FH6 WheelDash v2 — Design System.", page `07 · RattrapanteSector` (`aafb1b1d-d2ca-802d-8009-07f44fed709f`). Each frame is a 3840 x 2160 board, filled with the PNG of this folder. Cockpit in the row at y 14800, hood at y 17400, sheets at y 20000; v3 stays above, at y 7000 to 12200.

| State | Cockpit, `0404c695-94e2-80cf-8009-…` | Hood, `6e832985-ee85-80ec-8009-…` |
|---|---|---|
| 01_idle | `22d5a5885630` | `22cacb8a61a5` |
| 02_mid_cruise | `22d5a87e9aa8` | `22cacc90bc1d` |
| 03_build_up | `22d5a947f440` | `22cacd5a835c` |
| 04_shift | `22d5aa1d6dd9` | `22cace1d6312` |
| 05_limiter | `22d5ad0840a5` | `22cad10655e3` |
| 05b_limiter_off | `22d5ade4156d` | `22cad1cec08a` |
| 06_drift_braking | `22d5aeba409d` | `22cad2a30cf6` |

Sheets, `0404c695-94e2-80cf-8009-…`: states, cockpit `22d62319dbc0`; cars, cockpit `22d62492120a`; states, hood `22d625a86fe2`; cars, hood `22d626d48050`; beside the photos and the film `22d63c9f78ae`; markers beside the photos `22d63d247fc3`; the catch-up `22d63e9636f8`.
