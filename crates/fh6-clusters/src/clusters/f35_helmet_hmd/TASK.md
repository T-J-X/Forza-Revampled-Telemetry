# F35HelmetHmd: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: `RESEARCH.md` written by pre-research on 2026-11-28.
- Board: none. Assets: none on `main`, and no pre-build kit; D: holds an unledgered `hmd_stroke_glow_master.png`.
- Code: scaffold only. Goldens: eight of the scaffold frame (cockpit and hood).
- Thread, branch, pull request: none.

## State on 2026-12-16 (build chat)

- Board r3 passed orch-reviewers' re-gate (2026-12-09); the build chat re-checked SHIFT and hood G: yes (`RESEARCH.md` 11.9).
- TJX, 2026-12-16 (through the Project Lead): viewing distance "About 1 m"; green "Real yellow-green" (`#66FF4D` default, configurable). Size check at 1 m: type passes as drawn, strokes go from 4 to 3 px on board r4 (`RESEARCH.md` 11.10).
- Bespoke assets: ComfyUI night cloud-deck tile (rounds 1 and 2 rejected on the chat's own 1:1 vet, round 3 queued) and the Blender perspective deck band; board r4 adds the band and the 3 px strokes before R0.
- Draft pull request: #166.

## State on 2026-12-22 (build chat)

- Cloud deck round 4 (Asset check BACK on `_f`: A11 seam, then A4 form): new computed layout matched to NASA's MODIS photo, no seam pass (`RESEARCH.md` 11.11). Four SDXL candidates `_g` to `_j` in the recipe.
- Builds and tests run on GitHub (`D:\FH6\orchestrators\BUILDS-ON-GITHUB.md`): push, then `gh-check.sh`; the fetched `asset-forge.exe` is in `C:\fh6-targets\f35_helmet_hmd\gh\`.
- In the 3070 line since 09:31 UTC: one hold that makes the four tiles (4x upscale, masters to `D:\FH6\dashes\f35_helmet_hmd\masters\comfyui\`), four more SDXL look variants (`review\look_r4\`) and a small sweep of the volume deck. It rewrites the shared ledgers: put them back with `git checkout`.
- Next step: vet the candidates at 1:1, at 2 x 2 and beside the photo; file the best in `D:\FH6\orchestrators\asset-check\INBOX.md` with the 2 x 2 sheet; mark the two open mailbox rows done; set `PASSED_TILE` after its PASS.
- Then render the band (`--only deck_band`; `BAND_BPY` is the volume deck now), judge it against the two aircraft photos (`RESEARCH.md` 11.12) and file it too.
- Board r4: the plan is `RESEARCH.md` 11.13 (one 18 px per degree scale, the rev line that closes the gear's box, the picture behind the page's lower half). Previewed in `mockups/F35HelmetHmd/r4/` (not in git), then drawn in Penpot. Then P1 and P2 posts and R0 straight with Lead · Design, with a mail row to orch-sci-fi. Then code.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH F35HelmetHmd` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster F35HelmetHmd` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: no

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; grab frames from references 3 to 5 and confirm boxes over tapes, the heading scale's place and the flight-path marker's form; find an archive copy of the Avionics article (R6); retry the unreachable sources for MIL-STD-1787 line widths and character heights. Add the five-golden notes, the feature inventory as a recreation (each feature matched or listed as a change), a sibling check against `WindshieldHud` and `TeslaAdas`, and DGM10 sources.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources, and its LIBRARY GAP lines have gone to the coordinator.
- Done: no

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: D1 boxes before tapes (boxed speed left, boxed rpm right; any tape optional and shy); D2 heading below the attitude window; D3 the flight-path marker caged at about ±20° with a dashed ghost, never a flash; D5 honest rung labels under ×4; D6 B612 Mono in the `aviation` role; D8 the `config.extra` keys (stroke colour, weight, halo, ladder exaggeration, shy layers); and how the asset rule applies to a stroke display (item 9).
- Done when: each of RESEARCH.md section 9 items D1 to D8 and 9 has a recorded choice.
- Done: no

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: kit shapes and text, `anim`, `Hysteresis`, `hero_gear`, `speed`, `shift`, `label`, the `horizon_haze` band; check the provenance of the `hmd_stroke_glow` master on D:.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11 (KPR1 to KPR5))

### 5. Step 2: Penpot board
On page `07 · F35HelmetHmd`, draw both views at 3840 × 2160 with their guides: the lock line of twelve 52 × 6 px dashes, the gear in four corner brackets, the boxes, the attitude window with ±2 rungs, boresight and flight-path marker, in four states per view, plus the bracket snap and the drift leash as motion notes. Check the hood's 760 × 150 window holds ±1 rung and that five-digit rpm fits its box. Write the page and board IDs into README.md; add the `Geom` tables (cockpit and hood) to `mod.rs`. Export to `D:\FH6\dashes\f35_helmet_hmd\boards\`.
- Done when: the board has four states per view, the IDs are in README.md, and the exports are on D:.
- Done: no

### 6. Steps 3 and 4: ComfyUI and Blender
Make the bespoke assets chosen in item 3 through asset-forge on the cloud lane: RESEARCH.md offers the night cloud-deck band (ComfyUI) and the visor inner-surface reflection plate (Blender), plus the computed stroke glow profile. Vet at 1:1, give each a row in the folder `ASSETS.md`, and put the masters in `D:\FH6\dashes\f35_helmet_hmd\masters\`.
- Done when: one bespoke ComfyUI and one bespoke Blender asset are in `assets/clusters/f35_helmet_hmd/` with rows and masters.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first module: the strokes and boxes over the bespoke assets with live data roughed in. Render `02_mid_cruise` in both views, post the first-build update, then run the DC review and post `DIRECTION CHECK F35HelmetHmd` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 8. Step 6: build
Finish the cluster: per-gear lock-line thresholds, the bracket snap and steady `SHIFT`, the strobe on the lock line and top bar only, the flight-path marker from local velocity with its cage and ghost, the ladder from pitch and roll after check C (fallbacks: level and fixed), the G line with its max-G latch, the replacements of RESEARCH.md section 5 (steering diamond, conformal horizon, car AoA, lap line, `FUEL` and `LIMIT` cues). Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry in both views and the sequence shows the shift and gear-change moments.
- Done: no

### 9. Step 7: verify
Write the mapping tests (RESEARCH.md section 5), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure in both views, the cockpit to hood memory check and the live bench against a scaffold baseline.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms in both views and CPU share under 0.3 ms.
- Done: no

### 10. Steps 8 and 9: product page and handover
Generate `mockups/F35HelmetHmd/index.html`; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, departures and the fields that wait for check C.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 11. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED F35HelmetHmd` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
