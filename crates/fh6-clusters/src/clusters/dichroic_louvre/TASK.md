# DichroicLouvre: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on main: ☐ not started. [mod.rs](mod.rs) is the shared scaffold; no thread, branch or pull request exists.
- Research: [RESEARCH.md](RESEARCH.md) pre-research of 2026-11-28. The kit gained the multilayer stack it asked for on 2026-11-28 (`f20d1e56`, optics.md §9).
- Assets: no pre-build kit (procedural only by its brief), no bespoke asset, no masters.
- Board: none. Goldens: four of the scaffold frame.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Search the web first. Confirm B1 to B5 on the Sundberg photographs; look for Carpenter's dichroic louvre window and night photos of the Light Field as a second benchmark; re-read the Dielectric mirror angle formula on its page; re-run the stack numbers with the kit's `optics::multilayer` and replace RESEARCH.md §4.3's third-order band (510.5 to 596.0 nm) with optics.md's main band (519.2 to 584.7 nm); add the sibling check against `ShibuyaChromaticPrisma` and `KineticLiquidMetal`; save the fetched photos to `D:\FH6\dashes\dichroic_louvre\research\`.
- Done when: RESEARCH.md holds the confirmed benchmark features, the corrected band and the sibling check, each with its source.
- Done: no

### 2. Benchmark and reuse gate (step 1b and DESIGN_BAR §1)
Inspect the five shipped goldens at 1:1, with `LiquidGlass` as the family's finish; run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 over `fh6_kit::optics`, `OpticalGlass`, the `liquid_glass` studio map and `common/`; write the inventory into RESEARCH.md.
- Done when: RESEARCH.md has the five-golden notes and the KPR1 to KPR5 inventory.
- Done: no

### 3. Penpot board (step 2)
Create `07 · DichroicLouvre` and draw on the 3840 × 2160 board: the arch of 28 fins (18 × 96 px, equal arc spacing of about 49.4 px) with the end-fin overlap resolved (RESEARCH.md §9 item 1); the gear on its dimming pad at the arch's centre; speed left of the gear with ghost 8s; the 760 × 40 strip of 15 pods above the apex; four tyre fins in a car footprint under the gear and speed; Titillium labels. Show idle (28 hairlines), cruise, the pull, the shift state (the complement flip or the brief's step, one chosen), drift with the glint moved, the four review states and motion notes for the falling-rpm wave. Decide the stack order, backlighting, glint and throttle mapping of §9. Check AHP11 and the gear's 7:1 with every fin face-on. Write the zone table into `mod.rs` and the IDs into README.md.
- Done when: the page exists with the states and the signature moment, IDs are in README.md, and exports are in `D:\FH6\dashes\dichroic_louvre\boards\`.
- Done: no

### 4. ComfyUI asset (step 3)
Decide with the reuse gate whether the pilot's studio panorama serves; if not, make this dash's own panorama for the studio's cyclorama on the cloud lane (raw-material prompt, KPR9) and vet it at 1:1 (KPR8). No texture goes inside the glass.
- Done when: one bespoke ComfyUI asset used by the dash is in `assets/clusters/dichroic_louvre/` with its ledger row and master on D:.
- Done: no

### 5. Blender asset (step 4)
Render the studio map the fins glint in (key strip placed where the 22° to 45° fins mirror it) through the hero library; add the uncoated fin turntable sheet only if the board finds the edge-on rim too thin to read as glass.
- Done when: one bespoke Blender asset used by the dash is in `assets/clusters/dichroic_louvre/` with its ledger row and master on D:.
- Done: no

### 6. First build and direction check (step 5)
Replace the scaffold with a first build: the backlit fins through the stack LUT, the glass in one layer after the lights, the live data roughed in. Render `02_mid_cruise`, post the first-build update, run the DC checklist with the `cold-reviewer` and the DC lines of the audit skills, compare with the benchmark photos and the Liquid Glass sibling sheet, and post `DIRECTION CHECK DichroicLouvre`.
- Done when: the decision and every finding are in the handover draft and posted.
- Done: no

### 7. Build the dash (step 6)
Implement the LUT bake at load (λ0 fitted to the palette's primary, both sides, 256 entries over cos θ), fin angles θ_i on the `ribbon` spring with feed-forward and a band of two steps, projected width w|cos θ| + t|sin θ|, the arch state with hysteresis (enter at the shift rpm, leave 2% of max rpm lower, hold 200 ms; a 150 ms ramp when the shift colour is within 15° of red), the strip, the glint from the G-driven light, the tyre fins (yaw from slip angle, thermal step, slip-ratio rim, brake caution rim; each decoded field noted for check C), the dimming pad; no allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and the unit tests of RESEARCH.md §4.7 (with the corrected band) pass without a GPU.
- Done: no

### 8. Verify (step 7)
Run preview-export, the goldens on WSL lavapipe twice without a rewrite, `dash_gates` (update the matrix row), clippy and fmt on the dash's files, the flash audit (only the strip flashes), the parked and active GPU cost under 0.5 ms, the live bench against a scaffold baseline; compare renders with the board.
- Done when: every command's real output is in the handover and all pass.
- Done: no

### 9. Product page and handover (steps 8 and 9)
Generate `mockups/DichroicLouvre/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and the departures (third-order stack, backlit fins, glint in place of the brief's sheen, the end-fin fix, the chosen shift state).
- Done when: HANDOVER.md exists with every section of the template.
- Done: no

### 10. Closing review, panel and merge (step 10)
Walk the closing checklist; run the four quality-bar skills, design critique, accessibility review and `rust-review`; run the six-lead panel and the checker on the final build; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post the `MERGED DichroicLouvre` line with the `origin/main` head in the dash thread and the chain thread.
- Done when: the Done rule holds on `origin/main` and HISTORY.md records the merge.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
