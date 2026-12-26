# Gt3RsApogee board v10.3: answers to orch-supercar's R0 of v10.2

Board: `D:\FH6\dashes\gt3_rs_apogee\boards\v10_3\` (nine states), generator `..\v10\gen_v10_3.mjs`. Same method as v10.2: every text item is also rendered alone in its own colour (`mask_<state>.png`), so each glance zone is the glyph's own box: static + 4 px, live + 8 px (`measure10_3.py`). Results: `glance_all.txt`, `glance_min.txt`, `text_boxes.json`, `text_gaps.txt`, `tyre_numeral_gaps.txt` (`check_glyph_gaps.py`), `pointer_tick.txt` (`check_pointer.py`), `static\`, `diff_*`, `tick_colours.txt`.

| # | R0 v10.2 item | Answer | Evidence |
|---|---|---|---|
| 1 | RL18: no live red before stage 3 | yes | The stage-2 sector step is gone. Stage 2 is the long lit ticks only; the sector stays print red (`#59111C`) through stage 2 and turns live red from stage 3. `tick_colours.txt`: 03a and 03b sector 8,800 / 8,900 rpm `#59111C`, 03 `#9B1B2F`; 03b 7,500 rpm long tick `#F2D31B` at r 221 (03a `#030303`). The generator's comment (dial header) says the same; `diff_03a_stage1_03b_stage2` changed area 437×298 |
| 2 | D12 in 12.1 | yes | RESEARCH.md 12.1 D12 now reads: upright Titillium Web Black (900), both solid in static grey, no inline. The 11.4 row (section 11, history of the 992.2 direction) is back to its committed text. D15 (12.1) now names stage 2's long ticks and RL18; D23 describes the tyre figures |
| 3 | "°C" out of the numeral band | yes | No unit label in the dial any more: each tyre figure carries a degree sign ("98°"), and RESEARCH.md 12.1 gives the °C bands and the pending check C. (On the car body, a 30 px "°C" read 1.9:1, so it was not used.) |
| 4 | Pointer and majors clear of the numerals | yes | Pointer on the tick band only (r 206 to 230, was 178 to 224); majors r 207 to 218 (were 192 to 218), 7 px wide; numerals at r 156. Conservative box distance (`pointer_tick.txt`, skewY applied): pointer to nearest numeral ≥ 15.9 px (03b to 150; v10.2 overlapped by 4.6); majors to numerals ≥ 9.3 px (300: 11.2; v10.2 0.0) |
| nit | Gear "N" and ring "10" room | yes | Gear moved to CX+66, CY+74 (cue bar with it); ring "10" 44 px (was 48) |
| nit | Stage look on the crossing frame | carried to code | The stage flags switch the look on the frame the rpm crosses 0.75 / 0.85 / 0.93 × shift (RL8, RL4), not on the next 100-rpm tick; the board's 100-rpm ticks are only the drawing grid |
| nit | Thinnest static items at 2.6 | carried | ring 7 and 1/min × 1000 at 2.6, speedo 0 now 3.0 |

## Gates (re-run on v10.3)

| Gate | Answer | Evidence |
|---|---|---|
| Static print ≥ 2.5:1 (glyph + 4 px) and live ≥ 4.5:1 / gear ≥ 7:1 (glyph + 8 px) | yes | 324 of 324 rows yes. Static lowest 2.6 (ring 7, 1/min × 1000); LCD km/h 2.8, GT3 / RS 2.8, Fuel 3.2, 1 g 3.3, No lap 3.6. Live: tyres 4.8 / 5.0 / 5.4 / 6.1, fuel 5.7, speed 6.3, lap 7.0, gear 7.2, total g 8.0 |
| Text collisions | yes | Glyph-pixel gaps (`tyre_numeral_gaps.txt`): rear-right tyre to 300 ≥ 15.6 px, others ≥ 23 px; the rear tyre row moved 10 px lower to clear 300 |
| Static cap (RL18) | yes | p95 0.196 over nine states |
| RL13 strobe ≤ 42 px | yes | 05→05b changed box 41×25 |
| RL4 stages distinct | yes | 03a→03b 437×298, 03b→03 459×298, 03→04 459×387 |
| S5, RL12, RL20, one rev device | yes | unchanged from v10.2 |
