# SkylineR34Mfd: task

## Now

- Stage: plates
- On `main`: the scaffold, four scaffold goldens and the prebuild kit. Nothing of the design is merged.
- On the branch: the plate recipe for board v4.1 with 7 tests (`26dd9fec`, 2026-12-16 12:02 UTC). The cluster code there is still the old v3 layout of 2026-11-29 (`e5f462b9`).
- In the worktree slot-5-r34, not committed: the recipe with four plate faults fixed, and the sprites rendered from it on 2026-12-16 17:55 UTC. In all 49 files wait there; commit them first, without the shared ledgers under `assets/`.
- Board v4.1 passed R0 (Lead · Design, 2026-12-16 09:10), with a cold reviewer and colour-vision check. The plates have not been to Asset check, and these would not pass: held against the real unit on 2026-12-21, the panel's grain is turned by 90 degrees, the joystick has a knurl that neither the car nor the board has, and the dial wells are missing.
- The chat stopped on 2026-12-16 at 17:56 UTC with the weekly usage. Nothing runs for it now.
- Needs: nothing to start the board; then a Penpot seat, a build slot, the 3070, WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 from `26dd9fec`. The old ones are in `D:\FH6\dashes\skyline_r34_mfd\archive\pages_2026-12-21\`.

## Next action

Commit the 49 files in slot-5-r34 first, with explicit paths and without the shared ledgers under `assets/`. Then draw the V-Spec's bent rev scale for board v4.2: copy `D:\FH6\dashes\skyline_r34_mfd\boards\v4\gen4.mjs` to a new folder `boards\v4.2\`, give the rev counter the scale of AGENTS.md ("The V-Spec's rev scale bends") and render `02_mid_cruise`. Proof: the new dial beside `stock_cluster_tach_closeup_qest.jpg` at one size, every major tick within 1 degree. It needs no lane.

## Left, in order

### 1. Board v4.2: everything still open, in one R0
Lane: Penpot, a review
The board comes before the next render, because its answers decide the rings, the caps, the windows, the keys and the panel's outline: one render instead of two. It is drawn offline; only the copy onto the Penpot page, which still shows v3, needs a seat. It holds:
- the pairs of the first open question, v4.1 on the left and the car on the right, each with its photo;
- the speedometer in mph, because TJX drives in miles, with the digits going on past the last mark;
- the Porsche logo or the name TJX in all four states, readable at 1:1: they print NISSAN today;
- upright grain, wells with a wall, two screws on each face, the red bar over its cap, the gear behind its cut, the odometer's pointed frame, two joined key pairs, a smooth joystick ring, one lens, and no 8 px grid on the MFD;
- the compact layout for the binnacle (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`) and what stands round the panel in the wheel delete: neither has been drawn;
- the four states, the rev stages, the presets and the 6,500 rpm car again, on what is new.

Done when: Lead · Design has answered R0 for v4.2 with a yes or no on every pair, and the page holds what passed.
- Done: no

### 2. The recipe, every part in one edit
Lane: a build slot
Work down the Blender plan in SKILLS.md, and straighten the panel's flanks (`panel_sdf`, `PANEL_BLEND`). Ask the coordinator for the grain direction before you start; the way round it is in SKILLS.md, "Gaps". Give each correction a test: straight flanks, the bar longer than the cap, screws at 3 and 9 o'clock, no texture on the housing.
Done when: the recipe's tests pass, and `findstr` finds a new phrase of it in the built `asset-forge.exe`.
- Done: no

### 3. Plates to the film's bar: one render, one check
Lane: the 3070, a review
All sprites in one job, in three light angles. One sheet at 1:1 shows the photo, film still 02 and the plate. One row in the Asset check inbox holds the exact paths, the answers to FG1 to FG12, and `dial_print_v3`, which only the chat itself has passed (A4, A11). `pod_plastic_v3` drops out and needs no check. Then stage 4.
Done when: `VERDICTS.md` says PASS for the print and every sprite, and Lead · Design has passed the plates at 1:1.
- Done: no

### 4. Code to the board, with the rev limiter in it
Lane: a build slot
Rewrite the drawing in `mod.rs`, `hardware.rs` and `mfd.rs`; keep `model.rs` and put the scale behind `TachScale::angle`. Remove the lamp row, the digital speed box and the pods. Add the OSD key for the MFD page. Red zone from the live shift rpm to `limiter_rpm`; strobe on `on_limiter` only; `no_shift_cue` read, so top gear shows no shift state (carried from R0).
Done when: the dash tests, `dash_gates` and clippy pass, and RL1 to RL22 are answered.
- Done: no

### 5. Verify, from one set of renders
Lane: the 3070, a build slot, WSL goldens
The same renders serve the direction check, the presets, the flash audit and the blind read.
Done when: the render matches the board in all four states and every preset; the flash audit passes on 21 limiter frames or more, reduced flash included; the blind read passes; the live bench is inside the budget active, parked and dimmed (the old layout measured 0.28 ms p50 on 2026-11-29); and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: issue #105 (F1 to F44) is answered line by line, the six-lead panel has run, each confirmed finding is fixed or reported (one about the hardware is always fixed), and `MERGED SkylineR34Mfd` is posted.
- Done: no

## While you wait

- Write the bent scale in the branch's `model.rs` with its tests. With E for the end of the scale and k for the knee, both in thousands, the upper part has s = 250 / (1/3 + (k - 1)/2 + (E - k)) degrees per 1,000 rpm; the first 1,000 take s/3, the next up to k take s/2 each. E 10 and k 3 give the car's 30, 10 and 15. For other cars k = 0.3 E, rounded, is our own rule: test E 5, 7, 10 and 14.
- Find a photo of an R34 GT-R's mile dial, and note its last mark, its numerals and their steps. So far one text source names one, 180 mph, without the version of the car.
- Write the numbers of the real unit from AGENTS.md and SKILLS.md into `RESEARCH.md` as a new section, with the departures that stay, and the section "Housing in the wheel delete", which is missing.
- Cut the photo half of the FG1 sheet at our size: panel edge with well, cap with needle, oil dial, odometer, joystick, REV. lamp. The plates then only have to be dropped in.
- Mark each of F1 to F44 of issue #105 in a draft of `HANDOVER.md`: answered by the board, by the plate, or by the code.
- Write the dash's row for the telemetry matrix, and the tests for the red zone, the REV. LED and top gear.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Where the car differs from board v4.1, which does v4.2 take? (a) the bent rev scale or the even 270 degrees; (b) plain holes with a black wall, or the chrome rings of sign-off F26; (c) white 8, 9 and 10 with red ticks and no band, or the red numerals and band of v4.1; (d) two dials of one size (the car's differ by 1.5 %) or 240 and 200; (e) the car's black lamp bay between the dials, or the V between two arches | Lead · Design, at R0 of v4.2 | 2026-12-21, not asked yet |
| Does the mile dial end at 180, as our one text source has it for the GT-R, or at 200, which is the Nismo meter's 320 km/h? | Lead · Design, same R0 | 2026-12-21, not asked yet |
| May `mat::brushed` get a direction key in the shared hero library? | Coordinator | 2026-12-21, not asked yet |
