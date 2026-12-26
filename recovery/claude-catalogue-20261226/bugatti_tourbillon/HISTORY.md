# BugattiTourbillon: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Phase 7 setup
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, per-cluster tooling, shared helpers in progress") is the first commit on `main` that touches this dash's module. It was one of the Phase 3 catalog's 48 dashes (catalog row 9). The brief records that v1 drew a grey plate with a gear smaller than its speed and a cog icon.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") placed it in the Hypercar category as build #25, family Classic Analog, cockpit, with the empty recipe. The four scaffold goldens on `main` show the under-construction frame (their commit date is not in the sources).

### 2026-11-28 · Pre-build library
Commits `f8f65dde` (batch 2: manifests, READMEs, 1:1 sprites), `e59abb14` (batch 3) and `ecc75e5e` (batch 3b re-render: swatch exposure, lit LEDs) produced the kit in `assets/clusters/bugatti_tourbillon/prebuild/`: the swatch `brushed_steel_linear` and the sprite `jewel_lens_30`. Côtes de Genève stripes and the cage glTF were left to the thread. RESEARCH.md §8 names the source as PR #18 (`claude/project-thread-ib67x9`); the merges `796a0c62` and `77339b13` into that branch appear in the module's log.

### 2026-11-28 · Pre-research
Commit `6459ac73` ("Pre-research: ChronoEventHorizon, GlyphDotMatrix, Gt7CockpitPro, ChronoMultiverse, LiquidMorph, BugattiTourbillon") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": the real cluster has three dials, concentric speed and rpm hands, a small digital window, eight hands on eight Faulhaber steppers and visible gear trains and racks; no source puts a tourbillon cage in it; the brief's one dial and cage are not the real car; tolerances are 5 to 50 µm; six LIBRARY GAP lines. No photo was viewed in that pass.

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") added the "Checked by pre-research" line: for a recreation the real car wins, and the brief needs updating.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\bugatti_tourbillon\` holds `research\` (README.md, RESEARCH.md, spec.md), `masters\prebuild-worktree\computed\` (chrome and gold Fresnel LUTs), `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash; it records TJX's "amater hour" on the family's pattern-setter `PorscheAnalog`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\bugatti_tourbillon\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\bugatti_tourbillon\research\references\`, and everything else to `D:\FH6\dashes\bugatti_tourbillon\masters\google-drive\`. On Drive the folder held: `hero_prebuild_bugatti_tourbillon_brushed_steel_linear`, `hero_prebuild_bugatti_tourbillon_jewel_lens_30`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
