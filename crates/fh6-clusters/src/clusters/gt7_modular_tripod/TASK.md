# Gt7ModularTripod: task

## Now

- Stage: plates
- Board r5.1 passed its R0 on 2026-12-22 at 07:09 UTC, and plate v3 may go. r5 was held at 06:42.
- Plate v3: five look tests are posted. Look 5 (08:48 UTC) has the final light and the garage made in ComfyUI, and the chat chose masters at 3x. A soft streak still runs between 80 and 100, one beside the 5, and one in both upper corners of the page window. No full render is posted.
- Pushed (PR 149, `ba7730af`, 09:12 UTC): the code of both views and the six pages, its tests, and the recipe of plate v3. GitHub's check is green on that head (run 51019285839): fmt, clippy, all tests, `dash_gates`. No render of this code is posted, and goldens and live bench are still to do.
- The runtime plates on the branch are still v2 (`4d28de08`). At 09:34 UTC the chat committed its own README, HISTORY, RESEARCH and three pages there (`872a7309`): whoever merges second joins them with these by hand.
- The compact layout is drawn: six states inside the GT-R's own binnacle at real size, posted at 09:50 UTC (`D:\FH6\dashes\gt7_modular_tripod\boards\compact\sheet_gtr_1to1.png`). Its R0 was asked at 10:03; no answer was on file at 10:06.
- Measured on GT7's own stills on 2026-12-22: ten details in which r5.1 differs from GT7 (item 1; [AGENTS.md](AGENTS.md), "Who you are"). Two change the plate: the dials' sweep and the red tile.
- Needs: a review, then the 3070, then Penpot, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 and again on 2026-12-22. The older ones are in `D:\FH6\dashes\gt7_modular_tripod\archive\pages_2026-12-21\`.

## Next action

Send Lead · Design one sheet before the full render of plate v3: r5.1, r5.1 with the details of item 1, and GT7's ref_12, side by side at one dial size, in cruise and at the shift, with questions 1 to 7 in the same request. The pair posted at 09:16 UTC, `D:\FH6\dashes\gt7_modular_tripod\renders\plate_v3\look5_vs_gt7.png`, has the two ends of it; draw the middle one from `gt7mt_board_r51.mjs.txt`. That needs no lane. The sheet and the request file prove it.

## Left, in order

### 1. One sheet for the measured details (r5.2)
Lane: a review
Changes the plate: the sweep at 270 degrees from 225 (`SWEEP` in the recipe, `START_DEG` and `SWEEP_DEG` in `geom.rs`); a red tile bright enough for a black digit. Live only: the strip's start at 0.86; a run that turns from red to lilac; speed and gear in one wide face; the hairline with three ticks between the numerals; tach numerals at cap 26; printed red on the band from shift to limiter; the pedal bracket between bar and page with three marks; ten fine ticks on the boost gauge's vacuum side. Ask for the word on AGENTS.md's unlogged departures in the same request.
Done when: Lead · Design has answered each point yes or no, and each yes is in the board's source with r4's limiter box unchanged.
- Done: no

### 2. Plates v3, to the film's bar
Lane: the 3070, a review
The garage is made (ComfyUI, since look 3). What is left is one job for both views, the box and the red tile. Cure first what the Blender plan lists: strips behind the numerals, and dial windows without depth. Take in Lead · Design's two fixes of 2026-12-16: a turned streak along the lip, and a roll-off that starts early enough that no pixels pile up under the cap.
Done when: a sheet with the film still, a photo of turned steel and our crop at one scale is posted, and Asset check and Lead · Design pass the plates.
- Done: no

### 3. Take the answers into the code
Lane: none
The code builds and its tests pass on GitHub. Two of them carry GT7's name and hold our values: `the_alert_progress_is_gt7s` 0.93 and `the_dials_turn_gt7s_276_degrees` 276. Set them to the answers of item 1. For a limiter of 8,000 (shift 7,760) a start of 0.86 gives 0.300, 0.577 and 0.761 at 7,000, 7,300 and 7,500 rpm; at 270 degrees 67 mph on 200 is 90.45 degrees past the start. Add one test: each band ends within 1 mph or 100 rpm of the packet's value. Check the four live fixes by the blur gate: the LAP gap on its red tile and the gear+1 digit at 4.5:1 (both were 3.9; the code has darker tiles), the G figure one step heavier (4.4), the G ring labels at 0.60 (1.9). Once PR 180 is on `main`, add the dash to `common::face_light::supported` and to its test's `LISTED` (Coordinator, 09:07 UTC).
Done when: the tests hold the answers of item 1, and GitHub's check is green on the pushed head.
- Done: no

### 4. Both views over plates v3
Lane: the 3070
One export with every state and page of both views. Look at the speed scale too: it grows when a car's gearing is learned, and its numerals must not slide in the middle of a pull.
Done when: the export matches `r51_cockpit_sheet.png` and `r51_hood_sheet.png` with each yes of item 1, speed and gear read over a white bonnet, every part shows a real value or is hidden, and the direction check beside ref_12 is posted.
- Done: no

### 5. The compact layout
Lane: Penpot, a review
It is on a board, and its R0 was asked on 2026-12-22 at 10:03 UTC. Once it passes, its plate goes into the one job of item 2.
Done when: the layout of the shared rules for small binnacles has passed on the board and is in code.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the held limiter passes the flash audit over 21 frames or more with only the tip flashing; no band ends more than 1 mph or 100 rpm from its figure in the sequence; 8 blind frames read right; a car with no shift cue and top gear behave; the bench is inside the budget; goldens match twice on WSL.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: `HANDOVER.md` lists every departure with Lead · Design's answer, every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED Gt7ModularTripod` is posted.
- Done: no

