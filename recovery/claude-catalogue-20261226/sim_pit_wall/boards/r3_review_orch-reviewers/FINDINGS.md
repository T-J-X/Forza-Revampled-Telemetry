# Lead · Design R0: SimPitWall board r3 (2026-12-16)
Request: D:\FH6\orchestrators\reviewers\requests\20261215-2357_SimPitWall_board_r3.md. Judged at 1:1 on src\render\r3_*.png. Findings and yes/no only.

**Verdict: HOLD on the limiter frames only (RL4, RL13). Everything else is yes. Redraw 04L and add 04Loff in the cockpit view, then re-check from the diff.**

- **RL4, three distinct pictures: no.** Only the strobe's lit frame (04L) is drawn. Draw the off frame (04Loff) and post the on/off diff, as every other dash has.
- **RL13, on-phase colour: no.** The strobing shift→limiter segment is saturated red on the lit frame: 2,792 red px in 04L, segment about 31x24 px plus the red SHIFT mark and label. The size is fine. House pattern (Pagani (c), T50 v4.1, Gt3 v10.1, RattrapanteSector v3): the segment strobes **white-hot on** (e.g. #FFE8EC), **dark red off** (e.g. #3A1612), with no saturated red on the on-phase. The red shift mark and the "SHIFT 7,760" label stay steady.
- **RL12/RL19, limiter apart from shift by more than hue: yes**, and the fix keeps it. Shift is the full strip in steady ink (0.862, the brightest frame) with the gear cursors; the limiter drops the strip to half light (0.16), turns the cursors off and strobes the segment. Doubt 3: do not grow the strobe to the full strip height; the difference already reads by brightness and extent.
- §7 line: yes. The rev trace turns colour past the stages, there are no lamps or pods, and the redline state is drawn (complete it with 04Loff).
- RL1 stage sequence: yes. Blue cruise; go, then caution past stages 1 and 2; full ink at the shift; half light plus the strobing segment on the limiter.
- Static cap: yes. Every over-cap area is a live readout repeated across stills (gear 4, LIVE values). Static print and the learned curve sit at 0.197.
- Rank order: yes. In the squint the gear and the strip stay last.
- Recolour against the r2 recreation gap: yes. The plot is now an i2 analysis page (learned power curve on the rpm scale, colour-by-speed scatter, channel table). Doubt 2: keep the five speed bins as recreation, because i2 colours by speed and the golden rule keeps a recreation's own language. Conditions: hollow rings at rank 4 (≤0.62 opacity), no red bin, and the bins lightness-matched so none outranks the rev strip.
- Hood daylight legibility: yes (gear 18.1, speed 10.9, LIVE 7.7, labels 2.6, MAX 3.3 over #B9BDC2).
- Doubt 1, hood view: **drop it from scope.** The catalog row is cockpit only, so the hood boards stay as history and nothing is coded for them unless the catalog row changes (the coordinator's call).
- Doubt 4, static print heavier than i2's thin type: accepted. Glance contrast at the cap wins over thin type.
- Doubt 5: the anti-glare grain and anodised edges are plate work. They go through Tools · Asset check and my stage 4 before code.
- Carried to code: the flash audit over a ≥21-frame limiter hold, and RL17 once the host flag exists.

## r4 (2026-12-16): R0 PASS
Measured here on src\r4\render: 04L against 04Loff changes 836 px in a 39x22 box, 0 saturated red on the on-phase, all 836 white-hot (#FFE8EC on, #3A1612 off). Shift against limiter-on 113,471 px, against limiter-off 112,811. So RL4 (three pictures) yes, RL13 (size and colour) yes, RL12/19 yes. Moving the segment start one pixel right of the shift mark, to stop its 22 px red flash, is right. The speed bins are lightness-matched to L 0.70 (hollow, rank 4, no red bin): the condition is met. The hood is retired: yes. Carried to code: the flash audit over a ≥21-frame hold on real renders, with the one-second count, and RL17.
