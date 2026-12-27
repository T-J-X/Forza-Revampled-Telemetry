# Gt3RsApogee board v10.4: answer to orch-supercar's R0 of v10.3

Board: `D:\FH6\dashes\gt3_rs_apogee\boards\v10_4\` (nine states), generator `..\v10\gen_v10_4.mjs` (v10.3 plus the items below; nothing else changed).

| # | R0 v10.3 item | Answer | Evidence |
|---|---|---|---|
| 1 | Speedometer pointer inside the screen glass at every angle | yes | Pointer now r 202–219 (DR−16 to DR+1) with butt ends, 10 px wide: outer ink at r 219.06 at the corners, inside the glass top at 220 px. `pointer_glass.txt`: Racing Yellow pixels above the glass's skewed top edge = 0 in all nine states (v10.3 with the same detector: 04 27 px, 05 42 px). 4x crop `pointer_04_4x.png`. Pointer to nearest numeral ≥ 12.2 px (box distance, skew applied, `pointer_tick.txt`). The generator comment now gives the pointer's real span and the tick band's (r 205–218) |
| nit | Majors shorter than minors | yes | Majors 13 px (r 205–218), minors 12 px; majors to numerals ≥ 7.5 px box distance |
| nit | D12 / D15 wording | yes | D12: "the Titillium Web faces the board uses (600, 700, 900) have no italic and no 800, and the repo ships no italic face"; D15: "thick white-hot ticks (on)" (spec.md too) |
| nit | Generator header | yes | Header lines name v10.4 / v10.3 correctly ("a degree sign on each tyre figure"), usage line names gen_v10_4.mjs |
| nit | Degree sign size, °F conversion | carried to code | A larger or bolder degree sign in code; the F→C conversion ships with the dash if check C finds °F |
| nit | Thinnest static items 2.6–2.7, tyre live margin 0.49 | carried | unchanged |

## Gates re-run on v10.4

| Gate | Answer | Evidence |
|---|---|---|
| Glance, glyph-tight (static + 4, live + 8) | yes | 0 fails over nine states (`measure_out.txt`, `glance_all.txt`) |
| Static cap | yes | p95 0.196 |
| RL13 strobe | yes | 05→05b 41×25 |
| Tyre figures to numerals | yes | ≥ 15.6 px glyph pixels (`tyre_numeral_gaps.txt`) |
