# SolarisWarpCore: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists. A v1 module of this rebuild is at commit `21e8a06`.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28 (Gas Dynamic Trap benchmark, plasma maths, colour physics, idle-is-still rule).
- Assets: no pre-build kit, no bespoke asset, no masters; four LIBRARY GAP lines open.
- Board: none. Goldens: four of the scaffold frame.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Search the web first. Find a visible-light photograph of GDT plasma (Budker Institute, Ivanov and Prikhodko 2013) or record that none exists; confirm the adiabatic exponent in Chen or Bellan; cite a text for bremsstrahlung scaling and for the Balmer line intensity ratios; add the DGM15 pre-flight charts (height and pinch across a 4-cylinder, a V8, a V12, a high-boost diesel, an NA car and an EV; the striation dressing's aliasing; the GPU budget) and the sibling check against `NeuralCyberSynapse` and `TeslaAdas`; save fetched images to `D:\FH6\dashes\solaris_warp_core\research\`. Pass the LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md holds each point with a source or an explicit "unconfirmed", plus the charts and the sibling check.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1, with `RetroCyber` as the family's finish and its audit findings in mind; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over the shared titanium swatches, `shift_led_32`, `accretion_shear_filaments`, `fh6_kit::noise` and `common/`; write the inventory into RESEARCH.md.
- Done when: RESEARCH.md has the five-golden notes and the KPR1 to KPR5 inventory.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 3. Penpot board (step 2)
Create `07 · SolarisWarpCore` and draw on the 3840 × 2160 board: two columns 380 px tall, 90 px wide and 520 px apart, each ringed by ten circular hoops with a heavier end pair, 1 px titanium rims, black between; the filament at 40 px and pinched to 22 px; the gear (Saira Condensed 800, cap 220) between the columns under the 36 px 12-pod strip; speed (Saira Condensed 700, cap 96) under it; four unglowing tyre-thermal cells at the column bases; power and torque micro-labels; the arc bridge at the shift point; the boot in 5 steps and the upshift cascade as motion notes; the four review states. Decide RESEARCH.md §9 items 1 to 9 (hoop shape, end coils, core colour, fallback, NA cars and the vacuum label). Check AHP11. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with the states and the signature moments, IDs are in README.md, and exports are in `D:\FH6\dashes\solaris_warp_core\boards\`.
- Done: yes (2026-12-09, orch-sci-fi: round 2; board drawn, IDs in README.md, exports on D:; orch-reviewers review pending)
- Rework: open (2026-12-16, Lead · Design: the 12-pod strip fails the rev-limiter law; round 5 moves the stages into the shift arc's 12 segments with a keystone-only limiter strobe, `D:\FH6\dashes\solaris_warp_core\boards\r4_pod_strip_ruling_orch-reviewers\FINDINGS.md`; R0 before the code render)
- Rework: done (2026-12-16 13:2x, Lead · Design: board r5 PASS 5/5, cleared for code and the direction-check render; `boards\r5_review_orch-reviewers\FINDINGS.md`)

### 4. ComfyUI texture (step 3)
Make `plasma_striation_luma_4096`, seamless 4096² greyscale filamentary striations along one axis, on the cloud lane with a raw-material prompt (KPR9); vet it at 1:1 for tiling and edges (KPR8).
- Done when: it is in `assets/clusters/solaris_warp_core/` with its ledger row and master on D:.
- Done: yes (2026-12-16: v1 rejected in self-review for tangled fibres; v2, an SDXL restyle of a computed axial source on the local lane, passed Tools · Asset check (Check 2) and Lead · Design's look (as a 0.70 to 1.0 multiplier); runtime at `a0512aa9`, loaded by `draw_striation`.)

### 5. Blender hardware (step 4)
Render `mirror_coil_hoop` through the hero library: a circular titanium coil seen from slightly above, a wound-conductor band in a machined case, central and end weights, off and lit, rest and two G-swing keys, faces at or under 0.20 luminance with a light-driven 1 px rim.
- Done when: the sprites are in `assets/clusters/solaris_warp_core/` with ledger rows and masters on D:.
- Done: yes (2026-12-16: v2 hoop back, hoop front and end winding at three keys, commit `7208a8ee`; Tools · Asset check PASS, Check 1; Lead · Design PASS for code, 5/5)

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the hoop sprites at full strength, the plasma model from rpm and boost, the live data roughed in. Render `02_mid_cruise`, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills, compare with the GDT figure and the Sci-Fi sibling sheet, and post `DIRECTION CHECK SolarisWarpCore`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: no

### 7. Build the dash (step 6)
Implement plasma height on the `ribbon` spring, the axial taper from the mirror profile (MODEL), the pinch law and the core brightness curve tone-mapped under 70% (MODEL), the lateral push up to 18 px, distance-and-boost advection with the per-frame clamp (fallback speed × dt), the arc capsule with 100 rpm hysteresis, the strip, the coil cascade, the boot, the tyre cells (empty outline when there is no data), the fuel tick, power and torque (fallback τ = P × 60 ÷ (2π rpm), hidden under 300 rpm); no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and the unit tests of RESEARCH.md §4 pass without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export, the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row to the inputs read), clippy and fmt on the dash's files, the idle-still check, the parked and active GPU cost under 0.5 ms, the live bench against a scaffold baseline; compare renders with the board.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/SolarisWarpCore/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and the departures (circular hoops, heavier ends, palette core with an edge sheath, the model fallback in place of curl noise, each replacement with its MODEL label).
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED SolarisWarpCore` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
