# LfaV10Nurburgring: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22, 11:20 UTC

Stopped on Lead · Efficiency's "save state"; carry on after its ring (13:00 UTC or later). Chat "Build LfaV10Nurburgring dash" owns the dash (orchestrator orch-supercar), branch `claude/dash-lfa-v10-nurburgring-e63f20`, draft pull request #152. Checks and release tools build on GitHub (`gh-check.sh`).

**Board v4 is ready for its R0** in `D:\FH6\dashes\lfa_v10_nurburgring\boards\v4\`: full layout (25 states) and compact layout (8 states), with ring look test 2 as a declared stand-in. Sheets: `v4_real_vs_board.png`, `v4_states.png`, `v4_numerals_A_B.png`; compact pictures in `compact\`. Working files are copied to `work\2026-12-22\` (ring look tests, cabin prompts, the recipe's working copy, the rev logic for the shared hold, the composed states in `v4\comp8\`).

Next, in this order:

0. **Read the specialist's rewritten pages first** (AGENTS, SKILLS and TASK of this dash, on `main` by then, else in the worktree `project-folder-org-7c7149`; the chat "Project folder organization", 2026-12-22). When they reach `main`, take main's copies and add this section to them. Their first find is question 160 below, with one test that proves it. They ask for one more picture in the request: the ring of look test 2 on board v4 beside `ref_13` and `ref_15`, all at one ring size. File v4 once, not in parts.
1. **File the R0** (request in `D:\FH6\orchestrators\reviewers\requests\`, row in `mail\orch-supercar.md`, doorbell; orch-supercar first, then Lead · Design). It answers questions 159 to 165 of `20261222-1040_open-rulings-2.md` and asks whether drawing code may start on BRIEFING's four terms:
   - 159, the ring at 540 px with 43 px of metal and its centre 40 px above the anchor: the real share of its radius.
   - 160, one mark of the ring is one step of 500, 1,000 or 2,000 rpm on every car: recommended, drawn (`gen_v4.mjs`, `CAR=` and `LAW=`, `laws.sh`). The review car's face does not change. The scale then needs no learned peak power. If yes: `scale.rs` follows.
   - 161, black numerals with a white edge in the bath: recommended; they pass now that the edge is as wide as the photo's.
   - 162, the white face's numerals: A at the photo's weight (1.5 to 2.2:1 at the glance size) or B, Saira Semi Condensed 900 at 36 px (2.5 to 4.0:1).
   - 163, print at 0.60, metal 0.30 with highlights at 0.75, marks lit at rest: photos 1, 13 and 3.
   - 164, the menu: the OSD already glides the whole dash aside for its panel, and no dash is told that the OSD is open. Recommended: no slide of the ring's own; otherwise the side gauges go out first, as drawn in `06_osd_ring_slide`, and the kit needs a flag.
   - 165, the ComfyUI asset is the cabin that the ring's metal mirrors; no paper grain.
   - Also: neutral satin aluminium instead of titanium; the needle stays blue on the red face; the steady red glow behind the gear on the limiter, keep or drop (rule D); the 12 marks under rule C; torque in lb-ft; the car icon on AUTO only; the compact logo under 42 px.
2. **Graphics card, one job of about 12 minutes** (cancelled at 11:15 with the save-state, so queue it again): six scenes of ring look test 3, then six cabin pictures at 1408x704, all in `work\2026-12-22\grain\seeds.py`. Judge them beside photo 13 and the film bar, put the winner's metal, lug and gasket numbers and the prompt into `recipe\recipe_wip.rs`, then into `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs`. The 4K cabin picture waits for Tools · ComfyUI's tile fix on `main`.
3. **Penpot:** v4 full and compact on page `07 · LfaV10Nurburgring`.
4. **Push the recipe**, wait for `ALL GREEN` (the commits since `1b459579` have not been checked on GitHub: the run of `225c3da7` was cancelled for the merges), render the plates at 2x in three keys, post P3 and P4, Tools · Asset check, Lead · Design stage 4.
5. **When on `main`:** `limiter_held` and `LimiterStyle` (the new `revs.rs` with 9 tests is in `work\2026-12-22\revs_hold\`), `FaceLight`, `Signals::trip` (replaces `Trip` in `readouts.rs`), keyline text.
6. **Visual code**, then goldens, gates, bench, handover, closing review, panel, merge.

Measured on v4 (stand-in ring): every live figure passes at the glance size down to 0.80 of full size (gear 13:1, speed 8:1), smaller openings take the compact layout; compact at the GT-R's 0.438x: gear 12.8 to 16.4:1, speed 10.9 to 12.3:1, all printed numerals 2.5:1 or more. Limiter flash: 29x29 px (compact 28x28), 10 Hz, no red. Dark: static p95 0.194.

Settled for the code:
- The ring's reflection of the face takes the lit state in both strobe frames; drawn from the live face it made the flash box 70x70 px.
- `review::RACE_PAGE`: yes from the coordinator (2026-12-22 10:59). One line in catalog order, the review race as it is, race goldens in the same run as the first goldens, the race page named in the matrix row.
- Carried: no shift cue in top gear or an EV, OLED orbit and parked idle dim from `fh6_core::oled_care`, a flash audit of at least 21 frames, the AUTO needle white or logged as D8, the `needle_dial.rs` request.

## State on 2026-12-01

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists. A v1 module of this rebuild is at commit `21e8a06`.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28: the real meter documented from the manual, press kit and photos; the brief's attack mode, ghost wedges, LED shelf, 363 ms and 92% found to be inventions.
- Assets: the two-item pre-build kit (`spun_titanium`, `titanium_ring_480`); no bespoke asset; no masters.
- Board: none. Goldens: four of the scaffold frame.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it). The same audit rejects the family pattern-setter `PorscheAnalog` (TJX: "amater hour"); its findings are listed in [AGENTS.md](AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Search the web first. Re-read the owner's manual pages 57 to 72 directly; frame-step an owner video at 30 fps or better for the start-up (side gauges radiating out), the menu slide (distance and timing) and the AUTO to SPORT change; find NORMAL and WET face photos; measure the ring's 12 marks on a close photo (cut slots or print); confirm the idle rpm and the Rev Peak wording on manual p. 71; save the photos and frame grabs to `D:\FH6\dashes\lfa_v10_nurburgring\research\`; add the sibling check against `ValkyrieLmp1` and `PaganiHorologerie`. Pass the LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md settles or marks unconfirmed each open point of §9 item 10, with sources.
- Done: no

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over the kit, the car-logo set and `common/`; name the bespoke ComfyUI asset the exit criteria need or record why none fits.
- Done when: RESEARCH.md has the five-golden notes, the KPR1 to KPR5 inventory and the asset decision.
- Done: no

### 3. Penpot board (step 2)
Create `07 · LfaV10Nurburgring` and draw, from photos 1 to 3, the SPORT white face (8 at 12, knee at 4, red sector 9 to 10) as the default and the AUTO face as a setting; the ring (Ø480, 24 px); the hubless line needle; the centre stack (speed, unit, rule, gear or R N D row, mode pill, stopwatch line); the side arcs with their replacements (RESEARCH.md §5); the Rev Indicator stages and the steady red band; the ghost after an upshift; the shift strip (the ring's slots, option A, or the shelf); the OSD slide to the right. Four review states and motion notes. Check AHP11 and a square emblem. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with both faces, the states and the real meter's moments, IDs are in README.md, and exports are in `D:\FH6\dashes\lfa_v10_nurburgring\boards\`.
- Done: v3.3 yes (R0 passed 2026-12-16, page `07 · LfaV10Nurburgring`); v4 no

### 4. ComfyUI asset (step 3)
Make the asset named at item 2 on the cloud lane with a raw-material prompt (KPR9) and vet it at 1:1 (KPR8), or carry the "no" and its reason to the handover.
- Done when: the asset is in `assets/clusters/lfa_v10_nurburgring/` with its ledger row and master on D:, or the handover records the reason.
- Done: no

### 5. Blender hardware (step 4)
Re-render the ring with the 12 through-slots at 30° and a slot alpha mask in the kit's three keys, and a `satin_champagne_aluminium` swatch; pick the finish against photos 1 to 3; check AHP12 macro crops of the slots.
- Done when: the ring sprite and mask are in `assets/clusters/lfa_v10_nurburgring/` with ledger rows and masters on D:.
- Done: no

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the ring sprite at full strength, the SPORT face and needle from live rpm, the centre stack roughed in. Render `02_mid_cruise`, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills, compare with photo 1 in both orders and the Supercar sibling sheet, and post `DIRECTION CHECK LfaV10Nurburgring`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: no

### 7. Build the dash (step 6)
Implement both scale laws (E rule, AUTO 300°, SPORT with the learned peak-power top and half-way knee, fallback to AUTO when the top is too close to the knee), the needle with feed-forward, the stages at 0.85 and 0.95 of the shift rpm, the red band as a steady ramp at 30% alpha or less with hysteresis, the single Rev Peak ghost (hold 0.5 s, fade, opposite colour by palette role), the strip, the stopwatch with its timestamp fallback, the side arcs, the tyre figure on the car icon, the OSD slide; drop the attack-mode rotation; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and the unit tests assert the scale and ghost rules of RESEARCH.md §4 without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export and `preview-export --osd`, the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row), clippy and fmt on the dash's files, the flash audit, the parked and active GPU cost under 0.5 ms, scales from a 4,500 rpm diesel to 12,000+ rpm and an EV, the live bench against a scaffold baseline; compare renders with the board and photo 1.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/LfaV10Nurburgring/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend, the feature inventory, every departure (steady red band, the strip, the replacements for coolant, oil and pressure arcs, the dropped brief inventions) and the face setting.
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED LfaV10Nurburgring` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
