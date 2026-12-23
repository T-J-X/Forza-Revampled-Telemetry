# HakosukaS20: task

## Now

- Stage: Blender round, third look test (in line for the card since 00:38 UTC on 2026-12-23; the first two were a no beside the film, HISTORY.md). Board r6 has its R0 PASS (Lead · Design, 2026-12-22 21:55 UTC, six times yes; `boards\r6\review_lead-design\FINDINGS.md`), with three sizes changed at 22:07 UTC (item 1).
- TJX, in this dash's chat: "start board r6 now" (2026-12-22, about 20:05 UTC) and "Yeah" to the Blender round as the next step (about 22:00 UTC). So this dash may put one look test of up to 5 minutes in line with merge priority (BRIEFING section 3). After Lead · Design's yes to the look test the full plate round goes at merge priority too, in runs of at most 20 minutes (Lead · Efficiency, 22:29 UTC).
- On the branch, not on `main`: the whole instrument set as one 3D scene, `tools/asset-forge/src/recipes/hakosuka_s20/scene.rs`, with `print.rs` for the car's figures; and Tools · Blender's film library, merged from `claude/tools-blender-film` (draft PR 268), which has to reach `main` before this dash. The recipe draws eight layers from that scene (`scene::layers`: plate, two window shades, lamps, two pointers, the parts over them, glass); nothing has been drawn with it yet, and the r5 pictures are still in `assets/clusters/hakosuka_s20/`: they go out in the commit that brings the new ones. The dash's models are written and tested (`scale.rs`, `counter.rs`, `drum.rs`, `needles.rs`, `lamps.rs`); nothing draws them, so `mod.rs` still shows the scaffold, as on `main` (`9cdcf267`).
- GitHub's check of `d017c5b6` (run 51152872969, 2026-12-22): every test and every build green; `lint` red on the formatting of two inherited recipes, `glyph_dot_matrix.rs` and `synthwave_outrun.rs`. Leave both as they are: they do not come along to the final branch.
- Needs: the 3070, then a build slot, WSL goldens and a panel seat.

## Next action

Look at look test 3 in `D:\FH6\dashes\hakosuka_s20\renders\2026-12-23_look-3\` (plate, print, glass, lamps, and `close`: the vinyl at full size with two depths of grain) beside TJX's film (`beside_film.py`) and answer the film question first. Then change light, heights or finishes with `asset-forge hero-scene` and no build, and put the next look test in line. The scene files are written by `HAKOSUKA_SCENES=<folder> cargo test -p asset-forge hakosuka`, through `work-build.sh`, with a sketch of the plate and of the glass beside them (half a minute on the processor): settle shape and light there, and only then on the card. Then the recipe's `build` gets the separate layers of the full round.

## Left, in order

### 1. Board r6

R0 PASS on 2026-12-22. All places and sizes: `boards\r6\NOTES.md`. Changed or settled after it (both reviews in `boards\r6\`; no new R0):
- large pointers 8 px wide, small ones 5.6; trip counter 17.9 px and odometer 19.6 px high, weight 700 with 0.7 px of extra stroke: at white 0.915 the glance gives 4.6 to 5.4:1 and 5.7 to 6.0:1 (without the stroke the trip had 4.3);
- the "10" of the gear drum narrower at the same height: 0.8 of the width, 13 instead of 25 units between the figures, 78 px in an opening of 86; 8.3:1 at the glance;
- above 10,000 rpm the rev face has doubled figures (0 to 200), above 20,000 tripled ones (0 to 300), chosen at a car change or a standstill, never under way; the speedometer's doubled figures follow the same rule;
- on a doubled or tripled face the yellow patch keeps its printed width, 12.5 degrees, so it covers 1,000 or 1,500 rpm (own choice, on the picture);
- the gear's white on the limiter at least as light as the cream before it; the line round the gear is light from the two lamps, weakest place 3:1.

The picture with cruise, shift, limiter, a 10 and a car to 12,400 rpm, with TJX's own logo (112 x 46 px, light 0.45): `boards\r6\after_pass\four_states_tjx_logo.png` (22:55 UTC). It goes to Lead · Design with the first proof. The same once more over a dimmed car display is still to do.
- Done: yes, `278d7746`

### 2. All parts in one Blender round
Lane: the 3070
Every row of the Blender plan, after its four changes, at r6's sizes, from the one scene in `scene.rs`. No figure is baked into a plate: the print is a layer of its own. The glass is a weak layer of light of its own too, and it stays off the live data (shared rules). What Lead · Design will look for on the first proof: a sheet with grain, the hood's shadow lying across the face, vinyl lips that catch the lamp on one side and go black on the other, bright rings with one gleam that dies away, pointers with a body and a shadow. The vinyl's grain is worked out by the recipe (`grain.rs`), so no ComfyUI job is needed. The still parts as one assembly; the pointers in 8 light renders; the drum with 12 faces; the counter wheels. The next queue slot then settles light, grain, depth and the moving parts at once.
The first question, before the photo and the numbers: at its own size, beside TJX's film render, is it as real, yes or no (Project Lead, 2026-12-22 20:00 UTC, after TJX's "this is not the insane realistic" on the Bugatti). `python -I D:\FH6\orchestrators\reviewers\film-bar\beside_film.py <4K still> <sheet.png>`; the sheet goes with every plate. The parts of 2026-12-16 are a no: lit part median 0.024, p95 0.039 and nothing over 0.20, against 0.034, 0.262 and 7% in the film. No edge gleams and the light hardly travels (`renders\2026-12-16_blender_r5c\beside_film.png`).
Done when: that answer is yes; the speedometer beside `ref_13` and a film still has no part that reads flatter; every static highlight stays at 0.35 or less with p95 at 0.20 or less on both keys; every moving part turns round its pivot without a wobble; and each part has a master and a runtime file.
- Done: no

### 3. Asset check, then Lead · Design stage 4
Lane: a review
One row for all parts, with the answers to FG1 to FG12 and the FG1 sheet.
Done when: the row in `D:\FH6\orchestrators\asset-check\INBOX.md` has a PASS and Lead · Design passes the composed parts.
- Done: no

### 4. First build
Lane: a build slot, the 3070
Done when: the dash draws r6 from live signals, `cargo test -p fh6-clusters hakosuka_s20` and `dash_gates` pass, and the direction check is in `HANDOVER.md`.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the flash audit over at least 21 held frames finds only the jewel; the line round the gear and the zone's lower light hold for 0.5 s after the last limiter frame (`sig.limiter_held`), also when the engine bounces; the zone stays dark on a car with no shift cue; the blind read passes; the live bench is in budget active, parked and dimmed; and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Before `ready`: a fresh branch, never a removal commit on this one (orch-retro, 2026-12-22 19:52 UTC). `git fetch origin main`, `git switch -c claude/dash-hakosuka-s20-final origin/main`, then `git checkout claude/dash-hakosuka-s20-b617af -- <path>` for this dash's own paths only: its module folder, its assets, its recipe, its goldens. Its row of the telemetry matrix goes in by hand. Commit, push, draft PR, GitHub's check and the goldens on that head, then `ready`. This branch stays as it is, and PR 173 is closed with one line that names the new one. On the branch for `main`, `git merge-base --is-ancestor 10b28616 HEAD` must end with 1.
Why: HakosukaS20, ZNismoSport, GtrNismoMfd and SynthwaveOutrun share orch-retro's 32 commits, which hold 39 files of other dashes. Once a commit that takes them off is on `main`, the next of the four that merges `main` loses its own copies without a conflict. Tried on the real branches on 2026-12-22: with the removal commit SynthwaveOutrun loses 5 files and 133 lines of research and ZNismoSport 151 lines; with a fresh branch nobody loses anything.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED HakosukaS20` is posted.
- Done: no

