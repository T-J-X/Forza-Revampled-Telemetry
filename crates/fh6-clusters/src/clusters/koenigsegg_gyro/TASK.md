# KoenigseggGyro: task

## Now

- Stage: plates
- **Board v5 final is the board to build,** both parts with R0 by Lead · Design on 2026-12-22: v5b for the full layout (06:51 UTC, in place of v4; it is v5 with the recess open) and v5c for tight binnacles (08:26 UTC). The three changes of the second answer are in it: on the limiter the ring's lit cells at 0.50, the band's rim still, true black ground in the compact layout. It is on the Penpot page since 09:47 UTC. Answers and conditions: `D:\FH6\dashes\koenigsegg_gyro\boards\v5_review_orch-reviewers\FINDINGS.md` and `D:\FH6\dashes\koenigsegg_gyro\boards\v5c_review_orch-reviewers\FINDINGS.md`.
- Measured on board v5 at 960x540, over seven states: gear at least 11.4:1, speed 5.6:1, rpm 4.6:1, printed scale 3.0:1.
- **On the glass everything is in code,** for both layouts: `motion.rs` (all movement), `geom.rs` (the geometry) and `screen.rs`. Against the board at most 0.81% of the pixels differ in the full layout and 0.36% in the compact one. `draw_compact` waits for the host's flag (`layout.compact`, PR 130).
- **The metal is being rendered again.** `hardware.rs` still draws board v3's and is replaced whole after stage 4. The recipe holds the four sprites of v5b, the G-meter's rim and pendulum measured off photo 02 at five times its size. Since look test 5 (13:04 UTC) the frame's light is measured off photo 03 face by face, and the G-meter's lime face is a satin dome that is brightest at its upper left, as on photo 02.
- **The frame is real chrome** (Lead · Design, 2026-12-22 12:35 UTC): the ring's metal, exposure lowered, the crown dark, one long soft light on each flank. The first Blender look (14:08 UTC) holds for the G-meter and the ring; the frame is changed once more: points all along the lip, finer slats in the windows, brighter flanks, and the lamps over the carbon out of the corners' sight.
- **The carbon tile is made again** (2026-12-22 14:06 UTC, seed 52011, a new weave in the recipe) with the mended seam pass. `asset-forge tile-vet` says sound; its base and the master show the same fibres. The stricter `check.py tile` still says no twice, for the weave itself: its rows end on the tile's edge, and it repeats by design.
- The frames and plates with the carbon on the hub (2026-12-16, in the worktree, not committed) are out of date: v5b has no carbon hub.
- **Face light** came from this chat and is on `main` since 81325db3.
- `HANDOVER.md` is drafted: what the code and the boards prove is answered, the rest says open.
- GitHub's check is green on `d9a29098` (run 51057865276, five of five).
- Not run yet: the direction check, the GPU time of the new sprites, goldens, the live bench.
- Needs: the 3070, then Asset check and Lead · Design, then goldens, then a panel seat.

## Next action

1. The plates in one hold of the card, `--priority merge`: the carbon tile, every sprite in the rest light, a look at 1:1 beside photos 02 and 03, then the other lights. The recipe has the frame's chrome and the light measured off photo 03.
2. The tile: `asset-forge tile-vet`, 2 x 2, and its 1024 px base beside the master (check A12).
3. FG1 to FG12, the pre-check, one row in Asset check's inbox, then stage 4 on the same photo sheet.

## Left, in order

Items 2 and 3 run side by side: they use different lanes.

### 1. The shared Face light setting
Lane: a build slot, WSL goldens
Written on its own branch, never on this dash's; it goes in with PR 176 and PR 177, on the coordinator's word. `AppConfig::face_light` (a bad value loads as Real) and one helper in `common/`: Real as passed, Dark at most 0.195, Dim the square root of Real x Dark. Live light never changes with it. The OSD row is orch-osd's.
Done when: the goldens and the motion sequence of every shipped dash are unchanged, the whole gate of rule 16 passes, and the branch is merged after `claude/limiter-style`.
- Done: yes, on `main` at 81325db3 (2026-12-22 12:03 UTC)

