# HarmonographDrive: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold.
- Research: the pre-research `RESEARCH.md` of 2026-11-28; step 1 checks are open.
- Board: none. Assets: none (no pre-build kit, no bespoke asset). Code: the scaffold. Goldens: 4, drawing the scaffold.
- Thread, branch, pull request: none.

## State on 2026-12-16

- Thread `Build HarmonographDrive dash` open (orch-psychedelic), branch `claude/dash-harmonograph-drive-b08623`.
- Board r2 posted (P1, 08:52 UTC) at `D:\FH6\dashes\harmonograph_drive\boards\r2\`; R0 requested from Lead · Design. Penpot import waits for a seat.
- Next: R0 loop until pass, then stage 3 (Blender brass rail and bobs, U-channel; ComfyUI soot card), Asset check.

## State on 2026-12-22

- Board r3.1: **R0 PASS**, cockpit and compact (09:32 UTC). Its three small changes, the throttle rule and a trail that fits the kit go into r3.3 (`D:\FH6\dashes\harmonograph_drive\boards\r3\r3.3\`). The formulas are in [RESEARCH.md](RESEARCH.md) section 9.1.
- Next: the Blender plates (rail, rods, bobs, weights, channels, maker's plate, in polished brass) and the ComfyUI studio panorama that they mirror, as recipe `tools/asset-forge/src/recipes/harmonograph_drive.rs`; then Asset check, then Lead · Design lays them beside the Newton & Co. photo and the film stills. No kit code before the plates pass.
- Board r3.3 is posted and in Penpot (09:43 UTC); Lead · Design said yes to both of its additions (10:20 UTC).
- The plate recipe is written: `tools/asset-forge/src/recipes/harmonograph_drive.rs` with `parts.rs` (the meshes, 11 tests) and `studio.rs` (the workshop the metal mirrors, 5 tests). Every push to this branch builds `asset-forge.exe` on GitHub (`.github/workflows/check.yml`).
- Paused before noon UTC to save usage; go on when Lead · Efficiency rings after 13:00 UTC. The last commit is unfinished, and GitHub skipped it: brighter windows, darker oak walls and a yellower brass, measured on the Newton & Co. photo (glints 1 : 0.73 : 0.34, body 1 : 0.53 : 0.14). A quick preview gave 1 : 0.74 : 0.32 for the glints. The recipe's tests have not run on it.
- Next, in this order:
  1. Take `main`'s copies of this folder's pages (PR 193 brings fact-checked ones), then add this branch's changes to them.
  2. Run `cargo test -p asset-forge harmonograph`, or push without `[skip ci]` and let GitHub run it.
  3. Make the look test's files again with `make_look.py` (they still hold the old brass). Then queue the look test on the local GPU lane and the asset-forge build on the build lane; both places were given up for the pause.
  4. Lay the look test (each light on its own, six workshop pictures; `...\renders\2026-12-22_look-brass\`) beside the photo, settle the light and the ComfyUI seed in the recipe, then run `asset-forge --masters harmonograph_drive build --set harmonograph_drive` on the local GPU lane.
- Still open from step 1: the research checks, and a section "Housing in the wheel delete" in RESEARCH.md.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH HarmonographDrive` as its first line, the rule files of this folder (the Psychedelic rules among them), and what done looks like; open a draft pull request with the first push, its title starting with `HarmonographDrive`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: no

### 2. Step 1: check and extend the research
Confirm each Cited point of [RESEARCH.md](RESEARCH.md); get a direct image of RS.11169; read the 1909 twin-elliptic chapter; check EV overall ratios in game. Add the five-golden benchmark notes, the sibling check against `LorenzButterfly` and the Psychedelic dashes (`DGM11`), and the pre-flight charts (figures per gear for a 4-cylinder, V8, V12 and EV car; vertex budget; slope law) (`DGM15`).
- Done when: each "unconfirmed" item is answered or marked still open with the reason, and the images are in the Drive references and `D:\FH6\dashes\harmonograph_drive\research\`.
- Done: no

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` (no kit; other kits' matcaps and brushed steel, the blue-noise tile, `common/`, the hero library) and write it into `RESEARCH.md`. Send the `LIBRARY GAP` lines (brass bob, smoked-glass card, steel U-channel, optional pen nib) to the pre-build thread through the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: yes (RESEARCH.md 8.1, 2026-12-22); the gap lines are superseded by the approved plates, so none were sent

### 4. Step 2: Penpot board
On page `07 · HarmonographDrive`, decide RESEARCH §9: the rotary form, precession from tyre slip with clutch slip as the smear, k = r_gear ÷ 3.0, a taller card (at least about 165 px, 3:2), a white line on smoked glass, the interval caption, the ink-density model kept or dropped. Draw the 4 cockpit states as separate pieces with grip-is-stillness, the new card and the limiter in the motion notes; check the envelope, gear 10 and a square emblem (`AHP11`). Write the zone table at the top of `mod.rs` and the IDs in `README.md`; export to `D:\FH6\dashes\harmonograph_drive\boards\`.
- Done when: the page has 4 states and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: yes (board r3.1, R0 PASS 2026-12-22)

### 5. Step 3: ComfyUI
The studio panorama that the brass, steel and glass mirror (Lead · Design, 2026-12-22, instead of the soot texture): a dark workshop with tall windows, 4096 px.
- Done when: it has an `ASSETS.md` row, its windows can be named in the polished brass, and its master is in `D:\FH6\dashes\harmonograph_drive\masters\`.
- Done: no

### 6. Step 4: Blender
The polished brass bob (and its steel variant), the machined steel U-channel strip for the arcs, the optional glass pen nib, at three light keys, all 4K.
- Done when: the runtime files are in `assets/clusters/harmonograph_drive/` with `ASSETS.md` rows and the masters are on D:.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first build: the arcs and bobs at full strength, the card, the figure from the rotary model, gear and speed live; render `02_mid_cruise` in the cockpit composite; run the direction check against RS.11169; post `DIRECTION CHECK HarmonographDrive`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no

### 8. Step 6: build
Finish the `Cluster`: the learned `[f32; 10]` ratio table (learn when |r − r̄| < 1% for 0.5 s with the clutch at 0), k per gear, precession dφ/dt = 2π s ÷ 0.10 from tyre slip with a 1.5% deadband, the `fast` spring and a ±0.30 clamp, reverse as the co-rotating form, neutral with the pen lifted at 35%, damping from throttle, the airborne hold, the caption once learned, the `config.extra` keys. Unit tests: the values in [AGENTS.md](AGENTS.md), "Done means".
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters harmonograph_drive` passes.
- Done: no

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU (the brief estimates about 0.03 ms); goldens written and checked twice on lavapipe in WSL; `dash_gates` green with the matrix row updated (throttle, G, wheel speeds, drivetrain, clutch); the colour budget measured outside the figure; clippy and `rustfmt --check`; the live bench against a scaffold dash and the parked scenario; extreme cars.
- Done when: every output is in the handover.
- Done: no

### 10. Step 8: product page and OSD
`mockups/HarmonographDrive/index.html` from `preview-export`; the dash in the OSD carousel with its thumbnail and option rows; the logo zone follows the driven car's brand and shows the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, the departures of RESEARCH §9, and the maths-row and brief corrections for the lead.
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line, run the six-lead panel and its checker, post `REVIEW PANEL HarmonographDrive`, then merge by root `AGENTS.md` rule 16 and post `MERGED HarmonographDrive · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
