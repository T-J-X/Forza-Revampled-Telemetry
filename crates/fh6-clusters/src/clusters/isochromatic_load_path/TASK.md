# IsochromaticLoadPath: task

## Now

- Stage: the board is passed, the clear sheet in Blender is next. Board r3.1 has **R0 PASS**, full and compact (Lead · Design, 2026-12-22 11:17 UTC, `D:\FH6\dashes\isochromatic_load_path\boards\r31_review_orch-reviewers\FINDINGS.md`): all five points of r3 are yes, and so are the logo and the two thin edge lines.
- **The dash rests.** It is not one of the eight at work (`D:\FH6\orchestrators\BRIEFING.md`, section 1; line 7 of the list in `ETA-ALL-DASHES.md`). Lead · Efficiency rings when a place is free.
- **Look test 1 ran on 2026-12-22 at 21:44 UTC: no.** With its p95 at 0.20 the 8.7 px edge reads 1.65 to 2.1:1 at the glance, and 2.5:1 is needed. Polished and hand-finished look the same. Beside the ring photo and TJX's film it is a drawn double line: the same gap on every side, no wall, no light that travels. Sheet: `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet\look1_judge.png`.
- **Look test 2 ran on 2026-12-22 at 23:27 UTC: no.** The sheet as a 33 px solid has thickness and reads 2.3 to 2.5:1 at its weakest, 2.8:1 on most of the outline. But each cut is a flat face that shows one even light, so the edge reads as a grey tube beside the film, and `AGENTS.md` rules that out. Sheet: `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet2\judge\look2_judge.png`.
- **Look test 3 is in the card line** since 2026-12-23 00:04 UTC with `--priority merge` (one look test of up to 5 minutes at a time, BRIEFING section 3). A solid 28 px thick, tilted 6 degrees: rolled rim of 4 px, satin wall leaning out by 14 degrees with cutter marks, polished foot of 3 px whose outside is the board's outline; hairlines and dust on the faces. It needs no chat while it runs. To take it out: `gpu-lock cancel --thread "IsochromaticLoadPath" --lane local`. If a restart of the app dropped it (not in `gpu-lock status`, no `t3\` folder), queue it again from Git Bash, in the background: `gpu-lock run --lane local --thread "IsochromaticLoadPath" --job "look test 3 beside the film" --priority merge --minutes 12 -- cmd //c "D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet3\look.cmd"`.
- Branch: `claude/dash-isochromatic-load-path-43781f`, on GitHub, draft PR 198, with `origin/main` of 2026-12-22 (`0da14945`) merged in. It holds pages only: `mod.rs` is the scaffold with its four goldens. No asset, no recipe, no dash code.
- Needs: the 3070, a build slot, a panel seat.
- To redraw the board: `boards\src\r31\all.sh` (both layouts, about 3 minutes) or `compact.sh`. `ISO_CACHE` in them points to a folder that is a link to `D:` since 17:52 UTC: slower, and a new round gets a folder of its own. The Penpot ids are in `README.md`.

## Next action

