# LorenzButterfly: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: `RESEARCH.md` written by pre-research on 2026-11-28.
- Board: none. Assets: the pre-build kit (`pad_rim_powder_coat`); no bespoke asset.
- Code: scaffold only. Goldens: eight of the scaffold frame (cockpit and hood). `spec.md` lags the catalog brief.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH LorenzButterfly` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster LorenzButterfly` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: no

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; confirm the "to confirm" image URLs and fetch the references to `D:\FH6\dashes\lorenz_butterfly\references\`; re-run the integrations. Write the DGM15 pre-flight charts (per-car rpm ranges for 4-cylinder, V8, V12 and EV mapped to ρ; trail chord and aliasing; steps per frame and the GPU budget), the five-golden notes and the sibling check against `HarmonographDrive`, `GoldenAngle` and `HopfFibration`.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources and charts, and its LIBRARY GAP lines have gone to the coordinator.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: the clock and the release (G2, release kick plus a faster shift-window clock, recommended; or G3, the honest distance clock) and report the maths row and Signature line changes G2 needs; the scale fix (cockpit 29 px per unit or an edge fade; hood 36 px per unit or a 7.5° turn limit); one shift rpm from `Signals` or a learned per-gear table; one point integrated and the other mirrored; `distance_traveled` as the clock only if free roam advances it; wing hues by sense of rotation; the `config.extra` keys (trail width, trail length, turn per g).
- Done when: each of RESEARCH.md section 9 items 1 to 8 has a recorded choice.
- Done: no

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: the kit, `jewel_lamp_28_off/on`, `ribbon`, `anim`, `pool`, `shift`, `hero_gear`, `speed`, `label`, the fonts.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)

### 5. Step 2: Penpot board
On page `07 · LorenzButterfly`, draw both views at 3840 × 2160 with their guides: the ticked parabola with its numeral column, the two eyes, the trails, the true-black gear and speed pads, the ten lamps, at ρ = 0.5, 10, 20 and 28 and in the four review states, plus lift-off and the catch as motion notes. Check both envelopes with the chosen scale. Write the page and board IDs into README.md; add the `Geom` tables to `mod.rs`. Export to `D:\FH6\dashes\lorenz_butterfly\boards\`.
- Done when: the board shows the four ρ values and four states per view, the IDs are in README.md, and the exports are on D:.
- Done: no

### 6. Steps 3 and 4: ComfyUI and Blender
Make the soft-grain plate for the pads' faces (ComfyUI) and the gear pad's rim bevel (Blender, powder coat over true black, rest and two G-swing keys) through asset-forge on the cloud lane, and compute the eye glow sprite. Vet at 1:1; none of them draws the figure. Rows in the folder `ASSETS.md`, masters in `D:\FH6\dashes\lorenz_butterfly\masters\`.
- Done when: both bespoke assets are in `assets/clusters/lorenz_butterfly/` with rows and masters.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first module: the rendered pads, the eyes and parabola from the closed form, the trails from the integration, gear, speed and lamps roughed in. Render `02_mid_cruise` in both views and the ρ = 10 and ρ = 20 frames, post the first-build update, then run the DC review and post `DIRECTION CHECK LorenzButterfly` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 8. Step 6: build
Finish the cluster: ρ from rpm and the shift rpm, the fixed-step RK4 with a remainder accumulator and a 64-step cap, the mirrored point, the catch and (if chosen) the release, the start-up seed 0.5 units from each eye when ρ first exceeds 1.5, the NaN reset, the trails with Hermite segments drawn far to near under the pads, the view turn from lateral G, the brightness from throttle capped at 30% of the gear, the lamps and the limiter. Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry, cruise settles to two still lights, and the sequence shows the butterfly and the catch.
- Done: no

### 9. Step 7: verify
Write the maths tests (the row and RESEARCH.md sections 4.1 to 4.3), test the extreme car specs, run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure in both views, the view-switch memory check and the live bench against a scaffold baseline.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms in both views and CPU share under 0.3 ms.
- Done: no

### 10. Steps 8 and 9: product page and handover
Generate `mockups/LorenzButterfly/index.html`; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, the clock choice, the scale fix and why the colour-budget badge flags the dash.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 11. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED LorenzButterfly` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
