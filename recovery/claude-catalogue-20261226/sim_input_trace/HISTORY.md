# SimInputTrace: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-27 · Scaffold goldens for the code re-cut
Commit `49124801` wrote scaffold goldens for the 64 scaffold dashes, this one included, in both views.

### 2026-11-28 · Code re-cut: a new dash
Commit `2d1f114a` (72 dashes in 9 categories, 24 new scaffold modules) added this dash: Motorsport category, Race Dash family, build #31, catalog row 59, cockpit and hood. The brief records TJX's request of 2026-11-28: "some more sim like".

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` (batch 2: manifests, READMEs, sprites), `e59abb14` (batch 3: computed surfaces) and `ecc75e5e` (batch 3b re-render: swatch exposure, lit LEDs) added `assets/clusters/sim_input_trace/prebuild/` with `dark_anodised_carrier`, `shift_led_32_off`, `shift_led_32_on` and `antiglare_matte_grain`. RESEARCH.md section 8 names PR #18, branch `claude/project-thread-ib67x9`, as the kit's source.

### 2026-11-28 · Pre-research
Commit `016a9617` added `RESEARCH.md`, written by the thread "Research the upcoming dashes ahead". It names the irdashies Input widget as the benchmark, replaces "sampled once a frame into 512" with 64 Hz time bins, asks for a 1024-bin ring and an LED row in the hood view, estimates three naive polylines at about 4.3 ms, and lists three LIBRARY GAP lines.

### 2026-11-28 · Brief and spec corrected
Commit `f21404ad` swept the pre-research corrections into the catalog brief and `spec.md`; `796a0c62` and `77339b13` merged `main` into the pre-build branch.

### 2026-11-30 · Goldens on lavapipe
Commit `b9e65d5f` regenerated every golden on lavapipe in WSL, these eight scaffold goldens included (TJX, 2026-11-30: "WSL lavapipe here").

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. Its cross-dash section on concept dashes applies as a warning (see AGENTS.md).

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" from the fact packet, `RESEARCH.md`, `spec.md`, `README.md`, the audit and the shared rule files. No thread, branch, pull request, board, render, bespoke asset or TJX verdict of its own exists yet. The fact packet's "Local work found" section lists nothing local to copy. The FH6 drive folder `D:\FH6\dashes\sim_input_trace\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `references\` (irdashies, Marble Trace and SimTrace images with `SOURCES.md` and `FETCHED.md`), `masters\prebuild-worktree\computed\` (`aluminium_fresnel_lut` and `antiglare_matte_grain` masters) and `renders\goldens-main\` (the eight scaffold goldens); `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\sim_input_trace\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\sim_input_trace\research\references\`, and everything else to `D:\FH6\dashes\sim_input_trace\masters\google-drive\`. On Drive the folder held: `hero_prebuild_sim_input_trace_dark_anodised_carrier`, `hero_prebuild_sim_input_trace_shift_led_32_off`, `hero_prebuild_sim_input_trace_shift_led_32_on`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
