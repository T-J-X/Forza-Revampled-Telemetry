# Gt3RsApogee: task

## Now

- Stage: plates
- Board v10.4 passed R0 (orch-supercar, 2026-12-16 10:02), then Lead · Design for plates and code (11:30). Measured on photo 01 on 2026-12-22, its bezel, tick band, ring, needle, hub and pillar differ from the car, and no D line says so (Blender plan in [SKILLS.md](SKILLS.md)).
- orch-supercar on 2026-12-22 07:49 UTC, not answered yet: do not wait for TJX on the two questions of 2026-12-16. The car is the 992.1 GT3 RS, the 992.2 versions are not part of this dash, and the plates for board v10.4 may render once the recipe has gone through FG1 to FG12.
- This page proposes to put the edges right first, on a board v10.5. Asset check holds a plate against the real part (A4 in [the shared rules](../AGENTS.md)), so a render of the recipe as it stands would come back. That order is not agreed: orch-supercar has to say yes first.
- No plate is rendered. The recipe's tests, clippy and release build passed on 2026-12-16. The old exe is gone from the build cache.
- On the branch, not on `main`: board v10.4, the rewritten `spec.md` and `RESEARCH.md` section 12, and the Blender recipe (`68c77d11`). Head `064348c3`, 2026-12-16 17:11 UTC. `mod.rs` is still the scaffold there and on `main`.
- TJX's order "Bugatti finishes today" stopped it on 2026-12-16 17:15 UTC. The Project Lead ended that hold on 2026-12-22: the next action is free to start.
- Needs: Penpot, a build slot, the 3070, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `064348c3`. The old ones are in `D:\FH6\dashes\gt3_rs_apogee\archive\pages_2026-12-21\`.

## Next action

Copy `gen_v10_4.mjs` to `gen_v10_5.mjs` in `D:\FH6\dashes\gt3_rs_apogee\boards\v10\` and give the counter the car's edges from the Blender plan: bezel, wall, tick band, ledge, batons, ring, needle, hub and pillar, the ring and the needle as item 1 has them. It needs no lane until the import into Penpot. The drawn counter laid over photo 01 at the same diameter, posted as P2, proves it. Send that sheet to orch-supercar as the answer to its row of 07:49 and ask whether the render may wait for v10.5. On a no, the same edges go straight into the recipe (item 3).

## Left, in order

### 1. Board v10.5: every visible change in one round
Lane: Penpot, a review
One request to orch-supercar, then to Lead · Design, holds all of it:
- the car's edges, with a D line (D24 and up) for each one that stays off, such as the window's edge at +38 and the short tail;
- the tick stages in the car's 11 px band, with RL4, RL11, RL12 and the strobe box measured again;
- the logo zone on the right screen, where the car shows its own GT3 RS page (photo 05), sized for the wide Porsche wordmark and readable at 1:1. Board v10.4 shows neither the logo nor the name TJX;
- the speedometer in mph on the car's own scale (ruled on 2026-12-22);
- the limiter against Lead · Design's general rule D of 2026-12-22: the piece that flashes stays dark until the limiter, also at the shift point, where v10.4 lights it red;
- the compact 1200 x 540 layout over the GT-R at 1:1;
- the ring, by rule A (section 8 of [the shared rules](../AGENTS.md)) with photo 12 named in the request: one constant yellow round the whole ring, at most 0.50, with the car's ring width and numerals. The fill in the ring then goes and the needle alone reads the revs, so it is white with a dark edge and stays readable at 960x540 where it crosses the yellow. The yes counts with the R0 of this board (Lead · Design, 2026-12-22, no. 153);
- the unlit tell-tales of photo 01 on the face, as dark print at 0.01 to 0.02, no brighter than on photo 01. They never light, and none stands behind the logo (Lead · Design, 2026-12-22, no. 155).

Done when: both pass the nine states and the compact sheet, and `RESEARCH.md` 12.1 names every departure that is left.
- Done: no

### 2. The pillar's grain from ComfyUI
Lane: the 3070, a review
Before the render, because the pillar uses it. It moves to another part if orch-supercar says so.
Done when: a seamless 4096 px height map reads at 1:1 as the moulded plastic on photo 01, with no leather, foil or stripes in it, and P3 is posted.
- Done: no

### 3. The recipe at v10.5, and one render of the whole set
Lane: a build slot, the 3070
Write the recipe while the board is in review. Answer FG1 to FG12 before the render, not after it.
The bezel is blasted satin anthracite with one soft lobe of light and no turning rings: that meets the plate term "machined metal". The fine grooves belong on the black ring inside the dial, lower half, where photo 01 has them; on that photo it is the ring with the numerals (Lead · Design, 2026-12-22, no. 154).
Done when: `tach`, `baton`, `needle`, `hub`, `screen` and `pillar` are in `masters\` with a new date, the caps are measured on every light key, and P4 shows the new `tach` beside photo 02 at 1:1.
- Done: no

### 4. Pass the plates, all in one request
Lane: a review
What read flat on board v10.4: the side screens are navy cards, the bezel a thin grey hoop, the ring a flat yellow fill, the hub a grey ball, the pillar a dark square.
Done when: on one sheet with photo 02 and a film still at the same size none of the five reads flatter, Tools · Asset check says PASS on every key and on the grain, and Lead · Design passes stage 4 on both plate terms.
- Done: no

### 5. First build
Lane: a build slot, the 3070
Replace the scaffold with the counter, both screens, the logo zone, the live data, the motion plan and the compact layout.
Done when: the code render matches the board in all nine states and in the compact one, and P6 is posted.
- Done: no

### 6. The seven items carried from the board
Lane: a build slot
Pointer clipped to the screen; a larger degree sign and the tyre unit settled; majors clearly longer than minors; ring 7 (2.62:1) and "1/min x 1000" (2.69:1) kept above 2.5:1; stages switch on the crossing frame; more room for "N" and "10"; "No lap" at lap time 0 and no fuel row at 0.995 and above.
Done when: each has its test or crop in `HANDOVER.md`.
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: `dash_gates` passes, the needle stays still on the held limiter, only the sector flashes, the bench is under 0.5 ms active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, gate, panel, merge
Lane: a review, a panel seat, a build slot, the 3070, WSL goldens
Done when: every closing line is answered, the orchestrator's gate says yes, the panel has run, each confirmed finding is fixed, the coordinator has the catalog's old brief and target to correct, and `MERGED Gt3RsApogee` is posted.
- Done: no

## While you wait

- Measure photos 02 and 03 as photo 01 was measured: how high the wall, the ledge and the hub stand. The lathe profile needs it.
- Write the recipe's lathe profile and the meshes of needle and baton, with tests: the tip ends below the tick band, the tail clears the window by more than 8 px, the pillar is narrower than the counter.
- Write the counter's logic in a file that draws nothing: scale angle, tick stages and batons with their 120 rpm, limiter sector. Step it at 60, 120 and 144 Hz.
- Write the needle's mover after `porsche_analog/readout.rs`, with its three rules as tests, and the speed scale for mph and km/h, with a test that the pointer stays inside the glass.
- Prepare the evidence sheets: photo 01, photo 12 and the board at one diameter; hub, baton, needle tip and bezel of photo 02 at 4x, each with an empty place for our crop.
- Find the car's own mph scale, its top figure and its steps. A parts shop lists [an mph instrument](https://www.eurospares.co.uk/Porsche/992/2024_%28992-1_GT3_RS_ST%29/PartDiagrams/906-015/Combi-instrument_mph) for this car (seen as a search result, page not opened).

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Is the constant yellow ring right beside photo 12, with the white needle across it (item 1)? The yes is given and counts with the R0 | Lead · Design, in the R0 of board v10.5 | 2026-12-22 |
| Where does the ComfyUI asset go? Proposal: the pillar's grain, if photo 01 shows it at 1:1 (general rule B of 2026-12-22: a surface texture only where a photo shows one). Else a panorama that the gloss parts mirror | orch-supercar | 2026-12-21 |
| Does the game send tyre temperatures in Fahrenheit or Celsius? | a check in the real game (check C) | not recorded |
