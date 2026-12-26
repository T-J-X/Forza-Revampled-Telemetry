# GlyphDotMatrix: task

## Now

- Stage: first build
- On the branch, not on `main`: the dash with board r7 in code (`558c6e3b`, 2026-12-16 12:13 UTC). Its commit reports 32 unit tests and `dash_gates` 15 of 15. `main` has the scaffold.
- Not committed: 9 files in the worktree `dash-glyph-dot-matrix-fdb9b9`. They hold gear housing v2, the bar strip and speed package rendered again, the calmer bar head, and one new test. No record says that the test has run.
- Lead · Design passed board r7 (R0, 2026-12-16 11:01, its condition met at 11:03). The direction check says go with changes. No Asset check row exists for any part of this dash.
- Measured on 2026-12-22 against HP's data sheet and the photos: the characters of the speed package are too wide, its lit dice are bright where the real ones are dark, its frame and floor have their tones the wrong way round, and the louvre runs the wrong way. These are visible changes, so they start on one board, r8.
- GPU 0.262 ms p99 on the first build, before r7. The newest render, `2026-12-16_r7_hyst`, already shows the open files.
- One row in the mailbox is open: orch-retro's RAM limit of 2026-12-16, one subagent at a time. The panel is exempt.
- Needs: nothing for the next action; then Penpot and one review, then the 3070, then WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 from `558c6e3b`. The old ones are in `D:\FH6\dashes\glyph_dot_matrix\archive\pages_2026-12-21\`.

## Next action

In the worktree `dash-glyph-dot-matrix-fdb9b9`, commit the 9 files with explicit paths, merge `origin/main`, push, and run `gh-check.sh` in the background: GitHub builds and tests the branch, so it needs no build slot. Proof: `ALL GREEN <sha>` on that head, with `the_bar_head_holds_through_a_wobble_at_a_column_edge` among its tests, and a clean `git status`.

## Left, in order

### 1. Board r8, with every visible change in it
Lane: Penpot, a review
Copy `glyph_board_r7.mjs` to r8 and put in: the speed package by HP's drawing (12 px columns, 14 px rows, black frame, driver dice, pads, wires); lit dice with a dark pad and the glow along the row; the gear as a module in a bezel, with flush discs; the louvre level or gone; one reflection per window; today's yellow beside amber. Add the compact layout of the shared rules, which this dash does not have. In its units the gear (204 px) and the speed (94 px) clear the floors of 168 and 84; the 22 px labels do not clear 42. Show r8, r7, `ref_26` and `ref_34` at one size.
Done when: orch-retro and Lead · Design answer R0 once, with the three design questions below in the same request; `glance` gives the gear 7:1 and the speed 4.5:1 in every state; and a cold reader names N, 3 and 8 on the board.
- Done: no

### 2. One plate set, one filing
Lane: the 3070, a review
Render package, gear and bar in one `build --set` run from the table in SKILLS.md. File all six masters at once: the three renders, and the ceramic, epoxy and filter sheets, with the FG answers and one sheet against `ref_26`, `ref_34` and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`. Then ask Lead · Design for stage 4 once, on the plates with the board's light over them.
Done when: each master has a PASS in `D:\FH6\orchestrators\asset-check\VERDICTS.md` and stage 4 passes. On the plates the frame is darker than the floor, both driver dice are found, and static highlights stay at 0.35 or less.
- Done: no

### 3. The light and the layout in code
Lane: a build slot, the 3070, a review
Bring `geom.rs` to r8. In `die` and `lens` paint all glows first, then all dots; draw the dark pad; run the slats of `draw_filter` level; add the compact layout. Then one `preview-export` and one P6 post, on which orch-retro gives its look and Lead · Design the 1:1 look at discs and dice that was the condition for drawing them in the kit.
Done when: the tests written below pass with the 33; every lit die of a row has the same mean light (today 0.50, and 0.63 for the last one); single dice can be counted in the 8 at 1:1; no glow reaches the frame; and both looks say yes.
- Done: no

### 4. Verify, all on that render
Lane: a build slot, the 3070, WSL goldens
Done when: the shift hold shows no flash and the limiter hold only the bar's last two lenses (so on `2026-12-16_r7_hyst`: 0 px and 608 px); gear, speed and rev zone read in 8 of 8 blind frames, 3 and N among them (first build: 8, 8 and 7); the bar's end reads in the colour-vision views; a car with no shift cue stays dark; the motion report's spikes and stalls are explained; the live bench is in budget active, parked and dimmed; and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line in `HANDOVER.md` is answered, orch-retro's gate and the six-lead panel have run on the build of item 4, each confirmed finding is fixed or reported, and `MERGED GlyphDotMatrix` is posted.
- Done: no

## While you wait

- Correct section 11.2 of `RESEARCH.md` on the branch. C3 has no pitch: HP gives body 17.7 x 7.25 mm, character 2.11 x 3.7 mm and spacing 4.44 mm, so the rows stand 1.24 times as far apart as the columns. C1 gives a lit die a white core: on `ref_20`, `ref_23` and `ref_26` its middle is darker than its edge. Save the data sheet in `references\` with its row in `SOURCES.md`.
- Straighten `ref_26` and `ref_34` (four corners to 376 x 160 px) and lay them beside a crop of `02_mid_cruise.png` and the film still. The same sheet serves R0, FG1 and the panel.
- Write the tests before the drawing: columns 12 and rows 14 px; each gap at least 35 px; the field centred and inside the frame; no glow painted after a die; slats level.
- Write the package, the bezel with its module and the bar into the recipe from the table in SKILLS.md. It is built and run only after R0.
- Explain the 5 spikes and the 1 stall (frame 57) with `visual-review motion`, and run `cvd` on the bar's end of `h1` and `h2`, both on `2026-12-16_r7_hyst`. The tool is ready built and uses the CPU only.
- Add the section "Housing in the wheel delete" to the same file. The shared rules ask for it, and this dash has none.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Speed package: columns at 12 px with rows at 14, in place of the settled 14 px both ways? The real part is not square | Lead · Design, with R0 of r8 | 2026-12-22 |
| Unlit discs flat and flush, as on the real module, in place of the domed lens named in the r7 review? | Lead · Design, with R0 of r8 | 2026-12-22 |
| LED yellow: amber (255, 170, 0), which is 583 nm, or the settled (250, 197, 36)? | Lead · Design, with R0 of r8 | 2026-12-22 |
| Is the packet's torque in N·m and at the offset we read? | check C in the real game | not recorded |
