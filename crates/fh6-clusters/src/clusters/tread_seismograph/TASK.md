# TreadSeismograph: task

## Now

- Stage: plates
- Lead · Design passed the board (R0) on 2026-12-16 at 09:13, and the hardware of round 3 on 2026-12-22 at 07:12 UTC; the answers are under "Settled decisions" in AGENTS.md.
- Plates: round 1 was turned down by the build chat and round 2 was never rendered. Look-dev 3 of round 3 (2026-12-22 09:05 UTC) has nine lights balanced: every plate at p95 0.20 or less and 0.30 at most at 1:1, the hood view, and a first compact layout. The recipe follows it since `8004d4fc`, with satin needle bars. No master is rendered, and nothing has gone to Asset check.
- The paper of round 3 has no ComfyUI master yet. The recipe has two new seeds, 630103 and 630104, never rendered; the look-dev takes its grain from `tread_seismograph_soot_a.png`, which was rejected for smoke clouds and hatching. The Project Lead stopped all ComfyUI tiles on 2026-12-22 at 10:17 UTC until the fix of `claude/tools-comfy-tile-seam` is on `main`.
- On the branch, not on `main` (`9f8976e4`, 2026-12-22 10:08 UTC, pushed): research section 11, the records of board R2.1, the recipe of round 3, and the logic, compiled for its tests only: `record.rs`, `quarter_car.rs`, `road.rs`, `motion.rs`, `ground.rs`. `main` has only the scaffold and its eight goldens. Nothing is drawn yet.
- Do not clean up the worktree `%USERPROFILE%\Documents\FOV and Dash digtal clusters\.claude\worktrees\dash-tread-seismograph-82d52e`: its `assets/clusters/tread_seismograph/` (round 1) is not committed. The four files directly under `assets/` that a forge run rewrites are shared ledgers: never commit them.
- Needs: the 3070 now and Penpot beside it, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- These pages were rewritten on 2026-12-21 from `db9f2a48`. The old ones are in `D:\FH6\dashes\tread_seismograph\archive\pages_2026-12-21\`.

## Next action

Render the plates half of the recipe in the local lane: the forge command of SKILLS.md with `--only plates`. Look at one key first, at 1:1, for the points of item 1. The plates do not wait for the soot, because the dash lays the paper's grain over them itself (`mat_smoked` in `scene.rs`). It is proved when that key stands beside the crops of references 02, 04 and 06 at one scale.

The soot half (`--only soot`, seeds 630103 and 630104) waits until the fix of `claude/tools-comfy-tile-seam` is on `main`. Then vet both tiles at 1:1 for clouds, hatching and the seam, and name the better one in `GRAIN_FROM` of the recipe.

## Left, in order

### 1. The masters
Lane: a build slot, the 3070, a review
The recipe is written: the scene in `scene.rs`, both views, three light keys, the still and the spun end faces, its own knee and caps. Render one key first and look at these points at 1:1, then all of them:
- the glass of the stylus shows by its own rim (Lead · Design's answer of 07:12 UTC names it);
- the needle bars, which look-dev 3 had too dark;
- the hood row inside its envelope;
- warmer paper at the same luminance: the two colours of `smoked` in `scene.rs` have red over blue of 1.15 and 1.76, the photo 2.0; and a bare margin of uneven width.

Send Asset check one row with everything: the soot, the plates on all three keys in both views, and beside them the crop of reference 04, the Weston photos (01, 02) and the Kinemetrics pen box (06). If a part goes black, give it something bright to mirror; do not paint the metal grey.
Done when: Asset check passes one soot and the plates on all three keys.
- Done: no

### 2. Board R3, asked once
Lane: Penpot, a review
R3 holds all that is still open on the picture, so that Lead · Design answers the board (R0) and the plates (stage 4) in one request:
- the passed parts at 1:1 beside references 02, 04 and 06 and film still 02;
- records drawn from `record.rs`, their far part as a band, the rpm trace in one width, the head at the stop on the limiter;
- driving frames with neither grain nor holes in the end faces, as `paper_blur` gives them: sheet 2 shows both at 58 mph;
- the compact 1200 x 540 layout (gear cap at least 168 px, speed at least 84 px in its own pixels), the housing for the no-wheel cockpit (a HUD is a frameless pane), a low-rpm and a high-rpm car, and top gear, where the shift look stays off;
- the Porsche wordmark readable at 1:1 in each frame (it is 16 px high in the cockpit now), and the name TJX once.

Done when: all of them are on `07 · TreadSeismograph`, `RESEARCH.md` has its housing section, and Lead · Design has passed R3 and the plates.
- Done: no

### 3. The logic, finished
Lane: none
The five files stand with their tests, and the head runs on to the stop since `28413d48`. One part is missing: the far band, the lowest and highest value of each screen row from bin 38 on (hood 34).
Done when: the quarter-car gives 1.36865 and 11.94657 Hz (within 1e-4), the far band has a test, and GitHub's `check` is green on the head.
- Done: no

### 4. The wheels in the review runs
Lane: none
`road::fill` gives a review packet its four wheels: bumps, a kerb on the left, a puddle on the right, the rear wheels a wheelbase later. Its call belongs in `review.rs`. Ask the coordinator again, this time with the call to paste.
Done when: a review render shows the kerb strike, or the coordinator's no is written here with the way round it.
- Done: no

### 5. First build, paper at speed included
Lane: a build slot, the 3070, a review
Replace the scaffold in both views and the compact box from board R3 with the passed plates, and compile the logic into the dash. Grow the row in `docs/TELEMETRY_USAGE_MATRIX.md` to the per-wheel fields. Judge 60 m/s, a lock-up and the four moving carriages in the same round.
Done when: `mod.rs` has no `Scaffold::new`, `dash_gates` passes, the trace at 60 m/s is a smeared line with no crawl, the flash audit of the 27 limiter frames and of a lock-up names only the stop lens as the strobe, and Lead · Design passes the code render against the board.
- Done: no

### 6. Verify
Lane: the 3070, WSL goldens
Done when: the blind read passes, the live bench is under 0.3 ms of CPU for the dash and 0.5 ms of GPU active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Top gear (no shift cue) and the held limiter are the two checks Lead · Design carried over from the board.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED TreadSeismograph` is posted.
- Done: no

