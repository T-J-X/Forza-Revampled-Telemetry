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
