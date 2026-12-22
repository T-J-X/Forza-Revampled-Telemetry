# RattrapanteSector: task

## Now

- Stage: plates
- The chat "Build RattrapanteSector dash" (Orchestrator · Hypercar) has been at work again since 2026-12-22 06:02 UTC: plate v2 to the film's bar, board v4 and code v2 beside it. Draft pull request #143.
- On the branch, not on `main` (which holds the scaffold): the recipe of plate v2 with the movement as Lead · Design approved it and the light, colours and bent flats of look test 5 (`97cd0766`, 13:07 UTC), code v2 (`mod.rs`, `geom.rs`, `art.rs`, `motion.rs`, `catchup.rs`, `lights.rs`), and still plate v1.4 as the runtime files.
- Lead · Design passed board v3 (R0, 2026-12-16) and answered the five questions about plate v2 on 2026-12-22 (`20261222-1040_open-rulings-2.md`, rows 125 to 129): carbon on the main plate only, the track stays plain satin black, the ruby stands still in the bar, a broad steel ring with 180 teeth and no gilt wheel, ticks in the red sector by the car. The redrawn movement: "yes, go on to board v4".
- Look test 5 (12:40 UTC) settled the light and the metal beside photos 03, 06 and 12 and the film. Since then (13:25 UTC): the gold markers end as on photo 06, cut square at the track with one small bright facet inside, and marker, numeral, gear lens and gear stand 10 px apart. Every part of both views is being rendered for board v4.
- The drawing code for these pictures is written and passes clippy and its tests in a scratch copy; it comes onto the branch after stage 4.
- Code v2 loads the pictures of plate v2 by their new names, and those are not committed yet: two picture tests stay red until they are. All others pass (GitHub, `2628b29f`).
- Code v1's GPU cost was 0.67 to 0.71 ms in the cockpit view, over the 0.5 ms budget. Code v2 draws the hardware only where a picture shows something; not measured yet. The goldens have not run.
- The worktree has changed files of plate v1.5 under `assets/`, and the shared ledgers must stay out of any commit.
- Needs: the 3070, then Penpot, then a look by Asset check and Lead · Design, then a panel seat.
- These pages were rewritten on 2026-12-21 and checked against `00f3bc7e` on 2026-12-22. The old ones are in `D:\FH6\dashes\rattrapante_sector\archive\pages_2026-12-21\`.

## Next action

Board v4: compose both views from the test renders (`boards\v4\proto\board4.mjs`), judge them at 1:1 beside photos 03, 06 and 12 and film stills 02, 04 and 07, correct the recipe where a part falls short, and send Lead · Design the R0 request with the pre-check's output. Proof: the file in `D:\FH6\orchestrators\reviewers\requests\`.

## Left, in order

### 1. The shift, judged and held as a clamp does it
Lane: a build slot

The shift is judged by the point of the gear that was left, the held hand keeps its angle, the jaws shut on the capture's own frame and open one frame before the hand leaves, the teeth are sharp from the frame they are held, 2.4 degrees stay free at 12 o'clock, and `animating()` counts the light.
Done when: each has a test at 60, 120 and 144 Hz; a shift at 7,750 rpm out of a gear with a point of 7,800 into one with 7,600 reads 50 early and the held angle does not move; the shift into top gear is scored; and the dash's tests, `dash_gates` and clippy pass on the head.
- Done: yes (`2628b29f`, 2026-12-22; two picture tests wait for plate v2)

### 2. The housing, drawn
Lane: research, a review

`RESEARCH.md` section 11 has it: a black opening 12 px outside the rail, with one 3 px chamfer. The compact layout comes after the merge (`D:\FH6\orchestrators\DASH-PIPELINE.md`, 2026-12-22). When it is drawn: the box keeps the split wheel and its clamp, the levers and the column wheel go (Lead · Design, 2026-12-22 07:40 UTC), the gear is at least 168 and the speed at least 84 units high.
Done when: board v4 shows the opening round the fan, and Orchestrator · Scrim & dash fit says yes.
- Done: no

### 3. The texture
Lane: the 3070, a review

One ComfyUI texture at 4096 px: the thin-ply carbon of the main plate (the recipe's `ply.rs`, seed 50031), as Lead · Design named it on 2026-12-22.
Done when: at 1:1 it reads as its material with no repeat and no stripes, Asset check says PASS, and the recipe and seed are in the dash's `ASSETS.md`.
- Done: no

### 4. Plate v2, to the film
Lane: the 3070, a review

Every view and the housing in one run, with the parts and checks of SKILLS.md. The recipe has the corrections: the baton is a roof with no flat, the steel wheel, its ring, teeth and pins and the ruby follow Lead · Design's answers, the arms are 26 px or more wide at the jaw, the right one has a tail, and each has its blade spring. Look at one draft at 1:1 beside the stills before the full run.
Done when: a sheet of the plate beside film stills 02, 04 and 07 and photo 03 at the same size shows no flatter part, no key passes a p95 of 0.20 or a peak of 0.35, and Asset check says PASS. The recipe now goes to 0.30 and 0.75, Lead · Design's terms of 2026-12-22 for a part that copies a photo: they hold only for parts whose photo is named in board v4's R0.
- Done: no

### 5. Board v4: one round for everything the driver sees
Lane: Penpot, a review

Board v3 shows "DRIVER", a test mark and km/h, and has no housing. Put plate v2 on the board at 1:1 and add a strip of the catch-up: capture, held, release, and one late shift.
Done when: board v4 shows the plate at 1:1 beside the references, the Porsche logo and the name TJX readable at 1:1 in every view, mph, the lens as glass and the housing; and Lead · Design gives R0 and passes stage 4.
- Done: no

### 6. Code to the board
Lane: a build slot, the 3070

Code v2 with the v2 sprites and the motion plan of SKILLS.md. The split hand needs two shadow throws, one on the gold hand and one on the dial.
Done when: every row of the motion plan is in the code with a test, the GPU cost is under 0.5 ms in both views, and the dash's tests, `dash_gates` and clippy pass on the head.
- Done: no

### 7. Verify
Lane: the 3070, WSL goldens

Done when: the render passes the visual review in both views, the flash audit passes on the held sequence (27 limiter frames) with nothing but the double baton flashing, the catch-up sequence is whole, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot

The shared `tools/asset-forge/src/img.rs` is as on `main` again (`8ba58e33`); keep it so.
Done when: every closing line is answered, orch-hypercar has run the six-lead panel, each confirmed finding is fixed or reported, and `MERGED RattrapanteSector` is posted.
- Done: no

## While you wait

- Write the drawing code for the v2 pictures in a scratch copy, not on the branch: the parts out of Blender and every glow on them wait for stage 4 ([the shared rules](../AGENTS.md)).
- Prepare the evidence sheets: stills 02, 04 and 07 and photos 03, 06 and 12, cropped to the size of our parts, so that only our crop has to be dropped in.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May the main hand rest at the limiter through a bounce of up to 10 % of the revs while the driver stays on the throttle, and follow at once when they lift? Today it rests within 200 rpm, and an 8 % bounce drops 640 | Lead · Design | goes with board v4 |
| Is a compact layout needed at all? In the tightest car the full layout keeps the gear at 72 px and the speed at 37; the ruled compact box has 74 and 37 | Orchestrator · Scrim & dash fit | after the merge |

## Next round

Ideas that come after a PASS. A PASS stays a PASS: only a gap against the named photo, a broken rule or TJX's words reopen a part (`DASH-PIPELINE.md`, 2026-12-22).

- none yet
