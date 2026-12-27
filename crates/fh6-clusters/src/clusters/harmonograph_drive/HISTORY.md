# HarmonographDrive: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness ..."): the module was scaffolded with the shared under-construction frame, as one of the Phase 3 concepts (`ClusterTheme` value 47).

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"): the dash sits in the Psychedelic category, catalog row 48, build #41, family Fluid / Generative, cockpit, target `concept`; recipe registered empty. TJX on the category that day: "the fluid ones i want real geomatry and maths going on" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md)).

### 2026-11-28 · Pre-build: no kit
PREBUILD.md on the pre-build branch (PR #18) lists this dash among those "procedural only by their briefs"; no kit was made.

### 2026-11-28 · Pre-research
Commit `c840ac0c` ("Pre-research: AmgMbuxClassic, HarmonographDrive, SuminagashiMarble, T50Floodlit, DichroicLouvre, GeodesicWell") by the thread "Research the upcoming dashes ahead": `RESEARCH.md` names the Royal Society figure RS.11169 as the benchmark, checks the maths row, recommends the rotary form and k = r_gear ÷ 3.0, moves precession from ω_engine ÷ ω_wheel to tyre slip, finds the 640 × 80 table too small, and lists four `LIBRARY GAP` lines. Drive references folder with `SOURCES.md`.

### 2026-11-28 · Catalog sweep
Commit `f21404ad` added the "Checked by pre-research" line to the brief and to `spec.md`.

### 2026-11-28 · Library done
The coordinator relayed "LIBRARY DONE" at 12:42 UTC ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. No thread, branch, pull request, board, render or TJX verdict exists for it on this date.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive": `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Local work on the PC: none found, nothing local to copy. `D:\FH6\dashes\harmonograph_drive\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `renders\goldens-main\` (copies of the four scaffold goldens on `main`), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\harmonograph_drive\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\harmonograph_drive\research\references\`, and everything else to `D:\FH6\dashes\harmonograph_drive\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 · Board r1 reviewed: not passed
orch-reviewers (seat 1, hat 3C) on `r1_02_mid_cruise.png` (`D:\FH6\dashes\harmonograph_drive\boards\r1_review_orch-reviewers\FINDINGS.md`): envelope no (arcs and caption to y 2150), caption 1.9:1 (live), static no (numerals 0.444, rail p95 0.42, channels 0.39), figure lit in every state, card not mounted, hanging lamps read as a bead row, one state only, brass painted.

### 2026-12-16 · Build chat opened; board r2 (P1) and R0 request
TJX 2026-12-16 07:47 UTC: "thats fine we might aswell spank alot out". The thread `Build HarmonographDrive dash` drew board r2 (`D:\FH6\dashes\harmonograph_drive\boards\r2\`, generator `boards\gen\hd_board_r2.mjs`): one brass rail with three pendulums (the drawing table at the centre, the gear bob, the speed bob); the 15-bob row removed under the rev-limiter law, shift and limiter carried by the arc fill and a lamp ring under each bob's glass face (only the rings strobe at the limiter); heads and arcs up 100 px (0% lit outside the envelope); every static colour at or under 0.20; live caption 9.16:1; length-wise ink fade, drying to 60%, golden-angle start per redraw; seven frames (01, 02, 03a, 03b, 03c, 04, 05). P1 posted 08:52 UTC; R0 request `D:\FH6\orchestrators\reviewers\requests\20261216-0852_HarmonographDrive_board_r2_R0.md`.

### 2026-12-22 · Board r2: HOLD, narrow; board r3.1 (P2) and a new R0 request
Lead · Design answered r2 at 07:40 UTC (`D:\FH6\dashes\harmonograph_drive\boards\r2_review_orch-reviewers\FINDINGS.md`). Yes: the arc fill and lamp rings as the rev form, the static levels, the envelope. Four changes: the rings may not flash (264 px boxes), the drawing was the smallest thing on the dash, the print was too small, the logo was typed.

Board r3.1 (`boards\r3\HarmonographDrive_board_r3.1.png`): the rings are steady and only the arcs' end pieces strobe (31 × 28 px with the glow); card 640 × 404 and figure 356 px; print 36 to 41 px; the car's own logo file; brass and iron coloured from the Newton & Co. photo; first compact layout, shown over the GT-R and the Subaru. New: the pen point, dry-friction decay, the sliding weights. Measured: light sum limiter 41.0 k under shift 49.7 k; nothing lit outside the envelope or the compact box; still parts p95 0.198, highest glint 0.349.

Known misses, stated in the request: at the GT-R's size the compact MPH reads 2.2 to 2.4:1 and the wordmark 2.2:1, where the siblings aim for 2.5. The first r3 sheet (posted 08:55 UTC) gave MPH as 2.7, read with the speed digits painted out; r3.1 (09:18 UTC) replaces it. Not run: flash audit, cold reviewer, design critique. R0 request `D:\FH6\orchestrators\reviewers\requests\20261222-0918_HarmonographDrive_board_r3.1_R0.md`.

### 2026-12-22 · Board r3.1: R0 PASS, cockpit and compact
Lead · Design, 09:32 UTC (`D:\FH6\dashes\harmonograph_drive\boards\r3_1_review_orch-reviewers\FINDINGS.md`): yes to the cockpit layout, the compact layout (MPH and wordmark as they are), the weight at 1 ÷ ratio, the studio panorama as the one ComfyUI asset, and the Blender plates. To change without a new board: the pen point's glow must fade out inside the card, the dark half of the flash must be the lens's own dark, plain dark glass instead of the soot edge until a photo of a smoked plate backs it. For the plates: polished brass like the Newton & Co. photo, no streaks.

### 2026-12-22 · Board r3.3: Lead · Design's changes, and a trail the kit can draw
Posted and in Penpot (09:43 UTC). Plain dark glass, brass without grain, the pen point's glow ends inside the card, the dark half of the flash is the lens as it was before the limiter (0.009 against 0.009). My own two: throttle opens the eye of the drawing, and the slip trail has five short ghosts instead of eight full ones, because nine full copies of the line do not fit the kit's 16,384 points. Every limit of r3.1 still holds; the two compact misses stand (MPH 2.2 to 2.4 in place, wordmark 2.2).
