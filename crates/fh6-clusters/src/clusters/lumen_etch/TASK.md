# LumenEtch: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0; on PR 93 until it merges).
- Board: Penpot page `07 · LumenEtch`, round 2, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); review parked under the pace rule. Assets, code: none. Recipe registered, empty. No pre-build kit.
- Goldens: 4 scaffold goldens (cockpit).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no LumenEtch section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH LumenEtch`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold and keep `02_mid_cruise` full-frame.
- Done when: the introduction is posted, the draft PR is open, the before render is saved.
- Done: no

### 2. Check and extend the research (step 1)
Check every point of RESEARCH.md; fetch the 12 references; open the cast-acrylic data sheets and US 5,901,266; decide PMMA or N-BK7 ("crystal"). Send the five LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md carries each point confirmed or corrected, the material choice and the five-golden notes.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\lumen_etch\references\`; PMMA recommended (critical angle 42.14°); the five-golden notes in section 0

### 3. Reuse gate (step 1b)
Run KPR1–KPR5; record the reuse (`OpticalGlass`, `VirtualLight`, `shift`, `speed`, `tyre_slip`, blue-noise tile, `liquid_glass` studio); compare the `etched_glass_grain` candidate.
- Done when: the answers are in RESEARCH.md.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0

### 4. Penpot board (step 2)
On `07 · LumenEtch` (drawn ahead on 2026-12-01; skeleton changed by RESEARCH.md section 0, "lightguide stacks on a lit sill": the catalog's 40-line arch was the skeleton four Liquid Glass dashes shared). A PMMA sill 1200 × 52 at y +176..+228 lit by 40 LEDs from below, its 40 etched lines rising as the rpm band; the gear as the lit sheet of a 12-sheet stack in a 340 × 250 window; the speed as three 10-sheet stacks (cells on a 100 px pitch); the 17-dot strip at the top fed from its own edge; the tyre-plan stack and the name plate on the right. No outlines: polished side edges stay dark. Show the light-pour show, the gear change and the limiter; four cockpit states. Record the rulings on frost, slab and assets (RESEARCH.md §9 items 1, 2, 7). Write the page and board IDs into README.md.
- Done when: four states and the signature moment are on the board, the rulings are written, IDs recorded, exports in `D:\FH6\dashes\lumen_etch\boards\`.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 2; exports in `D:\FH6\dashes\lumen_etch\boards\`. Left for the thread: the zone table in `mod.rs` (code step); the rulings on frost and the engraving as the light source wait for the family lead)

### 5. Add the optics first
Add PMMA and the light-guide section to `docs/specs/optics.md` with sources, and ask the coordinator to schedule `Dispersion::PMMA` and the light-guide functions in `fh6_kit::optics` with their tests.
- Done when: optics.md holds both sections and the kit work is merged or scheduled.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): PMMA and the light-guide functions are already in `docs/specs/optics.md` and `fh6_kit::optics` with tests (RESEARCH.md section 0); one new gap, the light-fan function, goes into optics.md first

### 6. ComfyUI frost (step 3)
Make the cast-acrylic frost micro-texture (4096² seamless, height plus scatter weight, ≤4%) on the cloud lane; vet at 1:1.
- Done when: the master is on the FH6 drive with an `ASSETS.md` row.
- Done: no

### 7. Blender reference render (step 4)
Render the edge-lit engraved PMMA slab in Cycles (3840×1600 master) and bake the frost normal in `recipes/lumen_etch.rs`; compute the LED angular LUT.
- Done when: the runtime files are in `assets/clusters/lumen_etch/` with `ASSETS.md` rows, masters on the FH6 drive, and κ and λ are calibrated against the render.
- Done: no

### 8. First build and direction check (step 5)
First build with the etch lit from the bottom bar and the data roughed in; post it; run the DC review and post `DIRECTION CHECK LumenEtch`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 9. Build (step 6)
Implement the capped graded etch (ε 25) inside the gear and speed, the uniform etch on the arch and tyre plan, throttle to LED flux 85–100% with λ fixed at 600 (or the brief's λ mapping labelled MODEL), the 40 arch LEDs outside-in with hysteresis, the 17-dot strip, the tyre plan's thermal steps (MODEL until check C) and slip outlines by weight and colour, the front-axle brake tick, "10+" above gear 10.
- Done when: unit tests assert the values listed in AGENTS.md "Done means".
- Done: no

### 10. Verify (step 7)
`preview-export` (GPU under 0.5 ms; brief estimate 0.15 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the updated matrix row (throttle, brake, G, tyre temps and slip), clippy, rustfmt, the live bench against a scaffold baseline.
- Done when: every number and output is in the handover.
- Done: no

### 11. Product page and handover (steps 8 and 9)
Generate `mockups/LumenEtch/index.html`; write `HANDOVER.md` with the departures (material, throttle mapping, floor or graded etch, stylised timings, frost and slab rulings, assets).
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 12. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel (`hmi-design-director` on hat 3A) and the checker; fix confirmed findings; post `REVIEW PANEL LumenEtch`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
