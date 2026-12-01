# F35HelmetHmd: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-21 · Moved to the ADAS & HUD family
`docs/PROGRESS.md` decision log: seven families were set and `F35HelmetHmd` moved from Sci-Fi to ADAS & HUD, because aviation HUD shares the ADAS grammar.

### 2026-11-22 · First scaffold
Commit `33dcc78a` (Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness) touched this module. Scaffold goldens followed on 2026-11-23 (`be26a4fa`).

### 2026-11-27 · Scaffold goldens for the code re-cut
Commit `49124801` wrote scaffold goldens for the 64 scaffold dashes, this one included, in both views.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` (72 dashes in 9 categories) placed the dash in the Sci-Fi category, ADAS & HUD family, build #28, catalog row 18, cockpit and hood.

### 2026-11-28 · Pre-research
Commit `016a9617` added `RESEARCH.md`, written by the thread "Research the upcoming dashes ahead" from public, unclassified sources. It recreates the virtual HUD page of the F-35 Gen III HMD, finds that the real page shows boxes rather than the brief's tapes, finds that the ±35° flight-path clamp leaves the 560 px window at about 20°, and lists three LIBRARY GAP lines.

### 2026-11-28 · Brief and spec corrected
Commit `f21404ad` swept the pre-research corrections into the catalog brief and `spec.md`.

### 2026-11-30 · Goldens on lavapipe
Commit `b9e65d5f` regenerated every golden on lavapipe in WSL, these eight scaffold goldens included (TJX, 2026-11-30: "WSL lavapipe here").

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" from the fact packet, `RESEARCH.md`, `spec.md`, `README.md`, the audit and the shared rule files. No thread, branch, pull request, board, render, asset or TJX verdict of its own exists yet. The fact packet's "Local work found" section lists nothing local to copy. The FH6 drive folder `D:\FH6\dashes\f35_helmet_hmd\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `masters\prebuild-worktree\computed\` (`hmd_stroke_glow_master.png` and `antiglare_matte_grain` masters) and `renders\goldens-main\` (the eight scaffold goldens); `boards\` is empty.
