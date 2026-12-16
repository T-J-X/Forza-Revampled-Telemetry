# KaleidoscopeMirror: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; not yet checked by a dash thread.
- Assets: the pre-build kit (`eyepiece_ring_380`, `chip_glass_inclusions`) is on `main`. Board and code: none. Goldens: four scaffold goldens only.
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Read the 1819 kaleidoscope treatise (Gutenberg or the archive.org scan) for light loss and the polyangular scope; find a photo taken through a Bush eyepiece; check a protected-aluminium reflectance curve at grazing angles. Re-run the copy count, R^n table and pendulum frequencies of §4. Check whether FH6 reports N mid-shift (§6). Fetch the 14 reference images to `D:\FH6\dashes\kaleidoscope_mirror\research\`. Add the `DGM15` pre-flight charts and the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each pre-research point kept or corrected, with the charts and golden notes; the photos are on the FH6 drive.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)

### 2. Refresh the stale spec
Ask the coordinator to refresh `spec.md`'s body (0.25 m chips, "between 1 Hz and 0.5 Hz", "8% per bounce") to the catalog's 0.36 m and R wording, or list it as a departure.
- Done when: the request is sent and its answer is recorded in HISTORY.md.
- Done: no

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: the two kit items, the `liquid_glass` studio plate, the `hakosuka_s20` jewel lamps, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, Exo 2 and Barlow Semi Condensed. Vet `chip_glass_inclusions` at the chips' runtime size (`KPR8`).
- Done when: the inventory has a yes or no per KPR line and the downsized inclusion map is judged.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)

### 4. Penpot board
Take a Penpot copy and draw page `07 · KaleidoscopeMirror`: 3840×2160 board, cockpit envelope 1440×560 from (1200, 1515), four states, and the figure at gears 1, 2, 3 and 6. Show the ten lamps at y −300, the Ø190 true-black core with the gear, the Ø380 figure at (0, −30), the 240° arc at r 215, speed at (+390, −30) and the felt force at (−390, −30). Decide §9 items 1 (neutral and reverse), 2 (EVs), 3 (R), 5 (direct wedge at 6 o'clock), 7 (chip pivots) and 9 (damping) on the board, and the gear-change form (G1 fade or G2 hinge). Check `1000+ HP` and a square emblem (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\kaleidoscope_mirror\boards\`, and write the zone table in `mod.rs`.
- Done when: the page holds the four states and the four gear figures, IDs are in `README.md`, exports are on the FH6 drive.
- Done: no

### 5. ComfyUI asset
Make the ground-glass diffuser disc, 4096² seamless, at most 3% luminance modulation, raw-material prompt, through `--lane cloud`; vet at 1:1 (`KPR8`, `KPR9`).
- Done when: the master is in `masters\` and its row is in `assets/clusters/kaleidoscope_mirror/ASSETS.md`.
- Done: no

### 6. Blender assets
Through the hero library: the eight cut-glass chips in three shapes with normal and thickness maps, and the two ampoules with a separate bubble if the board keeps them. Use the `eyepiece_ring_380` sprite for the ring.
- Done when: the chips are rendered, used in the build, and each has an `ASSETS.md` row.
- Done: no

### 7. First build and direction check
Replace the scaffold: the eyepiece ring and chips at full strength, the mirror copies roughed in, lamps, arc, gear and speed. Render with `preview-export --cluster KaleidoscopeMirror`, post the first-build update, then run the DC review once against the Bush benchmark.
- Done when: `DIRECTION CHECK KaleidoscopeMirror` is posted with its decision and the findings are in the handover.
- Done: no

### 8. Build and maths tests
Finish the `Cluster`: θ = 180° ÷ n with n clamped to 10, copies with R^k, chips as damped pendulums (ζ from the board) on a 2 ms substep, |a| clamped to 1 g, Beer-Lambert overlap with the 0.02 floor, 35% cap, the gear-change form from the board, the EV and neutral rules. Tests assert the values of RESEARCH.md §4.5.
- Done when: `cargo test -p fh6-clusters kaleidoscope_mirror` passes with those tests.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL, passing twice without a rewrite; `dash_gates` with the matrix row updated (`g_lat`, `g_long`, `throttle`, `idle_rpm` added if read); GPU under 0.5 ms in the sequence p99 and parked state; live bench within 0.3 ms of the scaffold; `motion`, `flash`, `static`, `cvd` and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 10. Handover, closing review, panel, merge
Write `HANDOVER.md`, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED KaleidoscopeMirror · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
