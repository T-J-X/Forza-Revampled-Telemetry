# Gt7ModularTripod: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold.
- Research: the pre-research `RESEARCH.md` of 2026-11-28; step 1 checks (a GT7 video) are open.
- Board: none. Assets: none (no pre-build kit, no bespoke asset). Code: the scaffold. Goldens: 8 (cockpit and hood), drawing the scaffold.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH Gt7ModularTripod` as its first line, the rule files of this folder and TJX's override, and what done looks like; open a draft pull request with the first push, its title starting with `Gt7ModularTripod`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: no

### 2. Step 1: check and extend the research
Confirm each point of [RESEARCH.md](RESEARCH.md) §1 with a GT7 video: no needle (fill band), the strip dark until the alert with the tach fill turning red, the blink rate, the start-up, R and N, the pod-corner arrows. Capture the other five MFD picture URLs. Add the five-golden benchmark notes and the sibling check against `Gt7HoodPro`, `Gt7CockpitPro` and the other Motorsport dashes (`DGM11`).
- Done when: each "unconfirmed" item is answered or marked still open with the reason, and the frames are in the Drive references and `D:\FH6\dashes\gt7_modular_tripod\research\` (never in git).
- Done: no

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` (`gt7_hood_pro`'s assets and materials, `common/`, the hero library) and write it into `RESEARCH.md`. Send the four `LIBRARY GAP` lines (anti-glare micro-matrix, Ø486 dial ring, telltale icon set, smoked LED lens cap) to the pre-build thread through the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: no

### 4. Step 2: Penpot board
On page `07 · Gt7ModularTripod`, decide RESEARCH §9: the fill band, paging by `config.extra` page plus rate-limited event jumps, the hood layout, GT7's dark-until-alert strip, page accents on `accent` and `secondary` with red for alerts, no housing, nothing at the pod corners until identified, the tyre block kept or dropped. Draw 4 states per view as separate pieces, with the strip and slot hand-off in the motion notes; check both envelopes, a 4-digit power value on the POWER page, gear 10 and a square emblem (`AHP11`). Write the zone tables at the top of `mod.rs` and the IDs in `README.md`; export to `D:\FH6\dashes\gt7_modular_tripod\boards\`.
- Done when: the page has 4 states per view and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: no

### 5. Step 3: ComfyUI
The smoked anti-glare micro-matrix (seamless 4096 px), raw-material prompt only, vetted at 1:1 (`KPR8`, `KPR9`).
- Done when: it has an `ASSETS.md` row, the panels read as tinted glass in the render, and its master is in `D:\FH6\dashes\gt7_modular_tripod\masters\`.
- Done: no

### 6. Step 4: Blender
The Ø486 dial ring sprite at three azimuths, the glass swatch from the micro-matrix, the smoked LED lens cap for the strip; the telltale icon set on the board.
- Done when: the runtime files are in `assets/clusters/gt7_modular_tripod/` with `ASSETS.md` rows and the masters are on D:.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first build: the dial rings and panels at full strength, the fills, strip, gear and speed live; render `02_mid_cruise` in the cockpit composite; run the direction check against the manual's pictures; post `DIRECTION CHECK Gt7ModularTripod`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no

### 8. Step 6: build
Finish the `Cluster`: both dials per RESEARCH §4, the strip lit by the alert progress with 120 rpm hysteresis, the suggested-gear box, the steering dot, the pedal bars, the boost sub-gauge only on boosted cars, the fuel semicircle hidden while fuel never changes, the MFD pages with free-roam fallbacks (LAP only when lap number > 0), the grip telltales, the hood layout, the `config.extra` keys. Unit tests: the values in [AGENTS.md](AGENTS.md), "Done means".
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters gt7_modular_tripod` passes.
- Done: no

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU in both views; goldens written and checked twice on lavapipe in WSL; `dash_gates` green with the matrix row and any `DASH_SCENARIOS` entries updated (pedals, steer, boost, G, and the decoded fields it reads); clippy and `rustfmt --check`; the live bench against a scaffold dash, the parked scenario, and repeated cockpit and hood switches.
- Done when: every output is in the handover.
- Done: no

### 10. Step 8: product page and OSD
`mockups/Gt7ModularTripod/index.html` from `preview-export`; the dash in the OSD carousel with its thumbnail and option rows (the page choice among them); the logo zone follows the driven car's brand and shows the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, every departure from the GT7 meter and the brief, and the catalog corrections and `Gt7HoodPro` strip note for the lead.
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line, run the six-lead panel and its checker, post `REVIEW PANEL Gt7ModularTripod`, then merge by root `AGENTS.md` rule 16 and post `MERGED Gt7ModularTripod · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
