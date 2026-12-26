# Gt3RsApogee board v10.2: answers to orch-supercar's R0 of v10.1

Board: `D:\FH6\dashes\gt3_rs_apogee\boards\v10_2\` (nine states), generator `..\v10\gen_v10_2.mjs`. Every text item is also rendered alone in its own colour (`mask_<state>.png`, ids in `mask_ids.json`), so each glance zone is the glyph's own box: static print + 4 px, live + 8 px (the R0's "tight" and "glyph + 2 glance px" zones). Script: `measure10_2.py` (scratch). Results: `glance_all.txt` (all zones, all states), `glance_min.txt`, `text_boxes.json`, `text_gaps.txt`, `static\`, `diff_*`, `tick_colours.txt`.

| # | R0 item | Answer | Evidence |
|---|---|---|---|
| 1 | Static print 2.5:1 with margin, measured tight | yes | 0 fails over 9 states. LCD km/h 2.8 (was 2.2): moved 14 px clear of the digits, Titillium Black 32 px in a lighter LCD grey `#8A8D92`, away from the ring edge. "1 g" 3.3 (was 2.5): 46 px Black. "RS" 2.8 (was 2.5 by the needle): 56 px Black, the wordmark spread 112 px so the needle at 5,200 rpm passes between GT3 and RS. Lowest static: 2.6 (speedo 0, ring 7, 1/min × 1000) |
| 2 | Stage 2 has its own look | yes | From 0.85 × shift the lit ticks grow long (r 218–248, 4.6 px) and the shift→limit sector warms to red 0.62 / 3.5 px (stage 1: short ticks, sector 0.45 / 3 px; stage 3: amber, sector 0.8 / 4 px). `tick_colours.txt`: 03a 7,500 rpm `#56491A` and sector `#59111C`, 03b 7,500 `#F2D31B` (long) and sector `#791626`. `diff_03a_stage1_03b_stage2`, `..\stages_v10_2.png`, `..\sector_v10_2.png` |
| 3 | Departures a–f logged | yes | RESEARCH.md 12.1: D18 gear hero, D19 gear cue, D20 grey majors, D21 "1/min × 1000", D22 navy screen ground and glass edge, D23 km/h and °C placement. Repo commit and D: copy `research\RESEARCH.md` |
| 4 | D12 matches the render | yes | D12 corrected: upright Titillium Web Black (900), both solid; the board uses only the shipped faces (600, 700, 900); the invisible inline is removed |
| 5 | Tyre unit | yes | RESEARCH.md 12.1 "Tyre temperature unit (pending check C)": `telemetry.rs` leaves it open, conversion (t − 32) × 5/9 if the game sends °F, bands 75 / 100 / 110 °C after conversion |
| 6 | Hub and tail clear the window | yes | Hub r22 (ring r19; 22/268 = 0.082, ref about 0.084), tail 22 px: lowest point CY+23. The window's top edge is straight at CY+38 (as ref 02): 15 px clear; speed digits start at CY+46 |
| 7 | Left-screen collisions | yes | Nearest text-to-text gaps (`text_gaps.txt`): rear-right tyre to speedo 300 16 px (was 1–2); "°C" to 150 17 px; speed to its km/h 14 px (the unit under its figure). Speedo "km/h" moved inside the dial under the car; "Fuel 12 %" alone on its row; "Tyres °C" shortened to "°C" over the car (also Lead · Design's nit) |
| 8 | spec.md | yes | Rewritten to the 992.1 RS brief (points to RESEARCH 12 and TASK.md); TASK.md has a 2026-12-16 state |
| nit | Lap and fuel hide rules | yes | No lap: "No lap" in static grey (3.6:1, state 01). Fuel ≥ 0.995: fuel row hidden. RESEARCH.md 12.1 |
| nit | Fuel live margin | yes | Low-fuel amber `#FFC24A`: 5.7:1 (was 4.6) |

## Gates (unchanged items re-run)

| Gate | Answer | Evidence |
|---|---|---|
| Live readouts ≥ 4.5:1, gear ≥ 7:1 (glyph + 8 px) | yes | gear 7.3 (bright yellow `#FFE45C` at the cue; RS yellow `#F2D31B` gave 6.7, so the gear cue uses the lighter yellow), speed 6.3, tyres 5.0 / 5.3 / 5.7 / 6.5, fuel 5.7, lap 7.0, total g 8.0 |
| Static cap (RL18) | yes | `static\`: p95 0.196 over nine states; the hub highlight was dimmed (`#76797E`) after it showed 0.201 in its own area; now 0.141 |
| RL4 stages distinct | yes | 03a→03b, 03b→03, 03→04 all change (`diff_*`); see item 2 |
| RL13 strobe ≤ 42 px | yes | 05→05b changed box 41×25 |
| S5 shift not darker than build-up | yes | unchanged from v10.1: white-hot track, red sector with ink core `#FFE2E5` |
| RL20 gear cue | yes | the gear turns `#FFE45C` with a 30×6 bar under it at the shift and on the limiter |
| One rev device | yes | the tick track; the gear cue sits in the window |
