# T50Floodlit: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22 (round 5, film-grade hardware)

- **Board v5 is the design** (R0 PASS, Lead · Design, 2026-12-22 07:20 and 07:58; patches 31 to 36 after it are fixes, listed in HISTORY.md). Files and generator: `D:\FH6\dashes\t50_floodlit\boards\v5\` (`gen5.mjs`, then `runall.sh` renders every state and runs every check; last run `check\runall_p36.txt`: no contrast miss, strobe box 36 x 10 px, the shift is the brightest state). Penpot page `07 · T50Floodlit` still shows an older v5: import the frames again.
- **Code so far, no drawing yet:** `motion.rs` (rev stages, floodlight, needle), `scale.rs` (any rev limit, full and compact), `screens.rs` (what the two screens show). They are test-only modules until the drawing uses them; `mod.rs` still draws round 4.
- **Plate v4 recipe:** `tools/asset-forge/src/recipes/t50_floodlit.rs` and its two modules. Nothing is rendered yet. A look test decides the turned face, the lamps' power and the suede seed: `D:\FH6\dashes\t50_floodlit\look\` (`look2.sh`, log `look2.log`; results in `podtest\`, `pod\`, `suede\`, `plate1\`).

### Next steps, in order

1. Read the look test at 1:1 beside refs 01, 02, 08 and 09. Pick the face, the lamps' power, `HEAT` and the suede seed; at the shift only the streaks and the rim turn amber and the ground stays black metal (Lead · Design, 07:58). Put the values into the recipe.
2. Merge `main` once PR 194 (the seam fix for ComfyUI tiles) is on it, then render plate v4 on the local lane, then `FG1` to `FG12`, Tools · Asset check and Lead · Design's stage 4.
3. Draw what touches no plate now (BRIEFING section 2: numerals, rail, the screens' contents); the rest after stage 4. The compact layout reads `layout.compact` from PR 130; T50's row there is `cased(..).or_compact(cased(..))`.
4. Verify, closing review, the orchestrator's gate, the panel, the merge.

## State on 2026-12-16 (history)

- Branch `claude/t50-floodlit`, draft PR #142, owned by the chat "Build T50Floodlit dash" (directed by Orchestrator · Hypercar).
- Board v4.1 (R0 PASS) and plate v3.7 (Asset check PASS, Lead · Design stage 4 PASS) came from Orchestrator · Hypercar's work on `claude/orch-hypercar-aefcbe`; items 1 to 5 below were done there (their Done lines are that thread's to confirm; `D:\FH6\dashes\t50_floodlit\STATUS.md`).
- Direction check: go with changes (round 3). Round 4 drew board v4.1 in code (`1bbbfa1c`, `68e4849f`); results in HANDOVER.md.
- Verify so far: 18 unit tests, clippy, fmt and `dash_gates` (15/15, matrix row updated) pass; GPU p99 0.287 ms. Goldens on WSL lavapipe and the live bench are next.

## State on 2026-12-01 (history)

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28, written from text only: no photo of the instrument was viewed.
- Assets: the five-item pre-build kit in `assets/clusters/t50_floodlit/prebuild/`; no bespoke ComfyUI or Blender asset; no masters.
- Board: none. Goldens: four of the scaffold frame.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it). The same audit rejects the family pattern-setter `PorscheAnalog` (TJX: "amater hour"); its findings are listed in [AGENTS.md](AGENTS.md) as what this dash must never look like.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. See the real instrument (step 1)
Search the web first. Open photo 1 of RESEARCH.md §2 (Top Gear's rev-counter close-up) and photos 2 to 9 at full size; record the face colour and finish, numeral style and end numeral, tick pattern and red zone, needle colour, shape and hub, whether there is a glass, and the lamps (count, hoods, position, colour temperature, hot spot and falloff). Find a night drive and a start-up video. Save the photos to `D:\FH6\dashes\t50_floodlit\research\`. Correct RESEARCH.md where the photos differ from the brief, pick the shift-colour window (over idle to shift, or 0.9 × shift) and pass the LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md states each of those points from a viewed photo or says it stays unconfirmed, with its source.
- Done: no

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1, with `PorscheAnalog` read as a finish reference only; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over the five kit items and the shared lamps, matcap and needle base; write the inventory into RESEARCH.md.
- Done when: RESEARCH.md has the five-golden notes and the KPR1 to KPR5 inventory.
- Done: no

### 3. Penpot board (step 2)
Create `07 · T50Floodlit` and draw the mirrored layout on the 3840 × 2160 board: the Ø480 dial at (0, −10) with satin chapter ring, matt black centre and floating needle; two hooded lamps at ±35° from 12 o'clock; the Ø200 gear cap; tabular speed in the open sector at the foot of the scale; the strip (pick the hood brow of RESEARCH.md §7 A or the straight 760 × 28 strip); the two 300 × 220 panes at (±470, 0) with their pages (RESEARCH.md §9 item 2); the maker's plate. Choose the lamp height against the contrast gate at 6 o'clock (§4), and show the shadows at 0, 4,815, 6,500 and 8,185 rpm. Four states, the limiter state, motion notes. Check AHP11 (envelope, 1000+ HP in the power pane, a square emblem in the logo zone). Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with the states and the signature moment, IDs are in README.md, and exports are in `D:\FH6\dashes\t50_floodlit\boards\`.
- Done: no

### 4. ComfyUI texture (step 3)
Vet the kit's swatches at 1:1 (KPR8); make the black alcantara or suede for the hood underside on the cloud lane with a raw-material prompt (KPR9); add its ledger row.
- Done when: one bespoke ComfyUI asset is in `assets/clusters/t50_floodlit/` with its row and its master on D:.
- Done: no

### 5. Blender hardware (step 4)
Render through the hero library: the dial, ring and cap lit by each flood lamp alone (one render per lamp, linear, so the app mixes them), the hooded lamp pair (off and lit, three keys), the milled needle with its shadow mask, the orange warning lens. Keep static parts at or under 0.20 luminance; check AHP12 macro crops.
- Done when: the renders are in `assets/clusters/t50_floodlit/` with ledger rows and masters on D:.
- Done: no

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the two lamp plates mixed at full strength, the needle and the computed shadows, the live data roughed in. Render `02_mid_cruise`, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills, compare with photo 1 and the Hypercar sibling sheet, and post `DIRECTION CHECK T50Floodlit`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: yes (2026-12-16: DIRECTION CHECK posted, go with changes; round 4 results in HANDOVER.md)

### 7. Build the dash (step 6)
Implement the shadow projection per lamp (soft-edged, "never darker than 40% of the ring's lit level" as the brief says, clipped to the ring), the lamp colour ramp over the last tenth before the shift point, the end numeral rule, the needle spring with feed-forward from `rpm_rate`, the strip, the cap gear (R in `warning`, N at 72% ink, two digits for 10), power with the pull's peak held, the G-ball, the pedal bars, the orange lamp's chosen meaning (RESEARCH.md §5 item 1); every model labelled `MODEL`; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and the unit tests assert, without a GPU, the CATALOG "Real geometry and maths" row (a point P at height h lit from L at height H lands at L + (P − L)·H ÷ (H − h); h = 0 leaves the point where it is; the offset from the lamp grows by H ÷ (H − h)) and the RESEARCH.md §4 values: ratio 1.111 for H 80, h 8; a needle aimed at a lamp gives a collinear shadow nearer the hub; penumbra 2.67 px; falloff 0.052 at 6 o'clock; end numeral 13 for 12,100 rpm; lamps at 4,815 and 8,185 rpm on a 0 to 13, 270° scale; the torque formula, not a quoted figure.
- Done: no (round 4 in code; the RESEARCH §4 penumbra, falloff and torque tests and the cap gear rules still to check)

### 8. Verify (step 7)
Run preview-export, the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row to the inputs read), clippy and fmt on the dash's files, the contrast gate at 6 o'clock with the lamps at their dimmest, the parked and active GPU cost under 0.5 ms, the live bench against a scaffold baseline; compare renders with the board and photo 1.
- Done when: every command's real output is in the handover and all pass.
- Done: no (dash_gates, clippy, fmt and GPU cost pass; goldens and live bench running)

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/T50Floodlit/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend, the kept parts and every departure (strip, pane contents, the orange lamp's meaning, the scale from the driven car), and the OSD keys for needle, lamp, face and ring finish.
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED T50Floodlit` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
