# NeuralCyberSynapse: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- **Resting since 11:10 UTC** (BRIEFING section 1: eight dashes are at work, and this one is not among them). Lead · Efficiency rings when a place is free. One look test may still run by itself on the local lane; it needs nobody.
- **When rung, first:** `git fetch`, merge `origin/main` once, take main's `AGENTS.md`, `SKILLS.md` and `TASK.md` of this folder (7ac3db52 or later) and add the points below to its "State". Read `clusters\AGENTS.md` once.
- **Decided by Lead · Design, 2026-12-22 12:35 UTC** (these win over older pages):
  - The endings are synapses: our branch ends in a thin tip with a small cup, and another cell's bulb sits over it. Put a real photo of one beside it in the R0; if the photo shows it otherwise, the photo wins. So `grow.py` loses its buds, and the skin gets sixteen cups and sixteen separate bulbs.
  - No drops on the upshift. No clutch gap, no 2 px lean, no start-up show.
  - Rule F: the shift colour never comes from the car's brand; keep the family's shift colour.
- **TJX said yes in this chat** (11:17 UTC) to downloading asset-forge.exe, preview-export.exe and visual-review.exe that GitHub builds from this branch into `C:\fh6-targets\dash-neural-cyber-synapse-914124\gh`, now and after later pushes.
- **Next: board r7 to R0**, in this order. Sources: `D:\FH6\dashes\neural_cyber_synapse\boards\r7_src\`.
  1. **Look test 3** (ticket "glass cell plates for board r7", local lane): the reshaped cell at 2x (unlit and its light passes), the crown lit and unlit at 3x in three milk densities, the body at 3x, and one ending both ways at 6x. The whole cell still wears the old buds; it decides the glass, the body and the light, not the endings. If the ticket ran out, queue the same `look3.sh` again. Its files are `cell9.json`, `cell9_v06.npz` and `look3_final.py`.
  2. **Judge it** against the film bar (`D:\FH6\shared\references\film-bar_2026-12-21\`), the GFP and Golgi cells and the Blaschka photos: does a blind viewer say "nerve cell", does the light fill the fibres, does the body read as real glass? Pick one milk density and set it in `scene.py`.
  3. **Change the draft code** (`code\`), before the board is drawn with it: the climbing light stays at 0.50 or less at idle and in cruise and is full only from the shift zone on (RL18, 2026-12-22); one stroke per pair of sister branches, so a fork is never lit twice; after an upshift the branches the light has left dip to 0.55 and are back in 100 ms; each ending glows 20 px down its own branch; the shift colour follows rule F; MPH cap 42 px in every layout. Make `tree.rs` and `plates.rs` again (`gen_tree.py`, `gen_plates.py`).
  4. **Draw the seven states** with `board_r7.py` (it runs the dash's own draw code) and the limiter's difference sheet; `fit7.py` for the GT-R and the Subaru; glance check at 960 x 540.
  5. **One R0 request** to Lead · Design: the seven states, top gear without a shift cue, the strobe's box in px, the 1200 x 540 box in both cars, a thumbnail beside EvaBioSync, SolarisWarpCore and ArcLadderCascade, the housing, a photo of a real synapse beside our ending, and the one open question (whether the lit threads round the gear are its steady cue at the shift). Penpot after the yes.
- **After R0** (all of it is drafted and formatted in `boards\r7_src\`, none of it compiled yet):
  - the recipe: `port\new\neural_cyber_synapse.rs` and `port\new\neural_cyber_synapse\cell.rs` replace the bouton, soma and vesicle sprites and render the masters at 3x with three light keys; then Asset check, stage 4;
  - the dash: `code\mod.rs`, `tree.rs` and `plates.rs` (make `plates.rs` again from the final plates with `gen_plates.py`). It strobes on `sig.on_limiter` and holds the rest on `sig.limiter_held`, so it needs PR 183 on `main`; no gear pulse.
- **GitHub's checks on 83d0cc08** (run 51012693955): lint, every build and all tests pass except two known ones: this dash's row in `docs/TELEMETRY_USAGE_MATRIX.md` (update it with the r7 code) and the sprite cap test in asset-forge (those sprites go away with r7).
- **Asset check, 06:35 (re-grade the unlit bulb and the soma):** both parts are replaced by r7's plates, so there is nothing to re-grade.
- **Blender runs on the card only** (Tools · Blender, 09:17), look tests included.

## State on 2026-12-16

- **Code, first build (14:4x, WIP pushed):** `mod.rs` replaces the scaffold; `tree.rs` ports the r6 generator (seed 370037; trunk 13.008 px, 37 spines, as the board); 12 lib tests pass. The recipe writes the runtime haze (`neuropil_haze_1440x560.png`) from the passed master on the CPU (`--only neuropil_haze_1440`, no GPU lock).
- **Paused for Bugatti (Project Lead, 14:4x):** the release preview-export run on the build lane was stopped and its slot released; clippy had failed (see 2026-12-22). **Re-run after Bugatti posts MERGED or after the 12-22 reset:** (1) build lane: `cargo fmt --all`, clippy `-D warnings` on fh6-clusters and asset-forge, release asset-forge and preview-export; (2) no lock: `asset-forge --masters neural_cyber_synapse build --set neural_cyber_synapse --only neuropil_haze_1440`, then restore the shared ledgers; (3) local lane: `preview-export --cluster NeuralCyberSynapse`, then DIRECTION CHECK.
- Thread: "Build NeuralCyberSynapse dash" (one chat per dash), branch `claude/dash-neural-cyber-synapse-914124`; reports to orch-sci-fi by mailbox row.
- Board: r5 passed Lead · Design's re-gates; r6 (the non-mirrored Rall tree, RESEARCH §11.9) drawn offline and sent for a re-check; Penpot gets r6 after the yes.
- Assets: recipe written (ComfyUI neuropil candidates; Blender bouton off/on, soma shell, vesicle); jobs queued on the local card. No dash code until the plates pass Tools · Asset check and Lead · Design's 1:1 look check.

- Plates r2 (2026-12-16 13:11): r1 rejected at my own 1:1 vet; r2 sprites at 8139f7fc, neuropil haze_a picked (master only). Waiting on Tools · Asset check (INBOX row), then Lead · Design stage 4. No dash code until both pass.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold.
- Research: the pre-research `RESEARCH.md` of 2026-11-28; step 1 checks are open.
- Board: none. Assets: the one-item pre-build kit (`soma_membrane_grain`), no bespoke asset. Code: the scaffold. Goldens: 4, drawing the scaffold.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH NeuralCyberSynapse` as its first line, the rule files of this folder, and what done looks like; open a draft pull request with the first push, its title starting with `NeuralCyberSynapse`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: no

