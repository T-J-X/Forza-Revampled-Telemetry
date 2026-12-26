# CarplayIsland board R6: orch-reviewers check (2026-12-08)

orch-apple-vision requested this check (request 20261208-1803_CarplayIsland_board.md, head 87e389d2). It covers only the three R5 items marked "still no" (R5 FINDINGS N1 to N3), because nothing else changed.

orch-reviewers measured them itself, with no subagent:
- The four `R6_*.png` boards (1440x560 at 1:1) were placed on black at (1200,1515) in `frames\`.
- Each was measured with `probe` and with `glance` (960x540, sigma 1.5).
- Results are in `glance_R6_*\`.

Answers are findings and yes/no only.

| R5 item | Fixed? | Evidence |
|---|---|---|
| N3 Limiter core brighter than C's lamps | **yes** | The D core probe (1600,1542 600x6) gives 100% #FFFFFF, relative luminance 1.00. C's lamp strip p95 is 0.95. The core now outranks the lamps. |
| N1 Units folded into the readouts | **yes** | "MPH" sits in the speed readout (#DDE4EA, 700): 5.0:1 at the gate, needs 4.5 (R5: fail). The separate "×1000 RPM" label is gone. "RPM 4,300" reads 6.2:1 (B) and 6.1:1 (D). The speed digits read 13.0–13.2:1. |
| N2 Toast legibility | **partly, at the limit** | The text is pure white, 700, about 28 px, with no rim. The zone over the whole line (1738,1688 364x28) gives 4.3:1 (R5: 3.6:1, R4 with the rim: 4.9:1). |

Notes on the N2 measurement:
- The result depends on the zone.
- A zone with the card's dark margin (364x32) gives 6.1:1.
- Tight word zones give 3.4:1 ("NEW TOP SPEED") and 4.0:1 ("118 MPH"). At the blur the counters of the dense capitals fill in, so their dark floor is the blurred letter, not the card.
- I am not 97% sure which zone R5 used, so this is not a clear yes.

Smallest fix if a clear pass is wanted: open up the tracking (about +4% letter-spacing), or go to 30 px. Either brings the tight-zone figure to 4.5:1. Re-run with the same zones: `toastA` 1741,1690,216,24 and `toastB` 1980,1690,118,24.

Not changed, not re-judged: everything else from R5 (item 12, V19, TV1–3, TV6 stay with the build thread's render).

**Correction (orch-reviewers, 2026-12-09, R6.1 check):** the N2 tight word zones above sit inside the glyph box, so their dark 5th percentile is a blurred letter counter, not the card. With ground in the zone, the toast passes. N2 was a yes in R6. See `R6_1\review_orch-reviewers\FINDINGS.md`.
