# T50Floodlit: task

## Now

- Stage: plates
- Board v5 and its compact layout passed R0 on 2026-12-22 at 07:12 UTC: Lead · Design, all six questions yes (`D:\FH6\dashes\t50_floodlit\boards\v5_review_orch-reviewers\FINDINGS.md`). At 07:58 UTC they confirmed it for the final frames, and orch-hypercar said yes too. The suede and the plate may start.
- Every note of both is on the board since 08:22 UTC (`P2_board_after_fixes.png`): a gap before the peak figure and before HP, the brows inside x 1176 to 2664, the 12 o'clock window dark until the limiter, and at the shift a black ground with amber only in the rays and on a brighter rim. The plate has to follow that ground.
- Since `81ca538b` (2026-12-22 09:34 UTC) the branch has the recipe of plate v4 (the suede, the whole scene, six lamp pictures, blocks, needle) and, since `037fbb83` (09:56 UTC, the head), two modules with their tests that the drawing does not use yet: `motion.rs`, and `scale.rs` with the place of every figure on any car. None of it is rendered: a look test of the dial waits in the local lane since 08:04 UTC, the recipe's tests in the build lane since 07:49 (GitHub's `check` runs them on every push now). The runtime files and the drawing are still plate v3.7 and code round 4c (`47937f06`, 2026-12-16 14:37 UTC); `main` holds the scaffold.
- Round 4c passed the plate's 1:1 look (Lead · Design, 2026-12-16), Asset check, 20 dash tests, `dash_gates`, clippy, fmt, and goldens twice on WSL lavapipe (`b2adc340`). Board v5 replaces its hardware, so all of it runs again.
- Measured on round 4c: GPU p99 0.287 ms; flash audit yes over 27 limiter frames; gear 13.5:1 or better, speed 6.8:1 or better, printed scale 2.2:1. Board v5 gives the scale 3.0 to 5.3:1 (the chat's numbers, in its R0 request).
- Answered no at the direction check: a cold reader did not recognise the car, and the face, lenses and panes read as flat layers.
- Needs: the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 and checked against `037fbb83` on 2026-12-22. The old ones are in `D:\FH6\dashes\t50_floodlit\archive\pages_2026-12-21\`.

## Next action

Queue the suede in the local lane: one seamless 4096 px master in neutral grey with its nap one way. Its recipe is on the branch (`SUEDE`, seed 50120); after it, one row in Asset check's inbox with your FG answers. While it waits, send Lead · Design the one picture of item 2 with the five open questions: the plate must not be rendered before the answers.

## Left, in order

### 1. The suede master
Lane: the 3070, a review
One texture serves two places on board v5: black on the hood's underside, the car's blue on the lower dash.
Done when: it has passed Asset check with no blotch and no repeat at 1:1, and its recipe and seed are in the dash's `ASSETS.md`.
- Done: no

### 2. Five answers before the plate is rendered
Lane: a review, Penpot
The board passed with a needle that reaches into the raised blocks, bent streaks and a red patch on the rail; the photos show something else. One picture and one request settle all five open questions while the suede waits in the queue. The recipe of plate v4 already has the tip at 197 and the bent streaks, so after the render each no would cost a new plate.
Done when: Lead · Design has answered the open questions below and `gen5.mjs` follows the answers; Penpot page 07 holds the full and the compact layout; `RESEARCH.md` has "Housing in the wheel delete"; Orchestrator · Scrim & dash fit says yes to the compact box.
- Done: no

### 3. The new plate, its lamp layers, the needle and the cap
Lane: the 3070, a review
In round 4c the tube is a black cut-out, the brows are flat strips, the face has thin even rays, the blocks are printed and the lenses are flat. One build makes all of it: the housing under the studio, the dial under its lamps ([SKILLS.md](SKILLS.md), "Blender plan"). Look at a small, low-sample render of the lamp layers first: it shows wrong tops, bent streaks and a dark foot in minutes.
Done when: the plate passes Asset check and Lead · Design's 1:1 look, beside photos 01, 02 and 08 and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`; on the lamp layers every top is darker than its flanks, and the unrolled streaks come in pairs.
- Done: no

### 4. Code for board v5
Lane: a build slot, the 3070, a review
Draw from `motion.rs`. The limiter must also show in top gear: the `RevLatch` in `mod.rs` clears it with `no_shift_cue`, the one in `motion.rs` does not.
Done when: the render matches the board and passes the direction check; only the 12 o'clock window strobes, and it is dark at the shift; the limiter shows in top gear, with a test; the needle never reads under the new rpm after an upshift, nor past the data; the print holds its three Face light levels; the G dot has one filter; the dash's tests and `dash_gates` pass.
- Done: no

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

- **Make the picture for item 2** from `gen5.mjs`: the dial with `NEEDLE` at 179, `TILT` at 0, an open 4 and the red zone as a raised land, beside photos 01 and 08 at the same size. File it with the open questions in one request.
- **Draw from `motion.rs` and `scale.rs`,** on the procedural hardware first: rev stages, lamps, needle, held figures and the figures' places have their tests. Then the old `RevLatch` in `mod.rs` goes, and with it the test `no_shift_cue_shows_neither_shift_nor_strobe`, which asserts that top gear shows no limiter. The place and the depth of the two shadows are not in `motion.rs` yet: write them there, with tests.
- **Make the recipe ready for each answer:** the tip at 197 or 179 with nearly parallel sides (`NEEDLE_HALF` tapers from 10 px to 5), the streaks bent or straight (`bend`), the land on the wall. Blocks and needle get the studio's light there and none from the lamps: compare their tops and flanks with photo 01. Its knobs have 48 ribs: count the flutes on photo 09, and measure the lit ring at a knob's base.
- **`RESEARCH.md`, what `81ca538b` left out:** the needle's tip at 0.87 R, the raised land from 11.5 to 12.5 on photo 01, and the emblem at 3 o'clock, a mermaid with a mirror and a comb, as on the [Murray clan crest](https://www.scotlandshop.com/tartan-finder/murray).
- **Fill the evidence sheet** for item 3 with photo 01's tones, and leave a column for ours: figures 0.75 to 0.92, hub side 0.77 and top 0.035, block end 0.23 and top 0.03, wall 0.16, streaks 0.03 to 0.33, face between them 0.013.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The passed board draws the needle to 197 px, 10 px into the ring of raised blocks. On photo 08 the tip stops short of them, at 179 on our scale. 179 for the plate and the code? | Lead · Design | 2026-12-22 |
| Its streaks bend for an eye 9 degrees above the axis, and the recipe of plate v4 bends the rendered light to match. We look straight at the screen, and the dial is a true circle. Straight ones? | Lead · Design | 2026-12-22 |
| The red zone as the car's raised land on the wall (photo 01, 11.5 to 12.5), in place of the red patch on the rail? | Lead · Design | 2026-12-22 |
| The yes lists the block tops as print at 0.62. The board draws them at 0.03, as the car has them. Keep them steel? | Lead · Design | 2026-12-22 |
| With six lamps the needle's true shadows are under 40% deep over two thirds of the sweep. The board's constant depth, or the true one with a least value? | Lead · Design | 2026-12-22 |
| Does the game send tyre temperature in Fahrenheit or Celsius? | the real-game check | 2026-12-16 |
