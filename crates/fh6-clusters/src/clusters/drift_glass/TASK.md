# DriftGlass: task

The dash's own thread ("Build DriftGlass dash") owns this file from 2026-12-01 and keeps it current; each item has a "Done:" line that is yes or no. The v3 steps that stood here until 2026-12-22 are in git (`7cf339e0`).

## State on 2026-12-22

- Branch `claude/project-thread-jqvmgb`, draft PR #24. GitHub's checks are green on `e9f93235`.
- Board v8.3, "the car lights its own road", in four layouts: `BOARD.md`. v7 has Orchestrator · Motorsport's R0; v8.3's R0 was asked at 09:56 UTC (`reviewers\requests\20261222-0956_DriftGlass_board_v8.3_R0.md`).
- Code: `drift.rs` (slide, score) and `kerb.rs` (the learned kerb) are ready and tested. `mod.rs`, `geom.rs` and `hardware.rs` still draw the rejected v3 slab.
- Assets: the recipe is written and tested (`tools/asset-forge/src/recipes/drift_glass.rs`); no plate is rendered yet.

## What is left, in order

### 1. R0 on board v8.3
Answer every no on the board first, then ask again.
- Done when: both reviewers' rows say pass.
- Done: no

### 2. The logic, with tests
The rev light, smoke, motion and layout as pure types without a `Painter`, each tested at 60, 120 and 144 Hz (`SKILLS.md`, "Motion plan (v8)"). Use `Signals::limiter_held` once PR 183 is on `main`, and `FrameInput::limiter_style` once PR 177 is.
- Done when: GitHub's run is green with them.
- Done: no

### 3. The plates
Build `asset-forge` in the build lane, then `build --set drift_glass` in the local GPU lane: `lights`, `pictures`, then `car`, `brake`, `cabin`, `wheel`, `kerb`. Hold each beside a named real photo (A4, FG1 to FG12). Then Tools · Asset check (A1 to A11) and Lead · Design's look at 1:1.
- Done when: the verdict rows say PASS.
- Done: no

### 4. The drawing, four layouts
Rebuild `mod.rs` on the board's geometry and light gains: cockpit, hood, chase, compact. The kerb is labelled MODEL. Remove the v3 modules and runtime files in the same commit.
- Done when: `dash_gates` passes and the renders of the board's states match it.
- Done: no

### 5. Verify
Goldens on WSL lavapipe twice, byte-identical; the flash audit over a limiter hold; GPU under 0.5 ms a view; the live bench (tell TJX first); an EV and a low-rpm and a high-rpm car.
- Done when: the real output of each is in `HANDOVER.md`.
- Done: no

### 6. Handover, panel, merge
`HANDOVER.md` with the closing review, then READY FOR GATE to Orchestrator · Motorsport with the render folder, the six-lead panel and its checker, then rule 16.
- Done when: `MERGED DriftGlass` is posted.
- Done: no

## Carried into code (Orchestrator · Motorsport re-checks each by name)

1. The rev light in the chase view reaches at least 4.5:1 at the glance (R5).
2. Hood in daylight: a backing, and black keylines on figures of 40 px and up; render hood 04 over a light bonnet `#B9BDC2` (R2).
3. Prove the build-up and the steady shift in the hood sequence (RL4, RL11; R5).
4. The default chase anchor (1920, 1900) covers the game car's rear: the board stands at (3080, 1800) (R3).
5. The flash audit on the limiter strobe decides RL13 (R5).

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
