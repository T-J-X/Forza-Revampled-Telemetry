# VernierLoupe: task

Rule: from 2026-12-01 the dash's own thread (`Build VernierLoupe dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: the scaffold `mod.rs`, the pre-research [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and the scaffold's eight goldens (cockpit and hood). No runtime assets. Status ◐.
- On the branch `claude/dash-vernier_loupe` (draft PR #55, head `50ede079`): the built dash after fix round 1, `tests.rs`, research §11–§12, the loupe studio asset, the Penpot board IDs in `README.md`, and a `HANDOVER.md` with the direction check (go with changes) and fix round 1.
- In the dash worktree, uncommitted: the fixes after the closing audits (`mod.rs`, `tests.rs`, `common/mod.rs`, the recipe, `ASSETS.md`) and one lavapipe write of the eight goldens.
- No TJX verdict on this dash yet. The six-lead panel has not run at the close; nothing is merged.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, "VernierLoupe (crop of 2026-11-30)":
- The loupe smears the scale it is meant to magnify; the figure under it is not legible, and a "2" shows where the rail reads between 4 and 5. (Item 1.)
- The speed sits in a bevelled rectangle, which the Liquid Glass family rules out. (Item 2.)
- Most of the binnacle is empty. (Item 5.)

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. A loupe that magnifies cleanly
Audit and orchestrator: the neighbours of the centre figure are soft and doubled ("53" reads "55"), the thousands numeral is hidden under the loupe (closing audit), two concentric rings show (an outer dark disc and a drawn-looking ring at about 0.86 R), the outline is a dotted lilac line at the limiter, and the loupe overhangs the rail end. Make the B4 benchmark feature read: the same print at two sizes with a clean step at the lens edge.
- Done when: a 3× tile of the loupe in all four states shows every figure in its field sharp and single, one outline, no overhang past the rail's end, and a fresh cold read names the lens over the scale.
- Done: no (fix round 2, 2026-12-08: the field drawn sharp over the glass, one steady ring, no fold lobes, the rail runs on past the limiter, the kit leak fixed on main; R 68 is the most the stack allows. Waiting: the render on the merged head and a fresh cold read)

### 2. Speed without a panel
The bar magnifier reads as a mitred picture frame with a 2 px outline (audit, orchestrator). Redesign it on the board as clear glass whose only edge is refraction, then code.
- Done when: a 1:1 tile of the speed shows no mitred facets and no painted outline, and the `glance` ratio for speed stays at or above 4.5:1.
- Done: no (a flat-top glass bar with no facets, render 2026-12-08_fix2; glance on the merged head to come)

### 3. One rounding rule for the reading
At the limiter the loupe reads "87" while the readout says 8680 (orchestrator, item 6). Pick one rule for both.
- Done when: a unit test feeds the same rpm to both and they agree at every 10 rpm from idle to max.
- Done: no (the hold ratchets to the highest limiter sample and the loupe lights the label at or below it: "86" at 8,680, as the readout; the unit test is to come)

### 4. Closing-audit noes
Fix or report each: plate seam at u = 0.5 (`KPR8`, and correct the vetting line); the G-lens slip ring dashed and lost in the colour-blind views (`AHP12`, `DGM8`; draw it at at most 0.8 R ÷ m or outside the glass); pod bloom past the envelope (`OOP2`); the static key glint at 0.367 (`OOP5`); hood parts with no backing over a white bonnet (`OOP6`); labels under the blur gate (`DGM2`, reported as a limit of the static cap); uneven strobe phases (`DGM6`); the ghost 8 reading as a digit; rust R1–R7; the orphaned evidence paths in the handover.
- Done when: each item has a line in the handover with what was done, and the uncommitted fixes are committed.
- Done: no

### 5. Fill the binnacle
The audit found most of the binnacle empty and the concept dashes sharing one skeleton (a gear lens, plain speed, small beads, a wordmark). Use the board to give the glass more of the space, from the research's own ideas, so the dash cannot be mistaken for `VisionPetals`, `FaradayMandala` or `KineticLiquidMetal` at thumbnail size.
- Done when: a `visual-review sheet` of the 02 render beside every finished Liquid Glass and Abstract dash reads as this dash alone, and the board shows the change first.
- Done: no

### 6. Kit refraction leak
The fragment under the loupe and by the gear lens is the kit's; merge `main` when the kit fix lands, then re-render.
- Done when: the kit fix is on `main`, merged into the branch, and the 3× tiles show no fragment outside any outline.
- Done: no

### 7. Re-render, measure, goldens, bench
Render both views on the RTX card under `gpu.lock`; re-run `glance`, `flash --frames 30-41`, `static`, `stretch`, `cvd`; write the goldens on lavapipe in WSL and check them twice; run the live bench against a scaffold dash and once parked and dimmed.
- Done when: GPU p99 under 0.5 ms in every state of both views and when dimmed, only the pods flash, static parts at or under 0.20, goldens pass twice byte-identical, the dash adds at most 0.3 ms CPU p50.
- Done: no

### 8. Closing checklist and the panel
Write the closing checklist into `HANDOVER.md` line by line, then run the six-lead panel (design director with the 3A hat) and the checker on the final build; write `## Review panel` and post `REVIEW PANEL VernierLoupe`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes.
- Done: no

### 9. Merge by rule 16
Merge `origin/main`, run the dash's tests, its goldens twice, `dash_gates` and the workspace gate, post `READY FOR MERGE`, fast-forward `main`, post `MERGED VernierLoupe · <sha>`, then rule 17 for PR #55.
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no
