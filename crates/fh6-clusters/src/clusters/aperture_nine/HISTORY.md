# ApertureNine: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-11-22 · Catalog row and scaffold
Phase 7 setup put the dash in the catalog as row 34 (a new concept) and added its scaffold module, registry entry and per-cluster tooling. Evidence: commit `33dcc78a`.

### 2026-11-27 · Benched as a scaffold
The host CPU phase's live bench lists "Aperture Nine" (CPU per frame 0.623 / 0.783 ms p50 / p99) while its module was the scaffold. Evidence: `docs/perf/render-kit.md`; root `AGENTS.md` directive 7.

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Liquid Glass category, build #53, Modern Digital 2027 family, cockpit, and registered its empty recipe `tools/asset-forge/src/recipes/aperture_nine.rs`. Evidence: commit `2d1f114a`.

### 2026-11-28 · Pre-build kit
The pre-build batches (pull request #18) made the `brushed_black_titanium_blade` swatch, with `manifest.json`, `README.md` and `sheet.png` in `assets/clusters/aperture_nine/prebuild/`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3), `ecc75e5e` (batch 3b re-render).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote `RESEARCH.md`: the Canon RF15-35mm benchmark, the nine-disc iris maths checked and recomputed, the round-at-idle against round-at-shift contradiction and its tangency fix, the pivot model, the entrance pupil, and three LIBRARY GAP lines (multilayer coating, ghosts, diffraction star). `docs/specs/optics.md` cites its Zeiss source as [S39], "as read by the ApertureNine research (2026-11-28)", and §9 now holds the multilayer stack. Evidence: commit `191968d2`; `docs/specs/optics.md` §9 and §14.

### 2026-11-28 · Pre-research corrections swept into the brief
The catalog brief and `spec.md` gained the "Checked by pre-research" paragraph (maths holds; tangency at shift; the Canon benchmark; `snap` for no overshoot). Evidence: commit `f21404ad`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Nothing local to copy: no thread, branch, board, master or render existed for this dash. `D:\FH6\dashes\aperture_nine\` holds `research\` (copies of `README.md`, `RESEARCH.md`, `spec.md`), `renders\goldens-main\` (the four scaffold goldens from `main`), and empty `boards\` and `masters\`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\aperture_nine\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\aperture_nine\research\references\`, and everything else to `D:\FH6\dashes\aperture_nine\masters\google-drive\`. On Drive the folder held: `hero_prebuild_aperture_nine_brushed_black_titanium_blade`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Research step 1 and Penpot board, drawn ahead (orch-liquid-glass)
On branch `claude/orch-liquid-glass-d0376d`, PR 93. RESEARCH.md section 0: new skeleton "a lens on a horizon line", where the iris itself is the tach (r 200 to r 128); real blades are matte, so the brushed highlight moves to the turned ring; the pre-built blade swatch is rejected; the pinwheel seams are exact geometry; gear "10" needs cap 160; 26 points corrected; 15 reference photos. Penpot page `07 · ApertureNine` (IDs in README.md), round 3. Review parked under the pace rule; to be compared with SapphireMystery (both round at X 1920).
