# PaganiHorologerie: task

## Now

- Stage: plates
- Board v4.0 passed R0 on 2026-12-22 at 07:30 UTC (Lead · Design, `D:\FH6\dashes\pagani_horologerie\boards\v4.0_review_orch-reviewers\FINDINGS.md`). Two things change on the way, without a new board: metal and collars become the light aluminium of A1, B1 and D1, and mph is the default in the review set and the goldens. orch-hypercar said yes at 07:35 with two details to build in: the gap before the speed's unit and the rounded ends of the brow.
- The R0 request did not name two parts that still differ from the same photos, the needle and the porthole, and it gave no squint figure for the needles. Light silver lowers their contrast further. The numbers are in [AGENTS.md](AGENTS.md), "Who you are".
- `cb8f1707` (2026-12-22 08:44 UTC) holds board v4.0 in the code and the recipe of plate v7, both as work in progress. A look test of that plate (ten small passes and the milling macro) waits in the local lane since 08:50 UTC. No final master is rendered. The shape preview of 09:23 UTC has the porthole's broad dark cover with its two screws, as on the car; it shows no wheel, no bar and no needle.
- On the branch, not on `main` (which holds the scaffold): the code, board v3.5 and plate v6.1 (`241bf232`, 2026-12-16 13:18 UTC).
- The head is `b1a1da69` (2026-12-22 09:17 UTC, on GitHub too): the brow's ends and the word pads from the photos, the row of the telemetry matrix and test fixes. `6e1ffd4d` of the same day holds the needle shadow of board v3.6 (`draw.rs`) and the recipe of plate v6.2, which plate v7 replaces.
- Passed on the old look: board v3 (R0) and the strobing tip by Lead · Design; the sprites, flutes and chapter ring by Asset check. Plate v6.1 is BACK from both (2026-12-16): the silver centre is an even grey disc.
- Hardware gate round 2 (`1023ebf6`): no, ten items. The handover lines, the squint measure and the goldens are still due. The older goldens, bench and workspace gate predate plate v6.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 and checked against the photos and board v4.0 on 2026-12-22. The old ones are in `D:\FH6\dashes\pagani_horologerie\archive\pages_2026-12-21\`.

## Next action

Send Lead · Design one sheet: the needle and the porthole of board v4.0 beside A2, C2 and E1 at one size, both redrawn as on the car, with the needles' squint figures over silver at 0.30. Both belong in the same Blender job as plate v7, whose look test already waits in the local lane, so the answer has to come before the full job.

## Left, in order

### 1. Needle, porthole, compact board and housing
Lane: Penpot, a review
R0 wants no new cockpit board, so this round holds only what is still missing. The needle and the porthole go first, because the plate waits for them; the 1200 x 540 compact board and the housing follow from the same numbers, in the light finish, while the plate renders. On v6.1 the needles tied with the screen figures at the squint: 3.4 against 3.2 at cruise and 2.9 to 3.0 against 3.05 in the drift.
Done when: Lead · Design has ruled on the needle and the porthole; the needles lead the figures at the squint in all four states; the compact board has R0, with the gear at least 168 and the speed at least 84 units high; `RESEARCH.md` has "Housing in the wheel delete" and Orchestrator · Scrim & dash fit says yes.
- Done: no

### 2. Plate v7 in the light finish with all its sprites, in one job
Lane: the 3070, a review
The ComfyUI macro comes first (`MILLING`, seed 34216: it holds no grooves, so it serves the upright lines as it stands), then Blender: the plate, its brow with the car's rounded ends, wheel, cap, cover, fork and hub. The levels of R0 and what read flat in v6.1 stand in the Blender plan ([SKILLS.md](SKILLS.md)). Send macro, plate and sprites to Asset check in one row.
Done when: beside A1, B1, D1 and the film stills at one size no part of the plate reads flatter; every median is inside R0's levels; Asset check says PASS on all of them (with the LIFTER fillet crop it could not assess on v6.1); Lead · Design says yes at stage 4. The four shared ledgers stay out of the commit.
- Done: no

### 3. The code, in one build
Lane: a build slot, the 3070
Port the passed board: the needle in two parts with its shadow, the porthole's layers, the lines round the gear, the live speed figure 16 px before its unit, the bars, the new scales with mph as the default, Face light and the housing, and what Lead · Design takes of the almond and the red print. The parts under "While you wait" are written by then.
Done when: the render matches the board in every state; the needle rests on the peak of the limiter's bounce, where it jumps with every bounce now, and the two hold tests pass here; in top gear the shift look stays off and the limiter still shows, with a unit test; the start-up takes 0.47 s each way.
- Done: no

### 4. Verify on one set of renders
Lane: the 3070, a build slot, WSL goldens
One `preview-export` of the head feeds every check: the squint, the flash audit, `static`, the photo sheet and a new blind read. On v6.1 the blind read (seed 2216) got the gear right on 14 of 14 frames.
Done when: the needles lead in all four states; the flash audit on `held_sequence` frames 45 to 71 finds only the tip's strobe; the blind read, `dash_gates`, the live bench and the workspace gate pass on the head; and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover and hardware gate round 3
Lane: a review
The ten items of gate round 2 are answered in the same file. The dimmed GPU line is written as NOT ASSESSED with its reason.
Done when: orch-hypercar's gate says yes on all twelve lines.
- Done: no

### 6. Panel and merge
Lane: a panel seat, a build slot, WSL goldens
Done when: orch-hypercar has run the six-lead panel, each confirmed finding is fixed or reported, no hardware gap is left open, and `MERGED PaganiHorologerie` is posted.
- Done: no

## While you wait

- **Photo numbers into `RESEARCH.md`:** a section "Measured on the photos, 2026-12-22" with the needle, the porthole, the almond, the lines and the brightness, each with its crop. Then measure what is still open: the collar's height on B1, and the stroke of the numerals on E1 at 5x.
- **The needle's hold:** port the hold of `porsche_analog/readout.rs` into `needles.rs`: under 200 rpm for 0.1 s, then 400 rpm/s. Write its two tests first.
- **`no_shift_cue`** in `stages.rs`, with the top-gear test.
- **The other movers:** the sweep at 600 degrees a second, the speed figure through `Hysteresis`, the 25 ms decay of the lines and the hub lamp that lands on 0. Test each at 60, 120 and 144 Hz.
- **The recipe of plate v7:** the light metals and the two knees of R0, `toothed_rim` with four spokes, cap, cover, the ring in two bands, the fork. Its unit tests count the teeth and the spokes; nothing renders yet.
- **The evidence:** the sheet for stage 4: A1, B1, D1 and film stills 02, 03 and 07 at one size, with a free place for plate v7; start from `D:\FH6\dashes\pagani_horologerie\review\film_compare_2026-12-22\board_v4.0_vs_car.png`. Then the ten gate answers in `HANDOVER.md`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The needle as a fork with a lit blade, and the porthole without bar, stone and gold seat, both as on the car? The R0 request did not name them, and the present parts passed before the daylight photos were found. | Lead · Design, before the plate job | 2026-12-22 |
| The car's red 7 and three heavy red ticks at rest, at 0.17, in place of the dim band that R0 passed? Since board v3.3 this print turns red only at the shift. | Lead · Design, at stage 4 | 2026-12-22 |
| Both almonds, cut blank? R0 passed the board without them, because the car's name on them would bake in a maker. | Lead · Design, before the plate job | 2026-12-22 |
| The screen in Outfit, close to the car's type, in place of Saira and Titillium? | Lead · Design, with the compact board | 2026-12-22 |
