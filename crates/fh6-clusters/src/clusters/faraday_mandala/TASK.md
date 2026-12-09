# FaradayMandala: task

Rule: from 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-09

- The v14f closing panel (six seats in parallel, then the checker) confirmed 55 findings (`HANDOVER.md`, `## Second closing panel (v14f)`). On the Project Lead's RESUME, fix round 5 (v15) fixed them board first: the plan and then the v15 render are on the notes board. Each finding and its outcome is in `HANDOVER.md`, `## Fix round 5 (v15)`. Done: yes.
- Reported, not fixed: the constant-width contours (a kit change), the etch striations (a fix loop in the shared texture pipeline, told to orch-abstract), the static legends' blur-gate contrast (the static-cap rule), and the OSD-close replay (a host signal). Under TJX's rule of 2026-12-08 the Project Lead decides whether these hold the merge. Done: no.
- Next: the v15 closing review, a new six-seat panel and its checker, then the rule-16 merge. Done: no.

## State on 2026-12-08

- The closing review, the six-lead panel and its checker ran on v13 (`HANDOVER.md`, `## Review panel`, committed `a085c0ab`). The merge is **held**: the panel reported hardware and material gaps as not fixed, and TJX's rule of 2026-12-08 sends such a dash back for new plates and a fresh panel.
- Fix round 4 (item 12) is built: v14 (`2179218a`), anti-glare windows (`d14ca8b1`), the ComfyUI etched grain in the opal (`053cbee1`), goldens (`9f37516b`); every confirmed finding is listed with its commit in `HANDOVER.md`, "Fix round 4". STOPPED 2026-12-09 (Project Lead STOP; TJX: "everything stop"), not merged, no locks held. Done: v14f (`0292dcf0`), its closing review, and the six-lead panel on v14f with the checker (HANDOVER `## Review panel`; reports in `D:/FH6/dashes/faraday_mandala/review/close_v14f/panel/`). The panel confirmed hardware, asset, material and recreation findings that hold the merge (TJX 2026-12-08), `dash_gates` is red (the note inside the matrix row, `docs/TELEMETRY_USAGE_MATRIX.md:201`), and the new rev-limiter rule (RL1 to RL22) is unanswered (the 11-lamp crown). On RESUME: send the Project Lead the hold list in one line and wait for its ruling; fix the matrix row; a fix round that starts on the Penpot board (review loop, 2026-12-09); then a new closing review and panel, the merge of `origin/main` (50 behind), and rule 16. Nothing of rule 16 has run.

## State on 2026-12-01 (history)

