# LumenEtch: task

## Now

- Stage: board
- On the branch `claude/orch-liquid-glass-d0376d` (PR 93, open, head `8e469a0c`, 2026-12-15 13:48 UTC): research step 1 and the board records. On `main`: only the scaffold in `mod.rs` and the older research note. No code, texture or render exists.
- Board v1r3 (2026-12-08) came back from the design review of 2026-12-09 with "no" on glass, on the lit sill and on the rising light. R0 has not passed. Measured again on 2026-12-22 with `visual-review glance`: gear 17.3:1, speed 10.1:1, sill 1.7:1 in cruise and 2.1:1 at redline, where 3:1 is needed.
- Lead · Design ruled on 2026-12-22: frost inside the cut only, never on a face; the fed sheet's side edges catch light, thin, at most 0.35.
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC and has not started: the queue stays paused until memory allows (1.8 GB free at 2026-12-22 10:11 UTC, `D:\FH6\orchestrators\efficiency\LOG.md`). No picture has been posted yet: there is no `POSTS.md`.
- Needs: Penpot, then a build slot, then the 3070, then WSL goldens, then a panel seat. The drafts of v1r4 need no lane.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\lumen_etch\archive\pages_2026-12-21\`.

## Next action

Draw the gear window of board v1r4 at 1:1 as an SVG, offline, with `visual-review render-svg` (BRIEFING Update 8: no Penpot seat, about a second a picture). Twelve clear sheets 10 px apart, seen from the driver's eye, so that their top edges climb 3 px each. The 5 in upright scored lines, 3 px on a 6 px pitch, inside its cut line, with the unlit engravings at 2.5% and the fed sheet's side edges lit, thin, at most 0.35. The lit slot below, with its hot spots. Put it beside references 17 and 01 on one sheet and run `glance`: the gear keeps 7:1.

## Left, in order

### 1. Board v1r4, with everything R0 must see
Lane: Penpot
Draft offline; only the reviewed final takes a seat. One round holds the four states, the four rev pictures, a board with gear 10, the logo zone, the lit side edges and both versions of the cut-line question below. Draft the board of item 10 from the same parts in the same round.
Done when: all four states show sheets with thickness, a lit slot with hot spots, and a scored band in two halves whose head is half as bright as its foot; rest, build-up, shift and limiter differ at 960x540 and in grey; the sill reads 3:1 when lit and stays under 0.20 at rest, the first line too; the 17 dots are gone and the strobe has its own pane under the gear; the hairline is the gear sheet's top edge or gone; the tyre plan is filled engraving or gone; the Porsche wordmark reads at 1:1; RESEARCH.md has its "Housing in the wheel delete" section.
- Done: no

### 2. Glass study from the kit
Lane: a build slot, the 3070
Done when: an `OpticalGlass` render of one gear stack in PMMA stands beside the board at 1:1, and its edges read as clear acrylic.
- Done: no

### 3. R0, asked once
Lane: a review
Done when: P1 is posted with its row in `POSTS.md`, the request names the rev limiter's placing and the cut-line question below, and Lead · Design has passed v1r4 or a later round.
- Done: no

### 4. Engraving texture
Lane: the 3070, a review
One FG1 sheet holds both candidates: the ComfyUI frost (seed 620001) and HyperbolicTiles' computed grain.
Done when: the 4096 px frost tiles, reads as laser engraving beside reference 08 at the size it has on the dash, and passes Asset check.
- Done: no

### 5. Stacks and sill in Blender, to the film's bar
Lane: the 3070, a review
What reads flat today: the glyphs have one value, nothing has an edge, and there is no base. One run gives the still plate, the LED sprite, the strobe pane and the fed edges, so that Asset check gets one row.
Done when: beside film still 03 and reference 17 at the same size you can count twelve top edges, see into the slot and name the light in the base's lacquer; one LED sprite added 38 times gives the lit sill of the board; Asset check and Lead · Design say yes.
- Done: no

### 6. First build
Lane: a build slot, the 3070
Done when: `mod.rs` draws the board in all states with no scaffold, the light-guide numbers and rev states have unit tests, the matrix row lists every field used, and the direction check is posted.
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the blind read passes, the flash audit passes on the held limiter and `diff` shows the strobe inside its pane, the gear's top half passes the blur gate, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review and panel
Lane: a review, a panel seat
Done when: every closing line is answered, orch-liquid-glass has run the gate and the six-lead panel, and each confirmed finding is fixed.
- Done: no

### 9. Merge
Lane: a build slot, WSL goldens
Done when: rule 16 holds on one head and `MERGED LumenEtch` is posted.
- Done: no

### 10. Compact layout for tight binnacles
Lane: Penpot, a review, a build slot, WSL goldens
It has its own board and R0 (shared rules, section 6), and items 1 to 9 do not wait for it. Set its scored lines in screen pixels, not in layout units: at half size a 3 px line would be 1.5 px and shimmer.
Done when: its R0 has passed, `mod.rs` draws it, the glance gate passes at its size in the car, and, if it lands after the merge, the change panel has passed.
- Done: no

## While you wait

- Write `stack.rs`, with no `Painter`: the view from the driver's eye (755 px above the anchor, 1,892 px away), the loss through the sheets in front, the fan share F. Its tests: 3 px a sheet at the gear window's top edge, 0.419 behind eleven sheets, F 0.5 above the last LED and 0.10 at 0.57 of the height.
- Write `sill.rs`: 19 pairs closing on the gear, the front pair's share, shift, limiter and breath. Its tests: a low-rev car, a high-rev car, an EV, top gear with no shift cue.
- Write the recipe `lumen_etch.rs` in `tools/asset-forge/src/recipes/` from the Blender plan. It renders once v1r4 has passed.
- Measure reference 09: how far up its three hot spots reach before they merge, against 0.553 of their spacing. The LED sprite follows that picture.
- Lay out the FG1 sheet at one scale: film still 03, references 01, 09 and 17, and an empty place for our crop.
- List the departures in RESEARCH.md: an even glow, no dark crossings, a capped veil, every numeral on one spot, LEDs in place of lamps.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Is the cut line 1 px, as the design review asks, or 3 px? The catalog allows no engraved line under 3 px | Lead · Design, at R0 | 2026-12-22 |
| Units and offsets of tyre temperature and slip | a run in the real game | 2026-12-01 |
