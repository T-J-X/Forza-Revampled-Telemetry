# BionicSpaceframe: task

## Now

- Stage: plates
- This dash rests since 2026-12-22 20:50 UTC. It stands in group 4 of `D:\FH6\orchestrators\ETA-ALL-DASHES.md`, and Lead · Efficiency rings the chat when a place is free. The chat holds no job, seat or ticket.
- Written and committed on the branch: the recipe of plate v3, the dash's code in five files, its telemetry row and probe, the race review states, the housing section of `RESEARCH.md` and a draft of `HANDOVER.md`. The casting's shape, finish and light were judged in a preview on the CPU (post of 08:57 UTC), and the recipe follows it (`5d116c45`): skin at roughness 0.58, light from above and left only, webs with thin ends, `RELIEF` 0.02 px. Blender has rendered nothing of v3. `main` holds the scaffold, and the branch's runtime plate is still v2.
- The last result of GitHub on file is all green, for `f883c5c0` (2026-12-22, run 51034658622). Three things came after it and were not compiled on the PC: board v3.2 in the code and the recipe (`a6e018fd`), the merge of `main` (`d28fae01`), and the adoption of the driver's Limiter light setting, the limiter's hold and the app's trip.
- Board v3.2 is on the Penpot page since 2026-12-22 11:31 UTC, eleven states and a spec board (`D:\FH6\dashes\bionic_spaceframe\boards\v3.2\`, ids in `README.md`): board v3 with its lettering, its print and the tyres' light set by measurement. The speed is 88 px high for every value (104 on v3), R and N 212: these two still need Lead · Design's answer (item 3). In the glance test every small text reads at 2.5 to 1 or more except the two nameplates (2.4 to 2.5), which nobody reads at speed.
- Lead · Design passed board v3 (R0) and plate v2 for code (stage 4) on 2026-12-16. On 2026-12-22 at 06:53 UTC they had no objection to plate v3's seven changes, on three terms ([AGENTS.md](AGENTS.md)). At 07:18 Orchestrator · Scrim & dash fit accepted the housing.
- No render job waits any more: the chat took its tickets back at 11:33 UTC, and the programs they used are older than board v3.2. The skin may be made again: ComfyUI's seam fault is repaired on `main` since 12:42 UTC, and the branch has the repair.
- Needs: the 3070 and a build slot, then a Penpot seat, a review, WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 and checked against `44d41e10` on 2026-12-22; the chat brought this one up to date at 20:50 UTC. The old ones are in `D:\FH6\dashes\bionic_spaceframe\archive\pages_2026-12-21\`.

## Next action

First read GitHub's run of the branch's head (pull request 167) and correct what is red. Merge `origin/main`, build `asset-forge` with `work-build.sh`, and ask Lead · Paths & disk to put the dash's folder on the fast disk: the look scenes and the masters are large.

Then give the struts their widths from item 1, 18, 14.8 and 12.2 px, in this order: the board, `masters\casting_preview.mjs`, the recipe (there the links' radii 9.0 to 8.0 and 8.0 to 7.0 become 9.0 to 7.4 and 7.4 to 6.1). Write the look scenes again with `renders\2026-12-22_look-light\dump32.sh`, because the ones in that folder have board v3.2's shapes but the old widths. Then run the Blender look test of plate v3's scene before the full run, in one launch (`look.cmd`), at two values of `RELIEF`: the recipe's 0.02 px and 0.04 px. By a simple shading model they give a grain of about 1 and 2 %, and the real crash rail has 1.9 %. Put the better one, and what the look says about the light, into the recipe. Then let the full run go; delete the `.fp` file beside the old skin first and check the new one with `asset-forge tile-vet`. Proof: one sheet at one size of photo 25, plate v2 and the look, with the grain of the beam's top chord at 2 to 3 % (plate v2's pad: 5.9 %) and a strut's fall from crest to underside at 6 to 1 or more (photo 25: 8 to 1).

## Left, in order

### 1. Plate v3, judged from one render
Lane: the 3070, a review
The struts thin with the force: 18 px at the hub ring, 14.8 at the tyre ring and 12.2 at the module ring, in place of the recipe's 18, 16 and 14 (Lead · Design, 2026-12-22, no. 131).
`img::cap_highlights` runs on the master after Cycles, so cut both caps from the same master: 0.30, which the recipe has, and 0.75, which Lead · Design now allows for highlights on the parts the photos show. Keep the brighter one that still fades before the gear and the speed in the squint view. Write the three terms into the request to Asset check: its own limits (peak 0.35, p95 0.20) would send the plate back.
Done when: Asset check passes every key on those terms; Lead · Design says yes at stage 4 to a sheet beside photo 25 at the same size, with the bond line's luminance, the red-pixel count and the squint view; no part reads flatter than film still 02; the frame's outline for the black glass panel, written in `RESEARCH.md` section 10 on the branch, is confirmed on the plate.
- Done: no

### 2. Code that compiles and proves its maths
Lane: a build slot
It runs while the 3070 is busy: without a plate, `hardware.rs` draws a plain frame. The tests are written. Still to do: move the four tyre numbers with their sockets, because `draw` shifts the rings and leaves the numbers standing. Rule A, the recreation terms in section 8 of [the shared rules](../AGENTS.md), comes with Face light, so metal and print take Real, Dim and Dark from the one shared setting (`common/face_light.rs`); the branch's code has none yet (Lead · Design, 2026-12-22, no. 133). Rule F holds too (Lead · Design, 2026-12-22 12:35 UTC): the shift colour never comes from the car's brand, so check `Palette::shift` on a red and on a white brand.
On the branch since 2026-12-22: the lens follows the driver's Limiter light setting (Strobe, Breath or Steady); the windows, the hexagon, the hub ring and LIM hold through a bounce off the limiter (`Signals::limiter_held`, orch-hypercar's gate R7); the trip is the app's (`Signals::trip`).
Done when: the tests of the recipe and of the dash, `dash_gates` and clippy pass, metal and print follow Face light, and the telemetry row says what `dash_gates` prints.
- Done: no

### 3. The compact frame, and both boards on the Penpot page
Lane: Penpot, a review, the 3070, a build slot
A dash that ships has one 1200 x 540 layout. Here it comes before the merge, not after it as section 6 of [the shared rules](../AGENTS.md) has it: its board can be drawn while plate v3 renders, and both layouts then go through one panel (Lead · Design, 2026-12-22, no. 130).
Board v3.2 is on the page since 2026-12-22 11:31 UTC (ids in `README.md` on the branch). The R0 of board v3 holds for everything that did not change. Send Lead · Design one picture of the speed and of R and N, old beside new: they answer that alone (Lead · Design, 2026-12-22, no. 132).
Bring the board up to plate v3's changes and put the compact board beside it, in one seat and with one request. After its R0 the compact one becomes a second frame in the same recipe and a second layout in `geom.rs`.
Done when: both boards are on `07 · BionicSpaceframe` with their ids in `README.md`; Lead · Design has answered on the speed and on R and N; the compact board has its R0 and the compact plate its stage 4; the gear is at least 168 and the speed at least 84 units high; Orchestrator · Scrim & dash fit says yes to it in the box.
- Done: no

### 4. First render: every state of both layouts
Lane: a build slot, the 3070, a review
The big layout does not wait for the compact plate. One `preview-export` run settles six points at 1:1. The Porsche wordmark (about 10 px high on board v3), a square badge and the name TJX are each readable on the black plate. The tyre numbers sit in the middle of their sockets at 1 g. No lip shows two glints at 0.75 g. The glint reads as light on the strut, not a line over it. No bolt looks painted. The quiet state of board picture 07 is there, or dropped with Lead · Design's yes: the code has none.
Done when: the 4K render matches board v3 with plate v3's changes in all its states and is posted, and each of the six points is a yes with its crop.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the visual review passes, the flash audit passes on the held sequence (27 limiter frames) with nothing but the hub lens flashing, the shift look stays off in top gear, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
Restore the four shared ledgers after each asset build. Fill the draft of `HANDOVER.md` as each value is measured, not at the end. Two answers are a no already, and the handover says why: the five-golden inspection and the reuse inventory were made after the first board (closing line 41, KPR2, KPR3), and v3.1's lettering was committed about ten minutes before its Penpot page had it (v3.2's one minute).
Done when: every closing line is answered, orch-hypercar has run the six-lead panel, one for both layouts, each confirmed finding is fixed or reported, and `MERGED BionicSpaceframe` is posted.
- Done: no

## While you wait

- Make the picture for item 3 from boards v3 and v3.2, the speed and R and N, old beside new, and send it.
- Add two numbers to `D:\FH6\dashes\bionic_spaceframe\masters\measure_plate.mjs`: the grain of its named flat faces (standard deviation over mean, less a 7 px mean) and each bolt head's median over that of the skin beside it. Run it on plate v2 first for the base line.
- Lay out the compact frame in numbers: fewer struts of 28 to 41 units, each ending in a node, the ten windows kept as the only rev display, nothing read under 42 units. Draw it with a copy of `gen3.mjs` over the GT-R at 1:1, and write its tests: inside 1200 x 540 with its 80 px corners, 90 degree crossings, gear and speed at their least height.
- Draw the outline of `RESEARCH.md` section 10 (three rounded rectangles) over the CPU preview at 1:1 and check that every mark lies inside it. Orchestrator · Scrim & dash fit gets it when plate v3 has passed.
- Lay out the stage 4 sheet with an empty place for v3: photo 25, film still 02 and plate v2 at one scale.
- Take `RESEARCH.md` 4.1 and 4.2 from r₀ 150 to board v3's 176 (crossings at 260.7 and 386 px, the start angles on the hub, the strut widths of item 1).
- Answer FG1 to FG12 and RL1 to RL22 from the recipe and the code now, so that the render only has to confirm them.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the game send tyre temperature in °F, as the code assumes? | the real-game check (check C) | not recorded |
| Are the new sizes of board v3.2 right, the speed at 88 px for every value (104 on v3) and R and N at 212? They answer from one picture, old beside new (item 3) | Lead · Design | 2026-12-22, the picture is not sent yet |
