# GeodesicWell: task

## Now

- Stage: plates. Board R2.6 has its yes (Lead · Design, 2026-12-22 23:32 UTC: R0 PASS, no new board), and its three changes are drawn and measured on it: 321 contrast readings yes, seven moving runs clean.
- The recipe is new since 2026-12-23: ring, clips, lens and ball in one Blender scene under the board's own studio (`geodesic_well/scene.rs`). It runs on the processor in small; its first look test on the card waits in the local line. Small processor renders of every part stand in the board's frames in `renders\look1_all_parts\`; measured on them, every part stays at or under 0.20 (95 %) and 0.35 (most) in each view, lean and light key.
- On the branch, not on `main`: the sheet and the ring (`field.rs`), the rendered ring and its clips on the live one (`hoop.rs`), what the ball shows (`mirror.rs`), the gleam of a wire (`wire.rs`), the movers (`motion.rs`), all with tests, and the recipe for ring, clips, lens and ball. `main` is merged in (2026-12-22 22:52 UTC). `main` has only the scaffold and its eight goldens. Nothing is drawn in code yet.
- Nothing has gone to Asset check yet.
- The build chat works in `%USERPROFILE%\Documents\FOV and Dash digtal clusters\.claude\worktrees\frosty-bardeen-df00f1`.
- The pages of before 2026-12-21 are in `D:\FH6\dashes\geodesic_well\archive\pages_2026-12-21\`.

## Next action

Resting since 2026-12-23 01:55 UTC for the weekly allowance; Lead · Efficiency rings when it is back. The look test waits in the card's line and runs without the chat. Then, in this order: (1) the look test, below; (2) the lettering picture, step 2b, which needs no card.

When the look test is back (14 small pictures of the cockpit and the hood in the forge scratch, folder `look`; first restore the shared ledgers that `asset-forge` rewrote): put them into the board's frames with `gen_look.js` (in `renders\look1_all_parts\sources\`; `after_look.sh` there runs all of it; start it with `TIP=ball`; it takes ring, light, glow, lamp, clips and ball, and needs R2.6's `sources\` beside it), lay the result beside the film with `reviewers\film-bar\beside_film.py`, and judge the ring, the lens, the clips and the ball at 1:1 and 4 times: steel all the way round, light that changes along it, the tube a lamp in glass, the lens a stone in a seat. Then the full run (87 pictures; time it from the look test and tell Lead · Efficiency when it is over 5 minutes), the plate to Lead · Design for its binding film-bar yes, and to Asset check as one row.

## Left, in order

### 1. The plates, in one run
Lane: the 3070, a review
Ring (at four leans, three in the hood), its light, the lamp's light, the clips and the ball, for three views and three light keys. Right when the ball has a dark lower half, a key you can name and a thin lit edge; the ring's near point in `ball_cockpit_lit.exr` lies 0.20 of the radius under the centre; the dark lens reads as a stone in a seat; and the hoop reads as steel all the way round beside the film. If a part goes black, give it light shapes to mirror; do not make the metal grey.
Done when: Asset check passes them, with every highlight at or under 0.35 on all three light keys, and Lead · Design has said yes beside the film.
- Done: no

### 2. R2.6 on the Penpot page
Lane: Penpot
The board is drawn on the CPU; the page `07 · GeodesicWell` gets the final pictures of the three views at 1:1 once Lead · Design has answered, and their ids go into [README.md](README.md). The board carries TJX's pearl logo (`D:\FH6\shared\logos\tjx\tjx_dial.png`), no Porsche.
Done when: the page holds the views, and Lead · Design has passed the masters at 1:1 (stage 4).
- Done: no

### 2b. The new lettering
Lane: none, then a review
The Project Lead's row of 2026-12-23 01:32 (TJX, 2026-12-22: "Way better font"): gear Albert Sans 600, cap 168; speed Albert Sans 500, cap 88, with `set_figures()`; boost and lap values Albert Sans 600, cap 40; mph, boost psi and lap 3 in Albert Sans 600, cap 30, lower case, no extra spacing. Everything else stays as passed on R2.6. `set_figures()` and `stretched()` come to `main` with pull request 277. The page: `D:\FH6\orchestrators\reviewers\modern\dashes\geodesic_well.md`, with `MODERN.md` beside it.
Done when: one picture, old above new, has Lead · Design's yes. It is needed before the goldens.
- Done: no

### 3. The maths, tested
Lane: none
The sheet, the camera, the cells, the arms, the lean, the limit to the side, the loop in the ball, the tear and its shortest time, the start-up and the crash are written with tests, in files with no `Painter`. Since 2026-12-23 also the gleam of a wire (`wire.rs`, checked against the board's own numbers) and the map that moves a picture onto the live ring with the choice of the two nearest leans (`hoop.rs`: under every load up to 3 g within 0.7 px of the line, and the tube within a sixth of its height). The clips have a map of their own: each mark of the car's scale (`Scale::marks`) takes the nearest of the 36 and moves it to its place, fitted to the part of the arch that the eye sees (`Hoop::clip`: no corner more than a pixel off at 3 g).
Done when: the tests of `RESEARCH.md` section 4 and the loop's numbers pass, and each mover passes at 60, 120 and 144 Hz.
- Done: yes, 2026-12-23 (65 tests)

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

- **The lit stretch of the tube** is written (`Hoop::lit`: a body and two round tips on the picture, 65 tests). Draw its strokes over each other with the picture of the lit glass, never as added light: where two pieces overlap, added light doubles. So the recipe gives the lit glass alone (`ring_*_lit`, the steel cut out) and what it throws on the steel as a second picture (`ring_*_glow`), which is added in one stroke.
- **The matrix row** (`docs/TELEMETRY_USAGE_MATRIX.md`), in the change that draws the dash.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Combined slip: what does 1.0 mean, and which sign does the slip angle have? Until a log from the real game shows it, the tear uses beta over 6 degrees | a packet log from the real game, through the coordinator | 2026-11-28 |
