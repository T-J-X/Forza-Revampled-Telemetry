# GlyphDotMatrix: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Phase 7 scaffold replaces the v1 dash
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, per-cluster tooling, shared helpers in progress") removed the v1 tiny-skia dash `crates/fh6-clusters/src/clusters/glyph_dot_matrix.rs` (205 lines, from the initial import `f1b3a3c`; its goldens went in `e629575`, "Remove v1") and added the scaffold. RESEARCH.md records what v1 drew: PCB traces, registration crosses, perimeter glyph strips, a ring tach, a 5 × 7 dot gear, 7 × 9 dot speed and "OP-1" readouts with an imperial torque. The catalog's Risk line records why it failed: rings and a canvas-wide grid dominated and the gear was tiny.

### 2026-11-23 · Marked started in the old table
Commit `2e4d190` marked the dash started in the old build table, but no Phase 7 branch or commit followed (RESEARCH.md). CATALOG.md ("Earlier work") lists it among the dashes the older table showed as in progress with no thread.

### 2026-11-27 · Fix phase
Commit `33580f3` (a fix phase) carried the scaffold (RESEARCH.md).

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") placed it in the Retro category as build #21, family Modern Digital 2027, with the empty recipe. The four scaffold goldens on `main` show the under-construction frame (their commit date is not in the sources).

### 2026-11-28 · Retro wish
TJX on the SkylineR34Mfd research (CATALOG.md, Retro wish): "Yes these old school ones that look realistic is what I'm looking for", "Retro" (10:53), and "Yes and you can change for example needle color etc" (10:55). The wish names this dash as a concept that keeps its idea but draws it as real period technology.

### 2026-11-28 · Pre-research
Commit `6459ac73` ("Pre-research: ChronoEventHorizon, GlyphDotMatrix, Gt7CockpitPro, ChronoMultiverse, LiquidMorph, BugattiTourbillon") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": benchmark the Nothing Phone (3) Glyph Matrix (489 LEDs, a disc of radius 12.5 cells on 25 × 25); period hardware the HP HDSP-2000 behind HP contrast filters; torque decoded since `main` 60c99c9 with the power derivation as fallback; four Retro `config.extra` keys proposed; five LIBRARY GAP lines. References 1 to 5 were saved to the Drive folder.

### 2026-11-28 · Pre-build library
No kit: PREBUILD.md lists this dash as procedural only by its brief.

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") added the "Checked by pre-research" line: no correction to the brief, but the asset rules require ComfyUI and Blender assets.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\glyph_dot_matrix\` holds `research\` (README.md, RESEARCH.md, spec.md), `masters\prebuild-worktree\` (a prebuild sheet, computed filter-tint and LED-halo maps, a smoked filter substrate swatch), `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\glyph_dot_matrix\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\glyph_dot_matrix\research\references\`, and everything else to `D:\FH6\dashes\glyph_dot_matrix\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_glyph_dot_matrix_smoked_filter_substrate`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-28 · R8 board and R7 timing controls

The cloud review reconciled [#163](DEVELOPMENT.md) with signed `383fa6c9` and the private R8 design archive. All 28 original SVGs and the state ledger reproduced byte for byte. Outside the separate badge pass the original RGB matched. A private clip study removed 1,296 outside-floor pixels summed over 26 states. Reserving the two warning lenses then changed 344 pixels per ink at shift. On the additional quiet 8,550 rpm ascent it cleared one unintended lens. The 38 × 20 white face still fell short at glance.

An isolated replay of the retained R7 clocks matched 449 frames across 15 series and three styles. It did not draw the painter. Keep R7’s R0, the open R8 decision and all six master reviews separate. See [the controls](SKILLS.md#r8-board-and-clock-controls) and [next action](TASK.md#next-action).
