# T50Floodlit: task

## Now

- Stage: the code is done and the direction check posted (2026-12-22 22:15 UTC, go with changes, all in); the closing review runs on the final set
- The board is final (R0 at 07:12 UTC, five photo answers at 13:07, stage 4's changes, last patch 42 at 17:36) and stands on Penpot page 07.
- The metal is in the code since `4559174f`: `plates.rs` draws the housing and the lamps' light, `dial.rs` the print, `hardware.rs` the shadows and the plain stand-ins.
- Lead · Design saw the four changes of stage 4 in the code at 18:44 UTC: yes to all six questions, and one change, the step into the shift. orch-hypercar at 18:49: one no, the boxes behind the figures. Both are in; the answers: `D:\FH6\dashes\t50_floodlit\look\code_look\`.
- TJX's film is the bar since 20:08 UTC ("keep going, make them all look like the blender renders"): the ring, the blocks, the needle, the bezel and the gear cap got their light and depth from photos 01 and 08 for it (`HISTORY.md`). Lead · Design said yes on the sheet of `beside_film.py` at 20:06 and again at 22:16 UTC.
- Asset check passed the whole plate v4 at 18:27 UTC, and at 22:35 UTC `cap_day.png`, `cap_compact_day.png`, `wall.png`, `wall_all.png` and `wall_grain.png`. The bezel's light at twelve o'clock passed at 23:24 UTC (Check 7). The strip under both screens in `housing_k0` to `_k2.png`, folded at its double seam like the car's, passed at 01:55 UTC on 2026-12-23 (Check 8, `f2cc3a51`): every plate of the dash has passed.
- The dash has its own hole in the carbon plate (`binnacle.rs`) and its housing switch (`housing.rs`).
- The captions want Jost 800, which comes with PR 243 (the shared train of 2026-12-23), and the gear wants Saira 700, which comes with PR 277: the last goldens wait for both. Until then a local copy of `assets/fonts/fonts.json` with 800 in Jost's `instances` and 300, 400, 450, 500, 600, 700 in Saira's gives the right letters; never commit that file here.
- The race review states (`race_<state>`) show tyre temperatures, fuel and grip since the coordinator's yes of 18:03: `review::RACE_PAGE`.
- Colour, limiter and motion: `motion.rs`, with tests. The goldens are stale until the last picture is in.

## Next action

The strip under both screens is new (Project Lead, 23:09 UTC: the one part that did not hold beside the film). It has passed Asset check, and Lead · Design said at 01:57 UTC on 2026-12-23: "yes, as real as the film. The whole dash has its film yes now, go on to the gate." The gear is Saira 700 since then (TJX: "Way better font"); its picture, old above new, is with Lead · Design, before the goldens (`D:\FH6\dashes\t50_floodlit\look\gear\2026-12-23_gear700_old_new.png`). When PR 243 (Jost 800, small words) and PR 277 (figures that keep together) are on `main`: merge it; the speed and the other live figures take `TextStyle::set_figures` in place of `.tabular()`; TJX's logo takes its light through `LogoStyle::own_light` once orch-osd has it on `main`; the line for the two screens in `D:\FH6\orchestrators\reviewers\modern\MODERN.md`. Then the whole review set, the goldens on GitHub, the live bench, the closing review in `D:\FH6\dashes\t50_floodlit\handover\` and orch-hypercar's gate.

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
- Lead · Design, 2026-12-22 22:16 UTC: the bars round the two screens are lit evenly from end to end (1.1 to 1.3 times). A fall of light along them, laid over the finished plate, brings the housing to the level of the dial. The strip under them has its fall since then; a little less light at its outer ends would be better still (Lead · Design, 2026-12-23 01:57 UTC).
- The film's light and rims as ready parts are in the hero library since 21:07 UTC (`claude/tools-blender-film`): use them when the housing is rendered again.
- The dial's figures as wide as the car's (Project Lead, 2026-12-23 01:32 UTC): Orbitron 700 drawn 1.28 times as wide with the letter O as its zero, or ten strokes of our own, as one small change after the merge. The words of the plan: `D:\FH6\orchestrators\reviewers\modern\dashes\t50_floodlit.md`.
- The compact layout keeps Saira Condensed 800 for its gear: at the 168 px that its box asks for, an R in Saira 700 would reach 111 px on a cap of 106. Ask Lead · Design when that layout is switched on.
- One rib of each switch carries a painted pointer line on the car (photo 08); ours are all alike.
- The two pedal bars have no label: the brake at the left screen's left edge, the throttle at the right screen's right edge.
- The housing's light is the same on the left and on the right; on photo 08 it differs a little. The bar over each screen ends square.
- The figures of HP and MAX do not stand in one column, and the left screen is packed.
- The two strips of blue suede do not meet in the middle.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the game send tyre temperature in Fahrenheit or Celsius? | the real-game check | 2026-12-16 |
