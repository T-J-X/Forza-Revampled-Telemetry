# Gt3RsApogee: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Dash added to the catalog
TJX asked for it: "the gt3 rs inspired would look dope with an out of this world design" (recorded in the brief in CATALOG.md). Build #20, catalog row 54, Supercar category, Classic Analog family, cockpit.

### 2026-11-28 · Scaffold module
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") added `mod.rs` (the shared under-construction frame), `spec.md`, `README.md` and the empty recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs`. The four scaffold goldens on `main` show that frame (their commit date is not in the sources).

### 2026-11-28 · Pre-build library
Commits `f8f65dde` (batch 2: manifests, READMEs, 1:1 sprites), `e59abb14` (batch 3: Blender fixes, computed surfaces) and `ecc75e5e` (batch 3b re-render: swatch exposure, lit LEDs) produced the kit in `assets/clusters/gt3_rs_apogee/prebuild/`: `mli_foil_crinkle_height` (seed 200001), `star_field_tile` (seed 200003), `rev_counter_ring_500`, `docking_light_off`, `docking_light_on`, and `heat_shield_tile_coating` (seed 200004, because seed 200002 drew a 2×2 tile grid into the texture). The attitude ball and its cage were left to the thread. RESEARCH.md §8 names the source as PR #18 (`claude/project-thread-ib67x9`); the merges `796a0c62` and `77339b13` into that branch appear in the module's log.

### 2026-11-28 · Pre-research
Commit `aa656d74` ("Pre-research: CymaticResonanceField, VisionPetals, AmgOneF1, VernierLoupe, CarplayIsland, Gt3RsApogee") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": the target is the 992.1 GT3 RS (ordinal 3781); feature inventory K1 to K14 and spaceflight S1 to S5; the Kepler row checks; θ must be measured from each gear's landing rpm; the `fast` spring settles in about 126 ms, not 300 ms; the red zone starts at the limit; five LIBRARY GAP lines (ball, cage, craft, gold matcap and Fresnel table, fastener). No image could be fetched in that pass.

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") added the "Checked by pre-research" line to the brief.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\gt3_rs_apogee\` holds `research\` (README.md, RESEARCH.md, spec.md), `masters\prebuild-worktree\` (the kit sheet, sprite passes and computed gold and heat-shield maps), `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash; it records TJX's "amater hour" on the family's pattern-setter `PorscheAnalog`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\gt3_rs_apogee\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\gt3_rs_apogee\research\references\`, and everything else to `D:\FH6\dashes\gt3_rs_apogee\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_gt3_rs_apogee_docking_light_off`, `hero_prebuild_gt3_rs_apogee_docking_light_on`, `hero_prebuild_gt3_rs_apogee_rev_counter_ring_500`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-10 · Direction changed by TJX
On board v7.1 and the two Blender parts (attitude ball, fastener pod): "it looks kind of basic"; on direction: "I was kind of expecting a more modern GT3 RS, like 2023." The target is now the 2023 992.1 GT3 RS cluster recreated and made better; the space theme (attitude ball, transfer plot, docking lights) is dropped. Start brief: `D:\FH6\orchestrators\orch-supercar\START-Gt3RsApogee.md`.

### 2026-12-15 · Build chat started, board v8
Branch `claude/dash-gt3-rs-apogee` from `b4aa4599`. Board v8 in `D:\FH6\dashes\gt3_rs_apogee\boards\v8\` (six states, crops, `real_vs_board_v8.png` against reference 01): the analogue rev counter (5 at 12 o'clock, 24° per 1,000, machined bezel, turned numeral ring, yellow needle, silver hub, "GT3 RS" face script, navy digital window with speed and gear) on its pillar, flanked by a Track page (tyre temperatures, fuel) and a Chrono lap page. The rev limiter is the car's own yellow tick track, lit from 0.75 of `shift_rpm`, with the two assist light pipes on the pillar edges. Sent to Lead · Design.

## 2026-12-15 · Direction changed again by TJX: the 992.2 digital cluster, all versions

TJX, after board v8 (992.1 analog dial) and the first Blender dial plates, sent photos of the 2026 GT3 RS cluster (yellow tach ring) and a 2026 vs 2027 992.2 comparison: "gt3 i want this", "2026", "both versions", "thats not this gt3 rs though", "i want all".

- The target is the 992.2 fully digital curved cluster: five round dials, the tach in the middle. Three versions of one dash: `rs26` (2026 GT3 RS, yellow ring with black numerals and the GT3 RS script), `std26` (2026 992.2: white rim, numerals inside, outer pointer, speed in the middle) and `my27` (2027: ticks outside the rim, model script, red block, long needle).
- The 992.1 work is superseded: board v8, its R0 pass, and the Blender turned dial, needle and hub (the recipe edits stay uncommitted on the branch until the 992.2 hardware recipe replaces them).
- Board v9.0: `D:\FH6\dashes\gt3_rs_apogee\boards\v9` (generator `gen_v9.mjs`), Penpot page `07 · Gt3RsApogee`, boards `v9.0 · …`. The rev limiter lives in each tach's ring: the lit sweep goes yellow then amber, at shift the whole ring goes bright with the red shift→limit sector and a bar under the gear, and on the limiter only that sector flashes (on bright red, off dark).
- Open: TJX's choice of the default version (rs26 proposed); Lead · Design on the dim-at-rest RS ring (static cap); the script wordmark and the Porsche typeface are stand-ins (plain italic, Titillium Web).
