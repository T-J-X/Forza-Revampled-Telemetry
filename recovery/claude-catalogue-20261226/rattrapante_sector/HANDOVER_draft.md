# HANDOVER: Dash · RattrapanteSector (catalog row 36) — DRAFT, not in git

Started 2026-12-22 17:46 UTC. It goes to `crates/fh6-clusters/src/clusters/rattrapante_sector/HANDOVER.md` with the direction check, never before. **OPEN** marks what has no result yet.

Build #61, catalog row 36 · Hypercar · target `concept` · Classic Analog family · cockpit and hood. Chat "Build RattrapanteSector dash", branch `claude/dash-rattrapante_sector`, draft pull request 143.

## Penpot
Page `07 · RattrapanteSector` (`aafb1b1d-d2ca-802d-8009-07f44fed709f`), board v4.2 (v4.1 with the counter's black edges and an `RPM × 1000` one pixel larger, 0.25 % of the pixels): cockpit states at y 14800, hood at y 17400, sheets at y 20000. Ids of every frame in the dash's `README.md` and in `D:\FH6\dashes\rattrapante_sector\boards\v4.1\README.md`. R0 PASS of Lead · Design, 2026-12-22 16:00 UTC (`boards\v4.1_review_orch-reviewers\FINDINGS.md`). Two things changed after it without a new board, on Lead · Design's word: the light, exposure and depth of all metal (look test 3, yes at 23:42 UTC), and the counter's last shifts as one soft trail ("With the code, no picture needed", same row).

## Frozen expectations
`D:\FH6\dashes\rattrapante_sector\review\2026-12-22_frozen_expectations.md`, written 16:33 UTC, before the first render of code v2; copied here at the end with the log of changed tolerances (none so far).

## Assets and masters
- Runtime: `assets/clusters/rattrapante_sector/` and its `ASSETS.md` (a row for every picture: recipe, seed, licence, master).
- Masters: `D:\FH6\dashes\rattrapante_sector\masters\hero_rattrapante_v3_*\` (27 scenes, 16 bit, twice the size on screen; OPEN: rendered in the night of 2026-12-23) and `masters\comfyui\2026-12-22_ply_flat\` (the carbon).
- ComfyUI: one texture, the thin-ply carbon of the main plate. Blender: every metal part, the sapphire, the lights' own light on the parts.
- Why the plates were rendered twice: Asset check and Lead · Design had passed the first set (18:20 to 19:52 UTC on 2026-12-22). Then TJX turned the Bugatti's live look down against TJX's own film, the Project Lead laid this dash beside the film, and both took back their yes for light, exposure and depth (20:06, 20:16). Shape, parts, colours, lettering and layout stayed passed.
- Three look tests beside the film, each one Blender launch: 20:31 no (my own answer), 21:44 close (bridge and arms too even), 23:23 yes, "as real as the film, cockpit and hood" (Lead · Design, 23:42 UTC, `renders\2026-12-22_film_look3\review_lead-design\FINDINGS.md`).
- The final set v3: Asset check OPEN, Lead · Design stage 4 OPEN.

## Changes from the real display and from the brief
The real display is the A. Lange & Söhne Double Split; the movement follows the Patek CHR 29-535 PS, the carbon the Richard Mille RM 50-03.
1. The dial is a fan of 110 degrees with a hidden pivot, not a round one: the brief's own idea.
2. The scale is piecewise: idle at the left end, the gear's live shift point at 12 o'clock, the limiter at +20 degrees. The brief's fixed px per 100 rpm does not survive a low or a high limiter.
3. The sapphire over the gear is flat and clear, with a rendered reflection, not the brief's tinted lens.
4. The coach judges upshifts only: no rev-match on a downshift, and no guard for a car in the air (that telemetry is not verified).
5. Neutral for at most half a second between two gears counts as the shift itself. Not yet seen in the real game.
6. The gold hand is broadest near its tip, the real one is a slim lance (Lead · Design: yes).
7. Through a bounce off the limiter both hands rest on the highest point they reached (Lead · Design: yes, 15:38).
8. The blue hand on top hides most of the gold one while they ride together, as on the watch.
9. At idle the hand covers part of the "1"; near 2,000 rpm it passes over the shift counter.
10. The limiter's numeral stands beside its marker when the resting hand would cover it.
11. The split wheel turns with its hand one to one; the column wheel has seven columns and a still blued screw.
12. The movement's bridge fades to black at the envelope's edge; the hood has no movement.
13. No watch has a carbon plate round its case: the housing is the dash's own, in the cockpit only, off in the OSD if the driver wants.
14. On a car that revs very high the scale is numbered every 2,000 with ticks every 250; marks whose numeral would hang over the envelope are left out.
15. The speed's digits move by half a cell when their count changes, so that the group stays on its axis.
16. In the hood the track's ends are not faded; the shadow of the gear's frame does not fall on the split wheel's rim.
17. Both views stand on a dial of dark turned metal with a machined opening for the movement, where the board has empty black: beside the film, parts that lie on nothing look cut out. In the cockpit the dial fills the case; in the hood its metal runs into shadow first and only the black fades out, in the 40 px under the envelope, so that the print keeps its contrast over a white bonnet (OOP6). Lead · Design: yes, cockpit and hood, 2026-12-22 22:11 UTC.
18. The amber on the rail begins and ends with its lamp, on every car, and in the build-up its light follows the fill; on the board the picture of the light is 12 px longer than the lamp in the hood.
19. The print over a lamp comes back while the lamp goes out (25 ms), instead of staying dark for the 0.18 s until the lamp counted as out. A fault of the first code; the board shows no such frame.
20. Past the shift point, under power, the two hands rest through a flutter of less than 1.2% of the limiter (104 rpm on the review car): the highest is held for 0.1 s, then they sink. The scale is about ten times finer there, so the review's flutter of 60 rpm moved both tips by 16 px thirty times a second, and the flash test over the held shift said no. A lift, an upshift and a bigger drop let go on their own frame. (Needle rule 1 of `instrument-motion`; the Porsche does the same within 200 rpm.) Lead · Design: yes (2026-12-22 18:21 UTC, spec note under RL13), on two terms: tips, fill and the caught shift take the same held value, and the flash test over the held shift is a yes on a low, a normal and a high-revving car. Both hold: 0 px flash over the held shift at 4,500, 8,700 and 18,000 rpm (`renders\2026-12-22_look_g*\check\`).
21. The words RPM × 1000 are 1 px larger than on board v4.1 (cap 16, hood 15; board v4.2, the orchestrator's yes: 19:52 UTC). The five marks of the shift counter, with their black edges on that board, are one soft trail with a glowing head in the code: Lead · Design, 23:42 UTC, "one soft trail that grows weaker, with a small glowing head", no dark rings. The counter's floor is dark now, so the newest shift has at least 3:1 by brightness alone without an edge (`the_newest_shift_stands_out_on_the_counters_steel_by_brightness_alone`). Before and after: `renders\2026-12-22_film_look3\trail_before_after.png`.
22. The resting red sector stays under 3:1 against black by its area (plain oxblood, Lead · Design's rows 125 to 129; nothing at rest over 0.20, RL18). Its start is told by the double baton at 12 o'clock (4.4:1 at the glance size), its end by a white mark.
23. The program draws a light that runs along both hands as they turn, and a short gleam on the ridge of the blue one (Lead · Design, 23:42 UTC: yes, 0.50 at most): five rendered light keys turn the light on a hand, but on a bar this thin the eye sees the light move along it, not turn.

## Performance
- With the dial that fills the case and pictures of the final size (stand-ins), card to itself at 1410 MHz, 23:23 UTC, before the light along the hands and the trail: cockpit 0.195 (idle), 0.316 (cruise), 0.341 (limiter), 0.315 (drift), 0.332 (held shift), 0.341 (held limiter); hood 0.131 to 0.225 ms. With the final plates: OPEN.
- Before that, with the first plates: first times of the new code, release program `379d37a4` with the card to itself, two runs that agree to 0.001 ms (`renders\2026-12-22_gpu\gpu_time.txt`, 18:21 UTC): cockpit 0.335 (idle), 0.428 (cruise), 0.453 (limiter), 0.427 (drift), 0.443 (held shift), 0.453 (held limiter); hood 0.159 to 0.223. Code v1: 0.67 to 0.71 and 0.41 to 0.53. Parked, dimmed and the sequence p99: OPEN.
- CPU share and packet to present: OPEN (live bench).

## Shared places touched (allowed small changes)
`crates/fh6-clusters/src/common/face_light.rs` (this dash's arm in `supported`), `crates/fh6-clusters/src/binnacle.rs` (this dash's row and its place in the test list), `crates/fh6-clusters/src/housing.rs` (one arm in `default_for`: the coordinator lets every dash write its own, 2026-12-22 16:22), its scenario in `dash_gates.rs` and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Requests for shared code
1. Tools · Blender: asset-forge should refuse, or name, a master with a channel cut off at 1. A blue hand turned cyan that way, and only an eye at 5x found it.

- `Painter::number` centres a row of tracked figures half a tracking off (coordinator, 2026-12-22 20:04 UTC). `Face::onto_axis` makes up for it here; when the kit is changed, that line goes out and the goldens are written again.
- A sign for the first race start in the frame input, so that a dash can run its start-up sweep (same row).

## What sibling dashes must know
- Light, exposure and depth come from the film, not from a grade: give each part its real metal, lower the exposure (here 3.5 stops) and lift nothing afterwards. The film's faces stand between .024 and .055 there.
- A flat brushed face mirrors only what stands above it. A sky as wide as the cluster lights it evenly from end to end; a small box that ends on the part makes the light travel across it.
- The camera looks straight down, so each spot of a flat face would mirror the same point: lean every still face a little by where it lies under the driver's eye (`Scene.eye`). Never on a part that turns.
- Parts that lie on empty black look cut out. Give the movement a dial or a plate to stand in, and render every sprite in the scene of its neighbours, unseen but casting and mirroring.
- Sketch a scene on the processor first (`asset-forge --sketch`): black screw faces cost a look test here and would have cost none.
- A picture of a part shows what lies under it: a dark gap needs a floor of its own in the picture.
- In a top view a wall steeper than 45 degrees mirrors its own light floor and reads grey; a gentler one mirrors the dark round the light.
- A flat polished face, seen from straight above, mirrors one point right above it: every flat screw and pin is a dark hole until its face leans to a lamp or a soft light stands there. A closed ring of strips round a part gives an even outline on all sides and reads as drawn; walls that differ in strength read as metal.
- Turned grooves are finer than a pixel: rendered as rings they read like a record. Average the finished picture along the radius and keep the fan of light.
- Look once at the dash by brightness alone (`visual-review cvd`): red marks on steel vanish there.
- A lamp over print needs the print dark over it, or the scale drowns in the light.
- A font's digit widths are right only after `Fonts::ensure_preloaded`: before that every figure measures half an em, and two builds of the dash differ (a shared gate found it).
- A hood view needs something black behind its print: the app darkens nothing there, and the boards, drawn over black, do not show the gap.
- `binnacle.rs`: a case counts with its outer edge, and the least size is the smallest from which every larger one passes the blur test, not one lucky size (0.35 fails here where 0.33 passes).

## Direction check (being written)
- V1 yes: `review\2026-12-22_frozen_expectations.md`, 16:33 UTC.
- V2 yes: `review\2026-12-22_first_sight.md`, 18:56 and 19:01 UTC, written before notes and boards were opened (picture, mirrored copy, brightness alone); the check of the rejection patterns against named crops: OPEN.
- V6, first numbers on `b2544cf2` (`renders\2026-12-22_branch_a\check\`): gear 18.3 to 18.5:1 and speed 12.9 to 15.3:1 in six states of both views, unit 5.1 to 7.7:1, numerals 7.5 to 7.9:1.
- V20, same place: 0 px not off outside the envelope plus 40 px, both views, idle and limiter.
- The rest: OPEN.

## Review findings
Independent Rust review (one fresh reviewer, read-only, on `5b9c967e`, 19:51 UTC):
1. The OSD's dyno overwrote the shift counter and the gear ratios. Fixed: only frames with the race on teach or count (`the_osds_dyno_counts_nothing_and_teaches_nothing`).
2. The start-up sweep never ran at a race start and could run after a pause. Fixed: it is out. A hidden dash is not updated by the app, so none can see the start; asked for in "Next round".
3. The rest through a flutter was off in the top gear. Fixed: no exception; the test runs in the top gear too.
4. On engines with a limiter under 6,667 rpm the latest shift point stood past 12 o'clock. Fixed (`the_latest_shift_point_stands_at_12_o_clock_on_every_engine`).
5. Tests named 144 Hz ran at 180. Fixed: each frame of the display takes the last packet of a 60 Hz game.
6. to 9. A doc comment in the wrong place, `Color::BLACK` beside `oled_black`, a logo compared field by field, 57.3 for a conversion, a test name that promised more than it checked: fixed. Not changed: `the_sprite_frames_match_the_recipe`, which ties the pictures' frames to the hands' length.
10. Letters measured and tile sets built each frame: after the live bench, if the dash's CPU share asks for it. OPEN.
- Only the game can show it: whether packets run backwards with the race on during a rewind. A downshift played backwards would then be scored as an upshift. To look at in the first recording (`--capture-packets`).

## Closing review: prepared answers (each is checked again on the final head)

### A to E. Lines 1 to 45
First answers on `5b9c967e` (19:31 UTC). OPEN waits for the final head or for a run.
- 1 yes: no button mask or pad code in the module (search for `0xF000`, the four masks, `xinput`, `gamepad`: no hit).
- 2 yes: no stub. Fields outside the golden packets: none is read; the coach stays silent in a slide by lateral g, which is covered.
- 3 yes: no `unwrap`, `expect`, `panic!` or `unsafe` outside tests.
- 4 yes: `format!` and the one `tracing::warn!` stand in the loading of the pictures (`art.rs` 104 to 146), `Box::new` in the factory, the two `Vec` pushes of `tiles.rs` in setup; `shots.push` is a fixed ring of five. `warm_frames_do_not_allocate` passes.
- 5 states yes (0.159 to 0.453 ms, release, card to itself); sequence p99 and the held sequence: OPEN.
- 6 OPEN (live bench with the dash and with a scaffold dash).
- 7 yes: the hands read `Signals::rpm` itself; the only rests are Lead · Design's two (limiter, flutter). The review sequence is less than a frame behind on the climb (`on_the_climb_it_is_less_than_a_frame_behind`).
- 8 yes: the dash draws only when the app calls it.
- 9 yes: Rust, Markdown and PNG only.
- 10 yes: 45 commits, all TJX, no trailer; no real name, personal path or address in a tracked file of the branch.
- 11 yes: nothing copied to the game.
- 12 yes: no new dependency.
- 13 OPEN: real output on the final head. Now: clippy 0 for `fh6-clusters`, `preview-export` and `asset-forge`, `dash_gates` 19 of 19, the dash's tests 100 pass and 1 waits for its goldens (`binnacle`'s row test).
- 14 yes: the kit's painter and premultiplied pictures; light pictures go on with Screen or Add.
- 15 yes: `G5` in `dash_gates` passes with no repairs; `a_hostile_scale_stays_ordered`, `hostile_signals_never_break_the_state`.
- 16 yes: stills with `--no-assets` of both views, all six states (`renders\2026-12-22_branch_b\no_assets\`): scale, numerals, hands, gear, speed, unit, counter and case are all there, the logo zone shows TJX; again on the final head.
- 17 yes: `the_numerals_keep_their_air_in_any_font`, `the_gear_fits_its_lens_in_any_font`, `a_wide_font_is_set_smaller_and_a_narrow_one_is_not`.
- 18 yes: 0 px of light outside the envelope and 40 px round it, both views, idle and limiter; the hood's own dial is `#000000`.
- 19 yes: no clock in the module; goldens OPEN.
- 20 yes: no literal colour; `Jost` 800 is the watch's own dial face and gives way to the driver's font.
- 21 yes: the only glass is the clear sapphire over the gear, a rendered reflection (`docs/specs/optics.md`).
- 22, 23 OPEN: glance and squint on the final render. On `2026-12-22_branch_a`: gear 18.3 to 18.5:1, speed 12.9 to 15.3:1 in all six states of both views.
- 24 yes: both views; `the_fans_fit_their_envelopes`, `everything_the_hood_prints_stands_on_its_black_dial`.
- 25 yes: `RESEARCH.md` names the Lange Double Split, the Patek CHR 29-535 PS and the RM 50-03 with sources; the changes stand above.
- 26 yes: each part is its own frame in `geom.rs`; the housing only in the wheel-delete cockpit, off in the OSD.
- 27 OPEN: the direction check's look without zoom.
- 28 OPEN: the sequence.
- 29 yes: `common::label::logo_zone` with the logo and the driver's name from the frame input; the Porsche word is 188 px wide in the cockpit and readable at 1:1 on every review render.
- 30 yes: research, board v3 to v4.2, the carbon in ComfyUI, then Blender. Board v4.2's two changes touch no picture.
- 31 yes: ids in `README.md` and in `boards\v4.1\README.md`.
- 32 yes: the thin-ply carbon (ComfyUI) and every metal part (Blender), a row each in `ASSETS.md`.
- 33 yes but for the two pins (OPEN): masters at twice the size on screen, 16 bit, on D:.
- 34 yes, with one exception to report: at 17:31 UTC I drew one kit render without a ticket; the scripts refuse that now.
- 35 to 40 OPEN.
- 41 yes; the 5 goldens stand in `RESEARCH.md`, "Five-golden inspection", from before board v3.
  - KPR1 yes: `prebuild/manifest.json` holds one swatch, `spun_titanium_arc_rail`; `RESEARCH.md` section 8 lists it.
  - KPR2 yes: `RESEARCH.md`, "Reuse gate". One answer changed later: the lens is not the kit's `OpticalGlass`, which has no sector outline, but a rendered sapphire whose reflection is added (`SKILLS.md`, Gaps).
  - KPR3 yes: `VirtualLight`, `SpeedReadout`, `label::logo_zone`, `face_light`, `housing`; the hands are pictures, so `NeedleDial` does not apply.
  - KPR4 yes: every part is a `hero::Part` with a `hero::mat` material in a `hero::Rig`; no Blender script of its own (search for `bpy`: none).
  - KPR5 yes: what is the recipe's own has its reason beside it: `Exposure` (one exposure and one knee for all metal, one each for the two live hands and the glass), `Rig::film` with three low boxes beside it (a flat brushed face mirrors only what stands above it), `screw_face` (a slotted head that leans to the lamp; the library has none), `ply.rs` (the thin-ply carbon's layout). In the module: `tiles.rs` (paints only the parts of a picture that hold something, for the GPU budget) and `lights.rs` (the limiter's stages on the kit's strobe).
  - KPR6 yes: `dash_gates` 19 of 19 and the stills with `--no-assets` (line 16).
  - KPR7 yes: 15 pictures that nothing loaded any more went out in `3012c382`. The prebuild swatch is not used, it was made for the rail before the recipe had `hero::mat::spun`; it belongs to the shared prebuild kit and stays.
  - KPR8 yes: the carbon was looked at 1:1 on the plate and in its raw tile (A12, 0.98 against its 1024 px base; no seam repaint).
  - KPR9 yes: the prompt names carbon fibre composite only (`ply.rs`), no dial, gauge or numeral.
