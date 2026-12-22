# GeodesicWell: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Status: in build. [mod.rs](mod.rs) is still the shared scaffold; [field.rs](field.rs) (the well), [motion.rs](motion.rs) (what moves) and [mirror.rs](mirror.rs) (what the ball mirrors) are written and tested. Branch `claude/dash-geodesic-well-183865`, pull request 155 (draft).
- Board: R2.2 passed R0's follow-up at Lead · Design (2026-12-22, five yes). R2.5 is the current board and passes its own checks (`R2_round2\R2.5\selfcheck\`); the request to Lead · Design about its changes since R2.2 is not written yet.
- Plates: the recipe no longer repaints a seam itself (every ComfyUI seam pass from 2026-11-27 to 2026-12-22 left noise). Its look test uses the picture as SDXL drew it; the 4096 px build stops with a message until `texture::make_panorama` (PR 194) is on `main`. No visual code before the plates pass stage 4.
- Rulings: RESEARCH.md section 12.

## Next steps (saved 2026-12-22 14:40 UTC: this dash rests until Lead · Efficiency rings)

The look test of the ball and the jewel did not run: its place in the graphics card line ran out after 4 hours. Nothing waits in a line now.

1. Merge `origin/main`. It holds new copies of AGENTS.md, SKILLS.md and this page (7ac3db52): take those, then add what this branch did since. Read `crates/fh6-clusters/src/clusters/AGENTS.md` once.
2. Take up Lead · Design's answers of 2026-12-22 12:35 UTC (mailbox), board first:
   - The ball lies at the lowest point of the dent and goes with it. The still gear and speed show how far the well has moved. In code: `Floor::ball` and [mirror.rs](mirror.rs) take the well's centre; the slope there is zero.
   - The hood's eye rises from 240 to 296 units, so that nothing folds under braking: [field.rs](field.rs) and the recipe's hood view. The ring keeps 12 px or more to gear and speed in every state.
   - The arms close under the gear's own width: at most 60 px to the side at any G, eased, about 45 at 1 g, cockpit and hood. The side limits of [field.rs](field.rs) (445 and 486 units) are far too wide for that. More G shows in the rings tilt.
   - The shift colour never comes from the car's brand. This dash keeps its own white.
3. Draw board R2.6 with these, run its checks again (contrast, flashes, static, pre-check), and write one request to Lead · Design: what changed since R2.2 and why (RESEARCH.md section 12), with the pre-check output.
4. [mirror.rs](mirror.rs) needs three more tests: hiding too much, hiding points in front of the ball, and showing the inside of the ball go unnoticed today.
5. Build asset-forge with the hood's new eye and queue the look test again (`GEODESIC_WELL_PREVIEW=1`); look at it at 1:1 beside the film stills; then lamps, prompt and knees.
6. When PR 194 is on `main`: make the plate with `texture::make_panorama` and run the 4K build.
7. The last code push carried `[skip ci]`: the next one must be green on GitHub before anything builds on it.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Search the web first. Fetch the GP-B concept art and logo and check B1 to B6 at 1:1; confirm the Monge curvature formula in a printed source if one can be read; open the leads (Quilez's filterable grid, NASA's GP-B page); measure the benchmark's camera pitch; add the DGM15 pre-flight charts (line crossing rate and cell size against speed, the 6 px fade pitch, the polyline chunk count against the 0.3 ms CPU share) and the sibling check against `ArNavWayfinder`, `VisionSpatialGlass` and `ChronoEventHorizon`; save the fetched images to `D:\FH6\dashes\geodesic_well\research\`.
- Done when: RESEARCH.md holds the checked benchmark, the charts and the sibling check, each with its source.
- Done: no

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over `fh6_kit::perspective`, the shapes and springs, `blue_noise_128.png` and `common/`; name the bespoke ComfyUI and Blender assets the exit criteria need, or record why none fits.
- Done when: RESEARCH.md has the five-golden notes, the KPR1 to KPR5 inventory and the asset decision.
- Done: yes (2026-12-09, orch-apple-vision: RESEARCH.md 11.3 five-golden notes, 11.4 KPR1 to KPR5). 2026-12-16 board R2 adds one asset: the steel ball puck (Blender hero sprite) and a ComfyUI studio panorama for its reflection, pending R0.

