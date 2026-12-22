# HakosukaS20: task

## Now

- Stage: board. r6 is drawn, checked and on the Penpot page. It waits for its gate: orch-retro first, then Lead · Design (request `D:\FH6\orchestrators\reviewers\requests\20261222-2140_HakosukaS20_board_r6_R0.md`).
- TJX asked for it in this dash's chat on 2026-12-22 about 20:05 UTC: "start board r6 now". That lifts the pace for the board. The Blender round and the code wait until Lead · Efficiency rings with a free place (`orchestrators\ETA-ALL-DASHES.md`, line 6).
- Boards, generator, notes, checks: `D:\FH6\dashes\hakosuka_s20\boards\r6\`, `NOTES.md` first. Penpot: r5 at y 9400, r6 from y 11900.
- On the branch, not on `main`: the recipe and the Blender parts at r5 sizes, with the curved throat since 2026-12-22 (`a4023cc9`). r6 replaces them all, so they did not go to Asset check. The dash itself is not written: `mod.rs` is the scaffold on the branch and on `main` (`9cdcf267`).
- GitHub's check of `d017c5b6` (run 51152872969, 2026-12-22): every test and every build green. `lint` is red on the formatting of two inherited recipes, `glyph_dot_matrix.rs` and `synthwave_outrun.rs`, and stops there, so clippy has not run on the merged head. Leave both as they are: they do not come along to the final branch. This dash's own recipe is formatted.
- Needs: the review, then the 3070, then a build slot, WSL goldens and a panel seat.

## Next action

Read the answer to r6 in `D:\FH6\orchestrators\mail\HakosukaS20.md`. On a PASS: item 2, with the places and sizes of r6's `NOTES.md`. On a BACK: copy `boards\r6\src\*.txt` into a working folder without the `.txt`, change `gen_r6.js` or `compose_r6.py`, then `bash finish.sh` draws all twelve states, runs every check and saves them (2 minutes, processor only; set the paths in `board.sh` and `finish.sh` first).

## Left, in order

### 1. Board r6
Lane: a review

Drawn from the car's measures (RESEARCH.md 11.9) and Lead · Design's answers 179 to 183. What it settles:
- the dials: ticks end at 110 px of a 172 px face, through the band; figures 26.7 px high, traced from `ref_20`, hung by their nearest edge; both counter wells; the pointer with its tail; black cone with the mirrored print and the broken bright ring;
- the mph face TJX drives with, 0 to 160, yellow from 62 and red from 121; km/h as on `ref_13`; both also with doubled figures, for a car whose own stored top speed lies above the scale. They change only at a standstill or with the next car;
- the print at one constant 0.45 by general rule A. At 0.195 no figure passes the glance;
- the limiter: the zone on the scale, two lamps at the ends of the gear slot at the shift, a line round the gear and one 28 px jewel on the limiter;
- BEAM and CHG dark, BRAKE with the handbrake; the logo or name 230 px wide at (1920, 2028).

Done when: Lead · Design passes r6 with, at 4x, no numeral on a tick, the band or the edge; all printed zones at 2.5:1 or more; and the logo or name readable at 1:1.
- Done: no

### 2. All parts in one Blender round
Lane: the 3070
Every row of the Blender plan, after its four changes, at r6's sizes. Tools · Blender is putting the film's light and parts into the hero library: look at its branch before writing a light of your own. The PVC picture comes first, drawn again as a patch (SKILLS.md, "Grains"): `tile-vet` refuses today's tile. The still parts as one assembly; the pointers in 8 light renders; the drum with 12 faces; the counter wheels. The next queue slot then settles light, grain, depth and the moving parts at once.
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

- Write `scale.rs` without a `Painter`: rpm and speed to angle, numerals by their nearest edge, the zone from the live shift point. Test a car that shifts at 6,000 rpm, one at 12,000, an EV with no shift cue, 0 and 240 km/h on their ticks, and the doubled figures of item 1.
- Write `counter.rs`: the yellow wheel from the distance, every other wheel by carry. Test 099.9 to 100.0, a jump in distance and a pause, at 60, 120 and 144 Hz.
- Bring in the drum of PaganiHorologerie and the needle of `porsche_analog/readout.rs` with their tests (SKILLS.md, "Reuse").
- Write the recipe's new scene: hood, cone, wells, hub, screws, zone light, slot lamps, and the PVC at tile 890. Compile it later, with the first build slot.
- Put the fields of the small gauges and the counters into this dash's row of the telemetry matrix.
- Build the FG1 sheet with a free place for our render: `ref_13`, `ref_21` and the film's `07-gear-train-wheels.png` at one scale.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which shared code stores a car's top speed, for the doubled figures of item 1? On `main` neither `profiles.rs` nor `shift_learn.rs` in `fh6-core` keeps one | Coordinator, before item 4 | 2026-12-22 |
| Which small dial is AMP and which is OIL on the car? `ref_21` has OIL in the lower one, which fits r5 and r6 | research: a photo of a GT-R | not recorded |
