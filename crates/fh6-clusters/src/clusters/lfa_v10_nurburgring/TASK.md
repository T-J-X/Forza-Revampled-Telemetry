# LfaV10Nurburgring: task

## Now

- Stage: board
- On `main` the code is still the scaffold. The branch (`737a6434`, 2026-12-22 09:12 UTC, draft PR 152) holds the board's records, sections 11 and 12 of RESEARCH.md (the real meter measured on the photos, and the housing), the recipe with the measured ring, and the logic with its tests: `scale.rs`, `revs.rs`, `motion.rs`, `readouts.rs`, and since 09:12 the choice of face (SPORT or AUTO). Nothing draws yet. Tests and release tools build on GitHub (`gh-check.sh`), not in the PC's build line.
- Board v3.3 passed R0 with orch-supercar and with Lead · Design on 2026-12-16 (11:38 UTC).
- Board v4 redraws both faces, the ring and the side gauges to those measurements. Its drawn display is finished in all 25 states, and so is the compact layout (posted 07:48 UTC: gear 15:1, speed 12:1 in the GT-R). Newest post: 09:54 UTC, `real_vs_board_photo_fixes.png`: SPORT and AUTO beside the photos, with the ring's marks lit white at rest. It is not filed.
- The ring waits for look test 3, in line for the card. Look test 2 had the right form (steps, crest, lugs with pipes) and was refused for its finish: metal too warm, steps too dark, grain that breaks the inner bevel into lines, a hard black outline round the lugs.
- The plates of 2026-12-16 are refused and archived: the ring is a flat washer, and the paper shows a wristwatch.
- Needs: the 3070, Penpot, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `533f14de`. The old ones are in `D:\FH6\dashes\lfa_v10_nurburgring\archive\pages_2026-12-21\`.

## Next action

Run ring look test 3 on the local lane through `gpu-lock`: neutral metal, six steps at 0.10 to 0.17, no turning lines on the inner bevel, no outline round the lugs. Put it over the states with `compose_v4.py` and hold it beside `ref_13` and `ref_15` at one ring size, by the five lines of "You send it back when" in [AGENTS.md](AGENTS.md). Fix what fails together with the list of item 1, then file v4, cockpit and compact, once. The ring is a picture for the board here; the plate comes after the board has passed.

## Left, in order

### 1. Board v4: everything the eye can settle, in one round
Lane: the 3070, Penpot, a review
The rev limiter stays as on v3.3, but with a steady gear (general rule D of 2026-12-22). Drawn already: the long needle, black numerals in the bath, dots at 100 rpm, the full red sector, the car's own side gauges, the logo zone, the trip and race pages, Dim and Dark, the compact layout.
Ruled for this board:
- the ring of v4 stands: 540 px across with 43 px of metal, its centre 40 px higher. It still fits the envelope and is the real ring's share (Lead · Design, 2026-12-22, no. 159);
- one mark of the ring stands for one step of the scale on every car: 30 degrees for 500, 1,000 or 2,000 rpm, with the top numeral two steps below the scale's end and the knee four steps below that. The numbers then always stand at the metal marks, as on the real meter. The 10,000 rpm scale stays as it is (Lead · Design, 2026-12-22, no. 160);
- in the bath the numerals are black with the white outline, as on `ref_14`. At the shift point the red face is the message and nobody reads the scale; gear and speed stay white (Lead · Design, 2026-12-22, no. 161);
- the numerals of the white face keep the car's own weight, version A of v4 (Saira 500, 30 px high). Needle and marks carry the glance; the heavy face is no longer an LFA (Lead · Design, 2026-12-22, no. 162);
- in the menu the side gauges go out first, then the ring moves, as on the real meter (Lead · Design, 2026-12-22, no. 164).
At the glance size the numerals of the white face read 1.6 to 2.0:1 and the black ones in the bath 1.6 to 2.3:1. Both have their yes at that, so the 2.5:1 for printed text does not send them back.
Still to put on it:
- the ring of look test 3: six steps, lugs 10.8 px wide, the pipes lit in the real pattern, the face's light in the barrel;
- that ring at the levels it will ship with, a base of 0.30 and highlights of 0.75, and the print outside the white face at 0.60. The answer is yes, with photos `ref_01` and `ref_13` named in the request; Lead · Design confirms it with the R0 of v4 (Lead · Design, 2026-12-22, no. 163);
- 9 and 10 in Dark, which vanished on the lit red at 07:32: read them again on the newest states;
- the needle 9, 12 and 3 px wide at the gear, the disc's edge and the tip (v4: 4.6, 9.2, 1.4);
- "x1000 RPM" in SPORT too: v4 prints r/min beside MPH;
- a frame of a 7,050 rpm car on the scale law above, one of the menu with the side gauges out, and the logo zone with a square badge and with the name TJX.
Done when: orch-supercar and then Lead · Design pass it in one request, the open question below is answered, and glance, static and flash are measured again on the 540 px ring.
- Done: no

### 2. The plates, in one run
Lane: a build slot, the 3070, a review
The recipe has the measured form already: give it the metal and lights of look test 3. The dash's ComfyUI plate is the cabin that the ring mirrors, as on `ref_15`. Stop looking for grain seeds. Make the picture at 1024 px without the seam repaint, or after the fix is on `main` (Lead · Design, 2026-12-22, no. 165); the fix is there since `c8eb8d7b`. So the paper grain (`PAPER_GRAIN`) goes out of the recipe. Render the ring's three keys, the lamp plate and the screen-light plate in one session, and file them with the cabin in one row. Post P3 and P4. Commit only the dash's own folder and recipe: the worktree also holds changed shared ledgers that stay uncommitted.
Done when: all three keys measure what R0 passed (0.30 and 0.75, or 0.20 and 0.35 without that yes), Tools · Asset check passes every plate, and then Lead · Design passes them at 1:1.
- Done: no

### 3. Time the real motions
Lane: research
Find an owner's video at 30 fps or better: the slide (the code has 0.9 s, chosen), the start-up, AUTO to SPORT. Find the NORMAL and WET faces, the idle rpm, and page 71 of the manual on Rev Peak.
Done when: each is in `RESEARCH.md` with its source, or marked not found.
- Done: no

### 4. First build, with the Face light and OLED care
Lane: a build slot, the 3070
Replace the scaffold on top of the three modules: both faces, the needle, the ghost, the four rev states, the side gauges, the slide, the logo zone, the compact layout. In the same build: Face light from `common/face_light.rs` (PR 180), with this dash in its `supported` list so that the OSD shows the row, pixel orbit, idle dim when parked, and the roots of the side gauges' fill bars faded (0.749 and static on v3.3). Tests for the mark pattern and for no shift cue in top gear.
Done when: `mod.rs` has no `Scaffold::new`, `cargo test -p fh6-clusters lfa_v10_nurburgring` passes, `02_mid_cruise` matches the board, and the static read passes in Real, Dim and Dark.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Update the telemetry matrix row.
Done when: `dash_gates`, the flash audit (21 frames or more), the blind read and the live bench pass, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a panel seat, a review, a build slot, WSL goldens
Done when: every closing line is answered, the panel's confirmed findings are fixed or reported, and `MERGED LfaV10Nurburgring` is posted.
- Done: no

## While you wait

- Give `scale.rs` the scale law of item 1 and one test: with every top numeral from 4 to 16, each printed number stands within 1 degree of a mark on the ring. By today's formula only 4, 8 and 16 pass.
- Ask the coordinator for this dash in `review::RACE_PAGE`, so that its review states also run in a race. It has to be there before the goldens.
- Take the learned peak-power rpm out of `scale.rs`: the top numeral is the scale's end minus two steps (Lead · Design, 2026-12-22, no. 275), so this dash needs no learner.
- Correct RESEARCH.md 4.2: the needle's lag is 16.7 ms, not 105. The kit's `T` is a full period, so the lag is 2 x 0.75 x 0.07 / (2 pi).
- Prepare the sheet for Asset check: `ref_13`, `ref_15` and the film's aluminium still at one ring size, with a place for `ring_0`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The levels of no. 163 (print outside the white face at 0.60, metal at 0.30 with highlights at 0.75) have their yes. Are they confirmed on the finished board? | Lead · Design, with the R0 of v4 (item 1) | 2026-12-22 |

## Recovered branch checkpoint (historical, not an active ruling)

The current task and Lead · Design rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; old pending questions or instructions are not reinstated, and no visual acceptance is implied.

### Recovered section 1

````markdown
## State on 2026-12-22, 11:20 UTC

Stopped on Lead · Efficiency's "save state"; carry on after its ring (13:00 UTC or later). Chat "Build LfaV10Nurburgring dash" owns the dash (orchestrator orch-supercar), branch `claude/dash-lfa-v10-nurburgring-e63f20`, draft pull request #152. Checks and release tools build on GitHub (`gh-check.sh`).

**Board v4 is ready for its R0** in `D:\FH6\dashes\lfa_v10_nurburgring\boards\v4\`: full layout (25 states) and compact layout (8 states), with ring look test 2 as a declared stand-in. Sheets: `v4_real_vs_board.png`, `v4_states.png`, `v4_numerals_A_B.png`; compact pictures in `compact\`. Working files are copied to `work\2026-12-22\` (ring look tests, cabin prompts, the recipe's working copy, the rev logic for the shared hold, the composed states in `v4\comp8\`).

Next, in this order:

0. **Read the specialist's rewritten pages first** (AGENTS, SKILLS and TASK of this dash, on `main` by then, else in the worktree `project-folder-org-7c7149`; the chat "Project folder organization", 2026-12-22). When they reach `main`, take main's copies and add this section to them. Their first find is question 160 below, with one test that proves it. They ask for one more picture in the request: the ring of look test 2 on board v4 beside `ref_13` and `ref_15`, all at one ring size. File v4 once, not in parts.
1. **File the R0** (request in `D:\FH6\orchestrators\reviewers\requests\`, row in `mail\orch-supercar.md`, doorbell; orch-supercar first, then Lead · Design). It answers questions 159 to 165 of `20261222-1040_open-rulings-2.md` and asks whether drawing code may start on BRIEFING's four terms:
   - 159, the ring at 540 px with 43 px of metal and its centre 40 px above the anchor: the real share of its radius.
   - 160, one mark of the ring is one step of 500, 1,000 or 2,000 rpm on every car: recommended, drawn (`gen_v4.mjs`, `CAR=` and `LAW=`, `laws.sh`). The review car's face does not change. The scale then needs no learned peak power. If yes: `scale.rs` follows.
   - 161, black numerals with a white edge in the bath: recommended; they pass now that the edge is as wide as the photo's.
   - 162, the white face's numerals: A at the photo's weight (1.5 to 2.2:1 at the glance size) or B, Saira Semi Condensed 900 at 36 px (2.5 to 4.0:1).
   - 163, print at 0.60, metal 0.30 with highlights at 0.75, marks lit at rest: photos 1, 13 and 3.
   - 164, the menu: the OSD already glides the whole dash aside for its panel, and no dash is told that the OSD is open. Recommended: no slide of the ring's own; otherwise the side gauges go out first, as drawn in `06_osd_ring_slide`, and the kit needs a flag.
   - 165, the ComfyUI asset is the cabin that the ring's metal mirrors; no paper grain.
   - Also: neutral satin aluminium instead of titanium; the needle stays blue on the red face; the steady red glow behind the gear on the limiter, keep or drop (rule D); the 12 marks under rule C; torque in lb-ft; the car icon on AUTO only; the compact logo under 42 px.
2. **Graphics card, one job of about 12 minutes** (cancelled at 11:15 with the save-state, so queue it again): six scenes of ring look test 3, then six cabin pictures at 1408x704, all in `work\2026-12-22\grain\seeds.py`. Judge them beside photo 13 and the film bar, put the winner's metal, lug and gasket numbers and the prompt into `recipe\recipe_wip.rs`, then into `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs`. The 4K cabin picture waits for Tools · ComfyUI's tile fix on `main`.
3. **Penpot:** v4 full and compact on page `07 · LfaV10Nurburgring`.
4. **Push the recipe**, wait for `ALL GREEN` (the commits since `1b459579` have not been checked on GitHub: the run of `225c3da7` was cancelled for the merges), render the plates at 2x in three keys, post P3 and P4, Tools · Asset check, Lead · Design stage 4.
5. **When on `main`:** `limiter_held` and `LimiterStyle` (the new `revs.rs` with 9 tests is in `work\2026-12-22\revs_hold\`), `FaceLight`, `Signals::trip` (replaces `Trip` in `readouts.rs`), keyline text.
6. **Visual code**, then goldens, gates, bench, handover, closing review, panel, merge.

Measured on v4 (stand-in ring): every live figure passes at the glance size down to 0.80 of full size (gear 13:1, speed 8:1), smaller openings take the compact layout; compact at the GT-R's 0.438x: gear 12.8 to 16.4:1, speed 10.9 to 12.3:1, all printed numerals 2.5:1 or more. Limiter flash: 29x29 px (compact 28x28), 10 Hz, no red. Dark: static p95 0.194.

Settled for the code:
- The ring's reflection of the face takes the lit state in both strobe frames; drawn from the live face it made the flash box 70x70 px.
- `review::RACE_PAGE`: yes from the coordinator (2026-12-22 10:59). One line in catalog order, the review race as it is, race goldens in the same run as the first goldens, the race page named in the matrix row.
- Carried: no shift cue in top gear or an EV, OLED orbit and parked idle dim from `fh6_core::oled_care`, a flash audit of at least 21 frames, the AUTO needle white or logged as D8, the `needle_dial.rs` request.

## State on 2026-12-01
````

### Recovered section 2

````markdown
### 3. Penpot board (step 2)
Create `07 · LfaV10Nurburgring` and draw, from photos 1 to 3, the SPORT white face (8 at 12, knee at 4, red sector 9 to 10) as the default and the AUTO face as a setting; the ring (Ø480, 24 px); the hubless line needle; the centre stack (speed, unit, rule, gear or R N D row, mode pill, stopwatch line); the side arcs with their replacements (RESEARCH.md §5); the Rev Indicator stages and the steady red band; the ghost after an upshift; the shift strip (the ring's slots, option A, or the shelf); the OSD slide to the right. Four review states and motion notes. Check AHP11 and a square emblem. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with both faces, the states and the real meter's moments, IDs are in README.md, and exports are in `D:\FH6\dashes\lfa_v10_nurburgring\boards\`.
- Done: v3.3 yes (R0 passed 2026-12-16, page `07 · LfaV10Nurburgring`); v4 no
````
