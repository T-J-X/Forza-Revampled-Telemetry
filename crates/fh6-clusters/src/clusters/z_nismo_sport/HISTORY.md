# ZNismoSport: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
TJX asked for Skyline and Nismo twists, "some retro and some modern" (CATALOG.md brief). The code re-cut added this dash as catalog row 68, build #57, Retro category, Modern Digital 2027 family, cockpit, with its scaffold module and an empty recipe `tools/asset-forge/src/recipes/z_nismo_sport.rs`. Evidence: commit `2d1f114a`.

### 2026-11-28 · Pre-build kit
The pre-build batches (pull request #18) made the kit: `hooded_pod_170` and `pod_crystal_170` sprites (three light keys each) and the computed `crackle_black_paint` and `dash_top_leatherette` surfaces, with `manifest.json`, `README.md` and `sheet.png` in `assets/clusters/z_nismo_sport/prebuild/`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3), `ecc75e5e` (batch 3b re-render).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote `RESEARCH.md`: the RZ34 TFT meter in its three modes and the three pod gauges from Nissan's press kits, manual and Japanese catalogue, the Retro OSD key proposal, the tach and pod maths, replacements for turbo speed and voltage, and four LIBRARY GAP lines. It found the kit's crackle paint and chrome-ringed cowl wrong for this car. Evidence: commit `017ee1a9`.

### 2026-11-28 · Pre-research corrections swept into the brief
The catalog brief and `spec.md` gained the "Checked by pre-research" paragraph (red start at noon, idle lower right, modern period-style pods, no crackle paint, 9-speed automatic). Evidence: commit `f21404ad`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Nothing local to copy: no thread, branch, board, master or render existed for this dash. `D:\FH6\dashes\z_nismo_sport\` holds `research\` (copies of `README.md`, `RESEARCH.md`, `spec.md`), `renders\goldens-main\` (the four scaffold goldens from `main`), and empty `boards\` and `masters\`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\z_nismo_sport\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\z_nismo_sport\research\references\`, and everything else to `D:\FH6\dashes\z_nismo_sport\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_z_nismo_sport_hooded_pod_170`, `hero_prebuild_z_nismo_sport_pod_crystal_170`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 to 2026-12-22 · Pods v4, v5 and v5.1, and a ruling that turned round
The build thread wrote the recipe (plastic grain from ComfyUI, three hooded pods and the hub from Blender) and made three rounds of the pods. v4 (`20d4b316`): hoods too thin beside `ref_01`. v5 (`d719d09a`): Asset check PASS; Lead · Design sent it back on two shapes, the hub down to 20 px and the hoods down to 4 and 8 o'clock. The thread's own request had called the real hub "about 0.2" of the face, read by eye. v5.1 followed the two sizes and stood in the card's line until 17:58 UTC. On 2026-12-22 the photo was measured: a hub of 0.31 of the face and hoods that end near 2:35 and 9:30. Lead · Design took both sizes back (no. 190 and 191). v5.1 was never sent, because its hoods cover the upper print. The next step is board R5, not another render.
Lesson: a review request carries the measured number and its crop, never a size read by eye.

### 2026-12-22 · Board R5
TJX typed "start board R5" in the build chat. The board was drawn from sizes measured on `ref_01`, `ref_02` and `ref_15`, with one script that measures photo and board in the same steps: 18 sizes, all within 3%. New against R4: the uneven rev scale, the pods with two rings and hoods that leave the print free, the Z's six-sided housing round the screen, the trapezoid row, grooves that fill with white light, twin-gauge needles that stop before the figures, the logo in the centre in the Z's chrome and the name at the "nismo" place, colour options for needles, faces and light, and the limiter as one strobe of 30 x 9 px.
Found on the way: the numbers in `SKILLS.md` had taken the pod's radius 3% too large; the kit's `DialMode::Track` does not fit this car. A gap check (`gaps.py`), written because the wordmark stood 2 px from the 6, found five more places under 10 px. The first drafts had logo and name the wrong way round against Lead · Design's ruling of that morning; the dash's own page would have said so.
Lead · Design passed it (v11) at 21:55 with eight times yes, and wants the next picture in mph, doubled pod figures for strong cars and a far blacker housing. In the same hour a second look at the photos found the red zone too short: on both cars it runs to the end tick at 8,500, on v11 it stops at 8. v13 has it right.
Evidence: `D:\FH6\dashes\z_nismo_sport\boards\r5\v11\` and `v13\`, `review_lead-design\FINDINGS.md`, request `20261222-2142_ZNismoSport_board_R5_R0.md`, Penpot page `07 · ZNismoSport`.
Lesson: read the dash's settled decisions again before the board is called finished, and measure the gaps as well as the sizes.

### 2026-12-22 · The housing as one lit scene, and board picture v14
TJX, typed in the Retro orchestrator's chat at 22:12 UTC: "start ZNismoSport blender round now". The housing is now one Blender scene in `tools/asset-forge/src/recipes/z_nismo_sport/housing.rs`: the leather dash top, three hooded pods with their hubs, the metal line, the black wall and the lens rim, built to board R5's measures and lit by the shared film rig. The light that the tach's ring throws on the metal is a layer of its own, so that it can follow the live colour. The old pod script and its ComfyUI grain left the recipe (the grain looked blobby beside `ref_12`); they stay in Git at `7fb10d4f`. No picture has come out of Blender yet: look test 1 waits for the card, so light and material are not judged.
Board picture v14 has Lead · Design's points of 22:19: mph with a psi and an hp face, doubled figures for a strong car, clearer needles, the red zone at 0.4 past the limiter, room for gear 10, and the first word of four long wordmarks. TJX's own pearl logo took the Porsche's place in the picture (TJX, 21:52 UTC). The rev needle reads 3.1:1 at its tip and 3.5:1 in its middle in a zone of 40 x 40 px; v13 read 2.6 and 3.0.
Evidence: commits `95206da0` and `421ad243`; `D:\FH6\dashes\z_nismo_sport\boards\r5\v14\` (`measure.txt`, `gaps.txt`, `check\`), `logos14\`; look test in `renders\2026-12-22_look-housing-1\`.
Lesson: a contrast figure for a thin needle depends on the size of the zone it is read in, so write the zone beside the number.

### 2026-12-22 · Correction: v13's needle figures
The entry above gives v13's rev needle as 2.6 and 3.0. The 3.0 came from a zone of another size. In the same two zones of 40 x 40 px v13 reads 2.6:1 at the tip and 2.2:1 in the middle, and v14 reads 3.1:1 and 3.5:1 (measured again at 23:08 UTC).
Checked at the same time: the final board script draws the v14 cruise picture without one pixel of difference; 56 glance zones in the seven standard states say yes and none says no; shift and limiter stay apart in protanopia, deuteranopia, tritanopia and in brightness alone.

### 2026-12-22 · The logic of needles, faces, row and figures, ahead of the plates
The look test waits for the card, so the parts that need no plate were written, each without a painter and with its tests at 60, 120 and 144 Hz: `needles.rs` (the rev needle rests on its peak only while the engine shakes by less than 1.2 % on the limiter, and follows a deeper bounce; the pods' needles run like a meter stepper, 600 degrees/s at most; the start sweep), `faces.rs` (the pods' faces for psi or kPa and hp or kW, and the doubled figures for a strong car), `row.rs` (the shift row and the one strobing core) and `readouts.rs` (speed, pedals, tyres). 42 tests of this dash pass.
Two things the tests found: after a jump the rev needle had forgotten its peak and fell on the next frame; and the strobe ends one frame after the review's upshift, not on it, because 8,600 of 8,700 rpm still counts as on the limiter in the kit.
The board's opacities mix encoded values and the kit mixes light: 0.55 on the board is 0.27 of the light. `row::board` turns them over.

### 2026-12-22 · The screen drawn in code, ahead of the plates
`mod.rs` is no longer the scaffold on this branch. `screen.rs` draws what board R5 has as light or print on black glass: the shift row with its mirror images, the dial with grooves, red zone, marks and figures, the rev needle, gear and speed, and the twin gauges. Every size and level comes from the script of board v14; blurs were fitted to the kit's falloff on the CPU (the row's glow within 0.01 of the board, encoded). The ring, the flare, the logo and the pods wait for their plates (the shared rules, section 3), and so does a render beside the board: nobody has looked at this drawing yet.
`row::board`, named in the entry above, now lives in `ink.rs`; the pods' needles and the start sweep moved from `needles.rs` to `pods.rs`.
New tests drive the whole dash on a device that draws nothing: every part stays on the black glass over the review sequence and with every figure at its widest, the first frame stands on the live values, a held packet comes to rest, and the core follows the driver's limiter style.
Lesson: the kit has no outline for text, and its boldest synthetic weight adds under 1 px at these sizes, so the black edge round a figure takes four copies.

### 2026-12-23 · Two faults, one found by GitHub's gates and one by Blender
**A change of car could stop the overlay.** `dash_gates` on `937677e8` panicked in `screen::dial` ("min > max"). While the scale glides to a new shift point it kept the new car's last tick beside the old car's shift, so from an engine that shifts at 15,000 to one that shifts at 7,000 the scale ended before noon and `clamp` stopped the program. The scale on its way is now a whole scale of its own (`GlidingScale::update`), the drawing uses `max` and `min`, and a limiter counts for at most twice the shift. New tests: `every_frame_between_two_cars_is_a_whole_scale` and `a_change_of_car_on_the_move_is_drawn_whole`.
**Look test 1 stopped after 2 seconds.** It had waited 1 h 33 min for the card. The height at the end of each pod's hood was no number: the sine of pi is a hair under 0 in `f32`, and a power of that is NaN, which the scene's file holds as `null`. The recipe has a test for it now, and `check_look.py` beside the look reads every number before a look goes in line. The mended look went back in line at 00:03 UTC.
Lesson: a dash's own tests drove one car only. The gates change every field of the packet, so a test that changes the car belongs to each dash with a moving scale.

### 2026-12-23 · The housing's light, settled on the processor
Look test 1 came out of Blender at 00:17 UTC. Its shapes held; its light was wrong: the metal line burnt out at 1.0 while leather, hoods and rings stayed 4 to 19 times darker than on Nissan's photos. The card's line was 16 jobs long, so the light was settled without it. A preview on the processor (`D:\FH6\dashes\z_nismo_sport\renders\cpu_look.py`) reads 1.07 of Blender's own pictures of look test 1 in the middle, half of all zones 0.79 to 1.28. With it: panes in place of the film rig's lamps, leather with slanted pebbles, a lens rim that catches the light, darker rings, real matt black on the pods' faces. On the last picture that was looked at (`2026-12-23_look-housing-4\c1_beside_real.png`) 12 of 17 zones stand within a factor of two of the photos; the rings were too pale, the leather too rough and the hoods' sides black. The scenes with those three changed wait for the card as look test 2.
Not judged: any of it in Blender, and beside the film.
Lesson: compare the grain and a cut across each edge with the photo at the same size before a look goes in line. A picture of light levels alone had hidden all three.
