# PaganiHorologerie: task

## Now

- Stage: board v4.2, with plate v7 as its metal
- Boards v4.0 and v4.1 passed R0 on 2026-12-22 (Lead · Design, 07:30 and 11:19 UTC). orch-hypercar said yes to v4.1 at 11:16 with one fix before the final plate: the porthole (four spokes, one domed cap, nothing over the rim; cover 52, hole 37, wheel 32, cap 9). It is in the recipe, the code and board v4.2.
- Board v4.2 (`D:\FH6\dashes\pagani_horologerie\boards\v4.2\`, `gen52.mjs`) shows the metal of a Blender look test in place of a drawing, and the screen in the car's own type and colours. It asks Lead · Design three things (see "Open questions").
- Look tests of plate v7 in Blender: `D:\FH6\dashes\pagani_horologerie\renders\2026-12-22_look-v7\`, `-v7b\`, `-v7c\` (exposure -4.5 stops, gain 9.6, knee 0.42, cap 0.75: body 0.22 to 0.30). The third one judges the turned faces, the collar's one slim lip and the brow. The same shapes stand in `shape.rs` and `sculpt.rs`.
- The dash code follows board v4.2: Outfit, cream and yellow-green, the porthole, the driver's limiter style, Face light (this dash is on the `supported` list), a start-up sweep at a gauge motor's pace.
- The final plate waits for the tile fix of Tools · ComfyUI (PR 194) on `main`: the milling macro is a 4096 px tile, and every tile made since 11-27 is damaged by the seam repaint (Project Lead, 10:17). `limiter_held` waits for PR 183.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.

## Next action

Take the plate and the sprites of the third look test into `boards\v4.2\assets\`, make the nine states (`make.sh`), run `check.py board` and `visual-review glance`, put them on Penpot page 07, and send Lead · Design the three questions with the photos beside them. Then, once PR 194 is on `main`: merge `main`, build `asset-forge`, make the milling macro and the final plate with its sprites.

## Left, in order

### 1. Board v4.2, compact board and housing
Lane: Penpot, a review
The nine states show the needle and the porthole as on the car, the real metal and the car's screen. The 1200 x 540 compact board and the housing follow from the same numbers after the path to the merge (no dash waits for them).
Done when: Lead · Design has answered the three questions; the needles lead the figures at the squint in all four states; the compact board has R0, with the gear at least 168 and the speed at least 84 units high; `RESEARCH.md` has "Housing in the wheel delete" and Orchestrator · Scrim & dash fit says yes.
- Done: no

### 2. Plate v7 in the light finish with all its sprites, in one job
Lane: the 3070, a review
The ComfyUI macro comes first (`MILLING`, seed 34216: it holds no grooves, so it serves the upright lines as it stands), then Blender: the plate, its brow with the car's rounded ends, wheel, cap, cover, fork and hub. The levels of R0 and what read flat in v6.1 stand in the Blender plan ([SKILLS.md](SKILLS.md)). Send macro, plate and sprites to Asset check in one row.
Done when: beside A1, B1, D1 and the film stills at one size no part of the plate reads flatter; every median is inside R0's levels; Asset check says PASS on all of them (with the LIFTER fillet crop it could not assess on v6.1); Lead · Design says yes at stage 4. The four shared ledgers stay out of the commit.
- Done: no

### 3. The code, in one build
Lane: a build slot, the 3070
Written: the fork and its lit blade with their shadows, the peak hold on the limiter's bounce, `no_shift_cue`, the lines round the gear, the speed in figures, the bars, the measured scales with mph as the default, the car's porthole, the screen's type and colours, the limiter style, Face light, the sweep. Left: `limiter_held` for the band, the lines and the lamp once PR 183 is on `main` (the tip keeps `on_limiter`), with tests at 3, 5 and 8% bounces at 8 Hz; `hardware::PLATE_LIGHT` measured on the final plate; the housing.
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

| Question | Who answers | Since |
|---|---|---|
| The car's red 7 and three heavy red ticks at rest, at 0.17, in place of the dim band that R0 passed? Since board v3.3 this print turns red only at the shift. | Lead · Design, with board v4.2 | 2026-12-22 |
| Both almonds, cut blank? R0 passed the board without them, because the car's name on them would bake in a maker. Board v4.2 draws them blank. | Lead · Design, with board v4.2 | 2026-12-22 |
| The screen in the car's own type and colours: Outfit, cream figures, yellow-green labels, in place of Saira and Titillium, cyan and yellow? | Lead · Design, with board v4.2 | 2026-12-22 |