- 42, 43, 44 OPEN: `AHP`, `OOP`, `DGM` on the final render; OOP6 (white bonnet) is yes already.
- 45 PASS on `aab8c5e0` and `5b9c967e` (`D:\FH6\orchestrators\tools\asset-checks\rattrapante_sector.md`) but for the two pins: OPEN.

### F. Rev-limiter law (lines 46 to 67)
The golden rule: the revs light the dial's own track behind its railway scale, and the limiter flashes in the dial's own double marker at 12 o'clock. Nothing was added beside the dial; the brief's chord of 15 lit batons was taken out for that reason.
- 46 RL1: the track, the frame round the gear, the lume in the hand, the red sector and the double marker are parts of the watch face.
- 47 RL2: one `Lights` for all of them, on the thresholds of `Signals`: `stages_follow_the_rev_limiter_spec`.
- 48 RL3: every lit lens is a rendered lamp with its own light on the parts round it (`spill_shift`, `spill_red`, `spill_inlay`, `spill_lume`, `spill_lens`); crop at 8x `renders\2026-12-22_branch_a\check\inlay_on.png`.
- 49 RL4: rest, build-up, shift, limiter: sheet OPEN (board: `boards\v4.1\`).
- 50 RL5: 0 px flash over the held shift at 4,500, 8,700 and 18,000 rpm (`renders\2026-12-22_look_g*\check\`); again on the final head: OPEN.
- 51 RL6: `the_limiter_never_shows_before_the_shift_at_any_shift_point_of_the_driver`.
- 52 RL7: `holding_past_the_shift_point_never_becomes_the_limiter`.
- 53 RL8: `lights.rs` reads `Signals` only; its one number of its own is where the build-up begins, 0.9 of the shift point. The fill on the track follows the same reading as the hands (Lead · Design's terms of 18:21).
- 54 RL9: `a_lamp_lights_at_once_and_dies_away_to_nothing`; frames 12 and 45 of the held sequence: OPEN.
- 55 RL10: `the_shift_state_releases_120_rpm_under_the_shift_point`, `the_limiter_look_ends_with_the_upshift_or_half_a_second_after_the_cut`, `an_upshift_or_a_lift_lets_go_at_once`.
- 56 RL11: `the_shift_shows_more_light_than_the_limiter`, `the_shift_is_amber_on_every_brand_and_outshines_the_build_up`; glance numbers: OPEN.
- 57 RL12: the shift is a lit frame round the gear and an amber stretch on the track, about 310 by 220 px; blind read: OPEN.
- 58 RL13: 10 Hz, 3 frames on and 3 off, first frame lit, 28 by 8 px, white-hot: `the_strobe_lives_only_on_the_double_baton`, `a_deep_bounce_off_the_limiter_flashes_nothing_but_the_inlay`.
- 59 RL14: `the_inlay_follows_the_drivers_limiter_style`; the audited breath: OPEN.
- 60 RL15: `the_scale_puts_shift_at_twelve_and_the_limiter_at_twenty`, `the_sector_end_follows_the_limiter_not_a_numeral`.
- 61 RL16: `ticks_and_numerals_keep_their_distance_on_every_engine`, `px_per_100_rpm_follows_the_car`, `the_red_sectors_ticks_follow_the_car`.
- 62 RL17: `with_no_gear_to_shift_to_the_limiter_lights_no_shift_lamp`.
- 63 RL18: the resting red sector 0.023, unlit lume 0.029, printed scale 0.62 as Lead · Design granted it (photo 06); the metal inside the recreation terms.
- 64 RL19: `cvd` on build-up, shift and limiter: OPEN.
- 65 RL20: at the shift the frame round the gear burns steadily; on the limiter the strobe sits above the gear and the gear itself does not pulse.
- 66 RL21: a watch has no limiter; the staging is the dash's own and stands in `spec.md`.
- 67 RL22: held shift and held limiter, and cars of 4,500 and 18,000 rpm: `renders\2026-12-22_look_g_4500\`, `..._18000\`; again on the final head: OPEN.

## Visual review, Closing review, Review findings, Review panel, Verification output, Before and after pair
OPEN. "Before": `renders\2026-12-22_code_v1_before\`.
