# HopfFibration: task

## Now

- Stage: board
- No branch and no chat of its own. On `main` the dash is the shared scaffold (`mod.rs`) with four scaffold goldens.
- Research is done. The newest part, with the layout and the reuse gate, is `f0837bc0` (2026-12-01) and `8a0d48c6` (2026-12-08) on `claude/orch-abstract-685073`, PR 90, not on `main`.
- Board round 2 (2026-12-09) was drawn with the `visual-review` tool, not in Penpot. The reviewers' re-check says yes to static light and the base sphere (3.3:1). Not re-checked: rings as solid tubes, the tach clear of the rings, the envelope. R0 has not been given.
- Settled by Lead · Design on 2026-12-22, 07:40 UTC (rulings 79 and 80; mailbox row of 09:33, open): the lamp brackets go, the ellipse carries shift and limiter, and the type is the Abstract set ([AGENTS.md](AGENTS.md), "The rev limiter" and "Settled decisions").
- Found on 2026-12-22 in round 2's script and pictures: the swell stands 90° from the push, the base sphere is seen from below, the rods show corners, touch in the throat and are lit evenly, and the ellipse cannot close without cutting the gear. The numbers are in `AGENTS.md`, "Who you are" and "The rev limiter".
- Orchestrator · Abstract, 2026-12-22, 09:02 (mailbox row, open): on the limiter only the strobe reads `on_limiter`, everything else reads `limiter_held` (on `main` since 2026-12-22). Test a bounce of 3%, 5% and 8% at 8 Hz. Build `preview-export` on its own, and write its hash and build time into every render log.
- The start brief is queued since 2026-12-16. It waits for the Project Lead: queued dashes start one at a time, after every existing chat has had its turn (BRIEFING, 2026-12-22).
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `origin/main` (`9cdcf267`), PR 90's branch and the board folder. The old ones are in `D:\FH6\dashes\hopf_fibration\archive\pages_2026-12-21\`.

## Next action

Copy `hf_board_r2.mjs` into a round 3 folder and mend its tilt: one turn by the size of the push, toward the push minus 90°, with the cap. Redraw pictures 04 and 05. The proof is one sheet beside round 2's: at 1 g to the right the fattest tube is at the right, under braking it is at the far side.

## Left, in order

### 1. Round 3, drawn right
Lane: none
The script is node, and `visual-review.exe` from `Dash_Tools\bin` draws it on the CPU. Mend it before you add anything:
- the tilt (next action); round 2 turns first by lateral, then by longitudinal g, 90° off and with no cap;
- the zoom from θ alone, by the formula in `SKILLS.md`; round 2 fits it to the leaning rings, so the figure shrinks under g;
- each ring as a circle in 48 equal steps, ρ(1 + P²) thick, lit by its direction, with a shadow at the crossing in place of the black edge;
- the hue by place, on a ramp that closes;
- the base sphere and the ellipse from the torus's own eye.

Then draw rest, build-up, shift, limiter, 1 g to the right and 1 g of braking: no lamps, the closing ellipse of `AGENTS.md`, the Abstract type set. Draw a pair for each open question below. Put the real Porsche logo artwork, or the name TJX, where round 2 sets the word PORSCHE in the dash's own type; it is readable at 1:1.
Done when: nothing in "You send it back when" is found on the sheet, and all four rev states are told apart at 960 x 540 and without colour.
- Done: no

### 2. Penpot final, and one R0 for everything
Lane: Penpot, a review
Make page `07 · HopfFibration` with the six pictures from the mended script, beside `ref_01`, `ref_02e` and `ref_03`. One R0 row asks all open questions at once and names our answer to each: the ellipse, size against swell, the eye, sphere or number.
Done when: Orchestrator · Abstract writes R0 yes, and each answer has its line with the reason in `RESEARCH.md` and `AGENTS.md`.
- Done: no

### 3. The maths in code
Lane: a build slot
It needs no plate, so it runs while item 2 waits for its answer. Its own file, without a `Painter`.
Done when: its unit tests hold the values in `AGENTS.md`, the tilt table, the side of the swell, the linking with its sign, equal steps, clear rods at every tilt and the upshift's exact return, with no allocation per frame.
- Done: no

