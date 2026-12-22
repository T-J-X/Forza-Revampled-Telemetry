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

### 2026-12-01 · Closing-review fixes, assets v2 to v4
After the cold reviewer and the seven review skills (one run each at `27bb4c33`): the screen's content clipped to the screen and the lit LEDs drawn without bloom, plates at half light, labels larger and in opaque ink (`c422f8ab`); the shoulders end in rounded grips, a finer bevel on the carbon, the alcantara tile re-seeded to 52017 after the 1:1 vet found a smeared patch (`3a29a988`); the selector row shows R N D as the real screen does, with the neighbour gears only on the arcs (`eb8b7388`); frosted, near-flush lenses as on press photo 22C0211_054 (`57dbcfef`, `b1d00da4`); total G smoothed before its hold (`9f536f78`). The Hypercar orchestrator's five findings on `65324e14` (LED count and colours, the slab and shoulders, neighbour gears twice, the flat floor, the bevelled logo plate) were answered by the same fixes; its "15 LEDs" was checked against 22C0211_054 and the game frames, which show 12.

### 2026-12-01 · Design sign-off: no
The design sign-off board reviewed the render set of `65324e14` and opened issue 108: `DESIGN SIGN-OFF AmgOneF1: no`, 42 confirmed findings (F1 to F42). Its seat folders are in `D:\FH6\dashes\amg_one_f1\review\`.

### 2026-12-08 · Sign-off patch
Goldens rewritten on lavapipe in WSL after the closing-review fixes (`8d78de20`). Research: superseded passages marked, video sources with timestamps, the departures table, sibling uniqueness (`aecee4aa`). Code and assets for F1 to F42 (`d05d7fd0`): every lit LED stage lifted to the same luminance, an auto-ranging power ring with a round scale, a limiter mark, the rail to the scale's end, the row dark only after an upshift, a gear-10 cap with its test, no ring or stack glow, dimmer road edges with a fade, and the bar plates re-rendered on the local card (v5: 4 px twill tow, a coat band that follows the light, ledger luminance from the visible pixels). Runpod was closed for good that day (TJX), so the plates and every later job ran on the PC's RTX card.

### 2026-12-08 · Live benches
TJX, in the dash thread, on running the benches: "Yes, run them now". Driving (`bmw_m4_cs`): CPU per frame p50 / p99 0.716 / 1.296 ms, 5468 frames, receive to present p99 2.373 ms. Scaffold `CarplayIsland`: 0.778 / 1.492 ms. Parked (`parked`): 0.681 / 1.271 ms, the idle-dimmed frames 0.686 / 1.321 ms.

### 2026-12-08 · Board v5
Four state boards `AmgOneF1 · v5 after sign-off · <state>` on the Penpot page, carrying the sign-off changes (rail to the right margin, limiter mark, R N D selector, ring scale ends, pedal bars at their new place, the wheel bar with its 12 lenses). Board IDs in `README.md`.

### 2026-12-08 · Last code pass, merge of main, final render
Power ring thinner and wider so its figure has clear ground, numerals to 25, a guard on the light angle, `animating()` counts the ring and the bend, the matrix row lists `idle_rpm` after `dash_gates` G2/G3 named it (`0da3a6de`). `origin/main` merged (`1dd979b6`, with the kit's optical-glass change, which this dash does not draw). The static check marked two rail dots at 0.203 and 0.202, so the dots got their own level, 0.16 (`88b7766d`). Final render on that head: GPU 0.230 / 0.250 / 0.258 / 0.253 ms for the four states, sequence p50 0.251 ms, p99 0.257 ms; 25 unit tests and `dash_gates` (10) pass. The render set is in `D:\FH6\dashes\amg_one_f1\renders\final_2026-12-08\`.

### 2026-12-08 · Goldens on the final build
A first try ended at once with exit 127: Git Bash had rewritten the `/mnt/c/...` script path given to `wsl.exe`, and nothing was written. The second run (path conversion off, WSL as root, target on the FH6 drive) wrote the four goldens on llvmpipe, checked them twice and wrote them again byte-identical (`4bdbe5af…`, `01783c1f…`, `bafd96e7…`, `85e8383d…`). The four were opened and looked at.

### 2026-12-08 · Six-lead review panel
Run once at `f76c07cf` as one workflow (`wf_e4d96f15-35f`): the design director (hat 3B), the HMI/UX reviewer, the research scout, the technical artist, the Rust reviewer and the QA reviewer in parallel, then the checker. 57 grouped findings: 46 confirmed, 11 confirmed in part, none rejected. Files: `mockups/AmgOneF1/review/panel_closing/`, copied to `D:\FH6\dashes\amg_one_f1\review\panel_closing\`.

### 2026-12-08 · Fixes after the panel
Code: the row goes dark on the upshift frame and stays dark for 0.15 s (it relit in stage colours over the new gear before); the launch timer's guard divides by the time since the last speed step, with a test at 180 fps over 60 Hz packets; the lens glint follows the key's direction; the coat band became a 3 px painted catchlight above the lens cups; the ring's end numerals moved 16 px inward (board v5 first), the floor's rungs are narrower and fade out before they wrap, the pedal fills are 8 px; "logo plate" wording; the recipe's ledger text says 4 px tow and 0.4 light, and a recipe test ties its frame and lens row to the cluster's. Documents: RESEARCH.md corrected (Forza Horizon 5 frames, the RM Sotheby's still, stale passages, new departures, the ideas not built), a derived-torque note in the telemetry matrix. Reported, not fixed: the wheel bar's hardware findings (they need new plates), the static labels at the glance gate, the colour budget, the row's strobe from the shift point.

### 2026-12-08 · Final render, goldens and benches
TJX, in the dash thread: "Yes auth all tools". Render on the RTX card: GPU 0.230 / 0.249 / 0.256 / 0.252 ms, sequence p99 0.256 ms. Goldens written again on lavapipe in WSL as root, checked twice, a second write byte-identical (`c14dc47d…`, `6e005343…`, `83a43318…`, `1741fcf7…`), then opened and looked at. Live benches of the final build: driving 0.553 / 0.821 ms CPU p50 / p99, the scaffold 0.589 / 0.878 ms, parked 0.552 / 0.813 ms (the idle-dimmed frames 0.549 / 0.840 ms). The four v5 boards were exported again. `E:\fh6-scratch` was retired on `main` that day: the thread's scratch folder is copied to `D:\FH6\dashes\amg_one_f1\renders\2026-12-08_evidence\`, the final review set to `renders\final_2026-12-08_after_panel\`.

### 2026-12-08 to 2026-12-09 · Held for new hardware, v6
The merge-ready build of 2026-12-08 did not merge. TJX, relayed by the coordinator: "New hardware images we want best of the best". What failed before: the weave read as a basket (`mat::carbon` at fibre colour 0.018 and a 4 px tow), a 0.328 sliver at the plate's corner, flat grey lens discs, an alcantara tile whose masked seam repaint drew unlike blocks. v6: a plain bar under the grips, fibre colour 0.12 under the bar's own rig, a soft knee under the static cap, a new alcantara master (seed 52101, `make_seamless` only), 40 px lens caps. The first v6 lenses (a plain milky dome) still read as flat discs at 6× beside the real cap; two more look-dev rounds chose a thin frosted lip round a smoked face (glass variants read as camera lenses, a wide lip as a gasket).
Code: the row is steady at the shift point and strobes at the limiter (tokens `revStages`); the future-look plan agreed with the Hypercar orchestrator (its yes is not TJX's): ignition sweep, a downshift's small entry, light on the glass edge, rungs at 0.14, labels at cap 18. Two faults found on the first v6 render and fixed: the lenses' halo blinked with them, so the flashing area was 46 px tall against the 42 px strip (now only the lens blinks, 40 px); and the lit rims were drawn inside the optional housing, which is off for this dash, so no edge light showed (the glass edge is now drawn in the default view).
Numbers: GPU 0.249 / 0.268 / 0.276 / 0.270 ms, sequence p99 0.278 ms; plates max 0.195; goldens `40f92194…`, `02c1cb75…`, `1e572fdb…`, `ffbb6444…` (lavapipe in WSL, checked twice, a second write identical); bench 0.702 ms CPU p50 against the scaffold's 0.677 (p99 over 1 ms for both on a busy PC). Not fixable in the dash: static labels at 1.9 to 2.4:1 under the 0.20 cap (a ruling). Commit `77177f1e`. The second review panel had not run when this was written.

### 2026-12-09 · Second review panel on v6: not merged
The panel ran once on `ec821a36` (the project manager's go; six seats and the checker): 52 findings, 49 confirmed or confirmed in part. What v6 did not solve: the unlit lenses are still even grey discs without a key highlight and lighter than the real lens; the grips sit at the carbon's value with a flat cut end and no contact shadow; the carbon has no sharp clear coat and reads as a staircase; a stray 1 px line is baked into the bar's lower bevel (the thread's own 1:1 vet missed it: vet the whole plate in tiles, not three crops); the real yoke sweeps up into upright grips and the straight bar was never logged as a departure. On the screen: the lit blue is washed toward lavender by the lift to 0.42, the glass-edge catch does not read at 1:1, the logo zone is over the static cap (0.211), the red block hides the rev fill's head. Every seat answered no on TV6 (it reads as the 2022 screen). Under TJX's rule of 2026-12-08 the dash did not merge. Document findings fixed in the same commit; the rest is the next hardware round, board first.

### 2026-12-09 · v7, the road as the tach: rejected by TJX
TJX on the v6 render: "do you see the issue. the rev limiter looks so out of place. it should be built into the aesthetic instead of just dots." From three written directions TJX picked "A: road is tach". v7 (`37a6997c`) filled the thick red road edges from the near corners up to an arch over the gear; 38 unit tests passed and the GPU time was 0.224 to 0.299 ms, but the fill read at 1.8 to 2.7:1 at the blur gate. TJX on the first render: "wtf is this", then "give up on this for now move onto next". On 2026-12-10, in the dash thread: "it kind of looks ridiculous and nothing like any of the other dashes. It almost looks a little bit retro, but isn't. It's lacking a lot of depth and textures that the others have, but also creativity. It's rather basic and kind of not really what we want going on." Lesson: a pick from a written list says nothing about the picture. Show pictures, and build depth and texture first.

### 2026-12-22 · Restart with a new design, v8
TJX's order queue, row 12: "AmgOneF1: new design | board to TJX first". `origin/main` merged (`fa324882`). The real screen was measured again on the best photos (`RESEARCH.md`, "v8 (2026-12-21): the revs light the room"). The flat screen with a drawn road is replaced by a real hall behind the glass, rendered in Blender: the revs switch on the light channels in its ceiling, and the head of the light throws a beam through haze onto a chiselled gear numeral. Look tests 1 to 6 ran the same night on the PC's card; what each changed: r1 proved the room, r3 the material of floor, ledge and blades, b1 split the light into passes that add up in linear light, b2 brought the chiselled numeral and the beam.

### 2026-12-22 · The dash's pages rewritten for v8, flash limits found
`AGENTS.md`, `SKILLS.md`, `README.md` and `spec.md` now describe v8; the v7 and v6 texts are in git at `757e4613`. The first picture went to TJX at 07:09 UTC (no answer yet; `D:\FH6\dashes\amg_one_f1\POSTS.md`). The flash audit failed on quick upshifts with the first light mix, because the moving head and its beam flash each place twice per gear; two limits fixed it (`RESEARCH.md`, "Flash in quick upshifts and on the limiter"). With the zones drawn with background round each glyph, every label but the scale's "1" passed the glance test; its cap went from 26 to 28.5 px. The import into Penpot was tried on one board: the room as one picture, all text and lines live.
### 2026-12-22 · The frame, the compact layout and the light levels
The frame was made again three times beside the film stills and the real tablet: dark lips whose light rises and falls along the edge, a lower lip of twill carbon, a brushed titanium plinth with a black glass pocket for the brand. Eight brands were tried in the pocket (15 to 280 px wide, none clips). The numerals were cut again from outlines with up to 799 points, because the first ones showed flat facets on their curves. The compact layout for the no-wheel cockpit was drawn as its own layout. The ceiling's levels were lowered until rest and cruise keep the 0.20 of RL18, and the limiter was set 7% under the shift, as Orchestrator · Hypercar asked. Pictures to TJX at 07:09, 07:40, 08:10 and 08:41 UTC, no answer yet. The Penpot row v8 (y 9200) has seven full and seven compact boards with every digit and line live, beside the real screen.
