# FibreOpticCorona: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28; step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0 and a new section 4.8; on PR 93 until it merges).
- Board: Penpot page `07 · FibreOpticCorona`, round 2, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); review parked under the pace rule. Assets: none, no pre-build kit; the recipe is an empty stub.
- Goldens: four scaffold goldens, which the real dash replaces.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). View the lamp photos of entries 1 and 3 to 6 and confirm what each listing says; tie the fibre equations to Hecht and Senior (DGM10); read the SCHOTT faceplate page and patents US 6,487,351 and US 3,536,908. Add the five-golden notes (the `LiquidGlass` goldens first) and confirm the sibling check against `LumenEtch`.
- Done when: `RESEARCH.md` has the confirmed benchmark, textbook ties, golden notes and sibling check with sources.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\fibre_optic_corona\references\`; 31 corrections; 29 photos; the sibling table in section 0

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: `OpticalGlass`, the `liquid_glass` studio plate, `chrome_matcap` and `chrome_fresnel`, `VirtualLight`, `ShiftLights`, `TabularSpeed`, the blue-noise tile. Ask the coordinator for the two kit-code gaps: a fibre-optic section in `optics.md` with `optics.rs` functions and tests, and the fibre materials in `Dispersion`.
- Done when: the inventory is recorded and the kit request is sent.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0 (KPR1–5 yes); the kit request (a swept tube `geom::tube` in the hero library) is not yet sent)

### 3. Step 2: Penpot board
Page `07 · FibreOpticCorona` (drawn ahead on 2026-12-01; skeleton changed by RESEARCH.md section 0, "the slit lamp": the catalog's 210° arc round the gear was the skeleton four Liquid Glass dashes shared). A chrome collar low at X 1920 (r 64 at (0, +172)) feeds 96 PMMA fibres that fan left and right into a straight sapphire tip bar (1360 × 24 at y −52..−28, tip pitch 14), lit centre-out by rpm; the gear (cap 160) on a flat sapphire disc at (0, −166); speed at (−400, −166) (cells on a 100 px pitch); the 15-pod strip at the crown; the 37-cell faceplate as the collar's face. Four states and motion notes for the upshift wave along the bar, the limiter tips and the faceplate spread. Decide RESEARCH.md §9 (PMMA confirmed in section 0). Zone table in `mod.rs`; IDs in `README.md`; exports to `D:\FH6\dashes\fibre_optic_corona\boards\`.
- Done when: the board fits the 1440×560 envelope, keeps tip spacing at least 14 px, passes AHP11 and the board checks of `driver-glance-and-motion-audit`, and its IDs are in `README.md`.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 2; exports in `D:\FH6\dashes\fibre_optic_corona\boards\`. Left for the thread: the zone table in `mod.rs` (code step); the board fits the envelope with a 14 px tip pitch, but the driver-glance-and-motion-audit board checks wait for its review)

### 4. Step 3: ComfyUI faceplate texture
Build the 4096² seamless fused-faceplate micro texture (hexagonal multifibre blocks, chicken-wire boundaries, about 6% black absorber fibres) on the cloud lane; raw-material prompt; vet at 1:1; compute it instead if SDXL draws the hexagons badly.
- Done when: master in `D:\FH6\dashes\fibre_optic_corona\masters\`, runtime file and `ASSETS.md` row.
- Done: no

### 5. Step 4: Blender fan reference render
Render the 3840×1600 Cycles reference of the fan through the hero library and use it to set the side-glow level, the bead glow and the bend glints; compute the 256×1 tip far-field table in the same recipe.
- Done when: both exist with `ASSETS.md` rows, and the recipe rebuilds them.
- Done: no

### 6. Step 5: first build and direction check
Replace the scaffold with the baked fibre texture, the sapphire disc as `OpticalGlass` over the gear, the pods and the faceplate roughed in. Render, post the first-build update, run the DC review once and post `DIRECTION CHECK FibreOpticCorona`. Real versus render against the lamp photos.
- Done when: the decision and findings are in `HANDOVER.md` and the post is made.
- Done: no

### 7. Step 6: build
Lit-fibre count N = round(96 × f) with hysteresis, on or off, never half lit; launch flux from throttle (60% to 100%) with side glow Φ(s) = Φ₀ e^(−αs) labelled `MODEL`; the equal-arrival packet s_i = L_i·e(t/T), T 120 ms, out on upshift and in on downshift, with the modal-smear tail; tips ease to the shift colour over 120 ms at the limiter; faceplate cell from felt G (0.5 g per ring, clamped at ring 3, hysteresis), neighbours at 30%, spread from combined slip above 1 (β fallback); faceplate rim caution from brake with a weight change; the 200 ms warming-bulb show. No allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and no unfinished stubs, and the signature moments show in the sequence.
- Done: no

### 8. Step 7: verify
Unit tests for every value of RESEARCH.md §4.7; renders under 0.5 ms GPU (brief: about 0.16 ms); parked and dimmed cost; rev extremes (diesel 40 rpm per fibre needs the hysteresis band); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated (throttle, g_lat, g_long, brake, combined slip); clippy and rustfmt; live bench against a scaffold baseline.
- Done when: each command's real output is in `HANDOVER.md`.
- Done: no

### 9. Step 8 and 9: product page and handover
Generate `mockups/FibreOpticCorona/index.html`; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and every departure (stylised packet, side glow, index pair, semi-axes).
- Done when: `HANDOVER.md` has every template section.
- Done: no

### 10. Step 10: closing review, panel and merge
Walk the closing checklist, run the review skills once, the six-lead panel and the checker; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post `MERGED FibreOpticCorona · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
