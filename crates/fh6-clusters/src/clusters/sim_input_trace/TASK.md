# SimInputTrace: task

The dash's chat keeps this page current. "Done" is `yes` or `no`, and only with the evidence in hand.

## Now

- Stage: plates
- Board r5.1 (cockpit and hood) and the compact layout have the R0 pass: Lead · Design, 2026-12-22, 07:48 UTC, four yes. Two notes came with it, and both are in the code: a shift number fades out over its last 40 px (`geom.rs`), and the limiter look follows the kit's hold, `sig.limiter_held` (`f536d8fd`).
- That review looked at still pictures. The 45 degree stripes fail the flash rule as soon as the chart moves ([AGENTS.md](AGENTS.md), "Who you are"). In the compact layout the brake stripes pass 4.4 times a second (computed: 20 units apart at 45 degrees, 125 units a second). Lead · Design has not been told yet.
- The plate recipe has all three scenes, the compact one since 08:46 UTC (`f55799f1`). r5.1 changed type only, so the plates wait for the 3070, not for a board; `asset-forge` comes from the branch's GitHub run. A ComfyUI look test of the metal (4 prompts, 2 seeds) stood 24th in the local lane at 09:29.
- On `main`: the scaffold, its eight goldens, the prebuild kit and an empty recipe.
- Pushed as draft PR 186: the recipe, `trace.rs`, `revs.rs` and `geom.rs`, with their tests (head `60f3d9d8`, 09:19 UTC). GitHub's check of that head is red in one shared test only, which names other dashes and is corrected in `1015367c` on `claude/limiter-style` (orch-github, 09:58).
- Shared code: `keeps_over_view_change` (PR 179) and the driven run-up (PR 182) go in one check and one push, right after the stack of PR 176, PR 177 and PR 180 (Coordinator, 08:36 UTC). The one test that failed in that check was the Coordinator's own and is corrected in `1015367c`: merge it and push. The goldens wait for the Coordinator's ring (09:12).
- Needs: the 3070 for the plates, Penpot and a review for r5.2, then WSL goldens, then a panel seat. GitHub runs the tests; `bench-render` and the live bench need a build slot here.
- These pages were rewritten on 2026-12-21 from `ad1b3951` (`claude/orch-motorsport-dc3a69`) and corrected on 2026-12-22. The old ones are in `D:\FH6\dashes\sim_input_trace\archive\pages_2026-12-21\`.

## Next action

In the r5.1 and compact generators, turn the stripes along the travel, move the chart 125 / 60 px a frame for 60 frames, run the flash audit on those frames in both views, and send Lead · Design the sheet in one row with one question: may a left turn go up? It needs no lane, and the code then starts from marks that pass.

## Left, in order

Items 1 to 4 can run side by side. Item 5 needs 1 and 4; item 6 needs 3 and 5.

### 1. One small board round for what moves
Lane: a review, Penpot
Board r5.2 changes nothing Lead · Design has passed but the marks in the trace window, in both views and the compact layout:
- stripes along the travel in the limiter lane and in the trail braking; second lines and shift marks 2 px wide at a lower level;
- the two states no board shows: both pedals on, with the bracket turned over, and an upshift with the throttle held flat;
- no line on the floor for a pedal that is up, the live dots 6 px inside the glass, the 4 px dot pattern out;
- which way a left turn goes, and the mark that says so.

The flash audit runs on 60 frames of moving chart in each view, not on a held one.
Done when: Lead · Design has passed r5.2 in all three layouts, the audit finds nothing but the last lens, and the P2 post is up.
- Done: no

### 2. A green check of what is pushed
Lane: none
The recipe, `trace.rs`, `revs.rs` and `geom.rs` are on the branch, without the shared ledgers. Merge `1015367c` and push: GitHub runs their tests and clippy at every push. Once that run is green, the chat's old ticket in the PC's build lane can go (`gpu-lock cancel`).
Done when: the run is green on the pushed head, and a test shows that the recipe's sizes equal those in `geom.rs` in all three layouts.
- Done: no

### 3. The two shared changes
Lane: WSL goldens
Both are written and go to `main` together, in the place the Coordinator gave them (`D:\FH6\orchestrators\MERGE-ORDER.md`). Push only on the Coordinator's word, and only when the head ahead of yours is on `main` (`git merge-base --is-ancestor <that head> origin/main` exits 0).
- `keeps_over_view_change` (draft PR 179): today every change of camera rebuilds the dash and empties the trace.
- A driven run-up before each review state (draft PR 182): today a still holds half a second of flat line in an 8 s window. WindshieldHud (07:08 UTC), TreadSeismograph (07:18, newer code 08:03) and Lightpainter (07:33) wrote what they need from it in `D:\FH6\orchestrators\mail\SimInputTrace.md`.

Done when: both are on `main`, no golden of a dash that did not opt in has changed, and the Coordinator has both commits.
- Done: no

### 4. Plates and light sprites to the film's bar
Lane: the 3070, a review
First a look test at 3x, cockpit, one key light: a stretch of rim, one lens, a piece of glass. If lip, ledge, land and wall cannot be counted on it, the 4 px rim is too thin; ask Lead · Design for a wider one before the full render. Then the macro, the cockpit, the hood, the compact scene and the light sprites in one booking, one row to Tools · Asset check with the FG answers and a photo of real bead-blasted hard anodise, and one stage 4 request.
Done when: Asset check passes the macro, the plates and the sprites, an unlit cap measures 0.20 or less, and Lead · Design passes stage 4 at 1:1 beside `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`.
- Done: no

### 5. Draw it in code
Lane: a build slot, the 3070
The trace first, measured before anything else is drawn: three whole polylines were worked out at about 4.3 ms, so they go out in pieces of 8. Then the rest of r5.2 over the plates, in the cockpit, on the hood and compact, with the telemetry matrix row in the same commit.
Done when: `bench-render` shows the traces inside the GPU budget at 4K, `dash_gates` passes, and the first render lies beside r5.2 at 1:1, posted as P6.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
One `preview-export` run gives the pictures for all of it: the flash audit on a moving chart (a limiter hold and a trail braking, both views), a seeded blind read, static parts on a full-throttle pull, top gear with `no_shift_cue`, a low-rev and a high-rev car, an EV, the hood over `#B9BDC2`. One live run then covers the bench and a change of camera in mid-corner.
Done when: only the last lens strobes, the live bench is inside the budget when active, parked and dimmed, and the goldens match twice on lavapipe in WSL.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line has its answer, each confirmed finding of the panel is fixed, and `MERGED SimInputTrace` is posted.
- Done: no

