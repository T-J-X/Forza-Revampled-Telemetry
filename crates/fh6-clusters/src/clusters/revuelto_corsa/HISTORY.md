# RevueltoCorsa: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words); nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut added this dash as catalog row 67, build #56, Supercar category, Modern Digital 2027 family, cockpit, with its scaffold module and an empty recipe `tools/asset-forge/src/recipes/revuelto_corsa.rs`. Evidence: commit `2d1f114a`.

### 2026-11-28 · Pre-build kit
The pre-build batches (pull request #18) made the computed `forged_composite_large_chips` surface, with `manifest.json`, `README.md` and `sheet.png` in `assets/clusters/revuelto_corsa/prebuild/`, and left the hexagon pod and the hex-mesh grille to the thread (the hero library has no hexagon outline or perforation). Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3), `ecc75e5e` (batch 3b re-render).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote `RESEARCH.md`: Lamborghini's four mode teaser screens of March 2023 opened and read (honeycomb ground in all four, round dial in Città, Strada and Sport, wide arc in Corsa, outlined slanted gear by mode colour), the parts kept and the departures, the Corsa arc proportions, replacements for what the game cannot send, and three LIBRARY GAP lines. Lamborghini's own pages still redirected. Evidence: commit `191968d2`.

### 2026-11-28 · Pre-research corrections swept into the brief
The catalog brief and `spec.md` gained the "Checked by pre-research" paragraph (honeycomb in every mode, Corsa arc recommended over the hexagonal ring, red drive rotor, no yellow Corsa). Evidence: commit `f21404ad`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Nothing local to copy: no thread, branch, board, master or render existed for this dash. `D:\FH6\dashes\revuelto_corsa\` holds `research\` (copies of `README.md`, `RESEARCH.md`, `spec.md`), `renders\goldens-main\` (the four scaffold goldens from `main`), and empty `boards\` and `masters\`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\revuelto_corsa\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\revuelto_corsa\research\references\`, and everything else to `D:\FH6\dashes\revuelto_corsa\masters\google-drive\`. On Drive the folder held: `comfyui`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-08 · Boards v1 and v2 (orch-supercar subagent)
Board v1 (`D:\FH6\dashes\revuelto_corsa\boards\v1\`, generator `gen_v1.mjs.txt`) and v2 (`boards\v2\`) were drawn in orch-supercar's chat before this dash had one. orch-reviewers' v1 review (`v1_review_orch-reviewers\FINDINGS.md`) held it for light and depth; v2's re-check (`v2_review_orch-reviewers\FINDINGS.md`, 2026-12-09) was NO: the gear core a pale lit slab, not ref_01's dark core with a red keyline; the carbon-hex flat, not lit perspective cells; the Strada look open. Its "static tick under the V apex" was withdrawn in the same file (speed-digit overlap).

### 2026-12-16 · Build chat opens; board v3 and R0
TJX lifted the usage order at 07:47 UTC ("thats fine we might aswell spank alot out") and ruled one chat per dash; the Project Lead started "Build RevueltoCorsa dash" from orch-supercar's START file. Board v3 (`boards\v3\`, generator `gen_v3.mjs.txt`, 22 4K frames: Corsa and Strada × 4 states + 7 stage frames) fixes the v2 findings and builds the rev limiter into the frame by REV-LIMITER-SPEC: the Corsa chamfers and the keyline over the arc are the Y's two arms (the Strada ")(" brackets in that look); stages at 0.75 / 0.85 / 0.93 × shift_rpm (white, white, red from stage 3); at shift_rpm the crown over the gear closes and the gear floods (steady); only the crown strobes on the limiter (10 Hz, white-hot / dark, 349×19 px). The audit's separate red dashes beside the gear are gone. Self-check (`boards\v3\check\CHECK_v3.md`): 0 glance fails over 22 frames (gear ≥ 8.0:1, live ≥ 4.6:1, print ≥ 2.5:1), static p95 0.198 / 0.107, flash worst 10° field 17 % / 12 %, shift hold 0 px. P1 posted; R0 filed in `mail\orch-supercar.md`. The Penpot upload is queued on the penpot lane (seats held by RAM-cap placeholders).
