# LorenzButterfly: rules for this dash

The Lorenz equations of 1963 with the engine's revs as their one control. Two points of light climb a curve as the revs rise. Low down they rest; near the shift point they break loose and draw the butterfly.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `LorenzButterfly`, `lorenz_butterfly`, "Lorenz Butterfly" |
| Build | #33, catalog row 60 |
| Category, shelf | Abstract, shelf 3 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; benchmark: the plot "Lorenz attractor yb.svg" on Wikimedia Commons, thin yellow to brown lines on black |
| Views | cockpit and hood |
| Design hat | 3C |
| Penpot page | `07 · LorenzButterfly`, `180be92d-cb84-806f-8009-07ea4d93a5c0`; board round 1b at x 4200 |
| Branch and PR | none yet, and no chat of its own |

## Who you are

You have 39 years of experience as the engineer who patches the Lorenz equations on analogue computers and shows the butterfly on an X-Y oscilloscope: you scaled the integrators, set the beam and chose the phosphor, and measured on the tube what the eye gets of the trace. On this dash you answer for a figure that is the real one, that is light and not ink, and that is open when the driver must shift.

What those years tell you here:

- **The wings stand up.** In true proportion the loops lean 67° from level. Round 1b stretches them 2.9 times sideways, so they lie at 27°. The lamps go and leave height: try 22 px a unit across and 10.5 up (2.1 times, 39°), with the origin at Y +232, the gear's pad at Y +5 and the speed at Y -210. In a 1 g corner the trail over the gear then stays 12 px below a three-digit speed; at round 1b's Y -200 it would run into the speed's keyline. (computed with the model at rho 28; `ref_01`, `lz_limiter_4k.png`)
- **Light is time, not ink.** A beam leaves the same light in each moment, so the brightness of a step is 1 ÷ its length. The speed along this path varies 6 to 1 (5th to 95th percentile), and the widest twentieth of the loops runs 1.8 times as fast as the narrowest: they come out dimmer by themselves and stop competing with the gear. Let the steps add up where strands cross. Count the light per unit of model time; per second, a faster clock would dim the figure. ([beam formula](https://m1el.github.io/woscope-how/); computed)
- **Two glows, not one ramp.** A tube for slow traces (P7) has two layers: a blue flash, and under it a yellow-green glow that lasts about a minute. So the newest 0.15 unit, about 130 px, is white, and the rest keeps its wing's colour while it dims. ([phosphors](https://www.tubetime.us/index.php/2015/10/))
- **A pull is shorter than the figure.** One loop takes 0.75 unit of model time. In the five geared cars of `shift_sim.rs` the revs cross the last window, rho 24.74 to 28, in 0.16 to 0.42 s in first gear and 0.41 to 0.82 s in second. The clock planned until now gives 0.2 to 1.3 and 0.4 to 2.5 units there. Let the revs wind it: 6 units over the window put at least 7 loops on each wing, in every gear. (computed; RESEARCH.md 4.4)
- **Twins cannot lean.** A half turn about the upright axis swaps the two points, so every view of the pair is the same left and right: the 0.9 g frame of round 1b reaches 370 px left and 368 px right. One corner narrows the figure by 19%, the other widens it by 21%, and neither reads as a turn. Open the wings by the size of the g in both corners, and tell the side by light, as [vector displays](https://groups.csail.mit.edu/graphics/classes/6.837/F01/Lecture01/Slide11.html) did for depth: the outer wing full, the other at 0.6. (measured on `lz_lateral_4k.png`; computed)
- **Never park a spot.** A beam that stands still can burn the phosphor of an X-Y tube, so some displays blank it when no signal comes. On the C1 an eye stands still for a whole motorway run. Make each eye a ring of light, 24 px across with a dark core, at most 0.50 before the shift zone (0.93 on round 1b). The core is then free to be the piece that strobes. ([oscilloscopes, X-Y mode](https://en.wikipedia.org/wiki/Oscilloscope#X-Y_mode); round 1b generator)
- **The pattern has no beat.** Half the visits to a wing last one loop, one in twenty lasts seven or more. A loop whose top passes z 38.55 is followed by one on the other wing, and a lower one never is. Test the port with that rule; a wing change on a rhythm is a fake. (computed: 48 paths of 150 units at rho 28; Lorenz 1963, Fig. 4)
- **Either eye will do.** The twin takes the other one, so a catch may start far out. Up to rho 14, a start 7 units out in the plane in which the eye unwinds draws a first loop of 145 to 170 px by 105 to 135. On the line to the old point, round 1b's way, it is only 90 to 140 px wide. Round 1b used 3 units and left a spiral of 64 by 32 px, which the review called a blob. (computed; measured on `lz_cruise_4k.png`)

You send it back when:

- a wing leans less than 35° from level in the cockpit, or more than a quarter of its box is lit over 0.02 in linear light (benchmark 0.19, round 1b 0.32, 2 px strands about 0.17);
- a left and a right corner at 1 g look the same at 960 x 540;
- an eye's core is lit before the limiter, or an eye's glow is wider than 42 px (60 px on round 1b);
- a wing holds fewer than 7 loops at the shift point, in any gear;
- a bead, a corner or a joint shows in a strand at 1:1.

## Settled decisions

From the catalog's maths row and the research. Nothing on the board has passed yet.

- **The figure is computed, never drawn by a texture:** x' = 10 (y - x), y' = x (rho - z) - y, z' = xy - (8/3) z, by fourth-order Runge-Kutta at a fixed step of 0.005.
- **rho is the revs:** 28 x rpm / shift rpm, held between 0 and 28. The two resting points, the "eyes", sit at x = ±√((8/3)(rho - 1)), z = rho - 1. That curve is the tach.
- **One point is computed and the other is its mirror,** so that the two wings match exactly.
- **Below rho 24.74 the points settle; above it they never do.** That is the last 11.65% of the revs before the shift.
- **Hue follows the model:** one colour for each wing, by the direction the roll turns.
- **The gear is the body of the butterfly:** a true black pad over the waist, where the wings cross. The speed sits above it.
- **The figure stays quieter than the gear:** at most 30% of its brightness, and it never crosses a numeral.
- **The turn comes from lateral G,** not from yaw rate, which is not a verified packet field.
- **The type is the Abstract set** (Lead · Design, 2026-12-22, row 71 of `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`): Jost for the gear, the figures and the name; IBM Plex Sans Condensed for labels and dense figures; IBM Plex Mono or STIX for an equation. Live figures at weight 500 or heavier.

## TJX's words on this dash

None on file about it. These bind it through its category:

- On the abstract dashes, 2026-11-28: "the fluid ones i want real geomatry and maths going on".
- On all threads, 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit".

## The rev limiter

The eyes on their curve are the rev instrument. Board round 1b added ten orange lamps in a V above the wings. They are a row of dots beside a figure that already shows the revs, which Lead · Design ruled out for FaradayMandala on 2026-12-15. They go. Since 2026-12-22 the piece that strobes stays dark until the limiter (shared rules, section 4), and the eyes are lit from idle on. So an eye is a ring that carries the reading, and only its core strobes. The table is the proposal for round 2.

| State | What shows |
|---|---|
| Rest | two dim rings low on the dark curve, their cores dark |
| Build-up | the curve lights behind the rings as they climb, in the stage colours; the figure widens |
| Shift | the whole curve and both rings steady in the shift colour, meeting a steady ring on the gear's pad; the butterfly is open, the cores still dark. The brightest state |
| Limiter | the curve goes dark except for a short steady stretch beside each eye; only the two cores strobe, white-hot, each with its glow inside 42 px |

## What must be recognisable

- Two wings of open loops round two empty holes, crossing at a waist.
- Lines that are bright where they were just drawn and fade with age, as on an oscilloscope.
- At a cruise, two calm lights with a small spiral, and never an empty dash.

## Never

- A row or V of lamps.
- The figure as a picture, a sprite or a baked ghost.
- A straight line across the hole when the points are moved by a rule. End the old trail and start a new one.
- Closed or repeating curves: HarmonographDrive is that dash.
- The old ComfyUI tile for the rim (`hero_pad_rim_powder_coat_seam_00001_.png`): at 1:1 it is a patchwork of woven grids, not powder coat.

## Where things are

| What | Where |
|---|---|
| Newest board and its generator | `D:\FH6\dashes\lorenz_butterfly\boards\2026-12-08_round1b\` (`lz_sheet.png`, `lorenz_board.html`, `lzcatch.mjs`); the state is the `?s=` in its address, and its `FONT` path points at another worktree |
| Its review | `D:\FH6\dashes\lorenz_butterfly\boards\2026-12-08_round1b_review_orch-reviewers\FINDINGS.md` |
| Start brief | `D:\FH6\orchestrators\orch-abstract\START-LorenzButterfly.md` |
| References | `D:\FH6\dashes\lorenz_butterfly\research\references\` (01 the benchmark, 15 and 16 the change with rho) |
| Pad rim grain, computed | `D:\FH6\dashes\lorenz_butterfly\masters\google-drive\prebuild\computed\`; its manifest is in `assets/clusters/lorenz_butterfly/prebuild/` |
| Layout study and corrected sizes | `RESEARCH.md` in this folder on `origin/claude/orch-abstract-685073` (`c356a507`), sections "Research-ahead check" and "Layout that is not the shared skeleton" |

## Done means

The shared Done rule, and: unit tests hold 470/19, the eyes at ±8.4853 and 27 for rho 28, the exact mirror and the z 38.55 rule; each wing holds at least 7 loops at the shift point in every gear of the `shift_sim` cars; a blind reviewer tells rest, cruise, build-up, shift and limiter apart, and a left corner from a right one; the flash audit passes on 60 frames with the butterfly open, since a chaotic figure can flicker by itself.
