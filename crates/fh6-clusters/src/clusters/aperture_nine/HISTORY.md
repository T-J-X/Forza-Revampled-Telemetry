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
