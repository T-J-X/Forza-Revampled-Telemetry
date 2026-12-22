# T50Floodlit: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut added the dash as one of 24 new scaffold modules: catalog row 63, Hypercar category, Classic Analog family, target `inspired`, cockpit. TJX asked for the Hypercar inspiration dashes the same day: "some hypercars and supercars inspiration clusters" (CATALOG brief). Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-build kit
Kit made: `spun_aluminium_chapter`, `carbon_twill_pane_frame`, `dial_ring_480`, `centre_cap_200`, `leather_binnacle_black`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3), `ecc75e5e` (batch 3b re-render) and `7551d84f` (batch 3c, seamless spun and sunray grain), made on the branch `claude/project-thread-ib67x9` (PR #18), whose history, with its merges `796a0c62` and `77339b13`, is in `main`; [manifest.json](../../../../../assets/clusters/t50_floodlit/prebuild/manifest.json).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the T.50's instrument from GMA, Top Gear, evo, Hagerty and CarExpert; the shadow maths row checked correct; the lamp-height trade computed; ideas for what the game cannot send. No photo was viewed. Drive references folder with `SOURCES.md`. Evidence: commit `c840ac0c`.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief gained its "Checked by pre-research" line (power figures by date, the dark lower dial with low lamps, the 2.7 px penumbra, photo still unviewed). Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash. It records TJX's verdict on the family's pattern-setter `PorscheAnalog`: "amater hour".

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\t50_floodlit\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\t50_floodlit\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\t50_floodlit\research\references\`, and everything else to `D:\FH6\dashes\t50_floodlit\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_t50_floodlit_carbon_twill_pane_frame`, `hero_prebuild_t50_floodlit_centre_cap_200`, `hero_prebuild_t50_floodlit_dial_ring_480`, `hero_prebuild_t50_floodlit_spun_aluminium_chapter`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Own build chat, first build
The chat "Build T50Floodlit dash" took the dash over from Orchestrator · Hypercar (the Project Lead's intake, TJX 12-16: "move the ones from orchestrators currently into there own"); TJX told it in that chat: "work". It brought over from `claude/orch-hypercar-aefcbe` (head `cdf3c1f0`, PR #88) only this dash's files: the plate v3.7 runtime set (`c4d06ffa`; Tools · Asset check PASS, `tools\asset-checks\t50_floodlit.md` Check 2; Lead · Design stage 4 PASS for code, `D:\FH6\dashes\t50_floodlit\plates_v37_stage4_review_orch-reviewers\FINDINGS.md`), its `ASSETS.md`, the recipe, and the README, RESEARCH and spec updates. Board v4.1 (R0 PASS, `D:\FH6\dashes\t50_floodlit\boards\v4_review_orch-reviewers\FINDINGS.md`) is the layout. First build (CLUSTER_PROMPT step 5): `mod.rs` replaces the scaffold with the plate at full strength, the lamps' flood, the scale and live red zone, the needle sprite with its two projected shadows, the gear cap and gear, the lamp crescents and the limiter strobe, the panes roughed in; 13 unit tests (the maths row, the RESEARCH §4 lamp rpms, the rev latch). Evidence: branch `claude/t50-floodlit`.

### 2026-12-16 · Direction check and round 4
Direction check on the round-3 render (`31b12938`): go with changes (HANDOVER.md, "Direction check"). Round 4 drew board v4.1 in code: the sunburst face under the two lamps' flood (own palette `t50Floodlit` in the tokens), outside block ticks, Oxanium numerals, `RPM x1000`, the `OIL TEMP` lens, the live red zone, the gear ring (RL20), soft needle shadows, the needle held on the limiter, 6 px limiter crescents (strobe 39 px tall), and the board's two panes. The sunburst is `assets/clusters/t50_floodlit/sunburst.png`, written by the dash's own test from the board's ray table, so two fresh builds draw the same frame (`dash_gates` G2/G3). The pane labels moved to the board's grey under the 0.2 static cap; the scale numerals and unit labels then read 1.6–4.1:1 at the blur gate, reported as a conflict of V6 with V11. Brought from `claude/orch-hypercar-aefcbe` (Orchestrator · Hypercar's split plan): `tools/asset-forge/src/img.rs` and the `ior` key of `mat_dielectric`. Commits `1bbbfa1c`, `68e4849f`.

### 2026-12-22 · Round 5: board v5 and the logic behind it
The hold ended (RESTART-2026-12-22). Board v5 follows the car: blue-black turned face, twelve light streaks from six hidden lamps, a lit conical wall, navy leather brows, suede under the hood, measured lettering, Michroma numerals at a constant 0.62, one strobe lamp at twelve o'clock that is dark until the limiter, and a compact layout. R0 PASS at 07:20, confirmed for the final frames at 07:58. Fixes since: HP clear of its figure (31); compact figures clear of the gear ring (32); at the shift the ground stays black metal and the rim is brighter (33, Lead · Design); the G dot moves with the force the driver feels (34); each lamp darkens the ground as it turns amber, and the inner G ring is exactly 1 g (35); compact figures 0.8 px heavier (36).
Code, all with tests and no drawing yet: `motion.rs`, `scale.rs`, `screens.rs`. The board's own numbers caught a scale that started a quarter turn off (`2e97dd3b`). The plate v4 recipe is written and compiles; nothing is rendered.

### 2026-12-22 · Board v5 on the dash, two light tests, five questions
The dash draws board v5 (`ce1d62ad`) on plain shapes; the rendered parts follow. Board patches 35 to 39 after the R0 PASS: the ground stays black metal lamp by lamp at the build-up, live figures stand in fixed cells, the G dot moves the way the driver feels it, the rail is a warm white, the printed red is at 0.194 and lights only on the limiter. Two Blender light tests (`D:\FH6\dashes\t50_floodlit\look\look1_vs_car.png`, `look2_vs_car.png`): the first was too broad, the second has the streaks of photo 01 in width and profile. Photos 01 and 08, measured again, differ from the board in five places (needle, streaks, redline, block tops, needle shadow); asked of Lead · Design at 12:09 UTC with one picture, `look\five_answers.png`.

### 2026-12-22 · The five answers, on the board and in the code
Lead · Design answered from the photos at 13:07 UTC: needle tip 179, straight streaks at their own strengths, block tops steel, shadows by each lamp's share, the open 4 and a purer blue; for the redline yes to the idea and no to the drawing, with a sketch. Board patch 40 (`D:\FH6\dashes\t50_floodlit\boards\v5\patch40.py`) and the code follow it. The streaks of photo 01 were measured one by one (`look\streaks.py`). A blocks' rule fell away: they stand through the red zone now, as on the car.
GitHub's check on `c736af75` was red for one test of the recipe: its sample bar had a crest so wide that 7.5% of it passed 0.20, so the gate refused what the test called good. The gate was right; the sample is narrower now.
