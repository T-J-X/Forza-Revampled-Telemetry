# AmgMbuxClassic: task

## Now

- Stage: plates. Board v3.5 passed R0 on 2026-12-22, full and compact: Lead · Design at 09:38 UTC, orch-supercar at 09:41 UTC. The ring and the landscape may render, and the code may follow the board.
- On the branch, not on `main`: build 1 (`eb863a2d`, 2026-12-16 13:52 UTC) to board v3.3, with plates v3 (`4724eab7`). 12 dash tests, 15 dash gates and clippy passed on it; GPU 0.19 to 0.27 ms. On top sits build 2 (`c3e05501`), work in progress that was never compiled, and since 2026-12-22 the merges of `origin/main`, the trip computer, Face light and the limiter hold. The head `4c7c4ea2` (09:49 UTC) adds the recipe of plates v4, `hands.rs` and `page.rs`; the two modules are not wired in and the dash crate does not build there. `main` has the scaffold.
- Back: the rims of both dials of plates v3 (Asset check, 2026-12-22 06:35 UTC). Lead · Design, 06:51: follow the car, one bright ring about 5 px wide. The rest of that set passed on 2026-12-16, but only the page edge may still serve v3.5.
- Drawing code may start before the plates pass stage 4 (Project Lead, 2026-12-22 10:07 UTC), but only light and print that touch no plate, with sizes and places from the board: needles, lines, marks, figures, red zone, small gauges. No look check, P6, goldens or panel before the plates pass.
- Owed in the code, from the two reviews of v3.5: the limiter's block in warm white (255, 244, 236), not pink; the 1 of the fuel gauge a step brighter; in the compact layout the digital speed 10 px further right, since from 200 mph its first digit comes within 2.8 px of the scale's 0.
- Built, not merged: the shared trip computer for the Trip page (`claude/trip-computer`, PR 178, `fc450c7d`, 2026-12-22 09:19 UTC). It goes to `main` ahead of this dash.
- Needs: the 3070, a review, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `c3e05501`. The old ones are in `D:\FH6\dashes\amg_mbux_classic\archive\pages_2026-12-21\`.

## Next action

Render plates v4 with the recipe of `4c7c4ea2`: take `asset-forge` from the branch's own GitHub run (`gh-check.sh --forge <folder>`), then run it on the local lane through `gpu-lock`. Look at two things first: the landscape (still dunes, brightest point 0.16, no clouds, no road) and one test crop of the ring beside photo 02 at one size. The crop proves the ring when it shows one line, about 5 px at the top and 1.5 px at the sides, and its brightest 10 degrees are at least 7 times its darkest. Then render the full set and file it in one row with Tools · Asset check.

## Left, in order

### 1. The points that board v3.5 leaves open
Lane: Penpot, a review
Three questions for Lead · Design, each with a 1:1 crop from the board's generator: see "Open questions". Beside them the logo zone with the name TJX, since the frames show only PORSCHE, and the lean of the numerals, 12 degrees on the board and 15 to 19 on photo 02. A no keeps the board as it passed. In the same seat bring the Penpot page up to v3.5: only v3.3 is recorded there.
Done when: each question has a yes or no, the logo zone reads at 1:1 with Porsche and with TJX, and the Penpot page holds v3.5.
- Done: no

### 2. The shared trip computer, on `main` ahead of this dash
Lane: WSL goldens
Built: `crates/fh6-core/src/trip.rs` with its tests on `claude/trip-computer` (`b68f4506`). It counts distance, driving time and peak power in the receive thread beside `ShiftLearner`, because the render loop skips the signals while the dash is hidden (coordinator, 2026-12-22 07:07 UTC). It goes to `main` with `claude/limiter-hold` (PR 183), one check and one push, right after Face light (PR 180): `D:\FH6\orchestrators\MERGE-ORDER.md`. Take PR 183 in only on the coordinator's word: Lead · Design still has to pass its before and after frames, and a golden that changes from it is not rewritten before that yes.
Done when: the rule 16 gate is green on its last head, it is on `main`, and its sha is in the coordinator's mailbox.
- Done: no

### 3. Plates v4, one render
Lane: the 3070, a review
The landscape from ComfyUI first, then the ring in Blender; the recipe composes the dial faces and the page's picture from the landscape. The kit draws needles and small gauges. The page's frame is rendered only if it stays (open questions). Quote the brightness answer in the Asset check row: their limit for the ring still reads 0.35 per key, and the passed board draws it at 0.68.
Done when: Asset check passes every plate, the ring with photo 02 beside it, and Lead · Design passes them at 1:1.
- Done: no

### 4. Build 2, compiled and to the board
Lane: a build slot, the 3070
Out: the trail page with its dead-reckoned path, the solid band, the afterglow, the halo, the S, the side arcs. In: board v3.5 with what "Now" says is owed, the Trip page on `Signals.trip` (merged into the branch), the limiter's block in the driver's three styles (PR 177), the needle's manners, Face light, the corrected telemetry matrix row. The compact layout has its yes as a drawing; the shared code has no interface for it yet (request on v3.5).
Done when: `cargo test -p fh6-clusters --lib amg_mbux_classic` and `dash_gates` pass, and `02_mid_cruise` beside board v3.5 differs only in logged points.
- Done: no

### 5. Direction check with a cold reviewer
Lane: a review
The first look at build 1 came before the freeze, so two lines are already no. Give the reviewer a packet with the logo masked and photos 01 and 04, and ask for the revs and the gear.
Done when: the reviewer names it as an AMG Classic, reads both figures right, and the answers are in `D:\FH6\dashes\amg_mbux_classic\review\direction_check\`.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the flash count over one full second passes on a 60-frame limiter hold, the blind read tells build-up, shift and limiter apart, the rev steps are tested on other cars, the live bench is inside the budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-supercar has run the panel, each confirmed finding is fixed or reported, `README.md` no longer calls the dash a scaffold, and `MERGED AmgMbuxClassic` is posted.
- Done: no

## While you wait

- Write the dial's sums in `geom.rs` with their tests: the sweep, ten lines to a numbered step for rev ends of 5,000, 9,000, 14,000 and 20,000, the fall of light behind the needle, both speed units, and the place of the limiter's block: on a scale to 20,000 the 250 rpm past the limiter are only 3 degrees.
- Wire `hands.rs` and `page.rs` into `mod.rs` and take the retired trail out, so that the dash crate builds again. It needs no plate.
- Clean up the deliberate changes in RESEARCH.md. The branch has the table for board v3.5 since `4c7c4ea2`; items 1, 3, 4 and 5 of the older list describe the 12-cell bar, the logo in the speedometer, the engine-data ladders with the PARK lamp, and Barlow. The panel reads that list first (orch-supercar, 2026-12-22).
- Bring section 11 of the research into [RESEARCH.md](RESEARCH.md) from commit `4f4b2bc7`, and add the measurements of 2026-12-22 on photos 02, 03 and 12. On photo 12 only the numbers within 17 degrees of the needle are lit; half the light is left at 23 degrees and none at 34.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The gear stands over "x1000/min", so a 4 reads as 4,000 rpm. May the unit go above the gear, where the car has it? | Lead · Design, with the ring plate | 2026-12-22, not asked yet |
| When may the speed scale change? We propose at a standstill or with the next car: changed at 220 mph, the needle jumps back 87 degrees | Lead · Design, with the ring plate | 2026-12-22, not asked yet |
| Does the page keep its closed frame? The car has none, and TJX's picture has one line over it and one under it | Lead · Design, before the landscape is final | 2026-12-22, not asked yet |
| Do tyre temperature and fuel arrive in free roam? | a check in the real game | 2026-12-16 |
