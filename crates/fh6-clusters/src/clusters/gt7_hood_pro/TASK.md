# Gt7HoodPro: task

## Now

- Motorsport · Bonnet Line is merged. The original findings from [issue 100](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/100) remain open in [issue 290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290).
- The current source study on `codex/qualify-gt7-hood-pro-383fa6c9` uses signed `383fa6c9fb4a5f0dbc61f86f698a9436c2090438`. It covers F25, the first live frame after artwork loads, and the [telemetry declaration](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) for `race_on`. Board v4 geometry and the 0.86 start remain test inputs.
- The six-lead panel ran on the rev strip fix; what it left open stands in HANDOVER.md, "Open, already on `main` before the fix". The sign-off audit of 2026-12-01 said no, with 30 confirmed findings (issue 100).
- The 22 December change panel included the car-aware revs. Keep its rulings, the 22 December wide lettering and the 23 December TJX logo adjustment in the baseline. [HISTORY.md](HISTORY.md) records their scope.
- Two branches changed this dash's `mod.rs` and are on `main` since 2026-12-22, with PR 180: PR 176 moves its keylines to `common/label.rs`, and PR 177 (`claude/limiter-style`, part 1) lets the driver choose strobe, breath or steady. Neither is meant to change the picture. The kit's limiter hold (PR 183) is there too: start the rework from that `main`. Part 2, the new limiter picture, is PR 240. On 2026-12-22 its board passed R0 (15:38 UTC), its frames passed (18:20 UTC), and one change panel looked at both GT7 dashes and at the revs too (20:48 UTC, `D:\FH6\orchestrators\reviewers\limiter-style\panel\gt7\ANSWER.md`); its fixes are in the code.
- GPU 0.166 ms p50 and 0.247 ms p99 on the card (2026-12-01).
- Motorsport owns the board and closing panel. The cloud study covers F25 and the pre-board calculations and research below. The historical GPU figures above do not measure this change.
- Next gate is the v4 board in Penpot with Motorsport and Lead · Design. Native performance, WSL image checks and the closing panel follow artwork review. Use the [cloud workflow](../../../../../program/orchestrators/README.md#cloud-dashboard-qualification) for portable checks.
- The [original stills](RESEARCH.md#original-stills-checked-on-28-december-2026) now match the private source log. The [recording search](RESEARCH.md#normal-view-timing) found no verifiable frame times. Proceed with the 0.86 board decision while timing stays open.
- The 27 December [entry study](HISTORY.md) passed the scoped tests but missed the race flag in the telemetry matrix. The corrected version passed all 20 dashboard gates. A separate regression then exposed a false shift on entry after repeated loading frames. The revised [motion tests](motion_tests.rs) exercise loading and return at 60, 120 and 144 Hz, with the race edges and limiter clock at 60 Hz.

## Next action

For item 2, use stills 03 and 09 to prepare the 80-lens bow and smoked pod over a white bonnet. Show the 0.86 start alongside the four measured stills. Do not infer the full point or flash rate from separate pictures. If a continuous Normal View pull becomes available, record the first full frame and the held limiter interval alongside the numbered dial and red zone in RESEARCH.md. The bounded search is complete.

## Left, in order

### 1. The real strip, in RESEARCH.md
Lane: research
The bow, tick count, pod, black tile ink, tyres, boost dial and four rpm readings are in [RESEARCH.md](RESEARCH.md). A timed Normal View pull would establish when the strip fills and how the limiter behaves. The 0.86 choice remains a shared board decision independent of that measurement.
Done when: RESEARCH.md holds the bow, the ticks, the pod, the black digit, the tyres and the boost dial, each with its still; the four readings; the video's link and frame times, or "none found"; and the start of 0.86 beside them.
- Done: yes, 28 December 2026. The research record meets the “none found” condition. No claim about the limiter interval or approval of v4.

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

- F27 now has a [test-only study](motion_tests.rs) of `alert_progress` and `RevBar` for a low-rev car, a 9,500 rpm V12, a 20,000 rpm EV and a rotary. The coordinator must supply one shared GT7 start before adoption across the three dashboards. The live bar still reads `palette.stages[2]`.
- The circular bow test bounds 80 upright apertures and the final four with glow. After board approval, carry the same curve into `geom.rs` and the recipe for `tick_rect`, `bar_rect`, `plinth_rect` and `rail_rect`. Verify `the_recipe_renders_the_same_band` and both flash audits.
- For F25, use the [entry and return checks](SKILLS.md#check-the-return-from-a-gap). Observe the first visible frame after loading, third to fifth after a 90 ms interruption, an ordinary 89 ms upshift, a fold already under way, both race edges and the held limiter. The real host hide and return still needs an integration check.
- [RESEARCH.md](RESEARCH.md) now records the benchmark controls (F13), MFD source (F15), display estimates (F26), siblings (F27) and part inventory (F28). The original stills are checked. The coordinator's shared `PREBUILD.md` note and matching master hashes remain open.
- The [F7 steering sweep and tyre readings](RESEARCH.md#f7-steering-and-tyre-load) cover the present rail. Ask the coordinator for counter-steer in the shared drift fixture. Check the proposed bow and the four larger tyre pills in motion at the glance size. Keep F7 open.
- The [F9 check on the 95-lens display](RESEARCH.md#f9-contrast-over-black-and-white) found gear and speed below target over white. The six supporting labels fail on both grounds with 4 px margins. Repeat the check on v4 over black and white before R0. Keep F4 and F9 open.
- Prepare the FG1 sheet at one scale: our car and bar, `01-forged-carbon-G04083.png`, `03-black-titanium-G04621.png` and a photo of a real LED shift bar.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which remaining items from the PR 240 panel need a second paired GT7 review with board v4? Keep the full dashboard panel and blind review open. | Project Lead | 2026-12-22 |
