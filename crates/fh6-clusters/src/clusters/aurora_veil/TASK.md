# AuroraVeil: task

## Now

- Stage: plates
- Board r2.1 passed on 2026-12-22 at 09:19 UTC, full and compact (Lead · Design): `D:\FH6\dashes\aurora_veil\boards\r21_review_orch-reviewers\FINDINGS.md`. One change goes into the code: the bead over the gear stays dark until the limiter. Next they want both plates.
- The recipe for both plates is on the branch: the land grown in Rust, now with a windblown shore and a range of small peaks across the fjord, lit in Blender, and the night sky in ComfyUI. Nothing is rendered yet. The first massif look test and six sky tests wait for the card: place 8 in the queue at 09:53 UTC, still queued at 10:21.
- On the branch, not on `main`: `80dffad0` (2026-12-22 10:39 UTC, 6 commits ahead) with the recipe, the Penpot IDs, the decisions, the reuse gate and the pre-flight charts. `main` has the scaffold (`Scaffold::new`) and its four goldens. No finished asset, no dash code.
- Three board checks came since: the rev scale on eight cars (10:31 UTC), three states drawn with 388 rays and nothing else (10:50 UTC), and a motion study with a clip in which only the bead flashes, 30 x 30 px (11:11 UTC). By the chat's own reading all three hold.
- Needs: the 3070 (queued) and a review for the plates; then the goldens on GitHub and a panel seat. `limiter_held` is on `main` since 2026-12-22.
- These pages were rewritten on 2026-12-21 from `d4b4d8ae` and brought up to `80dffad0` on 2026-12-22. The old ones are in `D:\FH6\dashes\aurora_veil\archive\pages_2026-12-21\`.

## Next action

Change the night sky in `tools/asset-forge/src/recipes/aurora_veil.rs` before it is built for the first time. Make `sky_plate` black under the field arc: today the plate covers the whole envelope and stands at full strength behind the gear and the numerals. Cap it at 8% luminance above the arc, write a test for both, and take the stars out of `SKY_PROMPT`. It needs no lane, and it saves a second wait for the card.

## Left, in order

### 1. Both plates, and the last questions with them
Lane: the 3070, a review

Judge the look test, tune the scene, and render the masters with `asset-forge build --set aurora_veil`. File both plates in one row for Tools · Asset check with the FG answers and the FG1 sheet. The three light plates are scaled to full white, so name in that row the level at which the dash draws them, or A10 reads 1.0. Then ask Lead · Design once: the look at 1:1, and the three open questions on one sheet.
Done when: `VERDICTS.md` has PASS for both plates, the sky is at most 8% luminance above the arc and black under it, Lead · Design's look check is yes with an answer to each open question, and beside photo 02 and a film still no part of the land reads flatter.
- Done: no

### 2. Research left over
Lane: none

Write "Housing in the wheel delete" and the golden dash notes into `RESEARCH.md`. Correct section 5 (it maps the revs to 16 pods and to the packet's maximum) and section 7 (it strobes the strip, and its fan is out). Add the green lifetime, the scale heights and the two light ratios of AGENTS.md. Settle the `config.extra` keys, and report the catalog row's colour text to the coordinator.
Done when: the new sections stand in `RESEARCH.md`, no line there names the pods as the strip, the keys have a recorded choice, and the coordinator has the catalog line.
- Done: no

### 3. First build
Lane: a build slot, the 3070

The files of "While you wait", then the drawing, the compact layout and the top-gear case (`no_shift_cue`). The 60% reads `limiter_held`, on `main` since 2026-12-22. Update the telemetry matrix row.
Done when: `cargo test -p fh6-clusters aurora_veil` and `dash_gates` pass, and the first 4K render is posted beside board r2.1 (P6).
- Done: no

### 4. Verify
Lane: the 3070, WSL goldens

Goldens, live bench, flash audit, glance, and a low-rev, a high-rev and an electric car. Add one car whose limiter is under its `EngineMaxRpm`: the review car cannot show that case.
Done when: the goldens pass twice in WSL, the GPU stays under 0.5 ms in both layouts, and only the bead is flagged as `3 on / 3 off`.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat

Done when: `HANDOVER.md` has both review sections with no open hardware gap, and the merge follows the shared rules.
- Done: no

## While you wait

- Draw the question sheet from `D:\FH6\dashes\aurora_veil\boards\r21\src\r21.py.txt` and its `frame.py.txt`, seconds a frame on the CPU. Cruise and shift: with the tops along the arc (lines 64 and 82), with the real foot (42), and with the computed green (39), once plain and once at 1.45 times its chroma.
- Write `curtain.rs` without a `Painter`: the place of each tip on the arc, the ray profile, the ground line with its folds, the two colours, the two decays. Its tests: from idle to the limiter no tip steps back or stands 1 px off; the profile peaks at 1 and integrates to e; 0.1 s after a drop the violet is gone and the green keeps 72% at the foot and 87% at the top; each half folds by 40 px at some point of one pass.
- Write the limiter picture as a pure function and test it with revs that bounce 3% at 8 Hz (RL13's note): the hole before the limiter, the bead on and off, the 60% without a gap.
- Write the numeral steps and their test at the limiters of RL15, from 4,500 to 21,000 rpm (RL16), as on the chat's sheet of eight cars (`D:\FH6\dashes\aurora_veil\boards\preflight\P1_scale_eight_limiters_1030.png`).
- Lay out the FG1 sheet: a film still, photo 02, the Lyngen photo of SKILLS.md, an empty place for the render, and the two light ratios to read on it.
- Do item 2.

## Open questions

All three are for Lead · Design, asked with the look check of item 1. Until they answer, the passed board stands.

- **Tops:** may they follow the arc? On r2.1 they stay within 45 px of level while the foot drops 91, so the curtain is tallest at its ends. Each ray would get the crown's room, 147 px at most.
- **Foot:** may the ray keep its law but take the real, growing scale height? The peak moves from 33% to 17% of the ray, and the foot gets half as wide. Mapping: `y = ln(1 + 2.45 (t - 0.170)) / 0.34`, t from 0 at the arc to 1 at the tip (computed).
- **Green:** the passed ramp has about 1.45 times the chroma that the two spectral lines give. Keep it with one constant in the code (the default here), or take the paler computed green?

## Recovered draft checkpoint (historical evidence, not current instructions)

The exact original draft branch document snapshots below record the 2026-12-22 11:33 UTC checkpoint at `eba963d7`. The current task, AGENTS and SKILLS remain the operative design gates. Earlier lane/status claims and optical proposals are historical evidence only, not instructions to execute or new decisions. Both plates still need their render and approval; no runtime or visual acceptance is inferred.

### Historical TASK.md (original full text)

~~~~markdown
# AuroraVeil: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Board r2.1 passed R0, full and compact (Lead · Design, 09:19 UTC; `boards\r21_review_orch-reviewers\FINDINGS.md`). One change goes into the code: the bead over the gear stays dark until the limiter. At the shift it is a dark hole in the violet border, as in cruise, and the dark half of the flash goes there too. The bead reads `on_limiter`; the 60% on curtain, border and mountains reads `limiter_held` (pull request 183).
- Both plates are allowed. The land is grown in Rust (`tools/asset-forge/src/recipes/aurora_veil/terrain.rs`) and lit in Blender (`scene.rs` beside it); the recipe that makes the runtime plates is written and passes its tests on GitHub. Neither plate has been rendered yet.
- The design is proven to move and to be drawable with the kit's sprites (RESEARCH.md 9.3), and its colours have a rule for every brand (9.4; Lead · Design said yes on 2026-12-22).
- **Saved on 2026-12-22 at 11:33 UTC** on the order of Lead · Efficiency (weekly usage). The three waiting jobs (look test, release build, masters) were cancelled before their turn, so nothing of them ran. No seat or lock is held.
- **Next step, after the reset at 13:00 UTC, in this order:**
  1. Queue the look test in the local lane: `python look.py` renders two versions of the snow massif in Blender (settings in `look.json`), then six SDXL sky tests (`sky.py`). About 4 minutes. The scripts are in `D:\FH6\dashes\aurora_veil\plates\massif\src\save_1222\` as `.txt`; the land comes from `land_main.rs` with `z7 320107 1.85 0.9 0.80 0.5 320123 6.8 46 320137 2`.
  2. Judge both massifs at 1:1 beside reference 2 and tune `scene.rs`: at most 0.35 and a p95 of 0.20 per light key, at the shift too. Post it as P4.
  3. Choose the sky and set its prompt and seed in the recipe. Keep the picture as it was before the 4x upscaler beside the master: Asset check now compares the two (line A12). Read pull request 194 first; Asset check tells other dashes to remake their pictures after it.
  4. Build `asset-forge` in the build lane, then run `asset-forge -- --masters aurora_veil build --set aurora_veil` in the local lane.
  5. Answer FG1 to FG12, file both plates with Tools · Asset check, then ask Lead · Design for the look at 1:1.
- No code of the dash before both plates pass (the brief's rule).
- Pull request: #160 (draft).

## State on 2026-12-16

- Chat "Build AuroraVeil dash" open (orch-psychedelic's brief), branch `claude/dash-aurora-veil-fab968`.
- Board r2 drawn on Penpot (IDs in README.md), five states, P1 posted; waiting for Lead · Design's R0.
- Next: the R0 loop on the board; then the plates (ComfyUI airglow plate, Blender terrain/black-glass swatch) through gpu-lock and Tools · Asset check. No code until the board and its plates pass.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: `RESEARCH.md` written by pre-research on 2026-11-28.
- Board: none. Assets: none, and no pre-build kit.
- Code: scaffold only. Goldens: four of the scaffold frame.
- Thread, branch, pull request: none.

## Audit 2026-12-01

No findings recorded for this dash.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Open the thread
Post the introduction with `DASH AuroraVeil` as its first line, the task, the rule files and what done looks like. Render the scaffold with `preview-export --cluster AuroraVeil` and keep its `02_mid_cruise` as the "before". Open a draft pull request with the first push.
- Done when: the introduction is posted, the before render is kept, and a draft pull request exists.
- Done: yes, except the before render: it waits in the local GPU line behind the release build. Pull request #160.

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; read the unread leads (AFRL Handbook chapter 9, Fang et al. 2010, the 2024 curls paper); confirm or drop T10; re-check the Kelvin–Helmholtz numbers. Write the DGM15 pre-flight charts (the curtain across 4-cylinder, V8, V12 and EV rpm ranges, the 64-ray aliasing at 20.96 px pitch, the GPU budget), the five-golden notes and a sibling check against the seven other Psychedelic dashes.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources and charts, and its LIBRARY GAP lines have gone to the coordinator.
- Done: yes (2026-12-22). T10 confirmed from extracts, the curl numbers re-computed with a second method, the 2024 curls paper set aside (100 km waves), the pre-flight charts, the five goldens and the siblings written. Not read: the AFRL Handbook chapter 9 (the profile is the standard Chapman form and stays labelled MODEL).

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: which layer is the rank-4 figure (tips on palette roles, the glow body as the figure, recommended); emission colours or palette (`config.extra` `aurora_colour`, default emission without the red crown); the shift tip against the violet line; the heading tape only after check C; vertical rays at rest and arc normals only at the corona moment; the lean scale (12° at 1.2 g proposed); the `config.extra` keys (brightness, stars, horizon, keogram, ray count). Report the catalog row's colour route fix to the coordinator.
- Done when: each of RESEARCH.md section 9 items 1 to 8 has a recorded choice.
- Done: all but three (RESEARCH.md 9.1): the lean scale is tried on real data first, the catalog row's colour text and the `config.extra` keys are open.

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: `optics` (`cie_xyz`), `color`, `anim`, `shift`, `hero_gear`, `speed`, `label`, the `star_field_tile`, `mat::piano_black()`.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (RESEARCH.md 9.2).

### 5. Step 2: Penpot board
On page `07 · AuroraVeil`, draw the 3840 × 2160 board with the cockpit guide: the field arc, the 64-ray curtain with the Chapman profile (arc at the lower 10% point, tip at the upper 10% point), the strip, gear and speed, the faint sky, in the four states, plus the solar-wind lean, the shift closing and the Alfvén pulse and fold on an upshift as motion notes. Write the page and board IDs into README.md; add the `Geom` zone table to `mod.rs`. Export to `D:\FH6\dashes\aurora_veil\boards\`.
- Done when: the board has four states, the IDs are in README.md, and the exports are on D:.
- Done: yes (board r2.1, R0 passed on 2026-12-22). It replaces the list above: no 16-pod strip, no heading tape. The `Geom` table comes with the first code.

### 6. Steps 3 and 4: ComfyUI and Blender
Make the night sky (ComfyUI, 8% luminance or less) and the snow massif (Blender, three light groups) with `asset-forge -- --masters aurora_veil build --set aurora_veil` on the local GPU lane. Vet at 1:1 against reference 2; neither asset draws the figure. Each light key at 0.35 or less with a p95 of 0.20 or less, at the shift too. Rows in the folder `ASSETS.md`, masters in `D:\FH6\dashes\aurora_veil\masters\`. Then FG1 to FG12, Tools · Asset check and Lead · Design's look at 1:1.
- Done when: both plates are in `assets/clusters/aurora_veil/` with rows and masters, and both have passed.
- Done: no

### 7. Step 5: first build and direction check
Replace the scaffold with a first module: the plate and black glass behind a curtain computed from the model, gear, speed and strip roughed in. Render `02_mid_cruise`, post the first-build update, then run the DC review and post `DIRECTION CHECK AuroraVeil` with the decision.
- Done when: the direction check is posted and its decision and findings are in the handover draft.
- Done: no

### 8. Step 6: build
Finish the cluster: ray tips from the rpm fraction, 32 pairs from both ends inward; the Chapman glow body with the 0.74 s afterglow on fall; the emission colours by the ruling of item 3; shear and lift from felt G on fluidSlosh; brightness from boost (throttle without boost); Kelvin–Helmholtz curls from body slip above 3°; the fold drift from distance; the shift closing and the upshift fold; the keogram and horizon replacements of RESEARCH.md section 5.1. Keep `update()` and `draw()` allocation-free.
- Done when: every part of the board is drawn from live telemetry, the idle is still, and the sequence shows the shift and upshift moments.
- Done: no

### 9. Step 7: verify
Write the maths tests (the row and RESEARCH.md section 4.2), test the extreme car specs (max rpm 0, idle near max, 12,000 rpm, diesel, EV), run `preview-export`, the goldens on lavapipe in WSL twice, `dash_gates`, clippy and rustfmt, the parked-state GPU measure and the live bench against a scaffold baseline.
- Done when: every step 7 command passes with its output saved for the handover, GPU under 0.5 ms and CPU share under 0.3 ms.
- Done: no

### 10. Steps 8 and 9: product page and handover
Generate `mockups/AuroraVeil/index.html`; check the OSD carousel, the car-brand logo and the custom name in `preview-export --osd`. Write `HANDOVER.md` from the template with the before and after pair, perf numbers, assets, masters, the figure-layer and colour rulings, and why the colour-budget badge flags the dash.
- Done when: the product page exists and HANDOVER.md has every section of the template.
- Done: no

### 11. Step 10: closing review, panel, merge
Walk the closing checklist (lines 1 to 44), run the review skills once each, run the six-lead panel and its checker, fix what they confirm, then merge by AGENTS.md rule 16 and post the `MERGED AuroraVeil` line with the `origin/main` head.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
~~~~

### Historical AGENTS.md (original full text)

~~~~markdown
# AuroraVeil: rules for this dash

This file adds to [root AGENTS.md](../../../../../AGENTS.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then [RESEARCH.md](RESEARCH.md), which holds the physics, the colours and the open questions behind every line here.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `AuroraVeil`, `aurora_veil` |
| Build #, catalog row | 32, row 45 |
| Category, shelf | Psychedelic, shelf 4 (`catalog.rs`) |
| Family | Sci-Fi (FUI dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car; one named benchmark, a rayed auroral curtain seen from the ground in the auroral zone, as in the US Air Force photograph "Aurora borealis over Eielson Air Force Base, Alaska" (RESEARCH.md section 1) |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560) |
| Pattern-setter | no (the family's is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it. `spec.md` is a copy of the brief; where the two differ, the catalog wins.

## Who leads

Design Council **3C** leads (family Sci-Fi, by the phase 7 mapping in `program/phases/07-cluster-factory/AGENTS.md`: sci-fi, retro, synthwave and abstract). Root AGENTS.md gives 3C a written mandate only for `RetroCyber` and `SynthwaveOutrun`, so this dash takes the family's FUI discipline (hairline structure, rationed ornament, the screen as a three-state machine) and the Psychedelic category's physics-first law.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the bead over the gear strobes (10 Hz, lit on its first frame, on the limiter only) and it is dark before that; the violet border at the shift point is steady; arc, print, logo and the resting land stay at or under 0.20 relative luminance. There is no shift strip: the curtain is the rev cue.
- DESIGN_BAR §5: maths pre-flight charts in RESEARCH.md before coding (DGM15), extreme car specs (DGM11), constants from primary sources (DGM10), GPU parked too, goldens on lavapipe in WSL.
- The Psychedelic category line: a render must show "A figure that is the solution of a named equation, driven by telemetry and still at idle. Symmetry, interference or morphing; colour only where the model produces it."
- The category note: a living curtain computed from the physics of an aurora; its rays may take the colours of the real emission lines; the heading tape needs yaw, which is not verified, so until check C confirms it the tape is left out.
- The colour law (CATALOG, "Psychedelic and Abstract"): hue may change only on the rank-4 figure and only for a physical quantity of the model; emission colours are allowed where the maths row says so; gear, speed, shift lights and tach stay on palette roles; red stays reserved; the colour budget is measured outside the rank-4 figure; baked assets dress the surface and never draw the figure.
- Its row in "Real geometry and maths": q(y) = q_max · exp(1 − y − e^(−y)); tan I = 2 tan(latitude); colour from the 557.7, 630.0 and 427.8 nm lines. Tests: the profile peaks at 1 for y = 0 and integrates to e; the dip is 76.88° at 65°. Pre-research correction: `spectrum_to_linear_srgb` returns black for narrow lines, so the colour comes from `cie_xyz(λ)` mapped into sRGB at constant OKLab hue.
- The family spec: glitch and aberration only as events; no glow on ranks 4 and 5; everything outside the figure off.
- The brief's Risk line: rays are gradients that fade to 0, only the lower 30% of each ray is emissive, the curtain capped at 1300 × 160, sway only from G through the spring, fold drift only from distance; about 0.12 ms.
- The asset rule (CLUSTER_PROMPT, "Asset rules"): one bespoke ComfyUI and one bespoke Blender asset, visibly used, and never drawing the figure.

## TJX's words

TJX has given no verdict on this dash itself, on the Sci-Fi family or on the Psychedelic category's built dashes (`tjx-verdicts.md` names none of them; no thread has run).

On the Psychedelic and Abstract categories:
- TJX, 2026-11-28 (CATALOG, "Psychedelic and Abstract: pattern first, colour from the model"): "the fluid ones i want real geomatry and maths going on"; the psychedelic and abstract ones "will be insane"; textures made in ComfyUI, Blender and Penpot and "very complex geomatry on some".

On every dash:
- TJX, 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- TJX, 2026-11-28, on an MBUX dash (CLUSTER_PROMPT, "The bar"), the source of the "subtle horizon" idea RESEARCH.md section 5.1 borrows: "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter".
- TJX, 2026-11-23, on early procedural-only previews ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- TJX, 2026-12-01 (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A screensaver: motion at idle, pulsating or flickering area, drift that does not come from G or distance.
- Noise that only looks like an aurora: the ray profile is the Chapman form (sharp lower border, soft top), never flipped, never a texture.
- A lit sky: the benchmark is mostly black; only the comb, its lower border, its fade and a fold are lit.
- A red crown on by default: 630.0 nm sits 1.4° of hue from `warning`, and the violet line 4.4° from the default `shift` (RESEARCH.md section 4.3).
- Ornamental glow, or a curtain that outshines the gear.
- Procedural-only work ("straight factory").
- A dash that only works in the default palette: the game colours it by the car's brand (RESEARCH.md section 9.4 has the rule and the pictures).
- Its Psychedelic siblings `CymaticResonanceField`, `KineticLiquidMetal`, `ChronoMultiverse`, `HarmonographDrive`, `IsochromaticLoadPath`, `AbyssalShearBloom` and `AeroSmokeTunnel`: the category sheet at the direction check proves it cannot be mistaken for one of them at thumbnail size.

## Done means

- The Done rule (CATALOG, "The auto-chain", "Words with one meaning"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its signature moment works in `mockups/AuroraVeil/sequence/`: lateral G shears the curtain (rays lean up to 12°) and longitudinal G compresses or lifts it on the fluidSlosh spring (T 0.62 s, ζ 0.35), settling still at constant input; at the shift rpm the curtain closes at the centre and its lower border turns violet, thick and steady; on the limiter only the bead over the gear strobes and the rest holds at 60%; on an upshift the two beads jump back with the rpm on the same frame, the old light fades with the green line's 0.74 s, and one fold travels along the base from the centre outward.
- Its unit tests assert, without a GPU, the maths row and RESEARCH.md section 4.2: q(0) = 1 and ∫q dy = e; q(−1) = 0.4876, q(1) = 0.6922, q(2) = 0.3213; half maximum at y = −0.9852 and +1.4612; dip 76.876° at 65° and lean 11.983° at 67°; arc radius 2162.5 px for a 1300 px span and 100 px sagitta.
- Recognisable parts of the benchmark: a picket-fence comb of near-vertical rays, a sharp lower border, a long fade upward, a fold, and nothing else lit.
- Everything else: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-22 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | checked and extended: decisions 9.1, reuse gate 9.2, pre-flight charts and motion study 9.3, brand colours 9.4 |
| Sources | Drive [`aurora_veil\references\`](https://drive.google.com/drive/folders/16YxqscXV85I3EK_4TQLsj_0w-jdhLsNZ) with `SOURCES.md` | listed in RESEARCH.md section 10; the Drive app was not mounted on 2026-12-01, so the folder's contents are unverified |
| Reference photos | `D:\FH6\dashes\aurora_veil\research\references\` | reference 2 is the named photo for the mountains (its crop at 2250, 3960 to 3470, 4300), reference 1 for the curtain's green |
| Penpot page | `07 · AuroraVeil` in the master file; IDs in [README.md](README.md) | board r2.1 passed R0, full and compact |
| Masters | `D:\FH6\dashes\aurora_veil\masters\` | none yet; both plates wait in the local GPU line |
| Runtime assets | `assets/clusters/aurora_veil/` | not made yet; the recipe below writes them |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Recipe | [`tools/asset-forge/src/recipes/aurora_veil.rs`](../../../../../tools/asset-forge/src/recipes/aurora_veil.rs) | written: the night sky (SDXL) and the snow massif (land grown in Rust, lit in Blender); not rendered yet |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/AuroraVeil_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame (lavapipe, 2026-11-30) |
| Renders | `D:\FH6\dashes\aurora_veil\boards\preflight\`, `plates\massif\progress\` | board tests, motion study, land previews; `mockups/AuroraVeil/` is empty until the first build |
| FH6 drive | `D:\FH6\dashes\aurora_veil\` with `research\`, `boards\`, `plates\`, `masters\`, `renders\` | every post is a row in `POSTS.md` |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
~~~~

### Historical SKILLS.md (original full text)

~~~~markdown
# AuroraVeil: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the benchmark photo (reference 1) and its 4 s exposure row (reference 2) before opening any render. Read [optics.md](../../../../../docs/specs/optics.md) before any spectral colour. |
| 1. R&D | web search, built-in browser | Done on 2026-12-22 except one lead: the physics points are checked (RESEARCH.md section 3 T10, 4.4, 9.3), the goldens and siblings compared (1.1, 1.2). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Done: RESEARCH.md section 9.2. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Done: board r2.1 passed, full and compact. Still to swap in: the Blender massif and the bead that is dark until the limiter. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The night sky behind the curtain (`night_sky.png`): stars and faint airglow, at 8% luminance or less, never the figure. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets`, `film-grade-hardware` (FG1 to FG12) | The snow massif in three light groups (outer, middle, inner third of the curtain), so that the live curtain lights it. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Benchmark photo against render, both orders; `visual-review sheet` beside every finished Psychedelic dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The ray profile and line colours computed once at load; the afterglow decays on fall only (0.74 s). |
| 7. Verify | `rust-testing`, `visual-review` | The maths-row tests and RESEARCH.md section 4.2; goldens on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/AuroraVeil/index.html`; the colour-budget badge flags a Psychedelic dash until `preview-export` measures outside the figure. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The figure-layer ruling, the colour choice, the catalog row fix, every drop and replacement. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3C seat of `hmi-design-director`; the research seat checks the physics against the sources. |

## Reuse from the kit and common/

- `fh6_kit::optics::cie_xyz` and `xyz_to_linear_srgb`, with `color`'s OKLab gamut mapping: the emission-line colours (never `spectrum_to_linear_srgb`, which returns black for narrow lines).
- `fh6_kit::anim`: the fluidSlosh spring (T 0.62 s, ζ 0.35) for shear and lift.
- `common::shift` is not used: the curtain and the bead over the gear are the rev cue. The bead's strobe is `anim::Strobe::LIMITER` on its own clock.
- `common::hero_gear`, `common::speed`: the Saira 600 gear (cap 200) and the Saira 300 speed (cap 96).
- `common::label`: Chakra Petch labels and the logo zone.
- `assets/clusters/gt3_rs_apogee/prebuild/` `star_field_tile` (seed 200003): the fallback sky if the dash's own plate does not pass.
- The hero library's `gpu_cycles`, `rig` and passes for the massif scene; `mat::piano_black()` is not used, because the dash has no glass face.
- LIBRARY GAP lines from RESEARCH.md section 8: the sky is made by this dash's recipe; `black_glass_gloss` is dropped; the line colours are computed at load.

## Assets

- Pre-build kit: none (PREBUILD.md: it draws its figure from the model).
- Recipe: [`recipes/aurora_veil.rs`](../../../../../tools/asset-forge/src/recipes/aurora_veil.rs), written: the night sky (`sky`) and the snow massif (`massif`, with `terrain.rs` and `scene.rs` in `recipes/aurora_veil/`). Run it with `asset-forge -- --masters aurora_veil build --set aurora_veil` under the local GPU lock.
- The cloud lane is closed (root AGENTS.md rule 15): never `--lane cloud`. Each job holds the local lane only while it runs.
- Outputs: `night_sky.png`, `massif_night.png`, `massif_outer.png`, `massif_middle.png`, `massif_inner.png` and the folder's own `ASSETS.md`.
- Masters go to `D:\FH6\dashes\aurora_veil\masters\`; the Google Drive folder is the fallback.

## Motion plan

From the motion study of 2026-12-22 (RESEARCH.md section 9.3), by the rules of the `instrument-motion` skill (`D:\FH6\shared\pages_2026-12-21\skills\`). Status of every row: drawn in the study, not built.

| What moves | Driven by | Model and constants | Drawn with |
|---|---|---|---|
| The two beads and their light | `rpm` over `idle_rpm` to `limiter_rpm` | None: they stand on the raw value on its own frame. They bounce with the revs on the limiter, but there the curtain is closed and they are hidden | discs and one gradient sprite each |
| Curtain, lit part | the same fraction, outside in | Follows the beads at once on the way up. On a fall a ray keeps 40% of its light, which fades with the green line's 0.74 s | 340 front and 48 back ray sprites |
| Curtain, height | the same fraction, times the lift | 52 px plus 84 px at the limiter | the same sprites |
| Lean | felt lateral G | 12° at 1.2 g, spring 0.62 s, ζ 0.35, clamped | shear of the sprites |
| Lift and press | felt longitudinal G | up to +7% under power and −20% under braking, the same spring | height of the sprites |
| Fold drift | `distance_traveled` | 0.40 px per metre for the rays, 0.6 of that for the folds; a parked car's curtain is still | place of the sprites |
| Curls along the base | slip above 3° | 62 px apart, 7 px high, running at 2.2 times the drift, on the same spring | place of the sprites |
| Violet border | `rpm` at or over `shift_rpm` | Full on its first frame, off with 25 ms | one arc and its glow |
| Bead over the gear | `on_limiter` | 10 Hz, half on, lit on its first frame; dark otherwise | one disc and a gradient |
| 60% hold | `limiter_held` (pull request 183) | On at once, off 0.5 s after the last limiter frame or on the upshift's own frame | gain on curtain, border and land |
| Upshift fold | `gear` going up | One fold and a brighter patch from the centre outward at 1,900 px/s, fading with 0.5 s | place and light of the sprites |
| Land | the curtain's light by thirds | None: it is lit by the same numbers | three light-group plates |
| Keogram | `rpm` over the last 60 s | One column per 63 ms, newest at the right | a ring of columns |
| Gear and speed | `gear`; `speed` with 0.6 of hysteresis | The new figure is whole on its first frame; the speed's digits stand in equal cells, so MPH does not jump | `common::hero_gear`, `common::speed` |

## Penpot

- Page `07 · AuroraVeil` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: in [README.md](README.md). Board r2.1 is the passed one.
- Export boards at 3840 × 2160 to `D:\FH6\dashes\aurora_veil\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster AuroraVeil` (cockpit) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles mockups/AuroraVeil/02_mid_cruise_cockpit.png` | none |
| `$VR glance mockups/AuroraVeil/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` (the curtain must not take the glance) | none |
| `$VR flash mockups/AuroraVeil/sequence --frames 30-41` (only the bead may flash) | none |
| `$VR motion mockups/AuroraVeil/sequence` (a still idle; sway only from G) | none |
| `$VR cvd mockups/AuroraVeil/03_redline_strobe.png` (stages by position) | none |
| `$VR stretch mockups/AuroraVeil/02_mid_cruise.png --view cockpit` (a black sky between rays) | none |
| `$VR static` over the four states and `sequence` | none |
| `cargo test -p fh6-clusters aurora_veil` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters aurora_veil` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster AuroraVeil --stats --bench-seconds 60 --bench-out mockups/AuroraVeil/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

## Who to ask, and the asset gate (2026-12-09)

| Problem or step | Ask |
|---|---|
| ComfyUI (127.0.0.1:8188, models, nodes, VRAM) or a stuck ComfyUI job | Tools · ComfyUI |
| Blender 5.3, the hero library, the Blender MCP bridge (127.0.0.1:9876) or a stuck Blender job | Tools · Blender |
| Penpot writers, seats or the MCP version | Tools · Penpot |
| A new 4K master or plate, before the dash uses it | Tools · Asset check (A1 to A10: PASS or BACK with crops) |
| A design call, a board review or the rev-limiter rule | Lead · Design (reviewers) |
| The ship board or this dash's row | Lead · Tracking |
| Usage, models and effort, the 3070 lane, RAM or disk | Lead · Efficiency & models |
| Anything TJX must see | Lead · TJX desk |

Session ids are in the root [AGENTS.md](../../../../../AGENTS.md), "Organisation (2026-12-09)". Send tool problems straight to the owner, never to the lead or TJX.

- **Steps 3 and 4 (ComfyUI, Blender):** a master goes to Tools · Asset check before any code or board uses it.
- **Step 10 (panel):** the six seats are parallel Agent calls, then the checker.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own.
~~~~