### 7. After the merge: the compact layout
Lane: a review
The 1200 x 540 layout with a board and an R0 of its own (shared rules, 2026-12-22). In this layout only, the speed is one small figure under the gear in the slot, on the same counter wheels (Lead · Design, 2026-12-22, no. 182).
- Done: no

## While you wait

- Done 2026-12-22: the five models without a `Painter`, and the lamps in the scene (`scene.rs`, `lamps`: jewel and slot lamps in red, BRAKE and the line round the gear in green, one 12.5 degree piece of the zone in blue).
- Done 2026-12-23: the car's 16 outlines as a font of the dash's own; the scene cut into its eight layers; the print, the gear drum, the counters and the lamps drawn with the kit (`print.rs`, `wheels.rs`, `lights.rs`), which no `Cluster` calls yet; and one render of them on black, laid over board r6 (`renders\2026-12-23_live-print\`): each of seven zones in three states lies on the board's to the pixel.
- The modern plan has a page for this dash, `D:\FH6\orchestrators\reviewers\modern\dashes\hakosuka_s20.md` (orch-retro, 2026-12-23 01:31 UTC): it keeps the traced figures and r6's sizes. Taken from it: AMP at 0.10 s. Still open from it: the tip of a large pointer shows once in the glossy cone, at 0.04, and moves with it.
- Next in code: the pointers, once their sprites have passed. Their vector fallback has the board's shape (`gen_r6b.js`, `pointer`).
- The telemetry row changes in the commit that draws the dash, not before: `dash_gates` compares it with what is drawn.
- Build the FG1 sheet with a free place for our render: `ref_13`, `ref_21` and the film's `07-gear-train-wheels.png` at one scale.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which shared code stores a car's top speed, for the doubled figures of item 1? On `main` neither `profiles.rs` nor `shift_learn.rs` in `fh6-core` keeps one | Coordinator, before item 4 | 2026-12-22 |
| Which small dial is AMP and which is OIL on the car? `ref_21` has OIL in the lower one, which fits r5 and r6 | research: a photo of a GT-R | not recorded |
