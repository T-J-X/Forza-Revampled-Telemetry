# BionicSpaceframe: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Phase 7 setup
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, per-cluster tooling, shared helpers in progress") is in the path history of this dash's files on `main`.

### 2026-11-28 · Code re-cut: scaffold module
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"). The module holds the shared scaffold `mod.rs`, `spec.md` and `README.md`; the recipe `tools/asset-forge/src/recipes/bionic_spaceframe.rs` is an empty stub. Four scaffold goldens `BionicSpaceframe_01` to `_04` exist on `main` (the commit that wrote them is not recorded here).

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` ("prebuild: batch 2 outputs (manifests, READMEs, 1:1 sprites) for 29 dashes"), `e59abb14` ("prebuild: batch 3 outputs (Blender fixes, computed surfaces, AMG MBUX kits)") and `ecc75e5e` ("prebuild: batch 3b re-render (swatch exposure, lit LEDs)"), now in `main`'s history; `RESEARCH.md` read the kit on the pre-build branch `claude/project-thread-ib67x9` (PR #18), and `77339b13` ("Merge remote-tracking branch 'origin/main' into claude/project-thread-ib67x9") is also in the path history. Kit: the Blender swatch `brushed_titanium_strut`; `assets/clusters/bionic_spaceframe/prebuild/` holds `README.md`, `manifest.json` and `sheet.png`, with three rows in `assets/ASSETS.md`.

### 2026-11-28 · Pre-research written
Commit `d6da2e8a` ("Pre-research: TreadSeismograph, EvaBioSync, MclarenSlimDisplay, HopfFibration, BionicSpaceframe, StarSailOrigami"), by the thread "Research the upcoming dashes ahead". `RESEARCH.md` reads the 21C structure and display, finds the 21C Spyder's NeuralNode as the closer target, checks the Michell row (torque at a hub, not a point load), sets 48 struts at n = 8, and lists four LIBRARY GAP lines.

### 2026-11-28 · Corrections swept into the brief
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)").

### 2026-12-01 · State
Status ☐ on `main` (origin/main `5fbe5a14`). No thread, no branch, no pull request, no board, no dash assets beyond the pre-build kit, no TJX verdict on this dash.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. Its "Seen across the concept dashes" findings apply as warnings (see AGENTS.md).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", on TJX's request of 2026-12-01 (recorded in that thread's brief): "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\bionic_spaceframe\` holds `research\` (copies of `RESEARCH.md`, `spec.md`, `README.md`), `renders\goldens-main\` (the four scaffold goldens), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\bionic_spaceframe\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\bionic_spaceframe\research\references\`, and everything else to `D:\FH6\dashes\bionic_spaceframe\masters\google-drive\`. On Drive the folder held: `hero_prebuild_bionic_spaceframe_brushed_titanium_strut`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Boards v1 to v3, R0 PASS
The build chat "Build BionicSpaceframe dash" drew three boards offline. Board v3 is one printed casting whose ten beam windows are the only rev display. Lead · Design held it at 08:38 UTC for the limiter (RL13, RL4) and the logo zone, and passed it at 09:37: on the limiter only one lens in the hub's top boss strobes, and the right pad shows the car's brand or the driver's name.

### 2026-12-16 · Plates v1 and v2
Plate v1 was too bright and flat and went no further. Plate v2 (commit `0c57b2e3`, draft pull request 167) passed Tools · Asset check, and Lead · Design's stage 4 at 13:20 UTC with one condition: a knee at about 0.12 to a ceiling of about 0.30. Paused at 15:05 for the usage hold.

### 2026-12-22 · Restart, plate v3 for the film bar, the dash's code
TJX on the Bugatti film renders, 2026-12-21: "it looks insane realistic compared to what you did". Plate v2 used darkened metal and does not meet that bar, so plate v3 was written: real metal colours with the exposure lowered, milled lips, turned sockets, a different finish on each neighbour, and a ComfyUI skin for the printed grain. Lead · Design cleared its seven differences from the board at 06:53 UTC. The dash's code is in five files (commits `c86133c5`, `9a94659c`, `38fbe06a`), read against the kit but not compiled at the time of this entry.

### 2026-12-22 · Boards v3.1 and v3.2, the first green tests
GitHub's first run of the dash's tests (`d407b0b4`) showed that R, N, three-digit speeds and long tile values outgrew their hexagons. Board v3.1 (on the Penpot page at 10:11 UTC) set every text by measurement on the fonts' outlines, 6 px or more from the metal. Board v3.2 (11:31 UTC) made the print, the tyres and the nameplates read in the glance test and moved the lamp row up 4 px. The tests were green at `f883c5c0` (run 51034658622). Board v3.2 is in the code and the recipe since `a6e018fd`. The Blender look test waited three hours for the card and was taken back at 11:33 UTC.

### 2026-12-22 · Paused, merged with `main`, the limiter's hold and the app's trip
The Project Lead paused the chat at 11:31 UTC, in the middle of a merge of `claude/limiter-hold`, so that the eight dashes nearest to their merge get the PC. Lead · TJX desk decided at 20:23 UTC to put the half merge back and to merge `main`, which holds that branch by now (`d28fae01`; one conflict, this dash's TASK.md). The dash then took three things over from `main`. The hub's lens follows the driver's Limiter light setting (Strobe, Breath, Steady). The windows, the hexagon, the hub ring and LIM hold while the engine bounces off its limiter, tested at 3, 5 and 8 % (Lead · Design's note under RL13, orch-hypercar's gate R7). The trip tile shows the app's trip instead of a count of its own. The dash's own floor under the windows' fill went, because the shared `ShiftLights` now goes dark by itself.
