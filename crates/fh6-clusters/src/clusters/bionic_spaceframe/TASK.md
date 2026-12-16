# BionicSpaceframe: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## Paused 2026-12-16 (usage hold until the 12-22 reset or the Project Lead's ring)

Done so far: board v3 (R0 PASS 09:37), plate v2 (Asset check PASS, Lead · Design stage 4 PASS for code 13:20), committed 35d94017 and 0c57b2e3 (draft PR 167).

Next steps, in order, on resume:
1. Stage 4 condition (before goldens): the recipe already has `cap_highlights(KNEE 0.12, CEILING 0.30)` (committed WIP, not built). Run the asset-forge clippy, tests and release build on the build lane. Re-render the plate on the local lane, then `git checkout` the four shared ledgers. Check that p95 ≤0.20 and max <0.30, post the top luminance bins to Lead · Design (a mail row plus a `send_message` ring), then commit the plate files.
2. Dash code: `mod.rs` is the first full draft (WIP, **never compiled yet**). Run `cargo clippy -p fh6-clusters --all-targets -- -D warnings` and `cargo test -p fh6-clusters --lib bionic` through gpu-lock, then fix the API errors. Run rustfmt.
3. Add the Done-line maths tests: θ_p 45° at the five points, 48 struts, crossings and arc length (the RESEARCH values use r₀ 150; board v3 uses r₀ 176, so state which applies).
4. `dash_gates`: copy the observed row into TELEMETRY_USAGE_MATRIX after checking each input.
5. Run preview-export, the visual review, the ≥21-frame flash audit (WCAG 2.3.1) and RL17. Post P5 and P6.
6. Goldens on WSL lavapipe (twice). Run the perf bench, write HANDOVER.md, then R1-READY to orch-hypercar, the six-lead panel and the merge (rule 16).

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (21C structure and display, the NeuralNode, Michell maths, four LIBRARY GAP lines).
- Board: none. Assets: the pre-build swatch `brushed_titanium_strut` only (master in Drive); the recipe is an empty stub.
- Goldens: four scaffold goldens, which the real dash replaces.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Open photos 1 to 7 and confirm S7 and D1 to D7; frame-step an onboard 21C lap for shift lights, rev bar and start-up; find the NeuralNode images (Motor1 gallery); confirm the anisotropy mapping and titanium F0 (DGM10). Write the target `inspired` record: each 21C part kept, measured, and each departure with its reason. Add the five-golden notes and the sibling check.
- Done when: `RESEARCH.md` has the parts-kept table, the departures and the confirmed facts with sources.
- Done: no

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: the kit swatch, `liquid_metal_studio_env`, `brushed_titanium`, `spun_titanium`, `polished_steel_matcap`, `shift_led_32_*`, `common::race`, `ShiftLights`, `tyre_slip`, `VirtualLight`, `housing`. Send the four LIBRARY GAP lines and the anisotropic GGX request for `optics.md` to the coordinator.
- Done when: the inventory and the requests are recorded.
- Done: no

### 3. Step 2: Penpot board
Create `07 · BionicSpaceframe`: the frame from the column mounts (±420, +210) to the beam and hub, exact spirals inside about r 300 and chords beyond, at most 48 struts each ending in a node that carries a module; hub ring with the gear (cap 240), speed in a rounded-hexagon left sub-node, lap or free-roam tiles on the right, four tyre nodes, the 36 px pod strip and 12 px beam channel; LIM, FUEL, SPIN and LOCK lamps. Four states, the zen tier, motion notes for the load-path glint. Decide RESEARCH.md §9 (NeuralNode lead, 21C cues, strut taper 9 to 5 px, brushing direction, metal or carbon struts). Zone table in `mod.rs`; IDs in `README.md`; exports to `D:\FH6\dashes\bionic_spaceframe\boards\`.
- Done when: the board fits the 1440×560 envelope, passes AHP11 and the board checks of `driver-glance-and-motion-audit`, and its IDs are in `README.md`.
- Done: no

### 4. Step 3: ComfyUI trabecular texture
Build the 4096² seamless trabecular bone height map on the cloud lane, raw-material prompt, vetted at 1:1 (KPR8, KPR9), for the open lattice inside the node webs.
- Done when: master in `D:\FH6\dashes\bionic_spaceframe\masters\`, runtime file and `ASSETS.md` row.
- Done: no

### 5. Step 4: Blender frame and parts
Build the stress-line lattice glTF (at most 20k triangles) and bake the 1440×560 RG16F distance and tangent field; render the as-printed node skin, the LED lens pod in a turned boss (off and on, three keys) and optionally the bolt sprite, through the hero library; downsize the kit swatch to its runtime size.
- Done when: all exist with `ASSETS.md` rows and the recipe rebuilds them.
- Done: no

### 6. Step 5: first build and direction check
Replace the scaffold with the frame drawn at full strength and the readouts roughed in. Render, post the first-build update, run the DC review once and post `DIRECTION CHECK BionicSpaceframe`. Real versus render against the Quail 2023 chassis photos; greeble check against ranks 1 to 3.
- Done when: the decision and findings are in `HANDOVER.md` and the post is made.
- Done: no

### 7. Step 6: build
Light azimuth from g_lat, lean from g_long, ±4 px frame parallax; pods outside-in on `Signals::shift_rpm` with 0 ms attack and hysteresis; the glint as an arc-length Gaussian of at least 140 px, outward along r = r₀ e^(+θ) on upshift and inward along r = r₀ e^(−θ) on downshift, none into or out of N or R, one per family in flight; lap tiles with the free-roam fallback; tyre nodes in thermal steps with a slip outline at 0.8 and `warning` above 1.0; SPIN and LOCK labelled `MODEL`; FUEL hidden if the value never changes. Mean frame luminance at most 12% whatever the palette.
- Done when: `mod.rs` has no `Scaffold::new` and no unfinished stubs, and the load path, the limiter and the frozen idle show in the sequence.
- Done: no

### 8. Step 7: verify
Unit tests, no GPU: the maths row's test (CATALOG "Real geometry and maths", "Other categories": the two spiral families r = r₀ e^(±θ) cross at 90° everywhere) and the values of RESEARCH.md §4.1 and §4.2 (θ_p − polar angle = 45.000000° at the five sample points; 48 struts at n = 8 with crossings at 222.1, 329.0 and 487.2 px; arc 451.95 px and 112.99 ms; mounts at 469.57 px and 26.565°); renders under 0.5 ms GPU (brief: about 0.2 ms); parked and dimmed cost (OOP9); rev extremes and EVs (no glint); goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated to every field read (g_lat, g_long, tyre temperatures, combined slip, lap fields, fuel, power, boost, distance); clippy and rustfmt; live bench against a scaffold baseline; view-switch memory (DGM12).
- Done when: each command's real output is in `HANDOVER.md`.
- Done: no

### 9. Step 8 and 9: product page and handover
Generate `mockups/BionicSpaceframe/index.html` naming the NeuralNode; write `HANDOVER.md` with parts kept and departures, before and after, perf, assets, masters and cloud spend.
- Done when: `HANDOVER.md` has every template section.
- Done: no

### 10. Step 10: closing review, panel and merge
Walk the closing checklist, run the review skills once, the six-lead panel and the checker; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post `MERGED BionicSpaceframe · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
