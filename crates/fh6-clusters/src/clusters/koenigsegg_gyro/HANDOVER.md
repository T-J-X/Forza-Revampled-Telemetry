# HANDOVER: Dash · KoenigseggGyro (catalog row 11)

Build #52, catalog row 11 · Hypercar · target `recreation` · Classic Analog family · cockpit, full and compact layout. Branch `claude/dash-koenigsegg_gyro`, draft PR T-J-X/Forza-Revampled-Telemetry#147.

**Result: in build (2026-12-22).** The screen, its cover glass and the metal are in code and tested in both layouts. Every plate has its PASS from Tools · Asset check (19:12 UTC, and 20:33 UTC for its darker light) and from Lead · Design (19:15 and 20:13 UTC), and the first look from the code has its yes (Orchestrator · Hypercar 20:10 UTC, Lead · Design 20:12 UTC). This page answers only what the code, the boards and GitHub's run already prove. "Open" means not answered yet; nothing is answered in advance.

## Exit criteria

| Criterion (CLUSTER_PROMPT.md) | Met? | Evidence |
|---|---|---|
| Introduction posted, chat not archived | yes | this dash's chat |
| `RESEARCH.md` with sources, five-golden notes, reuse inventory | yes | sections 1 to 12; section 12 (benchmarks, KPR1 to KPR5) was written after the board, not before it |
| Penpot page with its states, IDs in README and here | yes | "Penpot" below |
| A bespoke ComfyUI and a bespoke Blender asset in use | yes | the carbon tile (seed 52011, ComfyUI) and four Blender sprites (`frame`, `ring`, `meter`, `pendulum`). All PASS at Tools · Asset check (2026-12-22, 15:13, 16:57, 19:12 and 20:33 UTC) and at Lead · Design (stage 4, 17:00 and 19:15 UTC, `…\renders\stage4b_2026-12-22\review_lead-design\FINDINGS.md`) |
| Module complete, goldens pass | open | the module is complete; the goldens are next |
| 4K renders, 60-frame sequence, product page | open | after stage 4 |
| Live bench, GPU under 0.5 ms | GPU yes, live bench open | p99 over the sequence: full 0.190 ms, compact 0.181, frame at its stop 0.196 (`renders\gpu_2026-12-22.txt`); the withdrawn plates took 0.762 |
| Direction check | open | after stage 4 |
| Closing review, V1 to V26, the three audits | open | what the code and the boards already answer is below |
| Six-lead review panel | open | run by Orchestrator · Hypercar |
| Draft PR since the first push | yes | PR #147 |

## Penpot

Page `07 · KoenigseggGyro` (`aafb1b1d-d2ca-802d-8009-07f32968a772`), board v5 final. Full layout at y 11600: 01 idle `22c762b5-3bf7-800c-8009-228d6e53b35b`, 02 cruise `…228d6f662dc2`, 03 build-up `…228d708a2fe7`, 04 shift `…228d7196a1a3`, 05 limiter on `…228d75b3320e`, 05b limiter off `…228d76d5d7a6`, 06 drift braking `…228d792547e0`. Compact layout at y 14000: the same seven and 07 tenth gear, IDs in `README.md`. Notes `…228d8669f336`.

- Full layout: R0 PASS by Lead · Design, 2026-12-22 06:51 UTC (`D:\FH6\dashes\koenigsegg_gyro\boards\v5_review_orch-reviewers\FINDINGS.md`).
- Compact layout: R0 PASS, 08:26 UTC (`…\boards\v5c_review_orch-reviewers\FINDINGS.md`), with three small changes, all three on the boards and in the code.
- Board v5d, the mark on the panel, at y 17200: full on a Koenigsegg `58f9dcdc-2b37-80ed-8009-2315ba0af05b` and on a Toyota `…2315bb9289c5`, compact `…2315bcf32c92` and `…2315be2befd3`, notes `…2315be5d50e4`. Orchestrator · Hypercar's yes 20:10 UTC, Lead · Design's 20:12 UTC.
- Board v5e, the cover glass and the darker metal, at y 20600: full on a Koenigsegg `9010b1f4-e179-80a7-8009-23245fbc1106` and on a Toyota `…232462dc3318`, notes `…2324631262f8`. It draws the Project Lead's order of 20:10 UTC (after TJX's film) and the metal ruled at 20:11 and 20:13 UTC. The compact layout has neither, so its board stays v5d.

