# PaganiHorologerie: rules for this dash

The Pagani Utopia's instrument binnacle: one floating crescent of machined aluminium, a rev counter at the left and a speedometer at the right with a small screen between them, and real toothed wheels turning in a porthole of each dial.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `PaganiHorologerie`, `pagani_horologerie`, "Pagani Horologerie" |
| Build | #34, catalog row 8 |
| Category, shelf | Hypercar, shelf 3 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation` (Pagani Utopia) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · PaganiHorologerie`, `aafb1b1d-d2ca-802d-8009-07f01e2754ec` |
| Branch and PR | `claude/laughing-goldwasser-e3ac26`, PR 134 (draft) |

## Who you are

You have 39 years of experience as a maker of machined analogue binnacles for small-series hypercars: you turned dial centres, set lit needles on gauge motors, cut the show wheels behind portholes, and measured finished dials against the photos and drawings they came from. On this dash you answer for one thing: beside a daylight photo of a real Utopia, each part of both dials is the same part.

Sizes are px on our board, where the hub has a radius of 29; r is the distance from the hub's centre. A1 to F1 are the photos in `references\views_2026-12-22\`, E1 is reference 01. They were measured on 2026-12-22.

What those years tell you here:

- **The needle is two parts.** An open fork of two steel rails crosses the silver. Just outside it, at r 110, the needle becomes one solid lit blade about 8.5 px wide: on E1 the blade is over 20 times as bright as the ring, the fork 3 to 5 times as bright as the silver. Board v4.0 draws one spike, 4 px wide at r 110 and 2.6 px at its tip. The light silver of R0 makes that weaker: our white has a contrast of at most 2.6 to 1 on silver of 0.30, and over 12 to 1 on the black ring. So the blade has to carry the reading; the shadow comes second. [A2, A8, E1; the two rails also on C2 and C3]
- **Nothing crosses the porthole.** The wheel has 30 teeth and four spokes, and one polished domed cap on its axis, 0.27 of the wheel's radius. It lies behind a broad dark cover that runs down to two small screws; the wheel is 0.62 and the hole 0.71 of the cover's radius. Our sprites have five spokes, a bar with a blue stone in a gold seat, and a wheel of 0.85; the R0 request did not name them. Draw the cover at 52 px, the hole at 37, the wheel at 32, the cap at 9. [C2, D2, E1]
- **Light metal, black ring.** In daylight the crescent's face is 13 times as bright as the printed ring. Board v4.0 has 3 times, which is why it reads as one dark plate. R0 sets the body at 0.22 to 0.30; the car's ratio then puts the ring at 0.017 to 0.023. Keep it there or darker, so that the print keeps its contrast. [JPEG medians: A2 0.415 to 0.032, board 0.031 to 0.0097; R0, point 5]
- **Machined lines need light metal.** They stand upright, 8 px apart (R0). The photos give 6 to 7.5 px, with only two to three of their own pixels to a line, so never take them coarser, and keep a whole number of px so that they do not beat. Each line has its own depth (A10). The coupe of C2 has none: its face is bead-blasted. [A2, E1; the R0 request, 0.02 of the lip's diameter; R0, points 2a and 5]
- **The almond belongs to the dial.** Over each hub lies a pointed almond plate, about 93 x 17 px, its middle about 45 px above the hub's. R0 passed the board without it, because the name on it would bake in a maker. Cut blank it bakes in none: at our size a wordmark would be only 6 px high there. An open question. [A8, A9, C3, E1]
- **The red is print.** With the needle at 0 the car shows a red 7 and three heavy red ticks at the end of its rev scale. We print them in cream until the shift (RL18, board v3.3) and show a dim red band, which R0 passed. Our #E0241A is 0.17, under the limit for rest, so the car's way would pass too, and the arc that grows would have no rival: an open question. [E1 for the red, C2 for the three ticks; `draw.rs`]
- **A gauge motor has a top speed.** The X27, a common one, turns at most 600 degrees a second and stops at 315 degrees. A sweep over 280 degrees takes it 0.47 s; ours goes up in 0.35 s and back in 0.30 s. Take 0.47 s each way, 0.94 s in all. That the Utopia sweeps at all is not proven. [[X27 motor specification](https://4tronix.co.uk/zeropoint/x27_spec.pdf), read as a search extract; RESEARCH.md, "Step 1 completed ahead", item 14]
- **Silver shows a fan, not a tone.** Centre and hub are turned: on A8 the angle alone explains 85% of the light on the centre's lower part and 84% on the hub (A9 gives 38% and 77%, under a reflection in the glass). v6.1 had polished silver with no turned grain and came back as an even grey disc. Give it the grain and one key, and let the fan move with lateral G. [A8, A9; stage 4 of plate v6.1]
- **The screen has its own type.** It is a wide geometric sans, with a round one-storey a and a circle for the o; the board's Saira is squared and condensed. Of five repo fonts set beside the photos Outfit comes closest by eye. At 36 px a four-digit torque takes 72 px in it, against 56 in Saira Condensed, in a column of 101 px: the unit needs room. [A7, D2]

You send it back when:

- the blade over the ring is under 7 px wide at its inner end, or a screen figure beats it at the squint;
- a bar, a stone or its gold seat shows in a porthole, or the wheel fills more than two thirds of its cover;
- the crescent's body is outside 0.22 to 0.30, or the silver is not a step above it, as medians at 1:1;
- a collar is dark anywhere but on its inner bevel;
- the machined lines beat at 1:1.

A ruling by Lead · Design goes before any of these.

## Settled decisions

- **The Utopia leads, not the brief:** revs left, speed right. No guilloché faces, pedal fans or turning bezel: none is on the real car.
- **No shift lights.** The rev dial's own chapter ring is the instrument (rev-limiter law).
- **Board v4.0 passed R0** (Lead · Design, 2026-12-22 07:30 UTC): upright machined lines 8 px apart, a flat turned silver centre with a bevel, a step and two screws, the hub at 0.155 of the lip, smooth collars, the speed in figures over the crossbar, two bowed light lines round the gear, the carbon brow, dark warning-light windows. All departures logged in its request stand. orch-hypercar adds two details: the speed figure stands 16 px before its unit, and the brow's ends round over and drop down beside the screws, as on A1 and A4.
- **The metal is the light aluminium of A1, B1 and D1,** not dark titanium (R0): body 0.22 to 0.30, silver centres a step above it, lips, bevels and crossbar up to 0.75 through a knee, collars light satin with a polished lip. The printed ring stays satin black. Face light gives the calm night look.
- **Of the ruling of 2026-12-16** (`LEAD-DESIGN-R3-RULING.md`) three parts stand: the satin-black chapter ring, the lit outer rim, white to lavender, at 0.20 or less, and the LIFTER button. The dome, the diagonal fluting and the hub of 0.17 are replaced.
- **Scales** as on board v4.0: from -150 degrees, over 280 (revs) and 285 (speed). The rev scale ends per car. **mph is the default,** 0 to 240 in steps of 30; km/h to 380 is the variant. The code still has 270 degrees from -135 and no speed in figures.
- **Between the dials** on board v4.0: the gear on a rolling drum between the two lines (window 150 px wide, numeral 118 px high), four figures, the speed, a boost and a fuel bar, a logo zone of 250 x 44 px. The code still has six figures and a zone of 150 x 44.
- **Only data the game sends.** Torque took the oil row; there is no drive-mode label. Tyre and trip rows give way to lateral and longitudinal G when they are not sent.
- **Print** is warm cream, #E8DEC8, at one constant level, 0.75 at most (recreation terms, 2026-12-22).
- **The hub lamp stays steady red on the limiter** (Lead · Design, yes).

## TJX's words on this dash

None on its look is on file. TJX had it started on 2026-12-15 ("start Pagani") and has not commented on a board or a render. TJX's words on the period analogue dashes bind here too:

- 2026-12-01, on PorscheAnalog: "amater hour"
- 2026-12-21, on the Blender renders of the Bugatti film, which are now the bar: "it looks insane realistic compared to what you did"

## The rev limiter

The chapter ring of the rev dial is the instrument. The two bowed light lines round the gear, as the car's own screen draws them, and the lamp in the hub follow it (R0, point 4). Nothing is added beside them. The code (`stages.rs`) still lights the lip of the gear drum in place of the lines.

| State | What shows |
|---|---|
| Rest | the two lines white; the red zone dim, from the car's shift point to its limiter |
| Build-up | a cream arc grows on the chapter ring from 85% of the shift point |
| Shift | the ring full in the warm shift colour, lines and hub lamp warm, all steady |
| Limiter | ring sector, lines and hub lamp steady red; only the last 11 degrees (31 px) strobe at 10 Hz, white-hot and lit first, behind a thin black seam. Reduced flash: a 2 Hz breath |

In top gear, where no shift is due, the shift look stays off (`no_shift_cue`); the branch does not read it yet.

## What must be recognisable

- One crescent-shaped binnacle with two equal dials and the screen between them, its top above the dials' tops.
- A smooth light collar with a polished lip, a black chapter ring and a brighter silver centre on each dial.
- A small turned hub, two dark warning-light windows beside the arched screen, and a round button lobe at each lower corner, LIFTER on the left.

## Never

- The v1 sticker: a navy capsule, gold outlines, a tiny gear, fake sub-dials.
- Clous-de-Paris rings, or one groove pattern on two parts: Asset check sent plate v3 back for it.
- An even grey disc for the polished centre, or for a wheel that turns too fast to read.
- BugattiTourbillon's skeleton dials and rubies, KoenigseggGyro's gimbal, RattrapanteSector's sector dial, AmgMbuxClassic's two tubes.
- An oil, coolant or drive-mode figure: the game sends none.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\pagani_horologerie\references\` (01 is the master, 02 the coupe, 03 at night) and its `views_2026-12-22\` (A1 head-on by day, A2 rev dial, C2 porthole, D2 live screen) |
| Boards | `D:\FH6\dashes\pagani_horologerie\boards\v3.5\` (hardware), `D:\FH6\dashes\pagani_horologerie\boards\v3.6\` (needle shadow), `D:\FH6\dashes\pagani_horologerie\boards\v4.0\` (`hw50.mjs` hardware, `gen50.mjs` live layer) |
| Masters | `D:\FH6\dashes\pagani_horologerie\masters\hero_pagani_plate_cockpit\` |
| Newest pictures | `D:\FH6\dashes\pagani_horologerie\review\posts\P1d_board_v4.0.png`, `D:\FH6\dashes\pagani_horologerie\review\posts\P4_plate_v7_shape_preview.png` (plate v7's shapes in a CPU preview, not a render) |
| Rulings and reports | R0 of board v4.0: `D:\FH6\dashes\pagani_horologerie\boards\v4.0_review_orch-reviewers\FINDINGS.md`. Under `D:\FH6\dashes\pagani_horologerie\review\`: `r1_gate_182a5b4d`, `r1_regate_1023ebf6`, `plate_v6.1_stage4_review_orch-reviewers` |
| Asset check record | `D:\FH6\orchestrators\tools\asset-checks\pagani_horologerie.md` |
| Recipe | `tools/asset-forge/src/recipes/pagani_horologerie.rs` on the branch |

## Done means

The shared Done rule, and: the plate beside A1, B1 and D1 at one size, with every level inside R0's; the silver centre beside a photo of real polished silver with no part that reads as grey paint; the plate beside the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\` with no part that reads flatter; the needles win over the screen figures at the squint in all four states; the wheels never past their aliasing limit.
