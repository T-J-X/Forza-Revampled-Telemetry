# GeodesicWell: task

## Now

- Stage: board R2.6 is with Lead · Design (request `GeodesicWell_board_R2.6`, 2026-12-22 23:24 UTC); orch-apple-vision said yes to it at 22:09 and to the steel wires at 22:27. The plates come after the answer.
- R2.6 draws the ring as an object (a dark steel hoop with a glass light tube in its groove), the floor as steel wires, the ball at the lowest point, the hood's eye at 296 units, at most 60 px to the side, and the ring's lean. `NOTE.md` in `D:\FH6\dashes\geodesic_well\boards\R2_round2\R2.6\` lists every change since R2.2, the measured table and the sizes for the plates; `sources\` has the programs that draw it.
- On the branch, not on `main`: the sheet and the ring (`field.rs`), what the ball shows (`mirror.rs`), the movers (`motion.rs`), all with tests, and the recipe for the ball and the jewel. `main` is merged in (2026-12-22 22:52 UTC). `main` has only the scaffold and its eight goldens. Nothing is drawn in code yet.
- The recipe is not rendered since preview 1 (2026-12-16), which was not used: its studio plate was a bright room, so the ball mirrored a grey ceiling. Nothing has gone to Asset check.
- The build chat works in `%USERPROFILE%\Documents\FOV and Dash digtal clusters\.claude\worktrees\frosty-bardeen-df00f1`.
- The pages of before 2026-12-21 are in `D:\FH6\dashes\geodesic_well\archive\pages_2026-12-21\`.

## Next action

Read the answer in `D:\FH6\orchestrators\mail\GeodesicWell.md` and change what it says no to, on the board first. Then bring the recipe up to the board: the hood's view with its eye at 296 units (its tests that name 11.7 and 20.2 degrees then read 13.7 and 21.8), the hoop with its tube, clips and red glass as strips unrolled along the ring, the board's lamps and fill, `texture::make_panorama` for the studio plate, and the floor's wires in the first look test. Read `film-grade-hardware` first and look at Tools · Blender's branch for `Rig::film`. Then one preview (`GEODESIC_WELL_PREVIEW=1`) in the local lane, with `--early`, held beside the film with `reviewers\film-bar\beside_film.py`.

## Left, in order

### 1. The ball, the jewel and the hoop, in one run
Lane: a build slot, the 3070, a review
The preview is right when the plate shows no room; the ball has a dark lower half, a key you can name and a thin lit edge; the ring's near point in `well_cockpit.exr` lies 0.20 of the radius under the centre; the dark jewel reads as a stone in a seat; and the hoop reads as steel all the way round beside the film. Then the 4096 px masters in one run. Send plate, ball, jewel and hoop to Asset check as one row. If the ball goes black, give it light shapes to mirror; do not make the metal grey.
Done when: Asset check passes all three, with every highlight at or under 0.35 on all three light keys.
- Done: no

### 2. R2.6 on the Penpot page
Lane: Penpot
The board is drawn on the CPU; the page `07 · GeodesicWell` gets the final pictures of the three views at 1:1 once Lead · Design has answered, and their ids go into [README.md](README.md). The board carries TJX's pearl logo (`D:\FH6\shared\logos\tjx\tjx_dial.png`), no Porsche.
Done when: the page holds the views, and Lead · Design has passed the masters at 1:1 (stage 4).
- Done: no

### 3. The maths, tested
Lane: none
The sheet, the camera, the cells, the arms, the lean, the limit to the side, the loop in the ball, the tear and its shortest time, the start-up and the crash are written with tests, in files with no `Painter`. Left: the gleam of a wire (its formula is in [RESEARCH.md](RESEARCH.md) 12.7) and the hoop's strip (angle by cross-section) as a tested table of segments.
Done when: the tests of `RESEARCH.md` section 4 and the loop's numbers pass, and each mover passes at 60, 120 and 144 Hz.
- Done: no

### 4. First build, with the calm floor in it
Lane: a build slot, the 3070, a review
Replace the scaffold in both views and the compact layout from board R2.6 with the passed sprites. Build the switch `geodesic_well.flow` with `true` and `still`. Grow the row in `docs/TELEMETRY_USAGE_MATRIX.md` to the fields the dash reads. One `preview-export` run gives the stills, both sequences and the flash audit.
Done when: `mod.rs` has no `Scaffold::new`, `dash_gates` passes, no line passes a point over 10 times a second, the flash audit of the 27 limiter frames names only the jewel as the strobe, and Lead · Design passes the code render against the board.
- Done: no

### 5. Verify
Lane: the 3070, WSL goldens
Done when: the blind read passes, the live bench is under 0.3 ms of CPU for the dash and 0.5 ms of GPU active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Top gear (no shift cue) and the held limiter are the two checks Lead · Design carried over from the board.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED GeodesicWell` is posted.
- Done: no

## While you wait

- **The gleam of a wire** and **the hoop's strip** of item 3, with tests.
- **The recipe's new passes** (Next action), compiled on GitHub; the look test itself waits for the card.
- **The matrix row** (`docs/TELEMETRY_USAGE_MATRIX.md`), in the change that draws the dash.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| How far does the ring lean per g? The board proposes 6 degrees per g, easing toward 12: 4.7 at 1 g, 6.7 at 1.65 g | Lead · Design, question 3 of the request | 2026-12-22 |
| Steel wires or flat lines for the floor? The board has the wires, with the flat lines beside them | Lead · Design, question 4 of the request | 2026-12-22 |
| Combined slip: what does 1.0 mean, and which sign does the slip angle have? Until a log from the real game shows it, the tear uses beta over 6 degrees | a packet log from the real game, through the coordinator | 2026-11-28 |
