# HakosukaS20: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut added the dash as one of 24 new scaffold modules: catalog row 64, Retro category, Classic Analog family, target `inspired`, cockpit. TJX asked for Skyline twists the same day: "some retro and some modern" (CATALOG brief). Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-build kit
Kit made: `worn_steering_wood` (ComfyUI, seed 480002), `tube_ring_420`, `small_dial_ring_150`, `jewel_lamp_28_off`, `jewel_lamp_28_on`, `crackle_black_paint`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3) and `ecc75e5e` (batch 3b), made on the branch `claude/project-thread-ib67x9` (PR #18), whose history is in `main`; [manifest.json](../../../../../assets/clusters/hakosuka_s20/prebuild/manifest.json).

### 2026-11-28 · TJX's Retro wish
At 10:53 and 10:55, on the `SkylineR34Mfd` research, TJX set the bar for every Retro dash (CATALOG, "Retro"): "Yes these old school ones that look realistic is what I'm looking for", "Retro", and "Yes and you can change for example needle color etc".

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the KPGC10 and PGC10 binnacles from Nissan, Supercar Nostalgia, auction lots and an owner blog; the period hardware look; the proposed OSD keys; the tell-tale and drum mechanisms; corrections (7,500 rpm redline, padded PVC not crackle paint, four small dials, fuel decoded). Drive references folder with `SOURCES.md`. Evidence: commit `af2f8b84`.

### 2026-11-28 · Catalog brief swept with the pre-research
The catalog brief gained its "Checked by pre-research" line; [spec.md](spec.md) still holds the older text. Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash. It records TJX's verdict on `PorscheAnalog`, the Retro lead dash and family pattern-setter: "amater hour".

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\hakosuka_s20\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\hakosuka_s20\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\hakosuka_s20\research\references\`, and everything else to `D:\FH6\dashes\hakosuka_s20\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_hakosuka_s20_jewel_lamp_28_off`, `hero_prebuild_hakosuka_s20_jewel_lamp_28_on`, `hero_prebuild_hakosuka_s20_small_dial_ring_150`, `hero_prebuild_hakosuka_s20_tube_ring_420`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
