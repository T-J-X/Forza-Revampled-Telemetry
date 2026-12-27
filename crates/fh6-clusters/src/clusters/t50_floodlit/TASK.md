# T50Floodlit: task

## Now

- The first direction check passed with changes on 2026-12-22. On 23 December the revised bars around the screens and the grouped speed await a fresh look.
- The board is final (R0 at 07:12 UTC, five photo answers at 13:07, stage 4's changes, last patch 42 at 17:36) and stands on Penpot page 07.
- The metal is in the code since `4559174f`: `plates.rs` draws the housing and the lamps' light, `dial.rs` the print, `hardware.rs` the shadows and the plain stand-ins.
- Lead · Design saw the four changes of stage 4 in the code at 18:44 UTC: yes to all six questions, and one change, the step into the shift. orch-hypercar at 18:49: one no, the boxes behind the figures. Both are in; the answers: `D:\FH6\dashes\t50_floodlit\look\code_look\`.
- TJX's film is the bar since 20:08 UTC ("keep going, make them all look like the blender renders"): the ring, the blocks, the needle, the bezel and the gear cap got their light and depth from photos 01 and 08 for it (`HISTORY.md`). Lead · Design said yes on the sheet of `beside_film.py` at 20:06 and again at 22:16 UTC.
- Asset check passed the whole plate v4 at 18:27 UTC, and at 22:35 UTC `cap_day.png`, `cap_compact_day.png`, `wall.png`, `wall_all.png` and `wall_grain.png`. The bezel's light at twelve o'clock passed at 23:24 UTC (Check 7). The strip under both screens in `housing_k0` to `_k2.png`, folded at its double seam like the car's, passed at 01:55 UTC on 2026-12-23 (Check 8, `f2cc3a51`): the previous plate set passed. Its verdict predates the change to the bars.
- The dash has its own hole in the carbon plate (`binnacle.rs`) and its housing switch (`housing.rs`).
- Jost 800 (PR 243), Saira 700 with `set_figures` (PR 277) and TJX's own logo with its light are on `main` and in the dash: the speed is one number, and the logo goes down with the Face light.
- The race review states (`race_<state>`) show tyre temperatures, fuel and grip since the coordinator's yes of 18:03: `review::RACE_PAGE`.
- Colour, limiter and motion: `motion.rs`, with tests. The goldens are stale until the last picture is in.

## Next action

Review the three revised housing images beside photo 08 and the film. Send them to Asset check and Lead · Design with the new preview, the single speed readout and the light on the gear. The blue strip stays unchanged. The evidence is in `D:\FH6\dashes\t50_floodlit\review\codex-20261223\`.

- On the branch as of 23 December, `e2600b8f` brought in main `61c273fc`. It includes the font weights, figure spacing, logo and the glyph fix in `0246ffcf`. The local font override was backed up and its entries were all present. Only the shared font file is in use. The gear stands whole at a change. The speed is centred over its unit and the pearl follows Face light.
- The approved housing and strip masters reproduce all three original PNGs byte for byte. The one new step in `grade.rs` follows the rail geometry. The bar and strut now lose light together at the bend. In the centre of the left lower bar the reading near the lower edge fell from 0.034 to 0.007, the level seen on photo 08. See `bars490`, `master490.log` and `meter490.log`. No pixel outside the bars and no alpha changed on any key. The 80 dash tests, 53 recipe tests, 19 shared gates and strict Clippy passed locally.
- Check the ring, seams, lettering, lamps, shadows, highlights and switch clearance at one scale, including the compact view. Report to orch-hypercar with the current build and update the evidence in `review\R1-READY.md` and `review\PANEL-FACTS.md`. V5 and V13 remain reported.
- After design review, inspect and commit the exact GitHub goldens, verify them on that head, run the isolated live bench and complete the closing and panel checks. No merge before these checks.

## Left, in order

### 1. The suede master
Lane: the 3070, a review
One texture serves two places on board v5: black on the hood's underside, the car's blue on the lower dash.
Done when: it has passed Asset check with no blotch and no repeat at 1:1, and its recipe and seed are in the dash's `ASSETS.md`.
- Done: 2026-12-22, Asset check PASS at 16:01 UTC (seed 50141, `7cd83aee`); not for a face higher than 380 px, where its large patches would show twice

### 2. Five answers before the plate is rendered
Lane: a review, Penpot
The board passed with a needle that reaches into the raised blocks, bent streaks and a red patch on the rail; the photos show something else. One picture and one request settled it before the plate was rendered.
Done when: Lead · Design has answered and `gen5.mjs` follows the answers; Penpot page 07 holds the full and the compact layout; `RESEARCH.md` has "Housing in the wheel delete"; Orchestrator · Scrim & dash fit says yes to the compact box.
- Done: 2026-12-22. Answered at 13:07 UTC and on the board (patch 40, final at 13:52); orch-scrim said yes to the compact box at 10:44; `RESEARCH.md` has its housing section; Penpot page 07 holds the 12 final frames and their notes since 14:01 (ids in `README.md`)

### 3. The new plate, its lamp layers, the needle and the cap
Lane: the 3070, a review
In round 4c the tube is a black cut-out, the brows are flat strips, the face has thin even rays, the blocks are printed and the lenses are flat. One build makes all of it: the housing under the studio, the dial under its lamps ([SKILLS.md](SKILLS.md), "Blender plan"). Look at a small, low-sample render of the lamp layers first: it shows wrong tops, bent streaks and a dark foot in minutes.
Done when: the plate passes Asset check and Lead · Design's 1:1 look, beside photos 01, 02 and 08 and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`; on the lamp layers every top is darker than its flanks, and the unrolled streaks come in pairs.
- Done: stage 4 PASS at 16:47 UTC, Asset check PASS for seven of the pictures at 16:52; the housing, rendered once more at 17:25 (knob faces, grain, the left brow's folds), passed at 18:27

### 4. Code for board v5
Lane: a build slot, the 3070, a review
Draw from `motion.rs`. The limiter must also show in top gear: the `RevLatch` in `mod.rs` clears it with `no_shift_cue`, the one in `motion.rs` does not.
Done when: the render matches the board and passes the direction check; only the 12 o'clock window strobes, and it is dark at the shift; the limiter shows in top gear, with a test; the needle never reads under the new rpm after an upshift, nor past the data; the print holds its three Face light levels; the G dot has one filter; the dash's tests and `dash_gates` pass.
- Done: the board, the metal, the lamps' light, the needle's picture, the housing's light with lateral G; the limiter in top gear with its test; the hole in the carbon plate, the housing's row in the OSD, the findings of the three looks. Open: after the merge the compact layout through `layout.compact`

### 5. Verify, on the final review set
Lane: a build slot, the 3070, WSL goldens, a review
Render one final set with tyre temperatures and fuel filled in, a low-rpm car and a high-rpm car. The static map, the flash audit, the cold reader, the product page and the panel all read that set.
Done when: the static map holds the caps with the new plate, the held limiter passes the flash audit, the goldens match twice on WSL lavapipe, the live bench is inside the budget active, parked and dimmed, the page is built, and a cold reader who has not seen these pages names the T.50 or its rev counter, or orch-hypercar accepts the answer with its reason.
- Done: no

### 6. Closing review, panel, merge
Lane: a panel seat, a build slot, WSL goldens
Done when: the four audit skills and every closing line are answered, orch-hypercar's gate and the panel have said yes, each confirmed finding is fixed or reported, and `MERGED T50Floodlit` is posted.
- Done: no

## While you wait

- **Fill the evidence sheet** for item 3 with photo 01's tones, and leave a column for ours: figures 0.75 to 0.92, hub side 0.77 and top 0.035, block end 0.23 and top 0.03, wall 0.16, streaks 0.03 to 0.33, face between them 0.013.

## Next round

Ideas and small gaps that wait until after the merge: a PASS stays a PASS (`DASH-PIPELINE.md`).
- A little less light at the outer ends of the strip under the screens (Lead · Design, 2026-12-23 01:57 UTC).
- After an upshift off the limiter the dial's light passes through mauve for two frames (sequence frames 43 and 44).
- An overheating tyre is amber on the drawing of the car and red in the last cell of the heat column: one colour would say it once.
- With its longest numbers the speed keeps 6 px (408 km/h) and 8 px (000) to the tyre box, 23 px at 118.
- The film's light and rims as ready parts are in the hero library since 21:07 UTC (`claude/tools-blender-film`): use them when the housing is rendered again.
- The dial's figures as wide as the car's (Project Lead, 2026-12-23 01:32 UTC): Orbitron 700 drawn 1.28 times as wide with the letter O as its zero, or ten strokes of our own, as one small change after the merge. The words of the plan: `D:\FH6\orchestrators\reviewers\modern\dashes\t50_floodlit.md`.
- The compact layout keeps Saira Condensed 800 for its gear: at the 168 px that its box asks for, an R in Saira 700 would reach 111 px on a cap of 106. Ask Lead · Design when that layout is switched on.
- One rib of each switch carries a painted pointer line on the car (photo 08); ours are all alike.
- The two pedal bars have no label: the brake at the left screen's left edge, the throttle at the right screen's right edge.
- The housing's light is the same on the left and on the right; on photo 08 it differs a little.
- The figures of HP and MAX do not stand in one column, and the left screen is packed.
- The two strips of blue suede do not meet in the middle.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the game send tyre temperature in Fahrenheit or Celsius? | the real-game check | 2026-12-16 |
