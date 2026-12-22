# ChronoMultiverse: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22, 11:35 UTC

- Status on `main`: ☐ not started (`mod.rs` is the scaffold). The work is on `claude/dash-chrono-multiverse-ef8f46`, draft PR 190.
- Board r6.1 (Penpot page `07 · ChronoMultiverse`) passed R0 for the cockpit and the hood on 2026-12-22 09:10 UTC. The compact layout (1200 x 540, small instrument openings) gets its own board and R0 later.
- The recipe `tools/asset-forge/src/recipes/chrono_multiverse` is written: the room (ComfyUI), the crown's look-dev and the still parts in one scene per view (Blender). **No ComfyUI or Blender job has run yet.**
- Rulings that change the spec: one glowing seam in the rail instead of pole caps; at the limiter only the tall spike's tip flashes (`on_limiter`); the spike, the seam at 60% and the gear's rim read `limiter_held` (PR 183). The Blender crown is black first: about 20% of the liquid brighter than 0.10.
- Stopped at 11:35 UTC for the usage reset (13:00 UTC). No lock, seat or queue place is held.

### Next step

1. Push a commit without `[skip ci]` so that GitHub compiles the recipe, and fix what is red. The first compile (`978faf47`) stopped at one missing import in `studio.rs`. It is fixed, but nothing after that point (types, the tests, clippy) has been checked yet.
2. Queue the release build again (build lane; `build_crown.cmd`), then the four room candidates (`CHRONO_ROOM`; two prompts, two seeds), the crown looks and the metal looks (`CHRONO_METAL`) on the local card, one job at a time.
3. Metal light, found on the CPU with `studio.js` before any render: the parts mirror the sides of the studio, not what is overhead, so `Look::default()` in `hardware.rs` still lights them wrongly. `m1.json` reads as round copper wire and turned steel. Still wrong in it: the coil is only 29% lit, the gear magnet's face ends in a straight vertical edge, and its p95 is 0.23 (cap 0.20). Fix these, then write the light into `Look::default()`.
4. P4 post with a 1:1 crop and the FG1 sheet, Asset check row (with FG1 to FG12, and the room's 1024 px base beside its master for A12), then Lead · Design's stage 4.
5. One row in `mail\coordinator.md` for the kit hook: the texture's size, its GPU time at 4K and the values passed each frame. No kit code before the coordinator answers.
6. Correct the r6.1 R0 request once `visual-review stretch` on `r6_1_04_shift.png` has run; run the blind read; bring AGENTS.md, SKILLS.md, spec.md, README.md and HISTORY.md up to the board.

The CPU light tests are in `D:\FH6\dashes\chrono_multiverse\renders\2026-12-22_metal-light-test\src\`: `still/studio.js` with `m1.json` (metal), `crown/trace4.js`, `room.js` and `l6.json` (its first entry, N1, is the crown's chosen light).

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. Its "Seen across the concept dashes" section, and its findings on the siblings `FaradayMandala` and `KineticLiquidMetal`, apply as patterns to avoid (AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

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
Page `07 · ChronoMultiverse`: board r6.1, cockpit and hood in every rev stage. R0 PASS on 2026-12-22 (`D:\FH6\dashes\chrono_multiverse\boards\r6_1_review_orch-reviewers\FINDINGS.md`). The compact layout is still to come.
- Done when: the page exists with its states per view, R0 has passed, and its IDs are in README.md.
- Done: no (R0 passed; the IDs are not in README.md and the compact board is not drawn)

### 4. ComfyUI and Blender assets (steps 3 and 4)
The room the liquid mirrors (ComfyUI, one pass without a mask); the still parts as sprites per view and light key (Blender); the crown's look-dev as the reference for the live crown. Nothing baked draws a spike.
- Done when: each asset is in `assets/clusters/chrono_multiverse/` with an ASSETS.md row and its master on D:, and Asset check and Lead · Design have passed them.
- Done: no (recipe written, nothing rendered)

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
