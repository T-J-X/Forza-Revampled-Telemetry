# ArNavWayfinder: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness ..."): the module was scaffolded with the shared under-construction frame.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"): the dash sits in the Apple Vision category, catalog row 17, build #36, family ADAS & HUD, cockpit and hood, target `concept`; recipe registered empty.

### 2026-11-28 · Pre-build: no kit
PREBUILD.md on the pre-build branch (PR #18) lists this dash among those "procedural only by their briefs"; no kit was made.

### 2026-11-28 · Pre-research
Commit `482aa871` ("Pre-research: GtrNismoMfd, SapphireMystery, ArNavWayfinder, NeuralCyberSynapse, SynthwaveOutrun, Gt7ModularTripod") by the thread "Research the upcoming dashes ahead": `RESEARCH.md` names MBUX AR navigation as the benchmark, finds the driving line is one signed byte that cannot draw the road ahead, corrects four lines of the brief (lap fields decoded, memory size, ghost colour, ghost place) and lists no `LIBRARY GAP`. Drive references folder with `SOURCES.md` (URLs only).

### 2026-11-28 · Catalog sweep
Commit `f21404ad` added the "Checked by pre-research" line to the brief and to `spec.md`.

### 2026-11-28 · Library done
The coordinator relayed "LIBRARY DONE" at 12:42 UTC ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. No thread, branch, pull request, board, render or TJX verdict exists for it on this date.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive": `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Local work on the PC: none found, nothing local to copy. `D:\FH6\dashes\ar_nav_wayfinder\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `renders\goldens-main\` (copies of the eight scaffold goldens on `main`, cockpit and hood), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\ar_nav_wayfinder\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\ar_nav_wayfinder\research\references\`, and everything else to `D:\FH6\dashes\ar_nav_wayfinder\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 to 2026-12-15 · Boards R1 to R3 (orch-apple-vision)
Drawn ahead by the category orchestrator on Penpot page `07 · ArNavWayfinder`: R1 cockpit (2026-12-01) and hood (2026-12-08), reviewed by orch-reviewers on 2026-12-09 (`D:\FH6\dashes\ar_nav_wayfinder\boards\R1_review_orch-reviewers\FINDINGS.md`: gates unreadable, no data source at 97%, static band 0.287); R2; R3 (2026-12-15, commit `791a9d41` on `claude/orch-apple-vision-54779c`) removed the ten-chevron strip under REV-LIMITER-SPEC section 7 ("Change"), so the two perspective road-edge rails carry the shift. R0 request `D:\FH6\orchestrators\reviewers\requests\20261215-1350_ArNavWayfinder_R3_board.md`.

### 2026-12-16 · Build chat; board R3.1
The dash's own build chat took over (TJX 2026-12-16: one chat per dash). A self-check of R3 against REV-LIMITER-SPEC section 4 found two lines it would fail, fixed in R3.1 before R0: RL13 (R3 pulsed the whole rails at 1.5 Hz on the limiter; now the rails stay steady and only two 40 px beads at the rails' gear ends strobe at 10 Hz, 2 Hz breath with reduced_flash) and RL20 (the gear took no part at the shift; now a steady violet sill under the gear where the rails meet). Files `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.1\`, generator `boards\gen\make_arnav_r31.mjs`. The chevron lines of AGENTS.md, SKILLS.md and TASK.md were brought up to date in the same commit.
