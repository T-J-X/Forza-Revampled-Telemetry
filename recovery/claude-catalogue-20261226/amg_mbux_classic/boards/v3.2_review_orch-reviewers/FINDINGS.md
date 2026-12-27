# AmgMbuxClassic v3.2: R0 (Lead · Design, 2026-12-15): HOLD
Board: `boards\v3_2\`, seven 3840x2160 states; the `0*_crop.png` files are cut 1:1 at 1200,1515. Request: `reviewers\requests\20261215-1320_AmgMbuxClassic_v3.2.md`. Previous HOLD: `boards\v3\review_orch-reviewers\FINDINGS.md`.
Method: measured on the full-resolution PNGs, in linear relative luminance. The sector is the ring r 161–175 around (2340,1790), 118.2°–126.0°, 270 px. Glance is 960x540 with a linear downsample and blur sigma 1.5, plus visual-review glance and static, and 3x zooms of the 1:1 crops.
Layout: the twin tube dials, the TRAIL/menu page, the side arcs, PRNDS and the AMG red are unchanged from v3. Keep them.

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule / RL1 | yes | The dot row is gone. The rev device is the tach's own band: a sector from shift_rpm to limiter_rpm on the sweep's 16 px track. |
| v3: sweep turns cream with a halo (§7) | yes (fixed) | The sweep is (214,218,226), Y 0.699, in all 7 states. Its radial profile matches in cruise, shift and limiter within 0.002. A constant soft glow (opacity 0.35, sigma 6, peak 0.064) remains in every state; it is not a state change, but drop it. |
| v3: RL4 shift and limiter distinct | yes at 1:1 (fixed) | Sector luminance by state: rest/cruise 0.0079, build-up 0.0895, shift 0.150, limiter on 0.826, limiter off 0.0030. OKLab ΔE: build-up→shift 0.096, shift→limiter on 0.428, limiter on↔off 0.791. On and off differ in 401 px only, a 26x29 box at 2469,1865. |
| §7 row (Redraw) | yes | The red in the shift frame runs from 117.9° to 125.8° (8,430–8,693 rpm, against shift 8,439 and limiter 8,700). The unlit maroon track (#2A1218, 0.0099) is red structure the AMG family allows. |
| RL4 stages | no (frames) | Stage 1 shows only in frame 07, and stage 2 is not drawn. Add both build-up frames. |
| RL12 shift readable at 960x540 | **no** | The sector is 23x16 px at 4K, 6x4 px at glance. At glance it measures build-up 0.059, shift 0.108, limiter on 0.551, limiter off 0.033. The red shift is darker than the sweep it ends (0.108 against 0.514), so it reads as a dark notch, like limiter off. The limiter on phase blends into the sweep (1.1:1). The gear bar is 80x6 px, 1.5 px tall at glance. |
| RL11 | yes | The shift (0.150) is brighter than the build-up (0.0895). **Ruling:** the limiter on phase may be brighter than the shift. RL11 compares the shift with the build-up, and the limiter strobe is the alarm (the same as Gt3RsApogee v8.3). |
| RL13 | yes (stills); rate NOT ASSESSED | Only the sector strobes (401 px, 26x29, about 0.5% of a 10° field). Red share is 0.36 on and 0.78 off, so there is no saturated red flash. No sequence was drawn, so the rate was not checked. |
| RL15 | yes on the board | No red is painted from a fixed numeral. The generator hard-codes 8439/8700, so the RL15 unit tests must cover other limiters at build. |
| RL18 static ≤ 0.20 | **no** | The cluster's static p95 is 0.147 and the tach area's 0.182. The baked bezel glint (r 203–214, −68° to −22°) is 0.304 p95, max 0.313, 1,852 px on each dial. **Ruling:** stages 1–2 dimly lighting the red sector before stage 3 is allowed, because my v3.1 fix asked for it. |
| RL20 | yes | The sweep wraps the gear. A steady #FFF3CF bar shows at the shift and through both limiter phases, with no strobe and no pulse. |
| Needle z-order | **no** | The sector and its black underlay are drawn over the needle. At the shift the needle turns black, then red, from r 158 to 172, and at the limiter the sector edge cuts across it. |
| Contrast | yes | Gear 14.7–15.1:1, speed 6.0–6.4:1, km 4.7–5.4:1, lap 6.5:1, PRNDS 6.9:1, selected menu row 4.6:1. Minor: the #74777D labels and numerals are 4.36–4.43:1; #787B82 or lighter clears 4.5:1. |

**HOLD. Fixes for v3.3:**
1. **RL12:** keep the sector's angle exact (RL15).
   - Thicken it radially across the tick zone, R−52 to R−14 (at least 38 px).
   - Light the shift brighter than the sweep: HOT #FF5A78 (about 0.30), not RED at 0.150.
   - Make the gear cue at least 20 px tall at 4K.
   - Rerun the glance check and a blind read; both must tell build-up, shift and limiter apart.
2. **Needle:** draw it over the sector.
3. **RL18:** bring the baked bezel glint to 0.20 or less, or make it live, on both dials.
4. **Frames:** draw the stage 1 and stage 2 build-up frames.
5. **Minor:** the #74777D labels to 4.5:1, and drop the constant sweep glow.

NOT ASSESSED: the flash audit and RL9/RL10/RL14 (no sequence), the blind read, the RL19 cvd views, RL15 across the car range, and parity with the real AMG GT 63 Classic. For the v3.3 R0, post a stills pair for each stage plus the cvd views.

## v3.3 re-check (2026-12-15): PASS
Evidence: v3_3 `sheet_sector.png`; my own `visual-review static` over 01, 02, 03a–c, 04 and 07; numpy diffs.
- **RL12: yes.**
  - The sector is a 38 px band across the tick zone. It steps dark red → red over stages 1–3, then HOT pink at the shift.
  - Gear cue: an 80x20 pill from the shift (12.6:1).
  - Stage 3 → shift changes 12,553 px.
- **RL4 / RL13: yes.**
  - Limiter on is white-hot, off is near black.
  - On/off changes 787 px, inside a 42x38 box. Red on the on phase: **0** px.
  - The sequence flash: 25 px tall, worst 10° field 753 / 21,526.
- **Needle over the sector: yes.** A keylined blade crosses the sector in every frame.
- **RL18 static: yes.** p95 0.093. The only over-cap areas are live digit strokes (142 px and 17 px).
- **Stage frames: yes.** 03a, 03b and 03c exist.
- **Minor: yes.** Labels 4.6:1, and no constant glow.

**Board R0: PASS.** Carried to code: the WCAG one-second count on a 60-frame limiter hold, and the blind read.
