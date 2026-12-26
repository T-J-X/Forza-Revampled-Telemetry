# EvaBioSync: task

## Now

- Stage: board
- On the branch, not on `main`: the recipe for the cells, capsule, lamps and culture plates, with the settings for render 2 (`603302e8`, 2026-12-16 14:06 UTC). No dash code: `mod.rs` is the scaffold on the branch and on `main`.
- Board r3 passed with Lead · Design's chat on 2026-12-09. No plate has passed: render 1 failed the chat's own check on 2026-12-16 (pebbles, a visible seam, foil over the cap, clipped gel and lip).
- Do not run render 2 as committed. It dims the foil and the gel, but the walls stay upright and 9 px high while the camera looks straight down, so no wall can show (AGENTS.md, "Who you are").
- Board r3 still has the fourteen lamps. Lead · Design took them off on 2026-12-22, 07:40 UTC, and named the limiter: the innermost cell of each wing ([AGENTS.md](AGENTS.md), "The rev limiter"). So one more board round comes before the plates.
- 16 files of render 1 lie uncommitted in the chat's worktree. They failed: do not commit them.
- The pause of 2026-12-16 for BugattiTourbillon ended on 2026-12-22, 05:48 UTC. That dash still goes first on the lanes and in reviews.
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- The tile step of asset-forge is mended on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first, then ComfyUI tiles and panoramas may run again. Here that is the culture plate of item 2. `cell_nucleus_grain` on `main` has to be held against its 1024 px base at 1:1 too.
- Seen on 2026-12-22: branch head `603302e8`, 25 commits behind `origin/main`; last PNG post 2026-12-16 13:52 UTC; two mail rows open: Lead · Efficiency, 2026-12-16 14:05 (one 4096 px plate per lock run), and the ruling, 2026-12-22 09:33.
- These pages were rewritten on 2026-12-21 from `603302e8`; on 2026-12-22 the items were regrouped so that each gate is asked once. The old ones are in `D:\FH6\dashes\eva_bio_sync\archive\pages_2026-12-21\`.

## Next action

Draw board r4 on the page `07 · EvaBioSync`: take the 14 round lamps off, let the wings carry the revs up to the capsule, and give the limiter the innermost cell of each wing: a 36 px core of its gel, white-hot, dark in every other state. The rest of item 1 goes on the same boards. The proof is a difference picture of limiter on and off, with both boxes as width by height, in one request to Orchestrator · Sci-Fi and then Lead · Design. Then answer the two open rows in `D:\FH6\orchestrators\mail\EvaBioSync.md`.

## Left, in order

### 1. Board r4: every open look in one round
Lane: Penpot, a review
- States: rest, build-up, shift, limiter on, limiter off, slide. Shift and limiter differ in more than colour. The gel reaches its full level only from the shift zone on (RL18, note of 2026-12-22).
- Scope: a zero line and a line at the grip cap on each side; propose them in place of the hexagon frame, since no wave on reference 15 has one. Shading at 3:1 or more. SYNC 56 to 60 px high. A clean fast corner beside the slide.
- SYNC, in the slide and in the fast corner, comes from the gap between the two traces, no longer from tyre slip: label and picture then say the same thing (Lead · Design, 2026-12-22, no. 235).
- The culture plate shows in the lit gel. Behind the scope it is plain black, as on reference 15 (Lead · Design, 2026-12-22, no. 236).
- Marks: the brake mark is not red, and both pedal marks stand clear of the gear. The logo zone comes off the left edge and away from the STEER and CAR labels; the Porsche logo or the name TJX reads at 1:1 on every state.
- In the same request: references 15 and 19 beside the board, named as the photos that monitor and foil copy, because a part that copies a named photo may use the brighter levels of a recreation once R0 says yes (general answer A of the same ruling file); the compact layout in 1200 x 540, gear at least 72 px and speed at least 36 px high; and a thumbnail sheet beside NeuralCyberSynapse, which the reviewers left NOT ASSESSED.
Done when: Lead · Design passes r4 and the compact layout in all states.
- Done: no

### 2. Plates in two lock runs
Lane: the 3070, a review
The recipe is rewritten first (see "While you wait"). Run 1, ComfyUI: one 4096 px culture plate from seed 640101 with the new prompt; seed 640102 only if it fails. Its row goes to Asset check at once. Run 2, Blender, does not wait for that answer, because the culture is multiplied into the light plates afterwards, on the CPU. Render six cells at one light key and put them beside reference 19. When they read as foil, render the whole set in the same hold of the lane: both wings, their light plates, the capsule, the limiter part. One row to Asset check covers them all, with the FG answers.
Done when: six cells beside reference 19 at the same size read as metal foil with depth, static p95 is at most 0.20 on every key, the gear stands at 7:1 or better on the capsule, the culture tiles without a seam, and Asset check and Lead · Design's look at 1:1 say yes.
- Done: no

### 3. First build
Lane: a build slot
The model and the trace come first, with their tests; both can be written before the plates pass. Then cells, capsule, scope, logo zone and the compact layout. Update the dash's row in the telemetry matrix.
Done when: `mod.rs` has no scaffold, both layouts are in code, `RESEARCH.md` has "Housing in the wheel delete", and dash tests, `dash_gates` and clippy pass.
- Done: no

### 4. Direction check
Lane: the 3070, a review
Render the review set and the held sequences in one run, so that item 5 starts from the same files. Put the states beside board r4 and references 15 and 19 at 1:1.
Done when: each finding is fixed or listed here, and Orchestrator · Sci-Fi says yes to the look.
- Done: no

### 5. Verify
Lane: the 3070, WSL goldens
Held limiter over 21 frames or more, top gear with no shift cue, a slide, a weave in grip, a car at rest, a low-rev and a high-rev car, an electric one, parked and dimmed cost, the live bench (tell TJX first).
Done when: the flash audit passes, the bench is inside the budget and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, the orchestrator's gate and the six-lead panel have run, each confirmed finding is fixed, and `MERGED EvaBioSync` is posted.
- Done: no

## While you wait

- **Recipe:** replace `cell_walls` with one patch per wing, built from `cells.csv`: one foil between two cells, two on the flats, 38 px deep, each wall's foot nearer the gear. Test the mesh: foot 4 px in at the root and 13 px at the tip, walls 1 and 2 px thick, no wall twice. Delete `lamp()`.
- **`model.rs`, with no `Painter`:** demand, lag, cap, learned gain, gap and SYNC from the gap. Tests: the values of RESEARCH.md section 4 without its SYNC line, which is worked out from tyre slip, and a weave of 0.5 Hz in grip that stays within 5% of the cap for cars of 1 and of 4 degrees per g.
- **`trace.rs`:** a ring of 256 samples written by time. Tests: the same picture at 60, 120 and 144 Hz; blank paper after a step of 0.09 s or more.
- **The FG1 sheet:** six cells of reference 19 at our size, the `02-natural-aluminium` still beside them, a free place for our render, and the three wall tones under it.
- **RESEARCH.md:** write "Housing in the wheel delete". Correct 11.9 (the double walls are the flats) and 11.10 (the large figures fill two thirds of their row; one third is right only for the pressure pairs). Sections 4, 5 and 11.1 still take SYNC from tyre slip, section 8 puts the culture plate behind the wings, and sections 8 and 11.5 give the scope a 4% grain: correct all three as item 1 has them.
- **The thumbnail sheet for item 1:** r3 beside the NeuralCyberSynapse board, 480 px wide each, once in colour and once as black shapes.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| A fixed 2 degrees per g, or a gain learned for each car? RESEARCH.md section 9, point 4 leaves it open | Orchestrator · Sci-Fi | 2026-11-28 |
| Does the game's yaw rate match the model's sign and unit? | a real packet from the game, through Orchestrator · Sci-Fi | 2026-11-28 (RESEARCH.md) |
| How far does the wheel turn (450 degrees is assumed)? | Orchestrator · Sci-Fi | 2026-12-09 (RESEARCH.md) |
