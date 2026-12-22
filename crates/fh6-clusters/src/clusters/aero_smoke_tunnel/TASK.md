# AeroSmokeTunnel: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Current step: 4, board r3, and the look tests of step 6 (Lead · Design: "the Blender plates for the clay car, the nozzles and the frame may start now").
- The verdict on r2 is HOLD, narrow: `D:\FH6\dashes\aero_smoke_tunnel\boards\r2_review_orch-reviewers\FINDINGS.md`, items 1 to 5. The rev limiter's form (the tube round to the gear) passed; the strobe becomes its one end piece.
- Built: `flow.rs`, the smoke itself, with 13 tests (run them with `cargo test -p fh6-clusters aero_smoke`). The board draws its smoke from the numbers this file prints (`dump_threads`).
- The recipe `aero_smoke_tunnel` holds both layouts, the car and the scene, with 10 tests. It gives the same parts as the scratch scene of the look test (compared vertex by vertex). Its light and finishes change with the look test.
- Scratch generators, look tests and drafts: `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\r3\` and `renders\2026-12-22_look\`.
- Next: when the look test has rendered, compose all seven states in both layouts, measure them (glance, static, flash, colour vision, envelope), place the compact one over the GT-R at 1:1 and the Subaru, request R0. Then the ComfyUI ceiling, the recipe and Asset check.
- Open for Lead · Design: the window is 814 to 862 px wide instead of the 980 agreed in r2 (room for the logo and larger print); the recess is black instead of grey panels.
- Blockers: none. The render waits in the local lane.

## State on 2026-12-16

- Current step: 4, Penpot board. Board r2 drawn (local 4K PNGs in `D:\FH6\dashes\aero_smoke_tunnel\boards\r2\`), P1 posted, R0 requested from Lead · Design (20261216-0903).
- Next: Penpot import when the penpot seat comes up (IDs into README.md); loop the board on R0 findings; then ComfyUI smoke grain and Blender frame, nozzle and clay-car plates.
- Blockers: none (Penpot seat queued).

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; not yet checked by a dash thread.
- Board, assets, code: none. Recipe registered, empty. No pre-build kit.
- Goldens: 4 scaffold goldens (cockpit).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no AeroSmokeTunnel section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH AeroSmokeTunnel`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold and keep `02_mid_cruise` full-frame.
- Done when: the introduction is posted, the draft PR is open, the before render is saved.
- Done: no

### 2. Check and extend the research (step 1)
Check every point of RESEARCH.md against its source; fetch R1–R11; read the unread items (Milne-Thomson signs, Lamb §72, Kelvin in Batchelor or Acheson, Corke and Nagib 1977, a Strouhal source, PREBUILD.md and kits.rs); search for a plan-view car smoke image; write the DGM15 pre-flight charts (line count and spacing per speed, aliasing of 1–3 px lines, CPU cost of the RK2 march). Send the three LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md carries each point confirmed or corrected, the charts and the five-golden notes.
- Done: no

### 3. Reuse gate (step 1b)
Run KPR1–KPR5 and write the inventory into RESEARCH.md (`common::shift` diamonds, `ribbon`, `hero_gear`, `speed`, `label`, `type_sets`, `assets/adas/` meshes, blue-noise tile).
- Done when: the answers are in RESEARCH.md.
- Done: no

### 4. Penpot board (step 2)
On `07 · AeroSmokeTunnel`: pick the flow window size (900×420 recommended), draw cruise (the Fig. 1 picture), drift crossflow with the windward stagnation point and turn-centre bending, the braking fan, the limiter with only the diamonds lit, the gear-change smoke-wire pulse, the FLOW · MODEL tag and the YAW β readout, inside 1440×560. Write the page and board IDs into README.md.
- Done when: four cockpit states and the signature moment are on the board, IDs recorded, exports in `D:\FH6\dashes\aero_smoke_tunnel\boards\`.
- Done: no

### 5. ComfyUI grain (step 3)
Make the smoke-filament grain (4096×4096 seamless, alpha only, ≤3% modulation) on the cloud lane; vet at 1:1 (KPR8, KPR9).
- Done when: the master is on the FH6 drive with an `ASSETS.md` row.
- Done: no

### 6. Blender silhouettes and nozzle (step 4)
Render the plan-view 1 px silhouettes from the `assets/adas/` meshes and the smoke-rake nozzle tile in `recipes/aero_smoke_tunnel.rs`.
- Done when: the runtime files are in `assets/clusters/aero_smoke_tunnel/` with `ASSETS.md` rows, masters on the FH6 drive.
- Done: no

### 7. First build and direction check (step 5)
First build with the silhouette, the rake and the computed lines roughed in; post it; run the DC review and post `DIRECTION CHECK AeroSmokeTunnel`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 8. Build (step 6)
Implement the flow: map and inverse, ψ with α = −β, the rotating-frame term ψ_rel = Im(F) + ½Ω|ζ|², the Föppl pair (r₀/a = 1 + 1.5 sin²β, MODEL), line weight from 1 ÷ |u| clamped 1–3 px, dash phase (d − D(s)) ÷ λ with D capped at 120 px, the stagnation fan |u| ÷ U < 0.3, β hidden below 5 m/s, β rate ≤ 180°/s, |r| ≤ 2.5 rad/s. Silhouette by `car_class` with a capsule fallback.
- Done when: unit tests assert the values of RESEARCH.md §4.2 (1.400000 U, 3.500000 U, 2.12897 U, ψ constancy ≤ 1.1 × 10⁻¹³, the listed ψ values, stagnation points, θ_s = −10.92°).
- Done: no

### 9. Verify (step 7)
`preview-export` (GPU under 0.5 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the updated matrix row (velocity, yaw, distance, brake, class), clippy, rustfmt, the live bench against a scaffold baseline. Confirm the yaw sign at check C or say it is unconfirmed.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/AeroSmokeTunnel/index.html`; write `HANDOVER.md` with departures (window size, rotating frame, Föppl MODEL, spacing mapping, reverse shown) and every MODEL label.
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel and the checker; fix confirmed findings; post `REVIEW PANEL AeroSmokeTunnel`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
