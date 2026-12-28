# ValkyrieLmp1: task

## Now

- Stage: merged, rework
- Cloud Hypercar owns the 28 December check on `codex/qualify-valkyrie-lmp1-383fa6c9`, based on signed `main` at `383fa6c9`. No separate review ref. Track the 49 findings of #95 under #290.
- On `main` since `fbbd50af` (2026-11-30, PR 19). The car-aware shift and limiter (`79bd5baf`) followed on 2026-12-16 with `08a41d8d`, PR 141. The counter and lamp studies landed in `25139b729` under `cfg(test)`. The live sweep is still 240°.
- Passed at the merge: the six-lead panel of 2026-11-30. Since then the design sign-off of 2026-12-01 answered no (issue 95, 49 confirmed findings).
- The car-aware change was merged on 2026-12-16 with no board, no R0 and no panel. Lead · Design's R0 followed on 2026-12-22 and passed. The panel is still owed: item 1.
- The PR 231 limiter drawing passed R0 on 2026-12-22. Eight red lamps hold and the two over the gear carry white cores. [HANDOVER.md](HANDOVER.md) records the limiter panel, fixes and goldens. The separate car-aware panel record in item 1 remains unverified.
- Measured on 2026-12-22 from photos of a customer's car: the lights, the counter's sweep and band, the red zone, the side controls and the badge of the merged dash differ from the real wheel (`AGENTS.md`, "Who you are").
- GPU on 2026-12-01: 0.255 ms p50, 0.260 ms p99.
- Follow the [cloud scope and handoff](../../../../../program/orchestrators/README.md#cloud-dashboard-qualification). The merged dash stays active through review.
- These pages were rewritten on 2026-12-21 from `9cdcf267`. The old ones are in `D:\FH6\dashes\valkyrie_lmp1\archive\pages_2026-12-21\`.

## 26 December 2026 · Source study for #95

- Owner for this checkpoint is the cloud Hypercar lane. The signed control is `7b2a3ed1`. This is a test-only study for board v4.
- [Research pass seven](RESEARCH.md) records the measured sweep and material shortfall. All seven named source images were checked privately at native dimensions. Equal-height and 4× comparisons exist. The original browser captures and local review record in item 2 still need checking.
- The two non-drawing studies below passed 21 scoped tests with `cargo test --locked --offline -p fh6-clusters --lib valkyrie_lmp1`. The independent arithmetic check found a minimum 44.89 px label chord against 42.92 px required across integer scale tops 4 to 24. This checks spacing only. Verify real ink and numeral availability on the board.
- Next, retain the two prior R0 decisions, compare the new 270° board against P1 and R2, and resolve the existing design questions. The compact study follows the separate sequence in the [shared rules](../AGENTS.md). No panel, asset approval, GPU timing or game verification is recorded by this study.

## Next action

Show the current power digits beside the [held-peak study](RESEARCH.md#power-and-carbon-checks) during the two lifts. Can a driver tell that the peak persists for about 217 ms after power reaches zero? Resolve that question before a live change. The six nonzero release cases cover all three styles and both units.

For board v4, obtain the editable 270° board or confirm it still needs drawing. The checked exports stop at v3. Compare the 11,100 rpm scale against P1 and R2, especially the clearance between 12 and the tunnel. Repeat the last build, shift and both limiter phases in the family and Porsche palettes. Keep all three questions open for R0.

## Left, in order

### 1. The car-aware change and the limiter styles, reviewed after the fact
Lane: a review, a panel seat
Preserve both prior R0s. First recover any combined panel answers for car-aware revs and the limiter. If these are absent, orch-hypercar reviews them together on the PR 231 frames. Keep this review independent of the rework.
Done when: `HANDOVER.md` has "Change panel: car-aware revs" with its answers, and each no is fixed or the dash's commit is reverted.
- Done: no

### 2. References and the real-against-render sheet
Lane: research
Reuse the equal-height sheet and the five photo/render pairs at 4×. Check the full-size browser captures for P1–P3, R1–R2 and S1–S2 and their `references/SOURCES.md` record against the private originals. The capture record is still missing from the checked archive.
Done when: the seven photos and `SOURCES.md` are in the folder, and the sheet names every part that reads flatter than the photo or is not on the wheel.
- Done: no

### 3. Board v4: cockpit, hood, compact and housing-off, one R0
Lane: Penpot, a review
One request holds all four layouts, P1 and R2 beside them, and the three open questions, each drawn both ways. Its first two points are the gear's steady sign on the limiter and the build-up: eight blue lights with two dark were read as "change gear now", and so was the limiter while its flash is dark. So the build-up is at least 1.5:1 weaker than the shift at the glance, and the blind read is repeated on this board (Lead · Design, 2026-12-22 22:55).
- **The last build-up, the shift and the limiter stand on this board once more in the palette of a red brand,** the Porsche one, because the game gives `primary` the car's own colour (Lead · Design, 2026-12-22 22:55).
- Lights: five pairs; the shift steady and the brightest; the row still reads at 960x540, where it had 4.3:1.
- Limiter: as built since 2026-12-22, on the five pairs: eight lights red and steady, a white core of at most 42 px in each of the two over the gear.
- Counter: 270 degrees, the red zone from shift to limiter, the tunnel closing on the gear with the lights at the shift point. The gear's entry clears "RPM x1000".
- The gear carries a steady sign on the limiter, at 3:1 at the glance (RL20 as changed on 2026-12-22): the two lights over it are that sign only while they sit right beside it, so show the glance. The end of the counter may rest in a bounce as a needle may (RL13, the notes on needles) (Lead · Design, 2026-12-22 21:34, on the frames of PR 231).
- The speed's last digit keeps clear of the dial's ring (the blind reader and the change panel of PR 231, 2026-12-22).
- Figures: labels at least 17.7 px; the trace larger than its caption; brake and steering differ in brightness; no green for a normal state; the logo or the name reads at 1:1, centred under the window.
- Hood: no 0.7 copy. Compact: the sizes in `AGENTS.md`; the compact layout of `T50Floodlit` passed R0 on 2026-12-22, so look at it first. Housing-off: a rail or panel for the lights.
Done when: Lead · Design gives R0 on all states of all four, with the limiter on and off frames compared, and has answered the three questions.
- Done: no

### 4. Plates, both views in one recipe run
Lane: the 3070, a review
As the Blender plan says. Both plates and their lit layers go to Asset check in one row, then to Lead · Design in one look. Today's carbon reads flat and blotchy beside the knobs, which look real (the blind reader and the change panel of PR 231, 2026-12-22).
Done when: they pass Asset check and Lead · Design's 1:1 look, beside P2, S1 and `D:\FH6\shared\references\film-bar_2026-12-21\01-forged-carbon-G04083.png`.
- Done: no

### 5. Code
Lane: a build slot
The lenses: a few single bright pixels stand at their corners in every state, older than the limiter's look (Lead · Design, 2026-12-22 21:34, on the frames of PR 231). Find the cause at 3x and draw them clean. In a bounce: the power figure changes at 8.6 Hz in a deep bounce: hold it at its highest while `sig.limiter_held` (the blind reader and the change panel of PR 231, 2026-12-22).
Done when: every layout matches board v4; the counter lights from the idle rpm; no still part is over 0.20 (the ticks' p95 was 0.212, the gold rings' 0.42); the lit lights move with the face; TC and ABS use the slip limit 1.0 of [race-dash](../../../../../docs/design/families/race-dash.md), not the 0.15 planned in `RESEARCH.md`; and the three layout tests and `dash_gates` pass.
- Done: no

### 6. One visit to the card for every case
Lane: the 3070
Render both views once with the finished build, then run the live bench in the same visit (tell TJX first).
Done when: the review set also holds the Valkyrie's own car (`--car 2968 --max-rpm 11100`, a 0 to 12 counter), a car at `--max-rpm 4500`, a car over 1,000 hp, a square badge, a tenth gear, the logo zone set to Name and to Both, and the row Outside frame off; and the bench is inside the budget.
- Done: no

### 7. Close, panel, merge
Lane: WSL goldens, a build slot, a review, a panel seat
Done when: every finding of issue 95 is ticked or answered, the goldens match twice on WSL lavapipe, orch-hypercar's gate and the panel have said yes, and `MERGED ValkyrieLmp1` is posted.
- Done: no

### 8. In the game, after the merge
Lane: TJX
Done when: TC, ABS and the tyre fields were compared with the game on a real lap, and the labels say what was found.
- Done: no

## While you wait

- Start `POSTS.md` in the dash's folder on `D:`. It did not exist on 2026-12-22, and without it neither Lead · Design nor Asset check takes a request.
- `counter.rs` tests the sweep, numeral step, pointer angle, red zone and first lit rpm without a `Painter`. Repeat the 4,500, 8,700, 11,100 and 20,000 rpm checks in the build slot of item 5.
- `lights.rs` checks the ten centres from S1, the five pairs and `common::shift::LimiterLamps` on the two over the gear. It checks the 42 px limit including glow and verifies that the other lights hold.
- Write the recipe parts that hang on no question: the frame, the screen, the plate with its scoop.
- Pass seven of `RESEARCH.md` covers P1 to P3, the toggles, the 1400 × 538 yoke (F27) and the slip limit of 1.0. Check the side bars, toggle and slant on the board.
- Reuse the existing #95 review table with 17 board, 11 code and 21 answer rows. All 49 still need an outcome.

## Open questions

All three go into the R0 of board v4, and Lead · Design decides.

1. **Knurled knobs or the wheel's toggles?** No photo shows a knob. Advice: still toggles in gold, with pedals and power in two segment bars beside the counter. That ends findings F30, F34 and F35 and takes the costliest parts out of the plate.
2. **An arc that fills, or the real band and pointer?** The counter is to follow R2, and R2 and P1 both have the band, a red pointer and 270 degrees. Only R2 is blue; P1 is white and red on black. Advice: the band in R2's blue, under 0.20, with the red pointer.
3. **Ten lenses in a partition, or one hidden panel?** `REV-LIMITER-SPEC.md` 6.2 keeps the lenses and the partition. The photos show one smoked panel with no partition. Advice: the panel, with the same count and order.
