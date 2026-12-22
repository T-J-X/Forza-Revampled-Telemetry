# ArcLadderCascade: task

## Now

- Stage: board
- On `main` (`aa0fb3a2`, 2026-12-22): the scaffold, the research and the board ids. No branch, no pull request, no chat of its own. No masters and no code.
- Board r3 (2026-12-09) passed Lead · Design: the shift log reads at 8.5:1, and the redline stages stand apart. Only the redline was redrawn in r3; the other four states are r2.
- Lead · Design answered this page's three open questions on 2026-12-22: the ladder is full at the shift point, live revs are never hidden, the sphere is polished metal. The row of 15 gaps goes. So one more board round comes before the plates, although the start brief says to go on to plates.
- In the queue since 2026-12-16 08:21 UTC (`D:\FH6\orchestrators\START-QUEUE.md`). Queued dashes start one at a time, after every chat that exists has had its turn, and only with 5 GB of memory and 60 GB of the system disk free.
- Needs: Penpot and the 3070, then a build slot, then WSL goldens, then a panel seat.
- No ComfyUI tile or panorama until the fix of asset-forge's tile step is on `main` (BRIEFING, 2026-12-22 10:17 UTC; branch `claude/tools-comfy-tile-seam`). Here that is `hv_hall_pano`.
- These pages were rewritten on 2026-12-21 from `main` at `9cdcf267`; "Who you are", the lanes and the rulings came on 2026-12-22. The old ones are in `D:\FH6\dashes\arc_ladder_cascade\archive\pages_2026-12-21\`.

## Next action

On Penpot page `07 · ArcLadderCascade`, copy the boards to r4, take the row of 15 gaps away, draw one bay by the table in [SKILLS.md](SKILLS.md), turn it into all eleven places, and light it for the four rev states of [AGENTS.md](AGENTS.md). Proof: the four states side by side at 960 x 540, told apart without colour.

## Left, in order

### 1. Board r4: one round with everything in it
Lane: Penpot, the 3070, a review
Ask for R0 once, with all of this on it:
- rest, build-up, shift and limiter, the limiter lit and dark; the ladder at 80, 90 and 100 % of the range; the cascade as its three frames, the main arc from stage 12
- the new bay beside the passed one at 1:1, with black resistor rods in place of r3's two rails
- one small look render of the sphere and three bays, in the library's own studio, beside the film still `02-natural-aluminium-G04351.png` and references 01, 05 and 16. It is a test for the board: it goes into `renders\`, never into `masters\`
- the five proposals under "Open questions", each as old beside new
- the real logo art at the left (r3 has the word PORSCHE in the board's own type), or the name TJX, readable at 1:1
- a caption on the log that says what below the line means: RESEARCH.md says early, the r2 review read it as a downshift
- the housing for the wheel delete, agreed with Orchestrator · Scrim & dash fit, and the compact 1200 x 540 layout on its own board
- `POSTS.md` started in the dash's folder on `D:`, with the P1 row
Done when: Lead · Design passes R0 with the new bay, the material of each part and the housing in it, and the lit and dark limiter frames differ in a box of at most 42 px.
- Done: no

### 2. All masters in one check
Lane: the 3070, a review
First `hv_hall_pano`, then one Blender scene: the beauty on three keys and the light groups. One row in Asset check's inbox carries every master, with the answers to FG1 to FG12 and the FG1 sheet.
Done when: Asset check says PASS on every master, Lead · Design says yes at 1:1, and the gear reads at 7:1 on the sphere on each of the three keys.
- Done: no

### 3. First build
Lane: a build slot, the 3070, a review
Replace the scaffold: join the modules of "While you wait" to the plates, the gear, the speed and the logo zone.
Done when: the direction check is answered against reference 01, the render matches board r4, and `cargo test -p fh6-clusters arc_ladder_cascade` passes with the values of RESEARCH.md 4.
- Done: no

### 4. Motion, verify and goldens
Lane: a build slot, the 3070, WSL goldens
Every row of the motion plan, then the whole verify list on one head. The log works on a diesel that cuts at 4,500 rpm and on a car that cuts at 12,000; on an electric car it hides.
Done when: the flash audit passes on the cascade and on the held limiter, the log is seen to move in the sequence, static parts are inside the caps, the live bench is inside the budget active, parked and dimmed, the telemetry matrix row is updated, and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Name the departures: the stylised 50 ms, ball gaps, the shift target, the loop resistance in the maths row, light by half charge, the smoked barrel, the spark that never crosses.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED ArcLadderCascade` is posted.
- Done: no

## While you wait

- Write `charge.rs` and its tests: the half-charge times, the front, the light of each stage, 63.409 RC, 600 kV, 1,500 J, all twelve full at the shift point, a car of 4,500 rpm and one of 12,000.
- Write `log.rs` and its tests: a ring of twelve shifts, the window, a bar clipped at 20 px, hidden on an electric car.
- Write `arc.rs` and its tests at 60, 120 and 144 Hz, the timing and the path only: the seeded line, the three steps, the area under 3,000 px², the 333 ms rule, the decay that ends on 0.
- Write the recipe `tools/asset-forge/src/recipes/arc_ladder_cascade.rs` without a render: the profiles of ball, plate and sphere, the helper for a lying axis, the cyclorama.
- Measure stem, nut, lug, cable boot and the sphere's band at 4x on references 01, 05 and 16. Put them into RESEARCH.md, with the new section "Housing in the wheel delete".
- Lay out the FG1 sheet: the film still 02 and crops of references 01, 05 and 16 at one scale, with an empty column for our render.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May a stage grow to about 54 x 44 px, with balls of 28 px that stand across the arch, in place of the passed 8 px plates and 13 px balls along it? | Lead · Design, with r4 | 2026-12-22 |
| May a stage be fully lit at half charge, instead of glowing with its voltage? Only then can the front be read up to the shift point | Lead · Design, with r4 | 2026-12-22 |
| May the clutch darken the supply lug only, so that r2's dim of the whole ladder goes? | Lead · Design, with r4 | 2026-12-22 |
| May the main arc's core be 10 px, as on reference 16, in place of the 2 px of the brief and of r2, inside the 3,000 px²? | Lead · Design, with r4 | 2026-12-22 |
| Which parts get the brighter levels of a recreation: the sphere (reference 16), the balls (05), the plates (01)? The rule is settled: a part that copies a named photo may have them once R0 says yes, every other part keeps 0.20 and 0.35 (general answer A in the rulings file) | Lead · Design, with r4 | 2026-12-22 |
