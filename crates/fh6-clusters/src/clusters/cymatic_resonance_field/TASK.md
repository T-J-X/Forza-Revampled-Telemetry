# CymaticResonanceField: task

The dash's own thread ("Build CymaticResonanceField dash") owns this file from 2026-12-01 and keeps it current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- `main`: ◐; scaffold `mod.rs`; pre-research `RESEARCH.md` §1 to §10; eight scaffold goldens (cockpit and hood); an empty recipe.
- Branch `claude/dash-cymatic_resonance_field` (draft PR #57, head `ef7ace8b`): `RESEARCH.md` §11 to §18, eight Penpot boards, a Blender recipe not yet rendered, a first-build module (`plate.rs`, `sand.rs`, `mod.rs`) that compiles, with one corrected unit test not re-run.
- No assets, no render, no direction check, no ComfyUI asset.
- The thread is paused.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section "DriftGlass, SkylineR34Mfd, CymaticResonanceField":
- No render found in its worktree or on `E:\fh6-scratch`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Re-run the unit tests
`cargo test -p fh6-clusters --lib cymatic` and `cargo test -p asset-forge cymatic` in the thread's cargo window, on the branch head after the 2026-11-30 merge.
- Done when: all tests pass, including the corrected mapping test, with the output in the handover's work log.
- Done: no

### 2. Run the dash gates and fix the matrix row
`cargo test -p fh6-clusters --test dash_gates`; update the `CymaticResonanceField` row of `docs/TELEMETRY_USAGE_MATRIX.md` from the observed inputs (the thread expects `g_lat` and `shift_rpm`), checking each one is meant, and that no unconfirmed field (surface rumble, rumble flags, suspension travel, `num_cylinders`) is read.
- Done when: `dash_gates` passes in full on the branch.
- Done: no

### 3. Settle the tilt and record the board IDs
`RESEARCH.md` §11 and §18 decide 72° cockpit and 78° hood; the board post of 2026-11-29 says 76° and 80°. Pick one, make the board, the `Geom` zone table and §18 agree, and write the page and the eight board IDs into `README.md` and `HANDOVER.md`. Export the boards to `D:\FH6\dashes\cymatic_resonance_field\boards\`.
- Done when: one tilt per view in all three places, the IDs recorded, eight exports on `D:`.
- Done: no

### 4. A bespoke ComfyUI asset
The asset rules need at least one bespoke ComfyUI asset, visibly used; `RESEARCH.md` §17 planned one (a lapped black-anodised aluminium surface for the plate) and §8 named another (a quartz-sand grain macro for per-grain sparkle, never placing a grain), but the branch's recipe says "No ComfyUI texture". Add one to the recipe with a raw-material prompt (`KPR9`), vet it at 1:1 (`KPR8`), and feed it to the Blender plate or the grains.
- Done when: the recipe makes it, `assets/clusters/cymatic_resonance_field/ASSETS.md` has its row (recipe, seed, licence, master), and it shows in the render.
- Done: no

### 5. Render the Blender assets
`asset-forge --lane cloud --masters cymatic_resonance_field build --set cymatic_resonance_field` under `gpu-lock run --lane cloud`: the plate, the centre nut and the tine sprite at the rest key and the ±25° swing. Vet each at 1:1. Run `cloud down` and record `cloud spend`.
- Done when: the runtime files and `ASSETS.md` are on the branch and the masters are in `D:\FH6\dashes\cymatic_resonance_field\masters\`.
- Done: no

### 6. First render and the direction check
`preview-export --cluster CymaticResonanceField` under `gpu-lock`, both views. Freeze expectations first (B1 to B6, the nine modes, the review states' modes, the throw at frame 42, the limiter strobe on the tines only). Run the DC lines, the cold reviewer once, the audit skills' DC checks, the design critique and the six-lead panel. Check the sibling sheet against `FaradayMandala`, `KineticLiquidMetal` and `ChronoMultiverse`, and that idle is still. Post `DIRECTION CHECK CymaticResonanceField`.
- Done when: the decision and the DC lines are under `## Direction check` in `HANDOVER.md`, and the post is in the thread.
- Done: no

### 7. Fix the direction-check findings
Board first, then ComfyUI and Blender where the assets change, then code. Re-check the two board findings of 2026-11-29 on the render: loose dotted spokes, visible unlit forks.
- Done when: each finding has its fix and evidence, or its reason, in the handover.
- Done: no

### 8. Finish the build
Allocation-free `update()` and `draw()`; the sand images built once at load (measure the load time against §13's estimate under 0.3 s; a worker thread if longer); the procedural fallback for every asset; palette roles, the user's font, the logo zone and custom name.
- Done when: closing-review lines A1 to A4 and B14 to B21 are yes with evidence.
- Done: no

### 9. Verify
Goldens written and checked on WSL lavapipe only (cockpit and hood, twice, byte-identical); clippy and rustfmt on the dash's files; GPU under 0.5 ms per state in both views and in the parked state; the live bench against a scaffold baseline; memory across cockpit ↔ hood switches (`DGM12`); the per-car mapping (diesel to EV, §14); the OSD carousel, logo and custom name through `preview-export --osd`.
- Done when: the real output of each is in the handover.
- Done: no

### 10. Product page and handover
`mockups/CymaticResonanceField/index.html`; `HANDOVER.md` from `program/HANDOVER_TEMPLATE.md`, with the before and after pair, perf, assets, masters, cloud spend, and the departures: free-plate modes with a decorative centre nut, the tilt, the 300 ms re-form (about 10× faster than real sand), hops only from `acceleration_y`, line sharpness from the highest Γ since the last re-form.
- Done when: every section of the template is filled.
- Done: no

### 11. Closing review and the six-lead panel
The fixed checklist (lines 1 to 44), V1 to V26, the four audit skills, design critique, accessibility review, `rust-review`; then the six-lead panel with hat 3C and its checker; post `REVIEW PANEL CymaticResonanceField`.
- Done when: every line is yes or NOT ASSESSED with its reason, or reported as unfixable, and `cargo test -p fh6-clusters --test review_panel_gate` passes.
- Done: no

### 12. Merge by rule 16
Merge `origin/main` into the branch, run the gates on that head, post the `READY FOR MERGE CymaticResonanceField · PR #57` line with the head's hash, fast-forward `main`, post the `MERGED CymaticResonanceField` line with the `origin/main` hash, then check PR #57 and the branch by rule 17.
- Done when: the Done rule holds on `origin/main` for `cymatic_resonance_field`.
- Done: no
