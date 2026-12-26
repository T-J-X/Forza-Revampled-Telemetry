# BugattiTourbillon: task

## Now

- Stage: first build
- On the branch, not on `main`, at 2026-12-22 11:30 UTC: head `1efde71a`. It draws board v2.9c round 20 in code and also holds the retraced casting, openings and racks, the light fitted lamp by lamp to reference 02, the rev ring's heat under its tabs, the rev hand held on the limiter, 30 teeth in `train.rs`, the departures log and one hook for the Face light. GitHub's check is green on this head (run 51028360594: fmt, clippy, the dash tests, `dash_gates`); it does not run the goldens.
- In the chat's working copy at 11:15 UTC, not committed: most of item 1, with one hub wheel, 32 teeth on the centre wheels, 44 on the right ones, and their turns slowed to 0.297 and 0.2. The new frost had its first round at 11:22 (`P3_frost_old_new.png`); its pale dots still have to go.
- Board v2.9d has six states and a sheet of four badges, and has not been to R0. Newest in `D:\FH6\dashes\bugatti_tourbillon\renders\`: `P4_light_fit2_test.png` (the casting under its new light, still without prints, wheels and hands), `P1_new_metal_preview.png` (the board over it), `P4_ring_metals_test.png` (steel B1 goes into the plate) and `P4_gears_traced.png` (the wheels laid over reference 02).
- Lead · Design passed board v2.9c (R0), its code render (stage 4), the hand lengths and the Face light levels. Asset check passed plate round 20, and on 2026-12-22 took the PASS back for the sub-dial frost alone: asset-forge's seam step left shards in it.
- The hardware gate of 2026-12-16 said no on AHP3 (five measured gaps), AHP5 and AHP11. The hand lengths are settled since; items 1 to 3 hold the rest.
- First claim on every line, right behind the merge that is next (BRIEFING section 3): TJX made this dash the priority on 2026-12-16.
- Needs: the 3070, then Penpot, then a build slot.
- These pages were rewritten on 2026-12-21 from `ec65a6fa`, and the list below on 2026-12-22 after a check against references 02, 09 and 11. The old ones are in `D:\FH6\dashes\bugatti_tourbillon\archive\pages_2026-12-21\`.

## Next action

Finish the movement in the recipe and the new sub-dial frost (item 3), both before the next full render, so that one render settles items 1 to 3: no wheel at 3 o'clock, the hub's two wheels in mesh with those at 12 and 6, about 50 teeth on the right dial's wheels, flat-ended windows on both crosses, and the cover sprites ([SKILLS.md](SKILLS.md), "Cover sprites"). Then draw board v2.9d on that render.

## Left, in order

### 1. The movement, as the car has it
Lane: the 3070, Penpot.
Two side wheels in mesh with the hub's own, none at 3 o'clock; both crosses with flat-ended windows; cocks in the cross's steel, on the right dial too; the right dial's wheels with about 50 teeth; five arms, each one outline; the hub's collet and bore; the open part of the speed hand.
Done when: board v2.9d shows each of them beside references 02, 09 and 11 at one scale, and every traced part sits within 4 px of reference 02.
- Done: no

### 2. Openings, pods, badge slot and figures
Lane: Penpot.
Retraced and drawn already: the openings, the pod edges and the badge slot. Left to draw: 1001 at the end of the power scale, and the tyre icons, F, R and the lower 90 clear of the hands, which cover them at working temperature.
Done when: an overlay shows `LOWER_IN` and the pod tops within 4 px of reference 02 or explains the rest by the photo's perspective (the pod tops on reference 01 too), the Toyota badge and the Bugatti oval read at 1:1 and 3x (AHP11), CHARGE measures 2.5:1 or is dropped, and no print lies under a resting hand.
- Done: no

### 3. Metal and depth against the film
Lane: the 3070.
First the sub-dial frost: one plain SDXL job and the 4x upscale, without the seam step, its 1024 px base beside it (Project Lead, 2026-12-22). Then compare the plate with the film's aluminium still at the same size: gear depth, the arms' bevel, cover glass, deep walls in the openings, the ring's join between 0 and 4, the stones' second hue.
Done when: the frost shows the grain of its base at 1:1 (A12), and each of the six is changed on the board, or kept with its reason in `HISTORY.md`.
- Done: no

### 4. One R0 for the whole round
Lane: a review.
One row to Lead · Design with the sheets of items 1 to 3 and the open questions below. orch-hypercar walks AHP3, AHP5 and AHP11 again on the same sheets.
Done when: both say yes to board v2.9d.
- Done: no

### 5. Final plate and sprites
Lane: the 3070, a review.
One full-size render with all that R0 changed, and one row to Asset check with the FG1 to FG12 answers and the frost's 1024 px base.
Done when: the plate, the covers and every sprite have PASS on A1 to A12, and Lead · Design passes them at 1:1 (stage 4). No drawing code uses them before that.
- Done: no

### 6. Code
Lane: a build slot.
Two trains in `train.rs`, each side wheel with its own hand at -32/30, and the right dial's wheels at -38/50; both centre hands held to the data; the covers over the wheels; 1001.
Done when: the code draws board v2.9d, and GitHub's check (dash tests, `dash_gates`, clippy) is green on the pushed head.
- Done: no

### 7. The look check on the code render
Lane: a build slot, a review.
Done when: Lead · Design says yes, and the hands read at 4.5:1 against the cross at idle, cruise and shift (4.23, 4.65 and 4.49 on 2026-12-16).
- Done: no

### 8. Verify
Lane: a build slot, the 3070, WSL goldens.
Merge `main` first and read two shared things from it: the Face light setting (branch `claude/face-light`, PR 180) and `limiter_held` for the ring and the gear (branch `claude/limiter-hold`, PR 183).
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

- Write `train.rs` for the two trains and the right dial, with its tests: the mesh phase stays 0.5 over a full pull, touching wheels turn opposite ways, the blur starts before half a tooth.
- Hold both centre hands to the data after their spring, and let the ring and the gear read `limiter_held` (branch `claude/limiter-hold`). Tests: a climb, a limiter hold, the drop of an upshift, and revs that bounce 3, 5 and 8% at 8 Hz, which orch-hypercar's gate asks for.
- Trace the five arms as whole outlines from references 03 and 10, each round its own pivot, and write them into the recipe.
- Correct the record on the branch: 1001 in `RESEARCH.md` 11.2 and in F10 of `HANDOVER.md`; and in `RESEARCH.md` 11.w, that the real ring does show the revs in light, and that the right dial's wheels have about 50 teeth, not the 75 of the working copy (fits on references 02 and 11).
- Watch Bugatti's film on the cluster (episode 13; the channel is in `references\SOURCES.md`) frame by frame: which side wheel and which arm follow which hand. The answer closes the first open question.
- Prepare the evidence for AHP1 to AHP12: references 02, 09 and 11 beside the board at one scale and one exposure, and the eight blind-read frames.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which hand drives which side wheel and which long arm? Our reading: speed, the upper hand, has the deeper hub wheel and so the wheel at 6 o'clock and the left arm; the revs have the others. | the film, else Lead · Design at R0 | 2026-12-22 |
| Do the wheels turn at the car's ratios (-32/30, and -38/50 as computed) with blurred teeth, or slower, as in the working copy? At 0.297 the centre wheels still pass half a tooth in the review's upshift, so they need the blur either way. | Lead · Design at R0 | 2026-12-22 |
| Do the two long arms swing with their hands in this build, or stand still as on v2.9d? | Lead · Design at R0 | 2026-12-22 |
| Do the real ring's white line up to the hand and its lit figures join the heated ring? | Lead · Design at R0 | 2026-12-22 |
| Sub-dial faces: brushed in a sunray, as on references 04, 07 and 11, or plain, as ruled on 2026-12-16? | Lead · Design at R0 | 2026-12-22 |
