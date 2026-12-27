# AmgMbuxTrackPace board v3: CHECK (2026-12-16)

Measured with visual-review (`C:\fh6-targets\vision_petals\release\visual-review.exe`), 960x540 blur gate at sigma 1.5, worst state of 01-04 per view; raw output in `glance_all.txt`, `static.txt`, `flash.txt` beside this file (in `..\check\`). Generator: `..\gen_v3.mjs.txt`. Notes board: `..\notes_v3.png`.

| Line | Gate | Cockpit | Hood | |
|---|---|---|---|---|
| Gear | >= 7:1 | 11.6 (N, idle); 20.6 in gear | 10.8 (N); 20+ | yes |
| Speed | >= 4.5:1 | 12.2 | 11.4 | yes |
| Lap time (v2: 4.4:1 in 03) | >= 4.5:1 | 9.8 (03) | 9.5 (03) | yes |
| Delta (v2 hood: 4.1-4.3:1) | >= 4.5:1 | 6.9 (04) | 6.9 (04) | yes |
| Best / last | >= 4.5:1 | 5.6 | 5.5 | yes |
| Sector chip | >= 4.5:1 | 5.9 | n/a | yes |
| G values / total | >= 4.5:1 | 5.3 / 5.5 | 4.7 | yes |
| Free-roam timers "Ready" | >= 4.5:1 | 10.5 | 8.7 | yes |
| Static print (G-Force, Lap/Timers, Best, Power, Gas, mph, LAP/TRAIL, 0-60) | >= 2.5:1 | 2.5-2.8 | 2.5-2.8 | yes |
| Static p95, 4 states | <= 0.20 | 0.196 | 0.199 | yes |
| Flash, worst 10-degree field | <= 25% of the WCAG area | 7,008 of 21,526 px2 (33% of the allowed area, 8% of the field) | same cells | yes |
| Strobe height | <= 42 px | 25 px (audit); 34 px incl. glow (frame diff) | 25 px | yes |
| Strobe rate, phase | 10 Hz, lit first | 3 on / 3 off at 60 fps, frame 0 lit | same | yes |
| Red flash | none over the area | 38 px (shift-mark edges) | | yes |
| RL11: shift is the brightest | shift >= stage 3; on >= 4.5:1 | 0.750 vs 0.215; 8.1:1 | 0.751 vs 0.220; 10.6:1 | yes |

Over-cap "static" areas in the static maps are live figures that match across the four board states (held maxima -1.3 / 1.0, a speed "1", lap-time digits, power digits); they are live data, not structure.

## Rev limiter (REV-LIMITER-SPEC section 7 row: "set the segments into the road's blue horizon glow, staged from shift_rpm")
- RL1: the floor's far edge (the horizon glow) carries every stage; no separate row.
- RL3: each lit cell has an emission core and spills down its own lane of the floor.
- RL4: rest (dim blue live fill), stage 1 >= 0.75 x shift_rpm ice, stage 2 >= 0.85 amber, stage 3 >= 0.93 red, shift (all cells white, every lane lit, plinth and gear lit, steady), limiter (cells strobe 10 Hz). Frames st1-st6.
- RL5: shift is steady. RL12: the shift reads as the whole floor lighting (large area). RL19: stages by count, shift by area and the lit gear, limiter by time.
- RL15: the red mark sits at the live shift_rpm cell; the limiter is the plinth at the centre; no fixed numeral.
- RL20: both fills land on the gear plinth; the gear numeral is lit from within at the shift; the limiter strobe sits beside the gear, no HeroGear pulse.
- Board model: limiter_rpm 8,700 (EngineMaxRpm), shift 0.97 x 8,700 = 8,439, stages 6,329 / 7,173 / 7,848, on_limiter in at 8,570.

## v2 findings
| v2 finding | v3 |
|---|---|
| Lap 4.4:1 in 03 | Saira Condensed 700, #E9ECF0: 9.5-10.5:1 |
| Hood delta 4.1-4.3:1 | cap 40, 700, #B4FFC0 / #FFB3BA, arrow beside; bar at 70%: 6.9:1 |
| Green strip ends in 04 | strip removed; stage colours named |
| G and Lap panels are slabs | no fill: glass "wings", a lit inner rim with bevel and fall-off, as the real tunnel walls |
| Floor reads synthwave | no cross lines: blue glass lanes, halftone dot face, lit edge rails, one sheen sliding with distance |
| Radar lacks bent light | domed sapphire lens: hatch twisted toward the rim, rings compressed, crescent specular, caustic arc, two-line rim |
| Path source only in the generator | named on the board: predicted from steer and speed only |
| spec.md line 13: world position | spec.md corrected on the branch (map and lap timer wait for check C; dead-reckoned TRAIL until then) |

## Free roam
Before a closed lap the timing column is the acceleration timers (0-60 mph, quarter mile, 60-0 brake), each "Ready" until a run, and the map is TRAIL. No dashes, no lap/delta/best/sector boxes (DESIGN_BAR section 4).

## Penpot
Page `07 · AmgMbuxTrackPace` (`0b0f2908-51fb-80d7-8009-10e76137f123`), board `AmgMbuxTrackPace · board v3 (2026-12-16) · rev horizon` (`6efa5c38-1b31-802b-8009-1acd9409371c`), 19 locked image renders + title, below the v1 renders. The plugin's export_shape times out on 4K shapes; the PNGs in this folder are the same sources.

## Open for R0
- The glass wings' rim, the radar dome and the floor face are drawn procedurally on the board; stage 3 makes them as plates (Blender: dome lens and ring, wing rims; ComfyUI: floor halftone glass face, map dark glass).
- RL17 NOT ASSESSED (no top-gear / EV flag on Signals yet).
