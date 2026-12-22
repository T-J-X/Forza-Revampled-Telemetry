# FibreOpticCorona: task

## Now

- Stage: board
- On the branch `claude/orch-liquid-glass-d0376d` (PR 93, head `8e469a0c`, 2026-12-15 13:48 UTC): research step 1 and the board records. On `main`: only the scaffold in `mod.rs` and the older research note. No code, texture or render exists.
- Board v1r3 (2026-12-08) came back from the design review of 2026-12-09 with "no" on glass and "fails" on the fibre light. Gear (at least 18.6:1) and speed (at least 7.4:1) passed on contrast. R0 has not passed.
- Measured on v1r3 on 2026-12-22: each lit thread keeps 0.047 to 0.049 from collar to bar, so no knot forms, and all 50 lit tips stand at 0.874. RL18 allows a live reading 0.50 in cruise (note of 2026-12-22).
- Lead · Design ruled on 2026-12-22: the tips are curved and uneven, as on the real lamp, and the separate row of 15 dots goes.
- `boards\v1r4_ref_crop.png` is the mid-cruise frame of v1r3 cut to the envelope, not a new round.
- Its mailbox holds two open rows, the GO of 2026-12-16 09:00 and the RAM limit of 13:55. It has no `POSTS.md` yet (checked 2026-12-22).
- Its own chat has been in the start queue since 2026-12-16 09:10 UTC. The queue is paused for PC memory (1.8 GB free at 2026-12-22 10:11 UTC, `D:\FH6\orchestrators\efficiency\LOG.md`): nothing starts until memory allows.
- Needs: Penpot, then a build slot, then the 3070, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `8e469a0c`. The old ones are in `D:\FH6\dashes\fibre_optic_corona\archive\pages_2026-12-21\`.

## Next action

Draft the v1r4 mid-cruise fan as an SVG and draw it with `%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe render-svg <board>.svg --guide --dash fibre_optic_corona`. That runs on the CPU and waits for no lane. 96 threads leave one mouth 28 px wide at (0, +104), in two layers, and end on a curve, uneven by depth as on the lamp; lit ones stand at 1/25 of their tips and add up (`mix-blend-mode: screen`); tips are at most 0.50, each at its own level. Put the mouth and the row at 1:1 beside the two crops of `05_fantasia_leland_12.jpg` that AGENTS.md names, on one sheet. The sheet shows a knot at half the tips' level, where v1r3 has 0.05.

## Left, in order

### 1. The fan, as a draft
Lane: none
Threads are space curves that turn toward the driver. The first solve (2026-12-22) ends on a level row; since the ruling of that day each tip needs its own height on the curve, so solve again. The first solve: a cubic from (0.29(k + 0.5), +104, -96) to (7 + 14k, -40, 0), arriving along z, with the handles that bend it least. The first thread leaves upright, the last 12 degrees above the level, the others evenly between. Result: tightest bend 73 px, lengths 194 to 734 px, tips reached after 49 to 184 ms, and in the middle of the fan an arc of 16 to 22 px seen from the front. Do not aim a thread straight at its tip: from the front it is then a straight spoke. One pair still crosses, 34 and 35, because each handle was searched alone; tie the handles to a smooth curve over k.
Done when: the draft passes every line under "You send it back when" in AGENTS.md, no thread loses more than 20% by `bend_loss`, none crosses its neighbour outside the mouth, and the unlit fan does not shimmer at 5x.
- Done: no

### 2. Board v1r4, everything on one sheet
Lane: Penpot
One round, so that R0 is asked once. It holds: rest, build-up, shift and limiter as AGENTS.md describes them; a gear "10" frame inside the dome's clear zone; the mouth, the collar and the 37 hexagons; the brake cue; the Porsche logo; and the 1200 x 540 compact layout over the GT-R at 1:1. The full row is 1,354 px wide and does not fit there: draw 28 threads a side at 20 px, 1,124 px.
Done when: the four pictures differ at 960x540 and in grey; nothing above 0.20 rests at idle; the pods and the ghost 888 are gone; RL1 to RL22 are answered; P1 is posted with its row in `POSTS.md`.
- Done: no

### 3. Glass study and R0
Lane: a build slot, the 3070, a review
Done when: an `OpticalGlass` render of the numeral magnified by the gear dome, and of the threads bent at the bar's edge, stands beside the board; the request carries the first three questions below; Lead · Design has passed the round.
- Done: no

### 4. Swept tube and the recipe
Lane: a build slot
The tube does not depend on the board: write it while item 3 waits.
Done when: `geom::tube` is in the hero library with its test (SKILLS.md, Gaps); the recipe builds the cockpit fan and the compact fan from the same curve table as the code; `cargo test -p asset-forge` passes.
- Done: no

### 5. Plates, in one request to Asset check
Lane: the 3070, a review
The faceplate in ComfyUI first (seed 690001, or a computed one), then one Blender job for everything in SKILLS.md, both layouts together. The texture stays a layer of its own, so a BACK on it does not undo the render. What reads flat today: the chrome is a painted grey ring that mirrors nothing, the cells are flat dots, and the threads have no depth.
Done when: the texture tiles and reads as fused cores beside the photos; beside the film's aluminium still and reference 05 at the same size you can name the light in the chrome and see threads in front of threads; FG1 to FG12 are answered; Asset check and Lead · Design say yes.
- Done: no

### 6. First build
Lane: a build slot, the 3070
Done when: `mod.rs` draws the board in all states and both layouts with no scaffold; tests hold the fibre numbers, the wave's arrival times and the rev states; the matrix row lists every field used; the direction check is posted.
- Done: no

### 7. Verify
Lane: the 3070, WSL goldens
Done when: orch-scrim agrees with the housing; the blind read, the flash audit on the wave and the held limiter, and the live bench pass; the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-liquid-glass has run the gate and the six-lead panel, each confirmed finding is fixed, and `MERGED FibreOpticCorona` is posted.
- Done: no

## While you wait

- Write `fan.rs`: the curve table, the polygon for N lit threads, the band between two equal lengths, the glint table, the fixed tip levels. Tests: length, tightest bend, `bend_loss` of 20% or less, no crossing, level spread of 2.5 or more.
- Write `revs.rs`: the lit count with hysteresis, shift, limiter, the leak on the kit's `limiter_held` (no timer of its own), `no_shift_cue`. Test it at limiters of 4,500, 7,000, 7,050, 8,700, 9,500, 12,000, 18,000 and above 20,000 rpm (RL15).
- Bring RESEARCH.md up to date: the turn toward the driver, the mouth, the curved tips and the middle pair in 0.2, 0.8, 4.7 and 4.8, and the section "Housing in the wheel delete", which it lacks.
- Lay out the FG1 sheet with its left half filled: ferrule crop, crown crop, `02-natural-aluminium-G04351.png`, all at one scale. Only our render is then missing.
- Measure on photo 05 how the threads bunch: threads per tuft and the gaps between tufts. It sets the recipe's sideways scatter, which must stay under a third of the pitch so that no thread crosses its neighbour.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May the bundle leave one mouth about 28 px wide at the collar's top, like the lamp's ferrule, instead of round the collar's rim (RESEARCH.md 0.8, board v1r3)? On the rim the threads lie 1.2 deep and no knot forms; in the mouth 7 | Lead · Design, at R0 | 2026-12-22 |
| The tips are curved and uneven now, but RESEARCH.md 0.2 sets them in a straight sapphire bar under the gear. Does the bar follow the curve, or does it go? | Lead · Design, at R0 | 2026-12-22 |
| May the faceplate texture mask the light of the lit cell? At the planned 4% on a 14 px cell nobody sees it, and it is this dash's only ComfyUI asset. By Lead · Design's general rule of 2026-12-22 a panorama that the chrome and the dome mirror may be that asset instead | Lead · Design, at R0 | 2026-12-22 |
| Unit and offset of combined tyre slip, which would spread the G cell | a run in the real game | 2026-12-01 |
