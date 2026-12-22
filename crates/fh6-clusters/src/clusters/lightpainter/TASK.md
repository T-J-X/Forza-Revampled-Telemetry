# Lightpainter: task

## Now

- Stage: plates
- Board R3 passed R0 on 2026-12-22 at 07:58 UTC: cockpit, hood and compact, with three changes. The shift is the brightest frame, the lens always keeps the last stretch of road, the speed is heavier. R3.1 (posted 08:57 UTC, 76 of 76 glance checks) has all three. In it the trail is the road that the car's lamps lit. R2.1 is history.
- Four things of R3 still stand in its sources or pictures (read on 2026-12-22, 09:24 UTC). The head light drops by 55% on the brake. The leg towards the lens is only 1.2 times as bright as the leg away from it (frames of 07:36 UTC). The rail's thread at rest is at 0.32. The label "SLIP 31° · ×6" is missing.
- The viewfinder plates of 2026-12-16 (17:18 UTC) show R2's 5 px brackets and 3 px rail. R3 draws other parts, so do not repair or file them. The bright chamfer line that orch-apple-vision asked for (17:20 UTC) moves to the new plates.
- On the branch, draft PR 181: board R2, the research, the plate recipe with 11 tests, and the first code with its tests: `trail.rs`, `odometer.rs`, `stops.rs`, `film.rs`, `lens.rs`. The PC is one commit ahead (`68a5ccd8`, 08:59 UTC). Uncommitted: a newer recipe and the plates of R2. `mod.rs` still draws the scaffold.
- Needs: the 3070 and Penpot now, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- The pages from before 2026-12-21 are in `D:\FH6\dashes\lightpainter\archive\pages_2026-12-21\`.

## Next action

Correct four things in `r3_road.py` and `r3_board.py` and redraw the three views: a leg towards the lens 2.6 to 3.4 times as bright as the leg away from it (now 1.2); a braked stretch no darker than the same leg without the brake (now 0.17 beside 0.37); the thread in the rail at rest at 0.20 or less (RL18; now 0.32); and the settled label "SLIP 31° · ×6" back in the drift frames. Queue no ComfyUI tile: the Project Lead stopped them on 2026-12-22 at 10:17 UTC (item 3).

## Left, in order

### 1. Board R3.1: four corrections, then Penpot
Lane: Penpot

The corrections are under "Next action". Two more things were not in the request, and the verdict does not name them. Log each with its picture, so that Lead · Design answers them together with the plates:
- ember tail lines, where the rule says red only for braking;
- brightness from the throttle alone, or also from the time spent (open questions).

Then bring the three views into Penpot.
Done when: the four corrections are in the pictures and measured, the logo or the name TJX reads at 1:1, and the Penpot ids are in `README.md`.
- Done: no

### 2. Save the work
Lane: none

Commit the recipe with explicit paths, without the shared ledgers and without R2's viewfinder plates. Push it with `68a5ccd8`, which is on the PC only.
Done when: the recipe is on GitHub, and the `check` workflow is green on that head.
- Done: no

### 3. Plates, in one GPU session
Lane: the 3070, a review

Two ComfyUI tiles (asphalt, guard stone), then in Blender the lit road strips, the viewfinder of all three views and the gear numerals, by the plan in [SKILLS.md](SKILLS.md). File them with the computed star, lamp and grain tables in one row of `asset-check\INBOX.md`, with the FG1 sheet and the one picture of the new shift and limiter that Lead · Design asked for. The tiles wait until the fix of `claude/tools-comfy-tile-seam` is on `main`: the tiles and panoramas that asset-forge made since 2026-11-27 are damaged, with shards where the upscaler met leftover noise (Project Lead, 2026-12-22 10:17 UTC). Keep the place in the line for the Blender parts that need no tile.
Done when: Asset check says PASS on every file, Lead · Design passes the three views at 1:1 in one look, and P3 and P4 are posted.
- Done: no

### 4. First build, with its fixture
Lane: a build slot, the 3070, a review

Ring, road strip, camera, rail, star, chevrons, gear, speed and logo in all three layouts, and a review path with stacked hairpins, braking, a drift and a camera move. The first `preview-export` then shows everything at once.
Done when: `mod.rs` has no `Scaffold::new`, the dash tests pass (stops, width, split, fade, jump reset), the review set holds the four events in both views, the compact gear and speed keep caps of at least 168 and 84 px in the 1200 x 540 box, and the direction check is posted with P6.
- Done: no

### 5. Verify
Lane: the 3070, a build slot, WSL goldens

Done when: the flash audit passes on 21 or more limiter frames, top gear shows no shift look, `dash_gates` passes with the matrix row updated, GPU and CPU are in budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a panel seat, a review, a build slot, WSL goldens

Done when: every closing line is answered, orch-apple-vision has run the panel, each confirmed finding is fixed, and `MERGED Lightpainter` is posted.
- Done: no

## While you wait

- **Prove the budget before the look is fixed.** Write the segment maths (road metres to one affine map and two widths) in a file with no `Painter`, and a test that counts instances and paints for a full ring in the three views. The chat plans one atlas and about 1,500 pieces (`D:\FH6\dashes\lightpainter\boards\R3\kit\R3_1_board_and_kit.png`, 2026-12-22 09:46 UTC).
- **Test the moving lens** (`lens.rs`) on the whole review path, pass, B-road and highway, at 60, 120 and 144 Hz: the last stretch of road never leaves the picture, also just after a hairpin.
- **Port the review path** into a Rust fixture: `road()` of `r3_live.py` (9 km of pass, B-road and highway) and `drive()` of `r3_scene.py`.
- **Finish the recipe** for the new viewfinder from `VIEWS` in `r3_board.py`, with the film's titanium values, and the two ComfyUI prompts, which name only the raw material.
- **Lay out the FG1 sheet:** the black-titanium still, a photo of an engraved, paint-filled scale on a lens barrel, and a place for our crop at the same scale.
- **Send the coordinator one row** that asks for a strip with a width, a texture place and a tint per point, and for a blend mode that keeps the brighter layer.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do ember tail lines break "red only for braking"? | Lead · Design, with the plates; the verdict on R3 does not name it | 2026-12-22 |
| A real exposure burns where the car is slow: a point passed at 11 m/s gets 2.2 stops more light than one passed at 50 m/s. The settled rule lights by throttle, so hairpins go dark. Should the time spent count too? | Lead · Design, with the plates; the verdict on R3 does not name it | 2026-12-22 |
| Do bytes 244 to 255 hold the world position, which way does height run, and what does a rewind do? | a check in the real game | 2026-11-28 |
| Can the kit get a blend mode that keeps the brighter layer? No request is recorded as sent | Coordinator | 2026-12-01 |
