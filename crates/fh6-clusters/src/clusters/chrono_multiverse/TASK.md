# ChronoMultiverse: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28), `spec.md`, `README.md`, eight scaffold goldens (cockpit and hood), an empty recipe, ferrofluid matcap and Fresnel masters on D: from a pre-build worktree (not on `main`).
- Does not exist: reference photos on D:, a Penpot board, bespoke assets, `assets/clusters/chrono_multiverse/`, `HANDOVER.md`.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. Its "Seen across the concept dashes" section, and its findings on the siblings `FaradayMandala` and `KineticLiquidMetal`, apply as patterns to avoid (AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## State on 2026-12-16

- Current step: board r6 at R0 with Lead · Design (request 20261216-0947). Next: on PASS, Blender crown look-dev broadened to match the board (wider spikes, denser lattice), then ComfyUI/Blender plates for the rail with pole caps, then Asset check. On HOLD: back to the board.
- Blockers: none. Penpot 1x exports of 4K boards time out; export 1520x640 crop boards instead.

## What is left, in order

### 1. Check and extend the research (step 1)
Re-read Gollwitzer et al. NJP 2009 (the 0.2 mT hysteresis); read Figs 2 to 4 of the EPJ paper for the fluid's optical constants; confirm the EMG 901 amplitude unit; check the ferrogel review PDF for the lost exponent; view the 1, 7 and 17-spike photos; settle the sign of `acceleration_y` and the tyre temperature unit; fetch the 15 references to `D:\FH6\dashes\chrono_multiverse\references\`; write the DGM15 pre-flight charts; record the five-golden notes and the sibling check against `FaradayMandala` and `KineticLiquidMetal`.
- Done when: every open point of RESEARCH.md §9 item 10 is settled, and the pre-flight charts are in RESEARCH.md.
- Done: no

### 2. Run the reuse gate (step 1b)
KPR1 to KPR5 in RESEARCH.md: the shared liquid-metal studio and env band, `polished_steel_matcap`, blue noise, Exo 2, the D: ferrofluid matcap and Fresnel masters (accept them only if they used the constants step 1 finds), and why the Phase 6 ferrofluid assets are rejected.
- Done when: the KPR answers are in RESEARCH.md.
- Done: no

### 3. Draw the Penpot board (step 2)
Page `07 · ChronoMultiverse`, cockpit and hood: the crown arc (cockpit 1300 px, rise 50, apex y −200; hood 1600 px, rise 24) with two staggered ranks side-on, the pole-piece gear (Exo 2 800, cap 200; hood cap 150) at (0, −20), speed at (+290, −10), twelve 30 px pole caps at y −292, four ferro-drops in a car footprint; answers to RESEARCH.md §9 items 1 to 9; the four states per view; the collapse wave and the ferrosoliton crown.
- Done when: the page exists with four states per view and both signature moments, and its IDs are in README.md.
- Done: no

### 4. ComfyUI and Blender assets (steps 3 and 4)
One bespoke ComfyUI asset and one bespoke Blender asset that dress the surface (the dark studio with two softbox highlights that move with the G-light, its plate, and any pole-piece or coil hardware the board shows); the computed ferrofluid matcap and Fresnel table. Nothing baked draws a spike.
- Done when: each asset is in `assets/clusters/chrono_multiverse/` with an ASSETS.md row and its master on D:.
- Done: no

### 5. First build and direction check (step 5)
Replace the scaffold with the pool and spikes roughed in; render `02_mid_cruise` in the cockpit composite and the hood render; run the blind glance read on the apex angle; post `DIRECTION CHECK ChronoMultiverse`.
- Done when: the decision and findings are in HANDOVER.md and the post is made.
- Done: no

### 6. Build the dash (step 6)
The front from the exact rpm fraction; field ε from throttle (and boost) through `snap` with a 2% deadband; spike height from A_H(ε) with the fold and the onset jump; the pool tilt with spikes along the field; g_eff clamped to 0.5 to 2 g; the collapse wave on the upper branch (and the clutch interruption once `clutch` passes check C); the fringe migration over `fast`; the ferrosoliton crown; ferro-drop spike counts from combined slip (fallback β) with rim steps from tyre temperature; every cone with a 1 px rim at alpha ≥ 60 and an ink-filled gear; the MODEL field readout if the board keeps it; logo zone, custom name, OSD carousel entry; both views.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no

### 7. Test the maths (step 7)
The values of AGENTS.md "Done means", asserted without a GPU.
- Done when: `cargo test -p fh6-clusters chrono_multiverse` passes with them.
- Done: no

### 8. Verify (step 7)
`preview-export` under 0.5 ms GPU p99 in both views (est. 0.04 ms for the spikes); goldens for both views on WSL lavapipe twice; `dash_gates` with the matrix row updated; live bench with a scaffold baseline and `parked`; extreme car specs (DGM11) and view switches (DGM12); motion, flash, stretch, static, tiles and the blind read; the sibling sheet; the colour budget measured outside the figure.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 9. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/ChronoMultiverse/index.html`; HANDOVER.md with the departures of RESEARCH.md §9; the closing checklist; the six-lead panel and checker; merge by root AGENTS.md rule 16 and post `MERGED ChronoMultiverse · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
