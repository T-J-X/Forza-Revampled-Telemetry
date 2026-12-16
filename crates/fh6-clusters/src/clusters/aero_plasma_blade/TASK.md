# AeroPlasmaBlade: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (ONERA water-tunnel delta-wing benchmark); not yet checked by a dash thread. Five reference images are on the FH6 drive.
- Assets: none (no pre-build kit). Board and code: none. Goldens: four hood scaffold goldens.
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Read NASA TN D-3767 Figs 6 and 9 and replace K_p 2.81 and K_v 3.33 if they differ by more than 0.05; search delta-wing sideslip vortex asymmetry; cite a source for the starting vortex and for 343 m/s; confirm which Wikipedia file shows the plasma glow; check B612 Mono is in `assets/fonts/`. Fetch the page-only references (eFluids HW009, ONERA, DVIDS, and the two DBD papers) into `D:\FH6\dashes\aero_plasma_blade\research\references\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each point kept or corrected, with the chart values.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 2. Report the catalog wording
Send the coordinator the two fixes from RESEARCH.md §9 items 1 and 2: the brief's planform "seen from behind and above at 18°", and the maths row's "a dye line released along a radius".
- Done when: the message is sent and its answer is recorded in HISTORY.md.
- Done: no

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, `PathRibbon`, `perspective`, `VirtualLight`, `Hysteresis`, the `shift_led_32` sprites, `accretion_shear_filaments`.
- Done when: the inventory has a yes or no per KPR line.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 4. Penpot board
Take a Penpot copy and draw page `07 · AeroPlasmaBlade`: a 3840×2160 board with the hood envelope 1760×400 from (1040, 1540), four states. Show the 55° delta at the 18.24° view inside 1700 × 380, 1 px rims and three spars, the discharge in 20 steps per side with 1000-rpm ticks, the 16-pod crown strip, the gear in the fuselage on X 1920, the B612 Mono speed on the spine, nine short streamlines, the shift-state vortex spirals and the drift-state separation. Decide the discharge colour, one-sided halo, strip position and burst station. Check `1000+ HP` and a square emblem (`AHP11`) and that bloom stays inside the envelope. Write IDs into `README.md`, export to `D:\FH6\dashes\aero_plasma_blade\boards\`, write the zone table in `mod.rs`.
- Done when: the page holds the four hood states, IDs are in `README.md`, exports are on the FH6 drive.
- Done: yes (2026-12-09, orch-sci-fi: round 1; board drawn, IDs in README.md, exports on D:; orch-reviewers review pending)

### 5. ComfyUI assets
Make `dbd_filament_band_luma` (4096 × 512) and `dye_filament_luma` (2048 × 256), seamless greyscale, raw-material prompts, through `--lane cloud`; vet at 1:1 (`KPR8`, `KPR9`). They dress the band and streamlines and never draw the figure.
- Done when: the masters are in `masters\` and each has a row in `assets/clusters/aero_plasma_blade/ASSETS.md`.
- Done: no

### 6. Blender asset and computed map
Add a polyimide material to the hero library and render `delta_planform_kapton_strip` (rest and two G-swing keys) at the 18.24° view. Compute `lamb_oseen_winding_lut` (1024 × 1) in asset-forge, tested against RESEARCH.md §4.3.
- Done when: both are made, used in the build, and have `ASSETS.md` rows; the library addition is named in the handover.
- Done: no

### 7. First build and direction check
Replace the scaffold: the Kapton strip at full strength, the planform, discharge, strip, gear and speed roughed in. Render with `preview-export --cluster AeroPlasmaBlade`, post the first-build update, then run the DC review once against the ONERA water-tunnel photograph, with the daylight hood contrast check.
- Done when: `DIRECTION CHECK AeroPlasmaBlade` is posted with its decision and the findings are in the handover.
- Done: no

### 8. Build and maths tests
Finish the `Cluster`: discharge steps with a 1-step hysteresis, ticks from `max_rpm`, β hidden below 5 m/s with a 120 ms fade and clamped to ±60°, tip droop labelled MODEL, separation side from slip with the countersteer fallback, boost on the core, the regularised spirals, the incidence MODEL if kept. Tests assert the RESEARCH.md §4 values.
- Done when: `cargo test -p fh6-clusters aero_plasma_blade` passes with those tests.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL (hood), passing twice without a rewrite; `dash_gates` with the matrix row updated (velocity, boost, g_lat and any decoded fields read); GPU under 0.5 ms in the sequence p99 and parked; live bench within 0.3 ms of a scaffold dash; `glance`, `static`, `flash`, `motion`, `cvd` and the sibling sheet with `AeroSmokeTunnel`.
- Done when: each result is in the handover with its real output.
- Done: no

### 10. Handover, closing review, panel, merge
Write `HANDOVER.md` with every departure, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED AeroPlasmaBlade · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
