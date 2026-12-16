# EvaBioSync: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; not yet checked by a dash thread.
- Assets: the pre-build `cell_nucleus_grain` on `main`; no bespoke asset; recipe registered, empty.
- Board, code: none. Goldens: 4 scaffold goldens (cockpit).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no EvaBioSync section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH EvaBioSync`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold and keep `02_mid_cruise` full-frame.
- Done when: the introduction is posted, the draft PR is open, the before render is saved.
- Done: no

### 2. Check and extend the research (step 1)
Check every point of RESEARCH.md; fetch the 14 references; read the Biostat B brochure, Hexcel HexWeb, Gillespie or Milliken on K_us, Rajamani on the grip bound; ask the coordinator to fix the catalog's maths row and "Flash and telemetry" bullet on yaw rate. Send the four LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md carries each point confirmed or corrected and the five-golden notes.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 3. Reuse gate (step 1b)
Run KPR1–KPR5; vet `cell_nucleus_grain` at 1:1; record the reuse (`shift`, `hero_gear`, `speed`, `ribbon`, `VirtualLight`, the shared LED and anti-glare kit pieces) and the hexagon set shared with RevueltoCorsa.
- Done when: the answers are in RESEARCH.md.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 4. Penpot board (step 2)
On `07 · EvaBioSync`: decide what "44 px cells" measures and fit the wings in 1440×560 (corner to corner at a 20° sweep, or 12 columns); 84 lit cells and 6 unlit shoulders; the capsule, strip, speed, scope with erase bar and SYNC with its limit; phase-lock fused and split; braking barrier rims; the upshift ripple with a shift marker; the limiter; four cockpit states. Write the page and board IDs into README.md.
- Done when: four states and the signature moment are on the board, IDs recorded, exports in `D:\FH6\dashes\eva_bio_sync\boards\`.
- Done: yes (2026-12-09, orch-sci-fi: round 1; board drawn, IDs in README.md, exports on D:; orch-reviewers review pending)

### 5. ComfyUI culture plate (step 3)
Make `confluent_culture_defocus_4096` (seamless, ≤6% after tint) on the cloud lane, raw material words only; vet at 1:1.
- Done when: the master is on the FH6 drive with an `ASSETS.md` row.
- Done: no

### 6. Blender hexagon hardware (step 4)
Add a hexagon primitive to the hero library and render `honeycomb_cell_44`, `hex_capsule_300` and `hex_pod_cap_36` in `recipes/eva_bio_sync.rs`.
- Done when: the runtime sprites are in `assets/clusters/eva_bio_sync/` with `ASSETS.md` rows, masters on the FH6 drive, and the shared primitive is named in the handover.
- Done: no

### Steps 5 and 6: where they stand (2026-12-16, paused for Bugatti's 3070 time)
- Shared primitive (step 6): `hex_normal`, `hex_corners`, `Outline::hexagon` and `hex_sweep` in `tools/asset-forge/src/hero/geom.rs` (commit 48f6b614), tested.
- Recipe: `tools/asset-forge/src/recipes/eva_bio_sync.rs`. Culture plate: two SDXL candidates, `eva_bio_sync_confluent_culture_defocus_a` (seed 640101) and `_b` (seed 640102), 4096 px, the cookbook's seam pass. Blender sprites at 4× (`MASTER_SCALE`), box-filtered to 1:1: `cell_off`, `cell_lit` (48 px), `capsule` (320 px), `lamp_off`, `lamp_on` (40 px), three light keys each, 192 samples, rig power 0.45.
- Render 1 (13:49 UTC, masters in `D:\FH6\dashes\eva_bio_sync\masters\`, sheet `review\plates_r1\P3_render1_sheet.png`) failed the 1:1 vet: culture a read as pebbles; culture b tiled with hard seams (seam score 13.4) and cells about 800 px across; the unlit cell walls peaked at 0.29 linear (cap 0.20); the lit gel, the lit lens and the capsule lip clipped to white.
- Render 2 tuning (in the working tree, compiled once render 2 runs): foil base `FOIL_BASE` 0.42, `GEL_GLOW` 0.6, `LAMP_GLOW` 0.8, capsule lip roughness `CAPSULE_LIP_ROUGH` 0.16, and the culture prompt asks for a 10× field of hundreds of small flat cells, with pebbles and relief in the negative. Same seeds.
- Re-run (after the 12-22 reset or when the Project Lead rings): in one build-lane slot (`CARGO_TARGET_DIR=C:/fh6-targets/dash-eva-bio-sync`, `CARGO_BUILD_JOBS=4`) run `cargo test -p asset-forge --bin asset-forge -- hero::geom eva_bio_sync`, `cargo clippy -p asset-forge --all-targets -- -D warnings` and `cargo build --release -p asset-forge`; then `gpu-lock run --lane local --thread EvaBioSync --minutes 75 -- C:/fh6-targets/dash-eva-bio-sync/release/asset-forge.exe --masters eva_bio_sync build --set eva_bio_sync` from the repo root. Restore the four shared ledgers it rewrites (`assets/ASSETS.md`, `assets.json`, `contact-sheet.html`, `forge.lock.json`) before committing. Vet at 1:1 (unlit max ≤ 0.20 linear, no clipped white, culture seam score under 3 and cells small), post P3/P4, then the Tools · Asset check row and Lead · Design's 1:1 look.

### 7. First build and direction check (step 5)
First build with the rendered cells, capsule and pods at full strength and the data roughed in; post it; run the DC review and post `DIRECTION CHECK EvaBioSync`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 8. Build (step 6)
Implement the wing fill along one mirrored spine with 100 rpm hysteresis, the 14-pod strip, the demand trace r = V δ ÷ (L + K_us V²) with the learned grip cap, the response from yaw rate (fallback a_lat ÷ V, MODEL), gap shading and US/OS labels, SYNC from combined slip, steady priority marks, barrier rims at most 0.8 Hz, the upshift ripple, the low-speed blend (zero under 3 m/s, full at 6 m/s), K_us in `config.extra`.
- Done when: unit tests assert the values listed in AGENTS.md "Done means".
- Done: no

### 9. Verify (step 7)
`preview-export` (GPU under 0.5 ms; brief estimate 0.2 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the grown matrix row, clippy, rustfmt, the live bench against a scaffold baseline.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/EvaBioSync/index.html`; write `HANDOVER.md` with the departures (film references dropped, cell size, 84 or 90, steer model values, alarm flashing as steady marks, erase bar, barrier rate, bioreactor labels).
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel (`hmi-design-director` on hat 3C) and the checker; fix confirmed findings; post `REVIEW PANEL EvaBioSync`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
