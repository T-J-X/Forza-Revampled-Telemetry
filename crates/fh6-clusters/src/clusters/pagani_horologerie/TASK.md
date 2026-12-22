# PaganiHorologerie: task

## Now

- Stage: the final render of plate v7.12 and its sprites
- Boards v4.0 and v4.1 passed R0 on 2026-12-22 (Lead · Design, 07:30 and 11:19 UTC; orch-hypercar 11:16). Lead · Design's four answers of 12:35 (the fork with a lit blade; the red end as print at 0.17, lit at the shift; blank almonds; Outfit on the screen) are on board v4.2, on Penpot and in the code.
- Eleven look tests of plate v7 in Blender (`D:\FH6\dashes\pagani_horologerie\renders\2026-12-22_look-v7\` to `-v7k_lips\`; exposure -4.5 stops, gain 9.6, knee 0.42, cap 0.75), each laid beside the photos. v7.8 took the crossbar, the button, the visor, the porthole's plate and the pads from A1, A4, A5, A7, A10, C2, C3 and D2. v7.9, the first full render, turned the silver centre shallower, so its fan stays under the knee, rounded the crossbar's light, cooled the hub and blasted the porthole's plate; it passed `asset-forge gate`. At 3x beside the photos it still showed rings on the silver, bright lines on grey instead of dark cuts in light metal, a hard edge round LIFTER and SOFT and a coarse blast. v7.10 put three of them right, but its lines came out too faint and its silver too even for the gate: v7.11 has the lines as measured on the car, one by one, a fine grain in the silver and a lighter hub, but one light key stood 0.03% over the gate's limit for even tone, and at 3x the milling macro showed as flat tiles: v7.12 reads the macro on a smooth curve and has a slightly coarser grain. The lips round the screen and the windows were lit evenly all round; look tests 10 and 11 gave them the car's shape: a narrow bright edge on one side and in the corners, dark on the others.
- The milling macro (ComfyUI, seed 40221) is sound: `tile-vet`, `check.py tile` and A12 beside its own SDXL base.
- The code follows board v4.2. Trip comes from `Signals::trip`. GitHub run 51086251233 on `cba00e87`: green but for `every_ledger_file_exists_at_its_size`, which waits for the final sprites.
- Needs: the 3070, Penpot, a build slot, WSL goldens, a panel seat.

## Next action

The final render: `D:\FH6\dashes\pagani_horologerie\renders\2026-12-22_final-v7.12\run.cmd` on the local lane, with merge priority. Then FG1 to FG12, A1 to A12 at 3x, `asset-forge gate`, `check.py plate`, the sheets beside A1, B1, D1 and the film stills at one size, `hardware::PLATE_LIGHT` from the master, board v4.3 on the new plate, the row for Asset check and the stage 4 request to Lead · Design.

## Left, in order

### 1. Board v4.3, compact board and housing
Lane: Penpot, a review
Board v4.2 shows the needle, the porthole and the red end as on the car and the car's screen, in nine states; v4.3 is the same board on the final plate. The 1200 x 540 compact board and the housing follow from the same numbers after the merge (no dash waits for them); the compact board also shows Outfit, as Lead · Design asked.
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

- **The evidence:** the sheet for stage 4: A1, B1, D1 and film stills 02, 03 and 07 at one size, with plate v7.12; the FG1 to FG12 answers; the ten gate answers and IM1 to IM12 in `HANDOVER.md`.

## Open questions

None. The four that stood here were answered on 2026-12-22 (see "Now"); the mph face stays ours, because no photo of a US car shows a readable numeral.
