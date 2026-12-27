# SuminagashiMarble: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut added the dash as one of 24 new scaffold modules: catalog row 62, Abstract category, Fluid / Generative family, cockpit. Evidence: commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"); [mod.rs](mod.rs) draws `common::scaffold`; the recipe is registered and empty.

### 2026-11-28 · Pre-build kit
Three computed 4K surfaces made for the dash: `urushi_lacquer`, `still_water_sheen`, `washi_paper_fibre` (seeds 420001 to 420003 per RESEARCH.md §8). Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3, computed surfaces) and `ecc75e5e` (batch 3b re-render), made on the branch `claude/project-thread-ib67x9` (PR #18), whose history, with its merges `796a0c62` and `77339b13`, is in `main`; [manifest.json](../../../../../assets/clusters/suminagashi_marble/prebuild/manifest.json).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the benchmark (a real Echizen suminagashi sheet), the drop and tine maps checked numerically, the catalog's ring values confirmed, and one correction: the 12 px ring-spacing rule holds only at rest (combing breaks it from 1.213 g), with a capped comb proposed. Drive references folder with `SOURCES.md`. Evidence: commit `c840ac0c`.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief and spec gained the "Checked by pre-research" line (12 px rule at rest only, Lu et al. 2012 confirmed as IEEE CG&A 32(6):26–35, ring 9 clears the side stones by 2.1 px). Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit "Quality audit, 2026-12-01" (`D:\FH6\audit\2026-12-01\findings.md`), written after TJX's "Seriously make sure all threads are correct alot of work looks like shit", has no section for this dash: it has no build to review.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\suminagashi_marble\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\suminagashi_marble\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\suminagashi_marble\research\references\`, and everything else to `D:\FH6\dashes\suminagashi_marble\masters\google-drive\`. On Drive the folder held: `comfyui`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
