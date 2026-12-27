# Lead · Design R0: SimInputTrace board r3 (2026-12-16)
Request: D:\FH6\orchestrators\reviewers\requests\20261216-0011_SimInputTrace_board_r3.md. Findings and yes/no only.

**Verdict: HOLD on one item, RL13 (strobe size). Everything else is yes. Redraw 04L/04Loff in both views, then re-check from the diff.**

- **RL13, strobe size: no.** From the 04L/04Loff diff (board caption excluded), all **16 lenses strobe as one 469x34 px strip** (15,302 px; hood similar, about 397 px long). It is under 42 px tall but far over 42 px on its longest side, the same miss as Gt7ModularTripod r3. On-phase red: 0, good. Fix, as the house pattern: on the limiter the 16 lenses hold **steady** (violet), the red zone and limiter mark stay lit, and only the **last ≤42 px** at the limiter end strobes, **white-hot on**, dark off, behind a one-lens gap. This answers doubt 4: neither the whole rule nor the whole lens section strobes.
- RL4, four states per view: yes. Shift against limiter-on 65,218 px, against limiter-off 65,274; both views drawn.
- RL19, shift against limiter by more than hue: yes. Shift is all 16 lenses white-hot steady (brightest, 0.72) with the caret into the gear; the limiter is steady violet lenses, the lit limiter mark, the hatch lane and, after the fix, the white-hot tip strobe.
- Static cap: yes. With live readouts masked the static p95 is 0.181 in both views; the unmasked peaks are the gear and the pinned throttle line, shared by the stills. The face is #000000.
- Rank order: yes. Gear 19.4:1 first, then the trace and lenses; labels and grid go first in the squint.
- Hood daylight legibility: yes (gear 19.2, speed 8.2, lenses 9.8, red zone 6.7, throttle 4.0 over #B9BDC2).
- §7 line: yes. The LED row is gone; the segmented bar is the trace panel's top rule, staged from shift_rpm; the redline state is drawn. RL1, RL5, RL11, RL15, RL18 and RL20 are yes as the request states and the frames show.
- Doubt 3, line weights (throttle 5 px, steer 3 px): accepted for the glance gate.
- Doubt 5, violet limiter lenses: accepted. It is the tokens' shift colour, the red zone already carries red, and with the fix the strobing tip is white-hot.
- Doubt 6, limiter-hit hatch lane: yes, label it. One short static label at the lane's start (e.g. "LIMIT"), at the static cap, since the cold reviewer could not read the lane.
- Doubt 2: check-C items (LOCK, SPIN, clutch, handbrake, kerb) stay undrawn until their offsets are verified against the real game.
- TV3, hardware gap: the plate hold stands. This board is the brief; the plate goes through Tools · Asset check and my stage 4 before code.
- Carried to code: the flash audit over a ≥21-frame limiter hold, the seeded blind sequence, and RL17 once the host flag exists.

## r4 (2026-12-16): R0 PASS, one condition
RL13: yes. Measured here, 04L against 04Loff: cockpit 652 px in a 26x26 box, hood 508 px in 22x24; 0 saturated red on the on-phase; white-hot tip (464 and 343 white px). The lenses hold steady violet. Condition: the new LIMIT label reads 1.7:1 at the gate, under the 2.5:1 static-print floor. At the same 0.181 level, make it heavier or larger (cap about 22 px bold, like the other labels) until it reads ≥2.5:1. It can be done in code; no new board is needed. Carried: the ≥21-frame flash audit, the seeded blind set, RL17.
