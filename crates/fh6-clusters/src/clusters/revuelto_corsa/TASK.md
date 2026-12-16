# RevueltoCorsa: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (the four Revuelto mode screens read); not yet checked by a dash thread.
- Assets: the pre-build `forged_composite_large_chips`; the pod and the grille were left to the thread. Board and code: none. Goldens: four scaffold goldens only.
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## State on 2026-12-16

- Build chat "Build RevueltoCorsa dash" (worktree branch `claude/dash-revuelto-corsa-db63c0`), orchestrator orch-supercar.
- Current step: 4, the board. Board v3 drawn and self-checked (`D:\FH6\dashes\revuelto_corsa\boards\v3\check\CHECK_v3.md`); P1 posted; R0 requested from orch-supercar. Penpot page `07 · RevueltoCorsa`: upload of the v3 frames queued on the penpot lane.
- Next: R0 answer (fix on the board if any no), then Lead · Design; then plates (ComfyUI hex tiles and forged composite, Blender rotors and light-guide profile) on the 3070 through gpu-lock, then Tools · Asset check.
- Blockers: none; the Penpot seat queue is long.
- Step 5's "--lane cloud" is closed (AGENTS rule 15): plates run on the local lane.

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Find one owner video showing a cold start and the limiter on the screen; read the Corsa corner-gauge labels at full size; try Lamborghini's HMI page again; check the torque field's unit. Fetch photos 1 to 10 to `D:\FH6\dashes\revuelto_corsa\research\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each inventory line confirmed or corrected, and the photos are on the FH6 drive.
- Done: no

### 2. Report the catalog wording
Send the coordinator the corrections at the end of RESEARCH.md §9: the honeycomb is in every mode screen and Y-like frame lines in three; the rev display is a round dial in Città, Strada and Sport and a wide arc in Corsa; the drive-mode rotor is red.
- Done when: the message is sent and its answer is recorded in HISTORY.md.
- Done: no

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: the large-chip composite, `ShiftLights`, `GBall`, `HeroGear`, `TabularSpeed`, `LogoZone`, the arc tach or `PathRibbon`, `Hysteresis`, the fonts; record that `forged_carbon_marble` is excluded.
- Done when: the inventory has a yes or no per KPR line.
- Done: no

### 4. Penpot board
Take a Penpot copy and draw page `07 · RevueltoCorsa`: 3840×2160 board, cockpit envelope 1440×560 from (1200, 1515), four states, in the Corsa look and the Strada look. Show the honeycomb ground, the Corsa arc (chord 0.73 of the width, sagitta 0.091 of the chord, numerals 0 to 10, red end, lit marker), the Y shift strip from (±390, −300) to the pod's crown, the 300 px hexagon pod with the outlined gear and its neighbouring gears, speed under the pod, the two wing panels (power right, pedals and G left), and the replacements (Ricarica cell MODEL, THRUST rotor, tyre strips). Check a 4-digit power value and a square emblem (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\revuelto_corsa\boards\`, write the zone table in `mod.rs`.
- Done when: both looks' four states are on the page, IDs are in `README.md`, exports are on the FH6 drive.
- Done: no (v3 drawn and exported 2026-12-16; Penpot upload and IDs pending, R0 open)

### 5. ComfyUI asset
Make the hexagonal mesh for the wing panels (and, if needed, the larger-chip forged composite), 4096² seamless, raw-material prompt, through `--lane cloud`; vet at 1:1 (`KPR8`, `KPR9`).
- Done when: the master is in `masters\` and its row is in `assets/clusters/revuelto_corsa/ASSETS.md`.
- Done: no

### 6. Blender assets
Add a hexagon outline and perforation to the hero library, then render the 300 px hexagon pod (forged-composite body, machined and anodised chamfers) and the slanted Y cell caps, three light azimuths each. Compute the honeycomb mask.
- Done when: each is made, used in the build, and has an `ASSETS.md` row; the library additions are named in the handover.
- Done: no

### 7. First build and direction check
Replace the scaffold: the pod and cell caps at full strength, the honeycomb, arc, Y, gear and speed roughed in. Render with `preview-export --cluster RevueltoCorsa`, post the first-build update, then run the DC review once with real-vs-render sheets against photos 1 and 2.
- Done when: `DIRECTION CHECK RevueltoCorsa` is posted with its decision and the findings are in the handover.
- Done: no

### 8. Build and tests
Finish the `Cluster`: the arc to ceil(max ÷ 1000), the Y cells by `shift_fraction` with a latched limiter, the stem and rim at 1.0, the ribbon roll on gear change, power in `power_unit`, torque fallback, the MODEL readouts labelled, `RevueltoCorsaLook` parsed from `config.extra` when the config changes. Tests assert the RESEARCH.md §4 values.
- Done when: `cargo test -p fh6-clusters revuelto_corsa` passes with those tests.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL, passing twice without a rewrite; `dash_gates` with the matrix row updated (power, throttle, brake, g_lat, g_long and any decoded fields read); GPU under 0.5 ms in the sequence p99 and parked; live bench within 0.3 ms of a scaffold dash; `glance` on the arc, `flash`, `static`, `motion`, `cvd`, the 3× macro and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 10. Handover, closing review, panel, merge
Write `HANDOVER.md` with every kept part and departure, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED RevueltoCorsa · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".

### 2026-12-16, after R0
- Board v3.1 passed R0 (orch-supercar, 11:50) and is with Lead · Design (`reviewers\requests\20261216-1150_RevueltoCorsa_v3.1.md`). It is uploaded to Penpot (ids in README).
- Plate recipe prepared: `tools/asset-forge/src/recipes/revuelto_corsa.rs`, plan in `D:\FH6\dashes\revuelto_corsa\plates\PLATES.md`. The ComfyUI bead-blast macro feeds two Blender plates (Corsa and Strada) at 3 key azimuths each. Its tests, clippy and fmt pass. **Not rendered until Lead · Design passes the board.**
- Carried to code: the WCAG >3-flashes-in-1-s count on a sequence of at least 60 frames.
