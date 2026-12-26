# AmgOneF1: history

Rule: this log is append-only, dated and oldest first. From 2026-12-01 the dash's own thread (`Build AmgOneF1 dash`) owns this file and adds an entry at every milestone: a board version, a render version, a review, the panel, the merge, and TJX's words. Nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut made 72 dashes in 9 categories and added this dash as a scaffold module (`2d1f114a`). Catalog: build #16, catalog row 52, Hypercar, Race Dash, cockpit, `recreation`. TJX, 2026-11-28, on the AMG dashes: "multi versions of AMG MBUX i love this", "each version i want as close as possible" (CATALOG.md, "The five AMG dashes").

### 2026-11-28 · Pre-research and pre-build kit
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md) (`aa656d74`). Headline gap: no picture could be opened, so the screen layout, the LED count, colours and order stayed unconfirmed. The pre-build kit added `carbon_twill_rim` and `antiglare_matte_grain` (`e59abb14`, re-rendered in `ecc75e5e`); the housing, rim and LED caps were left to the thread.

### 2026-11-29 · Thread start and step 1
Thread `Build AmgOneF1 dash`, branch `claude/dash-amg_one_f1`, draft PR #56. Step 1 read the press photos at up to 6× and frames of the game's ONE cockpit: 12 round LEDs in the flat carbon top bar of the yoke, filling left to right green then red in the game; a straight top rev scale with a boxed red zone; the gear between bracket arcs; five-golden inspection; reuse gate `KPR1`–`KPR5` (`09c0f3a4`).

### 2026-11-29 · Assets on the cloud lane
The recipe built the ComfyUI alcantara tile (seed 52016) and the Blender wheel bar at three key azimuths; the run joined pods other threads had started, so the spend log attributes no session to this thread (branch `HANDOVER.md`). Masters copied to Drive `FH6 WheelDash v2 - 4K Masters\amg_one_f1\`.

### 2026-11-29 · First build rejected
The first build (the photos' layout drawn flat grey on black) was rendered on the RTX card. TJX, in the dash thread: "okay this looks nothing like the real life version".

### 2026-11-29 · Board v3 and recode
Board v3 redrawn in Penpot from a 6× crop of press photo 22C0211_047 and posted beside the photo and the rejected build. TJX, in the dash thread: "Yes, recode it". Recode to board v3 with the 12-LED bar and the housing toggle off by default (`a010c064`). Paused for usage staggering (`1c6be5e3`).

### 2026-11-29 · Logo zone
Merged `main`'s logo-zone fix (`4354009`); the badge plate follows `LogoZone` (brand, name or both) (`69778354`).

### 2026-11-30 · Render v3.1
Rendered on the RTX card at 0.27 ms GPU p50; static parts under the 0.20 cap; the stack glow and the band under the crest softened (`1d5de849`, `f6501b66`). TJX, in the dash thread: "Needs changes", then, answering the thread's question: "do research so it looks like the most moder version,Navy screen glow,Smooth thick red edges".

### 2026-12-01 · Newest-screen research and board v4
A research workflow (four search angles, each finding re-checked) found no redesign since 2022; customer cars in Race show a thin ice-blue rail with white dots, an amber fill, a red block, italic numerals, READY in green, a teal floor and red road edges in Race Plus and Strat 2 (`RESEARCH.md`, "The most modern screen", branch). Board v4 in Penpot; recode and render v4 at 0.386 ms GPU p50 (`d4007818`, pushed).

### 2026-12-01 · v4 accepted
TJX, in the dash thread: "Yes, finish it".

### 2026-12-01 · Gates, goldens and closing review started
Local commits, not pushed on 2026-12-01: rev scale capped at 25,000 rpm after `dash_gates` G5 found a hostile limiter drawing thousands of dots, matrix row lists every input (`4ad90618`); goldens written on lavapipe in WSL, checked twice, a second write byte-identical (`20707721`); tighter LED glow for the 3:1 glance gate (`27bb4c33`); the power ring on the panel spring and the handover draft with shots (`65324e14`). Live bench: CPU p50 0.666 ms against a scaffold's 0.764 ms. The closing-review workflow ran the cold reviewer once and seven review skills once each at `27bb4c33`; the cold reviewer's findings include glow spilling outside the screen, red curves heavier than the real screen's, the always-lit red block, neighbour gears shown twice, a frozen-looking left stack, small dim labels, and a flat carbon tile with flat grey wings. Fixes were in progress in the worktree (uncommitted `mod.rs`) when a network outage stopped the thread. The six-lead panel has not run.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md`, crop of 2026-12-01: the grey slabs and the strip of grey studs under the screen read as placeholder hardware; the teal floor glow is a flat gradient. TJX, 2026-12-01, on all threads: "Seriously make sure all threads are correct alot of work looks like shit" (same file).

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote AGENTS.md, SKILLS.md, HISTORY.md and TASK.md from the sources named in them, on TJX's request: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Copied to `D:\FH6\dashes\amg_one_f1\` from the local work found: the dash worktree `%USERPROFILE%\Documents\fh6-worktrees\amg_one_f1` (research, runtime assets, masters, renders under `mockups/`) and `E:\fh6-scratch\amg_one_f1` (before render, `final_render_gpu.txt`, `golden_sha_1.txt`, `measure.txt`, mockups), into `research\`, `masters\`, `renders\` and `review\`. Nothing was copied from Google Drive (not mounted).

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\amg_one_f1\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\amg_one_f1\research\references\`, and everything else to `D:\FH6\dashes\amg_one_f1\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_amg_one_f1_wheel_bar`, `hero_prebuild_amg_one_f1_carbon_twill_rim`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
