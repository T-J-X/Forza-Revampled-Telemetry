# DriftGlass: task

The dash's own thread ("Build DriftGlass dash") owns this file from 2026-12-01 and keeps it current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- `main`: ◐; the module is the scaffold; no `RESEARCH.md` or `HANDOVER.md`; four scaffold goldens; an empty recipe.
- Branch `claude/project-thread-jqvmgb` (draft PR #24, head `4e98d1bc`): `RESEARCH.md` §1 to §15, Penpot v3 board "the judge's line", one ComfyUI and four Blender asset sets, a first-build module with 25 unit tests passing at `48a3de1e`.
- The logo-zone change `fd18ec20` and the merges after it have not been compiled.
- No render of the build exists; the direction check has not run; the matrix row on the branch is not reconfirmed by `dash_gates`.
- The thread is paused (coordinator relaying TJX's "Back to 3").

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section "DriftGlass, SkylineR34Mfd, CymaticResonanceField":
- Only a board export was found; on it the cluster fills a small part of the frame.
- No build render to assess.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Answer the audit: how much of the frame the cluster fills
Hold the v3 board against the 1440×560 envelope and the full 3840×2160 frame. Decide on the board, with the family's frameless rule and the brief's ranks, whether the zones use the envelope well, and record the decision and its reason in `HANDOVER.md`. Any change goes on the Penpot board first, then the code.
- Done when: `HANDOVER.md` has a line on the audit finding with the board export it was judged on, and any board change is in `BOARD.md`.
- Done: no

### 2. Compile the logo-zone merge
In the thread's cargo window: `cargo build --release -p preview-export -p visual-review`, then `cargo test -p fh6-clusters --lib drift_glass`. Fix whatever the merges of `origin/main` or the Brand / Name / Both change broke.
- Done when: both commands pass on the branch head, with their output in the handover's work log.
- Done: no

### 3. Reconfirm the telemetry matrix row
Run `cargo test -p fh6-clusters --test dash_gates`. Check that each observed input is one the dash means to read (local velocity, acceleration, rpm, gear, speed, throttle, brake, distance travelled for LEN) and name every unverified field (rumble, tyre slip) and its fallback in the handover.
- Done when: `dash_gates` passes in full on the branch head.
- Done: no

### 4. First render and the direction check
Render with `preview-export --cluster DriftGlass` under `gpu-lock`. Post the first-build caption, then run the direction check against the frozen expectations (F1 to F9, the four states, the key frames 27, 28 to 41, 42 and 43). Mark the result card, smoke and kerb hatch NOT ASSESSED with the reason, or render them through a scored slide. Check each of TJX's rejection patterns and the "too ai" tells of `RESEARCH.md` §15.1 against named crops. Run the six-lead panel at the direction check too. Post `DIRECTION CHECK DriftGlass`.
- Done when: the decision and every DC line are under `## Direction check` in `HANDOVER.md`, and the post is in the thread.
- Done: no

### 5. Fix the direction-check findings
Every no and every accepted finding: board first, then ComfyUI and Blender where the assets change, then code.
- Done when: each finding has its fix and evidence, or its reason, in the handover.
- Done: no

### 6. Finish the build
Complete `mod.rs`, `drift.rs`, `geom.rs` and `hardware.rs`: allocation-free `update()` and `draw()`, every asset with its procedural fallback, all colours from palette roles, numerals following `input.fonts.display`, speed and power in the user's units.
- Done when: closing-review lines A1 to A4 and B14 to B21 are yes with evidence.
- Done: no

### 7. Verify
Goldens written and checked on WSL lavapipe only (twice, byte-identical); `dash_gates`; clippy and rustfmt on the dash's files; GPU under 0.5 ms per state and in the parked state; the live bench against a scaffold baseline (dash share under 0.3 ms p50); gear `10` fits; the bar stays dark over a new gear; the OSD carousel, logo and custom name through `preview-export --osd`.
- Done when: the real output of each is in the handover.
- Done: no

### 8. Product page and handover
`mockups/DriftGlass/index.html`; `HANDOVER.md` from `program/HANDOVER_TEMPLATE.md` with the before and after pair, perf, the asset and master lists, the cloud spend (`asset-forge cloud spend`), and every departure from the brief and the category note (visor, hexagon, light pipe and fan dropped after TJX's "too ai"; drift score, SPIN, signed angle, the judge's line added).
- Done when: every section of the template is filled.
- Done: no

### 9. Masters on the FH6 drive
Put the 4K masters of `tarmac` and the Blender beauties under `D:\FH6\dashes\drift_glass\masters\` (Google Drive is the fallback) and list them in the handover; the Drive copy was unverified on 2026-12-01.
- Done when: each master in `ASSETS.md` has a file on `D:` named in the handover.
- Done: no

### 10. Closing review and the six-lead panel
Walk the fixed checklist (lines 1 to 44), V1 to V26, the four audit skills, design critique, accessibility review and `rust-review`, then the six-lead panel and its checker. Post `REVIEW PANEL DriftGlass`.
- Done when: every line is yes or NOT ASSESSED with its reason, or reported as unfixable, and `cargo test -p fh6-clusters --test review_panel_gate` passes.
- Done: no

### 11. Merge by rule 16
Merge `origin/main` into the branch, run the gates on that head, post the `READY FOR MERGE DriftGlass · PR #24` line with the head's hash, fast-forward `main`, post the `MERGED DriftGlass` line with the `origin/main` hash, then check PR #24 and the branch by rule 17.
- Done when: the Done rule holds on `origin/main` for `drift_glass`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".

## Where this thread is (2026-12-15, v7 board passed R0; board-only)

- v7 board passed R0 at Orchestrator · Motorsport on 2026-12-15 (log: `D:\FH6\orchestrators\orch-motorsport\reviews\drift_glass.md`). Rank order: the gear (98/70/75 px) is over the speed (75/62/57 px) in cockpit, hood and chase, with the angle leading by TJX's words (`RESEARCH.md` §16.5). Views: hood 01–04 and the chase composite are drawn (`BOARD.md`, "Boards (v7)").
- The Project Lead holds this chat to board-only (2026-12-15): the week's cap is six chats writing code, and this is the seventh. No dash code, no cargo builds and no 3070 jobs until TJX answers on the board (queue row 11). The v7 sheets went to the Project Lead for TJX.
- Carried into code; Orchestrator · Motorsport re-checks each by name at R1–R12:
  1. Chase rev edge: keep the edge strokes unscaled in the chase view and reach at least 4.5:1 at the glance (R5).
  2. Hood daylight (scrim 0): give the hood view the chase view's D0 backing and the black keylines on figures of 40 px and up; render hood 04 over a light bonnet (`#B9BDC2`) for R2.
  3. The hood boards have no 03a or 03b: prove build-up and the steady shift in the hood sequence (RL4, RL11) at R5.
  4. The default chase anchor (1920, 1900) covers the game car's rear: choose a default that clears it in FH6's chase cam, or document why not (R3).
  5. The RL13 flash audit on the slanted edge strobe decides at R5.
- Next, once TJX answers: stage 4 of `efficiency\PIPELINE.md`, where the Blender hero car (and any plate) passes Tools · Asset check and Lead · Design's 1:1 look before any dash code. Then the code rebuild on the existing drift maths (layout for the three views, the kerb map from the rumble flags and world position, the chase view in preview-export), tests, `dash_gates`, a fresh render, `READY FOR GATE` with the render folder to Orchestrator · Motorsport, the panel, and the merge by rule 16.
- Steps 1 to 11 above describe the v3 build; they are redone for v7 from stage 4 onwards.
## Before (2026-12-09, after the Project Lead RESUME)

- TJX restarted the design in this thread ("All of it, start over"); v3 (the slab) and the v4 arc sketch are rejected. On the restart: "im switching you to fable because you are so close".
- v6 board done: six states on the Penpot page `07 · DriftGlass` (IDs, parts and measurements in `BOARD.md`; research in `RESEARCH.md` §16). The drifting top-down car is the hero, frameless; the drift lines' edges are the rev light (rest, build-up, steady shift, limiter); the gear is a roof roundel; the learned kerb shows as a kerb strip with the rear-corner gap.
- Next: the R0 board gate with Orchestrator · Motorsport; then a chase-cam composite, the Blender hero car (local lane), the code rebuild on the existing drift maths (new layout, kerb map from the rumble flags and world position, the chase view in preview-export), the tests, `dash_gates`, a fresh render, the panel through Orchestrator · Motorsport, and the merge by rule 16.
- Steps 1 to 11 above describe the v3 build; they are redone for v6 from step 2 (the board) onwards.