## While you wait

- Take the full `RESEARCH.md` by path from `ad1b3951`, add the measurements as section 12, and correct section 1, point 11: the digit in the red box is black. To repeat them in ref_03, 06, 10, 11 and 12 (1920 x 800): tach centre (1408.0, 553.1), speedometer (512.0, 553.1), outer radius 172.2 px, 0 at 225 degrees clockwise from 12 o'clock, 1 px is 1.393 px at 4K.
- Give the strip's start its own constant in `rev.rs` (it reads the token `stage3`, which other dashes share), so that question 1 changes one line.
- Write the hairline, the three tick lengths and the printed red in `dials.rs`, ready for the answers.
- In the recipe, raise the frames of the logo, odometer and drivetrain windows to 3.3 px and move the garage's tubes off the numerals; a CPU draft at 16 samples shows both.
- Lay the real ring that look 4 was judged by (a Lexus LFA's) beside film still 03 and our crop at one scale, for the FG1 sheet.
- Look for one video of GT7's Normal View at 60 frames a second and count what no still shows: how fast the strip blinks at its top, and what the dials do in the first second of a race.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| 1. The strip's start: 0.86 of the shift point, as GT7's stills show, or 0.93 as on the passed board? `Gt7HoodPro` and `Gt7CockpitPro` use the same 0.93. | Lead · Design | 2026-12-22 |
| 2. Speed and gear in one wide face? The passed boards have Michroma beside Orbitron 800. | Lead · Design | 2026-12-22 |
| 3. The sweep at 270 degrees instead of 276? It changes the plate's track and lips. | Lead · Design | 2026-12-22 |
| 4. A black digit on GT7's red (5.0:1) instead of a deeper red under the white one? | Lead · Design | 2026-12-22 |
| 5. Printed red on the band at rest, from shift to limiter, at a luminance of 0.10? r3 passed with no red at rest; TJX's override names a red arc from the shift zone. | Lead · Design | 2026-12-22 |
| 6. The steering dot back above the strip, in white? In GT7 it shows the steering angle, and `steer` is a verified field; the rev-limiter audit took it out with the lamps. | Lead · Design | 2026-12-22 |
| 7. The tyre block that TJX's override names: a page of its own, or dropped for good? | Lead · Design | 2026-12-22 |
| 8. What turns the panel's pages? The code has a saved setting and one jump, to BRAKE on a locked wheel. Is that enough, as the game sends no D-pad? | the coordinator | 2026-12-01 |
| 9. Does the computed matrix meet the rule of one own ComfyUI texture per dash? Asset check accepted it for the plate. Plate v3 now mirrors a garage made in ComfyUI: does that settle it? | Lead · Design | 2026-12-16 |
| 10. When are the slip, kerb, fuel, distance, handbrake and lap fields checked in the real game? The throttle bar's red share waits for it. | the coordinator | 2026-12-22 |
