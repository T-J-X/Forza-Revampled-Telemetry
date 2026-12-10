# GoldenAngle: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold (`Scaffold::new`).
- Research: the pre-research [RESEARCH.md](RESEARCH.md) of 2026-11-28; not yet checked by a dash thread.
- Assets: the pre-build kit (`seed_bead_26`, `bead_inner_sparkle`) on `main`; no bespoke asset; recipe registered, empty.
- Board, code: none. Goldens: 8 scaffold goldens (cockpit and hood).
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no GoldenAngle section).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread and keep a before
Open with `DASH GoldenAngle`, the task, the rule files and what done looks like; draft pull request with the first push. Render the scaffold (cockpit and hood) and keep both `02_mid_cruise` full frames.
- Done when: the introduction is posted, the draft PR is open, the before renders are saved.
- Done: no

### 2. Check and extend the research (step 1)
Check every point of RESEARCH.md against its source; fetch the 13 references; confirm the g_lat sign on a right-hand corner; decide the gain (0.25°/g or 0.38°/g, §9 item 4) from it; write the DGM15 charts. Send the LIBRARY GAP lines to the coordinator.
- Done when: RESEARCH.md carries each point confirmed or corrected, the sign result, the charts and the five-golden notes.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)

### 3. Reuse gate (step 1b)
Run KPR1–KPR5; vet `seed_bead_26` and `bead_inner_sparkle` at 1:1; record the reuse of the `liquid_glass` studio and the HakosukaS20 jewel lamps.
- Done when: the answers and the vetting result are in RESEARCH.md.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)

### 4. Penpot board (step 2)
On `07 · GoldenAngle`: the field at rest, +0.557 g, −1.46 g and the curled ±1 g arms; braking and accelerating breath; the limiter with lit seeds in `shift`; the gear-change ring; the true-black core and pads; cockpit (1100 × 400) and hood (1500 × 300, core size decided). Pick how overlapping beads on rays draw (§9 item 5). Write the page and board IDs into README.md.
- Done when: four states per view and the arm states are on the board, IDs recorded, exports in `D:\FH6\dashes\golden_angle\boards\`.
- Done: no

### 5. ComfyUI achene-shell macro (step 3)
Make the 4096² seamless striped achene-shell macro on the cloud lane, raw material words only; vet at 1:1.
- Done when: the master is on the FH6 drive with an `ASSETS.md` row.
- Done: no

### 6. Blender neutral bead (step 4)
Render the neutral clear `seed_bead_26` variant with three keys (and the optional contact-shadow ring) in `recipes/golden_angle.rs`.
- Done when: the runtime sprites are in `assets/clusters/golden_angle/` with `ASSETS.md` rows, masters on the FH6 drive.
- Done: no

### 7. First build and direction check (step 5)
First build with the bead field, core, pads and lamps roughed in; post it; run the DC review and post `DIRECTION CHECK GoldenAngle`.
- Done when: the decision and findings are in the handover draft.
- Done: no

### 8. Build (step 6)
Implement Vogel's field (856 seeds cockpit, 1,592 hood), α = α₀ + gain × clamp(g_lat, −3, 3) with a low-pass, a ±0.03 g deadband, a spring and a slew cap (§9 item 3), c = 20 × (1 + 0.06 × clamp(g_long, −1, 1)), the lit share by rank among visible seeds with one-seed hysteresis and 80 ms fades, brightness from throttle (20–35% of the gear), mod-21 hue through the palette ramp, power peak hold. Restart from the golden angle after a stale stream.
- Done when: unit tests assert the values listed in AGENTS.md "Done means".
- Done: no

### 9. Verify (step 7)
`preview-export` for both views (GPU under 0.5 ms; brief estimate 0.15 ms), goldens on WSL lavapipe twice, parked/dimmed cost, `dash_gates` with the updated matrix row (`g_lat`, `g_long`, throttle, power), clippy, rustfmt, the live bench against a scaffold baseline.
- Done when: every number and output is in the handover.
- Done: no

### 10. Product page and handover (steps 8 and 9)
Generate `mockups/GoldenAngle/index.html`; write `HANDOVER.md` with the departures (856/1,592 seeds, seed 0, slew cap, gain, bead colour, hood core, OLED look against the dried head).
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 11. Closing review, panel and merge (step 10)
Walk the checklist, run the review skills once each, the six-lead panel (`hmi-design-director` on hat 3C) and the checker; fix confirmed findings; post `REVIEW PANEL GoldenAngle`; merge by AGENTS.md rule 16.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
