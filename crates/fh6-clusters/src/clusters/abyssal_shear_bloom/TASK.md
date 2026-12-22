# AbyssalShearBloom: task

## Now

- Stage: plates (the first set is rendered and not accepted; board r3 comes before the next render)
- On the branch, not pushed: board r2.1 and the plate recipe (`2b065750`, 2026-12-16 12:54 UTC). On `main`: the shared scaffold, its four goldens and an empty recipe.
- Lead · Design passed board r2.1 (R0, 2026-12-16 09:48). The recipe's 7 tests, clippy and fmt passed at `2b065750`, by the build chat's report.
- Ruling 55 came on 2026-12-22 (a row of 09:33 UTC in the chat's mailbox): the water is the closed forms of the passed board, with no hook in shared code.
- For the restart, orch-psychedelic wrote on 2026-12-22 at 11:12 UTC: do not make the plankton grain yet. The seam step of `texture::make_texture` leaves noise that the upscaler turns into shards; wait until the fix, `claude/tools-comfy-tile-join`, is on `main`. The Blender plates do not wait. Push the branch and open its draft pull request. In the code only the photophore reads `on_limiter`, all else `limiter_held` (PR 183).
- The first plates and the grain rendered on 2026-12-16 at 18:03 UTC. The chat then stopped: on 2026-12-22 its branch and posts had nothing newer. No row went to Asset check, and none is posted. The walls, the lit wall, the lit photophore and the grain are not ready to send.
- Measured on 2026-12-22: the composition of r2.1 stands, but its drawing has faults that plates and code would copy, and the four ports are not drawn at all (item 1). The shared page of the same day also keeps the strobe lamp dark until the limiter, and r2.1 lights it from the build-up on. So one last board round comes before the next render: an outline that changes after a render costs a second render, a second Asset check and a second stage 4.
- The runtime copies lie uncommitted in the worktree `agitated-carson-bb6317`, beside changes to the four shared ledgers, which this dash must not commit.
- Needs: Penpot, a build slot, the 3070, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from the local copy of `claude/festive-maxwell-8720cd` at `2b065750`. The old ones are in `D:\FH6\dashes\abyssal_shear_bloom\archive\pages_2026-12-21\`.

## Next action

Copy `D:\FH6\dashes\abyssal_shear_bloom\boards\src\r2\gen_r2.py` to `gen_r3.py` in a new folder `r3` beside `r2` and correct water and lamp in it: scale `lamb_oseen` by its formula's own peak, add the velocity gradients of all flows before the light law, start both arms at the lips, place light, tip and ticks by one map, and keep the lamp dark until the limiter. It runs on the CPU and needs no lane. Proof: states 03a to 04 beside r2.1 at 1:1, with a closed ring in each limiter eddy, the open mouth under 0.10 at (75, 0), light and tick within 4 px at 7,000, 8,000 and 8,600 rpm, and the lamp in 03a and 03b as dark as in 01.

## Left, in order

### 1. Board r3: everything the board must still settle, asked once
Lane: Penpot, a review
- Corrected: water and lamp, as in the next action; the lamp's body covers the light behind it, so that its dark half is dark (now 59% of the lit half); tip and sparks at 0.50 or less at idle and in cruise (now up to 0.72 and 0.86); the hue at the limiter (green at 0.81 of blue, in the photo 0.56); patches along the wall (3 times from dark to bright, now 1.3); a finer front, if the open question says so.
- New: the four ports, each with its eddy pair shown leaving it; the flared lips; the gear change; the MODEL label; the real Porsche logo, readable at 1:1, in place of the small typed text.
- Move nothing else. The request carries RL1 to RL22, answered line by line, and the open questions below, each with its proposal drawn beside r2.1.

Done when: Lead · Design says yes to r3 and has answered each open question, and the strobe's box is still at most 42 px.
- Done: no

### 2. One render round for the whole set
Lane: the 3070
One command renders every plate, so every "missing" and "not usable" of the Blender plan is put right before the lane is taken. The grain comes last, once the seam fix is on `main`. `asset-forge` comes from the branch's own GitHub run (`gh-check.sh --forge <folder>`), so this needs no build slot. The film's black titanium keeps a thin line along its whole edge and one soft pool of light: that is the bar for the glass.
Done when: wall and lamp stand beside `03-black-titanium-G04621.png`, the two named real photos and board r3 on one sheet; no edge breaks; the wall's body is at 0.008 or more; static highlights hold 0.35 with p95 at 0.20 on all three keys; no lit master has a clipped area and the hue matches the board; a 700 px crop of the grain at runtime size shows single sparks and no hatching, and the tile has no seam.
- Done: no

### 3. Asset check and stage 4, once for the set
Lane: a review
Commit the runtime files and the dash's own `ASSETS.md` without the shared ledgers, and push. Post P3 and P4. One inbox row carries all masters, the answers to FG1 to FG12 and the path of the sheet.
Done when: each master has its PASS in `VERDICTS.md`, and Lead · Design says yes to the plate at 1:1.
- Done: no

### 4. First build
Lane: a build slot, the 3070
Draw the water from the closed forms (ruling 55), and the eddies as the atlas question is answered. The catalog's maths row still names the kit's solver: send the coordinator one line. The kit's envelope runs from -320 to +240 px round the anchor; the board and the recipe used -280 to +280. The vessel fits both (-233 to +233), so place the plate by the anchor. Measure the CPU cost of about 1,400 sparks first: the dash has 0.3 ms.
Done when: `mod.rs` has no `Scaffold::new`, and the 4K render, posted as P6 with a cockpit backdrop, matches board r3 in every state.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the section 4.8 values that still apply are green tests; the flash audit passes over 21 limiter frames or more; the top gear shows no shift cue; four frames after an upshift the glass ahead of the front is dark; the speed keeps 4.5:1 over the slip eddies of state 04; `dash_gates`, the live bench and the goldens (twice on WSL lavapipe) pass.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, orch-psychedelic has run the six-lead panel, each confirmed finding is fixed, and `MERGED AbyssalShearBloom` is posted.
- Done: no

## While you wait

- Push the branch: merge `origin/main`, push, open the draft pull request. The recipe exists on this PC only. From then on GitHub runs the tests of this list and builds `asset-forge`, with no build slot here.
- Time the sea: step through the [surf video](https://commons.wikimedia.org/wiki/File:Surfing_on_bioluminescent_wave.webm) (R5 of RESEARCH.md) in the browser and count how long the lip stays lit after it has passed. No movement of the real thing has been timed yet.
- Name two real photos for Asset check's A4, as links in `references\SOURCES.md`: a clear glass vessel full of water against black, and a lanternfish photophore. Measure how much brighter the outer edge of the glass is than the inner one.
- Write `flow.rs`, maths and tests only, because drawing waits for stage 4: rpm map, light law, eddy pair, spark life. Test the values of RESEARCH.md 4.8 that still apply, plus two new ones: no shear halfway between two opposite cores, and 1.67 times one eddy's peak at 22 px before and behind that point (core 21 px, gap 60 px).
- Write the recipe's new geometry and its tests on the branch: half-round crown, lips whose outer line never crosses itself, ports, the lamp's bowl.
- Draw the compact layout with the same generator, new in its 1200 x 540 box: gear at least 168 high, speed 84, any other figure 42. It has its own board and R0, and no merge waits for it.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The kit cannot work out a formula per pixel, and ruling 55 wants no hook in shared code. May the eddies be an atlas computed from the formulas, with strokes and single sparks at the walls, although no texture may draw the water? Proposal: yes | Lead · Design | 2026-12-22 |
| How deep is the front? At 34 px the light at the glass reads 289 rpm low against its own ticks, at 12 px 102 low. Proposal: 12 | Lead · Design | 2026-12-22 |
| Which edge of the glass is the strong one? The board has the inner; in a full vessel it is the outer, which mirrors 11 times as much. Proposal: the outer, shown with the real photo | Lead · Design | 2026-12-22 |
| What does the ComfyUI plate do: sparks, patches, or the panorama that the glass mirrors, which the shared page allows since 2026-12-22? Enlarged 4 times, its specks are 9.5 px wide. Proposal: it carries the slow patches, and the sparks come from the blue noise | Lead · Design | 2026-12-22 |
