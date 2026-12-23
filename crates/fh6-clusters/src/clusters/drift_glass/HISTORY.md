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

### 2026-12-09 · TJX rejects v3 and v4 and restarts the design
TJX in this thread on the first build: "okay so this kinda sucks, for the drift dash, i want to see angle, how close to a kerb etc dope as fuck epecially in chase cam etc but it should be implemented so much better." Asked how far to go: chase cam first and the cockpit too, the kerb as live contact plus a learned map, and "All of it, start over". The v4 sketch (a semicircle angle gauge): "okay no this is some bs". On v3 beside it: "remmeber this giant slab, if you can make it not a slab and incorperate the drifiting car cheffs kisss". Then: "im switching you to fable because you are so close" and "i feel on fable youll nail it".

### 2026-12-09 · Boards v5 and v6; shared rev signals
v5 is the first frameless car, one state. Commit `b7e4f6f0`: v6, six cockpit states with the car as the hero and the revs in the drift lines, and `RESEARCH.md` §16. Commit `16262cd5`: the rev light reads the shared `Signals` (`shift_rpm`, `on_limiter`, the tokens' hysteresis); 27 library tests and 10 `dash_gates` passed that day. The Project Lead then stopped the thread for usage.

### 2026-12-15 · Board v7 passes R0
Commit `78f143c5`: the gear outranks the speed, hood states 01 to 04 and a chase composite are drawn. Orchestrator · Motorsport passed R0 (`D:\FH6\orchestrators\orch-motorsport\reviews\drift_glass.md`) and named five points for the code, which stand in `TASK.md`. The Project Lead held the thread to the board until TJX answers.

### 2026-12-22 · Restart; v8, "the car lights its own road"
The restart came through the thread "Project folder organization" on TJX's order: carry on until merged. The reason for v8: v7's flat lines on black met none of the new realism bar. The car now stands on a dark road lit by its own lamps, and the light under it is the rev counter. `51513a59`: the asset recipe (car, wheel, kerb, road, smoke, lights) and the learned kerb map with its tests. Merges of `main`: `939192bf`, `f48dc779`, `de56c52c`. `d4cdfec1`, `e720106b` and `e9f93235` fix the light plates: the ring fades before the plate's edge, the beams end in the dark at every angle, and the ring keeps headroom so nothing clips (GitHub's first run had caught 1.85% of it over 1.0).

### 2026-12-22 · First green run on GitHub
Run 51020827182 on `e9f93235`: fmt, clippy, every test with `dash_gates`, the forge and the tools all green.

### 2026-12-22 · Boards v8 to v8.3; R0 asked
Thirty-four boards in four layouts (cockpit, hood, chase and the compact binnacle), drawn, exported and measured (`BOARD.md`). v8.3 fixed what the glance gate found: figures over the bright road got a stronger soft shade, the compact gear grew to 276, and the gap figure moved off the wordmark when the kerb is on the left. Lead · Design's rulings of 07:40 UTC (photo first; two mirrored strobe pieces of at most 42 px) are in the board. R0 asked of Lead · Design and Orchestrator · Motorsport at 09:56 UTC: `D:\FH6\orchestrators\reviewers\requests\20261222-0956_DriftGlass_board_v8.3_R0.md`.

### 2026-12-22 · R0 of v8.3 and v8.4: passed, with points for one more round
Lead · Design passed v8.3 at 10:13 UTC and the one-violet ring of v8.4 at 11:19; Orchestrator · Motorsport passed v8.3 at 10:40 with five points. Rulings the same day: the gap starts at the outer rear tyre and reads 0.0 on the frame of the touch; the tyre marks do not come back; a pop is 42 px at most, 46 local px in the compact layout; the shift's colour never comes from the brand. The Project Lead's hold of 2026-12-09 stays: no plates, no code, no graphics card before TJX's yes.

### 2026-12-22 · TJX: "Carry on now"
Asked in this thread how to go on (about 19:35 UTC), TJX chose to have the kerb distance fixed and the new boards sent for review. `4befe8dd`: `kerb.rs` measures from the tyre nearest to the kerb, about the roof that the car turns on, with 14 tests.

