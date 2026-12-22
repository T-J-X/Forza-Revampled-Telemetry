# TreadSeismograph: task

## Now

- Stage: plates, paused on 2026-12-22 at 20:50 UTC. Lead · Efficiency rings when it is this dash's turn (group 4). Nothing of this dash waits in a line.
- Lead · Design passed the board (R0) on 2026-12-16 at 09:13, and the hardware of round 3 on 2026-12-22 at 07:12 UTC; the answers are under "Settled decisions" in AGENTS.md.
- Plates: round 1 was turned down by the build chat and round 2 was never rendered. Look-dev 3 of round 3 (2026-12-22 09:05 UTC) has nine lights balanced: every plate at p95 0.20 or less and 0.30 at most at 1:1, the hood view, and a first compact layout. The recipe follows it since `8004d4fc`, with satin needle bars. No master is rendered, and nothing has gone to Asset check. The queued render lapsed at 12:22 UTC on 2026-12-22; it would have come out too dark ("Next action", 2).
- The paper of round 3 has no ComfyUI master yet. The recipe has two new seeds, 630103 and 630104, never rendered; the look-dev takes its grain from `tread_seismograph_soot_a.png`, which was rejected for smoke clouds and hatching. ComfyUI tiles may run again: the seam fix is on `main` since 2026-12-22 (`c8eb8d7b`).
- On the branch, not on `main`: research sections 11 to 13, the records of board R2.1, the recipe of round 3, and the logic, compiled for its tests only: `record.rs`, `quarter_car.rs`, `road.rs`, `motion.rs`, `ground.rs` and `rail.rs`, the rpm scale's geometry; 48 tests. GitHub was all green on `4a4c189f` (run 51038333258); only pages changed since. `main` has only the scaffold and its eight goldens. Nothing is drawn yet.
- The worktree is `dash-tread-seismograph-82d52e`; it holds nothing uncommitted. The four files directly under `assets/` that a forge run rewrites are shared ledgers: never commit them.
- Scripts: `D:\FH6\dashes\tread_seismograph\boards\gen\round3\`. The 50 light passes of look-dev 3: `D:\FH6\archive\scratch-caches_2026-12-22\tread_seismograph\ts3\out\`. New rounds go into a new folder.
- Needs: the 3070 now and Penpot beside it, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- These pages were rewritten on 2026-12-21 from `db9f2a48`. The old ones are in `D:\FH6\dashes\tread_seismograph\archive\pages_2026-12-21\`.

## Next action

1. **Merge `origin/main` once** (364 commits behind on 2026-12-22). Take its `AGENTS.md` and `SKILLS.md`, then add from the branch's motion table what main's lacks. Read BRIEFING sections 2 to 4 and 6, `PRE-CHECK.md` and `reviewers\film-bar\README.md`: all three are newer than round 3.
2. **Two more lamps in `scene.rs`.** At the final balance the upright's front edge has a median of 0.013 at 1:1, the drum's inner end 0.013 and the pen box 0.010; the black titanium of film still 03 has 0.052. The nine lamps cannot mend that, because none stands where these faces look. In model px, with the eye at (0, -122, 820):
   - a face turned to the viewer mirrors the floor in front: from the front uprights the point (-2170, 957, 2000), and +2170 on the right. Lamp `low_front`: at (0, 850, 2000), 5200 x 700, power 0.4 to start with;
   - a drum's inner end mirrors the dark under the belts: (816, 1126, -2200) from the front left, -816 from the right. Lamp `low_back`: at (0, 850, -2200), aimed at (0, 217, -300), 2800 x 1100, power 0.4.
   The start values are computed, not rendered. The flanges and the web stay blackened; only what they mirror changes.
3. **Browner paper in the same change:** red over blue 2.0 at luminance 0.017, measured on the render. The base colours of `smoked` have 1.15 and 1.76 and come out at 1.1 to 1.3, because the neutral sheen of the coat thins the hue. A bare margin of uneven width goes in too.
4. **One look test on the 3070** with a light pass for every lamp (`groups_exr`): front row, rear row, one pen, one strip. Then `bal.py` and `regions.py` balance and measure on the processor. Wanted: a median of 0.04 or more on the faces named in 2, p95 at most 0.20, peak at most 0.30.
5. **The soot,** `--only soot`, seeds 630103 and 630104; `a` and `b` are damaged. Check both with `asset-forge tile-vet` and at 1:1 beside their 1024 px base, and name the better one in `GRAIN_FROM`.
6. **The masters,** `--only plates`: one key first, then all. `fg1_sheet.py` puts the plates beside film stills 02, 03 and 07 and references 02, 05 and 06.

## Left, in order

### 1. The masters
Lane: a build slot, the 3070, a review
The recipe is written: the scene in `scene.rs`, both views, three light keys, the still and the spun end faces, its own knee and caps. Render one key first and look at these points at 1:1, then all of them:
- the glass of the stylus shows by its own rim (Lead · Design's answer of 07:12 UTC names it);
- the needle bars, which look-dev 3 had too dark;
- the hood row inside its envelope;
- warmer paper: the two colours of `smoked` in `scene.rs` have red over blue of 1.15 and 1.76, the photo 2.0. Its luminance is 0.017, that of the round 3 sheet that Lead · Design passed; the warm hue has that luminance too (Lead · Design, 2026-12-22, no. 147);
- a bare margin of uneven width.

Send Asset check one row with everything: the soot, the plates on all three keys in both views, and beside them the crop of reference 04, the Weston photos (01, 02) and the Kinemetrics pen box (06). If a part goes black, give it something bright to mirror; do not paint the metal grey.
Done when: Asset check passes one soot and the plates on all three keys.
- Done: no

### 2. Board R3, asked once
Lane: Penpot, a review
Drawn in `board_r3.mjs` with look-dev plates: states A to G, both parallax ends, the upshift and the parked car, each in cockpit, hood and the 1200 x 540 box; `compact.sh` sets the box into the GT-R and the Subaru. Its recorders are at 0.86 and its sideways step is 0.05 m, or the uprights run into the round corners. New against R2.1, for the request: the hood row 23 px higher, the stop 4.5 px further out, the slide smear, the pen lift at a gear change, a fifth of the light in the strobe's dark half, paper that blurs at speed, satin needle bars, and "10" shifted to the right (36 px, hood 10, box 16).

R3 holds all that is still open on the picture, so that Lead · Design answers the board (R0) and the plates (stage 4) in one request:
- the passed parts at 1:1 beside references 02, 04 and 06 and film still 02;
- records drawn from `record.rs`, their far part as a band, the rpm trace in one width, the head at the stop on the limiter;
- the spin band as one solid amber band without a middle line; its edges may be a little rough, as on the 1889 record (Lead · Design, 2026-12-22, no. 148);
- driving frames with neither grain nor holes in the end faces, as `paper_blur` gives them: sheet 2 shows both at 58 mph;
- the compact 1200 x 540 layout (gear cap at least 168 px, speed at least 84 px in its own pixels), the housing for the no-wheel cockpit (a HUD is a frameless pane), a low-rpm and a high-rpm car, and top gear, where the shift look stays off;
- the Porsche wordmark readable at 1:1 in each frame (it is 16 px high in the cockpit now), and the name TJX once.

Done when: all of them are on `07 · TreadSeismograph`, `RESEARCH.md` has its housing section, and Lead · Design has passed R3 and the plates.
- Done: no

### 3. The logic, finished
Lane: none
The six files stand with their tests, and the head runs on to the stop since `28413d48`. Four parts are missing:
- the far band, the lowest and highest value of each screen row from bin 38 on (hood 34);
- the rpm trace in one width: `Rail::line` still narrows it from 5.3 to 0.7 px;
- `limiter_held`, on `main` now: `limiter_picture` in `motion.rs` returns it, with a test of 3, 5 and 8% bounces at 8 Hz;
- `limiter_style`, on `main` too: the stop's lens follows it, and stays lit in the steady style.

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

- **The rpm trace in one width,** in `rail.rs` and in `board_r3.mjs`. The head stands at the stop in both.
- **The far band,** with its test, in `record.rs`.
- **Steps 2 and 3 of "Next action"** in `scene.rs`, so that the first render shows them.
- **The frames of R3 that need no plate:** the solid spin band, the name TJX once, a low-rpm and a high-rpm car, in `board_r3.mjs`. Its `PAPER` is still `#121214`, the old 0.006. It writes SVG and HTML with node.
- **`RESEARCH.md`:** section 13 has the housing. Correct 11.10: reference 04 was not among the photos viewed there, and it shows a pale scratch on dark soot.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May `review.rs` give this dash its wheels with one call of `road::fill`? | the coordinator | 2026-12-01 |
| Which way does suspension travel run, what sign does slip ratio have for spin and for lock, and what is the unit of tyre temperature? Until a log from the real game shows it, temperature stays hidden or uses a learned window | a packet log from the real game, through the coordinator | 2026-12-01 |
| Line 88 of `CATALOG.md` calls this dash Motorsport | orch-github, mail row still open | 2026-12-16 |