### 2. Step 1: check and extend the research
Confirm each Cited point of [RESEARCH.md](RESEARCH.md); open the benchmark's figures and the Commons images; settle the unconfirmed items (front delay at a Rall-matched branch point, the 1952 squid-axon speeds, the FitzHugh–Nagumo figure file). Add the five-golden benchmark notes and the sibling-uniqueness check against the Sci-Fi shelf (`EvaBioSync`, `ChronoEventHorizon`, `SolarisWarpCore`, `ArcLadderCascade`, `F35HelmetHmd`, `AeroPlasmaBlade`, `TeslaAdas`) (`DGM11`), and the pre-flight chart across 4-cylinder, V8, V12 and EV cars (`DGM15`).
- Done when: each "unconfirmed" item is answered with a source or marked still open with the reason, and the images are in the Drive references and `D:\FH6\dashes\neural_cyber_synapse\research\`.
- Done: no

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` over the kit, `common/`, the hero library and the shared LED sprites, and write it into `RESEARCH.md`. Send the five `LIBRARY GAP` lines (`synaptic_bouton_30`, `soma_body_260`, `neuropil_defocus_4096`, `dendrite_spine_strip`, `vesicle_16`) to the pre-build thread through the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: no

### 4. Step 2: Penpot board
On page `07 · NeuralCyberSynapse`, decide RESEARCH §9: a stylised apical tree with pyramidal behaviour, the 12.70 → 2.00 px taper, the √d level lengths, "EEG" renamed to patch traces or replaced by the kymograph, no saltatory beads, palette roles only. Draw the 4 cockpit states as separate pieces with the climbing front, the limiter plateau and the upshift retreat in the motion notes; check the envelope, gear 10 in the 260 px soma, and a square emblem (`AHP11`). Write the zone table at the top of `mod.rs` and the IDs in `README.md`; export to `D:\FH6\dashes\neural_cyber_synapse\boards\`.
- Done when: the page has 4 states and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: no

### 5. Step 3: ComfyUI
`neuropil_defocus_4096`, seamless 4096² greyscale, at 6% luminance or less after tint, dressing only; vetted at 1:1 (`KPR8`, `KPR9`).
- Done when: it has an `ASSETS.md` row, shows behind the tree in the render, and its master is in `D:\FH6\dashes\neural_cyber_synapse\masters\`.
- Done: no

### 6. Step 4: Blender
`synaptic_bouton_30` (off and on, rest and two G-swing keys), `soma_body_260` (translucent membrane shell, lit 1 px rim, dark interior, three keys), `vesicle_16`; plus the computed `dendrite_spine_strip`.
- Done when: the runtime files are in `assets/clusters/neural_cyber_synapse/` with `ASSETS.md` rows and the masters are on D:.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first build: the tree and soma sprites at full strength, the front, boutons, gear and speed live; render `02_mid_cruise` in the cockpit composite; run the direction check against the benchmark's figures; post `DIRECTION CHECK NeuralCyberSynapse`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no

### 8. Step 6: build
Finish the `Cluster`: the front X = X_tot × clamp((rpm − idle) ÷ (0.75 shift − idle)) on the `ribbon` spring with the Nagumo sigmoid edge, the 2-node spike scaled by throttle and decaying by level, the bouton strip from 75% to 100% of shift rpm with 100 rpm hysteresis, the limiter plateau and 3 px membrane, the upshift retreat and vesicle burst with a 250 ms lockout, the clutch gap in the rim (hidden until check C), the three traces flat under constant input, the `config.extra` keys. Unit tests: every value in RESEARCH §4 "Unit tests to assert".
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters neural_cyber_synapse` passes.
- Done: no

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU (the brief estimates about 0.15 ms); goldens written and checked twice on lavapipe in WSL; `dash_gates` green with the matrix row updated (throttle, brake, steer, lateral G, clutch); clippy and `rustfmt --check`; the live bench against a scaffold dash and the parked scenario; extreme cars.
- Done when: every output is in the handover.
- Done: no

### 10. Step 8: product page and OSD
`mockups/NeuralCyberSynapse/index.html` from `preview-export`; the dash in the OSD carousel with its thumbnail and option rows; the logo zone follows the driven car's brand and shows the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, the departures of RESEARCH §9 and the brief's taper correction for the lead.
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line, run the six-lead panel and its checker, post `REVIEW PANEL NeuralCyberSynapse`, then merge by root `AGENTS.md` rule 16 and post `MERGED NeuralCyberSynapse · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
