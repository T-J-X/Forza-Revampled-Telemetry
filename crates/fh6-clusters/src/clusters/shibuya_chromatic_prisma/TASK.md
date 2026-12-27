# ShibuyaChromaticPrisma: task

## Now

- Stage: board
- Board v1r10 was reviewed by Lead · Design on 2026-12-09. Passed: the smoked fill is gone, the slit's brightness, the arc labels, gear at 19.4:1 and speed at 16.8:1. Not passed: the glass does not read as glass, the spectrum is thinner than the photo, the idle fan is too short to read at a glance.
- Lead · Design ruled on 2026-12-22: the four rev states in the spectrum replace the dot row, and "10" takes a narrower two-digit form. The glass is F2 flint, no longer N-BK7 (item 1).
- Measured on the same board on 2026-12-22 (`AGENTS.md`, "Who you are"): the fan's angle shrinks as the revs rise, the beam is a hairline, the slit's barrel does not point along the beam, and the ruler moves with the prism. In a slide a gear of cap 180 comes within 10 px of a face, under the 16 px bevel.
- On `claude/orch-liquid-glass-d0376d` (`8e469a0c`, 2026-12-15), not on `main`: research section 0, the asset recipe, the environment and the rain plate. `mod.rs` is the shared scaffold there and on `main`; the goldens show the scaffold.
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC. The queue is paused for PC memory (1.8 GB free at 2026-12-22 10:11 UTC, `D:\FH6\orchestrators\efficiency\LOG.md`): nothing starts until memory allows.
- Needs: no lane for the next action. Then a build slot and the 3070 for one kit render, Penpot, the 3070 for the plates, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\shibuya_chromatic_prisma\archive\pages_2026-12-21\`.

## Next action

Write the four upright states of board v1r11 as SVG files from the light table in `SKILLS.md`: rest, build-up, shift and limiter, no dot row, the spectrum alone carrying them as the table in `AGENTS.md` proposes. Render them with `visual-review render-svg` (CPU only, no seat; `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md`, "Drawing route"). Do not draw over v1r10: its fan, beam, slit and ruler are each wrong. The proof is one sheet of the four at 960x540 in grey: four different pictures, the shift the brightest, and red to blue at the same angle in all four. Then judge the band in colour at full revs, as item 1 says.

## Left, in order

### 1. Board v1r11: every finding, view and state in one round
Lane: none
- The glass is F2 and the beam stays 24 px wide. Judge the band on the 960 x 540 picture at full revs. The aim is photo 08: the colours stand beside each other. If it still reads as a white ray with coloured edges, show it at R0 before you change glass or beam (Lead · Design, 2026-12-22, nos. 200 and 283).
- The beam 24 px wide, the fan three soft wedges that leave the glass white, and at idle and in cruise at 0.20, the cap. The fan is a shape, so 3:1 at a glance is enough: about 0.37 at the 15 degree stop, where a live reading may take up to 0.50 (no. 283; shared rules, section 4, line 5). If the settled base length of 180 px still does not read there, ask for a longer one at R0.
- The slit head on the beam's line with two jaws and a gap, the base ray, the ruler fixed with its numbers above the fan. That also ends the notch the "2" cut into the fan.
- The gear at cap 170 for one digit, centred on the prism's centre (0, −7.5), and a fifth frame with "10" in a narrower two-digit form, in the size that fits the glass, centred on the anchor. Both keep 19 px or more from every face through the whole turn. In the compact the gear has at least 168 (Lead · Design, 2026-12-22, no. 203).
- The slide at 10° and at 15° of turn. The prism turns with the car, damped, and stops at 15 degrees; the light follows by the glass's own table (`SKILLS.md`). No jump at the start (Lead · Design, 2026-12-22, no. 202).
- The Porsche wordmark readable at 1:1.
- The compact layout for the 1200 x 540 box: a prism of 480 px, because the gear must be at least 168 px high there and "10" in the normal face is then 192 px wide (try whether the narrower form needs less); ruler strokes of 2.5 px.

Done when: the sheets above exist, every line of `v1r10_review_orch-reviewers\FINDINGS.md` has its answer in `v1r11_RESPONSE.md`, and each angle measured on the sheets is within 0.1° of the light table.
- Done: no

### 2. One kit render for all the glass
Lane: a build slot, the 3070
`OpticalGlass` on the triangle with its 16 px bevel, with the beam, the fan and the base ray crossing it, and the gear at its true size under the flat face (Lead · Design, 2026-12-22, no. 201).
Done when: the render stands beside board v1r11 and photos 02 and 08 at 1:1, light bends where it crosses the bevel, and no edge is an even bright line from corner to corner.
- Done: no

### 3. R0, asked once
Lane: Penpot, a review
Create `POSTS.md` in the dash's folder and post P1 first. Put the board on its Penpot page, merge `origin/main` into the new branch and open its draft PR. One request carries the sheets, the kit render and the photo sheet. Send orch-scrim the compact board and the housing section on the same day.
Done when: Lead · Design answers R0 with a pass, and orch-scrim agrees to the housing.
- Done: no

### 4. The environment and the slit head, one Blender session
Lane: the 3070, a review
Soften and break the strip lights, model the slit head, then send the environment, the rain plate and the slit head to Asset check in one row, with the FG answers and the sheet.
Done when: `VERDICTS.md` says PASS for each, and Lead · Design passes the look at 1:1.
- Done: no

### 5. First build
Lane: a build slot, the 3070
`trace.rs` and its tests are ready by now. Then beam, prism, fan, base ray, ruler, gear, speed and mirror, with the compact layout in the same build.
Done when: `mod.rs` has no scaffold, the dash tests and `dash_gates` pass, and the direction check is answered.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
One `preview-export` run feeds the blind read, the flash audit, the static check and the sheets.
Done when: the revs are read from the fan's tip in the blind read, the flash audit passes on a held limiter, the live bench is in budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-liquid-glass has run the panel, each confirmed finding is fixed, and `MERGED ShibuyaChromaticPrisma` is posted.
- Done: no

## While you wait

- Write `trace.rs` in the dash's folder, pure maths and no `Painter`: each colour's angle, band width and share, the base ray, the turn from the slide, the fan's end on the rev arc, the hold on the limiter. Its tests are the light table and `RESEARCH.md` 4.6 with F2's numbers, stepped at 60, 120 and 144 Hz.
- Ask the coordinator for F2 in the kit and in `docs/specs/optics.md` (`SKILLS.md`, Gaps): item 2 needs it.
- Write the recipe for the slit head and the new strip lights in `tools/asset-forge/src/recipes/shibuya_chromatic_prisma.rs`, without rendering.
- Find two photos of a real spectrometer slit with its jaws. Harvard's instrument collection lists three (chsi.emuseum.com, objects 20759, 20760 and 20770); it refused an automated read on 2026-12-22, so open them in the browser. Log them in `SOURCES.md` and lay out the FG1 sheet beside `03-black-titanium-G04621.png`.
- Measure the streaks on photos 11 and 12, their length to width and how the colour fades downwards, and write the numbers into `RESEARCH.md` 4.4 for the mirror strip.
- Write the section "Housing in the wheel delete" of `RESEARCH.md`.

## Open questions

None.

## Recovered branch checkpoint (historical)

Preserved for continuity. The instructions above include the later board and review work; old commands, dates, and reported completion below are historical, not new authorization or proof of a current pass. Verify against the current tree and live review evidence.

- Status on `main`: ☐ not started; `mod.rs` draws the shared scaffold.
- Research: RESEARCH.md pre-research of 2026-11-28, step 1 completed ahead on 2026-12-01 by orch-liquid-glass (section 0; on PR 93 until it merges).
- Board: Penpot page `07 · ShibuyaChromaticPrisma`, round 6, drawn ahead by orch-liquid-glass on 2026-12-01 (IDs in README.md); orch-reviewers reviewed round 5 and is re-reviewing round 6. Bespoke assets: none; the pre-build kit has the computed `wet_asphalt_ripple` map.
- Code: scaffold only. Goldens: four of the scaffold frame.
- Thread, branch, pull request: none.

### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; open the benchmark photo and confirm B1 to B5; confirm image URLs 2 to 13; quote the Blade Runner 2049 source directly; read a source on variable-angle liquid prisms if departure 2(c) is kept. Add the five-golden notes, the sibling check against the seven other Liquid Glass dashes, and DGM10 sources for every constant.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources, and its LIBRARY GAP lines have gone to the coordinator.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: RESEARCH.md section 0 "Step 1 completed ahead" records what was checked, corrected (marked "corrected 2026-12-01") and still open, with sources; the reference photos and SOURCES.md are in `D:\FH6\dashes\shibuya_chromatic_prisma\references\`; the LIBRARY GAP lines (section 0 and section 8) are not yet sent to the coordinator)

### 3. Step 1: settle the open questions
Decide, with reasons in RESEARCH.md: the glass (N-BK7 recommended, N-SF11 only after it is added to optics.md); one white ray at grip (accept the 5 px fringe, a recombining second prism, or a variable wedge); band colours (the beam's R, G, B components, or palette roles in deviation order) and the red band against "warning red is never used"; the slip-to-angle table (target split against |β|).
- Done when: each of RESEARCH.md section 9 items 1 to 8 has a recorded choice.
- Done: no (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93: section 0 and the board notes record a recommended choice for the glass (N-BK7), the grip fringe (accept), the band colours (the beam's R, G, B; shift colour only on the shift tick) and the slip table; the direction check confirms them)

### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: `fh6_kit::optics`, `OpticalGlass`, `VirtualLight`, `common::shift`, `hero_gear`, `speed`, `label`, the `wet_asphalt_ripple` map, the `liquid_glass` studio plate.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): the KPR1 to KPR5 inventory and the five-golden notes are in RESEARCH.md section 0

### 5. Step 2: Penpot board
On page `07 · ShibuyaChromaticPrisma`, draw the 3840 × 2160 board with the cockpit guide: the prism, beam, fan, 1 px rpm ruler, 15-pod strip, tyre beams and mirror, as separate pieces, in the four states, plus a full-slip frame and the spin-out blackout as motion notes. Check the envelope (AHP11), the logo zone for a square emblem, and the glance order. Write the page and board IDs into README.md; add the `Geom` zone table to `mod.rs`. Export to `D:\FH6\dashes\shibuya_chromatic_prisma\boards\`.
- Done when: the board has four states, the IDs are in README.md, and the exports are on D:.
- Done: yes (2026-12-01, orch-liquid-glass, branch `claude/orch-liquid-glass-d0376d`, PR 93): page and board IDs in README.md ("Design board"); four cockpit states and a notes board (zones, optics, motion, open questions), round 6; exports in `D:\FH6\dashes\shibuya_chromatic_prisma\boards\`. Left for the thread: the zone table in `mod.rs` (code step); the prism is 420 px (gear cap 180), per section 0.7

### 9. Step 6: build
Finish the cluster: the slip-turned prism, the fan length and opening from rpm against the ruler, the four tyre beams from combined slip, the mirror from puddle flags and surface rumble, the strip, the signature moments (fan steady at the ruler's end; experimentum crucis on a gear change; spin-out blackout as an event). Keep `update()` and `draw()` allocation-free.
- Left from the board for the build (orch-reviewers v1r6 re-check and orch-liquid-glass round 7, 2026-12-08): (1) the rpm ruler arcs must visibly shift where they pass under the right bevel (real `OpticalGlass` refraction over the reticle); (2) the bloom is a flat stand-in on the board: use the kit's Gaussian bloom per band hue; (3) gear "10" does not fit the prism at cap 180: Saira Condensed 800 "10" is 206 px wide against 129 px between the faces at the cap top (y −90, 24 px clearance), so it needs cap about 122 or a lower gear; decide at the direction check.
- Done when: every part of the board is drawn from live telemetry and the sequence shows both signature moments.
- Done: no
