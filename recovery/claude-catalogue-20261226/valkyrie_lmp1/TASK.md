# ValkyrieLmp1: task

## Now

- Stage: merged, rework
- On `main` since `fbbd50af` (2026-11-30, PR 19). The car-aware shift and limiter (`79bd5baf`) followed on 2026-12-16 with `08a41d8d`, PR 141. No rework branch exists.
- Passed at the merge: the six-lead panel of 2026-11-30. Since then the design sign-off of 2026-12-01 answered no (issue 95, 49 confirmed findings).
- The car-aware change was merged with no board, no R0 and no panel. TJX did not waive them, so nobody calls it reviewed (Project Lead, 2026-12-22): item 1.
- The coordinator's `claude/limiter-style` (PR 177, head `1015367c`, 2026-12-22 09:02 UTC) lets the lights and the gear's pulse follow the driver's limiter style: Strobe, Breath or Steady. It is not merged, and Lead · Design's R0 is owed.
- Measured on 2026-12-22 from photos of a customer's car: the lights, the counter's sweep and band, the red zone, the side controls and the badge of the merged dash differ from the real wheel (`AGENTS.md`, "Who you are").
- GPU on 2026-12-01: 0.255 ms p50, 0.260 ms p99.
- Its chat, "Build ValkyrieLmp1 dash", is in `Finished`, idle since 2026-11-30. The merged dash keeps running until its rework merges.
- Needs: research, then Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `9cdcf267`. The old ones are in `D:\FH6\dashes\valkyrie_lmp1\archive\pages_2026-12-21\`.

## Next action

Take the seven photos named in `AGENTS.md` (P1 to P3, R1, R2, S1, S2) as full-size screenshots from the browser pane into a new `references\` folder beside `D:\FH6\dashes\valkyrie_lmp1\masters\`, with a `SOURCES.md`, and put P1, R2 and today's cockpit render on one sheet with their screens at the same height.

## Left, in order

### 1. The car-aware change and the limiter styles, reviewed after the fact
Lane: a review, a panel seat
The Coordinator draws the before-and-after board. Ask for `claude/limiter-style` on the same board, so that Lead · Design answers once: just below the shift, the shift, the limiter in all three styles, top gear and the flash audit. orch-hypercar runs a panel on the change alone. It does not wait for the rework, and the rework does not wait for it.
Done when: `HANDOVER.md` has "Change panel: car-aware revs" with its answers, and each no is fixed or the dash's commit is reverted.
- Done: no

### 2. References and the real-against-render sheet
Lane: research
Crop the light panel, the counter, the plate, a toggle and the badge at 4x, photo beside render.
Done when: the seven photos and `SOURCES.md` are in the folder, and the sheet names every part that reads flatter than the photo or is not on the wheel.
- Done: no

### 3. Board v4: cockpit, hood, compact and housing-off, one R0
Lane: Penpot, a review
One request holds all four layouts, P1 and R2 beside them, and the three open questions, each drawn both ways.
- Lights: five pairs; the shift steady and the brightest; the row still reads at 960x540, where it had 4.3:1.
- Limiter: one part of at most 42 px strobes, the rest holds. Ten lights have no middle one: draw the strobe once on a light beside the centre line and once on a cut tick at the end of the red zone.
- Counter: 270 degrees, the red zone from shift to limiter, the tunnel closing on the gear with the lights at the shift point. The gear's entry clears "RPM x1000".
- Figures: labels at least 17.7 px; the trace larger than its caption; brake and steering differ in brightness; no green for a normal state; the logo or the name reads at 1:1, centred under the window.
- Hood: no 0.7 copy. Compact: the sizes in `AGENTS.md`; the compact layout of `T50Floodlit` passed R0 on 2026-12-22, so look at it first. Housing-off: a rail or panel for the lights.
Done when: Lead · Design gives R0 on all states of all four, with the limiter on and off frames compared, and has answered the three questions.
- Done: no

### 4. Plates, both views in one recipe run
Lane: the 3070, a review
As the Blender plan says. Both plates and their lit layers go to Asset check in one row, then to Lead · Design in one look.
Done when: they pass Asset check and Lead · Design's 1:1 look, beside P2, S1 and `D:\FH6\shared\references\film-bar_2026-12-21\01-forged-carbon-G04083.png`.
- Done: no

### 5. Code
Lane: a build slot
Done when: every layout matches board v4; the counter lights from the idle rpm; no still part is over 0.20 (the ticks' p95 was 0.212, the gold rings' 0.42); the lit lights move with the face; TC and ABS use the slip limit 1.0 of [race-dash](../../../../../docs/design/families/race-dash.md), not the 0.15 planned in `RESEARCH.md`; and the three layout tests and `dash_gates` pass.
- Done: no

### 6. One visit to the card for every case
Lane: the 3070
Render both views once with the finished build, then run the live bench in the same visit (tell TJX first).
Done when: the review set also holds the Valkyrie's own car (`--car 2968 --max-rpm 11100`, a 0 to 12 counter), a car at `--max-rpm 4500`, a car over 1,000 hp, a square badge, a tenth gear, the logo zone set to Name and to Both, and the Housing row off; and the bench is inside the budget.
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
- Write `counter.rs` without a `Painter`: sweep, numeral step, pointer angle, red zone, first lit rpm. Write its tests for 4,500, 8,700, 11,100 and 20,000 rpm; they run in the build slot of item 5.
- Write `lights.rs`: the ten centres from S1, the five pairs, the part that strobes. Write a test that its box with the glow is at most 42 px and that every other light holds.
- Write the recipe parts that hang on no question: the frame, the screen, the plate with its scoop.
- Write a seventh pass in `RESEARCH.md`: P1 to P3, toggles where the fifth pass says rotaries, the yoke's real 2.60:1 (1400 x 538 in `mod.rs`; F27), the slip limit 1.0. Measure on P1 and P3 what is still open: a toggle, the side bars, the slant of the figures.
- Sort the 49 findings of issue 95 into three lists: gone with board v4, for the code, to answer. The closing review needs that table.

## Open questions

All three go into the R0 of board v4, and Lead · Design decides.

1. **Knurled knobs or the wheel's toggles?** No photo shows a knob. Advice: still toggles in gold, with pedals and power in two segment bars beside the counter. That ends findings F30, F34 and F35 and takes the costliest parts out of the plate.
2. **An arc that fills, or the real band and pointer?** The counter is to follow R2, and R2 and P1 both have the band, a red pointer and 270 degrees. Only R2 is blue; P1 is white and red on black. Advice: the band in R2's blue, under 0.20, with the red pointer.
3. **Ten lenses in a partition, or one hidden panel?** `REV-LIMITER-SPEC.md` 6.2 keeps the lenses and the partition. The photos show one smoked panel with no partition. Advice: the panel, with the same count and order.
