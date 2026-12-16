# ShibuyaChromaticPrisma: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: RESEARCH.md pre-research of 2026-11-28, step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0; on PR 93 until it merges).
- Board: Penpot page `07 · ShibuyaChromaticPrisma`, round 6, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); orch-reviewers reviewed round 5 and is re-reviewing round 6. Bespoke assets: none; the pre-build kit has the computed `wet_asphalt_ripple` map.
- Code: scaffold only. Goldens: four of the scaffold frame.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH ShibuyaChromaticPrisma` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster ShibuyaChromaticPrisma` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: no

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; open the benchmark photo and confirm B1 to B5; confirm image URLs 2 to 13; quote the Blade Runner 2049 source directly; read a source on variable-angle liquid prisms if departure 2(c) is kept. Add the five-golden notes, the sibling check against the seven other Liquid Glass dashes, and DGM10 sources for every constant.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources, and its LIBRARY GAP lines have gone to the coordinator.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\shibuya_chromatic_prisma\references\`; the LIBRARY GAP lines (section 0 and section 8) are not yet sent to the coordinator)

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: the glass (N-BK7 recommended, N-SF11 only after it is added to optics.md); one white ray at grip (accept the 5 px fringe, a recombining second prism, or a variable wedge); band colours (the beam's R, G, B components, or palette roles in deviation order) and the red band against "warning red is never used"; the slip-to-angle table (target split against |β|).
- Done when: each of RESEARCH.md section 9 items 1 to 8 has a recorded choice.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: section 0 and the board notes record a recommended choice for the glass (N-BK7), the grip fringe (accept), the band colours (the beam's R, G, B; shift colour only on the shift tick) and the slip table; the direction check confirms them)

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: `fh6_kit::optics`, `OpticalGlass`, `VirtualLight`, `common::shift`, `hero_gear`, `speed`, `label`, the `wet_asphalt_ripple` map, the `liquid_glass` studio plate.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0

### 5. Step 2: Penpot board
On page `07 · ShibuyaChromaticPrisma`, draw the 3840 × 2160 board with the cockpit guide: the prism, beam, fan, 1 px rpm ruler, 15-pod strip, tyre beams and mirror, as separate pieces, in the four states, plus a full-slip frame and the spin-out blackout as motion notes. Check the envelope (AHP11), the logo zone for a square emblem, and the glance order. Write the page and board IDs into README.md; add the `Geom` zone table to `mod.rs`. Export to `D:\FH6\dashes\shibuya_chromatic_prisma\boards\`.
- Done when: the board has four states, the IDs are in README.md, and the exports are on D:.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 6; exports in `D:\FH6\dashes\shibuya_chromatic_prisma\boards\`. Left for the thread: the zone table in `mod.rs` (code step); the prism is 420 px (gear cap 180), per section 0.7

### 6. Step 3: ComfyUI
Make the rain-night street panorama (4096 × 2048, raw-material prompt, low-radiance distant neon), vet it at 1:1 (KPR8, KPR9), give it a row in the folder `ASSETS.md`, and put the master in `D:\FH6\dashes\shibuya_chromatic_prisma\masters\`.
- Done when: the panorama is in git as a runtime file with its ledger row, and its master is on D:.
- Done: no

### 7. Step 4: Blender
Render the rain-night octahedral environment (Liquid Glass studio rig, panorama on the cyclorama) and the slit collimator sprite with the hero library, and the 36 px pod caps if the board needs them. Rows in `ASSETS.md`, masters on D:.
- Done when: both assets are in `assets/clusters/shibuya_chromatic_prisma/` with rows and masters.
- Done: no

### 8. Step 5: first build and direction check
Replace the scaffold with a first module: the prism through `OpticalGlass` in the rain-night environment, the beam and fan from `prism_deviation`, live data roughed in. Render `02_mid_cruise`, post the first-build update, then run the DC review and post `DIRECTION CHECK ShibuyaChromaticPrisma` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 9. Step 6: build
Finish the cluster: the slip-turned prism, the fan length and opening from rpm against the ruler, the four tyre beams from combined slip, the mirror from puddle flags and surface rumble, the strip, the signature moments (fan steady at the ruler's end; experimentum crucis on a gear change; spin-out blackout as an event). Keep `update()` and `draw()` allocation-free.
- Left from the board for the build (orch-reviewers v1r6 re-check and orch-liquid-glass round 7, 2026-12-08): (1) the rpm ruler arcs must visibly shift where they pass under the right bevel (real `OpticalGlass` refraction over the reticle); (2) the bloom is a flat stand-in on the board: use the kit's Gaussian bloom per band hue; (3) gear "10" does not fit the prism at cap 180: Saira Condensed 800 "10" is 206 px wide against 129 px between the faces at the cap top (y −90, 24 px clearance), so it needs cap about 122 or a lower gear; decide at the direction check.
- Done when: every part of the board is drawn from live telemetry and the sequence shows both signature moments.
- Done: no

### 10. Step 7: verify
Write the maths tests (RESEARCH.md section 4.6), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure and the live bench against a scaffold baseline. Compare renders with the board.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms and CPU share under 0.3 ms.
- Done: no

### 11. Steps 8 and 9: product page and handover
Generate `mockups/ShibuyaChromaticPrisma/index.html`; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters and departures.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 12. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED ShibuyaChromaticPrisma` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
