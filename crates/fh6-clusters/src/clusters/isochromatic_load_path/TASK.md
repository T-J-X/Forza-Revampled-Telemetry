# IsochromaticLoadPath: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; not yet checked by a dash thread.
- Board, assets, code: none. Goldens: four scaffold goldens only.
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Re-run the Jones-calculus results of §4.3 (background 0.0302 for analyser-only at 10°; I = sin²(πN)·[1 − sin²2ε·sin²2(α − ε)] for the plate sweep) and the load table of §4.4. Find a lawful copy of Sadd Fig. 8-28 and a source on stress freezing before using that name. Fetch R1 to R13 into `D:\FH6\dashes\isochromatic_load_path\research\`. Add the pre-flight charts of `DGM15` (loops per patch for 4-cyl, V8, V12 and EV; fringe aliasing at N up to 8; GPU budget) and the five-golden benchmark notes.
- Done when: `RESEARCH.md` has a dated step-1 section with each pre-research point marked kept or corrected, the charts, and the golden notes; the reference photos are on the FH6 drive.
- Done: no

### 2. Report the maths-row corrections
Send the coordinator the two row changes from RESEARCH.md §9: "for every G at which no wheel lifts", and, if the board wants white light, "white-light isochromatic colours (Michel-Lévy order, 577 nm reference) may be used".
- Done when: the message is sent and its answer is recorded in HISTORY.md.
- Done: no

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: optics, springs, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, blue noise, Exo 2, the ADAS meshes, and the four LIBRARY GAP items.
- Done when: the inventory section exists with a yes or no per KPR line.
- Done: no

### 4. Penpot board
Take a Penpot copy and draw page `07 · IsochromaticLoadPath`: 3840×2160 board, cockpit envelope 1440×560 from (1200, 1515), four states. Show the wing tach with puck and fan, the 13 pills, the gear in the tub, speed on the engine cover, four contact patches, and the trail-brake moment (outside front about 6 loops, inside rear a dim knot) with leaning isoclinic rays. Decide RESEARCH.md §9 items 1, 3, 5 and 6 on the board. Check `1000+ HP` fit and a square emblem in the logo zone (`AHP11`). Write the page and board IDs into `README.md`, export the boards to `D:\FH6\dashes\isochromatic_load_path\boards\`, and write the zone table at the top of `mod.rs`.
- Done when: four states exist on the page, their IDs are in `README.md`, and the exports are on the FH6 drive.
- Done: no

### 5. ComfyUI asset
Make the polycarbonate surface wear, 4096² seamless, roughness and normal only, raw-material prompt, through `--lane cloud`. Vet the tile at 1:1 (`KPR8`, `KPR9`).
- Done when: the master is in `masters\` and its row is in `assets/clusters/isochromatic_load_path/ASSETS.md`.
- Done: no

### 6. Blender assets
Through the hero library: the engraved polariscope angle scale disc (black anodised, 100 divisions) and the single-seater plan-view line art, with the wear map on the chassis rims so the G-driven light glints along them.
- Done when: both are rendered at 4K, used in the build, and each has an `ASSETS.md` row.
- Done: no

### 7. First build and direction check
Replace the scaffold: draw the Blender parts at full strength and rough in the Flamant field, pills, gear and speed. Render with `preview-export --cluster IsochromaticLoadPath`, post the first-build update, then run the DC review once. The cold reviewer and `design:design-critique` compare against the loaded-disc benchmark.
- Done when: `DIRECTION CHECK IsochromaticLoadPath` is posted with a go, go with changes, or no-go, and the findings are in the handover.
- Done: no

### 8. Build and maths tests
Finish the `Cluster`: four Flamant tensors per pixel, N capped at 8, fringes under 3 px faded, `fast` spring with 2% deadband on loads, ε = 45° × clamp(g_lat ÷ 1.2) on `light`, puck on `ribbon` with feed-forward, fan release on `snap`, airborne fade, EV fallback. Tests assert 0.636620, 1.273240 and 1.909859 × P; I = I₀ at N = 0.5; load sums 1.000000 in the §4.4 cases; background 0 for every ε; no NaN at `max_rpm` 0.
- Done when: `cargo test -p fh6-clusters isochromatic_load_path` passes with those tests.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL, passing twice without a rewrite; `dash_gates` with the matrix row updated; GPU under 0.5 ms in the sequence p99 and parked state; live bench within 0.3 ms of the scaffold; `static`, `flash`, `motion`, `cvd` and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 10. Handover, closing review, panel, merge
Write `HANDOVER.md`, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED IsochromaticLoadPath · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".

## Now (2026-12-22 09:58 UTC)
- Lead · Design on board r3 (09:53 UTC): **HOLD, one more picture; the tyres are white light** (`D:\FH6\dashes\isochromatic_load_path\boards\r3_review_orch-reviewers\FINDINGS.md`). Accepted: no nose line, one solid blade per tyre, wider than long, the near-black unloaded tyre.
- Current step: draw r3.1, one picture with cruise, braking into a left-hander, full throttle, shift, limiter on and off, and the compact in the GT-R:
  1. The load path: the whole car is one clear sheet, loaded at the tyres and held at the tub. Close to black at idle and in cruise; the front blades light under braking, the rear ones under power; nothing behind the gear and speed. One solved map per unit load, blended live.
  2. The puck is black with a thin rim, white-hot only on the limiter; the dark half of the flash is that black.
  3. The shift wing shows black fringes with hotter bright ones, and stays the brightest frame.
  4. The compact gets its own drawing: everything that is read at 42 px or more; the logo may fill the rear wing; RPM, half ticks and sidepod lines may go.
  5. RPM and MPH in the full layout about 24 px high, one weight heavier, 2.5:1 at the glance.
- May start now: the Blender sheet with this outline, its edge two thin bright lines with clear material between them (read `film-grade-hardware` first).
- After a pass: send the coordinator the maths-row changes (item 2: white-light colours, the beam and its fringe law, the tyre block tables, the sheet's load maps). Still to do before code: items 1 (check the research) and 3 (reuse gate).
- To redraw a board: `boards\src\r3\run_all.sh` with `FH6_REPO` and `ISO_CACHE` set (about 2 minutes; frames, measurements and sheets).
- Blockers: none. No code until the board and its plates pass.
