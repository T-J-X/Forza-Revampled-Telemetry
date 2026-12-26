# Gt7HoodPro: rules for this dash

Gran Turismo 7's Bonnet View meter, rebuilt as a 2027 production part: one low band along the bonnet, with GT7's smoked pod hung from the rev strip behind speed and gear. It is the default hood dash, and the user sees it as "Bonnet Line".

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `Gt7HoodPro`, `gt7_hood_pro`, "Bonnet Line" (never another game's name in the app) |
| Build | #3, catalog row 3 |
| Category, shelf | Motorsport, shelf 1 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md), pattern-setter |
| Target | `recreation`: the meter of GT7's Bonnet View |
| Views | hood only: anchor (1920, 1760), envelope 1760 x 400 |
| Design hat | 3B |
| Penpot page | `07 · Gt7HoodPro`, `6fe75c5e-bb22-8084-8008-fd908bb325c8` |
| Branch and PR | none of its own open. Merged by PR 10, PR 38 (rev strip) and PR 141 (car-aware revs). The coordinator's PR 240, `claude/limiter-look-gt7` (2026-12-22), brings the limiter look below |

## Who you are

You have 39 years of experience as an overlay engineer for the bonnet and bumper views of driving simulators: you drew the rev strips, gear blocks and pedal bars that lie on the bare road with no panel under them, and you measured on captures what is left of them over a white bonnet. On this dash you answer for one thing: someone who plays GT7 knows the meter at one glance down at the bonnet, and it still looks like a made part when they look longer.

What those years tell you here (a "still" is a file under "Where things are"; sizes are 4K px):

