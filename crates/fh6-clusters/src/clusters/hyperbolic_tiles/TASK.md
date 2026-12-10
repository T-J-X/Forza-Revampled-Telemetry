# HyperbolicTiles: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (Circle Limit IV benchmark, per-gear tiling table, slide maths, corrections, two LIBRARY GAP lines).
- Board: none. Assets: the pre-build kit only (`disc_rim_ring_400` sprites, `etched_glass_grain` master); the recipe is an empty stub.
- Goldens: four scaffold goldens, which the real dash replaces.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Check on Dunham's fig. 2 where Circle Limit IV is centred (B6); open the Circle Limit II and III records; read Coxeter's papers directly if reachable; settle the slide direction against the `Signals` sign of g_lat. Add the five-golden notes, the DGM15 pre-flight charts (edge counts per gear under the 3.2 cut and the 6 px cut, rim shimmer, GPU budget) and confirm the sibling check (`FaradayMandala`, `KaleidoscopeMirror`).
- Done when: `RESEARCH.md` has the confirmed benchmark, charts, golden notes and sibling check with sources.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" re-runs the tiling maths and the five-golden notes, with sources)

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: `disc_rim_ring_400`, `etched_glass_grain`, `Shape::Arc` and `Shape::Line`, `ShiftLights`, `tach` arc, `TabularSpeed`, `HeroGear`, `label`. Send the two LIBRARY GAP lines to the coordinator.
- Done when: the inventory is recorded.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)

### 3. Step 2: Penpot board
Create `07 · HyperbolicTiles`: two Ø400 discs at (±430, −20) (Poincaré left, Klein right), the gear (Exo 2 800, cap 170) at (0, −70), ten lamps at y −296 (760×28), speed (Exo 2 300, cap 96) at (0, +110), mirrored 270° rim arcs with numerals on the left disc, a model label under each disc; both discs at rest, 0.5 g, 1 g and the 1.8 limit in fourth gear ({6,4}); four states. Decide RESEARCH.md §9: cut radius (3.2 or the 6 px cut per gear), shared tiles with Poincaré-size alpha, slide direction, colouring and re-centring, hypercycle bow and figure-ground fills, EV tiling. Zone table in `mod.rs`; IDs in `README.md`; exports to `D:\FH6\dashes\hyperbolic_tiles\boards\`.
- Done when: the board fits the 1440×560 envelope, passes AHP11 and the board checks of `driver-glance-and-motion-audit`, and its IDs are in `README.md`.
- Done: no

### 4. Step 3: ComfyUI etched-glass macro
Build the 4096² seamless etched or acid-frosted glass macro with faint concentric lathe marks on the cloud lane; raw-material prompt; vet at 1:1 (KPR8, KPR9); use it as a labelled sparkle map at no more than 4% modulation.
- Done when: master in `D:\FH6\dashes\hyperbolic_tiles\masters\`, runtime file and `ASSETS.md` row.
- Done: no

### 5. Step 4: Blender rims and lamps
Use the kit's `disc_rim_ring_400` at full strength (mirrored for the right disc) and render the ten 28 px clear neutral lamp lenses (off and on, three light keys) through the hero library; downsize `etched_glass_grain` in the recipe.
- Done when: the lamp sprites exist with `ASSETS.md` rows and the recipe rebuilds them.
- Done: no

### 6. Step 5: first build and direction check
Replace the scaffold with both discs (rims, grain, the tiling for each gear) and the readouts roughed in. Render, post the first-build update, run the DC review once and post `DIRECTION CHECK HyperbolicTiles`. Ask whether two discs read as two dials.
- Done when: the decision and findings are in `HANDOVER.md` and the post is made.
- Done: no

### 7. Step 6: build
Tilings {gear + 2, q} computed once at load out to 3.2 + R_h with a stored orientation-preserving matrix per tile; each frame re-centre on the tile nearest the moved middle, then apply T(a) built fresh from the present felt force with the C¹ ease; arcs on the left, chords on the right; edges tapered and faded by on-screen length; both discs fade over 2.8 to 3.2; edge brightness 12% to 30% of the gear from throttle; the gear change over 150 ms; slew limit on t and a spring on landing. No allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and no unfinished stubs, and the slide, the tiling change and the limiter show in the sequence.
- Done: no

### 8. Step 7: verify
Unit tests for every value in AGENTS.md "Done means"; renders under 0.5 ms GPU; parked and dimmed cost; EVs (one gear, {3,7}) and rev extremes; goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated (throttle, g_lat, g_long, idle rpm); clippy and rustfmt; live bench against a scaffold baseline.
- Done when: each command's real output is in `HANDOVER.md`.
- Done: no

### 9. Step 8 and 9: product page and handover
Generate `mockups/HyperbolicTiles/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and every departure (edge counts, ease, cut radius, slide direction).
- Done when: `HANDOVER.md` has every template section.
- Done: no

### 10. Step 10: closing review, panel and merge
Walk the closing checklist, run the review skills once, the six-lead panel and the checker; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post `MERGED HyperbolicTiles · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
