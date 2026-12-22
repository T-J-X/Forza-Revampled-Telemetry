# HakosukaS20: task

## Now

- Stage: board. r5 passed R0 on 2026-12-16. Round r6 comes before new plates, because it changes the scale, the pointers, the counter windows, the small gauges and the edge round the face.
- On the branch, not on `main`: the recipe and Blender parts for board r5 (`3e1a737a`, 2026-12-16 16:30 UTC). The dash itself is not written: `mod.rs` is the scaffold on the branch and on `main` (`9cdcf267`).
- Not committed: 18 files in the worktree `dash-hakosuka-s20-b617af`, the parts rendered again with the curved throat (2026-12-16 17:57 UTC).
- Lead · Design passed board r5 (R0, 2026-12-16 10:52, with Blender as the next step) and sent back the v3 parts before it (10:40: the cowls read as flat discs). Asset check has no row for the r5 parts.
- On 2026-12-21 branch, posts and mailbox held nothing newer than 2026-12-16. Two mailbox rows are open: orch-retro's RAM limit, and since 2026-12-22 Lead · Design's answer that the second hand does not return.
- Needs: Penpot and a review, then the 3070, then a build slot, WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 from `3e1a737a`. The old ones are in `D:\FH6\dashes\hakosuka_s20\archive\pages_2026-12-21\`.

## Next action

Commit the 18 files with explicit paths. Then copy `gen_r5.js.txt` into a folder `r6` beside r5 and redraw the two large dials from the table in item 1: ticks through the band, numerals by their nearest edge, the car's pointer with its tail, both counter wells, the black cone. Proof: one sheet at one scale with `ref_20`, `ref_13`, r5 and r6, where at 4x no numeral of r6 touches a tick, the band or the edge.

## Left, in order

### 1. Board r6, with everything in one R0
Lane: Penpot, a review

Measured on 2026-12-21: the print and the pointer on `ref_20`, the face edge on `ref_21`, the windows on `ref_13`. T is the radius where the ticks end. r5 is read from its generator.

| Part | On the car | At T = 115 px | r5 |
|---|---|---|---|
| Ticks end | 0.67 of the face radius | 115 | 133 |
| Long and short ticks start | 0.79 T, 0.86 T | 91, 99 | 115, 123 |
| Coloured band | 0.90 to 1.00 T, the ticks run through it | 104 to 115 | 98 to 115, ticks outside it |
| Numeral, nearest edge | 1.07 to 1.08 T | 124 | none: all centred on 150 |
| Numeral height | 0.205 T | 24 | 33 and 30 |
| Pointer: tip, tail, width | 0.91, 0.29, 0.047 T | 105, 34, 5 | 135, 18, 5 |
| Hub collar, across | 0.30 T | 34 | 39 |
| Face screws: from the pivot, across | 0.51, 0.12 T | 59, 14 | 88, 8 |
| Trip window, centre over the pivot | 0.86 x 0.29 T, 0.35 T | 99 x 33, 40 | missing |
| Odometer window, centre under it | 0.89 x 0.33 T, 0.40 T | 102 x 38, 46 | 134 x 43, 70 |

Print size: 200 is 1.76 times as wide as it is high and must end inside r 168. That allows 25 px at T 115, 28 at T 110 and 31 at T 105. Take the largest T whose print passes 2.5:1 at the glance. The band may stay 16 px wide, because it is the limiter.

In the same round:
- the cone, 34 px taken from the throat, with the lit zone's colour on it (both in AGENTS.md);
- the small gauges as on `ref_21`: numerals outside the ticks, no hub, the label printed on a raised plate;
- the change from yellow to red at 195 km/h, and the mph face TJX drives with. Proposal: 0 to 160 in steps of 20 on the same sweep, yellow from 62, red from 121;
- the Porsche logo or the name TJX (RESEARCH.md proposes 110 x 70 at (1920, 1985)), missing on r5;
- the compact 1200 x 540 layout, the housing in the wheel delete, and r5 and r6 on the Penpot page;
- the four states, with shift, limiter, strobe off and the dark half of the strobe, as on r5.

Done when: Lead · Design passes r6 with, at 4x, no numeral on a tick, the band or the edge; all printed zones at 2.5:1 or more; the logo or name readable at 1:1; and an answer to each open question below that names r6.
- Done: no

### 2. All parts in one Blender round
Lane: the 3070
Every row of the Blender plan, after its four changes. The still parts as one assembly; the pointers in 8 light renders; the drum with 12 faces; the counter wheels. The next queue slot then settles light, grain, depth and the moving parts at once.
Done when: the speedometer beside `ref_13` and a film still has no part that reads flatter; every static highlight stays at 0.35 or less with p95 at 0.20 or less on both keys; every moving part turns round its pivot without a wobble; and each part has a master and a runtime file.
- Done: no

### 3. Asset check, then Lead · Design stage 4
Lane: a review
One row for all parts, with the answers to FG1 to FG12 and the FG1 sheet.
Done when: the row in `D:\FH6\orchestrators\asset-check\INBOX.md` has a PASS and Lead · Design passes the composed parts.
- Done: no

### 4. First build
Lane: a build slot, the 3070
Done when: the dash draws r6 from live signals, `cargo test -p fh6-clusters hakosuka_s20` and `dash_gates` pass, and the direction check is in `HANDOVER.md`.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the flash audit over at least 21 held frames finds only the jewel; the zone stays dark on a car with no shift cue; the blind read passes; the live bench is in budget active, parked and dimmed; and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED HakosukaS20` is posted.
- Done: no

