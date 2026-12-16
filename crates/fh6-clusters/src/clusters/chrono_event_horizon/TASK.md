# ChronoEventHorizon: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` is the scaffold (`Scaffold::new`), so the dash is not done.
- Exists: `RESEARCH.md` (pre-research of 2026-11-28), `spec.md`, `README.md`, the pre-build kit (`accretion_shear_filaments`), four scaffold goldens, an empty recipe.
- Does not exist: reference photos on D:, a Penpot board, bespoke assets, `HANDOVER.md`.
- No thread, branch or pull request.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`. Its "Seen across the concept dashes" section still applies as a pattern to avoid (AGENTS.md).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research (step 1)
Fetch the 12 references of RESEARCH.md §2 to `D:\FH6\dashes\chrono_event_horizon\references\`; read the James et al. §4 figures and confirm that a/M = 0.6 barely changes the silhouette at this inclination; check the redshift form against Luminet 1979, the ISCO efficiency 0.0572, the Page-Thorne flux profile and D = 16.8 Mpc against primary sources; cite a review before using any ringdown constant; record the five-golden notes and the `GeodesicWell` sibling check.
- Done when: every "unconfirmed" in RESEARCH.md is settled or carried with a reason.
- Done: yes (2026-12-09, orch-sci-fi: RESEARCH.md section 11)

### 2. Run the reuse gate (step 1b)
KPR1 to KPR5 in RESEARCH.md: the kit texture, the D: `prebuild-worktree` maps (lensing LUT, Keplerian shear flow, black chrome ring swatch) and whether they match the LIBRARY GAP lines, the kit and `common/` parts of SKILLS.md.
- Done when: the KPR answers are in RESEARCH.md and each D: map is accepted or rejected with a reason.
- Done: yes (2026-12-09, orch-sci-fi: KPR answers in RESEARCH.md 11.5; texture and LUT rejected, flow map kept as reference)

### 3. Draw the Penpot board (step 2)
Page `07 · ChronoEventHorizon`: settle RESEARCH.md §9 items 1 to 5 (78° at 1100 × 220 or 80° at 1100 × 190; the broad arch plus the n = 1 ring; the hole's centre or the arch cap so the strip stays inside the 320 px above the anchor; the lensing pass height; the gear against the near-side band), the four states, m = 0.8 / 1.0 / 1.15, the Einstein-ring closure, the plunge, the funnel at rank 4.
- Done when: the page exists with four states and both signature moments, and its IDs are in README.md.
- Done: yes (2026-12-09, orch-sci-fi: round 6 page 07 · ChronoEventHorizon r6; board drawn, IDs in README.md, exports on D:; orch-reviewers review pending)

### 4. ComfyUI and Blender assets (steps 3 and 4)
Vet `accretion_shear_filaments` at 1:1 (KPR8); add its Keplerian flow map or advect per annulus in code; make the bespoke Blender asset the board calls for. Nothing baked draws the figure.
- Done when: each asset is in `assets/clusters/chrono_event_horizon/` with an ASSETS.md row and its master on D:. (2026-12-16: no runtime asset is needed. The grain is procedural (§12.7), and the Blender step is the lit-disk reference plate, masters on D:, waiting for stage 4 at Asset check and Lead · Design.) Stage 4 passed on 2026-12-16 (Asset check Check 1; Lead · Design with (a), applied and re-rendered, P5).
- Done: yes (2026-12-16: the plate is the code's reference; the dash draws the disk procedurally)

### 5. First build and direction check (step 5)
Replace the scaffold with the shadow, disk and arch roughed in; render `02_mid_cruise` in the cockpit composite; check the shadow at 0% scrim; post `DIRECTION CHECK ChronoEventHorizon`.
- Done when: the decision and findings are in HANDOVER.md and the post is made.
- Done: no

### 6. Build the dash (step 6)
α(b) and b(r, ψ) tables at load; mass scale m = 0.8 + 0.35 f on a critical spring; lit arc clockwise from 7 o'clock; Einstein-ring closure with hysteresis; intensity-only beaming with the side picked by `angular_velocity_y` (fallback `g_lat`) and a 400 ms crossfade; disk advection from `distance_traveled` (fallback ∫speed dt), frozen when parked; the funnel particle from felt G (labelled MODEL); photon ring 1 to 2 px with boost; the sector boot; logo zone, custom name, OSD carousel entry.
- Done when: `mod.rs` has no `Scaffold::new`, and update and draw allocate nothing after warm-up.
- Done: no

### 7. Test the maths (step 7)
The values of AGENTS.md "Done means", asserted without a GPU.
- Done when: `cargo test -p fh6-clusters chrono_event_horizon` passes with them.
- Done: no

### 8. Verify (step 7)
`preview-export` under 0.5 ms GPU p99 (the brief estimates 0.15 ms for the lensing pass); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated; live bench with a scaffold baseline and `parked`; visual-review glance, flash, motion, stretch, cvd, static and the sibling sheet.
- Done when: every number is in HANDOVER.md with its output.
- Done: no

### 9. Product page, handover, closing review and panel (steps 8 to 10)
`mockups/ChronoEventHorizon/index.html`; HANDOVER.md with the departures of RESEARCH.md §9; the closing checklist; the six-lead panel and checker; merge by root AGENTS.md rule 16 and post `MERGED ChronoEventHorizon · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
