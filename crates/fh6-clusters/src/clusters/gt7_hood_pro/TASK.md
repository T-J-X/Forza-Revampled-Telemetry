# Gt7HoodPro: task

## Now

- Stage: merged, rework
- On `main` (this folder is the same at `9353666c` and at `aa0fb3a2`, 2026-12-22): the rebuild (`8251cbb`, 2026-11-28), the rev strip fix (PR 38, 2026-11-28) and the car-aware revs (`9e544ea0`, merged in `08a41d8d`, 2026-12-16). No rework branch exists. The code keeps running meanwhile.
- The six-lead panel ran on the rev strip fix; what it left open stands in HANDOVER.md, "Open, already on `main` before the fix". The sign-off audit of 2026-12-01 said no, with 30 confirmed findings (issue 100).
- The car-aware revs merged without a board, an R0 or a panel. They stay on `main` while they are reviewed (Project Lead, 2026-12-22): the coordinator draws before and after frames in `D:\FH6\orchestrators\reviewers\revs-adopt-r0\` (this dash's board is there, in `board\Gt7HoodPro\`), Lead · Design gives the R0, then orch-motorsport runs one change panel. A no is fixed or reverted on its own.
- Two branches changed this dash's `mod.rs` and are on `main` since 2026-12-22, with PR 180: PR 176 moves its keylines to `common/label.rs`, and PR 177 (`claude/limiter-style`, part 1) lets the driver choose strobe, breath or steady. Neither is meant to change the picture. The kit's limiter hold (PR 183) is there too: start the rework from that `main`. Part 2, the new limiter picture, is PR 240. On 2026-12-22 its board passed R0 (15:38 UTC), its frames passed (18:20 UTC), and one change panel looked at both GT7 dashes and at the revs too (20:48 UTC, `D:\FH6\orchestrators\reviewers\limiter-style\panel\gt7\ANSWER.md`); its fixes are in the code.
- GPU 0.166 ms p50 and 0.247 ms p99 on the card (2026-12-01).
- It has no chat of its own yet; it gets one when this rework starts.
- Needs: research, then Penpot and a review, then the 3070, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 from `9cdcf267`; the old ones are in `D:\FH6\dashes\gt7_hood_pro\archive\pages_2026-12-21\`. On 2026-12-22 GT7's stills were measured: the numbers are in [AGENTS.md](AGENTS.md), "Who you are", and not yet in RESEARCH.md.

## Next action

Find one video of a full pull held on the limiter in GT7's Normal View, and look for one hour at most. There the numbered rev counter, its red zone and the strip stand in one frame; the Bonnet View has no rev counter. The strip's start is settled (item 2), so write in RESEARCH.md when the strip is full and what it does on the limiter, with the link and the frame times. If the hour finds none, write "none found" and go on: the stills are enough for board v4.

## Left, in order

### 1. The real strip, in RESEARCH.md
Lane: research
RESEARCH.md calls the bar straight (point 5), counts roughly 100 ticks and sees no panel (point 14); the stills say otherwise. The 93% start was a guess and gives way to 0.86 (item 2). No source yet shows what the strip does on the limiter. Read so far on stills 08, 06, 07 and 09: dark at 4,889 rpm, 58% lit at 6,178, 58% at 6,556, 64% at 7,074, with red zones from 6,726, 6,711, 7,040 and 7,480 rpm.
Done when: RESEARCH.md holds the bow, the ticks, the pod, the black digit, the tyres and the boost dial, each with its still; the four readings; the video's link and frame times, or "none found"; and the start of 0.86 beside them.
- Done: no

### 2. Board v4: one page for everything you can see
Lane: Penpot, a review
The v3 boards still show thousand marks, a tinted zone and a violet alert. Put all of this on one page, so that R0 is asked once:
- Form: 80 lenses on GT7's bow, GT7's boost dial.
- Pod: as on stills 02 and 03, one smoked trapezoid hung from the strip, dark enough that the gear reads 7:1 and the rest 4.5:1 over a white bonnet. No keylines and no outline round the figures. Our no-panel rule gives way to the real display here (Lead · Design, 2026-12-22, no. 84).
- Start: the strip starts at 0.86 of the shift point on all three GT7 dashes, as one shared constant. DESIGN_BAR section 4 keeps its 93% for the other dashes and names 0.86 for GT7. The two shipped ones, this dash and Gt7CockpitPro, change through the whole loop (Lead · Design, 2026-12-22, no. 86).
- Figures: one wide face for speed and gear on all three GT7 dashes: done on 2026-12-22 with the game's own digits (`common/wide_digits.rs`, 1.28 times as wide as high, stroke 0.155 and 0.165) instead of the widened Michroma. Still to do: the tile has a black digit and chevron on GT7's red. Both shipped ones change through the whole loop (Lead · Design, 2026-12-22, no. 91).
- Rev pictures: rest, build-up, shift, limiter, and a top gear without the shift look. The last four lenses stay dark until the limiter, also at the shift point, then turn white-hot inside the 42 px box; the rest of the bar turns GT7's red-pink (#C84F70) at 60% of the shift's light and stays steady (Lead · Design, 2026-12-22, 15:38 UTC). `main` has this with PR 240: draw it as it is there.
- Hand-over: the frame at 0.05 s, where the tile's digit is already gone.
- Tile: its 5 and 6 look alike at the glance, because the chevron stands 7 to 8 px over the digit: 16 px apart, or no chevron, on both GT7 dashes (change panel of PR 240, row 19). White against the pale run is 2.7:1, which counts only in Steady: one dark lens between them would part them (row 21).
- **The steady sign on the limiter:** the gear tile turns white and stays white while the limiter holds, its digit red (Lead · Design, 2026-12-22, 21:55 UTC; sketch: `D:\FH6\orchestrators\reviewers\limiter-style\panel\gt7\cold\shift_beside_limiter.png`). In a still the pink run alone is not told apart from the shift's red: 1.20:1 at the glance (RL12, RL20). In the top gear there is no tile; there the run jumps from dark to pink, and that reads.
- **From the cold read of PR 240, older than the limiter's look:** the car's body looks like crumpled foil; the badges cannot be read at the glance; "0.0 mi" never changes in the test drive; the red haze looks like a blur behind the bar. A dark bar says nothing about the revs, which is GT7's own way. The steering dot has no mark for its middle, and the reader could not say what it shows.
- Sizes: car and tyres are 128 x 165 against GT7's 210 x 214, boost 123 px against 164. 348 px are free left of the lamp, so 90% of GT7's sizes is the most that fits (189 + 148 px). The tyre pills stay at 36 x 83 px (below).
- Lettering: labels at 1.7 to 3.9:1 at the glance, the gap between the gear and THR, the wordmark that floats at the right end.
- Ground: black and a white bonnet.
- Car: the body stays, because TJX liked that plate. It is real forged carbon from a photo of it, and the four tyres are GT7's white pills, 36 x 83 px, which carry the load as light (Lead · Design, 2026-12-22, no. 85).
Done when: Lead · Design says yes (R0) to that page; it shows GT7's proportions beside GT7's still; shift and limiter differ in a grey still; the gear reads 7:1 and every live label 4.5:1 on both grounds; the Porsche logo or the name TJX reads at 1:1; and any no from the review of the car-aware revs is on it.
- Done: no

### 3. Realism: panorama, plate and tile in one job
Lane: the 3070, a review
Flat in the render of 2026-12-01: the car (camouflage, a flat grey roof), the tyre pills (plain grey gradients), the lenses, the trip box (a grey fill), the plinth's even hairline. Rebuild them as the Blender plan in [SKILLS.md](SKILLS.md) says: real metal colours with the exposure lowered, four soft lights round the plate, a lip, ledge and wall on every rim, a different finish on each neighbour. Cut the render into one sprite per part (bar, car, gauge with its box, pedals, lamps): today it is one sprite, so moving a part means a new render. Panorama, plate and tile go to Tools · Asset check in one row.
Every light key at most 0.35, p95 0.20: today glints on unlit lenses reach 0.53 (change panel of PR 240, row 15; RL18).
Done when: a 1:1 sheet of our car and bar beside the film's forged carbon and black titanium shows no flatter part, Tools · Asset check passes all three (plate and tile on every light key), and Lead · Design passes the look at 1:1.
- Done: no

### 4. Code: the board and the new plate
Lane: none
GitHub compiles and tests it at every push. Join the logic written while you waited to the plate: lenses on the bow, the start at 0.86, the limiter's four lenses, the pod in place of the keylines, the wide face, the black digit outside the bloom, the digit gone by 0.045 s in the hand-over, the boost dial, the snap after a pause, the lit fill inside the lens so its glint stays, the end of the build-up at rest when the revs shake (at 60 rpm it swings by 7 lenses; change panel of PR 240, row 14), and on lift-off the pale run dark at once instead of red for three frames (row 18, one decision for both GT7 dashes). With it the panel's structure points: the rail and the dot in the `zones()` test, no grey faces without assets, a 1 px floor when `fit` scales down.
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

- Write the strip's logic on top of PR 177: the start at 0.86, read from the one constant of the three GT7 dashes (shared code, so ask the coordinator for it; today `RevBar::update` takes `palette.stages[2]`), and tests for a low-rev car, a V12 at 9,500 rpm, an EV and a rotary (issue 100, F27).
- Write the bow as one function of x in `geom.rs` and the same in the recipe. `tick_rect`, `bar_rect`, `plinth_rect` and `rail_rect` read it; the test `the_recipe_renders_the_same_band` keeps both equal.
- Write the snap after a pause and its test: gear 3, one frame of 0.09 s with gear 5, nothing still moving (F25).
- Fill RESEARCH.md's missing sections, text only: benchmarks (F13), the boost scale's source (F15), constants without a source (F26), the sibling Gt7CockpitPro (F27), prebuild (F28).
- Write one row to the coordinator for two shared gaps: a cluster render over a white bonnet (F9; `composite` in `tools/preview-export/src/fit.rs` has the maths) and a review state that steers (F7).
- Prepare the FG1 sheet at one scale: our car and bar, `01-forged-carbon-G04083.png`, `03-black-titanium-G04621.png` and a photo of a real LED shift bar.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May board v4's R0 and this rework's panel also cover the car-aware revs and part 2 of `claude/limiter-style`? Each waits for its own board, R0 and panel, on the same four pictures. | Project Lead | 2026-12-22 |
