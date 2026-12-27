# Gt3RsApogee board v10.1: the 992.1 GT3 RS (Manthey Kit car), Racing Yellow ring

Generator `..\gen_v10.mjs` (copies `gen_v10_0.mjs`, `gen_v10_1.mjs`). Renders `..\<state>.png`, 4K, nine states: 01 idle, 02 mid cruise, 03a stage 1 (6,800), 03b stage 2 (7,700), 03 build-up = stage 3 (8,350), 04 shift (8,760), 05 limiter on, 05b limiter off, 06 drift braking. LIM 9,000 / SHIFT 8,730 (K4, spec 5.2); scale 0–10 with 5 at 12 o'clock (K3, ref 02). Measured with `visual-review` (CPU); zones are computed from the generator's geometry, the screens' skew included (`glance_all.txt` every zone × state, `glance_min.txt` the lowest per zone).

Carried from orch-supercar's v9 R0s and Lead · Design's v8 findings:

| Item | Done | Evidence |
|---|---|---|
| Every live readout ≥ 4.5:1 at 960x540 | yes | lowest over nine states: gear 12.7, speed 6.6, tyres 5.6 / 5.8 / 6.5 / 6.8, total g 8.0, lap 7.3, fuel 4.7 (amber at 12 %, 52 px) |
| Every static print item ≥ 2.5:1 at the glance (labels, units, script, numerals) | yes | Fuel 3.3, Tyres °C 3.2, G-Force 3.4, 1 g 2.6, speedo 100 / 300 3.0 / 3.2, speedo km/h 3.1, LCD km/h 2.8, 1/min × 1000 2.8, GT3 2.9, RS 3.0, ring numerals 0/1/2/5/7/9/10 on the mustard ring 3.5 / 2.7 / 2.8 / 3.7 / 2.6 / 3.5 / 3.4 (pure #000 with a 2.5 px stroke, Lead · Design's suggestion) |
| Static cap (RL18) | yes | p95 0.194 over nine states (`static\`); the areas over 0.20 are live digits overlapping across states |
| One rev device in the dial's form (golden rule) | yes | the yellow tick track (board v8.3), no bars beside the counter (D15) |
| RL4 stages | yes | stage 1 lights the track yellow, stage 3 amber with the sector dim red, shift all white-hot; `diff_03a_stage1_03b_stage2`, `diff_03b_stage2_03_build_up`, `diff_03_build_up_04_shift`; `..\stages_v10.png` |
| S5 shift never darker than the build-up | yes | at the shift the build-up ticks go white-hot (#FFF3CF) and the sector is red #FF3B4E with an ink core #FFE2E5 (the core lifts toward ink, spec S5) |
| RL4/RL12 limiter distinct from shift in a still | yes | on: long white-hot sector ticks plus a white-hot arc inside them; off: red-dark; shift: red/ink. `..\sector_v10.png` (2x) |
| RL13 strobe ≤ 42 px | yes | 05→05b changed box 41x25 (`diff_05_limiter_05b_limiter_off`) |
| RL20 gear cue | yes | yellow bar under the gear at shift and on the limiter |
| Departures logged | yes | RESEARCH.md 12.1, D11–D17 (repo and D: copies identical) |
| Real vs board | sheet | `..\real_vs_board_v10.png`: ref 02 (evo), TJX photo 12, board 02 |
