# CarplayIsland: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Dash added to the catalog
TJX asked for it: "apple vision style, carplay inspired" (recorded in the brief in CATALOG.md). Build #18, catalog row 53, Apple Vision category, Liquid Glass family, cockpit. Its brief was first written without a web check.

### 2026-11-28 · Scaffold module
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") added `mod.rs` (the shared under-construction frame), `spec.md`, `README.md` and the empty recipe `tools/asset-forge/src/recipes/carplay_island.rs`. The four scaffold goldens `tests/golden/images/CarplayIsland_0[1-4]_*.png` on `main` show that frame (their commit date is not in the sources).

### 2026-11-28 · Pre-research
Commit `aa656d74` ("Pre-research: CymaticResonanceField, VisionPetals, AmgOneF1, VernierLoupe, CarplayIsland, Gt3RsApogee") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": the real target is the Aston Martin CarPlay Ultra cluster (R1 to R17); the 0.3388 s spring checks; the shift lights would trail the revs by 143 ms unless the spring target is fed forward; the "sapphire normal map" of the brief does not exist; two LIBRARY GAP lines (a studio environment with a long key strip, a cyclorama plate). No image could be fetched in that pass. The research note was updated the same day for the 88-field decoder (`main` 60c99c9): a real fuel arc and a tyre temperature arc.

### 2026-11-28 · Pre-build library
No kit for this dash: PREBUILD.md lists it among the dashes that reuse the `liquid_glass` studio plate (seed 77203).

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") rewrote the brief from Apple's, Aston Martin's and the press's own pages and added the "Checked by pre-research" line.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\carplay_island\` holds `research\` (README.md, RESEARCH.md, spec.md), `references\` (Apple and Aston images), `masters\prebuild-worktree\envs\studio_env\`, `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\carplay_island\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\carplay_island\research\references\`, and everything else to `D:\FH6\dashes\carplay_island\masters\google-drive\`. On Drive the folder held: `comfyui`, `prebuild`, `prebuild_carplay_island_studio_env`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
