# IsochromaticLoadPath: task

## Now

- Stage: board r3.1 is passed; look tests settle the light on the clear sheet, then comes board r3.2 with the modern look (item 1b). r3.1 has **R0 PASS**, full and compact (Lead · Design, 2026-12-22 11:17 UTC, `D:\FH6\dashes\isochromatic_load_path\boards\r31_review_orch-reviewers\FINDINGS.md`): all five points of r3 are yes, and so are the logo and the two thin edge lines.
- **The dash rests.** It is not one of the eight at work (`D:\FH6\orchestrators\BRIEFING.md`, section 1; line 7 of the list in `ETA-ALL-DASHES.md`). Lead · Efficiency rings when a place is free.
- **Look test 1 ran on 2026-12-22 at 21:44 UTC: no.** With its p95 at 0.20 the 8.7 px edge reads 1.65 to 2.1:1 at the glance, and 2.5:1 is needed. Polished and hand-finished look the same. Beside the ring photo and TJX's film it is a drawn double line: the same gap on every side, no wall, no light that travels. Sheet: `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet\look1_judge.png`.
- **Look test 2 ran on 2026-12-22 at 23:27 UTC: no.** The sheet as a 33 px solid has thickness and reads 2.3 to 2.5:1 at its weakest, 2.8:1 on most of the outline. But each cut is a flat face that shows one even light, so the edge reads as a grey tube beside the film, and `AGENTS.md` rules that out. Sheet: `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet2\judge\look2_judge.png`.
- **Look test 3 ran on 2026-12-23 at 02:12 UTC: no.** A rolled rim, a satin wall and a small foot make a grey band of 12 px, wider than before. Its two main pictures also had a lit background (a fault of the script, fixed; `SKILLS.md`, body).
- **What works is the light, not the cut.** Look test 2's slab with its lamps and next to no even light: edges gleam and go dark, one soft window lies over wing and body, and with the board's live colours over it the dash is nearer to TJX's film than anything before. Not as real yet: the cuts are broad and flat. Sheet: `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet3\look3_three_lights.png`, posted 02:25 UTC.
- **Asked Lead · Design on 2026-12-23 at 02:24 UTC** (row in `mail\lead-design.md`, request `reviewers\requests\20261223-0224_IsochromaticLoadPath_edge_light.md`): A even light, B or C lamps, my pick C. C drops the outline to 1.36:1 at its weakest, and the ruling on r2 asks for 2.5:1 all round.
- **Look test 4 is in the card line** since 2026-12-23 02:16 UTC with `--priority merge`; the line still calls it "look test 3 again". The slab, 33 px thick and tilted 12 degrees, with small polished edges (3 px above, 2 px below), slightly wavy walls, hairlines on the faces, a window of two panes, and each group of lamps as a picture of its own. It needs no chat while it runs. To take it out: `gpu-lock cancel --thread "IsochromaticLoadPath" --lane local`. If it was dropped (not in `gpu-lock status`, no `t4\` folder), queue it again from Git Bash, in the background: `gpu-lock run --lane local --thread "IsochromaticLoadPath" --job "look test 4 beside the film" --priority merge --minutes 10 -- cmd //c "D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet3\look.cmd"`.
- Branch: `claude/dash-isochromatic-load-path-43781f`, on GitHub, draft PR 198, with `origin/main` of 2026-12-22 (`0da14945`) merged in. It holds pages only: `mod.rs` is the scaffold with its four goldens. No asset, no recipe, no dash code.
- Needs: the 3070, a build slot, a panel seat.
- To redraw the board: `boards\src\r31\all.sh` (both layouts, about 3 minutes) or `compact.sh`. `ISO_CACHE` in them points to a folder that is a link to `D:` since 17:52 UTC: slower, and a new round gets a folder of its own. The Penpot ids are in `README.md`.

## Next action

When `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet3\t4\` holds the six pictures (`.npy`, linear, 2 px per 4K px; `look_slab.log` ends with `FORGE-OK` and says `background 0.0` at each):
1. Mix them: `fill` at 0.05 to 0.10, `window` at 1.0 (a clear face mirrors 5% of it), `backs`, `fronts` and `sides` at 0.5 to 0.7, then the knee from 0.20 to 0.35 of `judge\c3.py`. `even` is only for Lead · Design's answer A.
2. Lay the live light over it (`judge\live.py`, `judge\sheet_lights.py`: the board's colours without its drawn sheet, TJX's logo) and put the whole dash beside TJX's film at its own size. As real, yes or no.
3. Read the mailbox for Lead · Design's answer to A, B or C and its lowest contrast on the shaded side. Post the sheet.
4. A yes settles edge, tilt and light. Then comes board r3.2 (item 1b), and item 2 writes the values into the recipe.

## Left, in order

### 1. R0 on board r3.1, full and compact
Lane: a review, Penpot
Passed on 2026-12-22 at 11:17 UTC. The points this page asked for beside the PASS:
- The wing at idle and in cruise: p95 0.25 and 0.29 over its lit pixels, measured on the passed frames. That is inside the 0.50 that the note to RL18 of 2026-12-22 gives the live reading; the 0.20 holds for every other rev part.
- Not settled: whether the lines in a front blade can be counted at 1 g of braking. r3.1 passed with `SHEET_ORDERS` 16, and at that value 70% of the blade falls under 3 px a fringe at 1 g. The board shows 0.58 g, where they read. See "Open questions"; only item 5 waits for the answer.
- The plates turn for the tyres only, as asked: the wing keeps its light in lateral G.

- Done: yes, 2026-12-22 11:17 UTC

### 1b. Board r3.2, the modern look
Lane: Penpot, a review
Asked for on 2026-12-22 by the plan for all dashes (`D:\FH6\orchestrators\reviewers\modern\MODERN.md`, this dash's page `dashes\isochromatic_load_path.md`). r3.1 keeps its R0 until Lead · Design has said yes to one picture, old above new:
- Lettering: IBM Plex Sans Condensed, gear 600 at cap 176 px, speed 500 at cap 88, scale figures 600 at cap 32, mph 600 in lower case at cap 28. RPM goes. The page still says Geist; `MODERN.md` dropped that family and gives this dash Plex. Check that the program draws these very weights (TY9).
- Tyres longer than wide: about 108 x 156 px in front, 132 x 172 px at the rear, round shoulders, one bright line where the road presses; the arms grow by about 30 px. So the contact fields and the sheet's load field are solved again.
- The slab's light as look test 4 settles it, the window under 0.05 on the faces.
- TJX's white pearl logo in the brand zone (`D:\FH6\shared\logos\tjx\tjx_dial.png`, 28 px high, light about 0.60 and at most 0.75), no Porsche.
- The OLED-black ground over a dimmed car display (`reviewers\dimmed\README.md`), and the step to the shift: at least 4,000 px change by 1.5:1 against the last frame before it (RL12, `check.py board --before`).
Done when: Lead · Design says yes to old above new, and the modern rules TY1 to LA7 are answered.
- Done: no

### 2. The clear sheet in Blender, with its wear map
Lane: the 3070, a review
The outline comes from item 1b; look test 4 settles edge, tilt and light. A tilted slab shows its wall on the driver's side (33 px at 12 degrees: 6.9 px), so set the top outline in by that much there, or it outgrows the board. ComfyUI tiles are allowed again since the seam fix is on `main`, and A12 wants the 1024 px base beside the master. Take the lane once: first the wear map, then body, wings and rollers in one scene under the three keys, with the emission pass. What must no longer read flat: the cut edges, the milled steps, the tyre blocks, the rollers. One row to Tools · Asset check covers all of it, with the FG answers and the FG1 sheet; then Lead · Design's look check.
Done when: `VERDICTS.md` has PASS for both, the look check is yes, `measure.py` finds 2.5:1 or better at every point of the plate's outline (or the lower limit Lead · Design allows on the shaded side), and beside the ring photo and the film stills at one size no part reads flatter.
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
