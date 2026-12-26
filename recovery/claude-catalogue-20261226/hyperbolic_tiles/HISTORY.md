# HyperbolicTiles: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Code re-cut: scaffold module
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"). HyperbolicTiles is one of the eight Abstract dashes TJX added that day. The module holds the shared scaffold `mod.rs`, `spec.md` and `README.md`; the recipe `tools/asset-forge/src/recipes/hyperbolic_tiles.rs` is an empty stub. Four scaffold goldens `HyperbolicTiles_01` to `_04` exist on `main` (the commit that wrote them is not recorded here).

### 2026-11-28 · Brief checked against sources
The catalog brief says it was checked against the sources under its References line on 2026-11-28 and every number re-computed.

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` ("prebuild: batch 2 outputs (manifests, READMEs, 1:1 sprites) for 29 dashes"), `e59abb14` ("prebuild: batch 3 outputs (Blender fixes, computed surfaces, AMG MBUX kits)"), `ecc75e5e` ("prebuild: batch 3b re-render (swatch exposure, lit LEDs)") and `7551d84f` ("prebuild: batch 3c re-render (seamless spun and sunray grain)"), now in `main`'s history; `RESEARCH.md` read the kit on the pre-build branch `claude/project-thread-ib67x9` (PR #18), and `77339b13` ("Merge remote-tracking branch 'origin/main' into claude/project-thread-ib67x9") is also in the path history. Kit: the Blender sprite `disc_rim_ring_400` (three light keys) and the computed `etched_glass_grain` (seed 720001); six rows in `assets/ASSETS.md`.

### 2026-11-28 · Pre-research written
Commit `e03c9cad` ("Pre-research: AbyssalShearBloom, FibreOpticCorona, ArcLadderCascade, HyperbolicTiles (all 59 written)"), by the thread "Research the upcoming dashes ahead". `RESEARCH.md` names Circle Limit IV (NGA 1982.90.9) as the benchmark, confirms the catalog's values, corrects the edge count to 202 while sliding, states the ease formula, proposes a 6 px cut per gear, and lists two LIBRARY GAP lines (etched-glass ComfyUI texture, 28 px lamp lenses). It also notes that PREBUILD.md lists FaradayMandala as #74 where the catalog says #73.

### 2026-11-28 · Corrections swept into the brief
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)").

### 2026-12-01 · State
Status ☐ on `main` (origin/main `5fbe5a14`). No thread, no branch, no pull request, no board, no dash assets beyond the pre-build kit, no TJX verdict on this dash.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. Its "Seen across the concept dashes" findings apply as warnings (see AGENTS.md).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", on TJX's request of 2026-12-01 (recorded in that thread's brief): "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\hyperbolic_tiles\` holds `research\` (copies of `RESEARCH.md`, `spec.md`, `README.md`), `renders\goldens-main\` (the four scaffold goldens), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\hyperbolic_tiles\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\hyperbolic_tiles\research\references\`, and everything else to `D:\FH6\dashes\hyperbolic_tiles\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_hyperbolic_tiles_disc_rim_ring_400`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
