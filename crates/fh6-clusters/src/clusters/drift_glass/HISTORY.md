# DriftGlass: history

Append-only, dated, oldest first. From 2026-12-01 the dash's own thread ("Build DriftGlass dash") owns this file and adds an entry at every milestone: each board version, each render version, each review and panel, the merge, and TJX's words. Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness …") adds the module as a scaffold.

### 2026-11-23 · Earlier work, before the 2026-11-27 rules
Phase 6 Blender renders of a DriftGlass visor (`visor_l.png`, `visor_c.png`, `visor_r.png`, 2528 × 728, seed 1010, three keys at −9°, 0° and 9°) and a board set marked "superseded 2026-11-23" on the Penpot page. `RESEARCH.md` §9 records the renders and does not reuse them (they predate the 4K and Penpot-first rules).

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories …") keeps DriftGlass as catalog row 5, build #13, Motorsport, Modern Digital 2027, cockpit, target `concept`.

### 2026-11-28 · Thread "Build DriftGlass dash" starts; research
Branch `claude/project-thread-jqvmgb`, draft PR #24. Research commits: `4dc49c96` (benchmark Racelogic DriftBox and D1GP DOSS, visor optics, slip maths), `66c44215` (yaw-rate sign from lateral acceleration), `d68f1812` (reference photos), `d071b1c3` (telemetry mapping, edge cases, slip-trace study), `dd6c652c` (shift-light hardware behaviour), `e58ba664` (full decoder fields), `a9647255` (second photo batch), `e3eff0f2` (visor optics study), `6adf4d3d` (ghost-lead study). `24b49375` adds polycarbonate to `docs/specs/optics.md` on the branch. `4b39d10b`: the Penpot board brief.

### 2026-11-29 · v2 board rejected by TJX
TJX on the v2 board (smoked visor, hexagon gear lozenge, cyan and lime, light pipe with comet heads, 180° fan): "no do reesarch this design is too ai". The v2 boards stay on the page renamed `REJECTED v2 …`.

### 2026-11-29 · Five-golden inspection and reuse gate
Commit `1f0e74f4`: `RESEARCH.md` §14 (five goldens, sibling uniqueness, `KPR1`–`KPR5`).