When `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet3\t3\` holds the nine pictures (`.npy`, linear, 2 px per 4K px; `look_edge.log` ends with `FORGE-OK`), judge look test 3:
1. Mix the lights afterwards: `even` for one steady light, or `shade` plus `gleamL`, `gleamR` and `wall` for light from behind left; `sheen` at 0.004 to 0.008. `shade_clear` is `shade` with a polished wall instead of a satin one. `judge\common2.py` and `knee2.py` of look test 2 do the exposure and the glance.
2. Beside TJX's film (`reviewers\film-bar\beside_film.py`) and the ring photo, at the dash's own size: as real, yes or no. Even light first, then light and shade.
3. Measure both. By the preview, which reads 8 to 13% too bright against Blender, the even light gives 2.37:1 at its weakest and 2.6:1 in the middle, light and shade 1.84:1 and 2.5:1.
4. If only light and shade looks real, send that sheet to Lead · Design with one question: may the outline fall under 2.5:1 on its shaded sides, as long as it stays unbroken? The 2.5:1 round the whole outline is their ruling on r2, and the wider edge (about 12 px, the board draws 8.7) is new to them too. Nobody else can answer it.
A yes settles edge, tilt and light, and item 2 writes them into the recipe.

## Left, in order

### 1. R0 on board r3.1, full and compact
Lane: a review, Penpot
Passed on 2026-12-22 at 11:17 UTC. The points this page asked for beside the PASS:
- The wing at idle and in cruise: p95 0.25 and 0.29 over its lit pixels, measured on the passed frames. That is inside the 0.50 that the note to RL18 of 2026-12-22 gives the live reading; the 0.20 holds for every other rev part.
- Not settled: whether the lines in a front blade can be counted at 1 g of braking. r3.1 passed with `SHEET_ORDERS` 16, and at that value 70% of the blade falls under 3 px a fringe at 1 g. The board shows 0.58 g, where they read. See "Open questions"; only item 5 waits for the answer.
- The plates turn for the tyres only, as asked: the wing keeps its light in lateral G.

- Done: yes, 2026-12-22 11:17 UTC

### 2. The clear sheet in Blender, with its wear map
Lane: the 3070, a review
The outline is r3.1's; look test 3 settles edge, tilt and light. The foot carries the board's outline: move the tilted sheet up by its depth times the sine of the tilt, or it outgrows the board on the driver's side. ComfyUI tiles are allowed again since the seam fix is on `main`, and A12 wants the 1024 px base beside the master. Take the lane once: first the wear map, then body, wings and rollers in one scene under the three keys, with the emission pass. What must no longer read flat: the cut edges, the milled steps, the tyre blocks, the rollers. One row to Tools · Asset check covers all of it, with the FG answers and the FG1 sheet; then Lead · Design's look check.
Done when: `VERDICTS.md` has PASS for both, the look check is yes, `measure.py` finds 2.5:1 or better at every point of the plate's outline, and beside the ring photo and the film stills at one size no part reads flatter.
- Done: no

### 3. The branch on GitHub
Lane: none
Pushed on 2026-12-22, draft PR 198.
- Done: yes, 2026-12-22 11:20 UTC

### 4. Research closed
Lane: none
Write into `RESEARCH.md`: "Housing in the wheel delete", the golden dash notes, the reuse gate, and the three solved fields with their checks. Name what is drawn and not solved: the light cut at the puck, the tyres' fade, the sheet's own constant. Correct photo R3: the beam stands in a light field, not a dark one. R0 is passed, so send the coordinator one row with the catalog corrections: the load sum holds only while no wheel lifts; white-light colours; the 13 pills are out; the maths is a beam, four blocks and one sheet, not one force on a half-plane.
Done when: the sections and the coordinator's row exist.
- Done: no

### 5. How the fields are drawn
Lane: a build slot, the 3070
The wing is an atlas (SKILLS.md, Reuse). Tyres and sheet need a pass built like `Fluid::step_submit`: measure it over the outline, 425,000 px at most. If it breaks the budget, ask the coordinator for a kit paint. Before the sheet's maps are baked, its constant is settled (open question 1).
Done when: one route is chosen with its measured GPU and CPU time in `RESEARCH.md`, inside the shared budgets.
- Done: no

### 6. First build
Lane: a build slot, the 3070
What is light or print may be coded before the plate passes: numerals, wing and fringes, tyres, puck, figures. The sheet, its edge and all that is seen through it wait for stage 4. Loads, maps, wing cells and movers with their tests, then the drawing in the full layout. Only the puck strobes, on `limiter_light_on(limiter_style)`; the wing and the hoop read `limiter_held`, `shift_look_holds()` and `light_rpm()`. All of these are on `main`. The orange comes from `Palette::with_family_shift()`. A brand less than 60 degrees of hue from it (`Oklch::hue_distance`; 17 of 37, Porsche among them) leaves the wing in the family's pale blue, with a test over all brands. Include top gear (`no_shift_cue`) and an engine maximum of 0. Update the telemetry matrix row. Its row in `crates/fh6-clusters/src/binnacle.rs` is a `pane`: an OLED-black ground, also where the car's own display is only dimmed (asked by TJX for every dash on 2026-12-22). Black is this dash's dark field, and the fringes cannot be read on anything else; no carbon case round it.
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

### 9. The compact layout in code
Lane: a build slot, the 3070
Its board has R0 already, so it stays as drawn; its code comes after the merge (shared rules, section 6).
Done when: the compact goldens pass, and in the GT-R's binnacle the gear reads 7:1 and the live figures 4.5:1 at the glance.
- Done: no

## While you wait

- Item 4 needs no lane, the reuse gate `KPR1` to `KPR5` included.
- Write the load module and its tests: the table of `RESEARCH.md` section 4.4, the clamp at 2.5 g, the lean's limit, the sum while no wheel lifts. Running them takes a build slot, writing them does not.
- Write the 57 wing cells and the four sheet maps in Rust from `physics.py` and `sheet.py`, with checks as tests: pure bending, the free edge, the shear through a cut, and equal forces in and out.
- Write the plate's recipe: the outline from `car.py`, the tilted camera, the dark-field rig and the denoiser switch, so that item 2 is one job in the lane.
- Write the wear map's prompt and graph, and the evidence sheets at one scale: the ring's contact beside a tyre, a polished steel edge of the film beside the puck.

## Open questions

For Lead · Design. A PASS stays a PASS, so the board counts as it stands until there is a yes:

1. The sheet's constant: 16 as passed, or 8? At 16 the front blade fades to grey at 1 g of braking, just when it should say the most. At 8 it keeps 3.4 orders there, and state 04 (0.58 g) shows half as many lines as on the board.
2. For the next round: may a second small roller, black like the puck, show where the wing's support presses, 31 px inboard on the trailing edge? Lines meet there today and nothing touches the wing.
3. For the next round: a slot that frees the rear blade as in front. r3.1 passed with the glow in the floor as "rear blades lit under power", so the outline goes to Blender without it.
