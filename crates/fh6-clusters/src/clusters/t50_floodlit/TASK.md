# T50Floodlit: task

## Now

- Stage: plates, in review (stage 4)
- Board v5 and its compact layout passed R0 on 2026-12-22 at 07:12 UTC: Lead · Design, all six questions yes (`D:\FH6\dashes\t50_floodlit\boards\v5_review_orch-reviewers\FINDINGS.md`). At 07:58 UTC they confirmed it for the final frames, and orch-hypercar said yes too. The suede and the plate may start.
- Every note of both is on the board since 08:22 UTC (`P2_board_after_fixes.png`): a gap before the peak figure and before HP, the brows inside x 1176 to 2664, the 12 o'clock window dark until the limiter, and at the shift a black ground with amber only in the rays and on a brighter rim. The plate has to follow that ground.
- Lead · Design answered the five photo questions on 2026-12-22 at 13:07 UTC (`boards\v5_review_orch-reviewers\FINDINGS.md`, last section): needle tip at 179 with parallel sides, straight streaks each at its own strength, the redline as red cells in the unbroken rail with the car's step behind them, block tops steel at 0.03, shadows as deep as their lamp's share. Also yes: the open 4 and the blue (.012, .42, 1). "The plate can go"; no new board round, the redline is looked at once, with the plate at stage 4. All of it is on the board (patch 40, `boards\v5\p40\`, every check printed yes; redline 2.6:1 at worst, print needs 2.5) and in the code.
- Since `ce1d62ad` (2026-12-22 11:54 UTC) the dash draws board v5, with plain shapes where the rendered parts will go: `dial.rs`, `hardware.rs`, `panels.rs` and `mod.rs`, on top of `motion.rs`, `scale.rs` and `screens.rs`. The round 4c drawing is gone, and with it the test that hid the limiter in top gear. Its plate files in `assets/clusters/t50_floodlit/` are not drawn any more; they go when the new ones come. The goldens are stale until then.
- Four look tests in Blender (`D:\FH6\dashes\t50_floodlit\look\`, the picks and why in `DECISIONS4.md`) settled the metal and the light. Turned metal under a lamp that stands far away gives the car's streaks; the cuts must be finer than a pixel (0.35 to 0.7 px), because coarser ones show steps along a streak. The rim has the car's 160 notches, its key block and one light line. The housing takes its light from above, through a strip like the windscreen, and is exposed 1.6 stops down.
- All of that is in the recipe since `5eeaa5eb` (13:44 UTC), with each lamp's two streaks at the strength of photo 01, the panel under the dial, a white needle, and a computed start picture for the suede, because words alone gave draped cloth.
- Round 4c passed the plate's 1:1 look (Lead · Design, 2026-12-16), Asset check, 20 dash tests, `dash_gates`, clippy, fmt, and goldens twice on WSL lavapipe (`b2adc340`). Board v5 replaces its hardware, so all of it runs again.
- Measured on round 4c: GPU p99 0.287 ms; flash audit yes over 27 limiter frames; gear 13.5:1 or better, speed 6.8:1 or better, printed scale 2.2:1. Board v5 gives the scale 3.0 to 5.3:1 (the chat's numbers, in its R0 request).
- Answered no at the direction check: a cold reader did not recognise the car, and the face, lenses and panes read as flat layers.
- Needs: two reviews, then a build slot, then goldens (GitHub), then a panel seat.
- These pages were rewritten on 2026-12-21 and checked against `037fbb83` on 2026-12-22. The old ones are in `D:\FH6\dashes\t50_floodlit\archive\pages_2026-12-21\`.

## Next action

The plate is final and on the branch since `0f346520` (16:40 UTC, 2026-12-22). Two reviews are open: a row in Asset check's inbox, and stage 4 with Lead · Design (`D:\FH6\orchestrators\reviewers\requests\20261222-1641_T50Floodlit_plate_v4_stage4.md`: metal, hood area, the dial's light, the redline). Sheets and numbers: `D:\FH6\dashes\t50_floodlit\look\stage4\`. After stage 4's yes: `look\draft_code\plates_patch.py` puts the drawing of the metal into the code, then rustfmt, the old plate files out, the housing, and the new direction check against `renders\2026-12-22_dc_expectations.md`. A no opens only the part it names.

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
- Done: no. Rendered, measured and committed (`0f346520`); Asset check and Lead · Design have it since 16:41 UTC

### 4. Code for board v5
Lane: a build slot, the 3070, a review
Draw from `motion.rs`. The limiter must also show in top gear: the `RevLatch` in `mod.rs` clears it with `no_shift_cue`, the one in `motion.rs` does not.
Done when: the render matches the board and passes the direction check; only the 12 o'clock window strobes, and it is dark at the shift; the limiter shows in top gear, with a test; the needle never reads under the new rpm after an upshift, nor past the data; the print holds its three Face light levels; the G dot has one filter; the dash's tests and `dash_gates` pass.
- Done: everything the board draws as light or print, on plain shapes; the limiter in top gear with its test. Open: plates, lamp layers, the needle's sprite, the compact layout through `layout.compact`, the housing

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

- **`RESEARCH.md`, what `81ca538b` left out:** the needle's tip at 0.87 R, the raised land from 11.5 to 12.5 on photo 01, and the emblem at 3 o'clock, a mermaid with a mirror and a comb, as on the [Murray clan crest](https://www.scotlandshop.com/tartan-finder/murray).
- **Fill the evidence sheet** for item 3 with photo 01's tones, and leave a column for ours: figures 0.75 to 0.92, hub side 0.77 and top 0.035, block end 0.23 and top 0.03, wall 0.16, streaks 0.03 to 0.33, face between them 0.013.

## Next round

Ideas and small gaps that wait until after the merge: a PASS stays a PASS (`DASH-PIPELINE.md`).
- One rib of each switch carries a painted pointer line on the car (photo 08); ours are all alike.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the game send tyre temperature in Fahrenheit or Celsius? | the real-game check | 2026-12-16 |
