# AmgMbuxTrackPace: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-16

- Step 2 (Penpot board): board v3 made and posted, R0 requested from orch-supercar (09:30). R0 came back HOLD (2) at 11:33 (stage-3 band 4.2:1; hood timers touching). Board v3.1 fixes both: stage 3 is 6.3/7.2:1, the build-up rises, and the timers have 65 px clear. P2 is posted, and R0 was re-filed at 11:24. Waiting for R0 on v3.1, then Lead · Design. The v3.1 Penpot import is queued on the penpot lane, which is at its cap.
- Next: plates (Blender dome lens and ring, glass wing rims; ComfyUI floor halftone glass face, map dark glass) on the 3070 through gpu-lock, then Tools · Asset check.
- Blockers: none. RL17 NOT ASSESSED (no top-gear / EV flag on Signals).

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; no frame of the real gen-2 TRACK PACE cluster yet.
- Board: none. Assets: none, and no pre-build kit (it waits for the frames).
- Code: scaffold only. Goldens: eight of the scaffold frame (cockpit and hood).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH AmgMbuxTrackPace` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster AmgMbuxTrackPace` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: no

### 2. Step 1: read the shared AMG notes
Read "Shared AMG MBUX notes" in `amg_mbux_superscreen/RESEARCH.md` and its handover, and the Supersport note on its branch, before searching.
- Done when: RESEARCH.md says which shared rules it follows and where it departs.
- Done: no

### 3. Step 1: grab the frames
Grab F1 to F11 (RESEARCH.md section 2.1) and save them to `D:\FH6\dashes\amg_mbux_track_pace\references\` with their sources. From them, measure the three parts' boxes, the G-meter form and its red maxima, the lap, delta and sector layout, the map's style and orientation, whether a rev band or speed figure is shown, the upshift bar in manual, the typeface and the colourway.
- Done when: the feature inventory in RESEARCH.md is filled from frames, each feature with its frame.
- Done: no

### 4. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: font (Barlow Semi Condensed per the shared notes, against F1); gear size; whether the rev band stays (only if F1 or F6 shows it); colourway (DESIGN_BAR §2 makes red this dash's default accent; RESEARCH.md deliberate change 4 limits red to where the real menu uses it: reconcile the two and keep DESIGN_BAR); map heading-up or north-up; sectors (three equal thirds recommended); a manual "mark start" key for free roam; the line and brake coach bars only if check C shows data. Add the five-golden notes, the sibling check against the four other AMG dashes and DGM10 sources.
- Done when: each of RESEARCH.md section 9 items 1 to 9 has a recorded choice and the colour conflict is resolved in favour of DESIGN_BAR.
- Done: no

### 5. Step 1: verify the undecoded fields
Check world position (Y-up), the lap fields, `distance_traveled` and the coach fields in the real game (check C), or plan their fallbacks: the self-closing trail lap, ∫ speed dt.
- Done when: the handover draft says which fields were verified and which run on fallbacks.
- Done: no

### 6. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: `gball`, `hero_gear`, `speed`, `shift`, `signed_bar`, `label`, `housing.rs`, `scrim::Wash`, `Hysteresis`, `antiglare_matte_grain`. Send the wash hook request to the coordinator.
- Done when: the inventory is in RESEARCH.md and the hook request is sent.
- Done: no

### 7. Step 2: Penpot board
On page `07 · AmgMbuxTrackPace`, draw both views at 3840 × 2160 with their guides: the G-meter, the centre part (gear, `M`, speed, upshift bar), the telemetry part (map, lap, last, best, delta), detached on OLED black under the red default palette, in four states per view, plus the delta swing ahead and behind and the `TRAIL` state as motion notes. Put at least one replacement per dropped part on the board. Check the envelopes (AHP11). Write the page and board IDs into README.md; add the `Geom` tables to `mod.rs`. Export to `D:\FH6\dashes\amg_mbux_track_pace\boards\`.
- Done when: the board has four states per view, the IDs are in README.md, and the exports are on D:.
- Done: no

### 8. Steps 3 and 4: ComfyUI and Blender
Make the dark panel material (ComfyUI, or computed halftone if F1 shows one) and the G-meter ring and lens (Blender, three light azimuths) through asset-forge on the cloud lane. Vet at 1:1, give each a row in the folder `ASSETS.md`, and put the masters in `D:\FH6\dashes\amg_mbux_track_pace\masters\`.
- Done when: both bespoke assets are in `assets/clusters/amg_mbux_track_pace/` with rows and masters.
- Done: no

### 9. Step 5: first build and direction check
Replace the scaffold with a first module: the G-meter part over its Blender render, the centre part and the telemetry part, live data roughed in. Render `02_mid_cruise` in both views, post the first-build update, then run the DC review and post `DIRECTION CHECK AmgMbuxTrackPace` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 10. Step 6: build
Finish the cluster: the G dot and held maxima, the drag timers (verified fields, ship first), the lap timer (game fields when non-zero, self-closing trail otherwise, `TRAIL` until a lap closes), the projection delta, the map decimated at lap close, the ghost dot, the delta swing, the wash lean, the hood delta bar, the replacements of RESEARCH.md section 5. Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry and the free-roam fallback shows no dead box.
- Done: no

### 11. Step 7: verify
Write the timing tests (RESEARCH.md section 4), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure in both views, the view-switch memory check and the live bench against a scaffold baseline.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms in both views and CPU share under 0.3 ms.
- Done: no

### 12. Steps 8 and 9: product page and handover
Generate `mockups/AmgMbuxTrackPace/index.html` under the default red palette; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, each drop with its replacement, and the check C status.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 13. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44, line 29 with the AMG rule), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED AmgMbuxTrackPace` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
