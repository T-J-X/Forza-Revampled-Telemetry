# KineticLiquidMetal: history

Rule: this log is append-only, dated, oldest first. From 2026-12-01 the dash's own thread ("Build KineticLiquidMetal dash") owns this file and adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-21 · Named a pattern-setter
The catalog of 29 rebuilds and 19 new concepts names `KineticLiquidMetal` the pattern-setter of the Fluid / Generative family (`docs/PROGRESS.md` decision log).

### 2026-11-22 · Scaffold
Phase 7 setup creates the scaffold module, catalog row and registry entry (33dcc78a).

### 2026-11-28 · Code re-cut and pre-build kit
The re-cut to 72 dashes in 9 categories puts the dash in Psychedelic (2d1f114a). The pre-build kit moves the oil-slick set here, "it became the oil-slick chrome blob; no separate OilSlickChrome dash" (bff0e34d); the kit's outputs land in e59abb14 and ecc75e5e (8 computed items in `assets/clusters/kinetic_liquid_metal/prebuild/`).

### 2026-11-28 · Thread "Build KineticLiquidMetal dash" starts, mercury-thermometer direction
Branch `claude/project-thread-nrluim`, draft PR #16. Research and the physics model with tests (7ed43407); first full build (a3486a8f); end-cap recipe (855fb69b) and the end cap from the cloud lane (8b753cbe); optics spec gains borosilicate 3.3 and conductor Fresnel for mercury (37f9f02b); telemetry matrix row and frozen expectations, written 06:55 UTC (41d08693); handover note on the pre-board look (592e2042).

### 2026-11-28 · TJX rejects the thermometer; three directions become three dashes
08:13: TJX on the first board: "looks not abstract enough it's boring". 08:20: "Let's have all 3 as seperate clusters" (CATALOG.md). Research for the Ferrofluid crown (7c28f0de); the sibling check finds `ChronoMultiverse` already is a crown, so the thread recommends the oil-slick blob (9333bff0). 08:52: the blob becomes this dash on that recommendation while TJX is away; `ChronoMultiverse` keeps the crown and `FaradayMandala` (row 73) is added.

### 2026-11-28 · Blob research
Galinstan properties, puddle height and film drainage sources (8a35c850); a check of the kit's thin-film tables (4bf5d035: oil on mercury is a pastel sheen, never a saturated rainbow); the drop's behaviour and telemetry mapping (a29791f7); sheen and ring-down (492eff8d); cylinder count drives the star (1b887d46); limiter fingering matched to D 1.3 (27287a88); the gear void on a glass boss (ba987607, 6a481897, 0246d298); the shift strip as sessile beads (88685d2c). The thread pauses at the end of the day.