### 3. Penpot board (step 2)
Create `07 · GeodesicWell` and draw both views on the 3840 × 2160 board: the lattice floor (24 px near pitch, 2 px hairlines at alpha 46, 120 px dissolve), the well, the 28 px puck with its β notch, the κ_g path 1.5 s long, the ring at ρ = s, twelve 20 px pods at y −292, the gear at (0, −160), speed left, boost and lap right; idle, cruise, pull, limiter, braking and drift with the rim tear; the four review states per view and the motion notes. Decide RESEARCH.md §9 items 1 to 10 (well direction, puck fixed and well sliding, depth law, camera pitch per view, cell LOD, comfort switch default). Check AHP11 in both envelopes. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with both views, the states and the signature moment, IDs are in README.md, and exports are in `D:\FH6\dashes\geodesic_well\boards\`.
- Done: yes. R1 (2026-12-09) did not pass (two planes, rpm ring, readouts on the well, the tear). R2 drawn 2026-12-16 by this dash chat: D:\FH6\dashes\geodesic_well\boards\R2_round2\ (full 4K frames, both views, the four rev states with the rim as the one instrument per REV-LIMITER-SPEC section 7, the tear, the parallax pair); R0 request reviewers\requests\20261216-0915_GeodesicWell_board_R2_R0.md; R0 PASSED 2026-12-16 09:12 with one condition (the tear covered LAP), fixed in R2.1 (`R2_round2\R2.1\`, LAP 9.1:1). Imported to Penpot page `07 · GeodesicWell` (19 image boards; ids in README.md). 2026-12-22: R2.2 passed with five yes; R2.4 mended bright lines that streamed past, R2.5 took up a blind read and keeps the rim clear of every reading (`R2_round2\R2.5\`). Open: import R2.5 to Penpot when a seat is free.

### 4. ComfyUI asset (step 3)
Make the asset named at item 2 on the local lane with a raw-material prompt (KPR9) and vet it at 1:1 (KPR8), or carry the "no" and its reason to the handover.
- Done when: the asset is in `assets/clusters/geodesic_well/` with its ledger row and master on D:, or the handover records the reason.
- Done: in progress. Recipe written (`recipes/geodesic_well.rs`): a studio panorama (SDXL + 4x-UltraSharp, seed 145211) as the world the steel ball mirrors; the first render waits in the local lane.

### 5. Blender asset (step 4)
Render the asset named at item 2 through the hero library, or carry the "no" and its reason to the handover.
- Done when: the asset is in `assets/clusters/geodesic_well/` with its ledger row and master on D:, or the handover records the reason.
- Done: in progress. The steel ball in layers (the panorama and the sheet per view, the lamps once) and the jewel dark and lit; then FG1 to FG12, Asset check and Lead · Design's stage 4. The lamps' layer turns about the ball's centre with the virtual light, in place of the three keys of board R2: say so at stage 4.

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the projected lattice and well from live G, the rim with its four stages and the readouts roughed in. Render `02_mid_cruise` in both views, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills, compare with the GP-B image and the Apple Vision sibling sheet, and post `DIRECTION CHECK GeodesicWell`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: no

### 7. Build the dash (step 6)
Draw board R2.5 from [field.rs](field.rs) and [motion.rs](motion.rs): the lattice with its kept light, the rim's channel, arms and stages, the bowl and its glow, the jewel, the tear, the chevron, the ball with its live mirror and shadow, the readouts (boost hidden under 0.5 psi, lap hidden in free roam), the upshift's wave, the comfort switch, the palette rule, a look without assets, the compact layout; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and the unit tests of RESEARCH.md §4 pass without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export (both views), the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row), clippy and fmt on the dash's files, the CPU cost of the polylines and the GPU cost under 0.5 ms in active and parked states, memory across cockpit and hood switches, the live bench against a scaffold baseline; compare renders with the board.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/GeodesicWell/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and the departures of RESEARCH.md 12.1.
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED GeodesicWell` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