- On `main`: the scaffold `mod.rs`, [spec.md](spec.md), [README.md](README.md), the computed prebuild kit and the scaffold's four goldens; no `RESEARCH.md`. Status ◐.
- On the branch `claude/project-thread-hqrmcu` (draft PR #25): `RESEARCH.md`, `physics.rs`, `hardware.rs`, `tests.rs`, the built dash at v10 (`49784557`, merged with `main` at `5c60bdbe`), the re-rendered Blender hardware plates, the Penpot board IDs in `README.md` and a `HANDOVER.md` draft through the direction check and fix round 1.
- The direction check is done: the six-lead panel and the checker ran on v7, decision **go with changes**, `DIRECTION CHECK FaradayMandala` posted (handover, `3e0beac8`). Fix round 1 is built (v8 code, v9 assets, v10 levels). No goldens for the built dash yet; nothing merged. The recipe edit is committed.
- No TJX verdict on the dash's look yet.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, "FaradayMandala (crop of 2026-11-29)":
- The centre disc is a clipped white cell pattern with jagged dark shapes inside each cell; it is the brightest thing on the dash and carries no reading. (Item 1.)
- A full-white disc of that size will trip the OLED's brightness limiter and glare in a dark cabin. (Item 1.)
- Gear and speed are unstyled text either side of it. (Item 2.)

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. The dish under the gear and readable as a gauge
The audit's crop predates v7. Check v7 against each audit line at 1:1: no clipped white, no jagged dark shapes, the dish dimmer than the gear, and the pattern reading as liquid-metal contours that carry the revs (the cell size and the pattern band). Keep near-white under 15% of lit pixels (family rule).
- Done when: `visual-review probe` puts the dish's p95 under the gear's in all four states, a 3× tile shows thin contours on black with no clipping, and a fresh cold read names the pattern's change with the revs.
- Progress 2026-12-01: v10 dish p95 0.52 (cruise and drift) and 0.10 (limiter) against the gear 0.92; flat metal median 0.0033; the limiter glints still reach 1.0 as pinpoints; no fresh cold read yet.
- Done: no

### 2. Gear and speed as instruments
The audit found gear and speed unstyled text either side of the dish, and the shared concept-dash skeleton. Design them on the board as parts of the rig (the dish's hardware, the lamp band), from the research's own ideas, then code.
- Done when: the board shows the change first, and a `visual-review sheet` beside `KineticLiquidMetal`, `VernierLoupe`, `VisionPetals` and `CymaticResonanceField` reads as this dash alone at thumbnail size.
- Progress 2026-12-01: gear and speed brought in to x −430 / 440 and the logo zone to 320 × 56 (board first); their instrument treatment is still open.
- Progress 2026-12-08: board v14.1 answers the panel's TV6: the gear in the dish's still zone, the lamps on a crown over the dish, the rpm and the speed in two pods of the plate; code to match, render pending.
- Done: no

### 3. Direction-check panel and post
Run the six-lead panel (design director with the 3C hat) and the checker on the current build, decide go, go with changes or no-go, write it into the handover, and post `DIRECTION CHECK FaradayMandala`.
- Done when: the handover's direction check holds the panel's answers, the checker's confirmations and the decision.
- Done: yes (2026-12-01; see HANDOVER.md, Direction check)

### 4. Cold-reviewer items still open
Recognition was "don't know" (V13 no); the lip read as a plain drawn ring at composite scale (checked with the technical artist's seat, not yet recorded); the response label is small (kept by design as rank 5). Record each with its outcome.
- Done when: each item has a line in the handover.
- Done: yes (2026-12-01; see HANDOVER.md, Direction check)

### 5. Maths across cars
Assert in `tests.rs` the maths row's wavelengths (with the 800 rpm correction), the 90°, 60° and 30° symmetry turns, the cell cap at 36 px, the onset at throttle 0.05 with its 2% guard, and the cylinder fallback; run the pre-flight cases for 4-cylinder, V8, V12, EV and rotary (`DGM11`).
- Done when: `cargo test -p fh6-clusters faraday_mandala` passes with those tests named.
- Progress 2026-12-01: tests for the count source, the layout against measured glyph widths, the hood envelope and the gear-change state (flip, regrowth, resume, reduced flash); the per-engine and onset tests are still open.
- Progress 2026-12-08: `preflight_engines_each_climb_to_the_cap` (4-cyl, V8, V12, 2-rotor by the setting, EV by the default) and `the_onset_has_a_two_percent_guard` added; with `wavelength_matches_dispersion`, `pattern_symmetry`, `m3_zoom_lands_the_cap_on_each_cars_max_rpm`, `flat_below_threshold` and `num_cylinders_zero_uses_the_setting`, `cargo test -p fh6-clusters --lib faraday_mandala` passes, 27 tests.
- Done: yes (2026-12-08)

### 6. Assets vetted and complete
Vet the opal frost and the hardware plates at 1:1 (`KPR8`) and in a 3× macro (`AHP12`); decide on the brief's brushed rim finish; commit the recipe edit; masters to `D:\FH6\dashes\faraday_mandala\masters\`.
- Done when: the branch's `ASSETS.md` holds a 1:1 vetting line per asset and the recipe is committed.
- Progress 2026-12-01: the ComfyUI frost failed its 1:1 check (seam cross, fabric folds) and is retired; the plate is re-rendered (smoked lenses, spun chrome lip under a strip light, procedural opal), p95 0.185-0.188; the 1:1 vetting line in ASSETS.md is still to write.
- Done: no

### 7. Verify
Render on the RTX card under `gpu.lock`; `glance`, `flash --frames 30-41`, `motion`, `static`, `stretch`; goldens on lavapipe in WSL, checked twice; live bench against a scaffold dash and parked and dimmed; `dash_gates`.
- Done when: GPU p99 under 0.5 ms active and dimmed, only the lamps flash, idle still, static parts at or under 0.20, goldens byte-identical twice, the dash adds at most 0.3 ms CPU p50.
- Done: no (2026-12-01, in part: render, glance, flash, motion, static, stretch, goldens twice and the live bench done (HANDOVER.md, "Live bench"); `dash_gates` passed after the merge; the final workspace gate runs at the merge)
- Progress 2026-12-08: v13 after kit 0eaa43c1: GPU p50 0.164–0.250 ms per state, sequence p99 0.210 ms; goldens rewritten on WSL lavapipe, checked twice and rewritten byte-identical (`3d1209b7`).

### 8. Product page and handover
`mockups/FaradayMandala/index.html`; the handover from the template with the before and after pair, perf, assets, masters, the departures (RESEARCH.md §6, the board's Ø406 dish and flanking gear, the Saira gear) and "my calls".
- Done when: `HANDOVER.md` has every section of the template's "Dash threads" part.
- Done: no

### 9. Closing review and panel
Walk the closing checklist line by line, run the review skills once each, then the six-lead panel and the checker; write `## Review panel`; post `REVIEW PANEL FaradayMandala`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes.
- Progress 2026-12-08: ran once on v13; findings held for fix round 4 (item 12); it runs again on the fix round's final build.
- Done: no

### 10. Merge by rule 16
Merge `origin/main`, run the dash's tests, its goldens twice, `dash_gates` and the workspace gate, post `READY FOR MERGE`, fast-forward `main`, post `MERGED FaradayMandala · <sha>`, then rule 17 for PR #25.
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 11. Board exports to the FH6 drive
Export the four state boards and the notes board to `D:\FH6\dashes\faraday_mandala\boards\`.
- Done when: the folder holds a PNG per board named in the branch's `README.md`.
- Done: yes (2026-12-08: `board_01_idle.png`, `board_02_mid_cruise.png`, `board_03_redline_strobe.png`, `board_04_drift_braking.png`, `board_notes.png`)

### 12. Fix round 4 (the closing panel's confirmed findings)
Boards v14.1 first, then the plate (crown, pods, a cross-grain softbox on the spun parts) on the PC's 3070 Ti, then code: the gear in the still zone, the crown lamps, the rpm and speed pods, the band in the primary at 3:1 over its channel and on the lamps' shift frame, the kit's `StrobeClock`, a catchlight that turns with the light, the 0.75 stop lifted, the redline outside the ticks with round ends, the bands idle → shift, no flip out of neutral; then the docs the panel named, a re-render, goldens twice, the bench, and a new closing review and panel.
- Done when: every confirmed item of `## Review panel` is fixed or reported with its reason, and the new panel reports no hardware or material gap as not fixed.
- Progress 2026-12-08: boards v14.1 in Penpot; recipe, `hardware.rs`, `mod.rs`, `physics.rs` and `tests.rs` edited; RESEARCH (F1, F2, F5, F7, σ, R11 rows, §6 items 9, 12 to 17), README and the matrix row corrected; build queued.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
