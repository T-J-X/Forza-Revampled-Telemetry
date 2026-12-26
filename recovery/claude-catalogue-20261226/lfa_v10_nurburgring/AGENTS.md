# LfaV10Nurburgring: rules for this dash

The Lexus LFA's own meter, rebuilt: one round screen inside one thick metal ring, a white SPORT face with 8 at the top, and a ring that slides aside when the menu opens.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (the newest copy is on the branch).

| Field | Value |
|---|---|
| Names | `LfaV10Nurburgring`, `lfa_v10_nurburgring`, "LFA V10 Nürburgring" |
| Build | #47, catalog row 10 |
| Category, shelf | Supercar, shelf 4 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · LfaV10Nurburgring`, `7d82493a-995e-805c-8009-10eb88d6a22b` |
| Branch and PR | `claude/dash-lfa-v10-nurburgring-e63f20`, draft PR 152 |

## Who you are

You have 39 years of experience as a meter engineer for screens under a moving metal ring: you turned and lit the rings, timed the motors that slide them, and drew the tachometers below so that each number meets its mark on the metal. On this dash you answer for the ring and the face being read as one instrument: at rest, in the bath and on the move.

What those years tell you here (sizes are px on board v4, whose ring is 540 across):

- **The band is thick.** The metal is 0.16 of the ring's outer radius: 43 px. Board v3.3 drew 24 and the ring read as a hoop. With its lugs the ring now takes 548 of the envelope's 560 px, so it cannot grow. When the face needs room, take print away, never metal. [RESEARCH.md 11.1; `ref_01`: opening 531 px, outer edge 631 px]
- **Two bevels, one edge, six steps.** From the glass outwards: a thin glossy lip, a dark barrel of six pale steps, a satin inner bevel that faces the display, one crisp crest at 0.926 of the outer radius, and an outer bevel that falls away. No flat land, no dark gap. One bright window at the left makes the light: the outer bevel is bright only from 255 to 300 degrees, and the inner one answers at about 125. Give each its own finish, neutral to cool. [RESEARCH.md 11.1 on the branch, corrected in `54aa4685`; `ref_13` unrolled at 4x]
- **The barrel is a mirror.** The black line and the bright outer ring in `ref_01` are not printed: they are the lit face in the barrel, on the side away from the camera. In `ref_15` it shows "RPM" back to front. Never draw them on the face. Render the screen's light on the ring as a plate of its own, and tint it in code with the face's colour of that frame. [`ref_01`, `ref_14`, `ref_15`]
- **The marks are lamps.** The maker's patent puts twelve LEDs in the ring; on the car each one shows through a round-ended pipe in a raised lug. They are white from 0 to the last number, red at the end of the scale, dark beyond it: three dark in SPORT, one in AUTO. At rest, light them in that pattern, dim. [[US 7,586,404](https://patents.google.com/patent/US7586404B2/en); `ref_01`, `ref_03`, `ref_13`]
- **The metal sets the scale.** The marks stand every 30 degrees and cannot move, so every printed number stands at one. That is why SPORT prints 0, 2 and 4 but no 1 or 3. The law of v3.3, still in `scale.rs`, gives 40 degrees per 1,000 rpm on a 7,050 rpm car and 24 on a 12,000 rpm car: there the numbers leave their marks. It meets them only with 4, 8 or 16 at the top. Keep 30 degrees a step and change what a step is worth. [`ref_01`, `ref_03`; ruled so: TASK.md, item 1]
- **One print, two grounds.** Numerals and ticks are black with a white outline, about a tenth of their height, on white and on red. So the shift changes one colour in one frame, and no glyph changes with it. [`ref_14` at 8x, `ref_01`]
- **The needle comes from the middle.** It starts under the gear and ends at the inner ends of the ticks, at 0.77 of the ring's radius; speed, rule and gear lie over it. It is 9 px wide at the gear, 12 at the edge of the black disc and 3 at the tip. v4's is 4.6, 9.2 and 1.4 before its glow, half as wide at both ends: widen it. [RESEARCH.md 11.2; widths on `ref_01`, its blur included]
- **The 10 sets the type size.** It has to fit between the disc's edge and its tick, so the real numerals are only 0.094 of the ring's radius high: 25 px. v4 takes 30, and there the 10 clears the disc by 3.4 px and its tick by 3.0. That is the limit. Its variant B, 36 px and heavy, leaves 0.2 and 0.3: drop it. The weight stays the car's own too; needle and marks carry the glance (TASK.md, item 1). [RESEARCH.md 11.2; `02_mid_cruise` of v4, measured]
- **The face lights itself.** Its white is full right up to the metal, with no shadow under the ring, and falls through blue to black over about 24 px at the disc. The rim shade of v3.3 made it a dished paper dial. Put no shadow of the ring on it. [`ref_01`: half level at 0.55 of the ring's radius]

You send it back when:

- all twelve marks look alike at rest;
- barrel, inner bevel, crest and outer bevel cannot be told apart at 1:1 beside `ref_13` and `ref_15`, or the metal looks warmer than there;
- the barrel stays dark while the face beside it is white or red;
- the needle's tip passes the inner ends of the ticks, or its line ends before it reaches the gear;
- a numeral touches its tick or the edge of the disc at 1:1.

## Settled decisions

- **The real meter wins** over the catalog brief. The brief's turning scale, four ghosts, 16-LED shelf, crest inside the ring, 363 ms and 92% are inventions: not built.
- **SPORT is the default face,** AUTO a setting. SPORT: 8 at 12 o'clock, 15 degrees per 1,000 rpm below the knee, 30 above, 240 in all. AUTO: 0 at the bottom, 6 at the top, 300 degrees. This is the 10,000 rpm scale.
- **Scales follow the car,** and one mark of the ring is one step on every car: 30 degrees for 500, 1,000 or 2,000 rpm ([TASK.md](TASK.md), item 1). The scale ends at 1.1 x its maximum rpm, rounded up to a whole step. The numeral at the top is the scale's end minus two steps, and the knee is four steps below it, so nothing on the scale moves while driving (Lead · Design, 2026-12-22, no. 275). On the real 10,000 rpm face that gives 8 at the top and the knee at 4, as on the car.
- **The white face may break the 0.20 cap** (Lead · Design, 2026-12-16, as a recreation exception): one constant level of at most 0.75, never rising with the revs. Conditions: the Face light setting (Real by default, Dim, Dark), pixel orbit, idle dim when parked. Its levels for Dim and Dark are those of the shared rules, section 8, since 2026-12-22.
- **Ring and print outside the face** have their yes for the brighter terms of the shared rules, section 8: metal 0.30 with highlights at 0.75, print 0.60. Name `ref_01` and `ref_13` in the request; Lead · Design confirms it with the R0 of board v4 ([TASK.md](TASK.md), item 1).
- **White to red is one step, never a toggle** (Lead · Design, same day).
- **Rev Peak ghost:** one dim needle-blue pointer on the outer track. It freezes at the peak on an upshift or a fall of over 300 rpm, holds 0.5 s and fades in 150 ms.
- **Ring:** outer 270 px, inner 227 and its centre at (1920, 1795), as on board v4 ([TASK.md](TASK.md), item 1). Board v3.3 had 240, 216 and (1920, 1835).
- **Side panels show what the game sends:** front and rear tyre temperature, fuel, torque. Where the car has its outside temperature and clock stand the lap and the race position in an event, the average speed and the time driven in free roam. No clock: the game sends no time of day (2026-12-22). The real car's oil, coolant and pressure are dropped.
- **Menu:** the side gauges go out first, then the ring slides right by 0.23 of its diameter, as the real motor does. v3.3 took both side panels along.
- **AUTO needle:** orange-red, as in `ref_03`, `ref_13` and `ref_15`. `ref_02` shows a white one, so the real meter has both.
- **Ruled on board v4** (Lead · Design, 2026-12-22, no. 159 to 165): [TASK.md](TASK.md), items 1 and 2, has the answers in full. Where v3.3 differs from them, they count.

## TJX's words on this dash

No verdict of TJX's on this dash is on file. These bind it because it is a recreation:

- On the first `AmgOneF1` build: "nothing like the real life version".
- 2026-11-28, on the AMG recreations of this category: "each version i want as close as possible".
- 2026-12-01, on the merged `PorscheAnalog`, this family's pattern-setter: "amater hour".
- 2026-12-16, on BugattiTourbillon: "dont drift from the real one needs 1:1". Quote this one for the white face. The line "copy the real look over house rules" in Lead · Design's ruling comes from a note, not from TJX.

## The rev limiter

The meter's own Rev Indicator, red band and ring slots. Nothing stands beside them.

| State | What shows |
|---|---|
| Rest | the white face; a dim red-zone print from the shift point to the end of the scale; slots dim |
| Build-up | the band on the face's outer edge and slot pairs closing on 12 o'clock at 0.75, 0.85 and 0.93 of the shift point: green, amber, red; 2, 4 and 5 slots |
| Shift | the whole face goes to one steady red bath; its numerals are black with a white outline, gear and speed stay white; five top slots white-hot; the disc edge round the gear red |
| Limiter | the red sector's arc steady white-hot and all 12 slots steady; only a 7 degree keystone between 9 and 10 strobes (28 x 28 px on the board, no red); the gear stays steady (general rule D of 2026-12-22; v3.3 let it pulse at 2 Hz) |

In top gear there is no shift cue; the limiter still shows. The bath never toggles.

## What must be recognisable

One chunky metal ring that stands off the screen; the white SPORT face round its black middle; a dot at every 100 rpm; a red sector filling the whole band from 9 to 10; the middle stack of speed, gear and mode, with "x1000 RPM" beside the 0, as the mph car prints it (`ref_03`). Compare with `ref_01` and `ref_14`, and the ring with `ref_15`.

## Never

- A flat washer with black holes for a ring, or a flat grey face: both are in the pictures of 2026-12-16.
- A crest inside the ring as a decoration of our own. The logo zone is the driven car's logo or the driver's name.
- A flashing red face, a second speed readout, or a needle drawn over the speed or the gear.
- The v1 look: an opaque panel of text lists with a yellow arc.
- Anything that makes it `ValkyrieLmp1` (wheel screen, blue tach) or `PaganiHorologerie` (two dials with portholes).

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\lfa_v10_nurburgring\research\references\` (`ref_01` SPORT white, `ref_02` AUTO, `ref_03` AUTO at 5184 px, `ref_13` AUTO straight on, for proportions, `ref_14` red bath, `ref_15` the ring at its clearest; `SOURCES.md`) |
| Board in force | `D:\FH6\dashes\lfa_v10_nurburgring\boards\v3_3\`; check sheet in `D:\FH6\dashes\lfa_v10_nurburgring\boards\v3_2\check\CHECK_v3_2.md` |
| Board v4, not reviewed | `D:\FH6\dashes\lfa_v10_nurburgring\boards\v4\`: `gen_v4.mjs` writes one SVG for each state, `compose_v4.py` lays the ring over it, `ring\` holds the ring's look-dev |
| Rulings | `D:\FH6\dashes\lfa_v10_nurburgring\boards\v3_rule_calls_orch-reviewers\`, `D:\FH6\dashes\lfa_v10_nurburgring\boards\v3_2_review_orch-reviewers\` |
| R0 reports | `D:\FH6\dashes\lfa_v10_nurburgring\review\` |
| Masters (not checked) | `D:\FH6\dashes\lfa_v10_nurburgring\masters\` |
| First plates, refused | `D:\FH6\dashes\lfa_v10_nurburgring\archive\plate_v1_2026-12-16\` |
| Recipe | `tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs` on the branch |
| Prebuild ring | [prebuild/](../../../../../assets/clusters/lfa_v10_nurburgring/prebuild/) |

## Done means

The shared Done rule, and: the SPORT face beside `ref_01` and the bath beside `ref_14` are taken for the same meter by a cold reviewer; the tests prove both scales, the fall back to AUTO and the ghost; the Face light, orbit and idle dim work; every departure and the white-face ruling are quoted in `HANDOVER.md`.
