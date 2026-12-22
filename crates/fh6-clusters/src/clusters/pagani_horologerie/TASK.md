# PaganiHorologerie: task

## Now

- Stage: plate v8, the same metal in the film's light. Nothing else goes on before it passes
- Plate v7.13 passed Asset check and stage 4 on 2026-12-22 and was taken back the same evening (20:06 UTC): beside TJX's film render its metal is one even light grey sheet, median 0.119 against 0.034 (`D:\FH6\orchestrators\reviewers\film-bar\README.md`). Its shapes, parts, colours, lettering and layout stay passed, and so does board v4.4 with its shift and limiter.
- Lead · Design's answers stand in [AGENTS.md](AGENTS.md): the band stays red at the limiter, the red figure stays at 1.9:1 at rest, the gilt wheel stays.
- Needs: the 3070, a build slot, the goldens on GitHub, a panel seat.

## Next action

Plate v8 (section 2): look tests beside the film render until the answer to "as real?" is yes, then the plate and all its sprites once, Asset check and stage 4. Then board v4.5 on the new plate (`gen55.mjs` is written: the hand's white end has a ridge and two sides), the same hand in the code, and the review set (section 4).

## Left, in order

### 1. Board v4.5
Lane: Penpot, a review
Board v4.4 (passed) shows the needle, the porthole and the red end as on the car, and the car's own screen, in ten states. v4.5 is the same board on plate v8, with a hand whose white end has two sides and a ridge instead of one flat white. The compact board and the housing come after the merge (section 7).
Done when: the ten states are on Penpot page 07; the needles lead the figures at the squint in all four states; Lead · Design says yes to the hand.
- Done: no

### 2. Plate v8: the metal of v7.13 in the film's light, with all its sprites, in one job
Lane: the 3070, a review
The photo decides shape, parts, colours and layout; the film decides light, exposure and depth. No lift after the render; light that changes across every large face; dials deep enough for the collar's shadow; a ridged baton in place of a flat one. The four shared ledgers stay out of the commit.
Done when: at its own size beside the film render the plate is as real, yes or no, with the sheet of `beside_film.py` posted; Asset check says PASS on the plate and every sprite; Lead · Design says yes at stage 4.
- Done: no

### 3. The code, in one build
Lane: a build slot, the 3070
Written: the fork and its lit blade with their shadows, the rest of the rev hand on the limiter, `no_shift_cue`, the lines round the gear, the speed in figures, the bars, the measured scales with mph as the default, the car's porthole, the screen's type and colours, the limiter style, Face light, the sweep, the red end as print, `limiter_held` for everything but the tip, with tests at 3, 5 and 8% bounces at 8 Hz. `hardware::PLATE_LIGHT` is measured again on plate v8, and so are the grounds in `the_lights_give_the_boards_picture`. The housing comes after the merge.
Done when: the render matches the board in every state; every test passes on GitHub on the head; in top gear the shift look stays off and the limiter still shows.
- Done: no

### 4. Verify on one set of renders
Lane: the 3070, a build slot, the goldens on GitHub
One `preview-export` of the head feeds every check: the squint, the flash audit, `static`, the photo sheet and a new blind read. On v6.1 the blind read (seed 2216) got the gear right on 14 of 14 frames.
Done when: the needles lead in all four states; the flash audit on `held_sequence` frames 45 to 71 finds only the tip's strobe; the blind read, `dash_gates`, the live bench and the workspace gate pass on the head; and GitHub's golden run on the same head is green.
- Done: no

### 5. Handover and hardware gate round 3
Lane: a review
The ten items of gate round 2 are answered in the same file. The dimmed GPU line is written as NOT ASSESSED with its reason.
Done when: orch-hypercar's gate says yes on all twelve lines.
- Done: no

### 6. Panel and merge
Lane: a panel seat, a build slot
Done when: orch-hypercar has run the six-lead panel, each confirmed finding is fixed or reported, no hardware gap is left open, and `MERGED PaganiHorologerie` is posted.
- Done: no

### 7. After the merge: the compact board and the housing
Lane: Penpot, a review
The 1200 x 540 compact board follows from the same numbers and shows Outfit, as Lead · Design asked; no dash waits for it.
Done when: the compact board has R0, with the gear at least 168 and the speed at least 84 units high; `RESEARCH.md` has "Housing in the wheel delete" and Orchestrator · Scrim & dash fit says yes.
- Done: no

## While you wait

- **The evidence:** the ten gate answers and IM1 to IM12 in `HANDOVER.md`.

## Next round

Ideas that hold no merge:
- a button and lobe at the car's full size, if the cockpit envelope grows (they are 0.71 of it now).

## Open questions

None. The four that stood here were answered on 2026-12-22 (see "Now"); the mph face stays ours, because no photo of a US car shows a readable numeral.
