# HakosukaS20: task

## Now

- Stage: board. r5 passed R0 on 2026-12-16. Round r6 comes before new plates, because it changes the scale, the pointers, the counter windows, the small gauges and the edge round the face.
- **The dash rests** since 2026-12-22: it stands in line 6 of `orchestrators\ETA-ALL-DASHES.md`, and Lead · Efficiency rings when a place is free.
- On the branch, not on `main`: the recipe and the Blender parts at r5 sizes, with the curved throat since 2026-12-22 (`a4023cc9`). The dash itself is not written: `mod.rs` is the scaffold on the branch and on `main` (`9cdcf267`). Nothing is uncommitted, and `main` is merged in (`505aeaa1`).
- The curved throat works: soft reflections that move with the light, static p95 0.036 and peak 0.342 on both keys. It has no grain, no cone and no broken ring yet, so it did not go to Asset check: r6 replaces it. Beside the car: `renders\2026-12-16_blender_r5c\ref13_vs_straight_vs_curved.png` in the dash's folder.
- Lead · Design passed board r5 (R0, 2026-12-16 10:52, with Blender as the next step; now r6 goes first) and sent back the v3 parts before it (10:40: the cowls read as flat discs). Asset check has no row for the r5 parts.
- GitHub's check of `d017c5b6` (run 51152872969, 2026-12-22): every test and every build green. `lint` is red on the formatting of two inherited recipes, `glyph_dot_matrix.rs` and `synthwave_outrun.rs`, and stops there, so clippy has not run on the merged head. Leave both as they are: they do not come along to the final branch. This dash's own recipe is formatted.
- No mailbox row is open (2026-12-22). Lead · Design's answers 179 to 183 stand in item 1; the second hand does not return.
- Needs: Penpot and a review, then the 3070, then a build slot, WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 from `3e1a737a`. The old ones are in `D:\FH6\dashes\hakosuka_s20\archive\pages_2026-12-21\`.

## Next action

Copy `gen_r5.js.txt` into a folder `r6` beside r5 and redraw the two large dials from the table in item 1: ticks through the band, numerals by their nearest edge, the car's pointer with its tail, both counter wells, the black cone with the bright ring at its outer edge. Proof: one sheet at one scale with `ref_20`, `ref_13`, r5 and r6, where at 4x no numeral of r6 touches a tick, the band or the edge.

## Left, in order

### 1. Board r6, with everything in one R0
Lane: Penpot, a review

r6 goes before Blender (Lead · Design, 2026-12-22, no. 179). Measured on 2026-12-21: the print and the pointer on `ref_20`, the face edge on `ref_21`, the windows on `ref_13`. T is the radius where the ticks end. r5 is read from its generator.

| Part | On the car | At T = 115 px | r5 |
|---|---|---|---|
| Ticks end | 0.67 of the face radius | 115 | 133 |
| Long and short ticks start | 0.79 T, 0.86 T | 91, 99 | 115, 123 |
| Coloured band | 0.90 to 1.00 T, the ticks run through it | 104 to 115 | 98 to 115, ticks outside it |
| Numeral, nearest edge | 1.07 to 1.08 T | 124 | none: all centred on 150 |
| Numeral height | 0.205 T | 24 | 33 and 30 |
| Pointer: tip, tail, width | 0.91, 0.29, 0.047 T | 105, 34, 5 | 135, 18, 5 |
| Hub collar, across | 0.30 T | 34 | 39 |
| Face screws: from the pivot, across | 0.51, 0.12 T | 59, 14 | 88, 8 |
| Trip window, centre over the pivot | 0.86 x 0.29 T, 0.35 T | 99 x 33, 40 | missing |
| Odometer window, centre under it | 0.89 x 0.33 T, 0.40 T | 102 x 38, 46 | 134 x 43, 70 |

Print size: 200 is 1.76 times as wide as it is high and must end inside r 168. That allows 25 px at T 115, 28 at T 110 and 31 at T 105. Take the largest T whose print passes 2.5:1 at the glance. The band may stay 16 px wide, because it is the limiter.

In the same round:
- the glossy black cone at the face, 34 px taken from the throat, with the mirrored numerals on it, and the bright ring at its outer edge, as on `ref_21` (Lead · Design, 2026-12-22, no. 180). The lit zone's colour falls on the cone (AGENTS.md);
- the small gauges as on `ref_21`: numerals outside the ticks, no hub, the label printed on a raised plate;
- the change from yellow to red at 195 km/h, and the mph face TJX drives with. Proposal: 0 to 160 in steps of 20 on the same sweep, yellow from 62, red from 121;
- above 240 km/h, where the car's scale ends: the same face with doubled figures, chosen from the car's own stored top speed. It changes only at a standstill or with the next car; until then the needle rests on its last mark (Lead · Design, 2026-12-22, no. 181);
- BEAM and CHG as dark lenses, as on a healthy car; BRAKE follows the handbrake (Lead · Design, 2026-12-22, no. 183);
- the Porsche logo or the name TJX (RESEARCH.md proposes 110 x 70 at (1920, 1985)), missing on r5;
- the compact 1200 x 540 layout. In this layout only, the speed is one small figure under the gear in the bay, on the same counter wheels (Lead · Design, 2026-12-22, no. 182);
- the housing in the wheel delete, and r5 and r6 on the Penpot page;
- the four states, with shift, limiter, strobe off and the dark half of the strobe, as on r5.

Done when: Lead · Design passes r6 with, at 4x, no numeral on a tick, the band or the edge; all printed zones at 2.5:1 or more; and the logo or name readable at 1:1.
- Done: no

### 2. All parts in one Blender round
Lane: the 3070
Every row of the Blender plan, after its four changes. The PVC picture comes first, drawn again as a patch (SKILLS.md, "Grains"): `tile-vet` refuses today's tile. The still parts as one assembly; the pointers in 8 light renders; the drum with 12 faces; the counter wheels. The next queue slot then settles light, grain, depth and the moving parts at once.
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
Done when: the flash audit over at least 21 held frames finds only the jewel; the zone stays dark on a car with no shift cue; the blind read passes; the live bench is in budget active, parked and dimmed; and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Before `ready`: a fresh branch, never a removal commit on this one (orch-retro, 2026-12-22 19:52 UTC). `git fetch origin main`, `git switch -c claude/dash-hakosuka-s20-final origin/main`, then `git checkout claude/dash-hakosuka-s20-b617af -- <path>` for this dash's own paths only: its module folder, its assets, its recipe, its goldens. Its row of the telemetry matrix goes in by hand. Commit, push, draft PR, GitHub's check and the goldens on that head, then `ready`. This branch stays as it is, and PR 173 is closed with one line that names the new one. On the branch for `main`, `git merge-base --is-ancestor 10b28616 HEAD` must end with 1.
Why: HakosukaS20, ZNismoSport, GtrNismoMfd and SynthwaveOutrun share orch-retro's 32 commits, which hold 39 files of other dashes. Once a commit that takes them off is on `main`, the next of the four that merges `main` loses its own copies without a conflict. Tried on the real branches on 2026-12-22: with the removal commit SynthwaveOutrun loses 5 files and 133 lines of research and ZNismoSport 151 lines; with a fresh branch nobody loses anything.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED HakosukaS20` is posted.
- Done: no

