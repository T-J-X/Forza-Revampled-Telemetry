# LorenzButterfly: task

## Now

- Stage: board
- `main` holds the scaffold, its eight goldens and the prebuilt grain only. There is no dash branch, no pull request and no chat; the start brief has been in the queue since 2026-12-16 07:50 UTC.
- Research is done. Board round 1b (2026-12-08, seven states) was reviewed on 2026-12-09: no pass. The gear (18.4:1), the speed (7.9:1) and the maths behind the figure were yes; the look was no.
- No round 2 folder is on `D:`; the start brief says that a partial one may exist.
- Mailbox, 2026-12-22 09:02 UTC, from Orchestrator · Abstract, still open: the strobing piece reads `on_limiter`, everything else `limiter_held` (PR 183), and `preview-export` is built on its own. Both are worked in below and in [SKILLS.md](SKILLS.md).
- Mailbox, 2026-12-22 09:33 UTC: Lead · Design ruled the type, the Abstract set ([AGENTS.md](AGENTS.md), settled decisions). `spec.md` and round 1b still have Exo 2, with the speed at weight 300.
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- The pages from before 2026-12-21 are in `D:\FH6\dashes\lorenz_butterfly\archive\pages_2026-12-21\`.

## Next action

Copy `lorenz_board.html` from round 1b into a new round 2 folder, point its `FONT` path at your own checkout, take out the ten lamps, set the cockpit to 22 px a unit across and 10.5 up, and draw each step of the trail thin and additive, its light 1 ÷ its length. The proof is one sheet: the left wing at 1:1 beside `ref_01_lorenz_attractor_yb_1280.png` and beside round 1b.

## Left, in order

### 1. Board round 2: the figure, its light and the rev limiter, for one R0
Lane: Penpot, a review
In the generator first, then on the Penpot page, in both views: rest, cruise, build-up, shift, limiter, and a left and a right corner.
- Shape: 22 by 10.5 px a unit in the cockpit; 24 by 7.8 in the hood, where 32 by 7 lets the wings lie at 16 degrees from level and this lifts them to 25. The speed rises to Y -210, and the KM/H label leaves its place under it, where the trail now passes. The numeral column comes in to about X -560.
- Light: strands of 2 px (3.5 now) that add up at crossings, a white head, a coloured tail; at most 30% of the gear (32% now).
- Cruise: a spiral at least 150 px wide after a gear change (64 now).
- Type: Jost and IBM Plex Sans Condensed, live figures at 500 or heavier. N and 10 are wider than the pad, so each gets its own cap ([SKILLS.md](SKILLS.md), Blender plan); show both on the board.
- Revs: no lamps; rest, build-up, shift and limiter by the table in [AGENTS.md](AGENTS.md); the eyes at 0.50 or less before the shift zone (0.93 now); printed numerals and the rim at 0.19 or less (0.215 now); hood numerals at least 17.7 px high (16 now).
- With it: the PORSCHE wordmark in place of the dashed box, readable at 1:1; your proposal for each open question below; the outline of every mark to Orchestrator · Scrim & dash fit, for the black glass panel.
Done when: R0 is yes from Orchestrator · Abstract, then from Lead · Design, for every state of both views on the Penpot board; the four rev states are told apart at 960 x 540 and without colour, and a blind reviewer names the cruise frame as more than two still lights.
- Done: no

### 2. The model, the clock and the trail, with their tests
Lane: a build slot
It draws nothing, so it may run beside item 1. Port the generator's model to Rust: fixed step, one point and its mirror, clock, release, catch, guards for zero revs and for values that are not finite. Keep the release and the wound clock behind one switch until R0. Time 2,060 `Painter::fill` calls: they must leave room in the dash's 0.3 ms.
Done when: tests hold 470/19, the eyes at rho 10 and 28, the exact mirror after 200,000 steps, the z 38.55 rule over 100 units, and at least 7 loops a wing at the shift point in every gear of the `shift_sim` cars; and the time of the pieces is written down.
- Done: no

### 3. The pad, in one round of plates
Lane: the 3070, a review
After R0, which fixes the pad's two sizes. The panorama first: the ComfyUI asset is the dark room that the rim's land mirrors, in place of the brief's grain plate (Lead · Design, 2026-12-22, no. 261). Then one render run by the Blender plan: both rings, three keys each, and the two wing passes. One request to Asset check with all of them, the FG answers and the FG1 sheet.
Done when: Asset check passes each one, and Lead · Design says yes to the pad at 1:1 beside the film still `03-black-titanium-G04621.png`.
- Done: no

### 4. First build, direction check and the sibling sheet
Lane: a build slot, the 3070, a review
The scaffold gives way to the board in both views. One render run serves three things: the states, a pull with a gear change and two corners, and a cruise frame for a sheet beside HyperbolicTiles, VisionPetals, FaradayMandala and HarmonographDrive. Write the hash and build time of `preview-export` in the render log; the orchestrator checks both.
Done when: the renders are reviewed and posted, a wing at 1:1 shows bright and dim strands beside the benchmark, and nobody mistakes one dash of the sheet for another.
- Done: no

### 5. Verify
Lane: a build slot, WSL goldens, the 3070
Done when: `dash_gates` passes with the matrix row current (lateral G and throttle join it); the flash audit passes on a held limiter, on bounces of 3%, 5% and 8% at 8 Hz, and on 60 frames of the open butterfly; the live bench is inside the budget with full trails and parked; and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat
The handover asks the Coordinator to correct the catalog's maths row for the release, the catch, the clock and the sizes.
Done when: every closing line is answered, the orchestrator's gate is yes, the panel's confirmed findings are fixed or, where the shared rules allow it, reported, and `MERGED LorenzButterfly` is posted.
- Done: no

## While you wait

- Write the recipe `tools/asset-forge/src/recipes/lorenz_butterfly.rs`, a stub of 11 lines today, by the Blender plan: the ring as one lathe in both sizes, the wing passes, the powder coat and the room that the library lacks.
- Write the tests of item 2 before the model, with the numbers of [AGENTS.md](AGENTS.md) and `RESEARCH.md` 4.2.
- Add the compact 1200 x 540 state to the generator, drawn new: gear at least 168 units high, speed 84, other figures 42. It has its own board and R0 and does not hold the merge.
- Lay out the sibling sheet of item 4 from the newest boards of the four dashes, at one scale and at a cruise.
- Make the evidence strip for the closing review: `ref_01`, round 1b and round 2 at one scale, each wing's lean and lit share written under it.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May a rule throw the points off their eyes at rho 24.74, so that the butterfly shows in a normal pull? The catalog's row does not have it. For it: an analogue computer also starts its integrator from a value that is set ([the Lorenz patch](https://the-analog-thing.org/docs/_sources/rst/applications/lorenz/alpaca_2.rst.txt)). | Orchestrator · Abstract, at R0 | 2026-11-28 |
| May the revs wind the clock in the shift window, 6 units in all? Without it a wing holds at most two loops in first gear. | Orchestrator · Abstract, at R0 | 2026-12-22 |
| Does the kit get a beam stroke (SKILLS.md, Gaps), or does this dash draw its trails from about 2,060 lines a frame? | Coordinator | 2026-12-22 |

## Recovered branch checkpoint (historical, not an active ruling)

The current task and latest review rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; earlier completion claims refer only to those earlier research or board stages, and no new visual acceptance is implied.

### Recovered section 1

````markdown
### 2. Step 1: check and extend the research
Check every RESEARCH.md point at its source; confirm the "to confirm" image URLs and fetch the references to `D:\FH6\dashes\lorenz_butterfly\references\`; re-run the integrations. Write the DGM15 pre-flight charts (per-car rpm ranges for 4-cylinder, V8, V12 and EV mapped to ρ; trail chord and aliasing; steps per frame and the GPU budget), the five-golden notes and the sibling check against `HarmonographDrive`, `GoldenAngle` and `HopfFibration`.
- Done when: RESEARCH.md says what was checked, corrected and added, with sources and charts, and its LIBRARY GAP lines have gone to the coordinator.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)
````

### Recovered section 2

````markdown
### 4. Step 1b: reuse gate
Run `kit-and-prebuild-reuse-gate` KPR1 to KPR5 and write the inventory into RESEARCH.md: the kit, `jewel_lamp_28_off/on`, `ribbon`, `anim`, `pool`, `shift`, `hero_gear`, `speed`, `label`, the fonts.
- Done when: the inventory is in RESEARCH.md.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)
````
