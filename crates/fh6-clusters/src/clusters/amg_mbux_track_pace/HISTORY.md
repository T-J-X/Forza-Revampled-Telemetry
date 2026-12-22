# AmgMbuxTrackPace: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-27 · Scaffold goldens for the code re-cut
Commit `49124801` wrote scaffold goldens for the 64 scaffold dashes, this one included, in both views.

### 2026-11-28 · Code re-cut: a new dash
Commit `2d1f114a` (72 dashes in 9 categories, 24 new scaffold modules) added this dash: Supercar category, Modern Digital 2027 family, build #29, catalog row 57, cockpit and hood. The brief records TJX's request of 2026-11-28 for each AMG MBUX version "as close as possible".

### 2026-11-28 · Pre-research
Commit `016a9617` added `RESEARCH.md`, written by the thread "Research the upcoming dashes ahead". It opens with seven deliberate changes, finds no photo of the gen-2 TRACK PACE cluster and lists frames F1 to F11 to grab, corrects the brief (the game's lap fields are now decoded; there are no sector fields; `normalized_driving_line` is not the driven-line map), asks for a kit hook for the delta-tinted wash, and lists three LIBRARY GAP lines. PREBUILD.md made no kit: the dash waits for its frame grabs.

### 2026-11-28 · Brief and spec corrected
Commit `f21404ad` swept the pre-research corrections into the catalog brief and `spec.md`.

### 2026-11-30 · Goldens on lavapipe
Commit `b9e65d5f` regenerated every golden on lavapipe in WSL, these eight scaffold goldens included (TJX, 2026-11-30: "WSL lavapipe here").

### 2026-12-01 · Shared AMG notes on main
The fact packet's `origin/main` (`5fbe5a14`) holds `AmgMbuxSuperscreen` as done (MERGED `421334e3`), so its "Shared AMG MBUX notes" are on `main`.

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. It notes `AmgMbuxSupersport`, the sibling whose parts and palette this dash shares, as in progress.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" from the fact packet, `RESEARCH.md`, `spec.md`, `README.md`, the audit and the shared rule files. No thread, branch, pull request, board, render, asset or TJX verdict of its own exists yet. The fact packet's "Local work found" section lists nothing local to copy. The FH6 drive folder `D:\FH6\dashes\amg_mbux_track_pace\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`) and `renders\goldens-main\` (the eight scaffold goldens); `boards\` and `masters\` are empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\amg_mbux_track_pace\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\amg_mbux_track_pace\research\references\`, and everything else to `D:\FH6\dashes\amg_mbux_track_pace\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-09 · Boards v1 and v2 (orch-supercar), both NO
Made by orch-supercar's subagents in `D:\FH6\dashes\amg_mbux_track_pace\boards\v1\` and `v2\` (HTML generator, 4K PNGs). orch-reviewers' seat 1 (`boards\v1_review_orch-reviewers\FINDINGS.md`, `v2_review_orch-reviewers\FINDINGS.md`): v1 flat strokes on black, rank and ribbon issues; v2 better but lap 4.4:1 in 03, hood delta 4.1-4.3:1, green strip ends unexplained, G and Lap panels read as slabs, the floor as a synthwave grid, the radar without bent light, the path source unnamed, spec.md line 13 on world position. REV-LIMITER-SPEC section 7: "Redraw: set the segments into the road's blue horizon glow, staged from shift_rpm".

### 2026-12-16 · Build chat opens; board v3, R0 requested
The build chat "Build AmgMbuxTrackPace dash" opened (Project Lead's start queue for orch-supercar; TJX 07:47 "thats fine we might aswell spank alot out"). Board v3 (`D:\FH6\dashes\amg_mbux_track_pace\boards\v3\`, Penpot board `6efa5c38-1b31-802b-8009-1acd9409371c`): the rev limiter is the floor's own horizon, 12 + 12 cells outside-in onto the gear plinth, staged at 0.75 / 0.85 / 0.93 x shift_rpm, each lit cell spilling down its lane; the shift lights every lane and the gear (steady); only the cells strobe on the limiter. Every v2 finding answered (`check\CHECK_v3.md`): lap 9.8:1, hood delta 6.9:1, no slabs (glass wings), lanes and halftone floor, a domed radar lens, the path from steer and speed only, spec.md's telemetry line moved off unverified world position (dead-reckoned TRAIL until check C). Free roam shows the acceleration timers, never dashes. CHECK all yes; static p95 0.196 / 0.199; strobe 25 px, worst field 8 %. P1 posted (`POSTS.md` 09:23); R0 row in `mail\orch-supercar.md` 09:30.

### 2026-12-16 · R0 HOLD (2) fixed; board v3.1 re-filed
orch-supercar's R0 on board v3 (`D:\FH6\dashes\amg_mbux_track_pace\review\R0_v3\R0.md`) was HOLD on two items, and it corrects the entry above: the v3 CHECK was not all yes, because stage 3 of the rev band measured 4.2:1 ("no" in its own `glance_all.txt`) and the table left it out. Board v3.1 (`boards\v3_1\`) fixes both. Stage 3 is #FF5468 with a hot core #FFD2D7, and stage 1 (ice #7FA2E0) and stage 2 (amber #E89418) are dimmed, so the build-up rises: band mean 0.304 / 0.320 / 0.369, then 0.749 at the shift (hood 0.319 / 0.331 / 0.382 / 0.751). Stage 3 measures 6.3:1 cockpit and 7.2:1 hood. The hood timing column widens to x 2470..2780, which leaves 65 px between "0–60 mph" and "Ready". `check\CHECK_v3_1.md` has 97 of 97 zone lines yes and lists every no (none). The shift and limiter frames are pixel-identical to v3, so the flash audit stands. The G maxima stay red as a recreation of the real G-meter (ref_12). P2 is posted (`POSTS.md`), and the R0 re-file row is in `mail\orch-supercar.md`. Lesson: the CHECK table carries every no line the tool prints.

### 2026-12-16 · R0 pass; Lead · Design HOLD on RL13; board v3.2
orch-supercar passed v3.1 at R0 (12:00) and filed it with Lead · Design. Lead · Design answered Q1-Q3 yes: it reads as the real TRACK PACE with our twist, the 1:1 look is at the bar for plates, and the salmon G maxima stand as recreation. It held on RL13. "Strobe 25 px" was the height, but the whole 24-cell row flashed: a changed box of 458x32 px, against a limit of 42 px on the longest side. Board v3.2 (`boards\v3_2\`) fixes this. The cells hold steady white on the limiter, and only the centre pill between the red marks strobes: white-hot, 34x16 px changed box in both views, 10 Hz, 3 on / 3 off, 512 px² of the 10° field, 0 red. In the off-phase the two marks keep burning and the pill holds an ember, so it never reads as the shift. `check\CHECK_v3_2.md` is all yes. P2b is posted and re-filed with Lead · Design. The v3.1 sheets are on Penpot (board `1e3f8e34-3e20-80a9-8009-1aeb22ef0591`). The plate recipe (`tools/asset-forge/src/recipes/amg_mbux_track_pace.rs`) is written, and it will not be rendered until Lead · Design passes. It covers the sapphire dome and the glass wing at three azimuths in Blender, plus the floor glass (SDXL restyle of a computed dot screen, so it reads as glass and not print) and the map glass in ComfyUI.

### 2026-12-22 · Board v3.2 passed; no plate was made; board v3.3 comes first
- Lead · Design passed v3.2 at R0 on 2026-12-16 11:41 UTC. The limiter's flash audit over at least 21 frames is carried to the code.
- The plate job of 2026-12-16 waited 240 minutes for the card, gave up and rendered nothing. The task reported exit code 0, because the script around it hid gpu-lock's 3. So no master and no asset file exists. The recipe is written (`f0c7f0c9`, `7147aa6c`) and has never run.
- Rulings of 2026-12-22, from Lead · Design: the `M` beside the gear goes; the lanes' vanishing point moves to 100 to 120 px above the cells and the rev form stays (no. 171); the shift colour never comes from the car's brand. From orch-supercar (17:10 UTC): board v3.3 before the whole Blender job, and the two textures may go before it.
- Checked against the shared rules of that day, v3.2 has two more faults, now in item 1 of `TASK.md`: its shift is white, and its limiter pill is lit at the shift.
- `origin/main` merged at `7145bcb7`, with the three pages of `7ac3db52`. The dash waits for a place among the eight at work.
- Correction to board v3.1, measured on 2026-12-22: `CHECK_v3_1.md` says that every state but the hood's timing column is pixel-identical to v3. That holds for states 01 to 03, the shift and the limiter, in both views, so the flash audit stands. State 04 and build-up stages 1 to 3 changed with the new stage colours.
