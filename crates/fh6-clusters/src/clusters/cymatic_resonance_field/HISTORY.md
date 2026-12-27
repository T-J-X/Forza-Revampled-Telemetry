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

### 2026-12-22 · Main merged, the plate recipe written lamp by lamp
20:06 UTC, after a message of the user in this chat ("Something went wrong while you were working. Please continue from where you left off."). `0329c5e2` merges `origin/main` (373 commits, no conflict); the library's own `Frame::ortho_tilt` replaces this branch's. `46c5e041` and `2a6553aa` save the recipe and the cluster code of 2026-12-16. The six runtime plates of that day stay out of git: they never passed Asset check (copies on D:, `renders\2026-12-16_plates-r1_runtime\`). GitHub on `2a6553aa` (run 51159051270): lint, tools and the kit's tests green; red were one recipe test (it asked for the old name of the tilt, fixed since) and three of the shared `dash_gates` (TASK.md, item 5).

The recipe now renders each lamp group by itself and joins them on the CPU (`compose.rs`, 7 tests), with lamps placed where the edges mirror them and the lit cells and the jewel as pictures of their own. One finding on the way: upright glass seen at 14° mirrors only what lies 14° under the plate, so no lamp above it can light the lip's walls; the plates of 2026-12-16 had none there. That and the dark glass are the likely reasons that the lip read as black plastic; the next render shows it.

### 2026-12-22 · The ring's four states, and the sand as files
20:41 to 21:12 UTC. The recipe's guides follow board r1.2 at the seam: the last two cells close to 12 px and the jewel stands over their ends, so cells and jewel are two renders (13 frames a view). The plate render waits in the local lane since 20:40.

`lip.rs`: only the jewel strobes, in the driver's limiter style; the ring takes the family's shift colour and drops to half its light while the limiter is held; no stage colours in the top gear; the level lands on its target. `sand.rs`: the solver moved into the recipe, which writes a sheet of pictures for each view and `grains.bin`; the cluster loads them, mirrors a picture for a lean to the left, and shows (2,2) on the limiter. That removes the cause of the three red gates (image ids that changed on every build, a ring that breathed in the Steady style).

Found on the way. At a fixed drive a spoke of (4,0) is as dense at its two edges as on its line; a drive that doubles while the figure forms makes one bar of it. The limit for "off the line" of 0.027 R let the inner end of every spoke fork in two; 0.014 R lets it thin out as on photo 01. All ten rows of the mode table were solved again with 50 digits; (2,2) is λ 9.18510555606946, C 0.000190513551456. The line "to 1e-7" in the R0 request of 2026-12-16 about the board's own solver is wrong: it agreed to about 1e-5.

21:13 to 21:40 UTC. The bars were even in width with a blob at the rim. Measured on the two Toronto photos, a bar is a spindle; the solver makes that now, lets grains bounce off the lip, heaps them into ridges and lights them with the plate's lamps, all on the CPU. GitHub on `71be45f2`: the three red gates pass; the fourth asked for `idle_rpm` in the telemetry matrix, where the ring's scale starts.

### 2026-12-22 · More sand in the air, and the ring's light on it
Drafts for board r1.3. The throw now has 2,400 grains instead of 600: F24 of issue 106 had said that the plate is nearly empty in the air. The recipe also writes the light of the lit ring on the sand of the shift and the limiter (`sand_ring_<view>.png`). GitHub's `check` run 51176972347 on `9cb41d31` was green, all dash gates included. Draft of the throw: `D:\FH6\dashes\cymatic_resonance_field\boards\r1.3\throw_draft.png`.

### 2026-12-22 · Board r1.3
22:05 to 22:56 UTC. The sand got a fourth lamp, a soft box over the driver, and more grains, because the bars from left to right read only 1.6:1 at the glance; they read 1.9 now, and the cap of 0.20 does not allow more. Board r1.3 went into Penpot with that sand: limiter over shift 0.71 and 0.70 of the ring's light (r1.2: 1.16 and 1.11), marker 30 x 19 px. The unlit "1" read 2.1:1 at idle, so the rev numerals grew from 28 px Bold to 32 px ExtraBold, 2.5:1. R0 asked at 22:55. Then `flight.rs`: all flights fall under one gravity, so a hop of 9 px lasts about 0.065 s and a band change takes four or five of them in the board's 0.3 s, where the board drew three slow ones. The dash no longer replays a throw after a pause or the OSD (F27).

### 2026-12-23 · Board r1.3 in code, the motion seen, the sand out of ComfyUI
00:00 to 01:30 UTC. `bfe816d1` to `19d1660e`. Lead · Design passed board r1.3 on 2026-12-22 at 23:08 and the hood's pane of black glass on 2026-12-23 at 00:30; both are in code. The second plate render waits in the card's line since 23:50.

The first look at the motion showed flying sand two to four times as bright as sand at rest, and the flash audit said no. A streak now hides what is behind it and thins out with its length. The limiter breaks off a band change. The ring's bloom fell from 0.8 to 0.3, which is the board's glow. Each of the 34 findings of issue 106 has its line in `RESEARCH.md` section 22.

Found on the way: nothing drew the ComfyUI sand macro, against the shared rule that each dash shows one ComfyUI asset. Every grain on the plate now has the face of one of its grains (`quartz.rs`). GitHub on `e8cade3d`: all green (run 51214905179).

### 23 December 2026 · Second plate recovered and shared speed spacing applied

The render had completed after the earlier shift ended. The untracked PNGs and generated ledger stayed out of Git and the intake copy was checked byte for byte. The earlier engine stills have a Porsche badge and the old flat hood disc. They are the baseline for the letters alone. The current branch includes the shared lettering and logo work after 36669969. The speed uses the kit's final cell and the unit comes from the speed setting. Local checks at unit314.log, dash314.log and lint314.log passed. Board r1.3 remains the approved reference. The lit hardware has no clearance yet.

### 23 December 2026 · Put the key on the upper left

3b38d18a includes the shared type changes. The second set put the strongest light on the near side. Adjusted all three angular profiles from the measured lamp passes in each view. Added a test for a misplaced secondary peak. The 30 recipe tests passed and Clippy finished cleanly. The measured result on the assembled runtime plates is still due. Source passes and the first assembly remain in the intake archive.

### 23 December 2026 · Front glass on the moving key

In the first join, a sharp patch remained on the near wall on key 1. At the strongest hood sample the direct hardware gave 0.140 in linear light. The lapped return contributed a further 2.744 before clipping. See front330.txt and hood-9b2806d1-film.png in the review folder. The balance now screens both contributions at the lip. The face and nut keep their previous light. The new test samples both regions. All 31 recipe tests and Clippy passed locally.

### 23 December 2026 · Reading the sand through the hood

The original sheets cleared six of the twenty median checks at the glance. Resolved the depth of the visible grains and their reflections separately. Gave the last two modes more settled grains and room at the ends of their bars. The first 2,400 positions per mode and the flight table are unchanged. A narrower tint transition overlapped at the hood angle. Six intervals of 0.02 R now keep the edges apart.

The local recipe reproduced both test sheets byte for byte. At 8,700 rpm the private preview cleared twenty of twenty with its lowest median at 8,439 rpm. The margin of 0.040 on the hood needs checking on release. The old diagnostic labelled neutral supplied gear zero, which shows reverse. The measurements use fourth gear. The revised diagnostic separates neutral and reverse. All 34 recipe tests, 47 dash tests and 19 dashboard gates passed locally with clean Clippy on both crates. No runtime assets submitted.

### 27 December 2026 · Protect the settled sand and its flight table

On `7b2a3ed1`, the tracked 96,008-byte table matches the recovered table from `4449d23e` (SHA-256 `633f258c27a52a09308d449079a8f6a344d99726339dd1fb3f5f46470be9c257`). A fresh comparison using the approved macro B produced `c15c30712f61d24482beadbd327c889cff93973bb9d7bb6b3f637462a6017827`. The first divergence and the hood K8 shortfall are recorded in [TASK](TASK.md). The earlier report of identical indexed positions needs its original December 23 inputs for comparison.

The Forge recipe checks existing sheets, table, macro and scratch pair before writing the respective set. It reads created files back. All 42 scoped Forge tests passed on the cloud CPU. No runtime art, table, shared ledger or light balance changed. #290 remains open.
