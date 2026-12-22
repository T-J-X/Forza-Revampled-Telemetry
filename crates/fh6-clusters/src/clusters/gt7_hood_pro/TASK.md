# Gt7HoodPro: task

## Now

- Stage: merged, rework
- On `main` (this folder is the same at `9353666c` and at `aa0fb3a2`, 2026-12-22): the rebuild (`8251cbb`, 2026-11-28), the rev strip fix (PR 38, 2026-11-28) and the car-aware revs (`9e544ea0`, merged in `08a41d8d`, 2026-12-16). No rework branch exists. The code keeps running meanwhile.
- The six-lead panel ran on the rev strip fix; what it left open stands in HANDOVER.md, "Open, already on `main` before the fix". The sign-off audit of 2026-12-01 said no, with 30 confirmed findings (issue 100).
- The car-aware revs merged without a board, an R0 or a panel. They stay on `main` while they are reviewed (Project Lead, 2026-12-22): the coordinator draws before and after frames in `D:\FH6\orchestrators\reviewers\revs-adopt-r0\` (this dash's board is there, in `board\Gt7HoodPro\`), Lead · Design gives the R0, then orch-motorsport runs one change panel. A no is fixed or reverted on its own.
- Two branches change this dash's `mod.rs`, and go to `main` in one push with PR 180 (`D:\FH6\orchestrators\MERGE-ORDER.md`, 2026-12-22, 09:34 UTC): PR 176 moves its keylines to `common/label.rs`, and PR 177 (`claude/limiter-style`, part 1) lets the driver choose strobe, breath or steady. Neither is meant to change the picture. Start the rework from a `main` that has both, and PR 183 with the kit's limiter hold. Part 2, the new limiter picture, needs a board first.
- GPU 0.166 ms p50 and 0.247 ms p99 on the card (2026-12-01).
- It has no chat of its own yet; it gets one when this rework starts.
- Needs: research, then Penpot and a review, then the 3070, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 from `9cdcf267`; the old ones are in `D:\FH6\dashes\gt7_hood_pro\archive\pages_2026-12-21\`. On 2026-12-22 GT7's stills were measured: the numbers are in [AGENTS.md](AGENTS.md), "Who you are", and not yet in RESEARCH.md.

## Next action

Find one video of a full pull held on the limiter in GT7's Normal View, and look for one hour at most. There the numbered rev counter, its red zone and the strip stand in one frame; the Bonnet View has no rev counter. Write in RESEARCH.md at which share of the red line the strip starts, when it is full, and what it does on the limiter, with the link and the frame times. If the hour finds none, write "none found" and go on: the stills are enough for board v4.

## Left, in order

### 1. The real strip, in RESEARCH.md
Lane: research
RESEARCH.md calls the bar straight (point 5), counts roughly 100 ticks and sees no panel (point 14); the stills say otherwise. The 93% start is a guess, and no source yet shows what the strip does on the limiter. Read so far on stills 08, 06, 07 and 09: dark at 4,889 rpm, 58% lit at 6,178, 58% at 6,556, 64% at 7,074, with red zones from 6,726, 6,711, 7,040 and 7,480 rpm.
Done when: RESEARCH.md holds the bow, the ticks, the pod, the black digit, the tyres and the boost dial, each with its still; the four readings; the video's link and frame times, or "none found"; and the code's 0.93 is kept or changed from them.
- Done: no

### 2. Board v4: one page for everything you can see
Lane: Penpot, a review
The v3 boards still show thousand marks, a tinted zone and a violet alert. Put all of this on one page, so that R0 is asked once:
- Form: 80 lenses on GT7's bow, a black digit on the tile, GT7's boost dial.
- Rev pictures: rest, build-up, shift, limiter, and a top gear without the shift look. The last four lenses stay dark until the limiter, also at the shift point, then turn white-hot inside the 42 px box; the rest of the bar stays red and steady (Lead · Design, 2026-12-22). Today the whole bar strobes red, and its halo beats with it.
- Hand-over: the frame at 0.05 s, where the tile's digit is already gone.
- Sizes: car and tyres are 128 x 165 against GT7's 210 x 214, boost 123 px against 164. 348 px are free left of the lamp, so 90% of GT7's sizes is the most that fits (189 + 148 px).
- Lettering: labels at 1.7 to 3.9:1 at the glance, the gap between the gear and THR, the wordmark that floats at the right end.
- Ground: black and a white bonnet, with the keylines beside GT7's pod.
- The car twice: the carbon body, and GT7's bare symbol.
Done when: Lead · Design says yes (R0) to that page; it shows GT7's proportions beside GT7's still; shift and limiter differ in a grey still; the gear reads 7:1 and every live label 4.5:1 on both grounds; the Porsche logo or the name TJX reads at 1:1; and any no from the review of the car-aware revs is on it.
- Done: no

### 3. Realism: panorama, plate and tile in one job
Lane: the 3070, a review
Flat in the render of 2026-12-01: the car (camouflage, a flat grey roof), the tyre pills (plain grey gradients), the lenses, the trip box (a grey fill), the plinth's even hairline. Rebuild them as the Blender plan in [SKILLS.md](SKILLS.md) says: real metal colours with the exposure lowered, four soft lights round the plate, a lip, ledge and wall on every rim, a different finish on each neighbour. Cut the render into one sprite per part (bar, car, gauge with its box, pedals, lamps): today it is one sprite, so moving a part means a new render. Panorama, plate and tile go to Tools · Asset check in one row.
Done when: a 1:1 sheet of our car and bar beside the film's forged carbon and black titanium shows no flatter part, Tools · Asset check passes all three (plate and tile on every light key), and Lead · Design passes the look at 1:1.
- Done: no

### 4. Code: the board and the new plate
Lane: none
GitHub compiles and tests it at every push. Join the logic written while you waited to the plate: lenses on the bow, the alert's start, the limiter's four lenses, the black digit outside the bloom, the digit gone by 0.045 s in the hand-over, the boost dial, the snap after a pause, keylines without a stepped halo, the lit fill inside the lens so its glint stays. With it the panel's structure points: the rail and the dot in the `zones()` test, no grey faces without assets, a 1 px floor when `fit` scales down.
Done when: the render matches board v4, the dash's tests and `dash_gates` pass, both flash audits (held shift, held limiter) show only the four lenses, and with Steady nothing changes over a limiter hold.
- Done: no

### 5. Verify: one export answers all of it
Lane: a build slot, the 3070, WSL goldens
Done when: a low-rev and a high-rev car, a top gear and reduced flash are rendered and read; the gear reads 7:1 and live labels 4.5:1 over a white bonnet; the live bench is inside the budget; the goldens match twice on WSL lavapipe.
- Done: no

### 6. Closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every finding of issue 100 and every point the panel left open in HANDOVER.md is marked fixed or answered, orch-motorsport has run the six-lead panel, the coordinator has given the place in the merge line, and `MERGED Gt7HoodPro` is posted.
- Done: no

## While you wait

- Write the strip's logic on top of PR 177: the alert's start as a constant of this dash (today `RevBar::update` takes the shared `palette.stages[2]`), the last four lenses as the limiter's piece on `sig.on_limiter`, all else that changes there on `sig.limiter_held` (PR 183), and tests for a low-rev car, a V12 at 9,500 rpm, an EV and a rotary (issue 100, F27).
- Write the bow as one function of x in `geom.rs` and the same in the recipe. `tick_rect`, `bar_rect`, `plinth_rect` and `rail_rect` read it; the test `the_recipe_renders_the_same_band` keeps both equal.
- Write the snap after a pause and its test: gear 3, one frame of 0.09 s with gear 5, nothing still moving (F25).
- Fill RESEARCH.md's missing sections, text only: benchmarks (F13), the boost scale's source (F15), constants without a source (F26), the sibling Gt7CockpitPro (F27), prebuild (F28).
- Write one row to the coordinator for two shared gaps: a cluster render over a white bonnet (F9; `composite` in `tools/preview-export/src/fit.rs` has the maths) and a review state that steers (F7).
- Prepare the FG1 sheet at one scale: our car and bar, `01-forged-carbon-G04083.png`, `03-black-titanium-G04621.png` and a photo of a real LED shift bar.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| GT7's digits stand on a see-through grey pod (still 03); our rule says no panel. Board v4 shows both over a white bonnet. Proposal: keylines, if the gear reads 7:1 and the rest 4.5:1 there; else the pod, faint. | Lead · Design | 2026-12-22 |
| Does the car keep its carbon body? TJX liked the plate with it, but a surface texture now needs a photo that shows it, and GT7's car is two arcs and a capsule. Proposal: keep the body, in real forged carbon, and let the tyres lead. | Lead · Design | 2026-12-22 |
| DESIGN_BAR section 4 makes this dash's 93% the benchmark. If GT7's own strip starts at 81 to 85%, does only this dash change, or the benchmark too? Ask with item 1's result. | Lead · Design | 2026-12-22 |
| May board v4's R0 and this rework's panel also cover the car-aware revs and part 2 of `claude/limiter-style`? Each waits for its own board, R0 and panel, on the same four pictures. | Project Lead | 2026-12-22 |
