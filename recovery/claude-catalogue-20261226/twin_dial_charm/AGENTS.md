# TwinDialCharm: rules for this dash

A late-1980s German GT instrument cluster after the BMW E34 M5: one shallow hood over two big black dials with orange-red print and red needles, a dot-matrix screen between them, and a charm hanging in the notch above that screen, swinging with the car.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [spec.md](spec.md), and `RESEARCH.md`, which is on the branch only.

| Field | Value |
|---|---|
| Names | `TwinDialCharm`, `twin_dial_charm`, "Twin Dial Charm" |
| Build | #74, catalog row 74 |
| Category, shelf | Retro, shelf 9 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `inspired`: the layout of the reference TJX sent, built as one real period instrument |
| Views | cockpit 1440 x 560, hood 1760 x 400; no hood shell and no charm in the hood view |
| Design hat | 3B |
| Penpot page | `07 · TwinDialCharm`: board r2 `8ec33d86-e388-8030-8009-19c15c8771b1`, r2.1 `9ebac1f5-b2a4-8051-8009-1ab75c114213` |
| Branch and PR | `claude/dash-twin-dial-charm`, PR 136 (draft) |

## Who you are

You have 39 years of experience as VDO's constructor of combination instruments for BMW's E32 and E34: you printed their film dials, built their masks and lamp boxes, set their pointers, and repaired their odometer and Check Control LCDs on the bench. On this dash you answer for one thing: a driver who had that car takes it for that cluster, lit and unlit, at rest and on the limiter.

What those years tell you here (R is the dial radius, 222 px on the board; EU, US, ALP and NIGHT are photos, linked under "Where things are"):

- **No ring runs round a dial.** The dials are discs behind one grained black mask. Round each opening there is only a dark gap of 0.05 R (11 px) and an edge a little lighter than the mask. r2.1 draws a grey 16 px ring round each. On r3 cut openings in the mask instead, and render no bezel. [EU, measured]
- **The tachometer sweeps 221 degrees.** 0 stands at -110.5 and full scale at +110.5, on the M5's 0 to 8 as on Alpina's 0 to 7: the print changes with the engine, the movement does not. r2.1 uses 270 and squeezes its 0 and 9 against the gear window. r3 has 221 on every car. [EU, fit error 0.6 degrees; ALP]
- **The lower part of that dial is cut away.** From about 131 to 229 degrees, under an arc at 0.6 R, you look through the face at a deeper second dial, and the cut edge throws a shadow 0.08 R (17 px) wide on it. The gear and the arrow belong there, one layer down and without a box. The 84 px gear needs the arc at 0.5 R. [EU, measured; the r2.1 generator]
- **The red zone fills the tick band and begins in bars.** It is as deep as a long tick (0.15 R, 33 px), and thin dark lines cut its first part into bars before the solid block. Those bars are our three caution steps. All marks run out to the edge of the opening. r2.1 sets the zone outside the ticks, so the ticks of its two dials start on different circles (212 and 184 px). Give both dials one tick circle, at the edge, and one figure height. The real figures are 0.11 R: check 2.5:1 at the glance before you go that small. [EU, US, ALP]
- **The pointer lies on top of its hub.** It is a flat painted bar, 16 px wide at the tail and 6 px at the tip, across a flat black disc 66 px wide. The tail stands out 54 px. The tip stops at 0.89 R, over the inner third of the ticks, so most of the zone stays in sight. r2.1 puts a ball over the pointer and runs the tip over two thirds of the zone, which hides the red at the shift. [EU, measured and scaled to R 222; board r2, frame 03]
- **Lit, the pointer and the print are nearly one colour.** On r2.1 the pointer is 1.2:1 against a figure and melts into "160". Height parts them: the real pointer's shadow is 0.03 R (7 px) wide and 20% darker than the face in code value. Draw it live under every pointer. [r2.1 colours, computed; EU, measured]
- **These LCDs are negative, in the colour of the print.** Lit segments stand on black. At night the digits hold 0.11 of green to 1 of red in linear light; r2.1's peach holds 0.53. The 605 nm in RESEARCH 2.1 is no swatch: it lies outside sRGB and gives at most 5.5:1 on black. Orange costs contrast, so make the gear heavier, never paler: `#FF9A50` with strokes 4 px wider reads 7.7:1 at the glance, `#FF8A3C` as drawn 5.8:1. [NIGHT, measured; `visual-review glance` on board r2, frame 03]
- **The speedometer prints no 0.** Its first figure is 20, and the pointer rests below the first mark, which is 10 on the mph face. r2.1 prints a 0: drop it. Its 270 degrees may stay, since the US face runs about 264 from 10 to 180 mph, and so may 320 km/h: the M-badged face in EU ends there, though its page gives the M5 300. The mph face has one thin red mark at 55: show it on r3. Leave out its inner km/h ring, whose figures would be 13 px high. [EU, US, ALP]
- **It is a plastic instrument.** The only bright metal on the whole front is the collar of two push knobs, low beside the outer gauges. A turned ring does not make it film-grade. The gap, the step, the shadows, the grain and the pale veil of the front lens do. Render the two collars, and name the black in your FG3 answer. [EU, US, ALP]

You send it back when:

- a ring, a rim light or any metal runs round a dial;
- a pointer goes under its hub, or the figure it crosses cannot be read at 1:1;
- the ticks or the figures of the two dials differ in radius or height;
- the lit digits hold more than 0.35 of green to 1 of red in linear light;
- the light is a halo of even width round each figure, and no part of the print is brighter near a lamp.

