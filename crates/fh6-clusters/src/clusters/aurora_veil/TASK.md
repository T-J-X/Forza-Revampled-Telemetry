# AuroraVeil: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Board r2.1 passed R0, full and compact (Lead · Design, 09:19 UTC; `boards\r21_review_orch-reviewers\FINDINGS.md`). One change goes into the code: the bead over the gear stays dark until the limiter. At the shift it is a dark hole in the violet border, as in cruise, and the dark half of the flash goes there too. The bead reads `on_limiter`; the 60% on curtain, border and mountains reads `limiter_held` (pull request 183).
- Both plates are allowed. The land is grown in Rust (`tools/asset-forge/src/recipes/aurora_veil/terrain.rs`) and lit in Blender (`scene.rs` beside it); the recipe that makes the runtime plates is written and passes its tests on GitHub. Neither plate has been rendered yet.
- The design is proven to move and to be drawable with the kit's sprites (RESEARCH.md 9.3), and its colours have a rule for every brand (9.4; Lead · Design said yes on 2026-12-22).
- **Saved on 2026-12-22 at 11:33 UTC** on the order of Lead · Efficiency (weekly usage). The three waiting jobs (look test, release build, masters) were cancelled before their turn, so nothing of them ran. No seat or lock is held.
- **Next step, after the reset at 13:00 UTC, in this order:**
  1. Queue the look test in the local lane: `python look.py` renders two versions of the snow massif in Blender (settings in `look.json`), then six SDXL sky tests (`sky.py`). About 4 minutes. The scripts are in `D:\FH6\dashes\aurora_veil\plates\massif\src\save_1222\` as `.txt`; the land comes from `land_main.rs` with `z7 320107 1.85 0.9 0.80 0.5 320123 6.8 46 320137 2`.
  2. Judge both massifs at 1:1 beside reference 2 and tune `scene.rs`: at most 0.35 and a p95 of 0.20 per light key, at the shift too. Post it as P4.
  3. Choose the sky and set its prompt and seed in the recipe. Keep the picture as it was before the 4x upscaler beside the master: Asset check now compares the two (line A12). Read pull request 194 first; Asset check tells other dashes to remake their pictures after it.
  4. Build `asset-forge` in the build lane, then run `asset-forge -- --masters aurora_veil build --set aurora_veil` in the local lane.
  5. Answer FG1 to FG12, file both plates with Tools · Asset check, then ask Lead · Design for the look at 1:1.
- No code of the dash before both plates pass (the brief's rule).
- Pull request: #160 (draft).

## State on 2026-12-16

- Chat "Build AuroraVeil dash" open (orch-psychedelic's brief), branch `claude/dash-aurora-veil-fab968`.
- Board r2 drawn on Penpot (IDs in README.md), five states, P1 posted; waiting for Lead · Design's R0.
- Next: the R0 loop on the board; then the plates (ComfyUI airglow plate, Blender terrain/black-glass swatch) through gpu-lock and Tools · Asset check. No code until the board and its plates pass.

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
Post the introduction with `DASH AuroraVeil` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster AuroraVeil` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: yes, except the before render: it waits in the local GPU line behind the release build. Pull request #160.

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; read the unread leads (AFRL Handbook chapter 9, Fang et al. 2010, the 2024 curls paper); confirm or drop T10; re-check the Kelvin–Helmholtz numbers. Write the DGM15 pre-flight charts (the curtain across 4-cylinder, V8, V12 and EV rpm ranges, the 64-ray aliasing at 20.96 px pitch, the GPU budget), the five-golden notes and a sibling check against the seven other Psychedelic dashes.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources and charts, and its LIBRARY GAP lines have gone to the coordinator.
- Done: yes (2026-12-22). T10 confirmed from extracts, the curl numbers re-computed with a second method, the 2024 curls paper set aside (100 km waves), the pre-flight charts, the five goldens and the siblings written. Not read: the AFRL Handbook chapter 9 (the profile is the standard Chapman form and stays labelled MODEL).

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: which layer is the rank-4 figure (tips on palette roles, the glow body as the figure, recommended); emission colours or palette (`config.extra` `aurora_colour`, default emission without the red crown); the shift tip against the violet line; the heading tape only after check C; vertical rays at rest and arc normals only at the corona moment; the lean scale (12° at 1.2 g proposed); the `config.extra` keys (brightness, stars, horizon, keogram, ray count). Report the catalog row's colour route fix to the coordinator.
- Done when: each of RESEARCH.md section 9 items 1 to 8 has a recorded choice.
- Done: all but three (RESEARCH.md 9.1): the lean scale is tried on real data first, the catalog row's colour text and the `config.extra` keys are open.

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: `optics` (`cie_xyz`), `color`, `anim`, `shift`, `hero_gear`, `speed`, `label`, the `star_field_tile`, `mat::piano_black()`.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (RESEARCH.md 9.2).

### 5. Step 2: Penpot board
On page `07 · AuroraVeil`, draw the 3840 × 2160 board with the cockpit guide: the field arc, the 64-ray curtain with the Chapman profile (arc at the lower 10% point, tip at the upper 10% point), the strip, gear and speed, the faint sky, in the four states, plus the solar-wind lean, the shift closing and the Alfvén pulse and fold on an upshift as motion notes. Write the page and board IDs into README.md; add the `Geom` zone table to `mod.rs`. Export to `D:\FH6\dashes\aurora_veil\boards\`.
- Done when: the board has four states, the IDs are in README.md, and the exports are on D:.
- Done: yes (board r2.1, R0 passed on 2026-12-22). It replaces the list above: no 16-pod strip, no heading tape. The `Geom` table comes with the first code.

### 6. Steps 3 and 4: ComfyUI and Blender
Make the night sky (ComfyUI, 8% luminance or less) and the snow massif (Blender, three light groups) with `asset-forge -- --masters aurora_veil build --set aurora_veil` on the local GPU lane. Vet at 1:1 against reference 2; neither asset draws the figure. Each light key at 0.35 or less with a p95 of 0.20 or less, at the shift too. Rows in the folder `ASSETS.md`, masters in `D:\FH6\dashes\aurora_veil\masters\`. Then FG1 to FG12, Tools · Asset check and Lead · Design's look at 1:1.
- Done when: both plates are in `assets/clusters/aurora_veil/` with rows and masters, and both have passed.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first module: the plate and black glass behind a curtain computed from the model, gear, speed and strip roughed in. Render `02_mid_cruise`, post the first-build update, then run the DC review and post `DIRECTION CHECK AuroraVeil` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 8. Step 6: build
Finish the cluster: ray tips from the rpm fraction, 32 pairs from both ends inward; the Chapman glow body with the 0.74 s afterglow on fall; the emission colours by the ruling of item 3; shear and lift from felt G on fluidSlosh; brightness from boost (throttle without boost); Kelvin–Helmholtz curls from body slip above 3°; the fold drift from distance; the shift closing and the upshift fold; the keogram and horizon replacements of RESEARCH.md section 5.1. Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry, the idle is still, and the sequence shows the shift and upshift moments.
- Done: no

### 9. Step 7: verify
Write the maths tests (the row and RESEARCH.md section 4.2), test the extreme car specs (max rpm 0, idle near max, 12,000 rpm, diesel, EV), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure and the live bench against a scaffold baseline.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms and CPU share under 0.3 ms.
- Done: no

### 10. Steps 8 and 9: product page and handover
Generate `mockups/AuroraVeil/index.html`; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, the figure-layer and colour rulings, and why the colour-budget badge flags the dash.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 11. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED AuroraVeil` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
