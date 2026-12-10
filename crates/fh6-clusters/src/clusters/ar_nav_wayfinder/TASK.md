# ArNavWayfinder: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold.
- Research: the pre-research `RESEARCH.md` of 2026-11-28; step 1 checks are open.
- Board: none. Assets: none (no pre-build kit, no bespoke asset). Code: the scaffold. Goldens: 8 (cockpit and hood), drawing the scaffold.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH ArNavWayfinder` as its first line, the rule files of this folder, and what done looks like; open a draft pull request with the first push, its title starting with `ArNavWayfinder`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: no

### 2. Step 1: check and extend the research
Confirm each Cited point of [RESEARCH.md](RESEARCH.md); grab frames from the MBUX and VW AR footage for the board; confirm in game how FH6's racing line shows (full, braking only, off); try the unopened leads (Mercedes manual AR pages, circuit brake-marker sizes). Add the five-golden benchmark notes and the sibling-uniqueness check against `WindshieldHud`, `TeslaAdas`, `AmgMbuxTrackPace` and `F35HelmetHmd` (`DGM11`).
- Done when: each "unconfirmed" item is answered with a source or marked still open with the reason, and the frames are in the Drive references and `D:\FH6\dashes\ar_nav_wayfinder\research\`.
- Done: no
Open (2026-12-09): RESEARCH.md section 10.1 checks the Cited points, but no frame of the VW footage was obtained (title card only), the in-game racing line check and the Mercedes manual AR pages were not done, and the sibling check against AmgMbuxTrackPace and F35HelmetHmd is not written.

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` over the kit (`perspective`), `common/` (`adas_road`, `shift`, `ribbon`) and the hero library, and write it into `RESEARCH.md`. Name which bespoke ComfyUI and Blender assets the dash will carry, since the research lists none.
- Done when: the inventory and the asset choice are in `RESEARCH.md`.
- Done: no
Open (2026-12-09): RESEARCH.md section 10.5 answers KPR1 to KPR3 and KPR5, but KPR4 is NOT ASSESSED and no bespoke ComfyUI or Blender asset is named (procedural only).

### 4. Step 2: Penpot board
On page `07 · ArNavWayfinder`, decide RESEARCH §9: the ghost in `inkMuted` beside the gear, the ghost lead max(150 m, 4 s × v), the drift swing of the road view by β, the driving-line bytes only after check C, metres or feet, persisting the memory across sessions, the hood layout (vanishing point near y −100, chevrons near y −206), the gate thresholds, the pace light. Draw 4 states per view as separate pieces, with the ghost merge, arch flattening and the chevron-only strobe in the motion notes; check both envelopes and a square emblem (`AHP11`). Write the zone tables at the top of `mod.rs` and the IDs in `README.md`; export to `D:\FH6\dashes\ar_nav_wayfinder\boards\`.
- Done when: the page has 4 states per view and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: no
Open (2026-12-09): boards exist with ids in README.md and exports on D: (cockpit R1_A to R1_D, hood R1H_A to R1H_D), but no motion notes (ghost merge, arch flattening, chevron-only strobe) are on the boards or in README.md, and RESEARCH.md section 9 is not decided.

### 5. Step 3: ComfyUI
At least one bespoke ComfyUI asset, visibly used, chosen on the board (for example the dithered ground inside the rails at 6% luminance or less, RESEARCH §5 item 8 b), vetted at 1:1 (`KPR8`, `KPR9`).
- Done when: it has an `ASSETS.md` row and its master is in `D:\FH6\dashes\ar_nav_wayfinder\masters\`.
- Done: no

### 6. Step 4: Blender
At least one bespoke Blender asset, visibly used, chosen on the board, rendered through the hero library at 4K.
- Done when: it has an `ASSETS.md` row and its master is on D:.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first build: the camera, the rails as the tach, the chevrons, the gear and speed live, the memory writing; render `02_mid_cruise` in the cockpit composite; run the direction check against the MBUX frames; post `DIRECTION CHECK ArNavWayfinder`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no

### 8. Step 6: build
Finish the `Cluster`: the preallocated 65,536-sample memory and spatial hash (32 m cells), localisation within ±64 samples with a ±30° heading match, gates dashed after one pass and solid after a second within 4 m, rewind and fast-travel guards, the target-gear ghost and ticks, lap delta (game fields in a race, memory timing otherwise), the hood view. Ask the coordinator if the memory belongs in `fh6-core`. Unit tests: the camera, ribbon, rail and stop-distance values of RESEARCH §4; a 90° crossing never matching; no allocation after start.
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters ar_nav_wayfinder` passes.
- Done: no

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU in both views (the brief estimates under 0.08 ms); goldens written and checked twice on lavapipe in WSL, from a recorded fixture with two passes and a rewind so gates show; `dash_gates` green with the matrix row and `DASH_SCENARIOS` entries updated for the race fields and driving-line bytes; clippy and `rustfmt --check`; the live bench against a scaffold dash, the parked scenario, and repeated cockpit and hood switches (`DGM12`).
- Done when: every output is in the handover.
- Done: no

### 10. Step 8: product page and OSD
`mockups/ArNavWayfinder/index.html` from `preview-export`; the dash in the OSD carousel with its thumbnail and option rows; the logo zone follows the driven car's brand and shows the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, the departures of RESEARCH §9, the catalog corrections of RESEARCH §4 and the shared-code requests.
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line, run the six-lead panel and its checker, post `REVIEW PANEL ArNavWayfinder`, then merge by root `AGENTS.md` rule 16 and post `MERGED ArNavWayfinder · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
