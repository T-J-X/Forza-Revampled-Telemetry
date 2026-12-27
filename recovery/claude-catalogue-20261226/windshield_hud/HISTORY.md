# WindshieldHud: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · First scaffold
Commit `33dcc78a` (Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness) touched this module. Scaffold goldens followed on 2026-11-23 (`be26a4fa`).

### 2026-11-27 · Scaffold goldens for the code re-cut
Commit `49124801` wrote scaffold goldens for the 64 scaffold dashes, this one included.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` (72 dashes in 9 categories) placed the dash in the Apple Vision category, ADAS & HUD family, build #27, catalog row 16, raised HUD view.

### 2026-11-28 · Pre-research
Commit `016a9617` added `RESEARCH.md`, written by the thread "Research the upcoming dashes ahead". It names the Mercedes S-Class AR-HUD as the benchmark, recommends the two planes of the VW and Audi AR-HUDs, finds that the pad cap of alpha 150 cannot give the gear 7:1 over bright sky, and lists a review backdrop set as a LIBRARY GAP and two code gaps (no raised view in `Layout`; `trail` stores only x and z).

### 2026-11-28 · Brief and spec corrected
Commit `f21404ad` swept the pre-research corrections into the catalog brief and `spec.md`.

### 2026-11-30 · Goldens on lavapipe
Commit `b9e65d5f` regenerated every golden on lavapipe in WSL, these four scaffold goldens included (TJX, 2026-11-30: "WSL lavapipe here").

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. Its cross-dash section on concept dashes applies as a warning (see AGENTS.md).

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" from the fact packet, `RESEARCH.md`, `spec.md`, `README.md`, the audit and the shared rule files. No thread, branch, pull request, board, render, asset or TJX verdict of its own exists yet. The fact packet's "Local work found" section lists nothing local to copy. The FH6 drive folder `D:\FH6\dashes\windshield_hud\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `references\` (seven HUD photographs and diagrams) and `renders\goldens-main\` (the four scaffold goldens); `boards\` and `masters\` are empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\windshield_hud\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\windshield_hud\research\references\`, and everything else to `D:\FH6\dashes\windshield_hud\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
