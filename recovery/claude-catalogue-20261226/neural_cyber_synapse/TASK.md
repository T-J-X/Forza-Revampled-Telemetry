# NeuralCyberSynapse: task

## Now

- Stage: board
- Board r7 is in work today (2026-12-22): the whole cell as one skin of blown glass under an arched crown. Posted so far, in UTC: states 07:31, look tests 07:52 and 08:19, the fit in the GT-R and the Subaru 08:45, six new states and a close-up 09:08, the cell body with a thinner wall 09:32, the light climbing the crown 10:03, four driver colours 10:21. The full-size render (look test 3) waits for the 3070, place 9 at 10:32; it now makes the passes in three glasses, and one of them is picked. The board has not gone to R0.
- The recipe for the final plates and the new drawing code are drafted in `boards\r7_src\` (folders `port` and `code`), not compiled yet. They go into the branch after R0.
- Lead · Design has ruled on the strobe: one piece where the trunk enters the body, the sixteen endings steady (2026-12-22 07:40 UTC; mail, 09:33 UTC).
- Board r6 (08:36) and plates r2 (13:27) passed on 2026-12-16. Asset check took its pass on the cell body and the unlit ending back on 2026-12-22, 06:35 UTC. r7 replaces board and plates, so nothing is re-graded.
- Branch head `d946adc1` (2026-12-22 10:24 UTC), 2 commits behind `main`: r6 in code, research notes for r7 and the housing. By the chat's note, GitHub's check of `83d0cc08` passes lint, every build and all tests but two: this dash's row in the telemetry matrix, and the sprite cap test of asset-forge, which goes with the old sprites. No code render exists. `main` has the scaffold.
- Tools · Blender asks for every look test on the card, all variants in one hold, none on the CPU (mail, 09:17 UTC).
- BugattiTourbillon still goes first on the lanes and in reviews (2026-12-22, 05:48 UTC).
- Needs: the 3070 and a review for r7, then a build slot, WSL goldens and a panel seat.
- The tile step of asset-forge is mended on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first, then ComfyUI tiles and panoramas may run again. `haze_a`, although passed, has to be held against its 1024 px base at 1:1; if it is damaged it is made again.
- These pages were rewritten on 2026-12-21 from `9c68c201`. The old ones are in `D:\FH6\dashes\neural_cyber_synapse\archive\pages_2026-12-21\`.

## Next action

Look test 3 is waiting for the card. Put the shape right before its turn comes, so that it is rendered and judged once. In the folder `port` of `D:\FH6\dashes\neural_cyber_synapse\boards\r7_src\`: the fork lifts and the tips in `grow.py`, the neck in `body.py`, the light guide in `scene.py` (values in SKILLS.md, "Forks, trunk and light"), and the sixteen endings: another cell's bulb over a small cup on our thin tip, in place of the buds of `grow.py` (item 1). Skin it again, about six minutes on the CPU. Post the render beside the GFP and the Golgi cell with all three bodies at one width.

## Left, in order

Each gate is asked once, with everything in it. Item 3 can start while item 2 waits, except for the visual code.

### 1. Board r7: one R0 for all the eye can judge
Lane: the 3070, a review, Penpot
- The six pictures of 09:08 and the seventh, braking into a corner (`7_brake_corner` in `comp7.py`); top gear with no shift cue; the strobe's box printed as width by height.
- The gear's own steady cue at the shift (RL20). In the 09:08 pictures the numeral is the same in every state: ask whether the lit threads round it are the cue, or give it one.
- The same layout in the 1200 x 540 box on the GT-R and the Subaru (posted 08:45), so that no second layout follows. Three things fail there today: the lit part runs from y -290 to 228, so set it 31 px lower in the box or the crown is cut; MPH is 28 px high and must be 42; THR, BRK and STR are 22 px, so leave them out in a tight binnacle.
- A thumbnail beside EvaBioSync, SolarisWarpCore and ArcLadderCascade, and the housing for the no-wheel cockpit.
- The endings: another cell's bulb over a small cup on our thin tip. That is a synapse, and it is the dash's name. Put a real photo of one beside it in the request; if the photo shows it otherwise, the photo wins (Lead · Design, 2026-12-22, no. 232).
- No drops on an upshift, not even as sparks (Lead · Design, 2026-12-22, no. 233).
- No clutch gap, no 2 px lean and no start-up. The white lamp sits where the gap would open, a lean of 2 px is not seen, and the first climb of the light with the revs is the start-up (Lead · Design, 2026-12-22, no. 234).
- After the yes, the board goes into Penpot.

Done when: Lead · Design passes r7 in the cockpit and in the box, with the photo of a synapse beside the endings; a blind viewer tells the four dashes apart.
- Done: no

### 2. One render for every plate
Lane: the 3070, a review
`cell.rs` goes into the recipe, takes the place of the old sprites, and renders the rest plate in three keys and all light plates from the passed mesh (SKILLS.md, "Rest plate" and "Light plates"). Answer Asset check's 06:35 row with this set. The row carries FG1 to FG12 and the sheet with the two real cells and the film still.
Done when: Asset check passes A1 to A12 on every key, and Lead · Design passes the look at 1:1 beside `06-white-ceramic-G05692.png`.
- Done: no

### 3. Code for r7
Lane: a build slot
Merge `origin/main`. The new points in `tree.rs`; the plates; one strobe on `on_limiter`, the rest on `limiter_held`; no gear pulse; the twelve drops and the clutch gap taken out (item 1); the dip in the branches the light has left. Write the runtime haze with `--only neuropil_haze_1440` and restore the shared ledgers. The dash's row in the telemetry matrix names only rpm, max rpm, gear and speed: add throttle, brake, steer, lateral G and what else r7 reads.
Done when: the dash tests, `dash_gates`, clippy and `fmt` pass on the head.
- Done: no

### 4. First render: look, limiter, cars and cost in one job
Lane: the 3070, a review
One `preview-export` run: the review set, both sequences, top gear, a low-rev and a high-rev car, an electric one, parked and dimmed. Put it beside board r7 and the GFP cell at 1:1.
Done when: P6 is posted; the flash audit passes on a held limiter of 21 frames or more; the idle picture does not change; the GPU stays under 0.5 ms in every state; no fork lights up brighter than its branches; and Orchestrator · Sci-Fi says yes to the look.
- Done: no

### 5. Live bench and goldens
Lane: the 3070, WSL goldens
Tell TJX before the live bench.
Done when: the dash's own CPU is under 0.3 ms a frame, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a panel seat, a review, a build slot
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed, and `MERGED NeuralCyberSynapse` is posted.
- Done: no

## While you wait

- Write the tests for the new tree: each branch starts on its parent's last point, the 3/2 sum holds at every fork, no fork opens over 100 degrees, the trunk is at least 0.12 of the body's width.
- Write the front, the head, the dip after an upshift and the limiter picture as a type of their own with no `Painter`, and step them at 60, 120 and 144 Hz.
- Split the odd and the even branches of levels 2 to 5 in `scene.py`, `plates.py` and `cell.rs`, and carry the new shape over, so that item 2 starts the minute R0 is in.
- Make the sheet for FG1: our body and trunk, the GFP cell and the Golgi cell at one body width, and the film still, with trunk over body written under each.
- Add to [RESEARCH.md](RESEARCH.md): the measurements of the two photos, the sources named in AGENTS.md, the geometry of r7, and "Housing in the wheel delete".

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which real photo of a synapse stands beside the endings? `SOURCES.md` in `D:\FH6\dashes\neural_cyber_synapse\references\` lists none yet. If it shows an ending otherwise, the photo wins (no. 232) | the dash's chat finds it, before the R0 of r7 | 2026-12-22 |
