# SimInputTrace: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; benchmark images on D:.
- Board: none. Assets: the pre-build kit (carrier swatch, LED sprites, matte grain); no bespoke asset.
- Code: scaffold only. Goldens: eight of the scaffold frame (cockpit and hood).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH SimInputTrace` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster SimInputTrace` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: no

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; capture references 7 to 10; compare RaceLab's overlay with irdashies from owner captures and record which one the review measures. Add the five-golden notes, the sibling check against `SimPitWall`, `RackFocus` and `BoschDdu`, and DGM10 sources.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources, and its LIBRARY GAP lines have gone to the coordinator.
- Done: no

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: the 64 Hz time base and the catalog and `spec.md` wording to fix (item 1); the hood window (1024 bins at 125 px/s recommended, item 2); the hood LED row and whether gear (cap 150 at least) and speed fit beside the 1500 px window (item 3); trace roles `go`, `warning`, `primary`, `secondary` with the brake area at rank 4 (item 4); straight segments, no spline (item 5); LED banding, for example 6 / 6 / 4 (item 6); a still idle (item 7); `LOCK` and `SPIN` from slip ratio after check C (item 8); the previous-lap ghost and AI-brake ticks (item 9).
- Done when: each of RESEARCH.md section 9 items 1 to 11 has a recorded choice.
- Done: no

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: the kit, `PathRibbon`, `race`, `shift`, `tach`, `hero_gear`, `speed`, `label`, the blue-noise tile, the hero library's anodised and LED-cap parts.
- Done when: the inventory is in RESEARCH.md.
- Done: no

### 5. Step 1: measure the trace cost
Before anything else is built (brief), draw three traces of 512 bins as `PathRibbon` height fields and in chunks of 8 segments in a test frame and record the GPU time of each in RESEARCH.md.
- Done when: RESEARCH.md holds both measurements and the chosen method.
- Done: no

### 6. Step 2: Penpot board
On page `07 · SimInputTrace`, draw both views at 3840 × 2160 with their guides on a strict grid: the 16-LED row in its carrier, the rev bar, gear and speed, the trace window with throttle line, brake area and steering line, live bars and steering tick at its right edge, labels and the 1 s grid, in four states per view, plus the shift mark, `COAST` gap bracket and limiter hatch as motion notes. Write the page and board IDs into README.md; add the `Geom` tables to `mod.rs`. Export to `D:\FH6\dashes\sim_input_trace\boards\`.
- Done when: the board has four states per view, the IDs are in README.md, and the exports are on D:.
- Done: no

### 7. Steps 3 and 4: ComfyUI and Blender
Make the etched anti-glare cover glass macro (ComfyUI, raw material words) and the anodised frame-edge profile strip and LED carrier (Blender, three light azimuths) through asset-forge on the cloud lane; vet the kit and the new assets at 1:1. Rows in the folder `ASSETS.md`, masters in `D:\FH6\dashes\sim_input_trace\masters\`.
- Done when: both bespoke assets are in `assets/clusters/sim_input_trace/` with rows and masters.
- Done: no

### 8. Step 5: first build and direction check
Replace the scaffold with a first module: the rendered carrier and LEDs, the window's frame edge, the traces roughed in from the bins. Render `02_mid_cruise` in both views, post the first-build update, then run the DC review and post `DIRECTION CHECK SimInputTrace` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 9. Step 6: build
Finish the cluster: the 64 Hz bins in fixed rings from `FrameInput.t`, the three traces and the optional G trace, the sub-pixel scroll, shift marks with up or down notches, the limiter hatch, `COAST` and the coast-gap bracket, the break mark after a stale stream, the LED fill and strobe, the replacements of RESEARCH.md section 5 once their fields pass check C. Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry in both views and the sequence shows the shift mark and the strobe.
- Done: no

### 10. Step 7: verify
Write the time-base tests (RESEARCH.md section 4), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure in both views, the view-switch memory check and the live bench against a scaffold baseline.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms in both views and CPU share under 0.3 ms.
- Done: no

### 11. Steps 8 and 9: product page and handover
Generate `mockups/SimInputTrace/index.html`; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, departures and the fields that wait for check C.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 12. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED SimInputTrace` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