## While you wait

- Write `scale.rs` without a `Painter`: rpm and speed to angle, numerals by their nearest edge, the zone from the live shift point. Test a car that shifts at 6,000 rpm, one at 12,000, an EV with no shift cue, 0 and 240 km/h on their ticks, and the doubled figures of item 1.
- Write `counter.rs`: the yellow wheel from the distance, every other wheel by carry. Test 099.9 to 100.0, a jump in distance and a pause, at 60, 120 and 144 Hz.
- Bring in the drum of PaganiHorologerie and the needle of `porsche_analog/readout.rs` with their tests (SKILLS.md, "Reuse").
- Write the recipe's new scene: hood, cone, wells, hub, screws, zone light, and the PVC at tile 890. Compile it later, with the first build slot.
- Correct RESEARCH.md 11.1: the trip has four wheels, not five; the windows have no frame; the face is plastic sheet; a cone runs round it. List the 0.6 s of TEMP and FUEL under its gaps. Add its missing section "Housing in the wheel delete", and put the fields of the small gauges and the counters into this dash's row of the telemetry matrix.
- Build the FG1 sheet with a free place for our render: `ref_13`, `ref_21` and the film's `07-gear-train-wheels.png` at one scale.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which shared code stores a car's top speed, for the doubled figures of item 1? On `main` neither `profiles.rs` nor `shift_learn.rs` in `fh6-core` keeps one | Coordinator, before item 4 | 2026-12-22 |
| Which small dial is AMP and which is OIL on the car? `ref_21` has OIL in the lower one, which fits r5 | research: a photo of a GT-R | not recorded |
