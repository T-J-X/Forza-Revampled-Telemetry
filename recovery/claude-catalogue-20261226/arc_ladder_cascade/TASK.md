# ArcLadderCascade: task

## Now

- Stage: board
- On `main` (`aa0fb3a2`, 2026-12-22): the scaffold, the research and the board ids. No branch, no pull request, no chat of its own. No masters and no code.
- Board r3 (2026-12-09) passed Lead · Design: the shift log reads at 8.5:1, and the redline stages stand apart. Only the redline was redrawn in r3; the other four states are r2.
- Lead · Design answered this page's three open questions on 2026-12-22: the ladder is full at the shift point, live revs are never hidden, the sphere is polished metal. The row of 15 gaps goes. So one more board round comes before the plates, although the start brief says to go on to plates.
- In the queue since 2026-12-16 08:21 UTC (`D:\FH6\orchestrators\START-QUEUE.md`). Queued dashes start one at a time, after every chat that exists has had its turn, and only with 5 GB of memory and 60 GB of the system disk free.
- Needs: Penpot and the 3070, then a build slot, then WSL goldens, then a panel seat.
- The tile step of asset-forge is mended on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first, then ComfyUI tiles and panoramas may run again. Here that is `hv_hall_pano`.
- These pages were rewritten on 2026-12-21 from `main` at `9cdcf267`; "Who you are", the lanes and the rulings came on 2026-12-22. The old ones are in `D:\FH6\dashes\arc_ladder_cascade\archive\pages_2026-12-21\`.

## Next action

On Penpot page `07 · ArcLadderCascade`, copy the boards to r4, take the row of 15 gaps away, draw one bay by the table in [SKILLS.md](SKILLS.md), turn it into all eleven places, and light it for the four rev states of [AGENTS.md](AGENTS.md). Proof: the four states side by side at 960 x 540, told apart without colour.

## Left, in order

### 1. Board r4: one round with everything in it
Lane: Penpot, the 3070, a review
Ask for R0 once, with all of this on it:
- rest, build-up, shift and limiter, the limiter lit and dark; the ladder at 80, 90 and 100 % of the range; the cascade as its three frames, the main arc from stage 12
- the new bay beside the passed one at 1:1: a stage of about 54 x 44 px, with balls of 28 px that stand across the arch, in place of the 8 px plates and the 13 px balls along it (Lead · Design, 2026-12-22, no. 238); black resistor rods in place of r3's two rails
- each stage fully lit at half charge, not glowing with its voltage: the revs must be readable up to the shift point (Lead · Design, 2026-12-22, no. 239)
- the clutch darkens the supply lug only; r2's dim of the whole ladder goes, because the clutch never dims the revs (Lead · Design, 2026-12-22, no. 240)
- the core of the main arc 10 px wide, as on reference 16, in place of 2 px and inside the 3,000 px²; for the one arc of an upshift, 50 ms long and at least 333 ms apart. On the limiter only the one piece of at most 42 px flashes (Lead · Design, 2026-12-22, no. 241)
- the brighter levels of a recreation for the sphere (reference 16) and the gap balls (05), to ask for on this board. The plates carry the revs and stay at 0.20 until they are lit (Lead · Design, 2026-12-22, no. 242)
- one small look render of the sphere and three bays, in the library's own studio, beside the film still `02-natural-aluminium-G04351.png` and references 01, 05 and 16. It is a test for the board: it goes into `renders\`, never into `masters\`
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

None. The five of 2026-12-22 are answered (no. 238 to 242): the size of a stage, its light, the clutch, the main arc and the brighter parts all stand in item 1.
