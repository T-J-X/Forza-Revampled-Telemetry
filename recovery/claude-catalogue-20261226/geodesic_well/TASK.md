# GeodesicWell: task

## Now

- Stage: plates
- On the branch, not on `main` (`59a40fbe`, 2026-12-22 09:58 UTC, pushed): research section 11, the records of the boards, the recipe for the ball and the jewel, and the maths with its tests, `field.rs` and `motion.rs`. `claude/limiter-hold` (PR 183) is merged in. `main` has only the scaffold and its eight goldens. Nothing is drawn yet.
- Lead · Design passed board R2.2 (R0, five yes) on 2026-12-22 at 07:48 UTC; the plates come next, without a new R0. R2.4 (09:45 UTC) is in force: no ghost 8s, no road ahead, the lit cup as an even bowl of light.
- Preview 1 of the plate and the ball (2026-12-16 14:02 UTC) was not used. The plate is a bright room with trusses, so the ball mirrors a grey ceiling, a flat grey patch and a pale floor. Nothing has gone to Asset check.
- The build chat is at work again since 2026-12-22, in the worktree `%USERPROFILE%\Documents\FOV and Dash digtal clusters\.claude\worktrees\frosty-bardeen-df00f1`. Its new recipe makes 13 passes in one run: the ball in two layers, the rim and the lattice in the steel as a reference, and the jewel dark and lit. It is committed and GitHub has compiled it (`21c0da0a`); it is not rendered yet.
- Needs: the 3070 now and Penpot beside it, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- The pages of before 2026-12-21 are in `D:\FH6\dashes\geodesic_well\archive\pages_2026-12-21\`.

## Next action

Raise the hood's eye in the recipe's `VIEWS` from 240 to 296 units first (item 2); the tests there that name 11.7 and 20.2 degrees then read 13.7 and 21.8 (computed). Build `asset-forge` from the branch head and run the preview (`GEODESIC_WELL_PREVIEW=1`) in the local lane. Its studio plate is a ComfyUI panorama: hold it against its 1024 px picture at 1:1 first, because the tiles and panoramas made between 2026-11-27 and the seam fix are damaged, with shards where the upscaler met leftover noise; the fix is on `main` since 2026-12-22 (`c8eb8d7b`). Put the new ball and jewel beside `preview1\ball_prev_sheet.png` and film still 06 at one size. It is proved when the plate shows no room; the ball has a dark lower half, a key you can name and a thin lit edge; the rim's near point in `well_cockpit.exr` lies 0.20 of the radius under the centre; and the dark jewel reads as a stone in a seat.

## Left, in order

### 1. The ball and the jewel, in one run
Lane: a build slot, the 3070, a review
Render the preview until the check above is yes, then the 4096 px masters of both in one run, the hood's pictures from its raised eye (item 2). Send plate, ball and jewel to Asset check as one row. If the ball goes black, give it light shapes to mirror; do not make the metal grey.
Done when: Asset check passes all three, with every highlight at or under 0.35 on all three light keys.
- Done: no

### 2. R2.4 on the Penpot page, with the last frames
Lane: Penpot, a review
- The ball lies at the lowest point of the dent and goes with it. The still gear and speed show how far the well has moved (Lead · Design, 2026-12-22, no. 144).
- The hood's eye goes up from 240 to 296 units. Then nothing has to be hidden. The ring keeps at least 12 px to gear and speed in every state (Lead · Design, 2026-12-22, no. 145).
- The arms close under the gear's own width: at most 60 px to the side at any G, eased, about 45 at 1 g, in the cockpit and in the hood. More G shows in the ring's tilt (Lead · Design, 2026-12-22, no. 146).
- R2.4 in cockpit, hood and compact, with the passed ball and jewel in place, and the kit's parts as the Blender plan says: groove, contact shade, loop in the ball.
- The housing for the no-wheel cockpit (a HUD is a frameless pane).
- A low-rpm and a high-rpm car; top gear, where the shift look stays off; the shift point at 1.65 g to the side; the hood at 1.65 g of braking. Check the hood's gear, which reaches the envelope's top edge at y 1540.
- The Porsche wordmark readable at 1:1 in each frame, and the name TJX once.

Done when: the page holds these frames, `RESEARCH.md` has its housing section, and in one request Lead · Design has passed the masters at 1:1 (stage 4) and seen the ring's tilt.
- Done: no

### 3. The maths, tested
Lane: none
The sheet, the camera, the cells, the arms, the tear, the start-up and the crash are written with tests. Left, in files with no `Painter`: the loop in the ball and the three rulings of item 2. This needs no plate and no board; GitHub's `check` runs the tests.
Done when: the tests of `RESEARCH.md` section 4 and the loop's numbers below pass, and each mover passes at 60, 120 and 144 Hz.
- Done: no

### 4. First build, with the calm floor in it
Lane: a build slot, the 3070, a review
Replace the scaffold in both views from board R2.4 with the passed sprites. Build the switch `geodesic_well.flow` with `true` and `still`. Grow the row in `docs/TELEMETRY_USAGE_MATRIX.md` to the fields the dash reads. One `preview-export` run gives the stills, both sequences and the flash audit.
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

- **The three rulings of item 2.** Put them into `field.rs` and `motion.rs`: the ball at the lowest point, the hood's eye at 296 units, the limit to the side, the ring's tilt. `facing` in `field.rs` says where the sheet turns its back on the eye: in the hood at 1.65 g of braking it must find no such place.
- **The loop in the ball.** Write it with these numbers as its tests, in ball radii from the centre, up positive. Cockpit: near point -0.205, side (0.742, -0.006), widest 0.882 at 0.279, far point 0.993. Hood, with its eye at 296 units: near point -0.105, side (0.726, 0.026), widest 0.896 at 0.285 (computed for the recipe's two views).
- **The missing frames of item 2.** Draw them on the CPU with the script in R2.4's `sources\` folder: two cars, top gear, the shift at 1.65 g to the side, the three rulings of item 2, and the contact shade in place of a black ellipse.
- **The evidence sheet.** Each of the kit's five parts as its R2.4 crop at 1:1 and 4x, an empty place for the crop of the code, and a crop of film still 03 or 06 beside it.
- **The housing section** of `RESEARCH.md` ("Housing in the wheel delete"), and the new matrix row.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| How far does the ring tilt per g? The ruling gives no angle: propose one on the frame at 1.65 g to the side | Lead · Design, with the masters (item 2) | 2026-12-22 |
| Combined slip: what does 1.0 mean, and which sign does the slip angle have? Until a log from the real game shows it, the tear uses beta over 6 degrees | a packet log from the real game, through the coordinator | 2026-11-28 |
