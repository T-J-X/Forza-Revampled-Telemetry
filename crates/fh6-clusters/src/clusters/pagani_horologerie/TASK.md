# PaganiHorologerie: task

## Now

- Stage: plate v7, the last look test before the final render
- Boards v4.0 and v4.1 passed R0 on 2026-12-22 (Lead · Design, 07:30 and 11:19 UTC). orch-hypercar said yes to v4.1 at 11:16 with one fix, the porthole; it is in the recipe, the code and board v4.2.
- Lead · Design answered the open questions at 12:35 UTC: the hand as a fork with a lit blade; the red end of the rev scale as print at 0.17, lit at the shift, without the dim band; both almonds, blank, 1 px proud, with a fine line round the edge; Outfit for everything on the screen. All four are on board v4.2 and in the code.
- Board v4.2 (`D:\FH6\dashes\pagani_horologerie\boards\v4.2\`, `gen52.mjs`, nine states) shows the metal of the fourth look test. `check.py board`: yes. At the blur gate every zone passes in every state.
- Look tests of plate v7 in Blender: `D:\FH6\dashes\pagani_horologerie\renders\2026-12-22_look-v7\` to `-v7d\` (exposure -4.5 stops, gain 9.6, knee 0.42, cap 0.75). The fourth has the body at 0.22 to 0.31, the silver at 0.30 to 0.35 and the printed ring at 0.02.
- The dash code follows board v4.2. `limiter_held` is in, with the bounce tests.
- The tile fix is on `main` and in this branch, so the milling macro (seed 40221) can be made.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.

## Next action

Look test 5 with the built `asset-forge` (`--only look`): the milling macro first (`tile-vet`, then its middle and seams by eye), then every scene at 64 samples. Judge the turned faces, the collar's foot, the brow's claw and the LIFTER pad against the photos. If all four are clean: one final render of the plate and its sprites, FG1 to FG12, A1 to A12, `check.py plate` and `tile`, then the row for Asset check and the stage 4 request to Lead · Design.

## Left, in order

### 1. Board v4.2, compact board and housing
Lane: Penpot, a review
The nine states show the needle, the porthole and the red end as on the car, the real metal and the car's screen. The 1200 x 540 compact board and the housing follow from the same numbers after the merge (no dash waits for them); the compact board also shows Outfit, as Lead · Design asked.
Done when: the nine states are on Penpot page 07; the needles lead the figures at the squint in all four states; the compact board has R0, with the gear at least 168 and the speed at least 84 units high; `RESEARCH.md` has "Housing in the wheel delete" and Orchestrator · Scrim & dash fit says yes.
- Done: no

### 2. Plate v7 in the light finish with all its sprites, in one job
Lane: the 3070, a review
The ComfyUI macro comes first (`MILLING`, seed 40221: blasted aluminium without grooves, so it serves the upright lines), then Blender: the plate, its brow with the car's rounded ends, wheel, cap, cover, fork and hub. The levels of R0 and what read flat in v6.1 stand in the Blender plan ([SKILLS.md](SKILLS.md)). Send macro, plate and sprites to Asset check in one row.
Done when: beside A1, B1, D1 and the film stills at one size no part of the plate reads flatter; every median is inside R0's levels; Asset check says PASS on all of them (with the LIFTER fillet crop it could not assess on v6.1); Lead · Design says yes at stage 4. The four shared ledgers stay out of the commit.
- Done: no

### 3. The code, in one build
Lane: a build slot, the 3070
Written: the fork and its lit blade with their shadows, the peak hold on the limiter's bounce, `no_shift_cue`, the lines round the gear, the speed in figures, the bars, the measured scales with mph as the default, the car's porthole, the screen's type and colours, the limiter style, Face light, the sweep, the red end as print, `limiter_held` for everything but the tip, with tests at 3, 5 and 8% bounces at 8 Hz. Left: `hardware::PLATE_LIGHT` measured on the final plate; the housing.
Done when: the render matches the board in every state; every test passes on GitHub on the head; in top gear the shift look stays off and the limiter still shows.
- Done: no

### 4. Verify on one set of renders
Lane: the 3070, a build slot, WSL goldens
One `preview-export` of the head feeds every check: the squint, the flash audit, `static`, the photo sheet and a new blind read. On v6.1 the blind read (seed 2216) got the gear right on 14 of 14 frames.
Done when: the needles lead in all four states; the flash audit on `held_sequence` frames 45 to 71 finds only the tip's strobe; the blind read, `dash_gates`, the live bench and the workspace gate pass on the head; and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover and hardware gate round 3
Lane: a review
The ten items of gate round 2 are answered in the same file. The dimmed GPU line is written as NOT ASSESSED with its reason.
Done when: orch-hypercar's gate says yes on all twelve lines.
- Done: no

### 6. Panel and merge
Lane: a panel seat, a build slot, WSL goldens
Done when: orch-hypercar has run the six-lead panel, each confirmed finding is fixed or reported, no hardware gap is left open, and `MERGED PaganiHorologerie` is posted.
- Done: no

## While you wait

- **Photo numbers into `RESEARCH.md`:** the lines (6 px, reference 01), the collar's profile (A3), the porthole, the almond, the screen's type and colours (D2, A7), each with its crop.
- **The evidence:** the sheet for stage 4: A1, B1, D1 and film stills 02, 03 and 07 at one size, with a free place for plate v7; the FG1 to FG12 answers; the ten gate answers and IM1 to IM12 in `HANDOVER.md`.
- **The other movers:** the 25 ms decay of the lines and the hub lamp that lands on 0. Test each at 60, 120 and 144 Hz.

## Open questions

None. The four that stood here were answered on 2026-12-22 (see "Now"); the mph face stays ours, because no photo of a US car shows a readable numeral.
