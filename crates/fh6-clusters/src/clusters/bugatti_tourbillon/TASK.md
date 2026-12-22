# BugattiTourbillon: task

## Now

- Stage: first build, on `claude/admiring-cray-fd889f` (PR 135). `origin/main` is merged in (2026-12-22).
- The final plate, round 23, and every sprite are rendered (2026-12-22, 14:18 UTC): the movement as the car has it, the two long arms as sprites, the turned rings lit by place, the small dials brushed in a sunray, no line across the bracket tabs. The code draws them, with the limiter hold, the top gear and the Face light from `main`.
- Board v2.9d stands on that plate: seven states and four badges. It has not been to R0.
- Lead · Design passed board v2.9c (R0), its code render (stage 4), the hand lengths and the Face light levels, and answered four questions on 2026-12-22 (`RESEARCH.md` 11.w). Asset check passed plate round 20 and took the PASS back for the sub-dial frost, which is gone.
- The hardware gate of 2026-12-16 said no on AHP3 (five measured gaps), AHP5 and AHP11. orch-hypercar laid plate round 22 beside photo 02 on 2026-12-22 and left three changes, all in round 23.
- First claim on every line, right behind the merge that is next (BRIEFING section 3): TJX made this dash the priority on 2026-12-16.

## Next action

One request to Lead · Design for board v2.9d (R0) and one row to Asset check for plate round 23, both with the printed pre-check, then `R1-READY` to orch-hypercar.

## Left, in order

### 1. The movement, as the car has it
Lane: the 3070, Penpot.
Two side wheels in mesh with the hub's own, none at 3 o'clock; both crosses with flat-ended windows; cocks in the cross's steel, on the right dial too; the right dial's wheels with 52 teeth; five arms, each one outline; the hub's collet and bore; the open part of the speed hand; the two long arms as sprites that swing with their hands and stand still at a steady speed (Lead · Design, 2026-12-22, no. 109).
Done when: board v2.9d shows each of them beside references 02, 09 and 11 at one scale, every traced part sits within 4 px of reference 02, and the two long arms are sprites.
- Done: built and drawn; the sheet is `D:\FH6\dashes\bugatti_tourbillon\review\v2.9d\movement_02_11_09_ours.png`. The reviews of items 4 and 5 say whether it holds.

### 2. Openings, pods, badge slot and figures
Lane: Penpot.
The openings and the pod edges retraced; the badge slot; 1001 at the end of the power scale; the tyre icons, F, R and the lower 90 clear of the hands; the white line on the rev ring from 0 up to the hand, at 0.50 at idle and cruise, with the passed figures at 0.75 and the others at 0.30 (Lead · Design, 2026-12-22, no. 110).
Done when: an overlay shows `LOWER_IN` and the pod tops within 4 px of reference 02 or explains the rest by the photo's perspective (the pod tops on reference 01 too), the Toyota badge and the Bugatti oval read at 1:1 and 3x (AHP11), CHARGE measures 2.5:1 or is dropped, the ring's line and figures measure the levels above, and no print lies under a resting hand.
- Done: built and drawn; the sheets are `openings_photo_plate23.png` in the same folder and `boards\v2.9d\badges\P1_badges_four_marks.png`. The reviews of items 4 and 5 say whether it holds.

### 3. Metal and depth against the film
Lane: the 3070.
First the sub-dial faces: brushed in a sunray, as references 04, 07 and 11 show. The ruling of 2026-12-16 for plain ones was wrong. The body is 0.05 or darker, with one soft pair of rays from the key light and the print as passed. The frosted grain goes. The brushing may be this dash's ComfyUI asset, as a 1024 px picture without the seam repaint (Lead · Design, 2026-12-22, no. 111).
Then compare the plate with the film's aluminium still at the same size: gear depth, the arms' bevel, cover glass, deep walls in the openings, the ring's join between 0 and 4, the stones' second hue.
Done when: the faces read as a brushed sunray beside references 04, 07 and 11, a brushing from ComfyUI shows the lines of its 1024 px picture at 1:1 (A12), and each of the six is changed on the board, or kept with its reason in `HISTORY.md`.
- Done: built and drawn; the reviews of items 4 and 5 say whether it holds

### 4. One R0 for the whole round
Lane: a review.
One row to Lead · Design with the sheets of items 1 to 3 and the open question below. orch-hypercar walks AHP3, AHP5 and AHP11 again on the same sheets.
Done when: both say yes to board v2.9d.
- Done: no

### 5. Final plate and sprites
Lane: the 3070, a review.
One full-size render with all that R0 changed, and one row to Asset check with the FG1 to FG12 answers and, if ComfyUI makes the brushing, its 1024 px picture.
Done when: the plate, the covers and every sprite have PASS on A1 to A12, and Lead · Design passes them at 1:1 (stage 4). No drawing code uses them before that.
- Done: no

### 6. Code
Lane: a build slot.
Two trains in `train.rs`, each side wheel with its own hand at -32/30, and the right dial's wheels at -39/52. Speed, the upper hand, has the deeper hub wheel and so the wheel at 6 o'clock and the left arm; the revs have the others. This is a reading, no photo proves it. What must hold is that each wheel turns in step with its hand and against the wheel it meshes with (Lead · Design, 2026-12-22, no. 108).
Then the two long arms on their hands (item 1); the ring's white line and figures (item 2); both centre hands held to the data; the covers over the wheels; 1001.
Done when: the code draws board v2.9d, and GitHub's check (dash tests, `dash_gates`, clippy) is green on the pushed head.
- Done: written, the dash's own 35 tests pass; GitHub's check of this head is open

### 7. The look check on the code render
Lane: a build slot, a review.
Done when: Lead · Design says yes, and the hands read at 4.5:1 against the cross at idle, cruise and shift (4.23, 4.65 and 4.49 on 2026-12-16).
- Done: no

### 8. Verify
Lane: a build slot, the 3070, WSL goldens.
`main` is merged; the dash reads its Face light and `limiter_held` for the ring, the line, the rubies and the gear.
Done when: the blind read passes on the code render, the flash audit passes on at least 21 held-limiter frames, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 9. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens.
Done when: every closing line is answered, orch-hypercar has run the six-lead panel, each confirmed finding is fixed, or reported if it is no gap in hardware or recreation, and `MERGED BugattiTourbillon` is posted.
- Done: no

### 10. Skins in the OSD, after the merge
Lane: the 3070, a review, a build slot.
Done when: each skin has its Asset check pass and the OSD's Skin row switches them live (with Orchestrator · OSD).
- Done: no

## While you wait

- Watch Bugatti's film on the cluster (episode 13; the channel is in `references\SOURCES.md`) frame by frame: does it bear out the reading of item 6, and what moves the sector, the lever and the short arm? These three stand still until the film shows it ([SKILLS.md](SKILLS.md), motion plan).
- Prepare the evidence for AHP1 to AHP12: references 02, 09 and 11 beside the board at one scale and one exposure, and the eight blind-read frames.
- Next round, not this one: the gear figure larger than the car's, or white with a red bar at the shift, to reach 7:1 at the glance size.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The EB monogram is cut in the movement, as on the car, while the window shows the logo of the car that is driven. Does it stay on another brand's car? | Lead · Design at R0 | 2026-12-22 |
| The car's gear letter is 15 px high, ours 19, and it reads at 5.5:1 white and 2.2:1 red at the glance size, not at 7:1. Does the real window's proportion win? | Lead · Design at R0 | 2026-12-22 |
