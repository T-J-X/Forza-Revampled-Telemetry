# SimInputTrace: task

The dash's chat keeps this page current. "Done" is `yes` or `no`, and only with the evidence in hand.

## Now (2026-12-22, 10:50 UTC)

- Stage: plates, with a small board round (r5.2) beside them. No visual code before the plates pass stage 4.
- Boards r5.1 and compact have the R0 pass (Lead · Design, 07:48 UTC, four yes). r5.2 changes only what moves on the chart; it went to Lead · Design at 10:48 UTC with five yes/no questions.
- Branch `claude/dash-sim-input-trace`, draft PR 186, holds the logic (`trace.rs`, `revs.rs`, `geom.rs`, `line.rs`, 57 tests) and the plate recipe.
- Shared code: PR 179 (`claude/keep-dash-over-view`) and PR 182 (`claude/review-run-up`, holds 179 and Face light's head; GitHub's run 51022421122 is green) go to `main` in one push, directly after the stack of PR 176, 177 and 180, and only on the Coordinator's word.
- In line on the 3070: the look test (8 ComfyUI pictures of the hard coat, then 7 Blender scenes with the best of them), and behind it a place for the full plate set, which leaves at once if it is not ready.
- Every ComfyUI tile made since 2026-11-27 carries leftover noise. The full set waits for the correction (`claude/tools-comfy-tile-join`) on `main`; the look test uses 1024 px pictures and may run.
- On `main`: the scaffold, its eight goldens, the prebuild kit and an empty recipe.

## Next action

When the look test has run: grade its pictures as the recipe does, look at them at 1:1 beside `ddu10_press.jpg`, put the best prompt and seed into `HARD_COAT`, and post the sheet (P3). Until then: carry r5.2 into `geom.rs` and `trace.rs`, with its tests.

## Left, in order

Items 1 to 3 can run side by side. Item 4 needs 1 and 3; item 5 needs 2 and 4.

### 1. Board r5.2: what moves
Lane: a review, Penpot
Sent 10:48 UTC: `D:\FH6\orchestrators\reviewers\requests\20261222-1048_SimInputTrace_board_r5.2.md`. In all three layouts: shading along the travel (limiter lane, trail braking), second lines still on the glass, shift marks 2 px wide at a lower level, a left turn up with its mark in the legend, no line or dot for a pedal that is up, the chart begins 6 px inside the glass, no dot pattern on the glass, pedal numbers at four readings a second, a shift number that fades before it meets `LIMIT`, and state 06: a flat upshift, then both pedals down at once.
Done when: Lead · Design has passed it. The other three are there: the count on moving frames (`RESEARCH.md` 12.3), 27 boards on Penpot, the P2 post.
- Done: no

### 2. The two shared changes
Lane: WSL goldens
When the Coordinator rings: merge the head in front, push, GitHub green, the whole golden suite twice on lavapipe with no golden rewritten, then the push to `main` on the Coordinator's word (both checks of `D:\FH6\orchestrators\MERGE-ORDER.md`).
Done when: both are on `main`, the row with the sha is in the Coordinator's mailbox, and WindshieldHud, TreadSeismograph and Lightpainter know how to opt in.
- Done: no

### 3. Plates and light sprites to the film's bar
Lane: the 3070, a review
First the macro: pick the prompt and seed from the test (`renders\2026-12-22_look-hard-coat\`), at 1:1 and 4x, and put them into `HARD_COAT`. Then a Blender look test at 3x: a stretch of rim, one lens, a piece of glass. If lip, ledge, land and wall cannot be counted, ask Lead · Design for a wider rim before the full render. Then merge the corrected tile step from `main`, build `asset-forge.exe`, and make all three layouts and their light sprites in one booking; one row to Tools · Asset check with FG1 to FG12, the 1024 px base picture beside the master at 1:1 (A12) and `ddu10_press.jpg` as the photo, and one stage 4 request.
Done when: Asset check passes the macro, the plates and the sprites, an unlit cap measures 0.20 or less, the flat metal's p95 lies clearly above its p5, and Lead · Design passes stage 4 at 1:1 beside `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`.
- Done: no

### 4. Draw it in code
Lane: the 3070
The trace first, measured before anything else is drawn: three whole polylines cost about 4.3 ms, so they go out in the pieces of `line.rs`. Then the rest of r5.2 over the plates, in the cockpit and on the hood, with the telemetry matrix row and the `DASH_SCENARIOS` entries in the same commit; the compact layout as soon as the kit has a way to ask for it. The dash returns `true` from `keeps_over_view_change` and 12 s from `history`, and gets its `housing::default_for` arm (a request to the Coordinator).
Done when: `bench-render` shows the traces inside the GPU budget at 4K, GitHub is green with `dash_gates`, the limiter-style test passes, and the first render lies beside r5.2 at 1:1, posted as P6.
- Done: no

### 5. Verify
Lane: the 3070, WSL goldens
One `preview-export` run gives the pictures for all of it: the flash audit on a moving chart (a limiter hold and a trail braking, both views), a seeded blind read, static parts over 7 states or more, top gear with `no_shift_cue`, a low-rev and a high-rev car, an EV, the hood over `#B9BDC2`. One live run then covers the bench and a change of camera in mid-corner; tell TJX first.
Done when: only the last lens strobes, the live bench is inside the budget when active, parked and dimmed, and the goldens match twice on lavapipe in WSL.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a panel seat
Done when: every closing line has its answer, IM1 to IM12 are answered in `HANDOVER.md`, each confirmed finding of the panel is fixed, and `MERGED SimInputTrace` is posted.
- Done: no

## While you wait

- `geom.rs` and `trace.rs` follow r5.2: the live end 6 px inside, left up (one sign, if Lead · Design says no), the second lines counted from the live end, the shift mark 2 px wide, the overlap's bracket, the pedal numbers' four readings a second. Two tests with it: marks 8 s apart stay 1000 px apart, and traces, marks and zones move the same distance in a frame at 60, 120 and 144 Hz.
- The telemetry matrix row (`accel`, `brake`, `steer`, position, timestamp) and the RL and FG lines that the board and the recipe already settle.
- The KPR inventory of `kit-and-prebuild-reuse-gate` for the handover.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| A left turn up, as irdashies draws it, or right up, as r5.1 had it? | Lead · Design, with r5.2 | 2026-12-22 |
| Do clutch, handbrake, slip and rumble read right in the game, is `steer` positive to the right, and does `accel` dip on a shift? Their marks stay out until then. | a check against the real game | 2026-11-28 |
