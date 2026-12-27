# CymaticResonanceField: history

Append-only, dated, oldest first. From 2026-12-01 the dash's own thread ("Build CymaticResonanceField dash") owns this file and adds an entry at every milestone: each board version, each render version, each review and panel, the merge, and TJX's words. Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness …") adds the module as a scaffold. The brief's Risk line records that an earlier v1 build was a white full-canvas wash with a square pattern and no gear.

### 2026-11-28 · Code re-cut
Commit `2d1f114a`: catalog row 28, build #14, Psychedelic, Fluid / Generative, cockpit and hood, target `concept`.

### 2026-11-28 · Pre-research
Commit `aa656d74` by the thread "Research the upcoming dashes ahead": `RESEARCH.md` sections 1 to 10 (benchmark, maths, telemetry, edge cases, signature moments, library gaps, open questions) and the Drive `references\` folder with `SOURCES.md`. Commit `f21404ad` sweeps its corrections into the brief and `spec.md` (the tilt 62° gives 1100×516; the maths row values check).

### 2026-11-29 · Thread "Build CymaticResonanceField dash" starts
Introduction posted (`DASH CymaticResonanceField`), with the render-path call: settled sand computed at load per mode, plus a live spray of about 600 grains for the throw. Blocker at the start: C: had 0.03 GB free, so the Drive reference photos could not be read at first.

### 2026-11-29 · Step 1 research
Commit `cd3e30f9`: `RESEARCH.md` §11 to §18 (hop model sourced to Grabec 2017 and Devauchelle et al. 2026; the free-plate table re-solved; decisions: free-plate modes, 72° cockpit and 78° hood tilt, hops only from `acceleration_y`, θ₀ latched at each re-form, logo zone off the plate, no inverse layer; per-car pre-flight charts; five-golden notes; sibling uniqueness; reuse gate). Draft PR #57 opened on branch `claude/dash-cymatic_resonance_field`.

### 2026-11-29 · Penpot boards
Page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`), eight state boards (cockpit and hood × 01 to 04), with sand computed per state by settling simulated grains on the free-plate modes: (2,0) idle, (5,0) mid cruise and hood, (6,0) redline, (0,2) drift braking. The thread's post gives the tilt on the boards as 76° cockpit and 80° hood. Fixes in that pass: the gear clear of the plate, tach numerals off the spokes, the sand above the plate face, an even sprinkle with a faint dusting at the centre. Open after it: spokes too crisp and line-like, unlit forks barely visible. Penpot calls kept timing out while the PC was low on memory.

### 2026-11-29 · Paused, then resumed
The coordinator paused every dash (relaying TJX's "Pace, 3 at once"). TJX answered in the thread: "Yes, continue".

### 2026-11-29 · Board polish, recipe and first-build module
Board polish: Grabec-walk sand as soft dotted lines, additive grain light at the 20% cap, unlit forks outlined. Commit `e049b978`: the Blender recipe (plate, centre nut, tine sprite at three azimuths; no ComfyUI texture, by the thread's reading of `KPR4`) and the first-build module (`plate.rs`, `sand.rs`, `mod.rs`). It compiles; 7 of 8 unit tests passed; the eighth (the mapping test's hostile-input expectation) was corrected and not re-run. Paused about 20:48 UTC for usage staggering. No GPU or cloud job has run for this dash, so no cloud spend.

### 2026-11-30 · Merge of main
Commit `ef7ace8b` merges `origin/main` into the branch. Branch head `ef7ace8b`.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md`: no render found in its worktree or on `E:\fh6-scratch`.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX (2026-12-01): "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Copied to `D:\FH6\dashes\cymatic_resonance_field\`: `main`'s `README.md`, `RESEARCH.md` and `spec.md` (`research\`); the branch's `HANDOVER.md`, `README.md`, `RESEARCH.md` and `spec.md` (`research\branch-cymatic_resonance_field\`); a `prebuild-worktree\` folder (`masters\`); `main`'s eight scaffold goldens (`renders\goldens-main\`). The branch worktree has no assets folder and no `mockups/`, and no `E:\fh6-scratch` folder was found for this dash.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\cymatic_resonance_field\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\cymatic_resonance_field\research\references\`, and everything else to `D:\FH6\dashes\cymatic_resonance_field\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_cymatic_resonance_field_anodised_chassis_tile`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
