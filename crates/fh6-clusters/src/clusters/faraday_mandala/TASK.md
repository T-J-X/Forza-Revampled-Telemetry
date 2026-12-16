# FaradayMandala: task

Rule: from 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: the scaffold `mod.rs`, [spec.md](spec.md), [README.md](README.md), the computed prebuild kit and the scaffold's four goldens; no `RESEARCH.md`. Status ◐.
- On the branch `claude/project-thread-hqrmcu` (draft PR #25, pushed head `cc2c1e05`): `RESEARCH.md`, `physics.rs`, `hardware.rs`, `tests.rs`, the built dash at v7, the Blender hardware plates, the Penpot board IDs in `README.md` and a `HANDOVER.md` draft through v7.
- The direction check is not finished: the cold reviewer ran on v5, its fixes are in v7, but the six-lead panel at the check has not run and `DIRECTION CHECK FaradayMandala` is not posted. No goldens for the built dash; nothing merged. The recipe has an uncommitted edit in the dash worktree.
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
- Done: no

### 2. Gear and speed as instruments
The audit found gear and speed unstyled text either side of the dish, and the shared concept-dash skeleton. Design them on the board as parts of the rig (the dish's hardware, the lamp band), from the research's own ideas, then code.
- Done when: the board shows the change first, and a `visual-review sheet` beside `KineticLiquidMetal`, `VernierLoupe`, `VisionPetals` and `CymaticResonanceField` reads as this dash alone at thumbnail size.
- Done: no

### 3. Direction-check panel and post
Run the six-lead panel (design director with the 3C hat) and the checker on the current build, decide go, go with changes or no-go, write it into the handover, and post `DIRECTION CHECK FaradayMandala`.
- Done when: the handover's direction check holds the panel's answers, the checker's confirmations and the decision.
- Done: no

### 4. Cold-reviewer items still open
Recognition was "don't know" (V13 no); the lip read as a plain drawn ring at composite scale (checked with the technical artist's seat, not yet recorded); the response label is small (kept by design as rank 5). Record each with its outcome.
- Done when: each item has a line in the handover.
- Done: no

### 5. Maths across cars
Assert in `tests.rs` the maths row's wavelengths (with the 800 rpm correction), the 90°, 60° and 30° symmetry turns, the cell cap at 36 px, the onset at throttle 0.05 with its 2% guard, and the cylinder fallback; run the pre-flight cases for 4-cylinder, V8, V12, EV and rotary (`DGM11`).
- Done when: `cargo test -p fh6-clusters faraday_mandala` passes with those tests named.
- Done: no

### 6. Assets vetted and complete
Vet the opal frost and the hardware plates at 1:1 (`KPR8`) and in a 3× macro (`AHP12`); decide on the brief's brushed rim finish; commit the recipe edit; masters to `D:\FH6\dashes\faraday_mandala\masters\`.
- Done when: the branch's `ASSETS.md` holds a 1:1 vetting line per asset and the recipe is committed.
- Done: no

### 7. Verify
Render on the RTX card under `gpu.lock`; `glance`, `flash --frames 30-41`, `motion`, `static`, `stretch`; goldens on lavapipe in WSL, checked twice; live bench against a scaffold dash and parked and dimmed; `dash_gates`.
- Done when: GPU p99 under 0.5 ms active and dimmed, only the lamps flash, idle still, static parts at or under 0.20, goldens byte-identical twice, the dash adds at most 0.3 ms CPU p50.
- Done: no

### 8. Product page and handover
`mockups/FaradayMandala/index.html`; the handover from the template with the before and after pair, perf, assets, masters, the departures (RESEARCH.md §6, the board's Ø406 dish and flanking gear, the Saira gear) and "my calls".
- Done when: `HANDOVER.md` has every section of the template's "Dash threads" part.
- Done: no

### 9. Closing review and panel
Walk the closing checklist line by line, run the review skills once each, then the six-lead panel and the checker; write `## Review panel`; post `REVIEW PANEL FaradayMandala`.
- Done when: `cargo test -p fh6-clusters --test review_panel_gate` passes.
- Done: no

### 10. Merge by rule 16
Merge `origin/main`, run the dash's tests, its goldens twice, `dash_gates` and the workspace gate, post `READY FOR MERGE`, fast-forward `main`, post `MERGED FaradayMandala · <sha>`, then rule 17 for PR #25.
- Done when: the Done rule holds on `origin/main` (this folder has `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`).
- Done: no

### 11. Board exports to the FH6 drive
Export the four state boards and the notes board to `D:\FH6\dashes\faraday_mandala\boards\`.
- Done when: the folder holds a PNG per board named in the branch's `README.md`.
- Done: no
