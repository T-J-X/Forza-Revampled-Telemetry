# AmgMbuxSupersport: task

## Now

- Stage: merged, rework
- On `main`: the dash (`41900f12`, 2026-12-01) and the car-aware revs (`fbd98eac`, 2026-12-16). No branch of its own is in work (checked 2026-12-22). The code keeps running while the rework is drawn.
- Passed: the six-lead panel on 2026-12-01; four goldens rewritten on WSL lavapipe for the revs change. GPU 0.28 to 0.37 ms a state on 2026-12-08.
- Not passed: Lead · Design's sign-off. The re-check of 2026-12-08 found 13 of 40 points done, 27 left and 1 step back; issue #110 is open. The F numbers below are its points.
- The revs change passed Lead · Design's R0 on 2026-12-22. The same day the shift and the limiter got a look of their own, on the coordinator's `claude/limiter-look` (PR 222): the ring round the gear, the rim and the gear light white at the shift; on the limiter ring and rim turn red and hold, and one white cell a side flashes. Lead · Design passed it as a board and as frames, orch-supercar's panel looked at both changes the same day, and its points are fixed (`HANDOVER.md`, "Change panel: car-aware revs"). This chat has nothing to build for it.
- TJX sent the fit back on 2026-12-15 ("fit in so badly"). orch-supercar queues this dash after its six active ones.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.
- The dash has no `POSTS.md` and no mailbox file yet (2026-12-22). The first post starts `POSTS.md`: without it Lead · Design and Asset check take no request.
- These pages were rewritten on 2026-12-21 from `origin/main` (`9cdcf267`) and measured against three photos on 2026-12-22. The old ones are in `D:\FH6\dashes\amg_mbux_supersport\archive\pages_2026-12-21\`.

## Next action

Draw the first frame of board v6 in the GT 63 photo's own state: scale to 8, red from the 7 to the last tick, the fire at 4,000 rpm, speed 0. Take a car with its shift point at 7,000 and its limiter at 7,500 or more, so that the scale of item 1 ends at 8 too. Start from `D:\FH6\dashes\amg_mbux_supersport\boards\v5\` and take the values under "Who you are" in [AGENTS.md](AGENTS.md). Lay it beside `gt63_c192_supersport_idle_01.jpg` at 1:1. The sheet, posted as P1, proves it.

## Left, in order

### 1. Board v6, one round with everything the eye judges
Lane: Penpot, a review

One request for R0 holds all of it, so that no part goes twice:

- the cockpit page in four states (rest, build-up, shift, limiter), on a low-rev and a high-rev car, as "The rev limiter" in [AGENTS.md](AGENTS.md) asks. The ring, the rim, the gear and the limiter's red band are built since 2026-12-22: draw them as they are;
- the red as on the photo, from the live shift point to the last tick. The scale then ends no more than 500 rpm past the limiter, so nobody reads spare revs there. The rev-limiter spec has this as an exception under RL15; the limiter mark stays at the limiter (Lead · Design, 2026-12-22, nos. 149 and 281);
- walls, lines, dots, ribs, numbers, rim and floor as under "Who you are". The walls are no brighter than the gear (today 1.0 against 0.9). The Porsche wordmark stands in the logo zone, readable at 1:1 (v5 has an empty box);
- the rim over the 0.20 cap, with the GT 63 photo named in the request: base 0.30, highlights 0.75 through a knee. Lead · Design confirms it with the R0 of v6 (Lead · Design, 2026-12-22, no. 150);
- fixed print, labels and scale figures, at 2.5:1 at the blur gate, which closes F2 and F8 (today mph 2.1, M 2.2, lb ft 1.9, MODEL 1.6, x1000/min 1.5, scale figures 1.7 to 3.4). Live figures keep 4.5:1. The figures the fire has passed all stand at one level (Lead · Design, 2026-12-22, no. 151);
- the floor without lane dashes: they go, because neither the GT 63 nor the CLE 53 has them. The joints and dots of the floor carry the speed (Lead · Design, 2026-12-22, no. 152);
- hills and ground out to 720 px a side, black there, over the dead-front glass pane in the wheel delete, with orch-scrim;
- the compact page in its 1200 x 540 box in the same four states, over the GT-R at 1:1 and the Subaru: gear at least 168 high, speed 84, anything read 42. On the Subaru the full page shrinks to 0.71 and its small live figures read 4.3:1, so the compact page goes there too (Lead · Design, 2026-12-22);
- the G-force page, the engine page and gear 10.

Closes F1, F2, F4, F6, F8, F9, F11, F14, F19, F20 and F22.
Done when: Lead · Design passes R0 with RL4, RL7 and RL18 to RL20 yes, and the blur gate log and the sheet beside the photo are in `review\`.
- Done: no

### 2. One render: rim, floor, lip, ring and hills
Lane: the 3070, a review

One `Scene` with the rows of the Blender plan in [SKILLS.md](SKILLS.md); the same run writes the two dot masks. ComfyUI runs only if the present panorama has no ridge that takes a lit line. One row for Asset check with every file, then one stage 4.
Closes F13, F16, F21, F23, F24, F26, F27 and F39.
Done when: the masters pass Asset check and stage 4 beside the photo and the film's stills, with no seam at 12 o'clock and nothing lit more than 35 degrees up.
- Done: no

### 3. Board and plates into code, on one branch
Lane: a build slot, the 3070

Both layouts and all pages. Two rulings of item 1 change the code: `RevScale` rounds the limiter up to the next full thousand, up to 999 rpm past it, and the floor still has its lane dashes. From the re-check also: the straight top cut near y 1536, the power arc's 1 px steps on the limiter, the colours of floor and arcs. The telemetry matrix names packet fields only (`dash_gates` checks it), so `shift_rpm`, `on_limiter` and `no_shift_cue`, which the kit works out, do not go into the dash's row.
Closes F15 and F30.
Done when: the code render matches board v6 at 1:1 in the four states, the held shift and limiter differ without colour, and on the GT-R the compact gear is at least 72 px and the speed 36 px high.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens

One `preview-export` run with every page and gear 10; the bench active, parked and dimmed; the flash audit on both held runs.
Closes F12 and F40.
Done when: `dash_gates` passes, the GPU stays under 0.5 ms, the goldens match twice on WSL lavapipe, and Lead · Design finds no seam or lighter rectangle at 1:1 in the wheel delete, with the right arc clear of the game's centre screen.
- Done: no

### 5. Sign-off, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens

Answer the re-check's list point by point from the evidence of items 1 to 4, so that Lead · Design reads it once.
Done when: every point of the re-check is yes or has its reason in `HANDOVER.md`, issue #110 is closed by Lead · Design, orch-supercar's gate and the panel have run again, and `MERGED AmgMbuxSupersport` is posted.
- Done: no

## While you wait

- Send the coordinator one row now for what this rework needs in shared code: the knee `img::cap_highlights` on `main` (before item 2), a dither in the kit's last pass (F25), and the four unused prebuild files (F38).
- Write the two dot masks in the recipe: rows that run to the vanishing point, pitch and dot shrinking with depth, and a test for each of the two.
- Work out the scale's end (item 1), the half-way ticks, the ribs and the height of each number as plain functions, with tests over the eight rows of `RESEARCH.md`, "Scale across car specs". The board uses the numbers now, the drawing code calls them after stage 4.
- Correct [RESEARCH.md](RESEARCH.md) from the photos: red from 7,000 on the V8 cars and near 6,400 on the CLE 53; the scale's end at 8,000 on all three; one short tick half-way between two numbers, not one every 500 rpm; the floor line as hot as the upper one; the gate's release at 120 rpm, not 150 (F32); in "Scale across car specs" the scale's end and the red as item 1 has them. Add the frozen feature list that F33 asks for.
- Cut the evidence sheets with `visual-review.exe sheet`: photo beside render for the fire's front, the two lines, the rim and the floor's lip, each at 3x.
- Time the fire on the owner films of `RESEARCH.md`, "Driving frames", frame by frame: how long a press of the pedal and a rev-match blip stay lit. Put the results in the place of the guesses in the motion plan.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| How does the real display behave on its limiter? | research on owner films (`research-scout-lead`) | not recorded |
| When does the rework get its chat? | orch-supercar | 2026-12-16 |
| Is the rim right at base 0.30 and highlights 0.75 beside the GT 63 photo (item 1)? The yes is given; the R0 confirms it | Lead · Design, in the R0 of v6 | 2026-12-22 |
