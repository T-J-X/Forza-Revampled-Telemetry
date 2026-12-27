# DichroicLouvre: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
The Phase 7 setup scaffolded the dash among the 48 dashes of the Phase 3 catalog (catalog row 32). Evidence: commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, ...").

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Liquid Glass category (build #44, shelf 5) and kept its scaffold module and an empty registered recipe. Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the Dichroic Light Field benchmark, the catalog stack checked (0.998704), n_eff 1.7538, the recommendation of a third-order stack, backlit fins and the reflected glint, and the end-fin overlap. Drive references folder with `SOURCES.md`. No pre-build kit: the dash is procedural only by its brief. Evidence: commit `c840ac0c`.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief gained its "Checked by pre-research" line. Evidence: commit `f21404ad`.

### 2026-11-28 · Multilayer stacks added to the kit
optics.md §9 gained "Multilayer stacks" and the kit `optics::multilayer` with its tests, naming this dash; this answers the first LIBRARY GAP line of RESEARCH.md §8 and reads the third-order main band as 519.2 to 584.7 nm. Evidence: commit `f20d1e56` ("Optics: multilayer thin-film stacks by the characteristic matrix").

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash: it has no build to review.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\dichroic_louvre\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\dichroic_louvre\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\dichroic_louvre\research\references\`, and everything else to `D:\FH6\dashes\dichroic_louvre\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Research step 1 and Penpot board, drawn ahead (orch-liquid-glass)
On branch `claude/orch-liquid-glass-d0376d`, PR 93. RESEARCH.md section 0: the thin-film maths checks against cited sources and the kit already has the stack code (`optics::multilayer`); the real Carpenter fins are horizontal; a first-order stack gives the saturated transmitted colours the photos show. The skeleton changed: two louvre towers instead of the arch round the gear that four Liquid Glass dashes shared. 16 reference photos. Penpot page `07 · DichroicLouvre` (IDs in README.md), round 2. Review parked under the pace rule.