## While you wait

- Write `scale.rs` without a `Painter`: rpm and speed to angle, numerals by their nearest edge, the zone from the live shift point. Test a car that shifts at 6,000 rpm, one at 12,000, an EV with no shift cue, and 0 and 240 km/h on their ticks.
- Write `counter.rs`: the yellow wheel from the distance, every other wheel by carry. Test 099.9 to 100.0, a jump in distance and a pause, at 60, 120 and 144 Hz.
- Bring in the drum of PaganiHorologerie and the needle of `porsche_analog/readout.rs` with their tests (SKILLS.md, "Reuse").
- Write the recipe's new scene: hood, cone, wells, hub, screws, zone light, and the PVC at tile 890. Compile it later, with the first build slot.
- Correct RESEARCH.md 11.1: the trip has four wheels, not five; the windows have no frame; the face is plastic sheet; a cone runs round it. List the 0.6 s of TEMP and FUEL under its gaps. Add its missing section "Housing in the wheel delete", and put the fields of the small gauges and the counters into this dash's row of the telemetry matrix.
- Build the FG1 sheet with a free place for our render: `ref_13`, `ref_21` and the film's `07-gear-train-wheels.png` at one scale.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May r6 go before Blender? The verdict on r5 sent it to Blender first. Proposal: r6 first, because it changes every part inside the hood, so parts made to r5 would be rendered, checked and passed twice | Lead · Design, with the first r6 sheet | 2026-12-21 |
| Does the chrome ring stay at the face? `ref_13`, `ref_14` and `ref_21` show a glossy black cone there and no closed bright line. Proposal: the cone at the face, the ring at its outer edge | Lead · Design, with r6 | 2026-12-21 |
| What shows above 240 km/h, where the car's scale ends and many cars go on? Proposal: the same face with doubled figures, chosen at a car change, never under way | Lead · Design, with r6 | 2026-12-21 |
| The compact layout wants the speed 36 px high, and this dash has no speed figure (ruled 2026-12-09). The needle alone, or one small figure in the gear bay in that layout only? | Lead · Design, with r6 | 2026-12-21 |
| BEAM and CHG have no packet field. Do they stay as dark lenses? BRAKE can follow `handbrake` | Lead · Design, with r6 | 2026-12-21 |
| Which small dial is AMP and which is OIL on the car? `ref_21` has OIL in the lower one, which fits r5 | research: a photo of a GT-R | not recorded |