### 2026-11-29 · Resumed; blob board and builds v1 to v3
The thermometer build, end caps and its expectations are retired. Five-golden inspection and KPR1–KPR5 are written into `RESEARCH.md`. Penpot boards "Blob · Cockpit" 01–04 and the motion notes (IDs in the branch's `README.md`; exports in Drive `boards/blob_v2/`). Build v1 from the board (7e07702c): the drop reads as a toothed cog. v2 (a8c3ad12): domed puddle, rounder points, wider union; GPU 0.78 ms on the limiter, sequence p99 2.0 ms. Frozen expectations for the blob written 08:50 UTC. v3 (4d98cf3): film stops at 300 nm, open star hollows, one shared cross-section; GPU 0.19–0.68 ms per state, sequence p99 0.96 ms (RTX card).

### 2026-11-29 · Direction check v3 (not finished)
Cold look and premortem written. Cold reviewer (blind seed 2731): gear, speed within 1 and rpm zone right on all 8 frames; benchmark not named; findings: the lit rpm thread looks like the unlit track, the chrome blob competes with the numeral, a notch in the "4", unlit beads near invisible, labels small and dim. The six panel seats answer on v3 and are recorded (8b05fd46 design director, a03ddaf6 technical artist, 0836b239 HMI/UX, d52f450f research scout, 4ebf94f4 Rust systems, 0855b899 QA). Their main findings: oil film invisible (chroma 0.002–0.003); the drop reads as a machined knob; limiter fingering and satellites missing; the drop covers numerals 2 and 7 at the limiter; gear cap 120 under speed cap 132; boss not optical glass and its rim over the static cap; track sprite flat grey (made with `mat::leather`), collar overpainted; GPU over budget on the limiter; film-law citation wrong; sibling check misses `FaradayMandala` and `CymaticResonanceField`; recipe fails clippy. The checker has not run.

### 2026-11-29 · Paused
The coordinator pauses the dash under TJX's "Pace, 3 at once" (CATALOG.md) as the last seats finish. Resume notes are in the description of PR #16.

### 2026-11-30 · Merged main into the branch
affdf34d merges `origin/main` into `claude/project-thread-nrluim` (branch head on 2026-12-01).

### 2026-12-01 · Audit and orchestrator findings
The quality audit (`D:\FH6\audit\2026-12-01\findings.md`, crop of 2026-11-29): the liquid-metal knob is the one strong part; the rev arc is grey with a thin highlight and its end is hard to see; LAT G, LONG G, SLIP and speed are bare text; BRK is an empty outline. orch-psychedelic writes `D:\FH6\dashes\kinetic_liquid_metal\ORCH_FINDINGS.md`: no pattern yet, the shared concept skeleton, bare readouts, sibling distance, board richer than the render; run the checker first on resume.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive". Copied to `D:\FH6\dashes\kinetic_liquid_metal\`: from the branch worktree `%USERPROFILE%\Documents\fh6-worktrees\kinetic-liquid-metal`, the module docs (`research\branch-kinetic-liquid-metal\`), the runtime files and prebuild (`masters\runtime-branch-kinetic-liquid-metal\`), the asset-forge outputs (`masters\asset-forge-kinetic-liquid-metal\`) and the mockups including `_before` and `blind` (`renders\kinetic-liquid-metal\`); the files of an older branch `cluster-kineticliquidmetal-951af0` (its docs, renders and runtime files: column reflection, glass body, housing, mercury, pool); `main`'s four scaffold goldens (`renders\goldens-main\`). Google Drive was not mounted, so nothing came from it.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\kinetic_liquid_metal\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\kinetic_liquid_metal\research\references\`, and everything else to `D:\FH6\dashes\kinetic_liquid_metal\masters\google-drive\`. On Drive the folder held: `boards`, `comfyui`, `end_cap_ao_preview.png`, `end_cap_beauty_0_preview.png`, `end_cap_height_preview.png`, `end_cap_normal_preview.png`, `hero_kinetic_liquid_metal_end_cap`, `hero_kinetic_liquid_metal_track`, `prebuild`, `runtime`, `textures_cap_grain_neutral_f8510656fc00_preview.png`, `textures_kinetic_liquid_metal_cap_grain_preview.png`, `track_ao_preview.png`, `track_beauty_0_preview.png`, `track_height_preview.png`, `track_normal_preview.png`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-08 · Resumed
The coordinator resumes the dash ("Resume 1 per merge", after AmgMbuxSupersport merged at 300cc433). d953b4a3 merges `origin/main` into the branch. The panel checker starts on the v3 seats' findings. First code fixes that need no board change: the star morph keeps up with a fast pull (QA V21: it stayed at idle's 3 points through frames 10–28; new test `the_leading_star_mode_follows_the_review_pull`); the thread's shift stretch is drawn as a tint plus a screen lift with round caps instead of a full-colour multiply (the "dull brown patch"); `G_HOLD` 5 hundredths; the recipe's constant assertion is a `const` block.

### 2026-12-08 · Direction check decided: go with changes
The checker ran once on the six v3 seats (HANDOVER.md, "Checker"): most findings confirmed; not confirmed: ring-down invisible, 03 points uncountable, key light counted twice, unlit bead without highlight, the dashed line's source, the thread tip's one-frame trail, QA's DGM4. Decision "go with changes" with the DC answers (HANDOVER.md, "Direction check: answers and decision"); V15 stays NOT ASSESSED until reference stills of star drops and liquid metal are on D:. `DIRECTION CHECK KineticLiquidMetal` posted with the v3 cockpit render, the 02 glance zones and the 03 board-against-render sheet. `RESEARCH.md` gains the blob's benchmark section with a feature table and render values, the deliberate changes and inference labels, the widened sibling check (FaradayMandala, CymaticResonanceField) and the corrected film-law citation (§4, Mysels). The coordinator is asked whether the polar outline r(θ) may be added to the kit on this branch.
