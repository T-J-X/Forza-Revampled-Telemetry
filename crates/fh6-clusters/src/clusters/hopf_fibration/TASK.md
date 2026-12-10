# HopfFibration: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (benchmark, every maths value confirmed, drawing and zoom findings, three LIBRARY GAP lines).
- Board: none. Assets: none of its own; PREBUILD.md points it at the `liquid_glass` studio plate. The recipe is an empty stub.
- Goldens: four scaffold goldens, which the real dash replaces.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Confirm the benchmark's look on the image (tubes, colour by base point, base-sphere inset, the central line); read the leads marked "not opened"; add the five-golden notes, the DGM15 pre-flight charts (θ range per car is the same fraction, so chart the tilt cap against G across rev ranges, the far-strand aliasing on WOLED, the cost of 384 instances per pass) and confirm the sibling check.
- Done when: `RESEARCH.md` has the confirmed benchmark, charts, golden notes and sibling check with sources.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)

### 2. Step 1b: reuse gate
Run KPR1 to KPR5 and record it: the `liquid_glass` studio plate, `ShiftLights`, `tach` arc, `TabularSpeed`, `HeroGear`, `gball` for the base sphere, the 28 px lamp lenses of `hakosuka_s20` or the `shift_led_32` caps. Send the LIBRARY GAP lines to the coordinator.
- Done when: the inventory is in `RESEARCH.md`.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)

### 3. Step 2: Penpot board
Create `07 · HopfFibration` with the torus thin (idle), fat (shift point) and leaning (1 g), the four states, the fixed rim ellipse with numerals just outside the 720×330 box, lamps at y −300 (760×28), gear at (0, −180) cap 150, speed at (+260, −180), the felt-force number at (−260, −180). Decide RESEARCH.md §9: zoom policy (recommended: scale from θ only, 30% headroom for the swell), ring hue by φ, the base-sphere inset, the faint unit-circle hairline. Zone table in `mod.rs`; IDs in `README.md`; exports to `D:\FH6\dashes\hopf_fibration\boards\`.
- Done when: the board shows the four states and the three torus shapes, passes AHP11 and the board checks of `driver-glance-and-motion-audit`, and its IDs are in `README.md`.
- Done: no

### 4. Step 3: ComfyUI dim studio band
Build the 4096×1024 seamless low-contrast softbox and floor band at no more than 3% luminance on the cloud lane; raw-material prompt only; vet at 1:1.
- Done when: master in `D:\FH6\dashes\hopf_fibration\masters\`, runtime file in `assets/clusters/hopf_fibration/` with an `ASSETS.md` row.
- Done: no

### 5. Step 4: Blender tube cross-section
Render the 256×64 glossy tube cross-section lookup (rest key and two G-swing keys) through the hero library; compute the near-side glow sprite in the same recipe.
- Done when: both exist with `ASSETS.md` rows and the recipe rebuilds them; the kit can map the lookup across a stroke, or the matcap fallback is in place.
- Done: no

### 6. Step 5: first build and direction check
Replace the scaffold with the 16 rings drawn in 2-segment chunks, far to near, black edge then light, with the tube lookup and glow at full strength and the readouts roughed in. Render, post the first-build update, run the DC review once and post `DIRECTION CHECK HopfFibration`. The question the brief sets: does it look made, not plotted?
- Done when: the decision and findings are in `HANDOVER.md` and the post is made.
- Done: no

### 7. Step 6: build
θ = 40° + 70° × clamp((rpm − idle) ÷ (shift − idle)) on `ribbon`; τ = min(25° × |g|, cap(θ)) on `gBall`, toward ψ_f − 90°; the 22.5° slide on `snap` with the lift that fixes the projection point (forward on upshift, back on downshift and R, none on N); the zoom from the torus outline; rings at most 35% of the gear; the far-pole fibre (the straight line through infinity) is never drawn. No allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and no unfinished stubs, and the lean, the swell and the slide show in the sequence.
- Done: no

### 8. Step 7: verify
Unit tests for every value in AGENTS.md "Done means"; renders under 0.5 ms GPU; parked and dimmed cost; rev-range extremes (diesel, 12,000+ rpm, EV with no slide); goldens on WSL lavapipe passing twice; `dash_gates` with the matrix row updated (it will read throttle and acceleration); clippy and rustfmt; live bench against a scaffold baseline.
- Done when: each command's real output is in `HANDOVER.md`.
- Done: no

### 9. Step 8 and 9: product page and handover
Generate `mockups/HopfFibration/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and the departures (true stereographic projection, OLED black, stroke tubes, zoom policy).
- Done when: `HANDOVER.md` has every template section.
- Done: no

### 10. Step 10: closing review, panel and merge
Walk the closing checklist, run the review skills once, the six-lead panel and the checker; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post `MERGED HopfFibration · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
