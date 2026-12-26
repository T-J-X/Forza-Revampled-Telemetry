# IsochromaticLoadPath: task

## Now

- Stage: board
- Board r3 came back on 2026-12-22 at 09:53 UTC: a HOLD for one more picture (`D:\FH6\dashes\isochromatic_load_path\boards\r3_review_orch-reviewers\FINDINGS.md`). Accepted: tyres in white light, the wing as a beam, the one outline with its solid blades, no nose line. R0 is not given yet: r1 did not pass on 2026-12-09, r2 was on HOLD the same morning.
- That picture, board r3.1, is with Lead · Design since 11:02 UTC (`D:\FH6\orchestrators\reviewers\requests\20261222-1102_IsochromaticLoadPath_board_r3.1_R0.md`): the load path solved in one clear sheet, the puck black until the limiter, black fringes through the shift orange, RPM and MPH at 24 px, and a compact drawing of its own. No answer yet. orch-psychedelic checked it at 11:12 UTC: strobe 37 x 38 px, shift 64.3k against limiter 55.0k (compact 67.5k and 58.3k), the real logo. The request names what is short: the logo at 2.4:1, and 1.7:1 in the GT-R; no cold read; colour vision, motion and flash open.
- Not in the request: `render.py` still has `SHEET_ORDERS` 16, and the wing's light in cruise is given as an average at the glance (0.14), while RL18 caps its p95 at 0.20.
- The Blender sheet may start before the picture passes.
- The branch holds notes only (`89a7481b`, 2026-12-22 11:04 UTC, 6 commits ahead) and is on this PC only: not on GitHub, no pull request. orch-psychedelic asked for both at 11:12 UTC (item 3). `main` has the scaffold (`Scaffold::new`) and its four goldens. No asset, no recipe, no dash code.
- Needs: the 3070, Penpot, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `1204cc90`, and again on 2026-12-22 from r3 and its answer. The branch has a newer TASK.md and README.md of its own: join them at the next merge. The old pages are in `D:\FH6\dashes\isochromatic_load_path\archive\pages_2026-12-21\`.

## Next action

Read the posted r3.1 at 1:1 while its request is open, for the two things the request does not say: can the lines in a front blade be counted at 1 g of braking, and is the wing's p95 0.20 or less at idle and in cruise? If one is a no, set `SHEET_ORDERS` in `render.py` to 8, or hold `wing_lamp` at 0.31 until 0.6 of the shift point, and add the new frames to the same request before it is answered. It needs no lane.

## Left, in order

### 1. R0 on board r3.1, full and compact
Lane: a review, Penpot
The request is open. These points came out of r3.1's working files on 2026-12-22, before it was posted; check each on the posted frames:
- At `SHEET_ORDERS` 16 the front blade goes grey at 1 g of braking: 70% of it falls under 3 px a fringe. At 8 it keeps 3.4 orders.
- The wing's lines read 0.29 in cruise on r3. RL18 allows 0.20 at idle and in cruise.
- Two thin lines need room. At 0.20 each has to be 3 to 4 px wide for 2.5:1 at the glance, and that fills a wall of 7 px; r3.1 has 7.5 px, and 9.5 toward the driver. At 11 px there are 3.5 px clear between them.
- Turn the plates for the tyres only. Turned for the blades they take 63 to 90% of the light away, in the very corner Lead · Design asks to see.
- The rear blade is one with the floor. Under power the light is a glow in the floor with two or three fringes at the tyre's neck.

Done when: Lead · Design's PASS is on file with its date, for the full and the compact layout; the lines in the front blades can be counted at 1 g of braking; the body stays under 0.4 of an order in cruise; the wing's p95 is 0.20 or less in states 01 and 02.
- Done: no

### 2. The clear sheet in Blender, with its wear map
Lane: the 3070, a review
Start once the wall of item 1 is settled; do not wait for the PASS. Take the lane once: first the wear map, then body, wings and rollers in one scene under the three keys, with the emission pass. What must no longer read flat: the cut edges, the milled steps, the tyre blocks, the rollers. One row to Tools · Asset check covers all of it, with the FG answers and the FG1 sheet; then Lead · Design's look check.
Done when: `VERDICTS.md` has PASS for both, the look check is yes, `measure.py` finds 2.5:1 or better at every point of the plate's outline, and beside the ring photo and the film stills at one size no part reads flatter.
- Done: no

### 3. The branch on GitHub
Lane: none
Its commits exist in one place. Push `claude/dash-isochromatic-load-path-43781f` and open its draft pull request (rule 17).
Done when: `git ls-remote origin` lists the branch, and the pull request's number stands in AGENTS.md.
- Done: no

### 4. Research closed
Lane: none
Write into `RESEARCH.md`: "Housing in the wheel delete", the golden dash notes, the reuse gate, and the three solved fields with their checks. Name what is drawn and not solved: the light cut at the puck, the tyres' fade, the sheet's own constant. Correct photo R3: the beam stands in a light field, not a dark one. After R0 send the coordinator one row with the catalog corrections: the load sum holds only while no wheel lifts; white-light colours; the 13 pills are out; the maths is a beam, four blocks and one sheet, not one force on a half-plane.
Done when: the sections and the coordinator's row exist.
- Done: no

### 5. How the fields are drawn
Lane: a build slot, the 3070
The wing is an atlas (SKILLS.md, Reuse). Tyres and sheet need a pass built like `Fluid::step_submit`: measure it over the outline, 425,000 px at most. If it breaks the budget, ask the coordinator for a kit paint.
Done when: one route is chosen with its measured GPU and CPU time in `RESEARCH.md`, inside the shared budgets.
- Done: no

### 6. First build
Lane: a build slot, the 3070
Loads, maps, wing cells and movers with their tests, then the drawing in both layouts. Only the puck reads `on_limiter`; the wing and the hoop read `limiter_held` (PR 183). Include top gear (`no_shift_cue`) and an engine maximum of 0. Update the telemetry matrix row.
Done when: `cargo test -p fh6-clusters isochromatic_load_path` and `dash_gates` pass, and the first 4K render is posted beside the board (P6).
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Goldens, live bench, flash audit, glance, and a low-rev, a high-rev and an electric car.
Done when: the goldens pass twice in WSL, the GPU stays under 0.5 ms, and only the puck is flagged as `3 on / 3 off`.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: `HANDOVER.md` has both review sections with no open hardware gap, and the merge follows the shared rules.
- Done: no

## While you wait

- Items 3 and 4 need no lane: do them while R0 is being read.
- Write the load module and its tests: the table of `RESEARCH.md` section 4.4, the clamp at 2.5 g, the lean's limit, the sum while no wheel lifts. Running them takes a build slot, writing them does not.
- Write the 57 wing cells and the four sheet maps in Rust from `physics.py` and `sheet.py`, with checks as tests: pure bending, the free edge, the shear through a cut, and equal forces in and out.
- Write the plate's recipe: the outline from `car.py`, the tilted camera, the dark-field rig and the denoiser switch, so that item 2 is one job in the lane.
- Write the wear map's prompt and graph, and the evidence sheets at one scale: the ring's contact beside a tyre, a polished steel edge of the film beside the puck.

## Open questions

For Lead · Design, to add to the open request of r3.1:

- May a second small roller, black like the puck, show where the wing's support presses, 31 px inboard on the trailing edge? Lines meet there today and nothing touches the wing.
- Is the glow in the floor enough for "rear blades lit under power", or should a slot free the rear blade as in front? The outline is accepted, so a change is theirs to allow.
