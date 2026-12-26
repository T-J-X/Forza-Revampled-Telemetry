# KoenigseggGyro: task

## Now

- Stage: plates
- **Board v5 final is the board to build,** both parts with R0 by Lead · Design on 2026-12-22: v5b for the full layout (06:51 UTC, in place of v4; it is v5 with the recess open) and v5c for tight binnacles (08:26 UTC). The three changes of the second answer are in it: on the limiter the ring's lit cells at 0.50, the band's rim still, true black ground in the compact layout. It is on the Penpot page since 09:47 UTC. Answers and conditions: `D:\FH6\dashes\koenigsegg_gyro\boards\v5_review_orch-reviewers\FINDINGS.md` and `D:\FH6\dashes\koenigsegg_gyro\boards\v5c_review_orch-reviewers\FINDINGS.md`.
- Measured on board v5 at 960x540, over seven states: gear at least 11.4:1, speed 5.6:1, rpm 4.6:1, printed scale 3.0:1.
- **The recipe for v5b is on the branch** (`a5e34522`, 08:44 UTC): four sprites, the open recess, 8 px tows, the frame in black chrome. Two Blender look tests are posted, the newest at 09:17 UTC (`D:\FH6\dashes\koenigsegg_gyro\renders\look2_light_mix_D_vs_board_v5b.png`). The shapes are right and the G-meter reads as a real instrument; the crown is too grey, the carbon reads as sticks and the side reflections are too narrow. A third test waits in the local lane since 09:09 UTC. No plate of v5b has gone to Asset check.
- **The shared Face light setting is yours too:** BugattiTourbillon cannot merge without it (Project Lead, 07:14 UTC). It is on `claude/face-light`, draft PR 180. It goes to `main` in one push with PR 176 and PR 177; this chat makes that push, and only on the coordinator's word (mailbox, 08:36 UTC). Its head `d32c0f5b` (09:15 UTC) holds `claude/limiter-style`; the coordinator runs both PC checks on the final head.
- On the branch, not on `main` (which holds the scaffold): board v4 with its plate v1.5 and the first build, and since 08:44 UTC the recipe and the motion plan of v5b (`motion.rs`, `17022a6a`), which the drawing already uses on v4's geometry. Head `65e361e0` (2026-12-22 10:21 UTC) holds `main`, `claude/face-light`, `claude/limiter-hold`, the recipe changed after look 2 (the crown nearly level, rolled flanks, a raised weave) and `geom.rs`, board v5's geometry as a table with tests: the drawing moves onto it when the plate has passed.
- Measured on build 1 (board v4): GPU p99 0.473 ms of the 0.5. Its goldens matched twice at `9af1a329`; they must be written again.
- The frames and plates with the carbon on the hub (2026-12-16, in the worktree, not committed) are out of date: v5b has no carbon hub.
- Not run yet: the direction check, `dash_gates` on the head, the live bench. There is no `HANDOVER.md`.
- Needs: a build slot, the 3070 and Penpot side by side, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 and checked against `65e361e0` and board v5 final on 2026-12-22. The old ones are in `D:\FH6\dashes\koenigsegg_gyro\archive\pages_2026-12-21\`.

## Next action

Before the third look test starts (in the local lane since 09:09 UTC), let it show the frame in two metals: the recipe's black chrome and real chrome, `mat::polished(metal::CHROME)`, both in the same rest light. Lay them beside photos 02 and 03 and the film's black titanium still at the same size. One sheet then settles light and metal before any other light key is rendered.

## Left, in order

Items 1, 2 and 3 run side by side: they use different lanes.

### 1. The shared Face light setting
Lane: a build slot, WSL goldens
Written on its own branch, never on this dash's; it goes in with PR 176 and PR 177, on the coordinator's word. `AppConfig::face_light` (a bad value loads as Real) and one helper in `common/`: Real as passed, Dark at most 0.195, Dim the square root of Real x Dark. Live light never changes with it. The OSD row is orch-osd's.
Done when: the goldens and the motion sequence of every shipped dash are unchanged, the whole gate of rule 16 passes, and the branch is merged after `claude/limiter-style`.
- Done: no

### 2. One plate round: recess, frame, lip, ring, glass, G-meter
Lane: the 3070, a review
Every row of the Blender plan in one request, with the four things the recipe lacks: the frame's metal, the lit screen as an emitter, the light on the glass, and the G-meter ring in two halves.
Done when: one row in Asset check's inbox carries every master with its FG1 to FG12 answers and gets PASS; Lead · Design says yes beside photos 02 and 03 and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`; the light levels of [AGENTS.md](AGENTS.md) hold on all three keys; the dash's `ASSETS.md` rows are right.
- Done: no

