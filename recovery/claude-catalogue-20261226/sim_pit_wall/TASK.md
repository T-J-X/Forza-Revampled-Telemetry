# SimPitWall: task

## Now

- Stage: plates
- Board r5b, the recorder hardware in the full and the compact layout, has the R0 pass (Lead · Design, 2026-12-22, 07:48 UTC; `D:\FH6\dashes\sim_pit_wall\boards\r5b_review_orch-reviewers\FINDINGS.md`). Next are the granite and the Blender plate, then stage 4.
- The same answer gave two rules for the code. A car with `no_shift_cue` still strobes its last piece (RL17). Pipe and curve keep their limiter look for 0.5 s after the last limiter frame, and an upshift ends it at once. The kit keeps that time for every dash (Lead · Design, 08:28 UTC; PR 183): read `sig.limiter_held`, write no timer.
- After the pass the chat took in orch-motorsport's points of 07:46 UTC: the landing has a frame of its own, `3-4 LANDED 5,180 · 86% PWR` (from now on with both powers, item 3); there is one peak figure; the rpm flag clears the red shift mark.
- Kept as the fallback: board r4 and the plates of round 3, both passed on 2026-12-16 (`9ce54c96`).
- Pushed on 2026-12-22 (PR 148, draft): the logic with its tests, the drawing of r5b and the recipe of its plate (`4e383a16`, 08:55 UTC), then the kit's limiter hold and the driver's limiter style (`3c6c97df`, 09:22), then a grip trace that stays on the paper as spaced dots and a practice lap for the review pictures (`ad7d1e40`, 10:04). GitHub's check of `3c6c97df` was red in one shared test only, which names other dashes. The head `ae7657ba` (10:07) has the correction, `1015367c`; no finished check of it was on record at 10:11.
- That drawing is ahead of its plates: the shared rules allow no visual code before they pass stage 4. Put no more work into it until they have.
- On `main`: the scaffold, its four goldens and the prebuild kit.
- Needs: the 3070, then a review, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 from `ad1b3951` (`claude/orch-motorsport-dc3a69`) and `9ce54c96`, and corrected on 2026-12-22. The old ones are in `D:\FH6\dashes\sim_pit_wall\archive\pages_2026-12-21\`.

## Next action

Queue the granite on the 3070: one ComfyUI job of the recipe's `GRANITE` (seed 650501) and one more seed. `asset-forge` comes from the branch's own GitHub run (`gh-check.sh --forge <folder>`), so it needs no build slot. At 09:29 UTC the dash had no ticket in the local lane. Look at both pictures at 4x and at 8 times the gain, and enter the better one in `D:\FH6\orchestrators\asset-check\INBOX.md`. Blender can start as soon as the stone has passed; "While you wait" fills the queue's time.

## Left, in order

### 1. The learning logic
Lane: none
GitHub runs its tests at every push. The six files hold the sectors and limit outline, trail, scatter, power bands, landing mark and the seven maxima, without a `Painter`. Still wrong or missing against Lead · Design's answers and the research (read at `ae7657ba`):
- the arm has a spring of its own and must take the light's value; the power pen eases with `POWER_TAU` under a top speed of full scale in 0.2 s (`POWER_TRAVEL_S`), and must move at one speed and stop dead;
- the learning gate knows a slipping clutch only by the car's speed (`MOVING_MS`, 3 m/s), not by the pedal.

No allocation after warm-up; all of it clears on a car change. Carry section 11 of the research over from `claude/orch-motorsport-dc3a69`.
Done when: the tests of `RESEARCH.md` section 4 pass ((0, 1) is sector 0, (1.2, 0) sector 6, (0, -1.1) sector 12, (-0.9, 0) sector 18), with one each for the crash wait, the 3.5 g limit, the car change and a bounce on the limiter, and one that the pen needs a third of a second for its full scale at 60, 120 and 144 Hz and never passes the value.
- Done: no

### 2. Realism: the recorder in metal
Lane: the 3070, a review
On the r3 plate the hardware is two black rectangles with a 2 px grey outline and no glass to see, and r5b is still flat vector. The granite comes first, then one Blender run for both layouts, the three keys and all sprites, so that Asset check and stage 4 each get one request.
The granite rim carries hold-down slots, so that it reads as a recorder's bed: at the size and pitch of photo 14 (`ref_14`: 20 to 23 px long, 81 px apart, on a bed 836 px wide), milled, with a fine chamfer and black inside. None under or beside a figure (Lead · Design, 2026-12-22, no. 92).
Done when: Asset check passes the granite and the plates, and Lead · Design passes stage 4 on a sheet beside `ref_14` and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`.
- Done: no

### 3. Draw the board in code, and check it on the same render
Lane: the 3070
The drawing is written (`4e383a16`): after stage 4 it takes the plates and their moving parts in, in both layouts. The dash's row in the telemetry matrix is written (`ad7d1e40`): keep it true. One run of the `preview-export` that GitHub built for that head gives the states and both sequences: use it for P6, for the glance test, and for the flash audit on a limiter hold of 21 frames or more with the pen in the picture. Then check the top gear with `no_shift_cue`, a car with a low redline and one with a high redline. Three answers go beyond r5b:
- The kit draws the scales as a recorder and i2 have them: half ticks 20 px and tenths 9 px; a tick at half and at full peak on the left cheek; i2's dots (`#4A4A4A`, 2 on, 2 off) on pixel centres; 70 px for one g; the curve's line 8 px, where r5b draws 6 (Lead · Design, 2026-12-22, no. 93).
- The bands a pull has raised stay lit behind the pen for 1.5 s, in the curve's own colour at no more than half the pen's light. This marks new ink and not revs, so RL10 does not cover it. Never in the shift colour (Lead · Design, 2026-12-22, no. 94).
- The landing tag gives the power left and the power found, `93→86% PWR`, and stands in the rail's black window. The plot stays free (Lead · Design, 2026-12-22, no. 95).

Done when: `dash_gates` passes; the render lies beside the board at 1:1, posted as P6; only the limiter piece strobes, at 10 Hz and inside 42 px with its spill, and no red flash is found; the shift and limiter stills differ at 960 x 540 and without colour.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Post `READY FOR GATE` in the dash's mailbox, as orch-motorsport asked.
Done when: every closing line is answered, each confirmed panel finding is fixed, and `MERGED SimPitWall` is posted.
- Done: no

## While you wait

- Put the answers of 2026-12-22 into r5b's generator and look at them at 1:1 beside `ref_14`, so that plate and code have their board: the slots (item 2) before the plate renders, the rest (item 3) before the code.
- Rewrite the power pen (one speed, dead stop) and the arm (the light's own value) in `motion.rs`, let the learning gate read the clutch, and write their tests.
- Lay out the FG1 sheet at one scale: film still 03, `ref_14` at the arm's head, at the pen and at the lower rail, and an empty place for our crop.
- Finish measuring `ref_14` for the plates: the width of the slots, the lips, the screws, and how far the shadows of arm and carriage reach. Known at 1:1: bed 836 px wide, arm 40, ruler tape 31, lower rail 29.
- Draft for `HANDOVER.md` the answers to RL1 to RL22 that the board settles.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do the tyre-slip and lap fields read right in the real game? Until then the tyre circles and the lap delta stay out. | a check against the real game | 2026-11-28 |
