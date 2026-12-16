# Lightpainter: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (Stelvio long-exposure benchmark); not yet checked by a dash thread.
- Assets: none (no pre-build kit). Board and code: none. Goldens: eight scaffold goldens (cockpit and hood).
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. View the Stelvio photo (R1) at 1:1 for stacked hairpins and lamp colours (B4, B5); read one light-trail guide; find a source for white reversing lamps; list the check C items (sign of world y, rewind behaviour, `distance_traveled` reset). Fetch R1 to R12 to `D:\FH6\dashes\lightpainter\research\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each point kept or corrected, and the photos are on the FH6 drive.
- Done: no
Open (2026-12-09): RESEARCH.md section 11 is dated and has the five-golden notes, but only 6 of the 12 photos are on D: (four Commons files were rate-limited), and the Stelvio photo was not checked for stacked hairpins and lamp colours beyond section 11.1 V6.

### 2. Report the catalog wording and the kit request
Send the coordinator the brief and row corrections of RESEARCH.md §4 ("stops (exposure compensation sense)"; "−3 stops to the limiter, over-range mark beyond") and, if the board needs it, the request for a kit `BlendMode::Max`.
- Done when: the message is sent and its answer is recorded in HISTORY.md.
- Done: no
Open (2026-12-09): no message to the coordinator is recorded and HISTORY.md has no answer (the BlendMode::Max request is only written in RESEARCH.md 11.4 and 11.8).

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: `fh6_core::trail`, `perspective`, the blue-noise tile, the blade swatch, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, `VirtualLight`, `Hysteresis`, the paint and instance budgets.
- Done when: the inventory has a yes or no per KPR line.
- Done: no
Open (2026-12-09): RESEARCH.md section 11.3 answers KPR1, KPR2, KPR3 and KPR5 yes, but KPR4, KPR8 and KPR9 are NOT ASSESSED.

### 4. Penpot board
Take a Penpot copy and draw page `07 · Lightpainter`: a 3840×2160 board per view, cockpit envelope 1440×560 from (1200, 1515) and hood envelope 1760×400 from (1040, 1540), four states each. Show the 2 km streak in elevation from the pitch-38° camera, the altitude curtain, the nine-pod shutter strip, the exposure meter from −3 stops to the limiter with the over-range mark, the gear and speed couplet in viewfinder corners, and the axle split in the drift state. Decide the scale end, brightness rule, split exaggeration, camera placement and best-lap exposure. Check `1000+ HP` and a square emblem (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\lightpainter\boards\`, write the zone tables (one per view) in `mod.rs`.
- Done when: both views' four states are on the page, IDs are in `README.md`, exports are on the FH6 drive.
- Done: yes (2026-12-09: page 07 · Lightpainter, cockpit R1_A to R1_D and hood R1H_A to R1H_D with ids in README.md, PNGs on D: boards\R1 and R1_hood; review open)
Open (2026-12-16): R1 was not a pass. Board R2 (4K frames, cockpit A to F, hood A to E) is at R0 with Lead · Design; its Penpot import waits for a seat. Done again when R0 passes and the R2 board ids are in README.md.

### 5. ComfyUI asset
Make the long-exposure dark-frame grain, seamless 4096², ≤ 2% modulation, raw-material prompt, through `--lane cloud`; vet at 1:1 (`KPR8`, `KPR9`).
- Done when: the master is in `masters\` and its row is in `assets/clusters/lightpainter/ASSETS.md`.
- Done: no

### 6. Blender asset and computed maps
Through the hero library: the shutter blade sprite (rest and two G-swing keys). In asset-forge: the 18-point diffraction star and the streak cross-section table.
- Done when: each is made, used in the build, and has an `ASSETS.md` row.
- Done: no

### 7. First build and direction check
Replace the scaffold: blades at full strength, the trail ring and streak roughed in, meter, gear and speed, in both views. Render with `preview-export --cluster Lightpainter`, post the first-build update, then run the DC review once against the Stelvio photo.
- Done when: `DIRECTION CHECK Lightpainter` is posted with its decision and the findings are in the handover.
- Done: no

### 8. Build and maths tests
Finish the `Cluster`: the 1,024-node ring with arc length, fade by distance, width from speed, brightness from throttle (or dwell), the `warning` core at +2.32 stops, β hidden below 5 m/s, the axle split, the jump reset at 100 m, the stop scale with 60 rpm hysteresis, colour runs inside the paint budget. Tests assert the RESEARCH.md §4 values.
- Done when: `cargo test -p fh6-clusters lightpainter` passes with those tests.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL for both views, passing twice without a rewrite; `dash_gates` with the matrix row grown; GPU under 0.5 ms (brief: under 0.06 ms for the streak) in every view and parked; live bench within 0.3 ms of a scaffold dash; `glance`, `flash`, `motion`, `static`, `cvd`, `DGM12` view switches and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 10. Handover, closing review, panel, merge
Write `HANDOVER.md` with every departure, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED Lightpainter · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