### 2026-11-29 · Redesign research
Three research agents (what reads as AI-made UI, pro drift dashes, production drift displays). TJX answered the request to save the photos: "Yes, save photos". Photos 22 to 41 went to the Drive `references\` folder with `sources.md`. Commit `d1707766`: `RESEARCH.md` §15, the new direction "the judge's line".

### 2026-11-29 · Board v3
Commit `afdf6495`: Penpot v3 boards (`BOARD.md`, page `0642f537-df59-8061-8008-fdd49305139b`): the four states, the signature at 2× and the motion board. The driver's name line was added to all four v3 boards later the same day.

### 2026-11-29 · Assets v1 and v2
Commit `95c1bb4b`: the recipe (tarmac by SDXL; LED bar, window frame, cover glass and car by Blender). The thread vetted the first cloud set at 1:1 and rejected four: the tarmac (too coarse), the LED bar (flat), the cover glass (a grey veil over the window) and the car (too dark). The fixed recipe re-rendered on the cloud lane. Commit `e3d20cee`: the runtime assets and the first modules (`drift.rs`, `geom.rs`, `hardware.rs`).

### 2026-11-29 · First build
Commit `48a3de1e`: `mod.rs` to the v3 board (15-LED bar, gear, tiles, the judge's line, trace, card, logo), the v2 assets, the driver's name, and the frozen direction-check expectations in `HANDOVER.md` (written before any render existed). 25 `drift_glass` tests pass. The bar goes dark over a new gear after an upshift (for `DGM14`).

### 2026-11-29 · Paused; dash gates
Paused for usage pacing (coordinator relaying TJX's "Pace, 3 at once" and "stagger them"). The first render was queued and cancelled before its turn: no render exists. `4043e407` and `1041ab8b`: cleanup and the work log. `dash_gates` finished 9 passed, 1 failed (the matrix row named `race_progress`, which shows only in a finished slide); `6d997a0c` puts the observed row in the matrix, not yet rerun.

### 2026-11-29 · Logo zone follows the shared setting
Resumed in a stagger wave, merged `origin/main` (`e6c2c5ef`), switched the logo zone to the shared Brand / Name / Both setting (`fd18ec20`, "not yet compiled"), then paused again (coordinator relaying TJX's "Back to 3"). The scheduled build, render and tests were cancelled before they started.

### 2026-11-30 and 2026-12-01 · Merges of main
`08580478` (2026-11-30) and `4e98d1bc` (2026-12-01) merge `origin/main` into the branch. Branch head `4e98d1bc`.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md`: only a board export was found for DriftGlass; on it the cluster fills a small part of the frame; no build render to assess. Cloud spend for this dash is not recorded in any source read on this date.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX (2026-12-01): "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Copied to `D:\FH6\dashes\drift_glass\`: the branch's `BOARD.md`, `HANDOVER.md`, `README.md`, `RESEARCH.md` and `spec.md` (`research\branch-slot-8-drift\`); `main`'s `README.md` and `spec.md` (`research\`); the branch's runtime assets and `ASSETS.md` (`masters\runtime-branch-slot-8-drift\`); the asset-forge cloud job folders (`masters\asset-forge-slot-8-drift\`); `main`'s four scaffold goldens (`renders\goldens-main\`); and `E:\fh6-scratch\slot-8-drift` (board exports, reference photos, asset vetting crops, `dash_gates.txt`, scratch scripts) into `renders\scratch-slot-8-drift\`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\drift_glass\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\drift_glass\research\references\`, and everything else to `D:\FH6\dashes\drift_glass\masters\google-drive\`. On Drive the folder held: `bar_beauty_0_preview.png`, `bar_beauty_1_preview.png`, `bar_beauty_2_preview.png`, `car_beauty_0_preview.png`, `car_beauty_1_preview.png`, `car_beauty_2_preview.png`, `comfyui`, `frame_beauty_0_preview.png`, `frame_beauty_1_preview.png`, `frame_beauty_2_preview.png`, `glass_beauty_0_preview.png`, `glass_beauty_1_preview.png`, `glass_beauty_2_preview.png`, `hero_drift_glass_bar`, `hero_drift_glass_car`, `hero_drift_glass_frame`, `hero_drift_glass_glass`, `references`, `textures_drift_glass_tarmac_preview.png`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-28 · Private control measurements on `383fa6c9`

- PR #24 archive `c156d1db6dd3c27c52c0e23a0dfc8ea715447efd` records the later decisions in this folder's `TASK.md` items 1–4, `BOARD.md` and `HISTORY.md`. Lead · Design passed v8.5 on December 22 at 21:18 UTC. The desk recorded TJX's “All yes” to the look at about 21:26, ending the December 9 hold. Motorsport passed at 21:30 except for hood shade. Lead · Design accepted the smaller shade at 22:55 with the same protection required on the gap.
- The December 23 test 2 film comparison still failed. The [subsequent record](../../../../../recovery/claude-catalogue-20261226/drift_glass/POSTS.md) includes later car studies. The v8.9 lettering decision and approval of the rendered assets remain unverified.
- All 12 dormant files matched the [PR #24 source map](DEVELOPMENT.md) for `c156d1db`. The original `BOARD.md` and `RESEARCH.md` belong to that archive. [The Carbon sidecar](../../../../../recovery/claude-catalogue-20261226/drift_glass/masters/blender-5k/DriftGlass-5K/c156d1db/editable/DriftGlass-Carbon.json) matched the private 180,649,175-byte editable and its three 5K and three display files. The separate 180,748,361-byte `proof-661` editable lacks a verified match.
- [Roof registration](SKILLS.md#qualification-checks) kept all 5,677 positive `car_ring.png` texel centres on covered body pixels in the original A and trial F grades. If only the reflection turns about (120,266) after alignment at zero, at 1.20 screen px per car unit it moves 4.06 px off target at −38° and 7.60 at −75°. This is a geometric counterexample.
- The 0.69× v8.5 chase sheet (`v8_86_chase_sheet.png`, SHA-256 `a28acb805de6470a29d45427781020c9c84ed67226e336ed1b9a471814a3cad4`) agreed horizontally within one sheet pixel at 38° for the touch, 0.4 m and 1.5 m. In 03c/d the two pops reached 30.80 sheet px along the car at absolute linear luminance change >0.01 and at most 28.59 at >0.05. The nominal scaled limit is 28.98. Native glow and flag timing remain open. No new render, runtime test or approval.
