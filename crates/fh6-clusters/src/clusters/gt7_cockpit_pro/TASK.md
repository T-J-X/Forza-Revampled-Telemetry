# Gt7CockpitPro: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28), `spec.md`, `README.md`, four scaffold goldens, an empty recipe, nine GT7 reference pictures on `D:\FH6\dashes\gt7_cockpit_pro\references\`, the finished sibling `Gt7HoodPro` on `main` with its assets.
- Does not exist: a Penpot board, bespoke assets, `assets/clusters/gt7_cockpit_pro/`, `HANDOVER.md`.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. The audit's section on `Gt7HoodPro` names faults in the parts this dash shares; item 2 below checks each of them on this dash's board.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Confirm the K1 to K9 measurements against the nine pictures on D: (about ±3 px error); watch a GT7 race start for the start-up; confirm that `cylinders` 0 means an EV; check every decoded field the dash wants (tyre temps, fuel, distance, puddles, rumble strip, AI brake difference, slip ratio) at check C; record the five-golden notes and the sibling check against `Gt7HoodPro` and `Gt7ModularTripod`; send the Chase View correction to the coordinator for `Gt7ModularTripod`.
- Done when: every "unconfirmed" in RESEARCH.md is settled or carried with a reason.
- Done: no

### 2. Run the reuse gate and the sibling's audit check (step 1b)
KPR1 to KPR5 in RESEARCH.md: the hood assets and recipe materials, `common/` parts, the D: grain and LUT. Then answer each audit finding on `Gt7HoodPro` for this dash: the strip lights in normal driving, the car and tyre icon reads at a glance (or is left out until the tyre fields pass check C), any boost arc has a scale, no part carries a bevel nothing else shares, every icon is large enough to read, no wide empty gap and no floating wordmark.
- Done when: the KPR answers and the seven audit answers are in RESEARCH.md.
- Done: no

### 3. Draw the Penpot board (step 2)
Page `07 · Gt7CockpitPro`: answers to RESEARCH.md §9 (no round dials or paged MFD; the hood's faces; GT7's readout sizes or the brief's caps; the arch rise; 95 ticks or a pitch-led count; the pod hidden until the braking tint; no diamonds); 60 px of true black between arch and gear; the right limb at 70%; pedals and G in the flanks; the shy lap line; the four states, the crest strobe and the tile hand-off; the cockpit board beside the hood board.
- Done when: the page exists with four states and both signature moments, and its IDs are in README.md.
- Done: no

### 4. ComfyUI and Blender assets (steps 3 and 4)
ComfyUI: the anti-glare micro-matrix for the carrier at cockpit scale, raw material only, vetted at 1:1. Blender: the arch's LED carrier and smoked lenses on the board's curve (or the instanced lens sprite at −110°, −135° and −160°), the pod, the two machined feet, the gear rim relit for the cockpit, with the hood recipe's materials.
- Done when: each asset is in `assets/clusters/gt7_cockpit_pro/` with an ASSETS.md row and its master on D:.
- Done: no

### 5. First build and direction check (step 5)
Replace the scaffold with the arch plate and the readout roughed in; render `02_mid_cruise` in the cockpit composite; put it beside `Gt7HoodPro`'s hood render and `ref_01`; post `DIRECTION CHECK Gt7CockpitPro`.
- Done when: the decision and findings are in HANDOVER.md and the post is made.
- Done: no

### 6. Build the dash (step 6)
The arch tick run (n = round(N × rpm ÷ max_rpm), dark below 1,000 rpm max); alert and strobe on the exact threshold frames with 120 rpm hysteresis; the suggestion tile (gear + 1 at the shift point, none for an EV or above gear 10); speed with ghost digits and the divider; `R` in `warning`, `N` at full ink; steering dot; brake and throttle bars with the MODEL lock and spin tops after check C; pedals and the G puck with its 500 ms trail; the shy lap line with acceleration timers in free roam; the replacements of RESEARCH.md §5 that the board keeps (kerb half-moons, grip lamps, horizon, power and torque); logo zone, custom name, OSD carousel entry. The gear, speed and strip keep their size and order across RB view changes.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no

### 7. Test the maths (step 7)
The values of AGENTS.md "Done means", asserted without a GPU.
- Done when: `cargo test -p fh6-clusters gt7_cockpit_pro` passes with them.
- Done: no

### 8. Verify (step 7)
`preview-export` under 0.5 ms GPU p99 (est. 0.12 ms); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated; live bench with a scaffold baseline and `parked`; cockpit ↔ hood switches with no leak or re-upload (DGM12); glance, flash, strobe onset, static and cvd; the sibling sheet beside `Gt7HoodPro`.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 9. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/Gt7CockpitPro/index.html`; HANDOVER.md with departures D1 to D6 and the brief's out-of-date parts; the closing checklist; the six-lead panel and checker; merge by root AGENTS.md rule 16 and post `MERGED Gt7CockpitPro · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no
