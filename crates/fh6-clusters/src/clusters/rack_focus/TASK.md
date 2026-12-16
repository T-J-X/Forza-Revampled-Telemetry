# RackFocus: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; not yet checked by a dash thread.
- Board, assets, code: none. Recipe registered, empty. No pre-build kit.
- Goldens: 8 scaffold goldens (cockpit and hood).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no RackFocus section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open the thread with `DASH RackFocus`, the task, the rule files and what done looks like; open a draft pull request with the first push. Render the scaffold with `preview-export --cluster RackFocus` and keep `02_mid_cruise` full-frame (cockpit and hood) for the before and after pair.
- Done when: the introduction is posted, the draft PR is open and the before renders are saved.
- Done: no

### 2. Check and extend the research (step 1)
Read RESEARCH.md, the Drive `rack_focus\references\SOURCES.md` and fetch the 12 reference images of §2. Check every point: the S4/i iris at T2, the Cooke Look frames, the rack timing on reference 9 (300 ms out, 500 ms in), the Lucid Gravity Zen and BMW shy-tech references, ISO 15008. Re-derive the maths table of §4 and keep the sibling check of §9. Send the four LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md is updated with each point confirmed or corrected, the reference photos are saved, and the five-golden notes are written.
- Done: no

### 3. Reuse gate (step 1b)
Run `kit-and-prebuild-reuse-gate` KPR1–KPR5 and write the inventory into RESEARCH.md: `common::shift`, `hero_gear`, `speed`, `tach`, `race`, `tyre_slip`, `gball`, `label`, `type_sets`, `housing.rs`, `review.rs`, the blue-noise tile; decide how plane 2 is blurred (the dash's own quarter-resolution pass, or a kit paint through the coordinator).
- Done when: the KPR1–KPR5 answers and the blur route are in RESEARCH.md.
- Done: no

### 4. Penpot board (step 2)
On `07 · RackFocus`: the cockpit slab (1400×500, implied by the 1 px rim and 18/255 crescent) and the hood slab (1760×400, tiles on the wings); planes 0, 1, 2; four states per view, plus the sharp and racked states and the gear change; SPIN/LOCK/FUEL/LIM/TYRE lamps; the free-roam laps tile; the focus scale or T-stop idea for the space the game cannot fill (RESEARCH.md §5). Check AHP11 and the glance checks. Write the page and board IDs into README.md.
- Done when: the board exists with four states per view and the signature moment, and its IDs are in README.md; exports are in `D:\FH6\dashes\rack_focus\boards\`.
- Done: no

### 5. ComfyUI texture (step 3)
Make the obsidian volcanic-glass macro texture, 4096×4096 seamless, on the cloud lane, raw material words only; vet it at 1:1 (KPR8, KPR9).
- Done when: the master is in `D:\FH6\dashes\rack_focus\masters\` and has an `ASSETS.md` row with recipe, seed, licence and file name.
- Done: no

### 6. Blender hardware (step 4)
Render the polished obsidian swatch (rim and crescent at the rest key and two G-swing azimuths) and the slim 34 px LED lens pod sprite, off and on, with the hero library in `recipes/rack_focus.rs`.
- Done when: the passes are in `assets/clusters/rack_focus/` with `ASSETS.md` rows, the masters on the FH6 drive.
- Done: no

### 7. First build and direction check (step 5)
Replace the scaffold with a first build that draws the Blender plate at full strength and the data roughly on top. Post the first-build render, then run the direction check (DC lines, AHP, OOP, DGM, design critique) and post `DIRECTION CHECK RackFocus` with the decision.
- Done when: the decision and every finding are in the handover draft.
- Done: no

### 8. Build (step 6)
Finish the `Cluster`: the rack state machine (enter at |G| ≥ 0.85 or brake ≥ 0.35; leave after |G| < 0.5 and brake < 0.35 for 400 ms and at least 1.2 s after entry; impact spikes over 3 g for under 50 ms ignored; reset to sharp on stale or pause), the iris-pull σ (plane 1 at half of plane 2), the learned per-car G threshold, `config.extra` keys for thresholds, depth, dimming and bokeh shape. Allocation-free `update()` and `draw()`.
- Done when: unit tests assert 0.2525 mm, σ = c/4, σ1 = 4.00 and σ2 = 8.00 px at full rack (2.00 and 4.00 at half), parallax ÷ blur = t/A, breathing 1.0088, and the state machine.
- Done: no

### 9. Verify (step 7)
Run `preview-export` for both views (GPU time under 0.5 ms, blur pass included), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the updated matrix row, clippy, rustfmt, the live bench against a scaffold baseline (under 0.3 ms CPU share). Check that plane 2 tiles stay legible when racked.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/RackFocus/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, departures (iris pull, 0.99, 70%, SPIN/LOCK `MODEL`, 13 taps at quarter resolution) and "my calls".
- Done when: `HANDOVER.md` exists with every section of the template.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the closing checklist, run the review skills once each and the six-lead panel with the checker (`hmi-design-director` on hat 3B); fix confirmed findings; post `REVIEW PANEL RackFocus`; merge by AGENTS.md rule 16 and post `MERGED RackFocus · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
