# Gt3RsApogee board v9.2: fixes for orch-supercar R0_v9_1 (8 gate items, reference items)

Generator `..\gen_v9.mjs` (copy `..\gen_v9_2.mjs`). Renders `..\<version>_<state>.png`, 4K, nine states each: 01 idle, 02 mid cruise, 03a stage 1 (6,800), 03b stage 2 (7,700), 03 build-up = stage 3 (8,350), 04 shift (8,760), 05 limiter on, 05b limiter off, 06 drift braking. Measured with `visual-review` (CPU); zones are computed from the generator's geometry (`glance_all.txt` every zone × state, `glance_min.txt` the lowest per zone).

| # | Item | Done | Evidence |
|---|---|---|---|
| 1 | Live text ≥ 4.5:1 at 960x540 | yes | lowest over all states: tyres 5.9 / 6.2 / 6.9 / 7.1, total g 5.7, lap 6.3 (idle now shows 0:00.0), fuel 7.7, power 7.0, gear 7.6 (std26) / 13.0 / 14.2, speed 8.3 / 9.5 / 10.5 |
| 2 | Static print ≥ 2.5:1 at glance | yes but one | labels 40–42 px bold: Fuel 2.6, G-Force 2.5, Power 2.8, Tyres 2.6, BRK 2.7, THR 2.6, kW 2.8; std26/my27 numerals 54/52 px: 3.4–8.1. **rs26 "2" on the mustard ring at idle 2.4:1** (departure D16 in RESEARCH.md: the ring is at the 0.20 cap; every other rs26 numeral 2.5–2.9, lit ring higher) |
| 3 | RL18 static | yes | p95 rs26 0.196, std26 0.194, my27 0.194 (`static_<v>\`). std26 ticks below 1,250 rpm stay print; the power arc draws nothing under 2 %; the std26 gear box is dim `#6E6220` at rest and yellow only at shift. The max 0.897/0.655 boxes are strokes shared by the live gear and lap digits across the nine states |
| 4 | std26 range | dropped | fuel shows once (outer left, "Fuel %"); power's 386 kW full scale is marked in the generator as the car's rated power, from the car database in code |
| 5 | 1:1 | fixed | std26 gear box (96x112) sits right of the speed inside the inner circle, clear of the numerals; BRK/THR sit between the arcs' ends (arcs 40–140° and 220–320°); rs26 ring is closed with 0–10 on it; the sweep starts at 1,250 rpm, after the "1"; my27 speed moved left, clear of the "10" |
| 6 | RL13 strobe ≤ 42 px | yes | the sector is one segment of the outer arc, 20 px wide: changed box 05→05b rs26 23x32, std26 23x31, my27 23x32 (`diff_<v>_05_05b`) |
| 7 | RL12 my27 shift by area | yes | the shift reads on the filled outer segment arc (same in all three); plus the gear bar |
| 8 | RL4 stages | yes | the shift-assist arc (ref 07): 14 segments ST1→shift, yellow to ST2 (7,421), amber to ST3 (8,119), orange to shift; the sector dim red from ST3, red at shift, white-hot / red-dark on the limiter. Frames 03a, 03b, 03 (`diff_<v>_03a_stage1_03b_stage2`, `..._03b_stage2_03_build_up`, `..._03_build_up_04_shift`); sheets `..\stages_<v>.png` |

## Reference items (RESEARCH.md section 11, repo and D: copies identical)

- Scale 0–10 with the red 9–10 wedge: **fixed** in all three (240°, 24° per 1,000).
- LIM / SHIFT: **fixed** to 9,000 / 8,730 (K4, REV-LIMITER-SPEC 5.2).
- rs26 ring: **closed** annulus; mustard at rest, lit yellow with the revs (D11, Lead · Design yes). Script: GT3 solid + RS outlined in Titillium (D12).
- std26 against ref 07: gear box right of the speed, GT3 RS script above it, segmented shift-assist arc outside the scale, yellow needle, red wedge: **done**; range line dropped (D14).
- my27: source is TJX's chat comparison photo, not on disk yet; labelled a **concept** until it is saved.
- Stale `versions_02.png` deleted.
