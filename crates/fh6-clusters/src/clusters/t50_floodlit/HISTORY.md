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
