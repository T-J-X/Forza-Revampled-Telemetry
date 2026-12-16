# AbyssalShearBloom: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (benchmark, maths checks, corrections, three LIBRARY GAP lines).
- Board: none. Assets: none, no pre-build kit; the recipe is an empty stub.
- Goldens: four scaffold goldens, which the real dash replaces.
- Thread, branch, pull request: none.

## State on 2026-12-16

- Board r2 drawn (Noctiluca tentacle + cell), P1 posted, R0 requested from Lead · Design (`reviewers\requests\20261216-0945_AbyssalShearBloom_board_r2_R0.md`). Penpot import queued (penpot lane).
- Current step: step 2, waiting on R0; any no goes back to the board.
- Next: ComfyUI plankton grain, Blender glass membrane/tentacle walls and pole photophore (local lane), Tools · Asset check, then code. Shared code needed at code time: a Fluid encoder hook and a velocity view (ask the coordinator).
- Step 3 below describes the old r1 layout (wings, lens, lozenges); r2 replaces it. The R0 request lists the departures.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Open R1 and R3 and confirm B1 to B5 on the images; open R5 to R9; find a source for the photophore anatomy (12×30 lozenge), the seawater viscosity and the single-flash rise time. Add the five-golden benchmark notes, the DGM15 pre-flight charts (jet scale across 4-cylinder, V8, V12 and EV rev ranges; emitter aliasing of the 160×48 and 224×20 grids; GPU budget against 0.3 ms), and a sibling check against `IsochromaticLoadPath`, `SuminagashiMarble`, `KineticLiquidMetal`, `FaradayMandala` and `AeroSmokeTunnel`. Send the LIBRARY GAP lines to the coordinator.
- Done when: `RESEARCH.md` carries the confirmed benchmark, the charts, the golden notes and the sibling check, each with its source.
- Done: no

### 2. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and record it in `RESEARCH.md`: `Fluid`, `OpticalGlass`, `ShiftLights`, `TabularSpeed`, `HeroGear`, the blue-noise tile, `still_water_sheen` or `wet_asphalt_ripple`. Ask the coordinator for the kit work: a velocity view on `Fluid` and the shear-emission source folded into `advect_dye`.
- Done when: the inventory is in `RESEARCH.md` and the kit request is sent.
- Done: no

### 3. Step 2: Penpot board
Create `07 · AbyssalShearBloom`. Draw the two 600×180 wake wings sweeping up and out from the gear lens at (0, −80), speed at (0, +95), 13 photophore lozenges at y −296, the 900×80 lagoon with four paddles, all inside the 1440×560 cockpit envelope; the four states, separate pieces, and motion notes for the slip vortex, the upshift splat burst and the limiter eddies. Decide the open board questions of RESEARCH.md §9 (p = 1 or 2, depletion, no-slip wall shear, default primary #00A0FF). Write the page and board IDs into `README.md`; the zone table at the top of `mod.rs`. Export to `D:\FH6\dashes\abyssal_shear_bloom\boards\`.
- Done when: the board shows four states, passes AHP11 and the board checks of `driver-glance-and-motion-audit`, and its IDs are in `README.md`.
- Done: no

### 4. Step 3: ComfyUI plankton sparkle grain
Build the 4096² seamless greyscale grain on the cloud lane, prompted as the raw material only (KPR9), vetted at 1:1 for tiling and seams (KPR8). It modulates the emission into sparks at no more than 3% luminance; it never draws the figure.
- Done when: the master is in `D:\FH6\dashes\abyssal_shear_bloom\masters\`, the runtime file in `assets/clusters/abyssal_shear_bloom/` with an `ASSETS.md` row (recipe, seed, licence, master name).
- Done: no

### 5. Step 4: Blender photophore lozenge
Render the 12×30 photophore (clear lens, silvered reflector cup, pigment collar), unlit and lit, at the rest key and the two G-swing keys, through the hero library in the recipe. Compute the 128² blue-noise threshold map in the same recipe.
- Done when: sprites and masters exist with `ASSETS.md` rows, and the recipe rebuilds them.
- Done: no

### 6. Step 5: first build and direction check
Replace the scaffold with a module that draws the photophores at full strength and runs both sims with the shear emission roughed in. Render with `preview-export --cluster AbyssalShearBloom`, post the first-build update, then run the DC review once and post `DIRECTION CHECK AbyssalShearBloom` with go, go with changes, or no-go. Check against R1: black water, one thin band of light, grain not gradient.
- Done when: the decision and every finding are in `HANDOVER.md` and the post is made.
- Done: no

### 7. Step 6: build
Finish the `Cluster`: jet tip drawn analytically from rpm on the `ribbon` spring; 4 to 6 splats per wing along the jet with throttle as speed U; upshift fan of 6 directional splats per wing at ±40°; paddles stirred by combined slip and slip angle; rumble splats rate-limited to 8 per second; puddle count to density steps; yaw-acceleration swirl in the lagoon; τ 0.10 s and about 5/s in the lagoon, τ 0.25 s and about 2/s in the wings; strain threshold above the fp16 noise; one clear pass on resume. No allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and no unfinished stubs, and the signature moments of AGENTS.md "Done means" show in the 60-frame sequence.
- Done: no

### 8. Step 7: verify
Unit tests for every value of RESEARCH.md §4.8 (no GPU), including the idle test (no emission after 3 s without forcing). Renders and GPU time under 0.5 ms; `bench-render` under the 0.3 ms flipbook trigger; parked and dimmed GPU cost (OOP9); extreme rev ranges (DGM11); goldens written on WSL lavapipe and passing twice; `dash_gates` with the matrix row updated to the fields the dash reads; clippy and rustfmt on its files; live bench against a scaffold baseline (at most 0.3 ms CPU p50 added).
- Done when: each command's real output is in `HANDOVER.md`.
- Done: no

### 9. Step 8 and 9: product page and handover
Generate `mockups/AbyssalShearBloom/index.html`; write `HANDOVER.md` from the template with the before and after pair, perf, asset list, master list, cloud spend (`asset-forge cloud spend`) and every departure from the brief.
- Done when: `HANDOVER.md` exists with every template section.
- Done: no

### 10. Step 10: closing review, panel and merge
Walk the closing checklist, run the review skills once, then the six-lead panel and the checker; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post `MERGED AbyssalShearBloom · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
