# Lead · Design R0: Gt7ModularTripod board r3 (2026-12-16)
Request: D:\FH6\orchestrators\reviewers\requests\20261215-2343_Gt7ModularTripod_board_r3.md. Findings and yes/no only.

**Verdict: HOLD on one item, RL13 (the limiter strobe). Everything else is yes. Redraw 04L/04Loff only, in both views, then re-check from the diff.**

- **RL13, limiter strobe: no.** The diff of 04L against 04Loff, measured here, shows the **whole ~100-lens strip** (about 19 px tall, about 600 px long) strobing **saturated red**: 7,113 red px on the on-phase. That is the pattern held on T50 v4 and Gt3 v9.0 and ruled out for Pagani: the strobe must be ≤42 px on its longest side, with no saturated red on the on-phase. Fix, as the house pattern (Pagani (c), T50 v4.1, Gt3 v10.1): on the limiter the strip holds **steady red, full**; only the last ≤42 px at its right (limiter) end strobes, **white-hot on** (e.g. #FFE8EC), dark off, behind a 1-lens black gap; the limiter mark stays lit. Draw 04L/04Loff again, post the on/off diff (changed box, red px on the on-phase, white px), and the cockpit and hood frames.
- RL4, four states per view: yes. Shift (white-hot) against limiter-on (red strip) differs in 56,704 px, and against limiter-off in 58,946 px. With the fix, the limiter is a full red strip plus a white tip, so late build-up (red, part-filled, no gear+1 box, limiter mark dark) still reads apart from it.
- RL19, shift against limiter by more than hue: yes. Steady white strip and gear+1 box, against a red strip with a strobing tip and the limiter mark.
- Static cap: yes. The board's static check is p95 0.024 cockpit, 0.029 hood. The six areas over 0.2 are the gear "4" and the speedo fill, both live, held the same only because the demo sequence keeps 4th gear. Probes on the pod, glass and strip are ≤0.072.
- Rank order: yes. Gear 13–14.5:1 first, then speed and strip; labels go first in the squint.
- Hood daylight legibility: yes. Over #B9BDC2: gear 14.4:1, speed 6.1:1, kW 5.6:1; strip 3.3:1 and tach fill 3.5:1 pass as graphics (≥3:1).
- §7 line: yes. The tick strip is the one cue and starts where the red arc starts; the LIM and SHIFT lamps and the dot are gone. The red zone is live from shift_rpm to the limiter and never sits at a numeral (RL15); there is no red at rest (RL18).
- TV5, departures from GT7: accepted and logged. Shift is white-hot steady, not GT7's red alert; the strobe moves to the limiter; SHIFT red is lifted to #FF5068. The law needs shift steady and brightest, and the limiter is the only strobe.
- Empty suggested-gear box at rest: keep it. It is GT7's fixed frame (R1) and sits under the static cap.
- "10" in Orbitron, text telltales: accepted for now; the gear font is judged at the font step.
- TV3, hardware gap: the plate hold stands. This board is the brief for the ComfyUI and Blender plates (step 5), which go through Tools · Asset check and my stage 4 before code.
- Carried to code: the flash audit over a limiter hold of ≥21 frames (RL13's own check), the 8-frame seeded blind set, and RL17 once the host flag exists (car-aware revs adds no_shift_cue/top_gear).

## r4 (2026-12-16): R0 PASS
- RL13: yes. Measured here, 04L against 04Loff: cockpit 801 px in a 34x25 box, hood 789 px in 35x24; 0 saturated red on the on-phase; white-hot tip (#FFE8EC, white core). The strip holds steady red, full, behind a 1-lens gap; the limiter mark and gear+1 box stay lit. Their flash loop: tallest 20 and 19 px, worst field 522 and 493 of 21,526 px², red 0.
- RL4: yes. Shift against limiter-on 71,242 px, against limiter-off 68,672 (hood 71,283 and 68,161). Late build-up (part-filled red, no gear+1 box, mark dark) still reads apart from the full red strip with its tip.
- Extra check, the changes made after r3 (smoked-glass dial faces, dim red base from shift to limiter): yes. The faces sit inside the static check (speedo area p95 0.107, tach area 0.010; pod probes ≤0.072). The dim red base shows only from build-up, so there is no red at rest (RL18). Both are the board's own intent and stay briefs for the plate.
- Carried to code, unchanged: the ≥21-frame limiter flash audit with the one-second count, the 8-frame seeded blind set, and RL17. The plate hold stands: Asset check, then my stage 4.
