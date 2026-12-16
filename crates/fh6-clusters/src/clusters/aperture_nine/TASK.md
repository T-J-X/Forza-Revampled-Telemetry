# ApertureNine: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0, 26 points corrected; on PR 93 until it merges).
- Assets: the pre-build swatch `brushed_black_titanium_blade` (rejected for the blades in RESEARCH.md section 0). Board: Penpot page `07 · ApertureNine`, round 3, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); review parked under the pace rule. Code: none. Goldens: four scaffold goldens only.
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Time photo 5 (the Hasselblad iris video) frame by frame; check the blade edge is a circular arc on photo 3; re-read the Zeiss ghost formula; look for a maker's figure on how far a rounded iris stays round. Re-run the §4.1 table. Fetch the 13 direct-URL photos to `D:\FH6\dashes\aperture_nine\research\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section marking each point kept or corrected, and the photos are on the FH6 drive.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\aperture_nine\references\`; 15 photos; the blades are matte and the pre-built blade swatch is rejected (flat maps)

### 2. Report the catalog wording
Send the coordinator the two fixes from RESEARCH.md §9 items 1 and 7: the Signature line and maths row say "nine edges touch the r 128 ring at shift" instead of "one perfect circle", and the References line names the Canon RF15-35mm F2.8 L (or the NIKKOR Z 85mm f/1.8 S) instead of the 11-blade Summilux.
- Done when: the message is sent and its answer is recorded in HISTORY.md.
- Done: no

### 3. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: the blade swatch, the studio plate, `OpticalGlass`, `Profile::magnifier`, `VirtualLight`, `optics::multilayer`, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, `Hysteresis`, the fonts.
- Done when: the inventory has a yes or no per KPR line.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0 (KPR1–5 yes, KPR8 yes for the swatch, KPR6, 7, 9 not assessed)

### 4. Penpot board
Page `07 · ApertureNine` (drawn ahead on 2026-12-01; skeleton changed by RESEARCH.md section 0.7, "a lens on a horizon line": the brief's numbered 300° ring and blade-tip pointer made the arc-round-the-gear skeleton the siblings shared). The nine-blade iris is the tach: the opening closes from r 200 at idle to r 128 at the shift rpm, its seams unfurling into a pinwheel; at shift the flats touch an etched r 128 ring that lights in nine places. Light under the iris shows through the opening; the gear (cap 200, 160 for "10") sits on a black core; matte blades, a turned retaining ring carries the brushed highlight. Speed at (+420, −20) with the light-meter ladder under it, boost at (−420, −20), logo or name at (−420, +100), the 15-pill strip on top. Check that a 4-digit power value and a square emblem fit (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\aperture_nine\boards\`, write the zone table in `mod.rs`.
- Done when: the page holds the four states, IDs are in `README.md`, exports are on the FH6 drive.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 3; exports in `D:\FH6\dashes\aperture_nine\boards\`. Left for the thread: the zone table in `mod.rs` (code step)

### 5. ComfyUI asset
Make one bespoke visible surface for the hardware (the housing finish the board picks), 4096² seamless, raw-material prompt, through `--lane cloud`; vet at 1:1 (`KPR8`, `KPR9`). Nothing goes inside the glass.
- Done when: the master is in `masters\` and its row is in `assets/clusters/aperture_nine/ASSETS.md`.
- Done: no

### 6. Blender assets
Through the hero library: the nine blades with the swatch rotated per blade, the lens housing and the engraved ring, plus environment and normal maps for the element.
- Done when: each is rendered at 4K, used in the build, and has an `ASSETS.md` row.
- Done: no

### 7. First build and direction check
Replace the scaffold: the Blender hardware at full strength, the iris and element roughed in, pills, gear and speed. Render with `preview-export --cluster ApertureNine`, post the first-build update, then run the DC review once against Canon photos 1 and 2.
- Done when: `DIRECTION CHECK ApertureNine` is posted with its decision and the findings are in the handover.
- Done: no

### 8. Build and maths tests
Finish the `Cluster`: R_b = 200, e = 72 t with a 100 rpm floor on (shift − idle), the clamp at r 128, the iris under the magnifier at r ÷ m, `snap` on upshift, the rim flash dropped in reduced flash, the ladder from `g_long`, boost in bar. Tests assert the RESEARCH.md §4.5 values.
- Done when: `cargo test -p fh6-clusters aperture_nine` passes with those tests.
- Done: no

### 9. Verify
Goldens on lavapipe in WSL, passing twice without a rewrite; `dash_gates` with the matrix row updated (`idle_rpm`, `g_long`, `g_lat`, `boost` added if read); GPU under 0.5 ms in the sequence p99 and parked state; live bench within 0.3 ms of a scaffold dash; `glance`, `stretch`, `flash`, `static`, `motion`, `cvd`, the 3× macro and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 10. Handover, closing review, panel, merge
Write `HANDOVER.md` with every departure, walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED ApertureNine · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