## While you wait

- Add the compact layout to `geom.rs`, with the sizes of the recipe's `COMPACT`, and a test that the two agree.
- Add two tests to `geom.rs`: marks 8 s apart stay 1000 px apart, and traces, marks and stripes move the same distance in a frame at 60, 120 and 144 Hz. Write the pieces of 8 for a trace beside them as plain data, cut at breaks and where a pedal is up.
- Find a photo of a bead-blasted, hard-anodised black housing, best a race display's case, and note its link for the FG1 sheet. `D:\FH6\dashes\sim_input_trace\research\references\` holds only pictures of overlays.
- Check the plot of PR 182's run-up (`D:\FH6\dashes\sim_input_trace\renders\2026-12-22_run-up\review_drive_4_states.png`): a pull through one upshift, a braking with an early peak and a long bleed into a bend, an overlap, a coast and a stay on the limiter each have to be in the window of one state.
- Carry section 11 of the research over from `claude/orch-motorsport-dc3a69` and add the stripe test to it; write the telemetry matrix row (`accel`, `brake`, `steer`); answer the RL and FG lines that r5.1 and the recipe already settle.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May the limiter lane and the trail braking be striped along the travel? At 45 degrees one pixel flashes up to 13 and 7 times a second. | Lead · Design, with r5.2 | 2026-12-22 |
| A left turn up, as irdashies draws it, or right up, as r5.1 and `geom.rs` have it? | Lead · Design, with r5.2 | 2026-12-22 |
| Do clutch, handbrake, slip and rumble read right in the game, is `steer` positive to the right, and does `accel` dip on a shift? Their marks stay out until then. | a check against the real game | 2026-11-28 |
