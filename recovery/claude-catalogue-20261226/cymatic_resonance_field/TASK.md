# CymaticResonanceField: task

## Now

- Stage: plates
- On the branch, not on `main`: the lip ring in code (`a90aa5e4`, 2026-12-16) and the sand macro (head `4d44bd62`, 2026-12-16 13:52 UTC); 7 commits ahead of `main`, 25 behind on 2026-12-22. `main` has the scaffold.
- Passed: board r1.2 (R0, Lead · Design, 2026-12-16 11:40); sand macro b (Tools · Asset check, 2026-12-16). Render of `a90aa5e4`: GPU p50 0.198 ms, p99 0.230 ms; its flash audit said no (the whole ring strobes). Whether the unit tests and `dash_gates` pass on that head is not recorded.
- Not saved: 18 changed files in the worktree, with the recipe that made the plates, the six runtime plates and a hero-library change. The plates of 17:36 UTC have no Asset check row.
- Open in the mailbox: Asset check, 2026-12-22 06:35. The sand keeps its PASS; real grains vary more in brightness, p95/p5 2.7 against our 2.0. Item 4 settles it in code.
- New in the mailbox, orch-psychedelic, 2026-12-22 11:12 UTC: on the passed board the limiter is brighter than the shift. On the limiter the ring drops to half its light; sand and jewel stay (numbers in AGENTS.md). The before and after pair goes out with the next P row. The plate round goes on as planned.
- Needs: the 3070 and a Penpot seat, then a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `4d44bd62`. The old ones are in `D:\FH6\dashes\cymatic_resonance_field\archive\pages_2026-12-21\`.

## Next action

Commit the worktree's recipe and plates on the branch, with the hero-library change as a commit of its own and without the four shared ledger files. Then change the recipe so that each view renders the still studio and the three keys as two light groups and balances the three runtime plates on the CPU ([SKILLS.md](SKILLS.md), "Light it once"), and queue that one render. Lowering the two swing keys in `plate_rig` cannot work: the library turns every lamp and the studio image with the key.

## Left, in order

### 1. One plate render with everything in it
Lane: the 3070
The sand's ring of the face (0.60 to 0.97 R) has a p95 of 0.05, 0.72 and 0.60 on the three cockpit keys, and 0.07, 1.0 and 0.67 in the hood. The sand needs a median of 0.004 and a p95 of 0.013 there. The lip is black plastic with torn blotches at the upper left, the chamfer hardly shows, and the rim's light edge breaks into short pieces with hard ends and goes out at the front. The film still keeps an unbroken edge round every part. One job settles all of it: the two light groups, a clearer lip with a round top, a soft box of its own for the front chamfer, nine low lamps for the lip.
Done when: the recipe's own check gives at most 0.004 (median) and 0.013 (p95) on the ring and 0.05 (p95) inside 0.55 R, on all three keys in both views; the three keys side by side read as one black plate with a moving sheen; the rim's edge can be followed all round; and a sheet at one scale with photo 01, `02-natural-aluminium-G04351.png` of the film bar and our plate shows no part that reads flatter, posted as P4.
- Done: no

### 2. Board r1.3: every visible change in one round
Lane: Penpot
Draw it while the render waits in its queue, and finish it with the real plates under it. It carries the sand as single bars of upright grains with a bare centre; the ring's light on the face; three frames of the throw and one of a band change; the shift and limiter pair again, with the ring at half its light on the limiter; the small box (1200 x 540); and what hides the factory dials round the plate.
Done when: both views and the small box stand on one sheet beside photos 01 and 02, the bars read 3:1 at the glance over the real plate, and it is posted as P2.
- Done: no

### 3. Asset check, then one question to Lead · Design
Lane: a review
The request row names a real photo for each material (black plate at a low angle, smoked glass edge, knurled nut). The recipe needs `ortho_tilt`, a change in the shared `hero/bpy.rs` and `hero/frame.rs` that exists only here: ask its owner, through the coordinator, to accept it before it goes to `main`. Lead · Design gets the plate look and board r1.3 in one row.
Done when: `VERDICTS.md` has PASS for both plates, and Lead · Design has said yes to the look and to r1.3.
- Done: no

### 4. The sand in code
Lane: a build slot, the 3070
In the render of 2026-12-16 every spoke is a double outline of flat dashes round a dusty centre, 1.3:1 at the glance on the fallback plate. Rebuild `settle()` by the four steps in SKILLS.md, "How a figure settles". Put the sand macro on the grains and widen their spread to p95/p5 2.7. Add mode (2,2) as the tenth figure: λ 9.1851, nodal circles at 0.560 and 0.888 R.
Done when: a sheet beside photos 01 and 02 shows single dotted bars and a bare centre, and each of the ten figures reads 3:1 at the glance in both views, as a median along its lines.
- Done: no

### 5. Ring, limiter, throw and small box in code
Lane: a build slot, the 3070
The jewel at the seam (28 px, no glow) in place of the worktree's 4 strobing cells; the ring in the saturated shift token, at half its light while `limiter_held` is set; its light on the face; `animating()` false once the cell level has reached its target. The throw picks the landing mode from the rpm at landing, not on the gear's frame, and gives each grain its own height and time; no bloom on the grains; no replay after the OSD or a pause. One `preview-export` run serves items 4 and 5.
Done when: the on/off box measures at most 42 px on its longest side in both views, held shift and held limiter are told apart in a blind read, frames 42 to 50 show one figure at a time and end on the lower mode, with a test for it and for the replay, and the small box draws.
- Done: no

### 6. The sign-off list and the records
Lane: none
Go through the 34 findings of issue 106: fix, or mark as replaced by r1.2 or r1.3. Log in `RESEARCH.md`: tilt, sizes, 14,000 grains, the grains sown again, no bow mark, no throttle sharpness, no road hop, no post under the plate, 1024 px sand master. Add the housing section.
Done when: each finding has its line, and sections 11 and 18 match the code.
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Matrix row, `dash_gates`, mapping tests for the seven engines of section 14, load time and memory of the sand, live bench active, parked and dimmed, flash on both held states, goldens twice on WSL lavapipe.
Done when: the output of each is in `HANDOVER.md`.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, orch-psychedelic has run the panel, each confirmed finding is fixed, and `MERGED CymaticResonanceField` is posted.
- Done: no

## While you wait

Nothing here draws the dash: no visual code before the plates pass (orch-psychedelic, 2026-12-16 09:49). The tests run in the next build slot.

- Write the recipe's compose step with its tests on small made-up pictures: the masks for face, ring and hardware from the `Geom` numbers, the ring budget, the knee.
- Write `settle()` with its tests: a bar 0.007 to 0.028 R wide between 0.70 and 0.95 R, at most 3% of the grains off the line, a dot as high as wide, the circles of (2,2), and the λ² values of the maths row.
- Write one grain's flight and its two hops as a type of its own, without a `Painter`, and test it at 60, 120 and 144 Hz: height 34 px × W², time 0.12 s × |W|, landing on its place.
- Find the three real photos item 3 needs, in the browser, and put their links in `RESEARCH.md` section 2.
- Lay out the evidence sheet of item 1 with photo 01 and the film still, and answer FG1 to FG12 as far as the old plates allow.
- Send the coordinator the row about `ortho_tilt`; do item 6 line by line.

## Open questions

- The face's sheen stays faint (p95 0.05) and inside 0.55 R, and the sand's ring is as black as the Toronto plate, 0.004. Board r1.2 shows one flat tone. Lead · Design decides, with item 3.
- When a grain's height follows W², nine of ten rise under half the peak on an upshift from (6,0). If the throw looks too quiet on the board, the peak may rise with its time (gravity stays 0.50 mm per px). Lead · Design decides, on the frames of r1.3.