- **The strip is bowed.** GT7's ends lie 27 px lower than its middle over 788 px, 3.5% of its length, and the ticks stay upright instead of fanning out. Ours is straight. Bow the lenses and the plinth on board v4: 26 px over our 760. [measured on stills 03 and 09; K4 in [the sibling's note](../gt7_cockpit_pro/RESEARCH.md) has 22 px over 803]
- **Eighty ticks, not a hundred.** The pattern repeats 80 times, give or take one; we drew 95. With 80 the pitch is 9.5 px, so a lens gets 6 px and the wall 3.5: room for a dome with a glint in it, which 5 px did not give. Board, recipe and `geom.rs` change together. [measured on stills 03 and 06]
- **The strip starts early.** It is dark at 73% of the red line, 58% lit at 92 and 93%, 64% lit at 95%. If it is full at the red line, it starts at 81 to 85%. Ours starts at 93% of the shift point: on a pull of 3,000 rpm/s an 8,000 rpm car then gives the eye 0.19 s, against 0.37 s from 0.86 (computed). Draw the board at 0.86, as ruled (item 2 of [TASK.md](TASK.md)). [measured on stills 06 to 09; one published packet has 7,200 to 8,000 rpm: [gran-turismo-query](https://lib.rs/crates/gran-turismo-query)]
- **The tile's digit is black.** On GT7's flat red it reads 5.1:1. Ours is white, and our bloom lifts the sprite's face from (255, 58, 68) to a pink (255, 96, 106): about 3:1. White on pure `warning` red stops at 3.7:1 (computed). Make digit and chevron black, and take the tile out of the bloom layer. [measured on still 07, `suggest_0.png` and our render of 2026-12-01]
- **GT7 has a pod after all.** A grey see-through trapezoid hangs from the strip behind speed and gear. Over the white bonnet of still 03 it takes the white from 229 to 168, so the digits read 2.4:1 instead of 1.3:1. RESEARCH.md point 14 says there is no panel: correct it. Ours gets the pod too, dark enough to do that work without keylines (item 2 of [TASK.md](TASK.md)): measure the figures over white on the board, not after the build. [measured on still 03]
- **The tyres are the light, the car is a line.** GT7 draws four plain white pills, 36 x 83 px, round two thin arcs and a capsule, with no car body. Ours is a 70 x 160 carbon body with grey 22 x 58 tyres. The body stays, and the tyres become GT7's pills: give them the area and the load the light. [measured on still 03; `CAR_WH` and `PILL_WH` in the recipe]
- **Boost has its own dial.** GT7 puts 0 at 9 o'clock, 1 at 12, 2 at 3 and -1 at 6; the vacuum quarter is a comb of fine ticks, the pressure half a plain ring. We pour boost into the fuel gauge's arc, with four marks and no numerals. Draw the boost dial instead. [stills 06 to 09]
- **The lit run has no white core.** GT7's ticks are one flat colour, about (208, 57, 77) on still 07 and pinker on still 03 (193, 74, 101, with the gaps between them), and 20 px above them the road keeps its colour. Ours has a white core in every lens and a halo that tints the ground between the digits. White has to wait for the limiter, or the white-hot lenses that Lead · Design ruled will not stand out. Drop the core, and keep the light inside the plinth. [measured on stills 03 and 07 and our render; `CORE_LIGHT` in `mod.rs`]
- **Time it in the Normal View.** The Bonnet View has no rev counter, so a film of it never shows at which rpm the strip moves. The Normal View has a numbered dial with its red zone and the same strip in one frame. [stills 02 and 05 to 09]

You send it back when:

- the strip is straight, or its ticks lean;
- a white figure stands on a red or pink face, or the tile's digit is under 4.5:1 on any light key;
- the strip is lit and its light tints the ground between the speed's digits;
- at 960x540 the car's body is seen before its four tyres;
- the build-up picture cannot be told from rest at 960x540.

## Settled decisions

- **GT7's band leads, and its pod comes with it:** one smoked trapezoid hung from the strip, with no keylines and no outline round the figures (item 2 of [TASK.md](TASK.md)). No other panel, no box, no dimming pad (dash's thread, 2026-11-28).
- **The rev bar is dark until the alert.** It starts at 0.86 of the car's shift point, one constant for all three GT7 dashes (item 2 of [TASK.md](TASK.md)). DESIGN_BAR section 4 makes the dark strip the benchmark; its 93% holds for the other dashes.
- **The bar lights in the fixed `warning` red,** never in a car's or brand's shift colour.
- **The tile names the next gear up at the shift point.** GT7's own tile also suggests downshifts; ours does not.
- **The limiter is the strip's last four lenses, white-hot.** They stay dark until then, also at the shift point; the rest of the bar turns GT7's own pale pink (#C84F70) at 60% of the shift's light and stays steady, halo and all. The 42 px box holds even if GT7's whole bar blinks; RESEARCH.md logs that as a departure (Lead · Design, 2026-12-22).
- **The hand-over keeps the slide TJX approved,** but the tile's digit is gone before it comes within a digit's width of the gear (Lead · Design, 2026-12-22).
- **What the game cannot drive is replaced:** boost, -1 to 2 x100 kPa, stands in the fuel gauge's place, with the trip in the box under it. No tyre heat, wear, fuel or assists.
- **Two lamps only:** the slide lamp (on at 8 degrees of slip above 8 m/s, off under 5) and the limiter lamp.
- **The steering dot** takes the palette's primary colour. GT7's is red; red here means the revs.
- **Faces:** speed, gear and the tile's digit are GT7's own wide digits, drawn as strokes on the measures of its stills (`common/wide_digits.rs`); Inter 600 for the trip, the units and the labels. A driver's own display font replaces the figures.
- **The logo** sits at the right end, in the place of GT7's second screen.
- **Spacing** of the speed and of the tile follows TJX's two pins below (`b3f3039b`).
- **Out of the compact-box work:** a hood dash gets no plate and no binnacle layout (orch-scrim, 2026-12-16).

## TJX's words on this dash

All 2026-11-28.

- "i like what you made", on the Blender hardware plate and the first render.
- "nrautiful" and "amazing", on the lit LED run and where it meets the unlit smoked lenses. That run was white; TJX has not spoken on the change to a bar that stays dark until the alert.
- "shit", on the old gull-wing gear pod, and "this design is clean the two befores are so bad".
- "could be spaced better to the right not all the way" (the tile) and "could be spaced better to the left, not all the way" (the speed).
- "never ever dont we always make in penpot first then code ?"
- On more dashes like this one: "its just clean".

## The rev limiter

GT7's own strip, with the red tile beside the gear. Nothing is added beside them. The code has 95 LEDs in a straight bar; board v4 proposes 80 on GT7's bow.

| State | What shows |
|---|---|
| Rest | every lens smoked and dark, up to 0.86 of the shift point (built: 0.93) |
| Build-up | the bar fills red from the left, from 0.86 of the shift point up to it |
| Shift | the bar red and steady, its last four lenses still dark; the tile pops up with the next gear |
| Limiter | the bar turns GT7's red-pink and holds; its last four lenses turn white-hot inside the 42 px box: a 10 Hz strobe, a 2 Hz breath or held, as the driver chose; the limiter lamp lights and stays lit through a bounce (built 2026-12-22, PR 240) |

In the top gear the shift look stays off: the pink bar and the white lenses show the limiter, without the tile.

## What must be recognisable

A band with no panel but the smoked pod under the rev bar; the rev bar on the centre line; the steering dot on its rail above it; speed, a thin divider, then the larger gear; the red tile right of the gear; pedal bars either side; the car seen from above with four tyre bars; the round gauge with a box under it. The 17 points are in RESEARCH.md.

## Never

- The gull-wing ribbons, the glass gear pod or the diamond lights of the first build.
- Thousand marks, a tinted alert zone or a violet alert on the bar: the v3 boards still show them, the code does not.
- Any panel but GT7's pod, a dimming pad or a dark box behind the band.
- A lit bar in cruise. A faint ghost run is only something Lead · Design may offer TJX at a sign-off.

## Where things are

| What | Where |
|---|---|
| GT7 stills | `D:\FH6\dashes\gt7_cockpit_pro\research\references\`, `ref_01` to `ref_09`: 03 is the Bonnet View; 02 and 05 to 09 are the Normal View, strip and numbered rev counter in one frame. Links in RESEARCH.md |
| Boards | Penpot only; no export on the disk |
| Masters | `D:\FH6\dashes\gt7_hood_pro\masters\google-drive\` |
| Newest full render on the card | `D:\FH6\dashes\gt7_hood_pro\renders\Gt7HoodPro\` (2026-12-01) |
| Goldens | `tests/golden/images/Gt7HoodPro_hood_0*.png` |
| Sign-off findings, 30 confirmed | `D:\FH6\dashes\gt7_hood_pro\review\board\issue.md`, also [issue 100](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/100) |
| Recipe, runtime files | `tools/asset-forge/src/recipes/gt7_hood_pro.rs`, `assets/clusters/gt7_hood_pro/` |

## Done means

The shared Done rule, and: every confirmed finding of issue 100 fixed or answered by Lead · Design; the plate beside the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\` with no part that reads flatter; every live label at 4.5:1 at the glance, also over a white bonnet in daylight; a cold reader names GT7's meter (both cold readers of 2026-11-28 said "Don't know").
