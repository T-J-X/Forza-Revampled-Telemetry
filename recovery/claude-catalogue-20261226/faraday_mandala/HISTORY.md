# FaradayMandala: history

Rule: this log is append-only, dated and oldest first. From 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) owns this file and adds an entry at every milestone: a board version, a render version, a review, the panel, the merge, and TJX's words. Nobody rewrites an entry.

## Log

### 2026-11-28 · Origin, catalog row and scaffold
TJX, 08:20, on the three liquid-metal directions the `KineticLiquidMetal` thread proposed: "Let's have all 3 as seperate clusters" (CATALOG.md); on a card TJX put the Faraday mandala in Abstract. The code re-cut added it as a scaffold, first with `OilSlickChrome` (`ce6ec0cc`), then as catalog row 73 once `OilSlickChrome` was dropped (`ddb921df`; docs/PROGRESS.md decision log). CATALOG.md's "Start first" line put it before every other startable dash.

### 2026-11-28 · Pre-build kit
Computed liquid-metal kit from measured optical constants: studio environment and band, mercury and chrome matcaps, mercury Fresnel table (`ee32b116`; re-rendered in batches `e59abb14` and `ecc75e5e`; build number fixed to #73 in `0ca5a582`).

### 2026-11-28 · Thread start and step 1
Thread `Build FaradayMandala dash`, branch `claude/project-thread-hqrmcu`, draft PR #25. Step 1 research: the laboratory Faraday-wave photograph as the benchmark, the physics, a maths check, board ideas (`2204ac1a`); the render path on a kit standing-wave metal surface, requested from and merged into the kit (`main` `266f471`, PR #26; `2d08efb4`); the cylinder count found in the FH6 packet and decoded on `main` (`60c99c9`; `f566d5de`); motion study of the limiter chaos and the gear-change flip, chaos brightness checked, the idle Bessel mandala ruled out because `CymaticResonanceField` owns plate modes (`b1f181eb`, `50fafe2e`, `1e34dd52`); the ring light computed and added to the kit (`main` `295eb41`, PR #39; `8714a325`, `3a614fbf`); per-engine zoom, review states, lamp-count study, slope table and unit-test plan (`77401de4`, `decd6ce5`).

### 2026-11-28 · Board settled
Penpot page `07 · FaradayMandala`: the brief's Ø760 dish did not fit the 1440×560 envelope, so the dish is Ø406 liquid metal with a chrome lip to R 216, a lamp band R 222–238 over 270°, numerals 0–8 at R 266, 11 lamps at y −306, the gear and speed flanking the dish (`ce2a431d`).

### 2026-11-29 · First build and fix rounds to v5
First build with the Faraday-wave physics, the Blender dish hardware and the ComfyUI opal frost (`b45db0a2`); frozen direction-check expectations (`2cc55023`). v1: the gear moved from Exo 2 to Saira Condensed 700 (the kit loads only the variable font's 400 instance) (`fb15e174`). v2–v3: a key light that lit the flat mirror grey at idle replaced by a stroboscope key armed only while waves stand. v4–v5: the lamp bloom halo replaced by a tight glow; the dish's 30 Hz flicker on the limiter bounce fixed by a 60 rpm backlash (`4b130b51`). v5 GPU p99 0.225 ms.

### 2026-11-29 · Cold reviewer at the direction check
Packet seed 7319: first the dish's pattern, second the gear, third the speed; recognition "don't know"; blind read 8 of 8 for gear, speed and zone. Findings accepted: the dish brighter and busier than the gear, reading as tiled wallpaper of hooks; a flat grey disc where the regrowth front left the centre flat; the arc's shift colour lingering after the limiter; no red zone on the scale. The fixes were written into `mod.rs` but not built (`ac39f6bd`, `7bad6a64`). Paused for usage staggering (`4035161b`); the six panel seats were stopped before answering.

### 2026-12-01 · Builds v6 and v7
Resumed. Merged `origin/main` (`811b05f4`); the fixes built and tested (17 passed, clippy clean). v6 clipped the dish (p95 1.0, contours pure white, the limiter ring yellow) because the kit scales a `RingLight` by the metal's `env_gain` of 16. v7 divides the ring's radiance by that gain: dish p95 0.57 at cruise, 0.38 at the limiter, 0.59 in drift against the gear's 0.92; only the lamps flash; GPU p99 0.225 ms (`a0eb0b82`, `652053cf`). The light-levels note went onto the Penpot notes board (`cc2c1e05`). Cloud spend is not recorded in the handover.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md`, crop of 2026-11-29 (before v7): the centre disc a clipped white cell pattern with jagged dark shapes, the brightest thing on the dash and carrying no reading; a full-white disc of that size would trip the OLED's brightness limiter and glare in a dark cabin; gear and speed unstyled text either side of it. TJX, 2026-12-01, on all threads: "Seriously make sure all threads are correct alot of work looks like shit" (same file).

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote AGENTS.md, SKILLS.md, HISTORY.md and TASK.md from the sources named in them, on TJX's request: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Copied to `D:\FH6\dashes\faraday_mandala\` from the local work found: the dash worktree `%USERPROFILE%\Documents\fh6-worktrees\slot-3-faraday` (research and references, runtime assets, masters, renders under `mockups/`, `main`'s goldens), into `research\`, `masters\`, `renders\` and `review\`. Nothing was copied from Google Drive (not mounted).

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\faraday_mandala\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\faraday_mandala\research\references\`, and everything else to `D:\FH6\dashes\faraday_mandala\masters\google-drive\`. On Drive the folder held: `comfyui`, `hardware_beauty_0_preview.png`, `hardware_beauty_1_preview.png`, `hardware_beauty_2_preview.png`, `hero_faraday_mandala_hardware`, `penpot_board`, `prebuild`, `references`, `textures_faraday_mandala_opal_frost_neutral_b133425b3a1b_preview.png`, `textures_faraday_mandala_opal_frost_preview.png`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.
