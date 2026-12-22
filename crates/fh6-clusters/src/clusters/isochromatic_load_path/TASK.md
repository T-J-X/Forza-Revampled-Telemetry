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

## Now (2026-12-22 14:58 UTC, resting: this dash is not one of the eight at work; go on when Lead · Efficiency rings)

- **Next step after that:** open the look test's pictures in `D:\FH6\dashes\isochromatic_load_path\renders\2026-12-22_look-sheet\t1\` (`.npy`, linear, 2 px per 4K px; `look_edges.log` ends with `FORGE-OK`). Lay `front`, `body` and `rear` beside the board and the ring photo at 1:1, `_p` polished against `_w` hand-finished. Measure the two edge lines: 2.5:1 or more at the glance, p95 at most 0.20, highlights at most 0.35. Then write the asset-forge recipe for the master.
- **The look test has not run.** It waited its 240 minutes in the local GPU line and gave up at 14:56 UTC, 7 jobs from its turn, so `t1\` does not exist yet. When rung, queue `look.cmd` again (about 3 minutes); meshes, light settings and script are ready in the folder.
- **First when rung:** `git fetch origin`, merge `origin/main` once and take main's copy of `AGENTS.md`, `SKILLS.md` and `TASK.md` (fact-checked, on main since `7ac3db52`), then add what this branch did since 2026-12-09: boards r2 to r3.1, the R0 pass, this section. Correct them where they call the strobe wider than 42 px: on board r3.1 it is 37 x 38 px. Then read `crates/fh6-clusters/src/clusters/AGENTS.md`.
- **Board r3.1 has R0 PASS** (Lead · Design, 11:17 UTC, `D:\FH6\dashes\isochromatic_load_path\boards\r31_review_orch-reviewers\FINDINGS.md`). The code may start for what is light or print: numerals, wing and fringes, tyres, puck, figures. The sheet, its edge and everything seen through it wait for stage 4.
- **Beside the plate, in this order:** (1) the reuse gate `KPR1` to `KPR5` into `RESEARCH.md` (item 3); (2) the coordinator gets the maths-row changes (item 2: white-light isochromatic colours, the beam and its fringe law, the tyre block tables, the sheet's load maps); (3) the code. The kit has no paint that turns a field into fringes, so choose between the dash's own small compute pass (`Images::register_view`, as `fh6_kit::Fluid` does) and a new kit paint, which is a request to the coordinator. `FrameInput` carries no device or queue: look first at how a dash can upload its loads per frame.
- For the code: the wing keeps its pale blue when the car's brand colour is within 25 degrees of hue of the shift orange (13 of 37 brands, Porsche among them), with a test over all brands. Only the puck reads `sig.on_limiter`; the wing and the hoop read `sig.limiter_held` (branch `claude/limiter-hold`, PR 183). No timer of its own.
- To redraw the board: `boards\src\r31\all.sh` (both layouts, about 3 minutes, in the background) or `compact.sh`, with `FH6_REPO` and `ISO_CACHE` as set in them. The 14 r3.1 boards are on the Penpot page (ids in `README.md`). Draft PR 198 is open.
- Held: no Penpot seat, no build job. Blockers: none.
