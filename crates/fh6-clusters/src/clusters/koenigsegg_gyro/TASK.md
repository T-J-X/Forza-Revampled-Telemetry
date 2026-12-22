# KoenigseggGyro: task

## Now

- Stage: code, first look
- **Board v5 final is the board to build,** both parts with R0 by Lead · Design on 2026-12-22: v5b for the full layout (06:51 UTC, in place of v4; it is v5 with the recess open) and v5c for tight binnacles (08:26 UTC). The three changes of the second answer are in it: on the limiter the ring's lit cells at 0.50, the band's rim still, true black ground in the compact layout. It is on the Penpot page since 09:47 UTC. Answers and conditions: `D:\FH6\dashes\koenigsegg_gyro\boards\v5_review_orch-reviewers\FINDINGS.md` and `D:\FH6\dashes\koenigsegg_gyro\boards\v5c_review_orch-reviewers\FINDINGS.md`.
- Measured on board v5 at 960x540, over seven states: gear at least 11.4:1, speed 5.6:1, rpm 4.6:1, printed scale 3.0:1.
- **On the glass everything is in code,** for both layouts: `motion.rs` (all movement), `geom.rs` (the geometry) and `screen.rs`. Against the board at most 0.81% of the pixels differ in the full layout and 0.36% in the compact one. The dash draws the compact one when the host sets `layout.compact` (on `main` since 2026-12-22); the host does that once the dash has its row in `binnacle.rs`.
- **The metal's four sprites are rendered** (`frame`, `ring`, `meter`, `pendulum`; masters on D:). They are in code since 2026-12-22 (`hardware.rs`). Both reviews have answered (16:57 and 17:00 UTC): the G-meter, its pendulum, the carbon's light and the ring's metal pass; the ring's leather had to be dark, and the frame's light had to run and die away. Both were rendered again in one go and pass too: Tools · Asset check 19:12 UTC, Lead · Design 19:15 UTC. No plate is open. The G-meter's rim and pendulum are measured off photo 02 at five times its size, the frame's light off photo 03 face by face.
- **The frame is real chrome** (Lead · Design, 2026-12-22 12:35 UTC): the ring's metal, exposure lowered, the crown dark, one long soft light on each flank. Since then, each measured against photo 03: the crown fades towards the lip, the lip's two lines swell and break, single tows of the gloss carbon flash beside black ones, and the bar's right end fades into the dark.
- **The carbon tile has its PASS** (seed 52011, Tools · Asset check, 2026-12-22 15:13 UTC; the no of `check.py tile` is a false alarm, for the weave itself).
- The frames and plates of board v3 (`frame_k0..2`, `plate_cockpit_k0..2`) have left the tree with the old `hardware.rs`; git's history has the committed ones, `D:\FH6\dashes\koenigsegg_gyro\archive\plates_hub-v1_20261216\` the later ones.
- **Face light** came from this chat and is on `main` since 81325db3.
- `HANDOVER.md` is drafted: what the code and the boards prove is answered, the rest says open.
- GitHub's check is green on `2d5cad5d` (run 51091873040, 2026-12-22); the commits after it carry the plates and the switch to the compact layout.
- **GPU time:** p99 0.19 ms in the full layout, 0.18 in the compact one, 0.20 with the frame at its stop (budget 0.5; `D:\FH6\dashes\koenigsegg_gyro\renders\gpu_2026-12-22.txt`).
- Not run yet: the direction check, goldens, the live bench.
- Needs: the orchestrator's yes to the look, then goldens, then a panel seat.

## Next action

1. The first look on three cars, with the frame at both ends of its lean and the compact layout, to Orchestrator · Hypercar: a yes or no. Lead · Design gets one picture with it: the first render beside board v5b, the last frame before the shift beside the shift.
2. The direction check against `D:\FH6\dashes\koenigsegg_gyro\renders\FREEZE_b5.md`.
3. The goldens (this dash's row in `binnacle.rs` is in; its test reads them), then the live bench.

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

- **The movers.** `motion.rs` has them all, with tests at 60, 120 and 144 Hz.
- **One row to the coordinator** for a review state that steers. Without it no render ever shows this dash's one signature move.

## Next round

- The G-meter, when it is rendered again for another reason: a comb of six teeth, 0.01 to 0.02 deep, where the light ends at ten o'clock. It does not show at 1:1 (Tools · Asset check, 2026-12-22 16:57 UTC).
- The frame, when it is rendered again for another reason: the stroke in the right corner is 23 px long and fades over its last 9; on photo 03 it is bright for about 30 px and has a faint tail of about 25 more.
- The airbag's ring, in the same case: with the light at -110 its left pane ends in a step of 15 x 4 px, because the lamp's own reflection sticks out below it (Tools · Asset check, 2026-12-22 19:12 UTC).
- The G-meter's lime face: a grain under 1 % (it is 3.7 % and shows at 4x), when the face is rendered again anyway (Lead · Design, 2026-12-22 19:15 UTC).

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Variant B: a smaller screen, at its life size, whose frame turns up to 25 degrees, in place of 4 degrees? It does not block the build | TJX | 2026-12-16 |

Answered on 2026-12-22 by Lead · Design: the frame is real chrome with the exposure lowered (118), and it keeps turning about its own centre (119). At 14:24 UTC: the lime arrow heads that flash stand as passed on v5b and v5c, because they are the car's own; lit since the shift, they go dark on the limiter's first frame, and in top gear they light up on it. By orch-hypercar at 13:14 UTC: the tilt eases into its stop, `4 x tanh(steer / 40)`, and look test 4 beside photo 03 counts as the look test that (118) asks for: the rest light first, a look at 1:1 beside the photo, then the other lights in the same hold.
