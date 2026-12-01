# AmgMbuxSupersport: task

Rule: from 2026-12-01 the dash's own thread ("Build AmgMbuxSupersport dash") owns this file and keeps it current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: ◐ in progress; `mod.rs` is the scaffold, the goldens are the scaffold's, the prebuild kit is in `assets/clusters/amg_mbux_supersport/prebuild/`.
- On the branch `claude/project-thread-yw1el9` (draft PR #21, head f60900f9): `RESEARCH.md`, `geom.rs`, the built module with board v5 in code, ComfyUI hills, Blender tunnel relief, a `HANDOVER.md` with the direction check (go with changes). GPU sequence p99 0.485 ms (RTX card).
- In the branch worktree, uncommitted: closing fixes in `mod.rs` and goldens written on lavapipe in WSL before those fixes.
- Closing review under way: the cold reviewer and each review skill ran once on f60900f (`mockups/AmgMbuxSupersport/review/closing/`); not yet in the handover; the closing panel has not run.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (crop of 2026-12-01):
- "The strongest of the set at first look." Check the small labels ("x1000/min", "MODEL") for contrast (item 3).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Land the closing fixes cleanly
Finish the uncommitted closing fixes (gate glow, `MODEL` always shown, value placement, shadows, gate width), make sure the local Vulkan switch from `docs/goldens.md` (`Cargo.toml`, `Cargo.lock`, `crates/fh6-gpu/src/context.rs`) is undone and never committed, then rebuild, render and commit as TJX.
- Done when: the worktree holds no Vulkan-switch change, and the fixes are in a pushed commit with a new render.
- Done: no

### 2. Fix the orchestrator's findings on f60900f
(1) "x1000/min" unreadable on the orange halftone at the limiter: a black core or keyline, or move it below the wall's lit band. (2) Sparks read as punctuation beside "6" and "4": keep them off the numeral row. (3) The current-rpm tip merges with the wall glare: a short dark gap or a brighter head. Board first.
- Done when: a 3x crop of `03_redline_strobe` at 4K (1332, 1787, 420 × 140) shows the label readable, no mark beside a numeral, and a distinct tip.
- Done: no

### 3. Close the contrast noes from the closing accessibility review
Arc-end labels "600" and "0" (4.2:1), "MODEL" (4.2:1), the rev-scale numerals ahead of the wall (3.4:1), the red gate at rest (1.7–1.8:1 in 01 and 02), `M` at the limiter (2.2:1), "x1000/min" (2.9:1 on blue, about 2.2:1 on orange), "lb ft" and "hp" (about 1.8–2.0:1 in the design critique's glance zones). Lift each by its light, not its alpha, and keep static parts at or under 0.20.
- Done when: `glance` and `probe` give at least 4.5:1 for small text and 3:1 for large text in every state, with `static` still passing.
- Done: no

### 4. Make the Blender and ComfyUI work read as materials
The tunnel relief reads as flat navy panels with thin ribs at 3x, and the key swing is mean dE 1.05 / 0.58 between 02 and 04 (V17, AHP4, design critique B3, TV3). Re-render the relief so anodised panels, brushed ribs and the polished rim can be named and the light visibly swings; fill the hills' silhouettes a step lighter than the panel and let the load light lift them so 03 differs from 02 (design critique F2, orchestrator 4). Fix the Cycles speckle on the swing keys (panel 49). Board first, then ComfyUI, then Blender.
- Done when: a 3x crop names each material, and the 02 against 04 key-swing diff is visible on a sheet.
- Done: no

### 5. Match the real floor
The floor reads grey-slate (OKLCH C 0.062, hue 228) against C 0.105–0.172, hue 232–252 in the GT 63 and SL 63 photos, and lacks the converging lane lines (design critique F1).
- Done when: `probe` on the floor matches the photos' chroma and hue range, and long lane lines meet at the vanishing point.
- Done: no

### 6. Replace the bottom band with a telemetry-driven idea
The real bottom band (fuel, range, time, temperatures, R N D P) is dropped and its space holds only the static grey wordmark (design critique B4). Put one original idea the telemetry drives there, on the board first, and list it in the handover's departures.
- Done when: board and render show it, and the handover lists the drop and its replacement.
- Done: no

### 7. Fit the right arc inside the scrim
In the 02, 03 and 04 cockpit composites the power arc, its value and "hp" sit over the game's bright centre screen past the scrim (panel 16, design critique B5; the "5" of "415" is 2.3:1 there).
- Done when: the cockpit composites show the arc and its value over black in every state.
- Done: no

### 8. Settle the cold reviewer's open points
Scale labels "9 6 4 2 1 0" with no 8 for an 8,700 rpm car (by design from `RevScale`; log it or change the label rule); the hard-edged black centre arch; the limiter not distinct from high rpm at a glance; neighbouring gears close in colour to the current gear; upshift rings crossing the speed (glance_04). For each, fix it or write why not.
- Done when: each has a line in the handover.
- Done: no

### 9. Close the carried items
Base-hue colour badge (panel 13); the G-force page's values, total and maxima (panel 42, deliberate change 11); written 1:1 vetting of the bespoke hills and tunnel outputs (KPR8, panel 29); the KPR5 departures with no written reason and the stale line (closing KPR findings 1, 2, 5; `PathRibbon` not in KPR3); gear "10" against the `M` tag confirmed by a render (panel 15); the Drive masters' mixed set tidied and listed (panel 47); TV6 (reads as today's display): make the "better" parts register in the full frame.
- Done when: each is fixed or reported in the handover with its reason.
- Done: no

### 10. Goldens on lavapipe in WSL, twice
After items 1–9, write the goldens on lavapipe in WSL and check them twice without rewriting; delete any `*.actual.png`.
- Done when: `cargo test -p fh6-clusters amg_mbux_supersport` passes twice in a row on lavapipe and the goldens are committed.
- Done: no

### 11. Verify and measure
`dash_gates`; GPU under 0.5 ms in every state and the sequence p99 (last 0.485 ms, little headroom); the live bench with a scaffold baseline (dash share under 0.3 ms CPU p50); the parked bench; the OSD live view (carousel, brand logo on car change, custom name, the `AmgMbuxSupersportCentre` option).
- Done when: every number is in `HANDOVER.md` with its real output.
- Done: no

### 12. Finish the handover and the closing review
Write the closing skill findings and the cold reviewer into `HANDOVER.md` (V1–V26, KPR, AHP, OOP, DGM, design critique, accessibility, `rust-review`); handover shots and the before and after pair; the Drive and D: master list; cloud spend and `cloud down`; the reported items that cannot be fixed (reuse gate after boards v1 to v3, 6b1ad61 without a Penpot pass, three merge commits by the wrong author).
- Done when: every closing line 1–44 is answered yes, NOT ASSESSED with a reason, or reported.
- Done: no

### 13. Six-lead review panel and the merge
Run the six seats and the checker once on the final build; fix or report every confirmed finding; post `REVIEW PANEL AmgMbuxSupersport`; merge `origin/main`, run the workspace gate, post `READY FOR MERGE`, fast-forward `main` by AGENTS.md rule 16, post `MERGED AmgMbuxSupersport · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no
