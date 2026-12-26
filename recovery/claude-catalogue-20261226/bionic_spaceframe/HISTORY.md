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
