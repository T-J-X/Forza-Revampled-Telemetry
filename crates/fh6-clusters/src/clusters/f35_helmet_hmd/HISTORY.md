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

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\f35_helmet_hmd\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\f35_helmet_hmd\research\references\`, and everything else to `D:\FH6\dashes\f35_helmet_hmd\masters\google-drive\`. On Drive the folder held: `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build chat opened
The build chat "Build F35HelmetHmd dash" (worktree branch `claude/dash-f35-helmet-hmd-961739`) started from orch-sci-fi's brief: board r3 passed (orch-reviewers' re-gate 2026-12-09); the SHIFT and hood G re-checks were left open; the green and the TV viewing distance wait on TJX. The chat re-checked both open points on the r3 exports (yes, both; `RESEARCH.md` 11.9), posted P1 (`D:\FH6\dashes\f35_helmet_hmd\POSTS.md`), and decided the bespoke assets: a ComfyUI night cloud-deck tile and a Blender perspective deck band from it, shown dim inside the attitude window (replacement B of the DAS video).

### 2026-12-16 · TJX: 1 m and the real yellow-green
Through the Project Lead (asked in its chat about 13:30 UTC). TJX: viewing distance "About 1 m"; green "Real yellow-green". `#66FF4D` stays the default (configurable). The build chat's size check at 1 m (`RESEARCH.md` 11.10): every type size passes as drawn; strokes go from 4 to 3 px on board r4.

### 2026-12-16 to 2026-12-22 · Cloud deck, rounds 1 to 4
Rounds 1 and 2 (`_a` to `_d`) failed the chat's own 1:1 vet: skies with a horizon and a seam cross, then cracked mud on a grid. Round 3's `_f` went to Tools · Asset check, which sent it back on 2026-12-21 (A11, the seam lattice) and 2026-12-22 (A4, hard separate balls where a real deck is soft mounds that touch). Round 4 measures NASA's MODIS photo of the deck off Chile, computes a layout of that form, and tiles without the half-offset seam pass (`RESEARCH.md` 11.11). The night tone Asset check approved stays.
