# HarmonographDrive: task

## Now

- Stage: plates
- Board r3.1 has R0 PASS, cockpit and compact (Lead · Design, 2026-12-22 09:32 UTC). r3.3 carries the three changes asked for, and its two additions, the throttle that opens the eye and the five short ghosts, got a yes at 10:20 UTC: `D:\FH6\dashes\harmonograph_drive\boards\r3_1_review_orch-reviewers\FINDINGS.md`. Wanted next: the first Blender look test beside the Newton & Co. photo.
- The look test is written and waits for the 3070: light passes for polished brass, and six trials of the studio panorama (`hd_parts.py` and `make_look.py` in `D:\FH6\dashes\harmonograph_drive\boards\gen\`). At 10:49 UTC the chat posted a light study of the brass from its own quick preview, `D:\FH6\dashes\harmonograph_drive\renders\2026-12-22_look-brass\light_study_1.png`.
- The branch holds notes only, 6 commits ahead of `main`: `263797df` on GitHub, and `074f21aa`, a merge of `main`, on this PC. New in its `RESEARCH.md`: the form of r3.3 (9.1), the line budget (4.6) and the reuse gate (8.1). `main` has the scaffold (`Scaffold::new`) and its four goldens. No asset, no recipe, no dash code.
- Measured for this page and in no request yet: 3rd gear turns 393 degrees while it is drawn, the pen's light stands at the wrong end of the line, crossings are 1.46 times as bright as the line (r3.1), the rods end at the bobs, and nothing hangs in a gimbal.
- Needs: the 3070 and a review, then a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 and brought up to board r3.3 on 2026-12-22. The branch has a `TASK.md` and a `README.md` of its own: join them at the next merge. The old pages are in `D:\FH6\dashes\harmonograph_drive\archive\pages_2026-12-21\`.

## Next action

While the look test waits for the card, draw the maker's sheet; it needs no lane. Row one: the seven figures as the passed board draws them. Row two: the same seven, tuned. Then the shift frame with the tuned 3rd. In a copy of `D:\FH6\dashes\harmonograph_drive\boards\gen\hd_r3.py` only the `k` that goes to `harmono` changes: 1st 4.969 (5:1), 2nd 2.992 (3:1), 3rd 2.018 (2:1), 4th 1.658 (5:3), 5th 1.345 (4:3), 6th 1.013 (1:1), reverse 4.977 (5:1, both swings the same way). Each then turns by 60 degrees or less while it is drawn. It would change a passed figure, so it is a question to Lead · Design and goes out with the look test. No plate waits for it.

## Left, in order

### 1. The look test, and the maker's sheet with it
Lane: the 3070, a review
Lay the look test beside the Newton & Co. photo at one scale, and send both sheets in one request. Beside the tuning, the maker's sheet shows what else a harmonograph maker would change on the passed board: the pen's light in the eye, crossings level with the line, rods of 20 px or more that run on below the bobs, a gimbal where each rod meets the rail, the two feet that hold nothing gone, and "one lobe a second" true in every gear because the law is divided by q.
Done when: Lead · Design has said yes to the brass and has answered each question of the sheet; under each of its figures stand p:q, the points counted on the picture and its turn in degrees.
- Done: no

### 2. The studio panorama
Lane: the 3070, a review
A dark workshop with tall windows, which brass, steel and glass mirror: this dash's one ComfyUI asset. Pick the best of the six trials, make it at 4096 px, and send it to Tools · Asset check the hour it is made. A master that has not passed may not go into the recipe.
Done when: `VERDICTS.md` has PASS for it, and its windows can be named in the brass at 1:1.
- Done: no

### 3. The machine at the film's bar (Blender)
Lane: the 3070, a review
One scene with every part of the Blender plan. The cockpit and the compact renders come out of it in one job; the lamp rings and the two strobe windows are light passes of their own. Look at both at 1:1 beside the Newton photo and film still 04 before you send them, with the FG answers.
Done when: `VERDICTS.md` has PASS on all three keys, Lead · Design's look check is yes, and beside still 04 and the photo at one size no metal part reads flatter.
- Done: no

### 4. Research left over
Lane: research
Find a photo of a trace on smoked glass, a harmonograph lantern slide or a smoked seismograph record: Lead · Design wants it with the plates, and there is no soot edge until then. Write "Housing in the wheel delete" and the golden dash notes into `RESEARCH.md`. Correct table 4.5: at `k` 1.048, 6th gear is no ellipse. Get a direct image of the benchmark figure RS.11169.
Done when: the sections are in `RESEARCH.md`, and both images, or the reason they cannot be had, are in `SOURCES.md`.
- Done: no

### 5. First build, both layouts
Lane: a build slot, the 3070
Not before the plates have passed. Put the drawing on the tested modules of "While you wait". Include top gear (`no_shift_cue`) and a car whose ratios are not learned. Check wheel speeds, clutch and drivetrain against the real game, or use the fallback of `RESEARCH.md` section 5. Update the telemetry matrix row.
Done when: `cargo test -p fh6-clusters harmonograph_drive` and `dash_gates` pass, and the first 4K render is posted beside board r3.3 (P6).
- Done: no

### 6. Verify
Lane: WSL goldens, the 3070, a build slot
One render set for all of it: goldens, live bench, flash audit, glance, and a low-rev, a high-rev and an electric car.
Done when: the goldens pass twice in WSL, the GPU stays under 0.5 ms, and only the two end pieces are flagged as `3 on / 3 off`.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
Done when: `HANDOVER.md` has both review sections with no open hardware gap, and the merge follows the shared rules.
- Done: no

## While you wait

- **`figure.rs`, maths and tests only.** Points from two phasors, the eye opened by the throttle, the slip turn, the five ghosts; the nearest p:q with q up to 3 and p + q up to 8, the turn held to 60 degrees, behind a switch until Lead · Design has answered. Tests: 5:1 gives 6 points, 5:3 gives 8, reverse 5:1 gives 4 inner loops; one cycle of phase moves q points; a throttle change moves the radii and nothing else; line and ghosts take at most 13,050 points in every gear. A build slot is needed only to run them.
- **The ratio learner and its tests,** on the review telemetry: a car with six gears, an electric car with one, a gear never held for 0.5 s.
- **A tuning table for real gearboxes,** from makers' published ratios: the 2021 911 GT3 first, because the board draws it with the GR86's, then a four-cylinder, a V8 and a V12. `k`, p:q, points, and the turn that is left. A close-ratio box can put two top gears on 1:1; that case has no rule yet.
- **The Newton photo in rod widths,** at 4x, for the Blender scene: gimbal, flange, clamp screw, slot, ring step. Known so far, in px: rod 9, weight 73, gimbal 38, a ring every 68 on the right rod.
- **The recipe's text,** `tools/asset-forge/src/recipes/harmonograph_drive.rs`: materials and parts from `hd_parts.py`, in the order of the Blender plan.
- **The FG1 sheet:** crops of the Newton photo and film still 04 at one scale, with the third column left for our render.

## Open questions

All for Lead · Design, on the maker's sheet of item 1. Until they are answered, the passed board stands.

- May the figure be tuned to the nearest p:q, with at most 60 degrees of the gear's own turn left in? `RESEARCH.md` section 4.5 turned this down because the counts jump from gear to gear. They jump on the passed board too, and there 3rd gear does not read.
- Which ratio does the caption print: the gear's own (4.97 : 1 in the GR86's 4th) or the figure's? The board prints 1 : 1.66, a number no driver knows.
- A black gimbal at the rail and rods of 20 px or more that run on below the bobs: yes or no, before Blender models them?
- The pen's light: in the eye, where the line ends, or at the outer end, where the passed board has it?

## Recovered branch checkpoint (historical, not a new approval)

The following records the original draft branch wording at `af4adfbd`. The current plan and gates above remain authoritative; verify any queued job, resource hold or claimed status before acting.

### Recovered passage 1

## State on 2026-12-16

- Thread `Build HarmonographDrive dash` open (orch-psychedelic), branch `claude/dash-harmonograph-drive-b08623`.
- Board r2 posted (P1, 08:52 UTC) at `D:\FH6\dashes\harmonograph_drive\boards\r2\`; R0 requested from Lead · Design. Penpot import waits for a seat.
- Next: R0 loop until pass, then stage 3 (Blender brass rail and bobs, U-channel; ComfyUI soot card), Asset check.

## State on 2026-12-22

- Board r3.1: **R0 PASS**, cockpit and compact (09:32 UTC). Its three small changes, the throttle rule and a trail that fits the kit go into r3.3 (`D:\FH6\dashes\harmonograph_drive\boards\r3\r3.3\`). The formulas are in [RESEARCH.md](RESEARCH.md) section 9.1.
- Next: the Blender plates (rail, rods, bobs, weights, channels, maker's plate, in polished brass) and the ComfyUI studio panorama that they mirror, as recipe `tools/asset-forge/src/recipes/harmonograph_drive.rs`; then Asset check, then Lead · Design lays them beside the Newton & Co. photo and the film stills. No kit code before the plates pass.
- Board r3.3 is posted and in Penpot (09:43 UTC); Lead · Design said yes to both of its additions (10:20 UTC).
- The plate recipe is written: `tools/asset-forge/src/recipes/harmonograph_drive.rs` with `parts.rs` (the meshes, 11 tests) and `studio.rs` (the workshop the metal mirrors, 5 tests). Every push to this branch builds `asset-forge.exe` on GitHub (`.github/workflows/check.yml`).
- Paused before noon UTC to save usage; go on when Lead · Efficiency rings after 13:00 UTC. The last commit is unfinished, and GitHub skipped it: brighter windows, darker oak walls and a yellower brass, measured on the Newton & Co. photo (glints 1 : 0.73 : 0.34, body 1 : 0.53 : 0.14). A quick preview gave 1 : 0.74 : 0.32 for the glints. The recipe's tests have not run on it.
- Next, in this order:
  1. Take `main`'s copies of this folder's pages (PR 193 brings fact-checked ones), then add this branch's changes to them.
  2. Run `cargo test -p asset-forge harmonograph`, or push without `[skip ci]` and let GitHub run it.
  3. Make the look test's files again with `make_look.py` (they still hold the old brass). Then queue the look test on the local GPU lane and the asset-forge build on the build lane; both places were given up for the pause.
  4. Lay the look test (each light on its own, six workshop pictures; `...\renders\2026-12-22_look-brass\`) beside the photo, settle the light and the ComfyUI seed in the recipe, then run `asset-forge --masters harmonograph_drive build --set harmonograph_drive` on the local GPU lane.
- Still open from step 1: the research checks, and a section "Housing in the wheel delete" in RESEARCH.md.

## Audit 2026-12-01

### Recovered passage 2

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` (no kit; other kits' matcaps and brushed steel, the blue-noise tile, `common/`, the hero library) and write it into `RESEARCH.md`. Send the `LIBRARY GAP` lines (brass bob, smoked-glass card, steel U-channel, optional pen nib) to the pre-build thread through the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: yes (RESEARCH.md 8.1, 2026-12-22); the gap lines are superseded by the approved plates, so none were sent

### 4. Step 2: Penpot board
On page `07 · HarmonographDrive`, decide RESEARCH §9: the rotary form, precession from tyre slip with clutch slip as the smear, k = r_gear ÷ 3.0, a taller card (at least about 165 px, 3:2), a white line on smoked glass, the interval caption, the ink-density model kept or dropped. Draw the 4 cockpit states as separate pieces with grip-is-stillness, the new card and the limiter in the motion notes; check the envelope, gear 10 and a square emblem (`AHP11`). Write the zone table at the top of `mod.rs` and the IDs in `README.md`; export to `D:\FH6\dashes\harmonograph_drive\boards\`.
- Done when: the page has 4 states and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: yes (board r3.1, R0 PASS 2026-12-22)

### 5. Step 3: ComfyUI
The studio panorama that the brass, steel and glass mirror (Lead · Design, 2026-12-22, instead of the soot texture): a dark workshop with tall windows, 4096 px.
- Done when: it has an `ASSETS.md` row, its windows can be named in the polished brass, and its master is in `D:\FH6\dashes\harmonograph_drive\masters\`.
