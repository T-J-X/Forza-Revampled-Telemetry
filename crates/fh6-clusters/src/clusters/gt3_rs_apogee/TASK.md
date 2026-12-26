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

## Recovered branch checkpoint (historical, not an active ruling)

The current task and latest review rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; earlier completion claims refer only to those earlier research or board stages, and no new visual acceptance is implied.

### Recovered section 1

````markdown
## State on 2026-12-16

Direction: the 992.1 GT3 RS (the car sold with the Manthey Kit; TJX 2026-12-15, RESEARCH.md section 12); `spec.md` rewritten to it. Board v10.4 (`D:\FH6\dashes\gt3_rs_apogee\boards\v10_4\`) answers orch-supercar's R0 of v10.1 (8 items), v10.2 (4 items) and v10.3 (1 item) and passed orch-supercar's R0 (`D:\FH6\dashes\gt3_rs_apogee\review\R0_v10_4\R0.md`); Lead · Design passed it for plates and code (2026-12-16; their plate terms: the side screens read as angled glass, the counter bezel as machined metal). The Blender recipe `tools/asset-forge/src/recipes/gt3_rs_apogee.rs` is cut to v10.4 (light lacquer numeral ring for the Racing Yellow tint, hub r19, needle tail 22 / tip 246, the window's glossy cover with its straight top at +38, screens 840x456, pillar 568x500; the stroke script is dropped, the cluster draws the OFL wordmark, D12); not rendered yet (see Next step). Items 3 to 10 below still describe the superseded spaceflight dash and are re-cut when the board passes.

**Paused 2026-12-16 17:15 UTC** (TJX: "Bugatti finishes today"; resumes at the 12-22 reset or when the Project Lead rings). No queue entry or lock is held. The PNGs in `assets/clusters/gt3_rs_apogee/` are the old v8 plates, untracked: do not commit or use them (copy: `D:\FH6\dashes\gt3_rs_apogee\plates\v8_before\`).

**Next step, exactly:** the recipe's two tests, clippy and the release build passed on 2026-12-16. From the worktree root, render on the local lane: `gpu-lock run --thread Gt3RsApogee --lane local --minutes 90 --wait-minutes 240 -- C:\fh6-targets\gt3_rs_apogee\release\asset-forge.exe --masters gt3_rs_apogee build --set gt3_rs_apogee` (240 is the longest wait; re-queue if it runs out). Then, at 1:1: the screen's bevel p95 at or under 0.20 with peaks at or under 0.35 only on the arc facing the key (G29), one soft reflection, the bezel reads as machined metal, the ring tints to Racing Yellow. Post P3/P4, add the row to Tools · Asset check's `INBOX.md`, then Lead · Design stage 4. Dash code starts only after both pass.

Carried to code from the R0 of v10.1 to v10.4:
1. The speedometer pointer is clipped to the screen, not shortened (its corner touches the glass edge stroke at 171.6–178.4 km/h).
2. The tyre degree sign is drawn larger or bolder; if check C finds °F, the conversion ships with the dash.
3. Majors are about 1 px longer than minors; 1 px does not read, so lengthen them (Lead · Design).
4. Thinnest static print: ring 7 at 2.62:1 and "1/min × 1000" at 2.69:1; the tyre figures keep a 0.49 live margin; gear 7.23:1 at the shift.
5. The stage look switches on the stage flag on the crossing frame, not on the next 100-rpm tick (RL8, RL4).
6. Gear "N" and ring "10" each get a few px more room.
7. Lap and fuel hide rules as RESEARCH.md 12.1 writes them.

## State on 2026-12-15

Direction changed 2026-12-10 (HISTORY.md): the 2023 992.1 GT3 RS cluster; items 3 to 5 below are now the board v8 (Penpot, real vs board), the Blender rev counter (turned dial, bezel, needle, hub, dial print), screen glass and pillar. The ball, cage, transfer plot and docking lights are dropped. Board v8 is with Lead · Design. Branch `claude/dash-gt3-rs-apogee`.

## State on 2026-12-01
````

### Recovered section 2

````markdown
- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.

## Direction since 2026-12-10 (overrides the space theme above where they differ)
TJX: "I was kind of expecting a more modern GT3 RS, like 2023." The target is the 2023 992.1 GT3 RS cluster, recreated and made better (board v8.3, Penpot page `07 · Gt3RsApogee`):
- The analogue rev counter is the hero: 5 at 12 o'clock, 24° per 1,000, a machined bezel, a turned numeral ring, a yellow needle on a silver hub, the GT3RS script on the face, and the navy digital window with speed and gear. It is flanked by two angled glass screens: the Track page (tyre temperatures, fuel) and the Chrono lap page.
- One rev device, the dial's own yellow tick track: lit yellow from 0.75 of `shift_rpm`, hot from 0.93, white-hot at the shift. Live red runs from `shift_rpm` to the limiter only from stage 3, plus a dim static red from the limiter to the top. At the limiter only the shift-to-limit sector changes, as long white-hot ticks on the on phase and red on the off phase; the build-up ticks never change colour. There are no pillar light bars and no filtered glows.
- Dropped: the attitude ball, the gimbal cage, the transfer plot and the docking lights.
````
