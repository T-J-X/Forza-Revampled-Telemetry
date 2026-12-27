# RattrapanteSector: status (2026-12-23 02:48 UTC)

Owner: the chat "Build RattrapanteSector dash", under Orchestrator · Hypercar (local_45070854).
**WORKING.** Branch `claude/dash-rattrapante_sector`, last push `2891e791` (00:32 UTC, with main a1e9726f), draft PR #143, worktree `Documents\fh6-worktrees\rattrapante_sector`. The recipe and the drawing for the new plates are pushed there (`7a4c9b01`), with Tools · Blender's film parts and sketch (PR 268, a7bc975c); four of the dash's tests stay red until the plates and the goldens exist. GitHub's check of that head (run 51209199785, 00:44): every job green but the dash's own tests, 603 passed and those 4 failed.

## Stage
**The metal comes again.** TJX's words on the Bugatti (19:52) hold for this dash too: beside the film it was evenly grey, its parts lay on nothing. Light, exposure and depth are made new in one scene; shape, parts, colours, lettering, layout and board stay as passed.
- Test 1 (20:31): dark metal with gleaming edges on a real dial. My answer beside the film: not yet as real.
- Test 2 (21:44): close. Movement, rim, turned dial and screws hold up beside the film (`renders\2026-12-22_film_look2\e_beside.png`); the bridge and the two arms are lit too evenly, 1.1 to 1.4 times against the film's 2.3 to 3.5.
- Test 3 (rendered 23:23): **yes, as real as the film, cockpit and hood** (Lead · Design, 23:42; `renders\2026-12-22_film_look3\review_lead-design\FINDINGS.md`). For the same final render: the hand's gold in the scene (done), and faces of the blue screws that catch a gleam (done; sketched on the processor beside photo 03: `renders\2026-12-23_sketch2\screws_beside_photo.png`). With the code: a light that runs along both hands and a short gleam on the blue one (written), the last shifts on the small dial as one soft trail with a glowing head (written).
- The final recipe is rewritten (one scene for every picture, nothing lifted afterwards) and its tests run; the clay model is `renders\2026-12-22_recipe_v3\clay.png`. The dash's code has the new dial, rim and shadows.

## Last verdicts
- Lead · Design, 23:42: **yes** for light, exposure and depth, cockpit and hood: "Render the final plates once and send them to Asset check."
- Project Lead, 20:01, Lead · Design, 20:06, Asset check, 20:16: no for the light before that; shape, parts, colours, lettering, layout and board stay passed.
- R0 board v4.1: **PASS** (16:00). Scrim & dash fit: yes to the case of its own.

## Waiting for
- The graphics card: the final render (27 scenes, about 25 min) stands in its line since 00:24 with merge priority, program `60f63cd299189ee2`. Lead · Efficiency orders the line since 00:15 (real merges, runs over 90 minutes, then the eight); at 00:40 it stood in place 14.
- Coordinator: the weight 800 of Jost comes with PR 243 (`82d60ae4`), merges on 2026-12-23; I take it through `main`.

## The final render, first run (02:23 to 02:25 UTC): stopped at the right blade spring
11 of 27 scenes are done and stay (plate, baton, both hands, setting, crystal, teeth, pins; the scenes are skipped when nothing in them changes). `blade_r` came out black, `blade_l` nearly, and half of both arms: in `scene.rs` `Piece::round` gave the arms and the blades `dial_ring` as a neighbour, a closed ring from radius 497 outwards at the dial's height, and they lie 11 px under it. The look test had the real dial with its opening, so it did not show there.
Fixed (`3d15433e`): arms and blades get the dial with its opening; the test `nothing_unseen_lies_over_what_shows` holds it. Card job 1 (02:47, program 7b4f0f44b44f90ee) renders the last 16 scenes.
Found on the finished ones at 1:1 and fixed (`08a1e9c2`, pushed 02:48): (1) at the light from the side (-180 degrees) the gold and blue facets mirror the lamp, the file clips at white and they turned grey: batons, hands and the gear's frame now render 2.5 to 5 stops darker and are shown at the same exposure, a clipped channel comes back from the others by the metal's colour; (2) the gear's frame at -110 and the batons at -180 had p95 .33: where more than a twentieth of a still part is over .195 it now rolls off earlier; (3) the case's picture showed two px of the wheel under its foot: cut. Card job 2 (queued 02:48, program aba165685aeb2d98, `final_v3b.sh`) renders those 8 small scenes again and writes every picture anew.

## New letters (Project Lead, 01:32 and 01:55 UTC; binding list `D:\FH6\orchestrators\reviewers\modern\FACES.md`)
Gear Jost 600, cap about 186, warm white, 12 px clear of the window's setting, the 10 smaller (about 150); speed Jost 600, cap 96, with `set_figures()` instead of `.tabular()`; mph Jost 600, cap 26; the dial print stays Jost 800. A new gear stands whole and still on its first frame, the old one gone on that frame (own entry code goes out). Waits for PR 277 on main (`set_figures()`, `stretched()`). Show old above new with the stage 4 request, no request of its own.

## Next step
1. The final plates, once. Then, in this order, from `renders\2026-12-23_final_plates\scripts\` (copies; they run from `%TEMP%`): `after_v3.sh` (every picture measured, photo sheet, gate, pre-check), `final_look.sh` (the program's pictures, the sheets beside the film), `faces_v3.py` (light over each face), `docs11.py` once (the dash's pages), `METAL` in `mod.rs` from the last line of `measured.txt`, the dash's tests, commit, push; the row for Asset check, the row for Lead · Design's stage 4.
2. The direction check (cold reviewer once), the orchestrator's look check, GPU time, goldens, live bench, gate, panel, merge.

## Known problems
- None that holds the work. GPU time with the dial that fills the case, measured alone on the card at 23:23 with stand-in pictures of the final size: cockpit 0.195 to 0.341 ms, hood 0.131 to 0.225 ms (limit 0.5).
