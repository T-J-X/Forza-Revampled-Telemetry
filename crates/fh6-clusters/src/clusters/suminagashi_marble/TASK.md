# SuminagashiMarble: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28 (benchmark, maps checked, comb-cap correction, ideas for what the game cannot send).
- Assets: the pre-build kit of three computed surfaces in `assets/clusters/suminagashi_marble/prebuild/`; no bespoke ComfyUI or Blender asset; no masters.
- Board: none. Goldens: four of the scaffold frame.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Search the web first. Re-read every Cited point of RESEARCH.md at its source; fetch R1 to R11 to the PC and into `D:\FH6\dashes\suminagashi_marble\research\`; confirm B3 (irregular rings) on R1 and R2; time a suminagashi demonstration video for drop spread and brush cadence and check it against the `snap` spring; add the DGM15 pre-flight charts (the figure at gear 1, 4 and 8 for a 4-cylinder, a V8, a V12, a 4,500 rpm diesel and an EV; edge aliasing of 192-point rings when combed; the comb cap; the CPU budget of about 240 line chunks) and the DGM11 sibling check against `CymaticResonanceField`, `HopfFibration`, `GoldenAngle`, `VisionPetals` and `KineticLiquidMetal`. Pass the three LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md holds the confirmed or corrected points, the video timing, the pre-flight charts and the sibling check, each with its source.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1 and the Drive references; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over the three kit surfaces, the Hakosuka jewel lamps, the kit's shapes and springs and `common/`; write the inventory into RESEARCH.md.
- Done when: RESEARCH.md has the five-golden notes and the KPR1 to KPR5 inventory.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)

### 3. Penpot board (step 2)
Take a Penpot copy, create `07 · SuminagashiMarble`, and draw the 3840 × 2160 board with the binnacle guide: the 1240 × 330 tray in its lacquered rim at (0, +20), the gear stone Ø200, the speed stone and the felt-force stone (260 × 130 at ±420), the ten lamps at y −185, the rim light bar with its numerals; the rings at gears 1, 4 and 8, combed and uncombed (brief); the four review states; the limiter state; the motion notes for the drop, the comb and the downshift drain. Resolve on the board: ring 9 against the side stones (2.1 px at rest), the comb cap, stroke order, perfect rings or the per-car wobble (RESEARCH.md §9). Check AHP11 (envelope, 1000+ HP power is not shown, logo zone for a square emblem) and the glance hierarchy. Write the zone table at the top of `mod.rs` and the page and board IDs into README.md.
- Done when: the page exists with the states and the signature moment, the IDs are in README.md, and the boards are exported to `D:\FH6\dashes\suminagashi_marble\boards\`.
- Done: no

### 4. ComfyUI textures (step 3)
Vet the three kit surfaces at 1:1 (KPR8). Make the black river-stone surface (LIBRARY GAP) and any surface the vetting rejects, with raw-material prompts only (KPR9), on the cloud lane. Give each a row in the dash's `ASSETS.md` (recipe, seed, licence, master name).
- Done when: at least one bespoke ComfyUI asset is in `assets/clusters/suminagashi_marble/` with its ledger row, and its master is in `D:\FH6\dashes\suminagashi_marble\masters\`.
- Done: no

### 5. Blender hardware (step 4)
Render the tray rim in black lacquer and the three stones as river pebbles at 4K with the G-swing light keys through the hero library, kept dim (static parts at or under 0.20 luminance).
- Done when: the Blender plate and stone sprites are in `assets/clusters/suminagashi_marble/` with ledger rows and masters on D:.
- Done: no

### 6. First build and direction check (step 5)
Replace the scaffold with a first build that draws the Blender plate at full strength and the rings roughed in from live telemetry; render `02_mid_cruise`; post the first-build update; run the DC checklist with the `cold-reviewer` and the DC lines of the three audit skills; compare with R1 and the sibling sheet of finished Abstract dashes; post `DIRECTION CHECK SuminagashiMarble` with the decision.
- Done when: the decision and every finding are in the handover draft and the post is in the thread.
- Done: no

### 7. Build the dash (step 6)
Implement the drop map, the tine map with the comb cap, both inverses, ring areas on `snap`, the per-gear entry rpm learned live, the felt-force number, the colour-law ramp, the lamps through `common::shift`, the newest ring's steady `shift` colour at the limiter; nothing moves at steady revs and no force; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new`, and the unit tests assert every value of RESEARCH.md §4.5 without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export, the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the telemetry matrix row to the inputs the dash reads), clippy and fmt on the dash's files, the parked and active GPU cost under 0.5 ms, the extreme rev ranges, the live bench against a scaffold baseline (at most 0.3 ms CPU added); compare renders with the board.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/SuminagashiMarble/index.html`; write `HANDOVER.md` from the template with the before and after pair, perf, asset and master lists, cloud spend and the departures (light ink on black water, a live comb that relaxes, the comb cap, stroke order, any per-car wobble or vortex option).
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review, `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED SuminagashiMarble` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
