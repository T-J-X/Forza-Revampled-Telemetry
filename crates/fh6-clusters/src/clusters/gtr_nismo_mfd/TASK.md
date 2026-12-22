# GtrNismoMfd: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Board r6 has R0 PASS (Lead · Design, 08:42 UTC); r6.1 holds the changes that followed it. Pictures, generator and checks: `D:\FH6\dashes\gtr_nismo_mfd\boards\r6_1\`.
- `spec.md` ends with the design as it stands ("The design now"); `RESEARCH.md` section 12 holds the measurements it rests on.
- Assets: the recipe is `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`. The carbon face and its light go to Asset check first; the rings, cup, hub, frame and brand plate follow from the graphics card. The rims and the bezel in the folder now are the old ones and are to be removed when the new plates land.
- Code: none beyond the scaffold. It starts when the plates have passed Asset check and Lead · Design's stage 4.
- Branch `claude/dash-gtr-nismo-mfd-df812a`, draft pull request 169.

**Next step:** file the carbon at Asset check; develop the Blender look test when it lands, tune, render the masters, file them.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH GtrNismoMfd` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster GtrNismoMfd` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: yes (draft pull request 169; the scaffold render is the before)

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; add the missing photos (a sharp NISMO red tach close-up, a night shot with the dimmer low, an 8-inch MFM gauge page); confirm the tach's scale end and the 2017+ MFM gauge drawing; compare the numeral type. Add the five-golden notes, a sibling check against `SkylineR34Mfd`, `ZNismoSport`, `HakosukaS20` and `Gt7ModularTripod`, and DGM10 sources.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources, and its LIBRARY GAP lines have gone to the coordinator.
- Done: no

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: whether a speedometer dial stays (item 1); the slot grammar (each side one MFM page of three small cells, or one large graph plus one small, item 2); the gear position (real upper right with a larger pod, or the dial centre, item 3); segmented gear glyph or the brief's Saira Condensed 800 (item 4); the 12-lamp row as a departure from three lamps (item 5); the NISMO red chapter as the default face (item 6); the type (item 7); the Retro OSD keys (item 8, at least `GtrNismoMfdNeedle`, `GtrNismoMfdFace`, `GtrNismoMfdBacklight`).
- Done when: each of RESEARCH.md section 9 items 1 to 8 has a recorded choice and `spec.md` lists the OSD keys.
- Done: yes (RESEARCH.md section 12.5 and `spec.md`, 2026-12-22)

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: the dash's kit, the shared kits named in RESEARCH.md section 8, `needle_dial`, `seg7`, `shift`, `hero_gear`, `speed`, `label`, `housing.rs`, the hero library's materials.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (KPR answers in RESEARCH.md, 2026-12-01)

### 5. Step 2: Penpot board
On page `07 · GtrNismoMfd`, draw the 3840 × 2160 board with the cockpit guide: the toothed carbon tach with its ring, the gear pod or window, the blue LCD quadrant with speed, the 12-lamp row, six slots on one 240 × 150 grid in real MFM styles, in four states, plus the custom-page and shift moments as motion notes, and the NISMO and plain carbon presets. Check the envelope and the square-emblem logo zone (AHP11). Write the page and board IDs into README.md; add the `Geom` zone table to `mod.rs`. Export to `D:\FH6\dashes\gtr_nismo_mfd\boards\`.
- Done when: the board has four states, the IDs are in README.md, and the exports are on D:.
- Done: yes: board r6, R0 PASS 2026-12-22; r6.1 holds the seven changes

### 6. Step 3: ComfyUI
Make the carbon-look meter surround and the display face's fine pattern with raw-material prompts, vet them at 1:1 (KPR8, KPR9), give each a row in the folder `ASSETS.md`, and put the masters in `D:\FH6\dashes\gtr_nismo_mfd\masters\`.
- Done when: the textures are in git as runtime files with ledger rows, and their masters are on D:.
- Done: not needed: the carbon is drawn by the recipe, since SDXL drew knitted cord (HISTORY.md); its check is open

### 7. Step 4: Blender
Re-run `tach_ring_460` at about 26 px wide and render the gap parts with the hero library: the mesh-gear tooth ring with its emissive root mask, the carbon-weave face, the amber needle and black hub cap, the thick pod ring, the shared slot frame, at three light azimuths. Rows in `ASSETS.md`, masters on D:.
- Done when: the rendered hardware is in `assets/clusters/gtr_nismo_mfd/` with rows and masters, and a 3× macro of ring and hub shows clean joinery.
- Done: no

### 8. Step 5: first build and direction check
Replace the scaffold with a first module that draws the Blender plate at full strength with the needle, lamps, gear, speed and slots roughed in. Render `02_mid_cruise`, post the first-build update, then run the DC review and post `DIRECTION CHECK GtrNismoMfd` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 9. Step 6: build
Finish the cluster: θ(rpm) on the car's `max_rpm`, the red ticks and the real upshift logic, the gear change (LCD segment change or 1.12 → 1.0), the six slots from `GtrNismoMfdSlot1` to `GtrNismoMfdSlot6` (boost arc, G histories, accel and brake, steering, and the replacements of RESEARCH.md section 5), the Retro OSD keys. Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry and every OSD key changes the render believably.
- Done: no

### 10. Step 7: verify
Write the mapping tests (RESEARCH.md section 4), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure and the live bench against a scaffold baseline. Check legibility under every needle, face and backlight choice.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms and CPU share under 0.3 ms.
- Done: no

### 11. Steps 8 and 9: product page and handover
Generate `mockups/GtrNismoMfd/index.html`; check the OSD carousel, its option rows, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, parts kept, departures and every Retro OSD key.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 12. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44, line 29 with the Retro rule), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED GtrNismoMfd` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
