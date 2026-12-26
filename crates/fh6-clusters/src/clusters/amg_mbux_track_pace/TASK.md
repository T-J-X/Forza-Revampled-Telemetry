# AmgMbuxTrackPace: task

## Now

- Stage: board v3.3, before the plates.
- No place yet: eight dashes are at work and this is not one of them (`orchestrators\BRIEFING.md`, section 1; line 6 of `ETA-ALL-DASHES.md`). Lead · Efficiency rings this chat when a place is free. Nothing of this dash waits in a lane, and no seat is held.
- On `main`: the scaffold only. On the branch: no dash code either; the asset recipe, the telemetry fix in `spec.md` and the documents, on the `main` of 2026-12-22 (merge `7145bcb7`). No texture or plate has been made: the job of 2026-12-16 gave up waiting for the card and ran nothing.
- Lead · Design passed board v3.2 (R0) on 2026-12-16 11:41 UTC. Before that, orch-supercar passed v3.1.
- orch-supercar, 2026-12-22 17:10 UTC: board v3.3 comes first, and the whole Blender job waits for it. The two textures do not wait.
- Why a v3.3: a check against the photos on 2026-12-21 found faults on v3.2 that the Blender plates would copy. The G marks miss their rings, the grooves cut the cells' light, and the road and the walls are lit from the wrong side ([AGENTS.md](AGENTS.md), "Who you are").
- Two more faults, found on 2026-12-22 against that day's shared rules ([section 4](../AGENTS.md), lines 2 and 3): the shift on v3.2 is white, and the limiter's pill is lit at the shift.
- GitHub's check of `7145bcb7` is all green (run 51152981436, 2026-12-22): fmt, clippy, the tests, the recipe's four among them, and the build of `asset-forge`. The recipe itself has never run.
- Seen on the board: no car logo and no TJX name. Item 1 puts that right.
- Needs: Penpot, then a review, then a build slot, then the 3070, then a build slot, then WSL goldens, then a panel seat, then TJX.
- These pages were rewritten on 2026-12-21 from `7147aa6c`. The old ones are in `D:\FH6\dashes\amg_mbux_track_pace\archive\pages_2026-12-21\`.

## Next action

Copy `gen_v3_2.mjs.txt` into a new folder `boards\v3_3\` and correct it as item 1 says, the G-meter first. A sheet of photo 12, v3.2 and v3.3 at one scale, with 0.5, 1.0 and 1.5 g fed in so that each mark lies on its ring, proves it. Nothing has to be asked first: finish every line of item 1, then file one request with orch-supercar and Lead · Design together. It needs no lane until the board goes on Penpot.

## Left, in order

### 1. Board v3.3, everything in one round
Lane: Penpot, a review
Draw the cockpit and the hood, four states each (the compact layout is item 9):
- the G-meter with one scale, four figures, white until a peak, and 120 radial lines lit from below;
- the lanes move, the rev form stays. Put the vanishing point 100 to 120 px above the cells in place of 308: the road then opens to both bottom corners and runs out under the side pages, as on photo 12, and each strip of light follows its own lane down from its cell. Lines under the side pages fade so that no figure stands on one. Show it with v3.3, beside photo 12 (Lead · Design, 2026-12-22, no. 171);
- the road lit from its front edge, its grooves between the cells, the walls lit toward the road, rails and the gear's image on the road (SKILLS.md, "Motion plan");
- a logo zone centred under the road's front edge, where the real screen has its wordmark (photos 04, 11 and 13): 336 x 54 px, so that `logo::fit` leaves the Porsche wordmark 22 px high (the 220 x 44 of `RESEARCH.md` 11.6 leaves it 14). The front edge comes up about 34 px for it. In the hood it goes under the timing column;
- Power, Gas and Brake in the room that the fifth figure leaves;
- the gear without its `M` (ruled on 2026-12-22);
- the shift in the family's `#978DFC` in place of white, brightened along its own hue, never towards white. It stands 24 degrees of hue from the ice blue of stage 1 and is no brighter (0.33 against 0.36), so show the two side by side at 960x540 and without colour. No photo here shows the real page at its shift point. Photo 09, at speed in 4th gear, has walls and rev scale in orange-red, close to our stage 3; name that in the request;
- the limiter's pill dark until the limiter, also at the shift, where v3.2 lights it.

