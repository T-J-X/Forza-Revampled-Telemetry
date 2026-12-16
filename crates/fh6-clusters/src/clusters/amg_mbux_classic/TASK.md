# AmgMbuxClassic: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-16

- Status: in build in its own chat ("Build AmgMbuxClassic dash"), branch `claude/dash-amg-mbux-classic`, draft PR 145; directed by orch-supercar.
- Board: v3.3 on D: (`boards\v3_3\`), Lead · Design R0 PASS 2026-12-15. It replaces RESEARCH §9's open choices (no engine-data page, no run-out tick; `HISTORY.md`).
- Assets: plates v3 at `4724eab7`, Tools · Asset check PASS (Check 2), Lead · Design stage 4 PASS for code (08:37). Carried to the next plate render: the chrome lip is lit almost evenly round the ring in every key (about 5,500 to 5,950 px over 0.20 per dial); make it follow the key, bright toward the light and under 0.20 on the far side (`D:\FH6\dashes\amg_mbux_classic\renders\2026-12-16_plates_v3_stage4_review_orch-reviewers\FINDINGS.md`).
- Code: build 1 (`eb863a2d`) replaced the scaffold: unit tests 12/12, clippy clean, dash_gates 15/15, GPU 0.19-0.27 ms. Build 2 (WIP commit after it, **not compiled or tested yet**) fixes orch-supercar's early look (`D:\FH6\dashes\amg_mbux_classic\review\orch_early_look_build1\NOTES.md`): the trail dead-reckoned from speed and lateral G (no world position), the side arcs back to the board (TYRE/FUEL, empty track and dim label without data), the speed tracked in to the face's own tabular width; matrix row edited to match.
- Paused 2026-12-16 by Lead · Efficiency (usage kept for Bugatti and the OSD) until the 12-22 reset or the Project Lead's ring.
- **Next step on resume:** build lane `cargo fmt -p fh6-clusters`, `cargo clippy -p fh6-clusters --all-targets -- -D warnings`, `cargo test -p fh6-clusters --lib amg_mbux_classic`, `cargo test -p fh6-clusters --test dash_gates` (copy the observed row if it differs), `cargo build --release -p preview-export -p visual-review`; then `preview-export --cluster AmgMbuxClassic` on the local lane; compare 02 with board v3.3 (trail line, speed tracking); post P6 build 2; then the direction check (`D:\FH6\dashes\amg_mbux_classic\review\direction_check\DC.md`: the freeze is written, V1/V2 are NO this round; cold-reviewer packet with logo mask -110,168,220,44 cockpit-local and references 01_gt63pro and 04_sl63). Open question to orch-supercar: AGENTS.md says the driven-line map is AmgMbuxTrackPace's alone, board v3.3 has TRAIL. Lip nit for the next plate render (below).

## State on 2026-12-01 (kept for the record)

- Status on `main`: ☐ not started; `mod.rs` is the scaffold.
- Research: the pre-research `RESEARCH.md` of 2026-11-28; frames F1 to F12 are not grabbed.
- Board: none. Assets: none (no pre-build kit, no bespoke asset). Code: the scaffold. Goldens: 4, drawing the scaffold.
- Thread, branch, pull request: none. The `Shared AMG MBUX notes` are on `main` since `AmgMbuxSuperscreen` merged (`421334e3`).

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH AmgMbuxClassic` as its first line, the rule files of this folder (DESIGN_BAR §2 among them), and what done looks like; open a draft pull request with the first push, its title starting with `AmgMbuxClassic`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: no

### 2. Step 1: frames and research
Read the shared AMG notes, then grab F1 to F12 from videos V1 to V8 ([RESEARCH.md](RESEARCH.md) §2.1) and re-measure 1.5 to 1.12 from F1 square to the lens. Settle the open items: whether an upshift bar shows in Classic (F3), where the gear and yellow `M` sit (F4), the Engine Data caps under load (F5), start-up (F6), night and the colour schemes (F7), the km/h scale end and the hybrid version (F9), the two red rim marks (F10). Add the five-golden benchmark notes and the sibling check against `PorscheAnalog`, `PaganiHorologerie`, `CarplayIsland` and every AMG dash (`DGM11`).
- Done when: every F-frame found is in the Drive references and `D:\FH6\dashes\amg_mbux_classic\research\`, and each "unconfirmed" item is answered or marked still open with the reason.
- Done: no

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` and write it into `RESEARCH.md`. Send the five `LIBRARY GAP` lines (tube ring, tube face plate, light-needle profile, tip flare and halo LUT, Engine Data cap glow), with their sizes from F1 and F5, to the pre-build thread through the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: no

### 4. Step 2: Penpot board
On page `07 · AmgMbuxClassic`, decide RESEARCH §9: speed at the real top-centre place (cap 84 or more), the gear placement from F4, the dial size, Engine Data as the default centre content with small soft caps (or the ECO ball or G-force if the sibling sheet shows a clash with Supersport), Barlow Semi Condensed with the slant, the rim marks as the gear run-out tick, the status row with the replacements of RESEARCH §5 (boost on the tach's bottom arc, trip, class and PI chip, drivetrain box). Draw the 4 cockpit states with housing off and the red default palette, and the afterglow and bar in the motion notes; check the envelope, a 4-digit power ladder value and a square emblem (`AHP11`). Write the zone table at the top of `mod.rs` and the IDs in `README.md`; export to `D:\FH6\dashes\amg_mbux_classic\boards\`.
- Done when: the page has 4 states and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: no

### 5. Step 3: ComfyUI
The AMG dial-face material the frame grabs show, raw-material prompt only, vetted at 1:1 (`KPR8`, `KPR9`); no maker's mark in it.
- Done when: it has an `ASSETS.md` row, is visible on the faces, and its master is in `D:\FH6\dashes\amg_mbux_classic\masters\`.
- Done: no

### 6. Step 4: Blender and computed parts
The two dial tubes (ring, face, lens) at three light azimuths and the needle blade, as a screen's thin bright ring rather than machined hardware; the computed `LIBRARY GAP` parts if the pre-build thread has not made them.
- Done when: the runtime files are in `assets/clusters/amg_mbux_classic/` with `ASSETS.md` rows and the masters are on D:.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first build: the tubes at full strength, the light needles, gear and speed live, housing off; render `02_mid_cruise` in the cockpit composite; run the direction check against R1 and F1 with the AMG MBUX rule; post `DIRECTION CHECK AmgMbuxClassic`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no

### 8. Step 6: build
Finish the `Cluster`: both scales from RESEARCH §4, the afterglow, the 12-cell bar, the centre contents behind `AmgMbuxClassicCentre` (Engine Data with torque from the decoded field or the formula fallback, G-force, ECO ball), the fuel arc hidden at `fuel >= 0.995` or when it reads 0 while racing, the `PARK` lamp, the gear run-out tick, the `config.extra` keys. Unit tests: the values in [AGENTS.md](AGENTS.md), "Done means".
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters amg_mbux_classic` passes.
- Done: no

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU (the brief estimates 0.15 ms); goldens written and checked twice on lavapipe in WSL; `dash_gates` green with the matrix row updated (power, boost, G, fuel, torque, handbrake); clippy and `rustfmt --check`; the live bench against a scaffold dash and the parked scenario.
- Done when: every output is in the handover.
- Done: no

### 10. Step 8: product page and OSD
`mockups/AmgMbuxClassic/index.html` from `preview-export`, shown under the red default palette; the dash in the OSD carousel with its thumbnail and option rows (the centre content and the housing toggle among them); the logo zone follows the driven car's brand and shows the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, the deliberate changes, each drop and its replacement, and the catalog correction for the lead.
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line (line 29's AMG clauses included), run the six-lead panel and its checker, post `REVIEW PANEL AmgMbuxClassic`, then merge by root `AGENTS.md` rule 16 and post `MERGED AmgMbuxClassic · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
