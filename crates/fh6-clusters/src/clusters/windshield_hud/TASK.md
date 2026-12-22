# WindshieldHud: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## Where it stands, 2026-12-22 11:40 UTC (paused until 13:00 UTC for the usage reset)

- Branch `claude/windshield-hud`, draft PR 172. It holds `claude/raised-placement` (PR 192, mine), which merges first, on the coordinator's ring. PR 176 (trail and keyline) goes in with the first push.
- Passed: board R4.3, both views (R0, Lead · Design, 09:32 UTC). Smoked glass, black from 55 % at the crown to 84 % at the bottom, both views, and no compact layout (Lead · Design, 11:22 UTC). With the smoke the black patches go, and so do the black outlines of the gear, the speed, MPH and PREDICTED; the tape may keep its own.
- Code, logic only: `ahead.rs` (camera now board R4.3), `tape.rs` (follows `LimiterStyle`), and new, **never compiled or tested yet**, `behind.rs` (the road driven, with the brake on it) and `depth.rs` (the slip of the planes, the light).
- Glass plates: not passed. Look test 5 waits in the local card queue and needs nobody: both panes with the bottom light at 0.35, each with the ground edge 0.013 m and 0.026 m thick.

Next, in this order:

1. `cargo fmt --all -- --check`, merge `origin/main`, push without `[skip ci]`, and get `behind.rs` and `depth.rs` green on GitHub.
2. Read the new `AGENTS.md`, `SKILLS.md` and `TASK.md` of this folder (on `main`, or in the worktree `project-folder-org-7c7149`) before the next render.
3. Read look test 5: peak at most 0.35 and p95 at most 0.20 on every key, the bottom edge at 0.03 to 0.06. Pick the thickness beside photo 09 at 3x (the real ground edge is a band of 2.7 % of the glass width) and set `THICK` and `sill` in the recipe (today 0.013 and 1.0).
4. Render the final keys, then Asset check, then Lead · Design at 1:1. No drawing code before that.
5. Measure the gear (7:1) and the speed (4.5:1) again over plain white without outlines; put the smoke in the sixteen Penpot boards and take the patches and outlines out; show it once over the GT-R at 1:1 with the next post.
6. `RESEARCH.md` and `README.md` from `claude/orch-apple-vision-54779c`, with the decisions of item 3, the housing section and the in-car finding.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: `RESEARCH.md` written by pre-research on 2026-11-28.
- Board: none. Assets: none, and no pre-build kit.
- Code: scaffold only. Goldens: four of the scaffold frame.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH WindshieldHud` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster WindshieldHud` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: no

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source, open the leads it could not read, and watch the Mercedes, VW and Audi videos for start-up, stop and approach behaviour. Add the five-golden notes, a sibling check against `F35HelmetHmd`, `ArNavWayfinder`, `Lightpainter` and `TeslaAdas`, and DGM10 sources for the contrast and ghosting figures.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources, and its LIBRARY GAP and code-gap lines have gone to the coordinator.
- Done: no

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: the pad contrast (a 150 cap with a tight halo up to about 230 behind gear and speed, or a gate over named backdrops); two planes (near band at 3 m, far plane at 10 m) or the brief's single stack; colours (palette primary for strokes; accent, caution, warning only for the stop bar and kerb edge; red only past 1.0 g); distance units; the dashed lookahead (solid to 1.5 s, dashed and fading to 3 s); window 8 : 3 or 2 : 1; the optional ghost; the AI brake difference only after check C.
- Done when: each of RESEARCH.md section 9 items 1 to 9 has a recorded choice.
- Done: no

### 4. Step 1: name the bespoke assets
The brief is procedural only and RESEARCH.md proposes no bespoke asset. Name one ComfyUI and one Blender asset that the HUD visibly uses (the review backdrop set is a review aid, not a shipped asset) and record why each serves a stroke display.
- Done when: RESEARCH.md names both assets and their use in the dash.
- Done: no

### 5. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: `perspective`, `pool`, the scrim feather, `common::adas_road`, `trail`, the blue-noise tile, `hero_gear`, `speed`, `shift`.
- Done when: the inventory is in RESEARCH.md.
- Done: no

### 6. Step 2: Penpot board
On page `07 · WindshieldHud`, draw the 3840 × 2160 board with the raised-HUD guide at (1920, 1595): crown of 21 staves on its 16 px sag arc, horizon and rpm core, gear reticle, speed, ribbon with trail, stepped zones, stop bar and ego chevron, the pad, in the four states, plus the crown-closing and drift moments as motion notes. Show the pad over a bright sky and a night street. Check nothing falls below y +230. Write the page and board IDs into README.md; add the `Geom` zone table to `mod.rs`. Export to `D:\FH6\dashes\windshield_hud\boards\`.
- Done when: the board has four states, the IDs are in README.md, and the exports are on D:.
- Done: no

### 7. Steps 3 and 4: ComfyUI and Blender
Make the backdrop set (FH6 capture on the PC, ComfyUI stand-ins otherwise) and the two bespoke assets of item 4 through asset-forge on the cloud lane. Vet at 1:1, give each a row in the folder `ASSETS.md`, and put the masters in `D:\FH6\dashes\windshield_hud\masters\`.
- Done when: both bespoke assets are in `assets/clusters/windshield_hud/` with rows and masters, and the backdrop set exists for review.
- Done: no

### 8. Shared code request
Ask the coordinator for the raised view in `Layout` (or confirm the dash offsets itself) and for a brake byte per trail node with an allocation-free read in `fh6_core::trail`.
- Done when: the coordinator's answer is recorded in the handover draft and the dash uses the result.
- Done: no

### 9. Step 5: first build and direction check
Replace the scaffold with a first module: strokes, pad, ribbon and live data roughed in on top of the bespoke assets. Render `02_mid_cruise`, post the first-build update, then run the DC review over the backdrop set and post `DIRECTION CHECK WindshieldHud` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 10. Step 6: build
Finish the cluster: per-gear stave thresholds with 100 rpm hysteresis, the horizon core, the reticle snap, the ribbon with trail and κ arc, stepped brake zones, the stop bar at v² ÷ 2a, the β arrow above 5 m/s, parallax on the near plane only, the replacements of RESEARCH.md section 5. Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry and the sequence shows the crown closing and the gear change.
- Done: no

### 11. Step 7: verify
Write the model tests (RESEARCH.md section 4), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure and the live bench against a scaffold baseline. Check the glance gate over the backdrop set and the 8% lit-area cap.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms and CPU share under 0.3 ms.
- Done: no

### 12. Steps 8 and 9: product page and handover
Generate `mockups/WindshieldHud/index.html`; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, departures and the fields that wait for check C.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 13. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED WindshieldHud` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
