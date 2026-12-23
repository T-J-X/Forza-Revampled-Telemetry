# KoenigseggGyro: task

## Now

- Stage: code, verify (step 5 of the pipeline)
- **Boards.** v5 final is the board of record, both parts with R0 by Lead · Design on 2026-12-22: v5b for the full layout (06:51 UTC), v5c for tight binnacles (08:26 UTC). Three later boards change one thing each: v5d the mark on the panel, v5e the cover glass and the darker metal, v5f five rpm figures. IDs and sources: [README.md](README.md); answers and conditions: `FINDINGS.md` in `D:\FH6\dashes\koenigsegg_gyro\boards\v5_review_orch-reviewers\` and `…\v5c_review_orch-reviewers\`.
- **Everything is in code,** for both layouts: `motion.rs` (all movement), `geom.rs` (the geometry), `screen.rs` (the picture), `glass.rs` (what lies on the cover glass) and `hardware.rs` (the metal). The compact layout, without glass and metal, is drawn when the host sets `layout.compact`; the dash's row in `binnacle.rs` is in.
- **Every plate has passed** (`frame`, `ring`, `meter`, `pendulum`, the carbon tile): Tools · Asset check 15:13, 16:57, 19:12 and, for the light one stop darker, 20:33 UTC; Lead · Design 17:00, 19:15 and 20:13 UTC. No plate is open. Nothing is rendered again for the darker light: the recipe develops the same renders at 0.50 (frame), 0.415 (ring), 0.40 (G-meter) and 0.70 (its bar).
- **The first look from the code has its yes** (Orchestrator · Hypercar 20:10 UTC, Lead · Design 20:12 UTC), beside TJX's film too ("yes, as real", 20:06 UTC). Lead · Design wants no further picture before the panel.
- **Face light** came from this chat and is on `main` since 81325db3.
- **Look 10 (dc91283a)** carries TJX's pearl logo: `D:\FH6\dashes\koenigsegg_gyro\renders\look10_2026-12-22\`. The direction check is done. V4, V10 (full layout) and V13 stay a no, and Orchestrator · Hypercar ruled "go on, no new board" (2026-12-22 23:48 UTC); the panel judges them afresh.
- **The Rust review is done** (22:26 to 23:04 UTC, on eec14cc7): 16 findings, 14 fixed, one in the pages, one for the next round ([HANDOVER.md](HANDOVER.md), "Rust review"). One of them moves the POWER gauge, so the goldens 02, 03 and 04 are drawn again.
- **GitHub** was green on every head up to eec14cc7: the check (run 51192771609) and the goldens' second run (51192892185, "4 change with this branch and are in git as they are drawn"). The heads after it carry the review's fixes and `main` c2871f7e.
- **GPU time and live bench** on dc91283a (2026-12-22 23:39 to 23:44 UTC, the card to itself): p99 0.250 ms full, 0.185 compact (budget 0.5); the dash's own CPU share within 0.03 ms (budget 0.3). Reports in `D:\FH6\dashes\koenigsegg_gyro\renders\bench_2026-12-22\`. The parked half is in line for the card.
- **Over the car's own display, only dimmed** (TJX, 21:50 UTC): black, the ground of its row, tested on two cars. The shared code that keeps it below 100 % comes from Orchestrator · Scrim & dash fit.

## Next action

1. Orchestrator · Hypercar's three things before `R1-READY` (23:48 and 23:51 UTC), all in the working copy, each with its test:
   - the chevrons go out on the frame the revs fall (RL10, DGM14);
   - the rpm figures rest on their highest value while the engine bounces off its limiter under power (RL13, the note on rev figures);
   - the outside frame is a choice (`housing.rs`, on by default). With the frame off the display stands alone in its own polished rim, same size and place (Lead · Design 23:57 UTC, who turned down the compact layout for this: `D:\FH6\dashes\koenigsegg_gyro\boards\v5g_frame_on_off\review_lead-design\`). One golden of it, in cruise, needs a few lines in the shared golden test: asked of the Coordinator at 00:08 UTC.
2. The goldens 02, 03 and 04 of run 51197433222 (the POWER gauge, nothing else) are in place and go in with that commit; a second run has to find them unchanged.
3. The parked bench, the GPU sequence with the frame at its stop and one full run of the changed recipe: one card job in line (`--alone`, about 7 minutes; it shows the dash and then a placeholder on the main display, a minute each, and stops when the game or a WheelDash is running). It has its own settings file, so that it never writes the game's camera files. Of the recipe only the frame's three pictures render again, and every runtime file has to come out as it is in git.
4. Pictures of the last code: the held sequence without the chevrons' tail, and the frame off. TJX's logo then stands at 0.60 of its own light (Lead · Design 23:01 UTC); the shared code of PR 281 does that by itself.
5. `R1-READY` to Orchestrator · Hypercar, with V4, V10, V11 and V13 as they stand. The panel is the orchestrator's.

## Left, in order

Items 2 and 3 run side by side: they use different lanes.

### 1. The shared Face light setting
Lane: a build slot, WSL goldens
Written on its own branch, never on this dash's; it goes in with PR 176 and PR 177, on the coordinator's word. `AppConfig::face_light` (a bad value loads as Real) and one helper in `common/`: Real as passed, Dark at most 0.195, Dim the square root of Real x Dark. Live light never changes with it. The OSD row is orch-osd's.
Done when: the goldens and the motion sequence of every shipped dash are unchanged, the whole gate of rule 16 passes, and the branch is merged after `claude/limiter-style`.
- Done: yes, on `main` at 81325db3 (2026-12-22 12:03 UTC)

### 2. One plate round: recess, frame, lip, ring, glass, G-meter
Lane: the 3070, a review
Every row of the Blender plan in one request. The frame's metal is ruled and the G-meter ring has its two halves. The screen's light on the ring is drawn live, after the plates; the glass stays clear (HANDOVER, Departures).
Done when: one row in Asset check's inbox carries every master with its FG1 to FG12 answers and gets PASS; Lead · Design says yes beside photos 02 and 03 and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`; the light levels of [AGENTS.md](AGENTS.md) hold on all three keys; the dash's `ASSETS.md` rows are right.
- Done: yes. Tools · Asset check 2026-12-22 15:13 (carbon), 16:57 (G-meter, pendulum) and 19:12 UTC (frame, airbag's ring, lime face); Lead · Design 17:00 and 19:15 UTC

### 3. The housing and the compact box, seen by Scrim & dash fit
Lane: a review
Both got their yes on 2026-12-22 14:03 UTC. The frame may lean by up to 4 degrees in the opening because it stands on black glass and not in a case cut to its outline: the dash's row in `binnacle.rs` is `pane(rect(..), least scale).or_compact(pane(..))`, never `cased(..)`. The full box is the same width left and right of the anchor and holds both stops and the G-meter: about x -608 to 608, y -315 to 240. The least scales are measured (15:48 UTC, `visual-review glance`, seven states, each figure on its own ground): full 0.82, compact 0.42; `D:\FH6\dashes\koenigsegg_gyro\renders\least_scale_2026-12-22.txt`. Both are looked at again on the first render. `RESEARCH.md` section 11 describes the housing.
Done when: Orchestrator · Scrim & dash fit says yes to the housing, with the frame at -4 and at +4 degrees in the picture, and to the compact box.
- Done: yes; the row itself goes in with the goldens, because its test reads them (`docs/design/SCRIM_FIT.md` 2c, "A new dash")

### 4. Port both boards
Lane: GitHub's check
Done when: the render matches the board, the leading rev cell fills in part, the drawn G-meter is a bar, the peaks start again on a new car, and the dash's tests and `dash_gates` pass on the head.
- Done: yes (2026-12-22), the glass first and the metal with its plates

### 5. Direction check, with the tilt in the picture
Lane: the 3070, a review
Done when: every row of the freeze list for v5b (`D:\FH6\dashes\koenigsegg_gyro\renders\FREEZE_b5.md`, written on 2026-12-22 before the first render) has a yes, no or NOT ASSESSED with a crop; a render or a live capture shows the frame at -4 and at +4 degrees with the zone level; orch-hypercar has said yes to the look.
- Done: checked, 2026-12-22 22:18 UTC, on look 9; the ruling on V4, V10 and V13 is open (`HANDOVER.md`, "Direction check")

### 6. Verify
Lane: the 3070, a build slot, GitHub's goldens
Done when: GitHub's golden run is green on the head; the held limiter passes the flash audit over 21 frames or more, one arrow head measured alone at no more than 42 px with the rim held still; the live bench is inside the budget active, parked and dimmed.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a build slot, a panel seat, a review
Done when: `HANDOVER.md` answers every closing line, the panel has run, each confirmed finding is fixed, and `MERGED KoenigseggGyro` is posted.
- Done: no

## While you wait

- **The movers.** `motion.rs` has them all, with tests at 60, 120 and 144 Hz.
- **One row to the coordinator** for a review state that steers. Without it no render ever shows this dash's one signature move.

## Next round

- BOOST and the gear on a car without a turbo or without gears: hide the fan, show D. First a real packet of such a car, to see what the game sends (rule 1).
- The G-meter, when it is rendered again: two lamps of its window lie in one plane (`hang` in the recipe); keep them a few px apart.
- The G-meter, when it is rendered again for another reason: a comb of six teeth, 0.01 to 0.02 deep, where the light ends at ten o'clock. It does not show at 1:1 (Tools · Asset check, 2026-12-22 16:57 UTC).
- The frame, when it is rendered again for another reason: the stroke in the right corner is 23 px long and fades over its last 9; on photo 03 it is bright for about 30 px and has a faint tail of about 25 more.
- The airbag's ring, in the same case: with the light at -110 its left pane ends in a step of 15 x 4 px, because the lamp's own reflection sticks out below it (Tools · Asset check, 2026-12-22 19:12 UTC).
- The G-meter's lime face: a grain under 1 % (it is 3.7 % and shows at 4x), when the face is rendered again anyway (Lead · Design, 2026-12-22 19:15 UTC).

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Variant B: a smaller screen, at its life size, whose frame turns up to 25 degrees, in place of 4 degrees? It does not block the build | TJX | 2026-12-16 |

Answered on 2026-12-22 by Lead · Design: the frame is real chrome with the exposure lowered (118), and it keeps turning about its own centre (119). At 14:24 UTC: the lime arrow heads that flash stand as passed on v5b and v5c, because they are the car's own; lit since the shift, they go dark on the limiter's first frame, and in top gear they light up on it. By orch-hypercar at 13:14 UTC: the tilt eases into its stop, `4 x tanh(steer / 40)`, and look test 4 beside photo 03 counts as the look test that (118) asks for: the rest light first, a look at 1:1 beside the photo, then the other lights in the same hold.
