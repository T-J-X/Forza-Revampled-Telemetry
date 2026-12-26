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

## Recovered branch checkpoint (historical, not an active ruling)

The current task and Lead · Design rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; old pending questions or instructions are not reinstated, and no visual acceptance is implied.

### Recovered section 1

````markdown
## State on 2026-12-22

- **Resting since 11:10 UTC** (BRIEFING section 1: eight dashes are at work, and this one is not among them). Lead · Efficiency rings when a place is free. One look test may still run by itself on the local lane; it needs nobody.
- **When rung, first:** `git fetch`, merge `origin/main` once, take main's `AGENTS.md`, `SKILLS.md` and `TASK.md` of this folder (7ac3db52 or later) and add the points below to its "State". Read `clusters\AGENTS.md` once.
- **Decided by Lead · Design, 2026-12-22 12:35 UTC** (these win over older pages):
  - The endings are synapses: our branch ends in a thin tip with a small cup, and another cell's bulb sits over it. Put a real photo of one beside it in the R0; if the photo shows it otherwise, the photo wins. So `grow.py` loses its buds, and the skin gets sixteen cups and sixteen separate bulbs.
  - No drops on the upshift. No clutch gap, no 2 px lean, no start-up show.
  - Rule F: the shift colour never comes from the car's brand; keep the family's shift colour.
- **TJX said yes in this chat** (11:17 UTC) to downloading asset-forge.exe, preview-export.exe and visual-review.exe that GitHub builds from this branch into `C:\fh6-targets\dash-neural-cyber-synapse-914124\gh`, now and after later pushes.
- **Next: board r7 to R0**, in this order. Sources: `D:\FH6\dashes\neural_cyber_synapse\boards\r7_src\`.
  1. **Look test 3** (ticket "glass cell plates for board r7", local lane): the reshaped cell at 2x (unlit and its light passes), the crown lit and unlit at 3x in three milk densities, the body at 3x, and one ending both ways at 6x. The whole cell still wears the old buds; it decides the glass, the body and the light, not the endings. If the ticket ran out, queue the same `look3.sh` again. Its files are `cell9.json`, `cell9_v06.npz` and `look3_final.py`.
  2. **Judge it** against the film bar (`D:\FH6\shared\references\film-bar_2026-12-21\`), the GFP and Golgi cells and the Blaschka photos: does a blind viewer say "nerve cell", does the light fill the fibres, does the body read as real glass? Pick one milk density and set it in `scene.py`.
  3. **Change the draft code** (`code\`), before the board is drawn with it: the climbing light stays at 0.50 or less at idle and in cruise and is full only from the shift zone on (RL18, 2026-12-22); one stroke per pair of sister branches, so a fork is never lit twice; after an upshift the branches the light has left dip to 0.55 and are back in 100 ms; each ending glows 20 px down its own branch; the shift colour follows rule F; MPH cap 42 px in every layout. Make `tree.rs` and `plates.rs` again (`gen_tree.py`, `gen_plates.py`).
  4. **Draw the seven states** with `board_r7.py` (it runs the dash's own draw code) and the limiter's difference sheet; `fit7.py` for the GT-R and the Subaru; glance check at 960 x 540.
  5. **One R0 request** to Lead · Design: the seven states, top gear without a shift cue, the strobe's box in px, the 1200 x 540 box in both cars, a thumbnail beside EvaBioSync, SolarisWarpCore and ArcLadderCascade, the housing, a photo of a real synapse beside our ending, and the one open question (whether the lit threads round the gear are its steady cue at the shift). Penpot after the yes.
- **After R0** (all of it is drafted and formatted in `boards\r7_src\`, none of it compiled yet):
  - the recipe: `port\new\neural_cyber_synapse.rs` and `port\new\neural_cyber_synapse\cell.rs` replace the bouton, soma and vesicle sprites and render the masters at 3x with three light keys; then Asset check, stage 4;
  - the dash: `code\mod.rs`, `tree.rs` and `plates.rs` (make `plates.rs` again from the final plates with `gen_plates.py`). It strobes on `sig.on_limiter` and holds the rest on `sig.limiter_held`, so it needs PR 183 on `main`; no gear pulse.
- **GitHub's checks on 83d0cc08** (run 51012693955): lint, every build and all tests pass except two known ones: this dash's row in `docs/TELEMETRY_USAGE_MATRIX.md` (update it with the r7 code) and the sprite cap test in asset-forge (those sprites go away with r7).
- **Asset check, 06:35 (re-grade the unlit bulb and the soma):** both parts are replaced by r7's plates, so there is nothing to re-grade.
- **Blender runs on the card only** (Tools · Blender, 09:17), look tests included.

## State on 2026-12-16

- **Code, first build (14:4x, WIP pushed):** `mod.rs` replaces the scaffold; `tree.rs` ports the r6 generator (seed 370037; trunk 13.008 px, 37 spines, as the board); 12 lib tests pass. The recipe writes the runtime haze (`neuropil_haze_1440x560.png`) from the passed master on the CPU (`--only neuropil_haze_1440`, no GPU lock).
- **Paused for Bugatti (Project Lead, 14:4x):** the release preview-export run on the build lane was stopped and its slot released; clippy had failed (see 2026-12-22). **Re-run after Bugatti posts MERGED or after the 12-22 reset:** (1) build lane: `cargo fmt --all`, clippy `-D warnings` on fh6-clusters and asset-forge, release asset-forge and preview-export; (2) no lock: `asset-forge --masters neural_cyber_synapse build --set neural_cyber_synapse --only neuropil_haze_1440`, then restore the shared ledgers; (3) local lane: `preview-export --cluster NeuralCyberSynapse`, then DIRECTION CHECK.
- Thread: "Build NeuralCyberSynapse dash" (one chat per dash), branch `claude/dash-neural-cyber-synapse-914124`; reports to orch-sci-fi by mailbox row.
- Board: r5 passed Lead · Design's re-gates; r6 (the non-mirrored Rall tree, RESEARCH §11.9) drawn offline and sent for a re-check; Penpot gets r6 after the yes.
- Assets: recipe written (ComfyUI neuropil candidates; Blender bouton off/on, soma shell, vesicle); jobs queued on the local card. No dash code until the plates pass Tools · Asset check and Lead · Design's 1:1 look check.

- Plates r2 (2026-12-16 13:11): r1 rejected at my own 1:1 vet; r2 sprites at 8139f7fc, neuropil haze_a picked (master only). Waiting on Tools · Asset check (INBOX row), then Lead · Design stage 4. No dash code until both pass.

## State on 2026-12-01
````
