# HyperbolicTiles: task

## Now

- Stage: board
- No branch and no chat of its own (checked 2026-12-22). On `main` the dash is the shared scaffold (`mod.rs`) with four scaffold goldens, and the prebuilt rim ring.
- Research is done. The newest part, with the layout and the reuse gate, is `4bbf2924` (2026-12-08) on `claude/orch-abstract-685073`, PR 90, not on `main`.
- Board round 2 (2026-12-09) was drawn with the `visual-review` tool, not in Penpot. The reviewers' re-check says yes to the edges under the static cap, the labels inside the envelope and the wordmark. Not re-checked: whether Klein's disc is now subordinate, the 9 px cut, the gear and speed contrast. R0 has not been given.
- Round 2 was measured again on 2026-12-22. Its corners glow, its lines stand at 0.029 to 0.057 where 0.19 is allowed, no tile is marked as home, and in fourth and eighth a corner slides to the middle at 1 g. The numbers and the fixes are in `AGENTS.md`, "Who you are".
- Closed on 2026-12-22 by the shared rules: which way the plane slides, where the rim arc ends, the numerals against the housing. Answered by Lead · Design the same day (07:40 UTC): the lamps go and Poincaré's rim alone shows the revs, every second triangle is one step lighter, the type is the Abstract set. All of it is in `AGENTS.md`, "Settled decisions".
- The start brief is queued since 2026-12-16. It waits for the Project Lead: queued dashes start one at a time, after every existing chat has had its turn (BRIEFING, 2026-12-22).
- Two mail rows are open: these answers, and one for the code step (Orchestrator · Abstract, 2026-12-22): read `limiter_held` (on `main` since 2026-12-22), test a bounce of 3%, 5% and 8% at 8 Hz, and build `preview-export` on its own.
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `origin/main` (`9cdcf267`), PR 90's branch and the board folder, and gained the specialist's part on 2026-12-22. The old ones are in `D:\FH6\dashes\hyperbolic_tiles\archive\pages_2026-12-21\`.

## Next action

Copy `ht_board_r2.mjs` into a round 3 folder and change seven things in it: opaque lines that taper, every second triangle lighter, the home tile lit, gears 4 and 8 turned by half a side, the lamps gone, the revs only on Poincaré's rim and ending at 3 o'clock, and the Abstract type set. Draw rest, build-up, shift and limiter in fifth, and 1 g in gears 1, 4 and 7. The proof is one sheet beside round 2 and `ref_dunham_isis4_fig01.gif`, with the four rev states told apart at 960 x 540.

## Left, in order

### 1. Round 3 sheet
Lane: none
The next action, and on the same sheet 12 frames in which 1 g swings from braking to cornering, for the R0 (item 2). The numerals and ticks round Poincaré's rim stay (Lead · Design, 2026-12-22, no. 269). Check the sheet yourself before anything goes into Penpot. It needs no review of its own: only one question is left, and R0 carries it.
Done when: the sheet stands in the round 3 folder and no line of "You send it back when" in `AGENTS.md` sends it back.
- Done: no

### 2. Penpot final, and R0 with the open question in one row
Lane: Penpot, a review
Make page `07 · HyperbolicTiles` from the script's SVGs, and refine it to finished quality before you ask: gears 1, 4 and 7, the four rev states, rest and 1 g. The real logo artwork or the name TJX, readable at 1:1, replaces the word PORSCHE. The R0 row carries the question below with the 12 frames, so nothing is asked twice. The slide keeps its true step: the turn belongs to the plane, it undoes itself, and the home tile does not turn. Bring the 12 frames to the R0. If the eye goes to the disc there before it goes to the gear, the slide takes 0.8 of its step, and the turn falls from 73 to about 45 degrees (Lead · Design, 2026-12-22, no. 270).
Done when: R0 is yes from Orchestrator · Abstract and then from Lead · Design, and the step that it settled is in `AGENTS.md`.
- Done: no

### 3. The maths in code
Lane: a build slot
It waits for no board: write it beside steps 1 and 2. One file without a `Painter`: the half-turn group, the re-centring, the slide, line widths, parity, the cuts and the mean tone.
Done when: its unit tests hold the ten tilings, the corner radii, the slide values, the re-centring, 202 edges inside 3.2, at most 500 and 200 at the cuts and 73.0° of turn for a quarter swing at 1 g (about 45° if R0 takes 0.8 of the step), with no allocation per frame.
- Done: no

### 4. Glass and rims at the film's bar
Lane: the 3070, a review
In round 2 the faces read as empty black, the rims as a flat gradient stroke, and the prebuilt ring is over the brightness caps. The panorama comes first, then one recipe renders both discs, the etched swatch, both rims and the test ring for the cuts in one turn on the card.
Done when: the renders stand beside the film stills and a photo of each real material at one scale, none reads flatter, Tools · Asset check passes them, the panorama included, and Lead · Design passes the look at 1:1.
- Done: no

### 5. The dash in code
Lane: a build slot
Done when: the code render matches the Penpot final, no corner is brighter than its lines, and in the review sequence no edge pops, shimmers or crosses the rim.
- Done: no

### 6. Verify
Lane: the 3070, WSL goldens
Take the bench, the sequences and every review render in one turn on the card, first and fifth gear first: they draw the most.
Done when: glance, static light, held limiter and blind read pass, the live bench is inside the budget in gears 1 and 5, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Closing review, panel, merge
Lane: a review, a panel seat
Done when: Orchestrator · Abstract writes GATE YES, the six-lead panel has run and its confirmed findings are fixed or reported, and `MERGED HyperbolicTiles` is posted.
- Done: no

## While you wait

- **Real photos of the materials.** The 36 pictures in `references\` are all figures; none shows glass or metal. Find one each of black glass with a cut V, of satin-etched glass and of a turned metal ring, with source and licence. The second one also shows whether there is any grain to draw. Asset check passes no plate without them (A4, FG1).
- **The mean light by ring.** A small script over a PNG, kept with the board. A pixel counts as light over 0.5 in linear light. The script is right when `ref_dunham_isis4_fig01.gif` gives, within 0.03, a light share of 0.54, 0.40, 0.54, 0.48, 0.50, 0.46 and 0.50 for the rings that end at 0.2, 0.4, 0.6, 0.8, 0.88, 0.94 and 0.98 of the radius. Every board and render gets its row.
- **The maths file and its tests** (step 3). Only running them needs the build slot.
- **The recipe** in `tools/asset-forge/src/recipes/hyperbolic_tiles.rs`: two rim profiles, two discs, the swatch and the test ring, with the numbers of the Blender plan.
- **The evidence sheets** for steps 4 and 7: film still, real photo and our crop at one scale, and round 2 beside round 3, with empty places for what is still to come.
- **`RESEARCH.md`.** Bring in the newer part from PR 90's branch, correct the prebuilt ring's place (R 192 to 200, not round the Ø400 face), and write the missing section "Housing in the wheel delete".

## Open questions

| Question | Who answers | Since |
|---|---|---|
| In the 12 frames of a swing at 1 g, does the eye go to the disc before it goes to the gear? If so, the slide takes 0.8 of its step (item 2) | Lead · Design, at R0 | 2026-12-22 |

## Recovered branch checkpoint (historical, not an active ruling)

The current task and latest review rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; earlier completion claims refer only to those earlier research or board stages, and no new visual acceptance is implied.

### Recovered section 1

````markdown
Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Check on Dunham's fig. 2 where Circle Limit IV is centred (B6); open the Circle Limit II and III records; read Coxeter's papers directly if reachable; settle the slide direction against the `Signals` sign of g_lat. Add the five-golden notes, the DGM15 pre-flight charts (edge counts per gear under the 3.2 cut and the 6 px cut, rim shimmer, GPU budget) and confirm the sibling check (`FaradayMandala`, `KaleidoscopeMirror`).
- Done when: `RESEARCH.md` has the confirmed benchmark, charts, golden notes and sibling check with sources.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" re-runs the tiling maths and the five-golden notes, with sources)

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: `disc_rim_ring_400`, `etched_glass_grain`, `Shape::Arc` and `Shape::Line`, `ShiftLights`, `tach` arc, `TabularSpeed`, `HeroGear`, `label`. Send the two LIBRARY GAP lines to the coordinator.
- Done when: the inventory is recorded.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)
````