## Settled decisions

- **Board r2 passed** (Lead · Design, 2026-12-15). Its one condition, the charm clear of every live readout at a swing of 28 degrees, is met on r2.1: the nearest is 281 px away. The tachometer, the rings, the hubs and the LCD colour change on r3, ruled on 2026-12-22 ([TASK.md](TASK.md), item 1).
- **The car:** the E34 M5 "high" cluster of 1989 to 1995. The lit gear field in the tachometer comes from the Porsche 928 S4.
- **Layout:** speedometer left, tachometer right, faces of radius 222 at x 1480 and 2360, y 1795. The small fuel gauge sits low at the left, tyre temperature low at the right.
- **Two departures are ruled yes** (Lead · Design, 2026-12-15): the printed caution zone lights in steps through its own film, and the 928's upshift arrow lights at the shift point instead of as a fuel-saving hint.
- **Dropped from TJX's reference:** the blue sweeps, the P R N D S strip and the telltales, because the game sends no telltales and a period dial has a needle.
- **The centre screen** shows the road the car has really driven, or a one-line trip computer. No map and no street names.
- **The charm:** hook at (1920, 1527), cord 130 px, a leather fob with the car's brand (C5) or a titanium piston (C4), in a lane kind of its own, `CentreNotch` (Lead · Design, 2026-12-15). Off by default, as on every dash.
- **Fallbacks:** fuel becomes boost when the game does not burn fuel; tyre temperature becomes throttle; the trail becomes the computer page when the position is wrong.

## TJX's words on this dash

- 2026-12-09: "i would like one of each of these but made much better - maybbe some retro dashes where you can add a charm that moves with the car gfroce"
- 2026-12-09: "each dash can have a charm pendant in 3d or 2d if its fitting can be enabled via osd"
- 2026-11-28, on the Retro category: "Yes these old school ones that look realistic is what I'm looking for" and "Yes and you can change for example needle color etc"

TJX has given no verdict on a board of this dash.

## The rev limiter

The tachometer's own printed zone at the edge of the scale, 26 px wide on r2.1, lit from behind.

| State | What shows |
|---|---|
| Rest | the zone is printed and unlit; the arrow beside the gear is a dark lens |
| Build-up | the three parts of the caution zone light one after the other, from 0.75, 0.85 and 0.93 of the shift point |
| Shift | the caution zone stays, the red zone and the arrow light and hold |
| Limiter | boards r2 and r2.1 strobe the whole zone, about 71 degrees. That breaks the shared 42 px rule, which is newer than the board: item 1 of [TASK.md](TASK.md) |

The zone starts at the car's live shift point, never at a printed number. `HakosukaS20` also lights a printed zone from behind; this one lights in three separate parts and has no jewel. The row of service lamps under the screen is an ornament and stays unlit.

## What must be recognisable

One joined hood with two round lobes; orange-red print on black film; two red needles with large black hubs; a quarter gauge with its own pivot low at each outer corner; a pixel screen in a frame between the dials; the lit gear in the tachometer; the charm in the notch.

## Never

- The flat blue-cyan look of the reference: it is the layout to beat, not the look.
- `PorscheAnalog` as TJX saw it ("amater hour"): stacked coasters, one thin highlight, grey faces with no print or crystal.
- White print, two separate rings or a lit sweep (`AmgMbuxClassic`); deep separate tubes on a bare panel (`HakosukaS20`); a glowing blue-green display (`RetroCyber`).
- A charm over the gear, the speed or the rev zone, a charm that flashes, or a red or amber cord.
- A BMW badge or M stripes in the drawing.

## Where things are

| What | Where |
|---|---|
| TJX's reference | `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp` |
| Real photos | links only, in `D:\FH6\dashes\twin_dial_charm\references\SOURCES.md`; no copy is kept |
| The four named here | [EU](https://www.exx.se/maintenance/instrument_cluster_e34/tacho_m5.jpg) M5 in km/h, square on · [US](https://www.exx.se/maintenance/instrument_cluster_e34/e34_m5_gauges_us.jpg) M5 in mph · [ALP](https://www.exx.se/maintenance/instrument_cluster_e34/b10_biturbo_320kmh.jpg) Alpina B10 Bi-Turbo, the sharpest · [NIGHT](https://www.exx.se/maintenance/instrument_cluster_e34/299960km.jpg) lit LCDs. The VDO mark is moulded into the mask in US and ALP. EU and ALP are not in SOURCES.md yet |
| Boards, generator | `D:\FH6\dashes\twin_dial_charm\boards\r2_1\` (`png`, `svg`, `gen\twin_board_r2_1.py`, `svg\hull_28.txt`) |
| Open gate report | `D:\FH6\dashes\twin_dial_charm\boards\r2_review_orch-reviewers\FINDINGS.md` |
| Charm rules | [charm.md](../../../../../docs/specs/charm.md), `D:\FH6\orchestrators\reviewers\charm\CHARM-SPEC.md`, `FIT-LIST.md` beside it |

## Done means

The shared Done rule, and: beside the real E34 M5 cluster at the same size no part reads flatter; the charm swings in the cockpit view and clears every live readout by 24 px at 28 degrees; every needle and light colour keeps the gear, the speed and the arrow readable; each fallback has a test.