## Departures

**From the real car, each with its reason**

| The Jesko | Here | Why |
|---|---|---|
| The screen turns with the wheel, up to ±522° | the frame leans 4° × tanh(steer / 40), and the figures stay level | the cockpit envelope; Orchestrator · Hypercar's rulings of 2026-12-16 (4° at most) and 2026-12-22 13:14 UTC (it eases into its stop). The full turn (variant B) is TJX's open question |
| It turns about the wheel's axis, 627 px under the screen's middle | about its own middle | the digits must stand still; at 4° the wheel's axis would carry them 44 px sideways. Yes from Lead · Design, 2026-12-22 12:35 UTC |
| Coolant, fuel, oil and pressure in the corners | throttle, brake, lateral and longitudinal G | the game sends none of the four; checked fields only (rule 1) |
| Indicator arrows at both ends of the rpm band | they fill over the last 8 % before the shift point, stand whole at it, and are the only part that strobes on the limiter | the rev device is the screen's own (golden rule of the limiter spec); the game sends no indicators |
| Lamp tell-tales in the dome | a pair of lime chevrons there from the shift point on (in the compact layout one pair on each side of the gear) | `RESEARCH.md`, departure 3; board v5b, R0 PASS |
| "Koenigsegg" on the panel, "JESKO" on the crown | on a Koenigsegg the same lettering, with its line and the high i (board v5d); on every other car that car's logo, or the driver's name. On the crown the driver's name is engraved (blank when the panel already shows it) | the logo zone rule |
| Photo 03 has a soft streak of light across the crown | the crown stays dark | Lead · Design allows it (2026-12-22 12:35 UTC: "The crown may go dark, because it mirrors the dark roof"); a streak there drew a stray curl where the crown's section changes |
| Photo 02 has a hard strip of light across the lower right of the glass, photo 01 a soft patch at its right edge | one soft reflection from the upper right, beside the light of the frame's upper lip, that fades out above the trip figures (0.024 at most); the frame's shadow on the upper and left edge | the picture has to lie behind glass (Project Lead, 2026-12-22 20:10 UTC, after TJX's film). The strip of photo 02 would lie across the speed |
| Chrome as bright as the room makes it (photo 03: 0.43 to 0.95) | the metal developed about one stop darker: 95 % of every still part at or under 0.20, its brightest point under 0.35 | TJX's film decides light and exposure, and the house caps hold for still metal again (Orchestrator · Hypercar 20:11 UTC, Lead · Design 20:13 UTC) |

**From the board:** state 06 (steer 55) shows the frame at 4.0°; the code leans 3.5° there. Deliberate, with Orchestrator · Hypercar's yes (2026-12-22 13:14 UTC), and no new board. Details the boards do not show: `README.md`, "Where the code departs from the board".

## Telemetry

`race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `steer`, `g_lat`, `g_long`, `car_ordinal`, `power`, `boost`; the row in `docs/TELEMETRY_USAGE_MATRIX.md`, held by `g2_g3_dashes_read_exactly_the_inputs_the_matrix_declares`. All of them are among the fields the synthetic packets cover. Derived, and nothing else is: the trip pair (distance since the drive began and since the car last stood, integrated from the speed), and the full scale of POWER and BOOST (the most this car has shown).

## Checklist so far (the closing review itself comes after stage 4)

Run 51091873040 is GitHub's green check on 2d5cad5d (lint, test-dashes, test-rest, forge, tools). Tests without a path are in this dash's `motion.rs`, `geom.rs` or `tests.rs`.

**A. Hard rules**

1. Yes. No button is read anywhere in the module.
2. Yes (see "Telemetry"); the metal reads the lateral G, the steering and what the gauges show.
3. Yes. No `unwrap`, `expect`, `panic!` or `unsafe` outside tests; clippy denies them (`lint`).
4. Yes. `format!`, `Box::new` and `tracing::warn!` stand only in `Art::load` and `make`; `warm_frames_do_not_allocate` passes.
5. Yes, 2026-12-22 16:48 UTC on the RTX 3070 Ti with the card to itself: p99 0.190 ms in the full layout, 0.181 in the compact one, 0.196 with the frame at 4 degrees; again on the last head.
6. Open (live bench).
7. Yes. Gear, shift and limiter take their raw signal on the frame itself, the ring climbs with the raw rpm on its frame and lets go 0.8 % of the limiter under it, the digits only hold (the same 0.8 %, 60 rpm at least; 0.6 of a speed unit). `the_review_sequences_never_read_past_the_data`, `a_held_shift_point_moves_nothing`.
8. Yes. The dash draws only when the host calls it.
9. Yes. The recipe is Rust; the boards' generators are on the FH6 drive, not in git.
10. Open: checked once more on the last head.
11. Yes. Nothing was copied to the game.
12. Yes. No new dependency.
13. Yes on 2d5cad5d (run 51091873040); again on the last head.

**B. Rendering laws**

14. Yes: kit colours only; dimming is `Color::intensity`, never alpha.
15. Yes. `hostile_values_leave_every_part_finite`, `an_unknown_limiter_lights_nothing`, and `g5_hostile_telemetry_and_odd_targets_stay_finite` in `dash_gates`.
16. Yes (`dashes_build_and_draw_without_assets`): each part has its plain shape for a missing set.
17. Yes. `a_wider_display_face_is_set_smaller`, `every_figure_holds_its_size_and_its_place`: the live figures take the driver's face, in cells that do not move.
18. Yes for the compact layout (true black ground). The full layout's glass has the car's dark violet ground, `#08071A`, inside the frame only; nothing fills the canvas.
19. Open (goldens).
20. Yes. Every colour comes from this dash's family in `data/design_tokens.json`; the module holds no colour literal.
21. Not applicable: the cover glass is flat, so it only reflects and shades; nothing refracts.

**C. Design**

22. Open in the render; on the boards, at 960 × 540, the gear reads 11.4:1, the rpm 4.6:1 and the speed 5.6:1.
23. Open (render).
24. Yes. `a_layout_keeps_its_place_in_the_cockpit_and_shrinks_elsewhere`, `both_layouts_draw_every_state_of_every_car_inside_their_box`; the catalog lists the cockpit view only. The pictures at both stops of the frame: `renders\look5_2026-12-22\`.
25. Yes. `RESEARCH.md` sections 1 to 11; the departures are listed above.
26. Yes. The frame is the real display's own; frame, G-meter and airbag ring are separate parts, and nothing stands behind them.
27. Open (stage 4).
28. Open in the renders; in the code, see F.
29. Yes for the glass: no colour, font name choice or brand is fixed in `draw()`. The print is Russo One, the face closest to the car's lettering, and the live figures follow the driver's.

**D. Workflow and assets**

30. Yes so far: research, Penpot, ComfyUI, Blender. Board v5 came after TJX's film bar (2026-12-21), and the textures and plates are made again after it.
31. Yes.
32 and 33. Open.
34. Yes. Every card job of this chat ran through `gpu-lock` on the PC's card.
35 to 37. Open.
38. Yes.
39 and 40. Open.

**E. Quality bar and reuse**

41. No, for the order: the benchmark notes and KPR1 to KPR5 were written down after the board (`RESEARCH.md` section 12). Every line there is yes, and these are the closing ones:
    - KPR6 yes. Each part has its plain shape for a missing picture (`dashes_build_and_draw_without_assets`), and `dash_gates` is green on GitHub.
    - KPR7 no, for one point: the pre-build's `instrument_ring_540` (three files, 0.3 MB) is not used, because the car has no round ring. It is the pre-build thread's kit, no code loads it, and it stays in its folder as with the dashes before this one. Everything else in the recipe and the module is in use; clippy finds no dead code.
    - KPR5 yes. The cover glass is this dash's own (`glass.rs`, 80 lines): neither the kit nor `common/` has a reflection for a flat screen (`Glass` is a slab that bends what lies under it). It is made of kit parts only: two gradients, one soft-edged polygon, added light.
    - KPR8 yes. Every picture was looked at 1:1 and at x3 to x5 beside its photo (`renders\stage4b_2026-12-22\`). Two came back and were made again: the first carbon tile (our own seam pass had damaged it) and a weave whose repeat showed every 192 px.
    - KPR9 yes. The one ComfyUI prompt names only the material (2x2 twill, 3K tows, clear epoxy), and the raw 4096 px tile was read at 1:1 by Tools · Asset check: no glyphs, no fibre pattern twice.
42 to 44. Open.
45. Yes. Tools · Asset check, all 2026-12-22: the carbon tile, seed 52011, PASS 15:13 UTC; the G-meter and the pendulum, PASS 16:57 UTC; the frame, the airbag's ring and the lime face, PASS 19:12 UTC on 04356810; the darker light of all metal, PASS 20:33 UTC on ebc55985 (`D:\FH6\orchestrators\tools\asset-checks\koenigsegg_gyro.md`, Checks 3 to 6).

**F. Rev-limiter law**

Golden rule: yes. The device is the screen's own ring, band and arrows; no light is added beside it.

46. RL1 yes. The ring round the level core fills from the band's noses up to the gear; the arrows are the car's own.
47. RL2 yes. All of it is one value, `Revs`, read from `Signals`; both sides show the same.
48. RL3 not applicable: a screen's cells, not lamps behind lenses.
49. RL4 yes on the boards 02, 03, 04 and 05.
50. RL5 yes. `the_shift_is_steady_and_only_the_limiter_strobes`.
51. RL6 yes by the kit's `Signals`; again at 0.80, 0.97 and 1.00 with the rendered states.
52. RL7 yes, the same test: at the shift point for 2 s nothing changes.
53. RL8 yes. The dash holds no threshold of its own for either state. Its one rev constant is the arrows' fill (the last 8 %); the bounce is the kit's (`BOUNCE_DEPTH`).
54. RL9 yes. `a_lamp_is_whole_on_its_first_frame_and_goes_out`.
55. RL10 yes. `the_shift_lets_go_a_hysteresis_under_its_point`, `an_upshift_ends_the_limiter_look_as_the_revs_fall`.
56. RL11 open (render).
57. RL12 open (render, blind read).
58. RL13 yes in code and on the boards: 10 Hz, 36 × 36 px each in the full layout. Not "lit first": the car's lime heads are lit from the shift on, so the limiter's first frame turns them off; in top gear, where they are dark, it turns them on (Lead · Design, 2026-12-22 14:24 UTC, with the flashing heads as passed on v5b and v5c: the arrows are the car's own on ref_01 and ref_03). In the compact layout the box is 44 × 44 local px, drawn at 0.90 or less, so 39.6 px at most on the screen. `only_a_small_piece_strobes`, `a_bounce_off_the_limiter_moves_nothing_but_the_strobe`. The flash audit over at least 21 frames is open.
59. RL14 yes. `breath_never_goes_dark_and_steady_never_changes`, `only_the_arrows_heads_follow_the_limiter_style`, `the_steady_limiter_style_never_flashes_in_any_dash`.
60 and 61. RL15, RL16 yes. `the_ring_and_its_lime_zone_follow_the_live_car`: the ring has no numerals, its full end is the limiter, and its lime cells begin at the live shift point.
62. RL17 yes. `a_car_without_a_shift_cue_shows_none_but_still_shows_its_limiter`.
63. RL18 open (probe of 01 and 02).
64. RL19 open (cvd). By design each stage differs in shape or count: cells, arrows, chevrons, strobe.
65. RL20 yes. The ring ends at the gear's tile, and the chevrons stand under it (compact: on both sides of it).
66. RL21 yes. The car shows no shift cue of its own; the departure is above and in `RESEARCH.md`.
67. RL22 yes in the unit tests; the pictures are open.

## Instrument motion (IM1 to IM12)

- IM1 yes. The motion plan is in `SKILLS.md`, one row a part; the pendulum's spring is marked there as a guess.
- IM2 yes: frame, screen, corners, pointers and the name in the crown take one tilt.
- IM3 yes. `a_bounce_off_the_limiter_moves_nothing_but_the_strobe_and_the_figures` (3, 5 and 8 % at 8 Hz), `a_lift_ends_the_limiter_look_at_once_and_a_smaller_drop_with_its_hold`, and the shared `assert_holds_through_a_bounce` and `assert_rev_light_stays_through_a_bounce`.
- IM4 and IM5 not applicable: nothing meshes and nothing turns freely.
- IM6 yes. The pendulum's shape is centred on its pivot to 0.001 px in all five pictures (`renders\stage4_2026-12-22\10_pendulum_pivot_and_light.txt`); the frame turns about the ring's own middle (`the_glass_turns_over_the_gears_tile_at_one_distance`).
- IM7 yes. The light on the pendulum's cap stays on the room's upper side at all five turns (same file), and the frame's room stands still while it leans (`the_room_stands_still_while_the_frame_leans`; its pictures end at 3 degrees of the 4).
- IM8 yes for the pendulum: a live shadow away from the key light, none baked in. The frame lies on black glass, where a shadow cannot show.
- IM9 yes. `the_frame_follows_the_wheel_without_passing_it_and_comes_to_rest_on_it`, `the_pendulum_hangs_at_45_degrees_at_one_g_and_comes_to_rest` (its small swing past is asked for).
- IM10 yes: there is no start-up show; every part stands on its value on the first frame and after a gap of 0.09 s (`every_part_is_in_place_on_the_first_frame_and_after_a_gap`).
- IM11 open (flash audit).
- IM12 yes in code: `animating()` ends with the last movement, and there is no flourish to leave out.

## Film-grade hardware (FG1 to FG12)

On the plates of 2026-12-22 19:01 UTC, over all three lights, and on their darker development of 20:24 UTC, which changes one factor a part and nothing else (alpha the same, colour within one level of 255). Sheets and numbers: `D:\FH6\dashes\koenigsegg_gyro\renders\stage4b_2026-12-22\` and `…\develop_2026-12-22\`.

- FG1 yes. A still of the film (G04621), photos 02 and 03 and ours stand at one scale on `2_FG1_film_photo_ours.png`; the dash as drawn beside TJX's film at its own size: `develop_2026-12-22\beside_film.png` (Lead · Design 20:06 UTC: "yes, as real").
- FG2 yes. Frame, airbag ring and G-meter are one real chrome (`metal::CHROME`) at -3 stops with a knee from 0.28 to 0.72, then developed at 0.50, 0.415 and 0.40 of that light. Highest p95 of still metal 0.195, brightest 0.309 (caps 0.20 and 0.35). The bar of the G-meter moves and keeps 0.70 (p95 0.300, brightest 0.337), or it would sink into the lime; the lime face is a printed dial and keeps its light (p95 0.27 of 0.28).
- FG3 yes. The middle of every metal part is lit (the darkest, the flanks above their light, 0.0020). Black on purpose: the crown and the bar under the screen (0.0056 and 0.0036, they mirror the dark roof, photo 03), the wells of the G-meter's rim (photo 02), the leather, the screen's opening.
- FG4 yes. From the 5th to the 95th percentile, before the development (which scales both ends alike): left flank 0.003 to 0.51, right flank 0.02 to 0.51, crown 0.0044 to 0.010 (2.3 times; photo 03 about 2.5), lime face 0.10 to 0.26 (2.7 times; photo 02 2.6). Every strip of light has one brightest place and dies away (photo 01; Lead · Design, 17:00 UTC).
- FG5 yes. One studio lights all four sprites, every part at its height; the airbag ring's shadow is in its own alpha, the pendulum's is live.
- FG6 no for the frame beside the airbag's ring: they are one metal, by Lead · Design's word (2026-12-22 12:35 UTC). Yes for all others: gloss twill, leather, satin lime, matt step, polished rim.
- FG7 yes. The opening has a lip with four mitred sides, a matt step and the glass. The brightest 10 degrees over the darkest: G-meter's band 12 to 14 times (photo 02: 13.5), the thin lip round the lime face 2 to 3 (photo 2.4), airbag ring 30 to 43.
- FG8 yes at x3 to x5: no steps, beads or breaks along the edges; the tows read as 2x2 twill, and the tile's own repeat no longer stands out (match after 192 px 0.53, other whole periods of the weave 0.51 to 0.58).
- FG9 yes. The left window with its two posts and its sunlit half, the right window and the windscreen's two bars can be named, and each light ends or fades on its part.
- FG10 yes. The recipe's own gate passes every file at the house level (the lime face at the level of a printed dial): even areas at most 0.24 % (limit 0.25), no contour rings. `check.py plate` says no to the G-meter, for the lime face alone.
- FG11 yes. 16-bit masters at twice the size on screen, box-filtered down.
- FG12 yes. No depth of field, bloom, vignette or baked lamp. On `8_composed_with_the_screen.png` the gear, the rpm and the speed read first; once more on the first render.

## Visual review (V1 to V26), AHP, OOP and DGM

Open. They are answered on the first render with the new plates.

## Verification output

- GitHub, 2d5cad5d, run 51091873040: `forge`, `test-rest`, `test-dashes`, `lint`, `tools` all success. This dash's 42 tests in `test-dashes` and 18 in `test-rest` (the recipe's among them) are all `ok`; `dash_gates`: "19 passed; 0 failed".
- Least scale in a binnacle, on the code's own pictures: full 0.82, compact 0.42 (gear 7:1, live figures 4.5:1, each on its own ground; `D:\FH6\dashes\koenigsegg_gyro\renders\least_scale_2026-12-22.txt`).
- The code against the boards, drawn as SVG at 4K: 0.09 to 0.81 % of the pixels of the full layout and 0.16 to 0.36 % of the compact one differ by more than 24 levels (font edges).

## Known limits

- The shared review states carry no steering, so no preview shows the frame leaning. The evidence is the unit tests and board state 06. A state with steering is asked of the coordinator.
- The second trip figure, the distance since the last stop, starts again when the host builds the dash anew after a camera change. The first one does not.
- On an upshift whose first frame still has the revs on the limiter, the kit keeps the limiter look for that one frame.
- The end of the ring's light and the rpm figures hold within 0.8 % of the limiter, so that nothing flickers while the revs stand at the shift point. When the revs fall, the light may stand up to 0.8 % (2 px) over them. It climbs without a delay.
- The logo on the panel is the shared dial art of `assets/logos/`: a word mark 206 px long as on board v5b, a badge 37 px tall. The strokes of that art are bolder than the lettering on the board. All dashes share it, so it was not changed here. On a Koenigsegg the maker's lettering is cut out of the same art and the car's line and high i are drawn to it; should that picture ever change its size, the dash shows it whole until the letters are measured again (a test says so).
- The metal's light follows the lean only up to 3 degrees, while the frame leans up to 4: the plates have three keys and end there.

## Review panel

Open. It runs once, on the final build, and Orchestrator · Hypercar runs it.
