# T50Floodlit: task

## Now

- Stage: code, plates, stage 4 passed (Lead · Design, 2026-12-22 16:47 UTC: "PASS for the metal: its code may start now")
- The board is final (R0 at 07:12 UTC, five photo answers at 13:07, stage 4's changes, last patch 42 at 17:36) and stands on Penpot page 07.
- The metal is in the code since `4559174f`: `plates.rs` draws the housing and the lamps' light, `dial.rs` the print, `hardware.rs` the shadows and the plain stand-ins.
- Lead · Design asked for four changes on the way and no new plate round: an evenly lit wall with a crisp line on its lip; one red step parallel to the rail; vanes shaded by the hood; leather of hue 210. All four are in the code and the recipe. Their answer and sketches: `D:\FH6\dashes\t50_floodlit\look\stage4\review_lead-design\FINDINGS.md`.
- Asset check (16:52 UTC) passed the dial's pictures, the needle, the strobe and the tyre lamp, and asked for three things in one more render of the housing: matt dark knob faces, a fine grain on the metal, folds of its own on the left brow. That render is in (17:25).
- The captions want Jost 800, which comes with PR 243 (the shared train of 2026-12-23): the last goldens wait for it. Until then a local copy of `assets/fonts/fonts.json` with 800 in Jost's `instances` gives the right letters; never commit that file here.
- The race review states (`race_<state>`) show tyre temperatures, fuel and grip since the coordinator's yes of 18:03: `review::RACE_PAGE`.
- Colour, limiter and motion: `motion.rs`, with tests. The goldens are stale until the last picture is in.

## Next action

The code render beside photos 01 and 08 to Lead · Design, who looks at the four changes of stage 4 there; the housing and the wall back to Asset check; then the direction check on that build against `renders\2026-12-22_dc_expectations.md`.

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
- Done: stage 4 PASS at 16:47 UTC, Asset check PASS for seven of the pictures at 16:52; the housing rendered once more at 17:25 (knob faces, grain, the left brow's folds) and waits for its check

### 4. Code for board v5
Lane: a build slot, the 3070, a review
Draw from `motion.rs`. The limiter must also show in top gear: the `RevLatch` in `mod.rs` clears it with `no_shift_cue`, the one in `motion.rs` does not.
Done when: the render matches the board and passes the direction check; only the 12 o'clock window strobes, and it is dark at the shift; the limiter shows in top gear, with a test; the needle never reads under the new rpm after an upshift, nor past the data; the print holds its three Face light levels; the G dot has one filter; the dash's tests and `dash_gates` pass.
- Done: the board, the metal, the lamps' light, the needle's picture, the housing's light with lateral G; the limiter in top gear with its test. Open: the first render's findings, the housing's row in the OSD, and after the merge the compact layout through `layout.compact`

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
- One rib of each switch carries a painted pointer line on the car (photo 08); ours are all alike.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the game send tyre temperature in Fahrenheit or Celsius? | the real-game check | 2026-12-16 |