Done when: v3.3 is on Penpot beside photo 12 and v3.2, posted as P1 with its CHECK table, and orch-supercar and then Lead · Design say yes in one request.
- Done: no

### 2. Floor and map glass
Lane: a build slot, the 3070, a review
Neither texture depends on v3.3. The seam fix of the ComfyUI tiles (PR 194) is in the branch, and nothing was made before it. Queue the `--only textures` half of the recipe, with a `--wait-minutes` longer than the 240 of 2026-12-16; the job counts as done only when the last line of its log says so. Then `asset-forge tile-vet` on both, with the 1024 px base beside each master at 1:1 (check A12).
Done when: both masters are in `masters\` at 4096 px, a contact sheet and a 1:1 crop are posted as P3, and Tools · Asset check passes them.
- Done: no

### 3. All plates in one Blender job
Lane: a build slot, the 3070, a review
After v3.3 passes: the road slab for each view, the walls, the seat and the dome, with the four changes under "Before the render" in SKILLS.md. One sheet serves both checks: photo 12, a film still and our plates.
Done when: every key measures p95 at most 0.20 and highlights at most 0.35, the key's glint on the dome passes 0.10 over black, no part on the sheet reads flatter than in photo 12, P4 is posted with a 1:1 crop, and Tools · Asset check and then Lead · Design (stage 4) pass it.
- Done: no

### 4. First build
Lane: a build slot, the 3070
Every view of v3.3, from the modules written while waiting: G scale, timers, trail, map.
Done when: the code draws v3.3, and tests cover the G marks on their rings, the quarter mile (402.336 m), 60 mph crossings between packets, braking 100 to 0 km/h at 1.2 g in 2.36 s, a lap that closes within 15 m and 30 degrees, and a reset on a jump over 100 m.
- Done: no

### 5. Check C in the real game
Lane: TJX
World position and the lap fields against a real lap. It can happen on any day, and the merge does not wait for it.
Done when: `HANDOVER.md` says which fields were verified, with the recording; until then `TRAIL` and the timers stay.
- Done: no

### 6. Direction check
Lane: the 3070, a review
Done when: the 4K renders of every view stand beside board v3.3 and photo 12, posted as P6, and orch-supercar says yes.
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the flash audit passes on at least 21 limiter frames, stages 1 and 2 differ in the colour-vision and luminance views, the shift cue stays off in top gear, the live bench is inside the budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every closing line is answered, orch-supercar has run the six-lead panel, each confirmed finding is fixed, and `MERGED AmgMbuxTrackPace` is posted.
- Done: no

### 9. Compact layout, after the merge
Lane: Penpot, a review, a build slot, the 3070
Drawn new in the 1200 x 540 box, with its own board and R0 ([shared rules](../AGENTS.md), section 6).
Done when: its board has its R0 and the code draws it where the full layout does not read in the car's binnacle.
- Done: no

## While you wait

- Bring section 11 of `RESEARCH.md` over: `git checkout d5aa8881 -- crates/fh6-clusters/src/clusters/amg_mbux_track_pace/RESEARCH.md`. Correct its "total" under the G-meter. Add the rings: photo 12, centre (277, 727), 49, 83 and 112 px; photo 11, centre (340, 709), 41.5, 72 and 97 px. Add a section "Housing in the wheel delete".
- Write `gscale.rs`: g to radius for rings, marks and dot. Its tests: 0.439 R at 0.5 g, 0.738 R at 1.0 g, R at 1.5 g and above.
- Write `timers.rs`: the acceleration and braking runs, with the numbers of `RESEARCH.md` section 4 as its tests.
- Write `trail.rs` with the heading from lateral G. Its test: 1 g at 30 m/s comes back to its start after 19.2 s, on a circle of 91.7 m radius. Then change the Telemetry line of `spec.md`, which takes the trail from steer.
- Change the recipe: glass over a black card, the seat apart, the walls turned round, the road slab with its corner test, `knee_static`.
- Measure photos 04, 07, 08 and 09: delta box, lap time and gear against the height of the screen. Lay them beside our right column as the sheet for item 6.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does a finished lap stand for 2 s (the brief) or 5 s (`LAP_HOLD_S` in `common::lap`)? This chat takes 5 s, the shared one, unless orch-supercar says otherwise. | orch-supercar | asked on 2026-12-22 |
| When can TJX drive one lap for check C? | TJX | 2026-12-16 |
