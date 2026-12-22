# ShibuyaChromaticPrisma: task

## Now

- Stage: board
- Board v1r10 was reviewed by Lead · Design on 2026-12-09. Passed: the smoked fill is gone, the slit's brightness, the arc labels, gear at 19.4:1 and speed at 16.8:1. Not passed: the glass does not read as glass, the spectrum is thinner than the photo, the idle fan is too short to read at a glance.
- Lead · Design ruled on 2026-12-22: the four rev states in the spectrum replace the dot row, and "10" takes a narrower two-digit form.
- Measured on the same board on 2026-12-22 (`AGENTS.md`, "Who you are"): the fan's angle shrinks as the revs rise, the beam is a hairline, the slit's barrel does not point along the beam, and the ruler moves with the prism. In a slide a gear of cap 180 comes within 10 px of a face, under the 16 px bevel.
- On `claude/orch-liquid-glass-d0376d` (`8e469a0c`, 2026-12-15), not on `main`: research section 0, the asset recipe, the environment and the rain plate. `mod.rs` is the shared scaffold there and on `main`; the goldens show the scaffold.
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC. The queue is paused for PC memory (1.8 GB free at 2026-12-22 10:11 UTC, `D:\FH6\orchestrators\efficiency\LOG.md`): nothing starts until memory allows.
- Needs: no lane for the next action. Then a build slot and the 3070 for one kit render, Penpot, the 3070 for the plates, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\shibuya_chromatic_prisma\archive\pages_2026-12-21\`.

## Next action

Write the four upright states of board v1r11 as SVG files from the light table in `SKILLS.md`: rest, build-up, shift and limiter, no dot row, the spectrum alone carrying them as the table in `AGENTS.md` proposes. Render them with `visual-review render-svg` (CPU only, no seat; `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md`, "Drawing route"). Do not draw over v1r10: its fan, beam, slit and ruler are each wrong. The proof is one sheet of the four at 960x540 in grey: four different pictures, the shift the brightest, and red to blue at the same angle in all four.

## Left, in order

### 1. Board v1r11: every finding, view and state in one round
Lane: none
- The beam 22 px wide, the fan three soft wedges that leave the glass white, and at idle and in cruise at 0.20: that is the cap, and just enough for 4.5:1 at a glance. If the settled base length of 180 px still does not read there, ask for a longer one at R0.
- The slit head on the beam's line with two jaws and a gap, the base ray, the ruler fixed with its numbers above the fan. That also ends the notch the "2" cut into the fan.
- The gear at cap 170, centred on the prism's centre (0, −7.5), and a fifth frame with "10" in a narrower two-digit form, as large as it fits, centred on the anchor. Both keep 19 px or more from every face through the whole turn.
- The slide at 10° and at 18° of turn, and the Porsche wordmark readable at 1:1.
- The compact layout for the 1200 x 540 box: a prism of 480 px, because the gear must be at least 168 px high there and "10" in the normal face is then 192 px wide (try whether the narrower form needs less); ruler strokes of 2.5 px.
- A second sheet of the four states in F2 flint, for the first question below.

Done when: the sheets above exist, every line of `v1r10_review_orch-reviewers\FINDINGS.md` has its answer in `v1r11_RESPONSE.md`, and each angle measured on the sheets is within 0.1° of the light table.
- Done: no

### 2. One kit render for all the glass
Lane: a build slot, the 3070
`OpticalGlass` on the triangle with its 16 px bevel, with the beam, the fan and the base ray crossing it, and the gear twice: under the flat face at its true size, and under a round lens of 1.12.
Done when: the render stands beside board v1r11 and photos 02 and 08 at 1:1, light bends where it crosses the bevel, and no edge is an even bright line from corner to corner.
- Done: no

### 3. R0, asked once
Lane: Penpot, a review
Create `POSTS.md` in the dash's folder and post P1 first. Put the board on its Penpot page, merge `origin/main` into the new branch and open its draft PR. One request carries the sheets, the kit render, the photo sheet and every question below. Send orch-scrim the compact board and the housing section on the same day.
Done when: Lead · Design answers R0 with a pass and a line on each question, and orch-scrim agrees to the housing.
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

- Write `trace.rs` in the dash's folder, pure maths and no `Painter`: each colour's angle, band width and share, the base ray, the turn from the slide, the fan's end on the rev arc, the hold on the limiter. Its tests are the light table and `RESEARCH.md` 4.6, stepped at 60, 120 and 144 Hz.
- Write the recipe for the slit head and the new strip lights in `tools/asset-forge/src/recipes/shibuya_chromatic_prisma.rs`, without rendering.
- Find two photos of a real spectrometer slit with its jaws. Harvard's instrument collection lists three (chsi.emuseum.com, objects 20759, 20760 and 20770); it refused an automated read on 2026-12-22, so open them in the browser. Log them in `SOURCES.md` and lay out the FG1 sheet beside `03-black-titanium-G04621.png`.
- Measure the streaks on photos 11 and 12, their length to width and how the colour fades downwards, and write the numbers into `RESEARCH.md` 4.4 for the mirror strip.
- Write the section "Housing in the wheel delete" of `RESEARCH.md`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Crown or flint? Upright and at full revs the settled N-BK7 opens 7 px from red to blue in a 22 px beam: a white ray with coloured edges, not a band of colours at a glance. v1r10 drew 35 px. F2 opens 17 px and N-SF11 42; photo 02, a flint prism, measures 3.3° where N-BK7 gives 0.7° and F2 1.8°. My advice is F2. It puts the slit 53 px lower, turns its head to 24.3° and ends the turn at 15°, because blue goes out at 15.9° | Lead · Design, at R0 | 2026-12-22 |
| The gear through the glass: true size under the flat face, or 1.12 times under a round lens? A flat face cannot enlarge it | Lead · Design, at R0 | 2026-12-22 |
| The slide: does the prism turn nearly degree for degree with the car, or does the split grow evenly, as in `RESEARCH.md` 4.3, with a jump of 8.5° at the start? | Lead · Design, at R0 | 2026-12-22 |
| Gear size: cap 170 for one digit? | Lead · Design, at R0 | 2026-12-08 |
