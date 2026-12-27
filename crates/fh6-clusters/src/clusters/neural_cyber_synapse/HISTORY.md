# NeuralCyberSynapse: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness ..."): the module was scaffolded with the shared under-construction frame.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"): the dash sits in the Sci-Fi category, catalog row 23, build #37, family Sci-Fi, cockpit, target `concept`; recipe registered empty.

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` (batch 2: manifests, READMEs, 1:1 sprites) and `e59abb14` (batch 3: Blender fixes, computed surfaces) made `soma_membrane_grain` (computed, seed 370001) on the pre-build branch `claude/project-thread-ib67x9` (PR #18); `ecc75e5e` (batch 3b) followed. It reached `main` with that branch (`796a0c62`, `77339b13`).

### 2026-11-28 · Pre-research
Commit `482aa871` ("Pre-research: GtrNismoMfd, SapphireMystery, ArNavWayfinder, NeuralCyberSynapse, SynthwaveOutrun, Gt7ModularTripod") by the thread "Research the upcoming dashes ahead": `RESEARCH.md` names the voltage-imaging map of a back-propagating spike as the benchmark, checks the maths row (c = 0.35355, branch ratio 0.6300), corrects the brief's fibre taper to 12.70 → 2.00 px, and lists five `LIBRARY GAP` lines. Drive references folder with `SOURCES.md` (URLs only).

### 2026-11-28 · Catalog sweep
Commit `f21404ad` added the "Checked by pre-research" line to the brief and to `spec.md`.

### 2026-11-28 · Library done
The coordinator relayed "LIBRARY DONE" at 12:42 UTC ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. No thread, branch, pull request, board, render or TJX verdict exists for it on this date.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive": `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Local work on the PC: none found, nothing local to copy. `D:\FH6\dashes\neural_cyber_synapse\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `renders\goldens-main\` (copies of the four scaffold goldens on `main`), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\neural_cyber_synapse\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\neural_cyber_synapse\research\references\`, and everything else to `D:\FH6\dashes\neural_cyber_synapse\masters\google-drive\`. On Drive the folder held: `comfyui`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build chat opens; board r6 (the non-mirrored Rall tree)
The dash's own chat, "Build NeuralCyberSynapse dash", started by orch-sci-fi (TJX 2026-12-16: one chat per dash), branch `claude/dash-neural-cyber-synapse-914124`. Board r5 had passed Lead · Design's re-gates (MPH, traces, labels) with r2 Q1, the mirrored "bracket" tree, still open. Round 6 answers it on the board: a seeded, non-mirrored Rall tree (RESEARCH §11.9), drawn offline with `visual-review render-svg`; the other elements are r5's. P2 posted (`boards\P2_r5_vs_r6.png`); re-check requested in `reviewers\requests\20261216-0835_NeuralCyberSynapse_board_r6.md`. The asset recipe (ComfyUI neuropil candidates; Blender bouton off/on, soma shell, vesicle) is written; its jobs wait in the local GPU queue.

### 2026-12-16 · Plates r1 rejected at the build chat's own 1:1 vet; r2 filed for Asset check

- **r1** (recipe 1a7d79d8, seeds 370101/370102): the neuropil came back with a hard centre-cross seam (tile seam score 10 to 12; `make_texture`'s 8% SDXL repaint of the rolled cross did not join), fish-scale from the 4x upscaler on every fibre, crisp rope-thick fibres and, in seed a, a centred cell body. The lit bouton and the vesicle clipped to flat white discs (emission 6 and 2.5 with the 2.2x hot centre); the clear-glass off bouton and the soma dome mirrored the studio's softboxes as hard grey squares. Not sent to Asset check.
- **r2** (recipe a42a0bc7, runtime 8139f7fc): the neuropil is an SDXL base only (no upscaler), then a Rust defocus (three box passes, about σ 9 px at 4096) and a 22% seamless cross-fade, levels at p0.5/p99.7; four seeds 370111 to 370114, `haze_a` picked (seam 0.91, even density, no subject; b has a dark band, c a dominant star, d is inverted). Boutons are LED caps: smoked unlit (mean L 0.077), lit at 0.45 with a hot core; the soma membrane is frosted (roughness 0.24) over a spec-0 interior (mean L 0.022); the vesicle is a grey jewel with a specular dot. Sheets `D:\FH6\dashes\neural_cyber_synapse\boards\P3r2_*`, `P4r2_*`; Asset check row filed 12-16 13:11.
