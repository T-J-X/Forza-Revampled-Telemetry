# SimPitWall: the limiter lines for HANDOVER.md (draft, 2026-12-22 23:40 UTC)

Kept here and not in the repo: a HANDOVER.md in the dash's folder counts as a finished dash for the panel gate. Board r5c, code `8b4e3306` (GitHub: all green, 120 tests of this dash; the two tests of RL6 and RL7 are newer and pass on the PC). "Later" needs the new plates.

| Line | Answer | Proof |
|---|---|---|
| RL1 | yes | The recorder's light pipe and the paper under its power trace carry every stage. No row of dots or pods. |
| RL2 | yes | Pipe, fill, arm, figure and the signs beside the gear read one `Stage` in the same frame (`the_held_review_sequence_shows_every_state_in_turn`). |
| RL3 | later | The lit pipe at 4x beside the reference. |
| RL4 | yes on the board | Frames 01, 02, 03 and 04L are four pictures; from the code `h1_shift_held` and `h2_limiter_held`. Again on the plates. |
| RL5 | yes | `only_the_limiter_strobes_and_it_starts_lit`; in the audits of `renders\motion_2026-12-22\` only the end piece runs at 10 Hz (3 frames lit, 3 dark). |
| RL6 | yes | `the_shift_never_comes_after_the_limiter_on_the_way_up`: a climb at shift points 0.80, 0.97 and 1.00 through the shared signals; the stage never steps back, and on the limiter the red zone shows too. `only_a_small_piece_of_the_pipe_strobes_on_any_engine` for the strobe's place. |
| RL7 | yes | `waiting_past_the_shift_point_never_looks_like_the_limiter`: 2.5 s between the shift and the limiter. |
| RL8 | yes | `Signals` only. The hysteresis is the token's (`mod.rs:96`); the dash has one time of its own, the 0.3 s after an upshift in which the old gear's looks stay off. |
| RL9 | yes | `only_the_limiter_strobes_and_it_starts_lit`; `an_upshift_ends_the_shift_and_the_strobe_on_its_own_frame`. First sequence frame later. |
| RL10 | yes | `stages_come_on_at_their_start_and_let_go_below_it`; `an_upshift_ends_the_limiter_look_at_once`. |
| RL11 | yes on the board | Light over the rev parts: rest 5.9k, build-up 10.9k, **shift 27.2k**, limiter 11.1k lit and 10.6k dark. Compact: 6.5k, 12.4k, **34.1k**, 13.0k, 12.5k. The glance contrast later. |
| RL12 | yes on the board | The whole pipe turns white (1,340 x 22 px) and two cursors stand beside the gear. A blind read later. |
| RL13 | yes in the tests | The changed box stays within 42 px with its spill on 8 limiters and 4 shift points; the grey look rests through a bounce (`revs_that_bounce_off_the_limiter_do_not_flicker_the_strip`, `the_calm_limiter_lights_go_on_between_two_bounces`). Flash audits, `renders\motion_2026-12-22\`: limiter hold of 27 frames, piece of 39 x 20 px at 10 Hz, no red flash: **yes**; 28 frames at a 500 rpm zone, 40 x 20 px: **yes**; the top gear's limiter: **yes**. The held shift said no (the arm shook with the engine at 30 Hz); mended in `48a41751`, new audit in `calm_arm\`. Again on the plates. |
| RL14 | yes in the tests | `the_limiter_light_follows_the_drivers_style`. Breath style audited over 28 frames (`flash_breath_limiter.txt`): no strobe, no red flash, **yes**. |
| RL15 | yes | `the_red_zone_runs_from_the_shift_to_the_limiter`; limiters 3,400, 4,500, 7,000, 7,050, 8,700, 9,500, 12,000, 18,000, 21,000 and 24,000. |
| RL16 | yes | `marks_and_numerals_keep_their_distance` at the same limiters. |
| RL17 | yes | `with_no_gear_to_shift_to_only_the_limiter_speaks`; `a_car_with_no_gear_to_shift_to_has_one_colour_and_still_a_limiter`. Lead · Design, 2026-12-22: "yes, your code is right". |
| RL18 | yes on the board | `visual-review static` over six board frames, live figures masked: still print and rails p95 0.197. In the code `still_parts_stay_under_the_panels_limit_on_any_palette` and `the_pipe_at_rest_stays_under_the_rest_limit_at_its_brightest_line`. Again on the plates. |
| RL19 | yes on the board | `boards\src\r5c\render\checks\cvd_three_states.png`: in light alone, protanopia and deuteranopia the build-up is a part-filled pipe, the shift a whole white pipe with two bars, the limiter a grey pipe with one white piece and two triangles. Again on the renders. |
| RL20 | yes on the board | Two index marks point at the gear on the limiter: 13.4:1 at the glance, 6.5:1 at the GT-R's scale, another shape than the shift's cursors. The gear neither pulses nor goes darker. |
| RL21 | later | Check the entry in `RESEARCH.md` against the final staging. |
| RL22 | yes | Held shift and held limiter are in the review set. Cars of 3,400 and 18,000 rpm: `renders\motion_2026-12-22\engines_3400_and_18000.png` (rulers 0 to 3 and 0 to 18 by twos; figure, shift mark and end piece in place). Again on the plates. |
