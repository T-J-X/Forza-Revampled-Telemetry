# Gt7CockpitPro: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Dash added to the catalog
TJX asked for it: "we already have Gt7HoodPro nearly finished id like some other variants of this as its just clean" (recorded in the brief in CATALOG.md). Build #22, catalog row 55, Motorsport category, Modern Digital 2027 family, cockpit; the cockpit sibling of `Gt7HoodPro`.

### 2026-11-28 · Scaffold module
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") added `mod.rs` (the shared under-construction frame), `spec.md`, `README.md` and the empty recipe. The four scaffold goldens on `main` show that frame (their commit date is not in the sources).

### 2026-11-28 · Pre-research
Commit `6459ac73` ("Pre-research: ChronoEventHorizon, GlyphDotMatrix, Gt7CockpitPro, ChronoMultiverse, LiquidMorph, BugattiTourbillon") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": GT7's Cockpit View draws the same compact band as the Bonnet View; its sizes hold across views (the basis for the view handover); the rev strip is a shallow arc of radius about 3711 px; the brief's ribbons, diamonds, squircle and Saira Condensed came from the old hood design; round dials and the paged MFD belong to `Gt7ModularTripod`; GT7's Chase View shows the compact band, a correction for the hood note; three LIBRARY GAP lines. The nine GT7 manual pictures were fetched the same day (`FETCHED.md`, with SHA-256).

### 2026-11-28 · Pre-build library
No kit: PREBUILD.md says it shares `Gt7HoodPro`'s parts.

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") added the "Checked by pre-research" line: the brief is out of date, and the arch is built from GT7's real rev strip with the hood dash's type.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\gt7_cockpit_pro\` holds `research\` (README.md, RESEARCH.md, spec.md), `references\` (nine GT7 pictures, `SOURCES.md`, `FETCHED.md`), `masters\prebuild-worktree\computed\` (an aluminium Fresnel LUT and an anti-glare matte grain), `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash; its section on `Gt7HoodPro` covers the shared parts.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\gt7_cockpit_pro\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\gt7_cockpit_pro\research\references\`, and everything else to `D:\FH6\dashes\gt7_cockpit_pro\masters\google-drive\`. On Drive the folder held: `comfyui`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
