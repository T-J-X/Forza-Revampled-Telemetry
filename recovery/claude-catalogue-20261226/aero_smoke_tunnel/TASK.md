# AeroSmokeTunnel: task

## Now

- Stage: board
- Board r2 was answered on 2026-12-22: HOLD, narrow (Lead · Design, `D:\FH6\dashes\aero_smoke_tunnel\boards\r2_review_orch-reviewers\FINDINGS.md`). The tube that runs to the gear is the rev form. Smoke, strobe, car, print and place went back. The plates for the car, the nozzles and the frame may start now.
- The build chat is at work on r3. On 2026-12-22 it posted five P2 drafts between 08:33 and 10:20 UTC: the new smoke beside r2's, the compact layout in the GT-R's opening, the slide drawn from `flow.rs`, the cruise frame with the logo at its true shape and heavier numerals, and the limiter frame, whose strobe box is 38 px. Its scripts are in `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\r3\`, and the frames in `D:\FH6\dashes\aero_smoke_tunnel\renders\2026-12-22_look\`.
- The first Blender plate, look test 1, was posted at 10:57 UTC in state 02 (`draft3\cockpit_s02_cruise_crop.png` there). The chat's own verdict: the car is lit flat, the glass is grainy, the background is grey where it must be black; look test 2 is to mend that. Seen on it too: the taps on the glass, 36 bright bars on the turntable, and the closed line of smoke round the car.
- The branch stands at `6bc5e0ae` (2026-12-22 10:39 UTC), pushed, with draft pull request #188. It holds `flow.rs`, the smoke's maths, with 13 tests; the recipe of both layouts with 10 tests, the same parts as `scene.mjs`; the reuse gate; and four new reference photos (R12 to R15). On `main`: the shared scaffold, its four goldens and an empty recipe.
- Read on the r3 draft (2026-12-22): threads 2.5 to 2.8 px wide at half height and 0.31 to 0.33 bright at the tips, 3.5 to 8 px near the bottom; the tube at 0.46 in cruise; the frame ends at y 2074, inside the envelope.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from the local copy of `claude/dash-aero-smoke-tunnel-d67de8` at `9159a865`, and on 2026-12-22 against r2's answer, the r3 drafts and `6bc5e0ae`. The old ones are in `D:\FH6\dashes\aero_smoke_tunnel\archive\pages_2026-12-21\`.

## Next action

Put the car-shaped map into `flow.rs` (five numbers and the formula in SKILLS.md), print the parcels with its `dump_threads` test, delete the push (`show()`) from `smoke.mjs`, and draw `s02` and `s04` again. It needs no lane, so it fits beside look test 2. Proof: beside the car no thread bends more than 3° within 10 px; today it is 13°.

## Left, in order

### 1. The smoke of r3
Lane: none
Five faults stand in the draft: the kink beside the car's corners (the next action); a closed line of smoke round the whole car; two threads that begin in mid-air in a slide; a fade to 40% over the last 38 px; 30% more smoke at the bottom than left the tubes. Commit the result on the branch. Ruled for this smoke:
- Every lip has a row of tubes, and the side that faces the wind blows: above 62° of slip, and in reverse, a rake in the top lip cannot feed the car (Lead · Design, 2026-12-22, no. 250).
- The smoke joins the tube's amber. At the shift the lamp of the window turns amber, and smoke has the colour of its light. The smoke is then at least as bright as in the build-up, steady, and goes with `limiter_held`. The tube alone shows how far the revs are (Lead · Design, 2026-12-22, no. 252).
- A thread's width is read at half height. The draft's 2.5 to 2.8 px at the tips and 3.5 to 8 px near the bottom lie on the photo, and the photo wins over the 3 to 4 and 10 to 14 px of r2's answer (Lead · Design, 2026-12-22, no. 254).
- The brief stands: the air turns and the car stays upright, so that the driver reads the slip against their own car. That a real tunnel turns the car does not change it (Lead · Design, 2026-12-22, no. 256).

Done when: all five are gone on `s02`, on `s04`, on a slide past 62° and in reverse, shown at 1:1 and 3x beside the photo and posted as P2.
- Done: no

### 2. Ceiling and plates, in one booking
Lane: the 3070, a review
Before look test 2: take the eleven taps off the glass, set a row of nozzles in every lip, cut the turntable's scale in, and mend the three faults of look test 1. The rev tube is the tunnel's manometer, not the smoke manifold: a column with a level, a hollow head and a cut scale. The eleven nozzles get their own feed inside the lip, so nothing hangs on the tube any more (Lead · Design, 2026-12-22, no. 251). The window is 814 to 862 px wide, in place of the 980 agreed on r2, to make room for the logo and larger print, and the recess is black in place of grey panels (Lead · Design, 2026-12-22, no. 255). Shape the saloon and the SUV that the spec asks for beside the supercar. In the booking make the ComfyUI ceiling first, because metal and glass mirror it. Then render frame, nozzles, turntable, the cars and their cut-outs in one go, with three light keys. The recipe on the branch holds the same scene: make each change there too, so that the masters come from `asset-forge`. Send Asset check one row with every path and the answers to FG1 to FG12.
Done when: every master passes Asset check, and the FG1 sheet shows the frame beside `03-black-titanium-G04621.png` and the nozzles beside the photo of a real tube fitting (R14 in the branch's `RESEARCH.md`, which found no close photo of a whole rake).
- Done: no

### 3. Board r3, one round with everything in it
Lane: Penpot, a review
One request asks for R0 and for the stage 4 look at the plates. The board holds:
- the draft's seven states with the plates in them at 1:1, a slide past 62°, reverse, the gear change in three frames, and the compact layout in its 1200 x 540 box (gear cap 168 or more, speed 84, any other figure 42, a thread 2.5);
- the tube's light. The lit column is the live reading, so it may stand at up to 0.50 at idle and in cruise; the draft's 0.46 is fine. It is full from the shift zone on and needs no climb to 0.65 before that. The empty tube stays at 0.20 or less (Lead · Design, 2026-12-22, no. 253);
- the box of all pixels that differ by more than 12 between `s03c` and `s03d`, 42 px at most; shift and limiter still apart at 960 x 540 and in grey;
- a figure for the tick at 8 beside the gear: the scale's figures stop at 7;
- three numbers in the request (orch-psychedelic, 2026-12-22 11:12 UTC): the strobe box, 42 px at most; the light of the shift frame against the limiter frame, the shift brighter; that the logo is the car's own file;
- print at 2.5:1 or more, by size and weight, not by light;
- the brand's real logo, readable at 1:1: at 180 px wide the Porsche wordmark is 13 px high;
- threads of three strands, which the dash can draw: the draft has nine to a thread, about 7,500 pieces.

Done when: `FINDINGS.md` for r3 says R0 PASS and says yes to the plates at 1:1.
- Done: no

### 4. First build
Lane: a build slot, the 3070
The smoke's maths costs 13 to 45 µs a frame (the chat's timing). Measure the drawing of the threads first, against 0.5 ms of GPU and 0.3 ms of CPU for the whole dash; if it costs too much, use fewer strands and longer pieces.
Done when: `mod.rs` has no `Scaffold::new`, the section 4.2 values are green tests, the threads fit both budgets, and the 4K render, posted as P6, matches the passed board in every state.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Threads that stand still count as static parts: 0.35 at most, with their p95 at most 0.20.
Done when: idle is still in `visual-review motion`; `visual-review static` holds the caps; the flash audit passes on the held limiter and on the gear change; `dash_gates`, the live bench and the goldens (twice on WSL lavapipe) pass; the yaw sign is confirmed in the game or named as open.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
Done when: every closing line is answered, orch-psychedelic has run the six-lead panel, each confirmed finding is fixed, and `MERGED AeroSmokeTunnel` is posted.
- Done: no

## While you wait

- Write the function that fills `Air` and the drift from `Signals`, with its tests: `omega` over the true speed, the drift held at 880 px/s, nothing moves at rest, the same picture at 60, 120 and 144 Hz.
- Write the tube's logic as a type of its own: level, light by revs, lens. Its tests: RL4 to RL10 and RL15 to RL17, at limiters of 4,500 and 18,000 rpm among others.
- Bring the changes of the table in SKILLS.md into the branch's `scene.rs`, each with its test: no taps on the glass, a row of nozzles in every lip with their feed inside it, the turntable's scale cut 1 px deep in place of its bright bars, a floor under 0.003.
- Read the plan outline of a saloon and an SUV from their makers' drawings, shape them as `car.mjs` does, and fit the map's five numbers to each: the spec gives three cars by class, r3 has one.
- Add `settle` to the `cost_of_a_frame` test of `flow.rs`: about 95 steps fall into one frame when the dash comes back.
- In the built-in browser, measure the [Schlörwagen model in smoke](https://www.dlr.de/en/images/2011/2/schloerwagen-flow-image_1835/): how many thread widths the nearest thread stands off the body.

## Open questions

None.
