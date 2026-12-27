# WindshieldHud: task

## Now

- Stage: plates
- At work on 2026-12-22. Branch head `1fb98a94` (09:49 UTC, pushed): the rev tape and the road ahead with their tests, nothing drawn yet, and the glass recipe for both views (`f78e9e84`). `main` has the scaffold and four scaffold goldens.
- In the worktree and nowhere else: the runtime pictures of blade p3, which p4 replaces.
- Passed: board R4.3, cockpit and bonnet (R0, Lead · Design, 2026-12-22 09:32 UTC). The answer: build from it, and make the glass plates of both views next. Blade p2 came back from Asset check on 2026-12-15 (A4, A7, A11). p3 was never filed.
- Blade p4: look test 5 is of 2026-12-22, 09:46 UTC: R4.3's readouts on the new cockpit glass, with the two sizes of the verdict. The glass in it is a quarter-size test render. The dark smudge along the bottom is gone; the bottom edge is still too bright, and the chat is turning it down. The last one measured is look test 3: the peaks pass, the 95th percentile is 0.219, 0.206 and 0.218 against a cap of 0.20, and the edge is still one thin line. `THICK` is still 0.013.
- Shared code: the trail, the keyline text and Face light (PR 176, 177 and 180) are on `main` since 2026-12-22 (`81325db3`). Pull request 2, the raised placement and mock-udp's position, can be built on that `main`.
- Needs: the 3070 and Penpot side by side, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- The pages before 2026-12-21 are in `D:\FH6\dashes\windshield_hud\archive\pages_2026-12-21\`.

## Next action

Set `THICK` to 0.026 in the blade recipe before the next render, in the same step that brings the rim light under its cap, and let the edge get thinner towards the ends (item 1). The ground wall then shows 6.3 to 6.9 px at its thickest place instead of 3, so that its front line, land, dark line and rear line can be told apart. Post one key at 3x beside the edge in `D:\FH6\dashes\windshield_hud\references\09_pzl_ts11_iskra_hud_combiner.jpg`. If it reads as cut glass, render the three keys of both panes: the plates of both views are what Lead · Design asked for next.

## Left, in order

Items 1, 3 and 4 run side by side: the 3070, web research, and Penpot.

### 1. Blade p4: two panes, three keys each
Lane: the 3070, a review
The edge of the glass is 6.3 to 6.9 px wide at the thickest place, from a pane 26 mm thick, and thinner towards the ends as on real glass. It is judged with the glass plate (Lead · Design, 2026-12-22, no. 135). One thickness all along gives 6.3 px at the crown's centre and 6.9 at the corners, so the recipe has to narrow the wall towards the ends.
Done when: the three keys of the cockpit pane and of the bonnet pane (1640 x 381 px) match target v2 at 1:1 but for that wider edge, the bottom edge is under its cap, one sheet shows the edge beside the real glass, P4 is posted, Asset check says PASS (A1 to A12), and Lead · Design's look check of the plates is a yes.
- Done: no

### 2. Pull request 176: the trail and the keyline text
Lane: none
It is on `main` since 2026-12-22 (`81325db3`). Merge `main` into this branch.
Done when: this branch holds that `main`.
- Done: no

### 3. Research choices and backdrops
Lane: research
Section 10 of RESEARCH.md (facts, reuse inventory, notes on the golden dashes) is on `claude/orch-apple-vision-54779c` only. Proposed answers to section 9, so that one entry settles them: 2 and 3 as R4.3 draws them; 5 one unit system at a time, feet with mph; 6 as in AGENTS.md; 7 keep 8:3; 8 no double on a symbol; 9 not before the real-game check. Three real game frames exist already: Orchestrator · Scrim & dash fit used them.
Done when: section 10 is on this branch, each answer is in `HISTORY.md`, and five cockpit frames at 3840 x 2160 (noon, overcast, sunset, night street, tunnel exit) are in `references\` with their source.
- Done: no

### 4. R4.3 on the Penpot page, with the small points the code needs
Lane: Penpot
The picture in force was drawn on the CPU and its copy on the page is still to come. Bring it in with these points on it, so that the code copies one picture:
- "64 m" and "β +14°" at 20 px, PREDICTED at 24 px and one weight heavier (Lead · Design, 2026-12-22 09:32 UTC; drawn on look test 5);
- the rev tape without the faint double of target v2: only the edge of the glass shows two lines; figures and tape stay single and sharp (Lead · Design, 2026-12-22, no. 136);
- no dimming pads: the smoked pane takes their place (55 to 84%, [AGENTS.md](AGENTS.md), "Contrast over the sky"), and the black outlines go from the gear, the speed, MPH and PREDICTED; measure again without them over plain white, gear 7:1 and speed 4.5:1 (Lead · Design, 2026-12-22 11:22 UTC);
- a rung every 20 m, and the small road level while the car rolls;
- the engraved marks lit by the violet edge;
- the braking frame: 118 mph with 64 m to the stop would be 2.2 g, and `ahead.rs` ends at 2. At 1 g it is 142 m, or 465 ft.

Done when: the page holds both views with these points, `glance --over` gives gear 7:1, speed 4.5:1 and PREDICTED 2.5:1 over all five backdrops, and Lead · Design has seen the rungs, the smoke and the marks beside the plates of item 1. No new R0. There is no compact layout: the display stands above the binnacle on every car. Show it once over the GT-R at 1:1 with the next post (Lead · Design, 2026-12-22 11:22 UTC).
- Done: no

### 5. Pull request 2: the raised view and mock-udp's position
Lane: WSL goldens
It is built on Face light's head once the coordinator rings (mail, 2026-12-22 08:36 UTC). One helper in `fh6-clusters` that every host calls; the scrim keeps the cockpit placement. The dash opts in to SimInputTrace's run-up once that is on `main`.
Done when: it is on `main`, every existing golden is byte-identical, tests cover the scrim and the driver's height and scale settings, and the sha is a row in the coordinator's mailbox.
- Done: no

### 6. First build and the direction check
Lane: a build slot, the 3070, a review
The revs and the prediction are written (`tape.rs`, `ahead.rs`). Left: the hold of the limiter's look, rungs by distance, the level road, the trail, the depth of blade, near and far, the smoke, the blade and all of the drawing.
Done when: `mod.rs` has no scaffold and the dash's row in `docs/TELEMETRY_USAGE_MATRIX.md` names every field; tests assert the tape's line (parallel to the glass's top edge, 38 px under it in the cockpit and 34 on the bonnet), the stop point (141.9 m at 52.75 m/s and 1 g), the look-ahead (158.3 m, 7.94 m to the side), the 3.333 ratio of the two planes and the 20 m rungs; cruise, shift and limiter match R4.3 over the blade; `DIRECTION CHECK WindshieldHud` is posted, and orch-apple-vision has answered on the look.
- Done: no

### 7. Verify
Lane: the 3070, WSL goldens
Done when: gear and speed pass over all five backdrops, the lit area is at most 8%, `flash` flags nothing in the held sequence, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, the panel has run and each confirmed finding is fixed, and `MERGED WindshieldHud` is posted.
- Done: no

### 9. In the real game
Lane: TJX
Done when: the signs of yaw rate, roll and world position are checked on a left and a right bend, the position bytes (244 to 255) are recorded through a rewind, and the road and trail bend the right way.
- Done: no

## While you wait

- Write the hold into `tape.rs`: the closed tape, the bracket and the half edge read `sig.limiter_held` (on `main` since 2026-12-22), with a test on a bouncing limiter.
- Write, beside `RUNGS_M`, a rung every 20 m that moves with the distance driven, and minus the roll for the whole road. Test both at 60, 120 and 144 Hz. Lead · Design sees them with item 4.
- Write the depth as a file of its own with tests: one critical spring at 12 rad/s; blade 8, near 4 and far 1.2 px per g; snapped on the first frame.
- Measure R4.3 with the smoke and without the black outlines, on the CPU with `render-svg` and `glance --over`: over plain white and on flat colours from noon sky to asphalt, gear 7:1, speed 4.5:1, tape as its section asks.
- Make the edge sheet: the real glass at 3x beside target v2 and look test 5, with the width of the land and of each line in px.
- Ask Orchestrator · Scrim & dash fit for the frames behind `D:\FH6\orchestrators\scrim\shots\game_frames_LiquidGlass.png` before anyone makes a backdrop.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the edge pass on the rendered plate, beside the real glass? Its width is ruled (item 1) | Lead · Design, with the glass plate of item 1 | 2026-12-22 |
