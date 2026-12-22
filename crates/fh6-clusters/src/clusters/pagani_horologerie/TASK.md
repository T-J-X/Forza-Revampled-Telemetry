# PaganiHorologerie: task

## Now

- Stage: plate v7.12 at Asset check and at stage 4 (Lead · Design)
- Boards v4.0 and v4.1 passed R0 on 2026-12-22 (Lead · Design, 07:30 and 11:19 UTC; orch-hypercar 11:16). Lead · Design's four answers of 12:35 (the fork with a lit blade; the red end as print at 0.17, lit at the shift; blank almonds; Outfit on the screen) are on the board and in the code.
- Plate v7.12 is final: rendered in three lights with all its sprites after eleven look tests, each laid beside the photos (their results are in [HISTORY.md](HISTORY.md)). The milling macro (ComfyUI, seed 40221) is sound: `tile-vet`, `check.py tile` and A12 beside its own SDXL base.
- Board v4.3 is v4.2 on that plate, with a tenth state: the car's last gear.
- The code follows board v4.3 in every light level, and the final sprites are in.
- Needs: a yes from Asset check and Lead · Design, then the 3070, a build slot, WSL goldens, a panel seat.

## Next action

While the plate is judged: the review set on the head (section 4), with the frozen expectations and one cold reviewer. Then the handover on the new evidence and the request for gate round 3.

## Left, in order

### 1. Board v4.3, compact board and housing
Lane: Penpot, a review
Board v4.3 shows the needle, the porthole and the red end as on the car and the car's screen, in ten states on the final plate. The 1200 x 540 compact board and the housing follow from the same numbers after the merge (no dash waits for them); the compact board also shows Outfit, as Lead · Design asked.
Done when: the ten states are on Penpot page 07; the needles lead the figures at the squint in all four states; the compact board has R0, with the gear at least 168 and the speed at least 84 units high; `RESEARCH.md` has "Housing in the wheel delete" and Orchestrator · Scrim & dash fit says yes.
- Done: no

### 2. Plate v7 in the light finish with all its sprites, in one job
Lane: the 3070, a review
The ComfyUI macro comes first (`MILLING`, seed 40221: blasted aluminium without grooves, so it serves the upright lines), then Blender: the plate, its brow with the car's rounded ends, wheel, cap, cover, fork and hub. The levels of R0 and what read flat in v6.1 stand in the Blender plan ([SKILLS.md](SKILLS.md)). Send macro, plate and sprites to Asset check in one row.
Done when: beside A1, B1, D1 and the film stills at one size no part of the plate reads flatter; every median is inside R0's levels; Asset check says PASS on all of them (with the LIFTER fillet crop it could not assess on v6.1); Lead · Design says yes at stage 4. The four shared ledgers stay out of the commit.
- Done: no

### 3. The code, in one build
Lane: a build slot, the 3070
Written: the fork and its lit blade with their shadows, the peak hold on the limiter's bounce, `no_shift_cue`, the lines round the gear, the speed in figures, the bars, the measured scales with mph as the default, the car's porthole, the screen's type and colours, the limiter style, Face light, the sweep, the red end as print, `limiter_held` for everything but the tip, with tests at 3, 5 and 8% bounces at 8 Hz. `hardware::PLATE_LIGHT` is measured on the final plate (p95 0.44, brightest 0.74). The housing comes after the merge.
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

- **The evidence:** the ten gate answers and IM1 to IM12 in `HANDOVER.md`.

## Next round

Ideas that hold no merge:
- the 1200 x 540 compact board and the housing (Scrim & dash fit);
- a button and lobe at the car's full size, if the cockpit envelope grows (they are 0.71 of it now).

## Open questions

None. The four that stood here were answered on 2026-12-22 (see "Now"); the mph face stays ours, because no photo of a US car shows a readable numeral.
