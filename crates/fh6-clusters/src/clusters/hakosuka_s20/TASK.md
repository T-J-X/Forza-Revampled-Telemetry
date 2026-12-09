# HakosukaS20: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28; the red zone, speedometer range, needle colour and tell-tale reset are still open.
- Assets: the six-item pre-build kit (one item, `crackle_black_paint`, is wrong for this car); no bespoke asset; no masters.
- Board: none. Goldens: four of the scaffold frame. [spec.md](spec.md) is older than the catalog brief.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it). The same audit rejects `PorscheAnalog` (TJX: "amater hour"); its findings are listed in [AGENTS.md](AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Find the real dial (step 1)
Search the web first. Find a sharp, front-on photograph of an original KPGC10 dial and read off the red zone start, the speedometer range and odometer, the needle colour, tail and counterweight, the ×100 or ×1000 legend and the tach's side; find a manual or photo of a period tell-tale reset; save the photos to `D:\FH6\dashes\hakosuka_s20\research\`; update RESEARCH.md R7 to R10 and §9 items 6, 7 and 10. Pass the LIBRARY GAP lines to the coordinator.
- Done when: each open point is settled from a viewed photo or source, or stays marked unconfirmed with what was searched.
- Done: no

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1, with `PorscheAnalog`'s audit findings in mind; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over the kit (dropping `crackle_black_paint`), the Barlow atlases and `common/`; write the inventory into RESEARCH.md.
- Done when: RESEARCH.md has the five-golden notes and the KPR1 to KPR5 inventory.
- Done: no

### 3. Penpot board (step 2)
Create `07 · HakosukaS20` and draw on the 3840 × 2160 board, following the catalog brief: the tachometer Ø420 at (+290, −20) and the speedometer Ø420 at (−290, −20) in deep cowls with thin chrome rims (swap sides if step 1 confirms the real order); the gear drum window at (0, −40) under the row of ten jewelled lamps (740 × 28); three speed drums in the speedometer's face; four Ø150 small dials stacked two high outboard (FUEL, TYRE on the TEMP face, kgf·m torque on the OIL face, longitudinal G on the centre-zero AMP face; boost only for a turbo car); the black padded PVC surround with the walnut console; day and night (green-filtered lamps) states; the tell-tale; the four review states and motion notes; the OSD colour choices for needle, face, lamp, bezel and surround. Check AHP11 and the contrast at the dimmest lamp. Write the zone table into `mod.rs`, the IDs into README.md, and update spec.md from the catalog brief.
- Done when: the page exists with the states and the signature moment, IDs are in README.md, and exports are in `D:\FH6\dashes\hakosuka_s20\boards\`.
- Done: no

### 4. ComfyUI textures (step 3)
Make the walnut console veneer and the black leather-grain PVC skin (and the dial-face print if the board needs a texture) on the cloud lane with raw-material prompts (KPR9, never "gauge" or "dial" in the prompt); vet each at 1:1 (KPR8).
- Done when: at least one bespoke ComfyUI asset is in `assets/clusters/hakosuka_s20/` with its ledger row and master on D:.
- Done: no

### 5. Blender hardware (step 4)
Render through the hero library: the cowls with the kit's rings, the baton needle with its hub, the tell-tale needle and knob, the figure drums (glTF and flipbook), the matt printed face swatch; static parts at or under 0.20 luminance; AHP12 macro crops.
- Done when: the renders are in `assets/clusters/hakosuka_s20/` with ledger rows and masters on D:.
- Done: no

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the cowl plate at full strength, live needles and drums roughed in. Render `02_mid_cruise`, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills (with the Retro rule), compare with PH1, PH2 and PH4 and the Retro sibling sheet, and post `DIRECTION CHECK HakosukaS20`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: no

### 7. Build the dash (step 6)
Implement the tach with `needle` spring and feed-forward, the tell-tale peak hold and its return rule, the drums on `snap` with the 12-face gear drum (R, N, 1 to 10) and the speed units drum's hysteresis, the speedometer needle, the four small dials with their honest labels, the odometer from distance (fallback ∫ speed dt), the lamp row, the rim-lamp falloff, the OSD `config.extra` keys; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new`, the OSD keys are listed in spec.md and mod.rs, and the unit tests of RESEARCH.md §4 pass without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export, the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row), clippy and fmt on the dash's files, every OSD colour choice for legibility, the parked and active GPU cost under 0.5 ms, the live bench against a scaffold baseline; compare renders with the board and the photos.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/HakosukaS20/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend, the kept parts, the departures (drums, tell-tale, lamp row, relabelled small dials, dropped crackle paint) and the Retro OSD keys.
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED HakosukaS20` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
