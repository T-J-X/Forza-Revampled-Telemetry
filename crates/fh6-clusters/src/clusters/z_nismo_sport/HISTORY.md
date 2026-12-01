# ZNismoSport: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
TJX asked for Skyline and Nismo twists, "some retro and some modern" (CATALOG.md brief). The code re-cut added this dash as catalog row 68, build #57, Retro category, Modern Digital 2027 family, cockpit, with its scaffold module and an empty recipe `tools/asset-forge/src/recipes/z_nismo_sport.rs`. Evidence: commit `2d1f114a`.

### 2026-11-28 · Pre-build kit
The pre-build batches (pull request #18) made the kit: `hooded_pod_170` and `pod_crystal_170` sprites (three light keys each) and the computed `crackle_black_paint` and `dash_top_leatherette` surfaces, with `manifest.json`, `README.md` and `sheet.png` in `assets/clusters/z_nismo_sport/prebuild/`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3), `ecc75e5e` (batch 3b re-render).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote `RESEARCH.md`: the RZ34 TFT meter in its three modes and the three pod gauges from Nissan's press kits, manual and Japanese catalogue, the Retro OSD key proposal, the tach and pod maths, replacements for turbo speed and voltage, and four LIBRARY GAP lines. It found the kit's crackle paint and chrome-ringed cowl wrong for this car. Evidence: commit `017ee1a9`.

### 2026-11-28 · Pre-research corrections swept into the brief
The catalog brief and `spec.md` gained the "Checked by pre-research" paragraph (red start at noon, idle lower right, modern period-style pods, no crackle paint, 9-speed automatic). Evidence: commit `f21404ad`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Nothing local to copy: no thread, branch, board, master or render existed for this dash. `D:\FH6\dashes\z_nismo_sport\` holds `research\` (copies of `README.md`, `RESEARCH.md`, `spec.md`), `renders\goldens-main\` (the four scaffold goldens from `main`), and empty `boards\` and `masters\`.
