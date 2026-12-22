# TreadSeismograph: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; not yet checked by a dash thread.
- Board, assets, code: none. Recipe registered, empty. No pre-build kit.
- Goldens: 8 scaffold goldens (cockpit and hood).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no TreadSeismograph section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH TreadSeismograph`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold (cockpit and hood) and keep both `02_mid_cruise` full frames.
- Done when: the introduction is posted, the draft PR is open, the before renders are saved.
- Done: no

### 2. Check and extend the research (step 1)
Check every point of RESEARCH.md; fetch R1–R15; view R1 and R3 at 1:1 for the trace colour; read Gillespie ch. 5 directly; ask the coordinator to fix the catalog (maths row, category note, Risk line, the "pure professional" line). Send the four LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md carries each point confirmed or corrected and the five-golden notes, and the catalog corrections are reported.
- Done: no
Open (2026-12-09): RESEARCH.md section 11 confirms or corrects the points and has the five-golden notes (11.4), but nothing records that the catalog corrections and the four LIBRARY GAP lines were sent to the coordinator (11.10 lists them as still open), and Gillespie ch. 5 is unopened.
2026-12-16 (build chat): the CATALOG line 88 fix went to orch-github (mail row); the LIBRARY GAP lines are this chat's own plates now (step 5 and 6).

### 3. Reuse gate (step 1b)
Run KPR1–KPR5; record the reuse (`perspective`, `adas_road`, `OpticalGlass`, `shift`, `ribbon`, `tach`, `speed`, blue-noise tile).
- Done when: the answers are in RESEARCH.md.
- Done: yes (2026-12-09: RESEARCH.md section 11.5, KPR1 to KPR5 answered yes)

### 4. Penpot board (step 2)
On `07 · TreadSeismograph`: the low chase view with the 1 px footprint and four ribbons at depth; cruise, kerb strike, spin bands, lock dashes, puddle segment, airborne gap, gear-change lift, limiter with the rpm trace off-scale; the pods and the rpm scale; four states per view. Rule on reverse, baseline, clip and the Motorsport trait. Write the page and board IDs into README.md.
- Done when: four states per view and the kerb strike are on the board, the rulings written, IDs recorded, exports in `D:\FH6\dashes\tread_seismograph\boards\`.
- Done: no
Open (2026-12-09): R1 did not pass (wireframe ribbons, puddle glass, stylus against the RPM label, static 0.33 over the cap).
2026-12-16: round 2 drawn with the rev-limiter spec section 7 (no pod row; the stylus locks on the shift notch; only the limiter stop strobes) and the rulings (camera looks back as a mirror, 1:1 paper, lanes, lateral deflection with a hard clip, no reverse, 3 s baseline, no Motorsport trait); exports in `boards\R2\`; R0 requested from Lead · Design; Penpot import queued.

### 5. ComfyUI soot ground (step 3)
Make the smoked-paper soot ground (4096² seamless, ≤3%) on the cloud lane; vet at 1:1.
- Done when: the master is on the FH6 drive with an `ASSETS.md` row.
- Done: no
2026-12-22: seeds 630103 and 630104 with a uniform soot prompt are in the recipe (`--only soot`), not rendered yet; the dash uses the fine grain only, as a tile that runs with the paper.

### 6. Blender stylus parts (step 4)
Render the stylus pod sprite (pen-up and pen-down keys plus G-swing) and the rpm stylus head (with the pinned emissive variant) in `recipes/tread_seismograph.rs`.
- Done when: the runtime sprites are in `assets/clusters/tread_seismograph/` with `ASSETS.md` rows, masters on the FH6 drive.
- Done: no
2026-12-22: round 3 (four recorders, sliding pens, glass head, stop) has Lead · Design's four yes and its recipe; look-dev 3 renders the light passes that set the balance under the caps. Next: masters, FG1 to FG12, Asset check, stage 4.

### 7. First build and direction check (step 5)
First build with the soot ground, ribbons, pods and readouts roughed in; post it; run the DC review and post `DIRECTION CHECK TreadSeismograph`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 8. Build (step 6)
Implement the 0.5 m bins with peak hold per packet and fill between sparse packets, ribbon height from normalised suspension travel minus a 3 s per-wheel baseline frozen when stopped, the 40 px clip, teeth from surface rumble and the rumble flag, puddle segments by distance in water, lateral smear from normalised slip angle, spin bands and lock dashes from slip ratio with throttle or brake, the learned thermal window, the airborne gap, the gear-change lift, the quarter-car `MODEL` fallback after 2 s of stuck suspension fields.
- Done when: unit tests assert the quarter-car values and the bin logic listed in AGENTS.md "Done means".
- Done: no
2026-12-22: records, quarter-car model, movers, the ground's and the rail's geometry and the review road are written with 48 tests; the drawing waits for the plates. When PR 183 is on `main`: `limiter_picture` in `motion.rs` returns `limiter_held`, with a test of 3, 5 and 8 % bounces at 8 Hz.

### 9. Verify (step 7)
`preview-export` for both views (GPU under 0.5 ms; brief estimate under 0.05 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the matrix row grown to the per-wheel fields, clippy, rustfmt, the live bench against a scaffold baseline.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/TreadSeismograph/index.html`; write `HANDOVER.md` with the departures (real fields over the model, puddle as a flag, slip normalised, teeth as a convention, reverse, baseline, clip).
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel (`hmi-design-director` on hat 3D) and the checker; fix confirmed findings; post `REVIEW PANEL TreadSeismograph`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