### 2. One plate round: recess, frame, lip, ring, glass, G-meter
Lane: the 3070, a review
Every row of the Blender plan in one request. The frame's metal is ruled and the G-meter ring has its two halves. The screen's light on lip and ring and the light on the glass are drawn live, after the plates.
Done when: one row in Asset check's inbox carries every master with its FG1 to FG12 answers and gets PASS; Lead · Design says yes beside photos 02 and 03 and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`; the light levels of [AGENTS.md](AGENTS.md) hold on all three keys; the dash's `ASSETS.md` rows are right.
- Done: no

### 3. The housing and the compact box, seen by Scrim & dash fit
Lane: a review
Both got their yes on 2026-12-22 14:03 UTC. The frame may lean by up to 4 degrees in the opening because it stands on black glass and not in a case cut to its outline: the dash's row in `binnacle.rs` is `pane(rect(..), least scale).or_compact(pane(..))`, never `cased(..)`. The full box is the same width left and right of the anchor and holds both stops and the G-meter: about x -608 to 608, y -315 to 240. The least scale of the full layout is measured here with `visual-review glance` (gear 7:1, live figures 4.5:1). `RESEARCH.md` section 11 describes the housing.
Done when: Orchestrator · Scrim & dash fit says yes to the housing, with the frame at -4 and at +4 degrees in the picture, and to the compact box.
- Done: yes; the row itself goes in with the metal part of the code, after PR 130

### 4. Port both boards
Lane: GitHub's check
Done when: the render matches the board, the leading rev cell fills in part, the drawn G-meter is a bar, the peaks start again on a new car, and the dash's tests and `dash_gates` pass on the head.
- Done: the glass yes (2026-12-22), the metal no

### 5. Direction check, with the tilt in the picture
Lane: the 3070, a review
Done when: every row of the freeze list for v5b has a yes, no or NOT ASSESSED with a crop; a render or a live capture shows the frame at -4 and at +4 degrees with the zone level; orch-hypercar has said yes to the look.
- Done: no

### 6. Verify
Lane: the 3070, a build slot, WSL goldens
Done when: the goldens match twice on WSL lavapipe; the held limiter passes the flash audit over 21 frames or more, one arrow head measured alone at no more than 42 px with the rim held still; the live bench is inside the budget active, parked and dimmed.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a build slot, a panel seat, a review
Done when: `HANDOVER.md` answers every closing line, the panel has run, each confirmed finding is fixed, and `MERGED KoenigseggGyro` is posted.
- Done: no

## While you wait

- **The movers.** `motion.rs` has them all, with tests at 60, 120 and 144 Hz. Still to add with the new `hardware.rs`: the frame's light less its tilt, the 3.7 px gap at -4, 0 and +4 degrees, and the band level at every step of a sweep.
- **`RESEARCH.md`, what `777e9960` left open.** Section 11 has the measurements, the housing and the departures. Still to do: photo 02 turns by 56 degrees; R2, because on [Qt's page](https://www.qt.io/koenigsegg-built-with-qt) the words about the wheel's orientation seem to mean the pads on the spokes.
- **The freeze list for v5b,** a new file beside `FREEZE_b3.md`: each feature with its measured place and its tolerance.
- **The evidence sheets.** Cut the photo crop of every part in the Blender plan now, at the board's size, so that each render drops into its place (`visual-review sheet`, CPU only). The G-meter: photo 02 at 5x.
- **One row to the coordinator** for a review state that steers. Without it no render ever shows this dash's one signature move.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Variant B: a smaller screen, at its life size, whose frame turns up to 25 degrees, in place of 4 degrees? It does not block the build | TJX | 2026-12-16 |
| Rule D of 2026-12-22 wants the flashing piece dark until the limiter and white-hot. Do the car's lime arrow heads, lit from the shift point on, stand as passed on boards v5b and v5c? It does not block the plates | Lead · Design | 2026-12-22 |

Answered on 2026-12-22 by Lead · Design: the frame is real chrome with the exposure lowered (118), and it keeps turning about its own centre (119). By orch-hypercar at 13:14 UTC: the tilt eases into its stop, `4 x tanh(steer / 40)`, and look test 4 beside photo 03 counts as the look test that (118) asks for: the rest light first, a look at 1:1 beside the photo, then the other lights in the same hold.
