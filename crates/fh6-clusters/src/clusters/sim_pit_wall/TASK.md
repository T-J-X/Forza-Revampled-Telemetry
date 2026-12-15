# SimPitWall: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28; six i2 screenshots fetched to `D:\FH6\dashes\sim_pit_wall\references\`.
- Assets: the four-item pre-build kit; no bespoke ComfyUI or Blender asset; no masters.
- Board: none. Goldens: four of the scaffold frame.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it). Its findings on `BoschDdu` and `Gt7HoodPro` are listed in [AGENTS.md](AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Measure the benchmark (step 1)
Search the web first. Measure the i2 dark scheme on `ref_01` to `ref_05` (plot-area colour, grid colour and weight, channel palette, UI font, tabular figures); watch the HP Academy g-g videos at the cited times; compare ATLAS and Pi Toolbox screenshots and say in RESEARCH.md if either is the better benchmark; add the sibling check against `SimInputTrace`, `BoschDdu`, `RackFocus` and `Gt7ModularTripod`. Pass the LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md states the measured scheme and the benchmark choice, with sources.
- Done: no

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1, with the audit findings on `BoschDdu` and `Gt7HoodPro` in mind; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over the kit, `common::gball`, `common::race`, `common::shift` and the fonts; write the inventory into RESEARCH.md.
- Done when: RESEARCH.md has the five-golden notes and the KPR1 to KPR5 inventory.
- Done: no

### 3. Penpot board (step 2)
Create `07 · SimPitWall` and draw on the strict grid: the gear (Saira Condensed 800, cap 200) at (0, −60) under 14 LEDs (760 × 32, 56 px pitch); tabular speed under the gear; the rev bar across the top over the learned power curve (plain until three bands hold data); the Ø300 g-g diagram on the left (full scale 2.0 g proposed, rings every 0.5 g, axes labelled as acceleration), its live dot, 500 ms trail and 24-sector envelope, the four tyre circles in its corners; the six-row channel table on the right with live values bright and `MAX` values small and dim, plus the race or free-roam seventh row; the envelope growth with its `+0.04 g` tag; the landing marker. Four review states, motion notes, the zen tier. Decide RESEARCH.md §9 items 3 to 8 (full scale, torque unit, persistence, paging) and the LED fill (§7 L-A or L-B). Check AHP11 and a 1000+ HP row. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with the states and signature moments, IDs are in README.md, and exports are in `D:\FH6\dashes\sim_pit_wall\boards\`.
- Done: no

### 4. ComfyUI texture (step 3)
Make the etched anti-glare cover-glass macro, 4096² seamless, on the cloud lane with a raw-material prompt (KPR9); vet it at 1:1 (KPR8); keep its luminance modulation subtle over black.
- Done when: it is in `assets/clusters/sim_pit_wall/` with its ledger row and master on D:.
- Done: no

### 5. Blender hardware (step 4)
Render the anodised frame-edge strip for the diagram and the table at the rest key and two light azimuths, and the LED carrier from `carbon_twill_carrier`, through the hero library; lit LEDs at the swing keys only if the board makes them swing; AHP12 macro crops.
- Done when: the renders are in `assets/clusters/sim_pit_wall/` with ledger rows and masters on D:.
- Done: no

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the carrier and frame edges at full strength, the g-g dot, envelope and table from live telemetry roughed in. Render `02_mid_cruise`, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills, compare with `ref_01` and `ref_05` and the Motorsport sibling sheet, and post `DIRECTION CHECK SimPitWall`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: no

### 7. Build the dash (step 6)
Implement the g-g from `Signals` (acceleration, not felt force), the sector index and envelope with the growth gates (3 frames, |g| up to 3.5 g, the crash and airborne gates), the trail, the gain tag, the power curve with band width max(250, max_rpm ÷ 48) learned under its throttle and clutch gates and cleared on a car change, the LED fill and strobe, the landing marker, the per-gear ratio table, the channel table with `MAX` rows, the seventh row (Δ BEST or BOOST), the tyre circles gated by check C; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and the unit tests of RESEARCH.md §4 and §6 pass without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export, the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row to the inputs read), clippy and fmt on the dash's files, the rank-4 luminance under 35%, the parked and active GPU cost under 0.5 ms, the live bench against a scaffold baseline; compare renders with the board.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/SimPitWall/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and the departures (acceleration on the g-g, the band width, the tyre circles and Δ BEST gated by check C, session-only learning).
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED SimPitWall` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
