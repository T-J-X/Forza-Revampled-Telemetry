# GeodesicWell: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28 (benchmark, maths with test values, κ_g correction, comfort and moiré rules).
- Assets: no pre-build kit (procedural only by its brief), no bespoke asset, no masters.
- Board: none. Goldens: eight of the scaffold frame (cockpit and hood).

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Search the web first. Fetch the GP-B concept art and logo and check B1 to B6 at 1:1; confirm the Monge curvature formula in a printed source if one can be read; open the leads (Quilez's filterable grid, NASA's GP-B page); measure the benchmark's camera pitch; add the DGM15 pre-flight charts (line crossing rate and cell size against speed, the 6 px fade pitch, the polyline chunk count against the 0.3 ms CPU share) and the sibling check against `ArNavWayfinder`, `VisionSpatialGlass` and `ChronoEventHorizon`; save the fetched images to `D:\FH6\dashes\geodesic_well\research\`.
- Done when: RESEARCH.md holds the checked benchmark, the charts and the sibling check, each with its source.
- Done: no
Open (2026-12-09): the DGM15 pre-flight charts (line crossing rate and cell size against speed, 6 px fade pitch, polyline chunk count against the CPU share) are not in RESEARCH.md as charts, the benchmark's camera pitch is still unmeasured, and the sibling check against ArNavWayfinder, VisionSpatialGlass and ChronoEventHorizon is only the short paragraph in section 1.

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over `fh6_kit::perspective`, the shapes and springs, `blue_noise_128.png` and `common/`; name the bespoke ComfyUI and Blender assets the exit criteria need, or record why none fits.
- Done when: RESEARCH.md has the five-golden notes, the KPR1 to KPR5 inventory and the asset decision.
- Done: yes (2026-12-09: RESEARCH.md section 11.3 five-golden notes, 11.4 KPR1 to KPR5 (KPR4 yes, no asset needed, procedural only))

### 3. Penpot board (step 2)
Create `07 · GeodesicWell` and draw both views on the 3840 × 2160 board: the lattice floor (24 px near pitch, 2 px hairlines at alpha 46, 120 px dissolve), the well, the 28 px puck with its β notch, the κ_g path 1.5 s long, the ring at ρ = s, twelve 20 px pods at y −292, the gear at (0, −160), speed left, boost and lap right; idle, cruise, pull, limiter, braking and drift with the rim tear; the four review states per view and the motion notes. Decide RESEARCH.md §9 items 1 to 10 (well direction, puck fixed and well sliding, depth law, camera pitch per view, cell LOD, comfort switch default). Check AHP11 in both envelopes. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with both views, the states and the signature moment, IDs are in README.md, and exports are in `D:\FH6\dashes\geodesic_well\boards\`.
- Done: yes (2026-12-09: page 07 · GeodesicWell, cockpit R1_A to R1_D and hood R1H_A to R1H_D with ids in README.md, exports on D: boards\R1 and R1_hood, grip-loss rim tear state; review open)

### 4. ComfyUI asset (step 3)
Make the asset named at item 2 on the cloud lane with a raw-material prompt (KPR9) and vet it at 1:1 (KPR8), or carry the "no" and its reason to the handover.
- Done when: the asset is in `assets/clusters/geodesic_well/` with its ledger row and master on D:, or the handover records the reason.
- Done: no

### 5. Blender asset (step 4)
Render the asset named at item 2 through the hero library, or carry the "no" and its reason to the handover.
- Done when: the asset is in `assets/clusters/geodesic_well/` with its ledger row and master on D:, or the handover records the reason.
- Done: no

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the projected lattice and well from live G, the pods and the readouts roughed in. Render `02_mid_cruise` in both views, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills, compare with the GP-B image and the Apple Vision sibling sheet, and post `DIRECTION CHECK GeodesicWell`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: no

### 7. Build the dash (step 6)
Implement the height field, the RK4 path with κ_g = ω ÷ max(v, 3 m/s) (fallback a_lat ÷ v²), the world-locked lattice flow with the speed-chosen cell and its crossfade, the well offset and depth on `gBall`, the tear from combined slip (fallback |β| over 6°), the ring fill by ground-ellipse angle, the pods, the readouts (boost hidden if never above 0.5 psi, lap with a timer fallback), puck tilt from suspension (fallback MODEL), the comfort switch; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and the unit tests of RESEARCH.md §4 pass without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export (both views), the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row), clippy and fmt on the dash's files, the CPU cost of the polylines and the GPU cost under 0.5 ms in active and parked states, memory across cockpit and hood switches, the live bench against a scaffold baseline; compare renders with the board.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/GeodesicWell/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and the departures (κ_g path in place of a pure geodesic, the well direction, the ring at ρ = s, the cell LOD, the comfort switch, any MODEL fallbacks).
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED GeodesicWell` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