### 2026-12-22 · Board v8.5; R0 asked
70 boards (`BOARD.md`): the touch, an inside kerb, a change of side, a spin, 38 degrees with the kerb 1.5 m away, a left-hand kerb beside 104 mph, the limiter's lit and dark frames, the kerb as one streak and in sharp blocks. The first was posted to TJX at 20:04 UTC, the request went out at 21:09. 67 of the 70 pass every line of the glance gate; the three that do not are named in `BOARD.md`. The board count of v8.3 in the entry above is 36, not 34.

### 2026-12-22 · R0 of v8.5: passed at Lead · Design
21:18 UTC, ten times yes in all five layouts, no new board: one streak for the kerb at speed, red on the touch only, one soft shade in chase and hood. Four points go into the code (`TASK.md`, item 4), and `D:\FH6\dashes\drift_glass\boards\v8\v8.5\review_lead-design\FINDINGS.md` names five things to look for on the first trial of the car. TJX's yes to the look was still open then.

### 2026-12-22 · TJX's yes to the look; the first render of the car
"All yes" (TJX, 2026-12-22, about 21:26 UTC, in the chat of Lead · TJX desk, which had asked for the yes to this look there at 21:19 with the picture `boards\v8\v8.5\P2_the_look.png`; the desk passed it on as the yes). The hold of 2026-12-09 ended with it. The recipe took `main` in and learned to render a trial's lamps a group at a time, and look test 1 joined the card's line at 21:36 UTC.

### 2026-12-22 · Orchestrator · Motorsport passes v8.5; the hood's shade gets smaller
R0 PASS at 21:30 UTC, except the hood's shade: over a light bonnet it read as a black plate, and TJX wants no slab. Lead · Design agreed at 21:42 and gave the sizes. Hood 02 and 04 were drawn again at 22:01 (`BOARD.md`); they go to Lead · Design and TJX beside the first render of the real car. For the code: the gap figure stops 40 px before the angle.

### 2026-12-22 · The first render of the real 3D car
Look test 1, 22:32 UTC, lamp by lamp at 0 and -38 degrees. On the road at its own size the car holds: heights, wing, vents, steered wheels. Beside TJX's film it does not yet: flat grey paint, carbon chips that read as scratches, panel gaps like ink. Test 2 changes those (`TASK.md`, next action). New standing orders from TJX, in `BRIEFING.md` section 6, for the next board: TJX's own logo in the brand zone instead of a car's (`D:\FH6\shared\logos\tjx\`), a chosen ground for a car display that is only dimmed (`reviewers\dimmed\README.md`), and no new font until `reviewers\modern\MODERN.md` is there.

### 2026-12-22 · The light that suits the car; look test 2 in line
Lead · Design said yes to the hood's softer shade at 22:55 UTC, with one small point ("0.4 m" gets it too). A quick preview on the processor, shaped by the recipe itself, found the light: a face tilted t degrees mirrors what stands 90 - 2t degrees high, so every lamp of test 1 lay as a hard white patch in a screen. Two long soft panels overhead and one thin band 20 degrees high give lines from nose to tail instead, and no patch at any yaw. The same preview showed that carbon flakes larger than 5 cm read as camouflage from the driver's seat. All of it is in the recipe, with tests; look test 2 joined the card's line at 23:35 UTC.

### 2026-12-23 · Look test 2 and the new letters
Look test 2 beside the film: much closer, still a no. Light rims round every panel, grey bars behind the glass and a flat patch on the windscreen gave it away; the recipe has all of that changed, and look test 3 joined the card's line at 01:54 UTC. Board v8.9 draws the specialists' lettering (Inter Tight, a drawn degree ring, units in lower case) and TJX's own logo in chase, cockpit and hood, old above new, for Lead · Design's one yes. Gear, angle, speed and gap pass the glance in all three views (6.2:1 or more); the small units over daylight measure as before, 2.0 to 2.5 to 1 where 2.5 is asked.
