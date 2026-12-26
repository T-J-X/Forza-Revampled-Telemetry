# RattrapanteSector board v4: two words for orch-hypercar (Lead · Design, 2026-12-22 15:38 UTC)

Not an R0: that comes on v4.1. Asked in `..\v4_review_orch-hypercar\FINDINGS.md`, points 5 of the questions and 8 of the list.

## (a) The main hand rests on the limiter: yes

Terms, now also a dated note under RL13 in `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`:

- It rests at the highest point it reached on the limiter, only while `sig.limiter_held` is on and the throttle is above half.
- It lets go on the frame of a lift, of an upshift, or when the hold ends.
- The blue hand lies on it and rests with it. Gear and speed go on following.
- Test: the hand on the same place in every frame of the bounces of 3, 5 and 8% at 8 Hz, and gone on the first frame of a lift and of an upshift.

Why: the scale is opened tenfold past 12 o'clock, so a bounce of 3% would swing a bright hand 290 px eight times a second. That flickers a larger area than the strobe may (42 px), and no real needle can follow it.

## (b) The gold hand stays broad near its tip: yes

It goes on the list of departures with its reason: on photo 06 the broad place is near the hub, and here that part lies under the movement, so the lume stands beside the scale where the driver looks. The gold, the lume and the ridge stay those of photo 06.
