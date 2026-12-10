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
- Done: no (fix round 2 and 2026-12-08: the field drawn sharp over the glass at the imaged positions, one steady 1.5 px ring, no fold lobes, the rail runs on past the limiter, the kit leak fixed on main, the magnified ticks stop short of the micro print; 3x tiles of all four states in `review\thread\final_2026-12-08\loupe_x3_sheet.png`. R 68 is the most the stack allows (F17). Waiting: a fresh cold read, at the panel)

### 2. Speed without a panel
The bar magnifier reads as a mitred picture frame with a 2 px outline (audit, orchestrator). Redesign it on the board as clear glass whose only edge is refraction, then code.
- Done when: a 1:1 tile of the speed shows no mitred facets and no painted outline, and the `glance` ratio for speed stays at or above 4.5:1.
- Done: yes (a flat-top glass bar, no facets or painted outline at 1:1 in the final render; speed 8.5–11.4:1 at the blur gate in every state of both views)

### 3. One rounding rule for the reading
At the limiter the loupe reads "87" while the readout says 8680 (orchestrator, item 6). Pick one rule for both.
- Done when: a unit test feeds the same rpm to both and they agree at every 10 rpm from idle to max.
- Done: yes (`reading_label` from the readout's rounding; test `the_loupe_and_the_readout_read_one_value` at every 10 rpm from 800 to 8,700, `c5c23e95`)

### 4. Closing-audit noes
Fix or report each: plate seam at u = 0.5 (`KPR8`, and correct the vetting line); the G-lens slip ring dashed and lost in the colour-blind views (`AHP12`, `DGM8`; draw it at at most 0.8 R ÷ m or outside the glass); pod bloom past the envelope (`OOP2`); the static key glint at 0.367 (`OOP5`); hood parts with no backing over a white bonnet (`OOP6`); labels under the blur gate (`DGM2`, reported as a limit of the static cap); uneven strobe phases (`DGM6`); the ghost 8 reading as a digit; rust R1–R7; the orphaned evidence paths in the handover.
- Done when: each item has a line in the handover with what was done, and the uncommitted fixes are committed.
- Done: yes (each audit no has its line in the handover, `## Review findings` and fix round 2: fixed, or reported with the reason: KPR8 seam F39, OOP5 static glint F28, DGM2 labels F15; committed)

### 5. Fill the binnacle
The audit found most of the binnacle empty and the concept dashes sharing one skeleton (a gear lens, plain speed, small beads, a wordmark). Use the board to give the glass more of the space, from the research's own ideas, so the dash cannot be mistaken for `VisionPetals`, `FaradayMandala` or `KineticLiquidMetal` at thumbnail size.
- Done when: a `visual-review sheet` of the 02 render beside every finished Liquid Glass and Abstract dash reads as this dash alone, and the board shows the change first.
- Done: no (the lower row keeps the pilot's arrangement; growing the loupe past R 68 needs a new arrangement with the gear lens off the centre line, a direction change for a new board and check: F17, logged in RESEARCH section 13; the sheet beside the sibling dashes not made)

### 6. Kit refraction leak
The fragment under the loupe and by the gear lens is the kit's; merge `main` when the kit fix lands, then re-render.
- Done when: the kit fix is on `main`, merged into the branch, and the 3× tiles show no fragment outside any outline.
- Done: yes (the kit fix `0eaa43c1` on main, merged at `e516c394`; the 3x loupe tiles and `stretch` show no fragment outside any outline)

### 7. Re-render, measure, goldens, bench
Render both views on the RTX card under `gpu.lock`; re-run `glance`, `flash --frames 30-41`, `static`, `stretch`, `cvd`; write the goldens on lavapipe in WSL and check them twice; run the live bench against a scaffold dash and once parked and dimmed.
- Done when: GPU p99 under 0.5 ms in every state of both views and when dimmed, only the pods flash, static parts at or under 0.20, goldens pass twice byte-identical, the dash adds at most 0.3 ms CPU p50.
- Done: yes (2026-12-08: GPU worst 0.398 ms, sequence p99 0.399 ms; only the pods strobe; static structure p95 0.190 with the fixed lenses' rims reported (F28); goldens written, checked twice and byte-identical on rewrite on WSL lavapipe; the dash adds 0.126 to 0.149 ms CPU p50 active and 0.132 ms parked and dimmed. GPU when dimmed is not measured on its own: the live bench reports CPU, and the parked dash presents once per packet)

### 8. Closing checklist and the panel
Write the closing checklist into `HANDOVER.md` line by line, then run the six-lead panel (design director with the 3A hat) and the checker on the final build; write `## Review panel` and post `REVIEW PANEL VernierLoupe`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes.
- Done: no (the closing checklist and the visual review are written in `HANDOVER.md`; the panel waits for the usage hold to end, 2026-12-09 13:00 UTC)

### 9. Merge by rule 16
Merge `origin/main`, run the dash's tests, its goldens twice, `dash_gates` and the workspace gate, post `READY FOR MERGE`, fast-forward `main`, post `MERGED VernierLoupe · <sha>`, then rule 17 for PR #55.
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 10. v2 redesign (coordinator option 1, 2026-12-08)
The loupe becomes the hero (Penpot "… · v2 final" boards, README; orch-reviewers v2–v4 and the Penpot spot check, `D:\FH6\dashes\vernier_loupe\boards\v*_drafts\review_orch-reviewers\` and `v5_final\review_orch-reviewers\`).
- (a) The loupe refracts a kit detail plane (`Painter::detail_plane`, `Refraction::Detail`): an opt-in kit addition; the other optical-glass dashes' goldens stay byte-identical on WSL lavapipe.
- (b) The glass bodies are true black: a dash-local studio override, the family `studio_glass` and LiquidGlass goldens unchanged.
- The loupe is the only round lens. One magnified 4-digit rpm reading is centred in it and never clipped at ×3.13 (both views). The speed is a straight slider window, and the gear a cut-corner prism at x ±340 (hood ±390).
- The spot check is to be fixed in code: the MPH label reaches 2.5:1 at glance (about #7B7B7B, luminance 0.198, or 15% larger). The mph tape's majors (every 10 mph) are taller or brighter, up to 0.20, so the tape reaches 2.5:1. Scale ticks count as static print.
- The cruise shift mark is gone; the beads and rod carry the limiter, and the ring hue is a secondary cue only.
- Done when: the re-render passes visual-review (static under 0.2 except the live digits, glance contrast), the goldens are rewritten, and the full panel has run again with every confirmed finding fixed.
- Progress 2026-12-08: (a) kit detail plane `f143dd0f`; v2 code and the kit's `Outline::Chamfer` `6e763b91`; main merged `5eb79e0b`; (b) the dash's own studio recipe without the horizon band's base, plate and environment rebuilt on the local card, prism facets 32°, the loupe in its own glass layer, the field traced through the lens so nothing folds at ×3.13 `f42e0182`. Render: prism facets 0.002–0.017, loupe body median 0.002, GPU sequence p50 0.337 ms, p99 0.465 ms. Spot check: the unit at 0.40 of the speed cap (was 0.35) at the static cap, the tape's 10 mph majors at the static cap, the index at 0.12.
- Done: no

## Stopped 2026-12-09 ~10:10 UTC (Project Lead's STOP; merge target paused until RESUME)

Where it stands on the branch (everything pushed):
- v2 plus the spot-check fix (`2f61df35`): MPH 2.6-2.8:1 at a glance (yes); mph majors 5 x 22 px at the static cap, 1.2-1.5:1 at a glance (reported). Render `D:\FH6\dashes\vernier_loupe\renders\2026-12-09_v2_final\`, GPU worst 0.469 ms, sequence p99 0.467 ms.
- Goldens of `2f61df35` on WSL lavapipe committed (`e48ac39e`): 75/75 twice, byte-identical on rewrite.
- HANDOVER: "Final build, v2" and "Visual review, v2" written (`d51ce6f8`); the v2 closing checklist and the panel are not written.
- Open, in order, at RESUME:
  1. The Project Lead's ruling on the rev limiter (blocker sent 2026-12-09): the 13 pods break TJX's 2026-12-09 rule (no separate row of dots or pods; none where the reference has none). Either build it into the dash's own form (Penpot board first, then code, re-render, goldens) or a written exemption quoted in the handover.
  2. The live bench again on a quiet PC (the 09:25-09:49 runs gave +0.153 and +0.332 ms on a loaded PC; the binaries are built on `C:\fh6-targets\vernier_loupe`).
  3. The v2 closing checklist in HANDOVER, then one line to orch-liquid-glass (it runs R1-R12 and the six-lead panel, BRIEFING Update 15).
  4. Rule 16 merge, rule 17, `MERGED VernierLoupe · <sha>` to the Project Lead.
- Nothing held: no gpu-lock lane, no queued job, no timer. The local Vulkan switch for the goldens is undone (Cargo.toml, Cargo.lock and fh6-gpu's context.rs match the branch).

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".

## Next (2026-12-10)
1. Workspace gate on `e7d110b3` plus the handover commit; push.
2. READY FOR GATE to orch-liquid-glass (R1-R12 and the six-lead panel run there).
3. Fix or report panel findings (any visible fix goes to the Penpot board first); rename the checklist to "Closing review" and add the "Review panel" section.
4. Live bench on a quiet PC (checklist line 6).
5. Rule 16 merge by 2026-12-10 18:00 UTC, then rule 17; `MERGED VernierLoupe` to the Project Lead.