### 3. The housing and the compact box, seen by Scrim & dash fit
Lane: a review
Both are made. In the 1200 x 540 box v5c has the gear at 168, the speed at 88 and nothing that is read under 42 px; the display stands there without its frame. `RESEARCH.md` on the branch has "Housing in the wheel delete" (section 11, `777e9960`): the full layout brings its own, the frame with its legs, the recess and the top of the airbag's ring, faded to black at the foot. No yes of Scrim & dash fit to either is on file.
Done when: Orchestrator · Scrim & dash fit says yes to the housing, with the frame at -4 and at +4 degrees in the picture, and to the compact box.
- Done: no

### 4. Merge `main` and port both boards
Lane: a build slot
Done when: the render matches the board, the leading rev cell fills in part, the drawn G-meter is a bar, the peaks start again on a new car, and the dash's tests and `dash_gates` pass on the head.
- Done: no

### 5. Direction check, with the tilt in the picture
Lane: the 3070, a review
Done when: every row of the freeze list for v5b has a yes, no or NOT ASSESSED with a crop; a render or a live capture shows the frame at -4 and at +4 degrees with the zone level; orch-hypercar has said yes to the look.
- Done: no

### 6. Verify
Lane: the 3070, a build slot, WSL goldens
Done when: the goldens match twice on WSL lavapipe; the held limiter passes the flash audit over 21 frames or more, one arrow head measured alone at no more than 42 px with the rim held still; the live bench is inside the budget active, parked and dimmed.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a build slot, a panel seat, a review
Done when: `HANDOVER.md` answers every closing line, the panel has run, each confirmed finding is fixed, and `MERGED KoenigseggGyro` is posted.
- Done: no

## While you wait

- **The movers.** `motion.rs` is on the branch since `17022a6a` with tilt, pendulum, cells, digits, peaks and trip. Add what it lacks: the frame's light less its tilt, the 3.7 px gap at -4, 0 and +4 degrees, and the band level at every step of a sweep. Check that each mover has its test at 60, 120 and 144 Hz.
- **What the recipe lacks.** Write the emitters, the plane for the light on the glass, the two halves of the G-meter ring and the needle's heads as parts with unit tests, so that they join the same render.
- **`RESEARCH.md`, what `777e9960` left open.** Section 11 has the measurements, the housing and the departures. Still to do: photo 02 turns by 56 degrees; R2, because on [Qt's page](https://www.qt.io/koenigsegg-built-with-qt) the words about the wheel's orientation seem to mean the pads on the spokes; the pivot, among the departures.
- **The freeze list for v5b,** a new file beside `FREEZE_b3.md`: each feature with its measured place and its tolerance.
- **The evidence sheets.** Cut the photo crop of every part in the Blender plan now, at the board's size, so that each render drops into its place (`visual-review sheet`, CPU only). The G-meter: photo 02 at 5x.
- **One row to the coordinator** for a review state that steers. Without it no render ever shows this dash's one signature move.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Variant B: a smaller screen, at its life size, whose frame turns up to 25 degrees, in place of 4 degrees? It does not block the build | TJX | 2026-12-16 |
| The new recipe makes the frame of black chrome (0.10). On photo 03 its flanks are as bright as the chrome ring in front of them. Real chrome, with the exposure lowered? | Lead · Design | 2026-12-22 |
| On the car the screen swings about the wheel's axis, 44 px sideways at 4 degrees. May ours keep turning about its own centre, so that the digits stand still? | Lead · Design | 2026-12-22 |
| May the tilt ease into its stop, `4 x tanh(steer / 40)`? Steering x 0.1 stands still from 31% of the lock | orch-hypercar | 2026-12-22 |
| The full layout brings its own housing, and its frame turns by up to 4 degrees; a housing does not turn. May it stand in the opening like that? The compact layout has no frame | Orchestrator · Scrim & dash fit | 2026-12-22 |
