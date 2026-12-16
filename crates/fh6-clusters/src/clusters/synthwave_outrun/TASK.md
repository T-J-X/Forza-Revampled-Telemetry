# SynthwaveOutrun: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the scaffold.
- Research: the pre-research `RESEARCH.md` of 2026-11-28; step 1 checks are open.
- Board: none. Assets: none (no pre-build kit, no bespoke asset). Code: the scaffold. Goldens: 8 (cockpit and hood), drawing the scaffold.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH SynthwaveOutrun` as its first line, the rule files of this folder (DESIGN_BAR §3 among them), and what done looks like; open a draft pull request with the first push, its title starting with `SynthwaveOutrun`.
- Done when: the introduction is posted and the draft pull request is open.
- Done: no

### 2. Step 1: check and extend the research
Confirm each Cited point of [RESEARCH.md](RESEARCH.md); get one clear Out Run screen photo in a cabinet and one Electro Multivision screen photo (RESEARCH §9 item 10); look for the period monitor data (triad pitch, faceplate thickness, tint; C13); fetch the Commons and Toyota URLs. Add the five-golden benchmark notes and the sibling check against `RetroCyber`, `GlyphDotMatrix` and the other Retro dashes (`DGM11`).
- Done when: each "unconfirmed" item is answered with a source or marked still open with the reason, and the photos are in the Drive references and `D:\FH6\dashes\synthwave_outrun\research\`.
- Done: no

### 3. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1` to `KPR5` (no kit; `chrome_matcap`, `chrome_fresnel`, `assets/scifi/` masks, `common/`, the hero library) and write it into `RESEARCH.md`. Send the five `LIBRARY GAP` lines (slot-mask tile, P22 grain, halation kernel, faceplate swatch, ABS dash-hood swatch) to the pre-build thread through the coordinator.
- Done when: the inventory is in `RESEARCH.md` and the coordinator has the gap lines.
- Done: yes (RESEARCH.md `KPR1` to `KPR5` and the five `LIBRARY GAP` lines)

### 4. Step 2: Penpot board
On page `07 · SynthwaveOutrun`, decide RESEARCH §9: the CRT dialect, the sun's colour role against the family's magenta rule, a 4 px scanline pitch (6 px the alternative), the mask strength, black outside lit content, rectangular content with curvature only in the reflection, the κ clamp, the ridge sampled every 5 m. Draw 4 states per view (1400 × 520 cockpit and 1700 × 400 hood letterboxes) as separate pieces, with the sunrise, beam overdrive, raster repaint and boot in the motion notes; check both envelopes and a square emblem (`AHP11`). Write the zone tables at the top of `mod.rs` and the IDs in `README.md`; export to `D:\FH6\dashes\synthwave_outrun\boards\`.
- Done when: the page has 4 states per view and the motion notes, the IDs are in `README.md`, and the exports are on D:.
- Done: yes (board R3 passed 2026-12-09, spec 490420ef; exports in `D:\FH6\dashes\synthwave_outrun\boards\r3\`)

### 5. Step 3: ComfyUI
The P22 phosphor screen grain (a 3 to 5% modulation of lit areas) and the ABS dash-plastic grain, raw-material prompts only, vetted at 1:1 (`KPR8`, `KPR9`).
- Done when: each has an `ASSETS.md` row, is visible in the render, and its master is in `D:\FH6\dashes\synthwave_outrun\masters\`.
- Done: no: no P22 grain or ABS grain plate was made; the CRT reads at 1:1 from the computed mask, the analytic scanlines and the Blender recess, and the handover reports it as a departure

### 6. Step 4: Blender and computed parts
The CRT faceplate swatch and the ABS dash-hood swatch in Blender; the slot-mask tile and the halation kernel computed in asset-forge.
- Done when: the runtime files are in `assets/clusters/synthwave_outrun/` with `ASSETS.md` rows and the masters are on D:.
- Done: yes (orch-retro, 2026-12-16: `crt_bezel_l160.png`, `crt_bezel_l110.png`, `crt_glass.png` from Blender and `crt_mask.png` computed, in `assets/clusters/synthwave_outrun/` with `ASSETS.md`; masters in `D:\FH6\dashes\synthwave_outrun\`)

### 7. Step 5: first build and direction check
Replace the scaffold with a first build: the tube bezel and faceplate at full strength, the sun, grid, gear and speed live with analytic scanlines; render `02_mid_cruise` in the cockpit composite; run the direction check against the Out Run and Electro Multivision photos with the Retro rule; post `DIRECTION CHECK SynthwaveOutrun`.
- Done when: the decision and every finding are in the handover draft and the post is made.
- Done: no

### 8. Step 6: build
Finish the `Cluster`: 14 slats lit at idle + (shift − idle) × k ÷ 14 with the tokens' 120 rpm release hysteresis (the rev-limiter law; the brief said 75), one slat at 20% luminance or less at idle, the crown strip, the steady horizon heat with beam overdrive, the chrome speed with a horizon cut, the grid scrolled by distance and bent by κ (clamped), the ridge from the car's own elevation, the boot, the attract mode or standby raster when parked, the hood view, the six `config.extra` keys. Unit tests: the values in [AGENTS.md](AGENTS.md), "Done means".
- Done when: `mod.rs` holds no `Scaffold::new` and `cargo test -p fh6-clusters synthwave_outrun` passes.
- Done: no

### 9. Step 7: verify
`preview-export` under 0.5 ms GPU in both views (the brief estimates 0.2 ms; the pattern-setter is over the limit, so measure the parked and dimmed state too); goldens written and checked twice on lavapipe in WSL; `dash_gates` green with the matrix row updated (brake, lateral G, distance, yaw rate, position); clippy and `rustfmt --check`; the live bench against a scaffold dash, the parked scenario, and repeated cockpit and hood switches.
- Done when: every output is in the handover.
- Done: no

### 10. Step 8: product page and OSD
`mockups/SynthwaveOutrun/index.html` from `preview-export`; the dash in the OSD carousel with its thumbnail and option rows (the six Retro keys among them); the logo zone follows the driven car's brand and shows the custom name (`preview-export --osd`).
- Done when: the page exists and the OSD live view shows all three.
- Done: no

### 11. Step 9: handover
`HANDOVER.md` from the template, with the before and after pair, perf numbers, assets, masters, the Retro `config.extra` keys, every departure from the brief and the family spec, and the CRT-dialect and accent-role notes for the lead.
- Done when: `HANDOVER.md` is committed on the branch.
- Done: no

### 12. Step 10: closing review, panel and merge
Walk the fixed checklist line by line (line 29's Retro clause included), run the six-lead panel and its checker, post `REVIEW PANEL SynthwaveOutrun`, then merge by root `AGENTS.md` rule 16 and post `MERGED SynthwaveOutrun · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