## While you wait

- **The head at the stop, on the board.** `motion.rs` runs it on to the limiter's rpm. Do the same in `board_r3.mjs`, whose rpm trace also needs one width.
- **The far band,** with its test, in `record.rs`.
- **The paper of item 1:** the two colours of `smoked` and the uneven margin in `scene.rs`, so that the first render shows both.
- **The frames of R3 that need no plate:** compact box, housing, the two cars, top gear, wordmark and name, in `board_r3.mjs`. It writes SVG and HTML with node.
- **The evidence sheet for stage 4:** crops of references 02, 04 and 06 at 1:1 beside the look-dev.
- **`RESEARCH.md`.** Add the section "Housing in the wheel delete", and correct 11.10: reference 04 was not among the photos viewed there, and it shows a pale scratch on dark soot.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May `review.rs` give this dash its wheels with one call of `road::fill`? | the coordinator | 2026-12-01 |
| Which way does suspension travel run, what sign does slip ratio have for spin and for lock, and what is the unit of tyre temperature? Until a log from the real game shows it, temperature stays hidden or uses a learned window | a packet log from the real game, through the coordinator | 2026-12-01 |
| Line 88 of `CATALOG.md` calls this dash Motorsport | orch-github, mail row still open | 2026-12-16 |
| The warm hue is allowed "at the same luminance". Is that the board's 0.006, or the 0.017 behind the pen on the round 3 sheet? At 0.006 a grain of ±3% is less than half a step of 8 bits, and a half shadow is 8 steps instead of 12 | Lead · Design, with the masters | 2026-12-22 |
| On R2.1 the spin band has amber edges and a white centre line. On sheet 2 that reads as a road with lane lines, which this dash forbids, and the real band (reference 08) is one solid mark. May ours be one solid amber band? | Lead · Design, on R3 | 2026-12-22 |
