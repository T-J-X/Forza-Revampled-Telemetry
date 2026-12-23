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

- **The needle is two parts.** An open fork of two steel rails crosses the silver. Just outside it the needle becomes one solid lit blade: on E1 the blade is over 20 times as bright as the ring, the fork 3 to 5 times as bright as the silver. On light silver a white blade has a contrast of at most 2.6 to 1, and over 12 to 1 on the black ring, so the blade has to carry the reading; the shadow comes second. Ours since board v4.1: the slot is open from the hub to r 73, the two bars run into one neck at r 85 to 101, the white blade lies from r 101 to 148 and is 8 px wide. It is lacquer with a ridge along it, so its two sides take the light differently: 0.92 on the side that faces the key, 0.42 on the other, 0.68 together (Lead · Design, 2026-12-22 22:59). [A2, A3, A8, G1, E1]
- **Nothing crosses the porthole.** The wheel has 30 teeth and four spokes, and one polished domed cap on its axis, 0.27 of the wheel's radius; the gilt part lies behind the wheel. It lies behind a broad dark cover that runs down to two small screws. Cover 52 px, hole 37, wheel 32, cap 9 (orch-hypercar, 2026-12-22 11:16; board v4.2). [C2, C3, D1, D2, G1, E1]
- **Light metal in low light, black ring.** The metal has the colour of real aluminium, and the exposure goes down until the body is dark, as in TJX's film render: there the lit part has a median of 0.034 at the dash's size, and 7% of it lies over 0.20. A daylight photo sets no level, because its exposure is the photographer's: plate v7.13 was lifted to R0's 0.22 to 0.30, came to a median of 0.119 and was taken back. What the photo does set is the order: lips, silver, body, ring, each a clear step under the last. [film render `al-0900.png`; film bar, 2026-12-22 20:06]
- **A flat face under a parallel camera has one grey,** whatever the lamps do, because it mirrors one spot of the room. So the whole binnacle leans very slightly toward the driver's eye, as a shallow dome, and its body falls off to the outline. That is where the light's travel comes from (`seen` and `shouldered` in `shape.rs`). [plates v7.13 and v8]
- **Machined lines need light metal.** They stand upright, 6 px apart, each with its own depth (A10): E1 (reference 01) shows 3.05 to 3.12 of its own px to a line, which is 6.0 to 6.2 px here. A2 to A4 and B2 show wider bands that are moiré of the camera, not lines, and the 8 px of board v4.0 came from them. The coupe of C2 has no lines: its face is bead-blasted. [E1; measured 2026-12-22]
- **The almond belongs to the dial.** Over each hub lies a pointed almond plate, about 93 x 17 px, its middle about 45 px above the hub's. R0 passed the board without it, because the name on it would bake in a maker. Cut blank it bakes in none, so each dial has its almond, blank, 1 px proud, with a fine line round its edge (Lead · Design, 2026-12-22 12:35). [A8, A9, C3, E1]
- **The red is print.** With the needle at 0 the car shows a red 7 and three heavy red ticks at the end of its rev scale. So does ours (Lead · Design, 2026-12-22): every figure and tick from the live shift point to the end of the scale is print in #E0241A, relative luminance 0.17, under the 0.20 for rest, and the ticks are heavy and long. At the shift the same print lights up (#FF5B45, with a glow) and stays steady. No red band is drawn beside it, so the arc that grows has no rival. [E1 for the red, C2 for the three ticks; `stages.rs`, `draw.rs`]
- **A gauge motor has a top speed.** The X27, a common one, turns at most 600 degrees a second. A sweep over our 270 degrees takes it 0.45 s, 0.47 s with its run-up and stop: 0.47 s each way is the least there can be. **The Utopia itself takes 1.0 s up and 1.0 s back,** an even 270 degrees a second, both hands together, no wait at the top ([film](https://www.youtube.com/watch?v=cdRl8yJBVQY); RESEARCH.md, "The start-up film"). The code has 0.47 s until TASK.md's first step is done. [[X27 motor specification](https://4tronix.co.uk/zeropoint/x27_spec.pdf), read as a search extract; RESEARCH.md, "Step 1 completed ahead", item 14]
- **Silver shows a fan, not a tone.** Centre and hub are turned: on A8 the angle alone explains 85% of the light on the centre's lower part and 84% on the hub (A9 gives 38% and 77%, under a reflection in the glass). v6.1 had a polished dome and came back as an even grey disc; v7.12 had a visible grain of 3 to 5% and read as leather. Turn it, keep it smooth, give it one key, and let the fan move with lateral G. [A8, A9, G1; stage 4 of plates v6.1 and v7.12]
- **The screen has its own type and its own two colours.** A wide geometric sans, with a round one-storey a and a circle for the o; of the repo's fonts Outfit comes closest (measured beside D2 and A7). Labels are yellow-green in mixed case, figures and scales warm cream, the neighbouring gears yellow-green on a faint glow, the unit small and close behind its figure; the two lines fade out at both ends. Nothing on it is cyan or yellow, as our boards had it up to v4.1. [D2, A7, E1; board v4.2]

You send it back when:

- the blade over the ring is under 7 px wide at its inner end, or a numeral of its own dial beats it at the glance;
- a bar, a stone or its gold seat shows in a porthole, or the wheel fills more than two thirds of its cover;
- beside the film render, at its own size, the dash is lighter or more even than the film, or a large face keeps one tone from edge to edge (under 2.3 times from its darkest to its lightest twentieth);
- the silver is not a step above the body;
- a collar has the same light all the way round;
- the machined lines beat at 1:1.

A ruling by Lead · Design goes before any of these.

## Settled decisions

- **The Utopia leads, not the brief:** revs left, speed right. No guilloché faces, pedal fans or turning bezel: none is on the real car.
- **No shift lights.** The rev dial's own chapter ring is the instrument (rev-limiter law).
- **Boards v4.0 and v4.1 passed R0** (Lead · Design, 2026-12-22 07:30 and 11:19 UTC): upright machined lines, a flat turned silver centre with a bevel, a step and two screws, the hub at 0.155 of the lip, smooth collars, the speed in figures over the crossbar, two bowed light lines round the gear, the carbon brow, dark warning-light windows. All departures logged in the two requests stand but one: the almond on the silver centre came after all, blank. orch-hypercar's details are built in: the gap between the speed and its unit, the brow's ends that round over beside the screws, the car's porthole.
- **The metal is the light aluminium of A1, B1 and D1,** not dark titanium (R0), in the light of TJX's film. The photo decides shape, parts, colours, lettering and layout; the film decides light, exposure and depth (film bar, 2026-12-22 20:01). So R0's levels for the body no longer hold. The exposure is -3 stops with no lift afterwards, and the highlights roll off from 0.08 to a cap of 0.35 on every light key. The printed ring stays satin black. Face light gives a calmer night look still.
- **The key lights from the upper left.** Lap, south strip and right wall stay weaker than it, so the lower band is about twice as light under the left dial as under the right one (Lead · Design, 2026-12-22 22:59).
- **Of the ruling of 2026-12-16** (`LEAD-DESIGN-R3-RULING.md`) three parts stand: the satin-black chapter ring, the lit outer rim, white to lavender, at 0.20 or less, and the LIFTER button. The dome, the diagonal fluting and the hub of 0.17 are replaced.
- **Scales** as measured on the car (A3, G1; board v4.1): both dials sweep 270 degrees, from 7:30 to 4:30. Revs: a tick every 250 rpm, the end per car. **mph is the default** (TJX: "we do mph"): 0, 20, then every 30 to 230, a tick every 5; 230 mph stands where the car prints 370 km/h. km/h prints the car's own figures: 0, 20, 50, 80, 110, 140, 170, 200, 230, 260, 290, 320, 350, 370. No photo of a real mph dial could be read (`references\SOURCES.md`).
- **Between the dials**: the gear on a rolling drum between the two lines (window 150 px wide, numeral 118 px high), four figures, the speed, a boost and a fuel bar, a logo zone of 250 x 44 px. In every picture the zone holds TJX's own pearl logo, about 75 px wide and at 0.60 of its own light; in the game the logo follows the car.
- **The outside frame is a choice** (TJX, 2026-12-22 22:05). The OSD's Housing row takes the milled body away. Both dials then stand as they are, and the screen has a rolled edge of its own (`screen_alone_k0` to `k2`). The dials get a small render of their own: cut out of the plate, the brow still shows in their collars, and at the collar's foot (r 194.6) the ends of the body's lines stay as a dashed ring. Until it is there they are cut at r 193 (Asset check, 2026-12-23). With the frame the dash is closed at the back and needs no ground over a dimmed car display; without it, it stands on black. It must look finished both ways, so every board shows both.
- **Only data the game sends.** Torque took the oil row; there is no drive-mode label. Tyre and trip rows give way to lateral and longitudinal G when they are not sent.
- **Print** is warm cream, #E8DEC8, at one constant level, 0.75 at most (recreation terms, 2026-12-22). The live figures and the two bars are a step brighter, #F3E9D3: print never outshines them. The white end of a hand counts as print, 0.68 over its whole width (RL18), so at the squint the hands stand level with these figures and no longer over them (Lead · Design, 2026-12-22 22:59).
- **The hub lamp stays steady red on the limiter** (Lead · Design, yes). So does the band: at the limiter it is red, the white tip beside it flashes (Lead · Design, 2026-12-22 18:39).
- **Plate v8 is as real as TJX's film render** at the dash's own size (Lead · Design, 2026-12-22 22:59; Project Lead 23:09).
- **Board v4.4 passed stage 4** (Lead · Design, 2026-12-22 19:32), and its shapes, parts, colours, lettering, layout, shift and limiter stay passed. Settled with it: the red figure stays at its 0.17 at rest, as slim as the car's (1.4:1 at the glance; the 1.9:1 it was passed at had the old silver's light in its box); the gilt wheel behind the crown wheel stays; the torque's unit stands on its label's line in every state, 10 px or more clear of the lit line; every glow fades out softly.

## TJX's words on this dash

None on its look is on file. TJX had it started on 2026-12-15 ("start Pagani") and has not commented on a board or a render. TJX's words on the period analogue dashes bind here too:

- 2026-12-01, on PorscheAnalog: "amater hour"
- 2026-12-21, on the Blender renders of the Bugatti film, which are now the bar: "it looks insane realistic compared to what you did"
- 2026-12-22, on BugattiTourbillon live on the screen: "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners"
- 2026-12-22, for every dash, on the outside frame: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option"
- 2026-12-22, for every dash, on what it stands on: "Remember sometimes we just dim the original display or dash cluster in place of mine it might need oiled background / housing with some bevel like carbon or other material or it might flow nice without tell all chats"
- 2026-12-22, for every dash, on the logo: "For all dashes instead of using Porsche use my logo in the film color the white pearlescent version but to fit like a normal car logo brand or name"

## The rev limiter

The chapter ring of the rev dial is the instrument. The two bowed light lines round the gear, as the car's own screen draws them, and the lamp in the hub follow it (R0, point 4). Nothing is added beside them.

| State | What shows |
|---|---|
| Rest | the two lines white; the scale's red end as dark print, from the car's shift point up |
| Build-up | a cream arc grows on the chapter ring from 85% of the shift point; not in the car's top gear, where only the limiter shows (RL17) |
| Shift | the red end lights up; the arc full in the warm shift colour, lines and hub lamp warm, all steady |
| Limiter | ring sector, lines and hub lamp steady red; only the last 11 degrees (31 px) strobe at 10 Hz, white-hot and lit first, behind a thin black seam. Reduced flash: a 2 Hz breath |

The limiter look holds for half a second after the last limiter frame (`limiter_held`), so an engine that bounces off its limiter moves only the tip, which reads `on_limiter`. In top gear, where no shift is due, the build-up and the shift look stay off (`no_shift_cue`) and nothing stands under the gear on its drum (`top_gear`). The tip follows the driver's limiter style: strobe, breath or steady.

## What must be recognisable

- One crescent-shaped binnacle with two equal dials and the screen between them, its top above the dials' tops.
- A smooth collar of light metal with a polished lip, a black chapter ring and a brighter silver centre on each dial.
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
| Boards | `D:\FH6\dashes\pagani_horologerie\boards\v3.5\` (hardware), `D:\FH6\dashes\pagani_horologerie\boards\v3.6\` (needle shadow), `D:\FH6\dashes\pagani_horologerie\boards\v4.1\` (passed), `D:\FH6\dashes\pagani_horologerie\boards\v4.2\` (`gen52.mjs` live layer; the hardware is a Blender look render), `D:\FH6\dashes\pagani_horologerie\boards\v4.3\` (the final plate; live figures a step brighter, the logo at the size the app draws it, the car's top gear), `D:\FH6\dashes\pagani_horologerie\boards\v4.4\` (soft glows, the torque's unit by its label), `D:\FH6\dashes\pagani_horologerie\boards\v4.5\` (plate v8, hands with two sides, TJX's logo, with and without the outside frame) |
| Masters | `D:\FH6\dashes\pagani_horologerie\masters\hero_pagani_plate_cockpit\` |
| Newest pictures | the last rows of `D:\FH6\dashes\pagani_horologerie\POSTS.md` |
| Rulings and reports | R0 of board v4.0: `D:\FH6\dashes\pagani_horologerie\boards\v4.0_review_orch-reviewers\FINDINGS.md`. The porthole sheet: `D:\FH6\dashes\pagani_horologerie\review\orch_v4.1_20261222\porthole_car_vs_v4.1.png`. Under `D:\FH6\dashes\pagani_horologerie\review\`: `r1_gate_182a5b4d`, `r1_regate_1023ebf6`, `plate_v6.1_stage4_review_orch-reviewers` |
| Asset check record | `D:\FH6\orchestrators\tools\asset-checks\pagani_horologerie.md` |
| Recipe | `tools/asset-forge/src/recipes/pagani_horologerie.rs` on the branch |

## Done means

The shared Done rule, and: the plate beside A1, B1 and D1 at one size, part by part the same; beside TJX's film render, at its own size, as real, yes or no; the silver centre beside a photo of real polished silver with no part that reads as grey paint; the dash finished with its outside frame and without it; no hand dimmer than its own dial's figures; the wheels never past their aliasing limit.