### 4. Every rendered part in one job
Lane: the 3070, a review
The studio band first, then rod picture, seat, sphere and stones in one run of the recipe. In round 2 the rings read as flat lines, the sphere as a black disc and the tach as a painted stroke. Send all of it to Tools · Asset check as one row with the FG answers.
Done when: the renders, and a rod drawn from the rod picture, stand beside `ref_01`, `ref_03` and the film stills at one scale, none reads flatter, and Tools · Asset check passes them.
- Done: no

### 5. The dash in code
Lane: a build slot, the 3070
Measure the CPU time of the rods before you finish their look. The row in the telemetry matrix lists four fields: add idle rpm, both g values and throttle in the same commit.
Done when: the code render matches the Penpot final in all six pictures, and the crossings are right in every frame of the review sequence.
- Done: no

### 6. Verify
Lane: the 3070, WSL goldens
Done when: glance, static light, held limiter and blind read pass, the live bench is inside the budget driving, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Closing review, panel, merge
Lane: a review, a panel seat
Done when: Orchestrator · Abstract writes GATE YES, the six-lead panel has run and its confirmed findings are fixed or reported, and `MERGED HopfFibration` is posted.
- Done: no

## While you wait

- Write the recipe for the rod picture, seat, sphere and stones, with the seat's points turned 65°, so that the one 3070 job is ready to run.
- Write the maths file and its tests from the closed form in `SKILLS.md`; only the run needs a slot.
- Count the crossings with the wrong ring on top again, with equal steps on the circle and tapered rods, from 25° and from 35°, and put the counts in `RESEARCH.md` section 4.
- Measure on `ref_03` at 4x where the streak, the dark band and the second streak lie across five wires: that places the two strip lights.
- Write the section "Housing in the wheel delete" of `RESEARCH.md`; the shared rules ask for it, and it is missing.
- Make the evidence sheet: `ref_01`, `ref_02e`, `ref_03` and one film still at one scale beside round 2's crops.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The ellipse has to close now, and at 540 x 200 it runs through the gear and the base sphere. Ours: 379 x 160 at (0, +60), the torus on the same centre, the top row as it is. Or does the top row move? | Orchestrator · Abstract | 2026-12-22 |
| Size against swell, inside that ellipse. Ours: 12.5° per g, up to 16.7°, with the torus 222 px high at rest; at 1 g its fat side is 1.26 to 1.47 times the thin one. At the settled 25° per g it may be only 145 px high. Round 2 draws 252 px | Orchestrator · Abstract | 2026-12-22 |
| The eye at 25° or 35°? Ours: 25°, with the waist as the tell once the hole has shut. 18° is out: from there the hole never opens | Orchestrator · Abstract | 2026-12-01 |
| Does the base sphere replace the force number, or stand beside it? Ours: it replaces it, because its circle leans to the side of the push and by its size | Orchestrator · Abstract | 2026-12-08 |

## Recovered branch checkpoint (historical, not an active ruling)

The current task and latest review rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; earlier completion claims refer only to those earlier research or board stages, and no new visual acceptance is implied.

### Recovered section 1

````markdown
## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Confirm the benchmark's look on the image (tubes, colour by base point, base-sphere inset, the central line); read the leads marked "not opened"; add the five-golden notes, the DGM15 pre-flight charts (θ range per car is the same fraction, so chart the tilt cap against G across rev ranges, the far-strand aliasing on WOLED, the cost of 384 instances per pass) and confirm the sibling check.
- Done when: `RESEARCH.md` has the confirmed benchmark, charts, golden notes and sibling check with sources.
- Done: yes (2026-12-09, orch-abstract: RESEARCH.md section "Research-ahead check" checks and extends the research, with sources)

### 2. Step 1b: reuse gate
Run KPR1 to KPR5 and record it: the `liquid_glass` studio plate, `ShiftLights`, `tach` arc, `TabularSpeed`, `HeroGear`, `gball` for the base sphere, the 28 px lamp lenses of `hakosuka_s20` or the `shift_led_32` caps. Send the LIBRARY GAP lines to the coordinator.
- Done when: the inventory is in `RESEARCH.md`.
- Done: yes (2026-12-09, orch-abstract: KPR lines in RESEARCH.md "Research-ahead check", reuse gate read-only, pre-Penpot)
````
