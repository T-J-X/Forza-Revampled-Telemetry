# Gt3RsApogee board v7: rev-limiter spec recheck, Lead · Design (orch-reviewers), 2026-12-09

Request: 20261209-1030_Gt3RsApogee_v7.md. Checked inline on the 3840x2160 frames 03, 04 and 05, plus 01 and 02 for static, using `glance` and `static` (folders glance2_*, static_0102).

| Line | Answer | Evidence |
|---|---|---|
| RL1: form carries the revs | yes | The pill row is gone, and the tach's tick arc carries every stage. |
| RL4: four distinct states | yes | The stages sheet shows three different pictures. Build-up: the arc is lit to the pointer and the red sliver shows past it. Shift: the arc, the apogee tab and the gear bar. Limiter: a white-hot strip and the gear glow. |
| RL11: shift is the brightest steady state | **no** | The mid-arc segment (zone 2040,1605 80x90) reads 0.401 in build-up and **0.302 at the shift**: the arc dims as the shift lands. It reads 0.640 on the limiter. |
| RL12: shift reads by shape or area | yes | The gear bar appears only at the shift: 6.6:1 at the glance gate (zone 1835,1836 180x26), against 2.1:1 in build-up. It is also a new shape, so it does not rely on hue. |
| RL15: red from the live shift_rpm to the limiter | yes | The red ticks sit from 8,439 to 8,700, only from stage 3. Idle and cruise show no red. The 9 and 10 bars are static grey. |
| RL18: static cap at idle and cruise | yes | In `static` over 01 and 02, the only flagged areas are the gear and speed digits (live strokes). |
| RL20: gear and revs as one instrument | yes, with a note | There is a steady cue at the gear on the shift. On the limiter the gear pulse is drawn, and there is no strobe beside the gear. **Note:** the gear bar goes out on the limiter (2.8:1). Because the limiter implies the shift (RL6), keep the bar lit, steady, through the limiter. |
| RL2: one instrument | board yes; unit test at build | The TRANSFER dot reaches its top mark on the same shift frame as the tach. The build must prove that both change on the same frame. |
| RL13: flash area | not assessed (board) | The strobe lights the whole lit arc from about 6.3 to 8.7. Audit the worst 10° field at the first render; if it is over 25%, strobe only the shift_rpm-to-limiter sector and the tab. |

## To pass
1. RL11: do not dim the arc at the shift. Keep the build-up level, or lift the core toward ink, so that the shift frame's arc is at least 0.401 in the same zone.
2. RL20 note: keep the gear bar lit through the limiter.

Everything else on v6 stands: the numerals under the static print rule, and sprites v3.1.

## v7.1 recheck (2026-12-09)
- **RL11: yes.** My v7 zone (2040,1605) held the "7" numeral, which is lit in build-up and grey at the shift, so its 0.401 against 0.302 measured the numeral, not the arc. Measured on the arc alone (`probe`):
  - The ticks below stage 3 (2045,1612 50x35) read p95 0.684 in all three frames.
  - The stage-3 ticks at the shift (2122,1718 35x35) read 0.81–0.87 in ink, against the 0.684 build-up yellow.
  - So the shift is not dimmer than the build-up anywhere on the arc. (Crops: arc_03_build_up.png and arc_04_shift.png.)
- **Gear bar on the limiter: yes.** 6.6:1 at the glance gate, as at the shift.
- **RL13: the strobe is limited to the 8,439–8,700 sector and the tab.** The flash audit is at the first render.
- **Board v7.1 passes the rev-limiter spec (RL1, RL4, RL11, RL12, RL15, RL18, RL20 yes).** RL2 and RL13 go to the build, as a unit test and a flash audit.
