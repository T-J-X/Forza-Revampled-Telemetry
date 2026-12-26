# SimPitWall: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut added the dash as one of 24 new scaffold modules: catalog row 65, Motorsport category, Race Dash family, target `concept`, cockpit. TJX asked for it the same day: "some more sim like" (CATALOG brief). Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-build kit
Kit made: `carbon_twill_carrier`, `shift_led_32_off`, `shift_led_32_on`, `antiglare_matte_grain`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3) and `ecc75e5e` (batch 3b, lit LEDs), made on the branch `claude/project-thread-ib67x9` (PR #18), whose history is in `main`; [manifest.json](../../../../../assets/clusters/sim_pit_wall/prebuild/manifest.json).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): MoTeC i2 Pro (dark scheme) as benchmark with ATLAS as cross-check, the g-g and power-curve maths with test values, the band-width correction, tyre circles and Δ BEST from the newly decoded fields. Drive references folder with `SOURCES.md`. Evidence: commit `af2f8b84`.

### 2026-11-28 · Reference screenshots fetched
Six i2 screenshots were fetched from `SOURCES.md` (rows 1 to 6; row 6 on a second pass after an HTTP 403); rows 7 to 13 are pages, videos or PDFs. Evidence: `D:\FH6\dashes\sim_pit_wall\references\FETCHED.md`, with the SHA-256 of each file.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief gained its "Checked by pre-research" line (band width, out-of-date Telemetry line, the i2 dark scheme). Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash: it has no build to review. Its findings on `BoschDdu` and `Gt7HoodPro` are listed in [AGENTS.md](AGENTS.md).

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\sim_pit_wall\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`, and `references\` holds the six fetched screenshots.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\sim_pit_wall\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\sim_pit_wall\research\references\`, and everything else to `D:\FH6\dashes\sim_pit_wall\masters\google-drive\`. On Drive the folder held: `hero_prebuild_sim_pit_wall_carbon_twill_carrier`, `hero_prebuild_sim_pit_wall_shift_led_32_off`, `hero_prebuild_sim_pit_wall_shift_led_32_on`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
