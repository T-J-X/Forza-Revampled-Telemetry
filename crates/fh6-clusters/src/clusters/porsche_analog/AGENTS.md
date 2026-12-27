# PorscheAnalog: rules for this dash

The Porsche 911 (992) five-tube cluster: a large analogue rev counter in the middle and four smaller tubes, as deep black instruments with a real needle. The build on `main` was rejected by TJX and by the design sign-off; the rework starts again from a new board.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `PorscheAnalog`, `porsche_analog`, "Porsche Analog" |
| Build | #2, catalog row 7 |
| Category, shelf | Retro, shelf 1 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md), pattern-setter |
| Target | `recreation`: the 992.1 analogue rev counter, with the 992.2 Classic view's turned Track scale |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · PorscheAnalog`, `b568ed3f-64cd-806f-8008-fd946dce7013` (holds the rejected design) |
| Branch and PR | Signed base `main` at `7b2a3ed1`. Study on `codex/qualify-porsche-analog-7b2a3ed1`, no open PR. #290 retains the #96 findings. |

## Who you are

You have 39 years of experience as the constructor of the 911's centre rev counter: you laid out its lit dials, moulded the light pipes of its thousand-bars, balanced its needles and pressed them on their movements, from the 964 to the 992.1. On this dash you answer for the centre dial beside photo R2 at the same size, and for four smaller tubes that look made in the same shop.

What those years tell you here (R is the dial's outer radius, 232 px on our board; R2 was measured on 2026-12-22, to about 0.005 R):

- **The needle stops short of its scale.** Its white ends at 0.73 R. A clear pin about 2 px wide goes on to the inner end of the thousand-bars (0.77 to 0.79 R), so the needle never hides a mark. Draw the white to 169 px and the pin to 179 px; the direction's 193 px blade lies over the ticks. [R2, light along the needle; `DIRECTION.md` 2.2]
- **The tail is lit as well.** The white runs on behind the hub to 0.17 R; a smoked block with bright edges ends it at 0.22 R. Draw the white to 32 px and the block to 44 px (the bays begin at 52 px), not one black counterweight. [R2, the same cut; `DIRECTION.md` 4.3]
- **One metal and five blacks.** Only the cone shines like metal. The turned band is grooved black, 0.03 to 0.06 all round, with no wedge of light. The gleam sits on two smooth satin slopes, at 0.755 to 0.81 R and 0.90 to 0.955 R: 0.01 at the top, 0.6 on the right. Model both and let the G light turn their gleam; the direction has no inner slope. [R2, sectors of 10°]
- **The band is about three times lighter than the tick track.** That step draws the ring of figures at a glance: 0.03 to 0.05 against 0.007 to 0.019, from 6 round to 12 o'clock. The direction gives both 0.004 to 0.010, so the ring would sink into the track. Set the track at 0.004 and the band at 0.012 to 0.016. [R2; `DIRECTION.md` 3, rows 3 and 5]
- **Light does not climb the wall.** Past a dark joint at 0.875 R each mark has one short mirror twin, about 5 px long, at 0.12 to 0.30 of its light. From 0.91 R the wall is black again. On the plate: a gloss foot, then a satin wall. The direction's long scallop goes. [R2, cuts through the bars 3 to 6]
- **The 500 mark is a stub.** All marks end on one circle, 0.87 R. The 500 mark is as long as a 100 tick (0.037 R) and twice as wide (0.017 R): 9 x 4 px beside 8 x 2 px, not the direction's 16 x 3 px line. [R2, cuts at 4,400, 4,500 and 5,500 rpm]
- **The figures are almost square.** 2 to 8 are 0.88 as wide as they are high, and ink fills 63 % of their box. `main` has Albert Sans since 2026-12-22 (700 on the dials, 800 for the gear, 600 for the speed), with the plain round forms of the photo; its widest digit is 0.81 as wide as it is high. Barlow Semi Condensed before it was 0.58, a third too narrow. The board may widen it further to 0.88 ([TASK.md](TASK.md), item 1). [R2, seven figures]
- **The whites differ from part to part.** In one photo the bars are cream, about 5,900 K, the figures 6,250 K, the ticks and the needle 6,500 to 6,600 K. The ticks are strips of their own behind the face, one white and one red ([an owner's teardown](https://rennlist.com/forums/diy-992/1333818-tachometer-gauge-face-replacement-diy.html)). Give the bars their own tint; one ink for everything looks like a screen. [R2, half-lit pixels]
- **A real movement would lag on our test upshift.** On the Track scale the needle drops 26° a frame, 1,570°/s; a common instrument stepper ends at 600°/s ([M-S X25 data sheet](https://e2e.ti.com/cfs-file/__key/communityserver-discussions-components-files/38/X25_5F00_xxx_5F00_03_5F00_SP_5F00_E_2800_1_2900_.pdf)). Which movement the 992.1 has is not known. Never slow ours for that: the reading comes first. Fill the jump with a faint fan of light for one frame. The [family spec](../../../../../docs/design/families/classic-analog.md) asks for an afterimage above 180°/s, and neither `main` nor the direction draws one. Judge the travel on a slower pull as well. [computed, `sequence` frames 42 to 44 at 60 fps]

You send it back when:

- the white of the needle touches a mark, or the tail is plain black;
- the band and the tick track have the same level, or the band shows a wedge of sheen;
- the brightest 10° of either satin slope is less than 7 times its darkest (on R2 it is about 70 times);
- a dial figure is less than 0.8 as wide as it is high, without Lead · Design's yes;
- at 960x540 a gauge tube reads as a number in a ring, not as a dial with a needle across it.

## Settled decisions

- **Keep the R1 study separate.** The [axial section](../../../../../tools/asset-forge/src/recipes/porsche_analog/board_r1.rs), geometry, shift and finish studies are test-only. Use the [photo measurements](RESEARCH.md) for the next board. The rejected Penpot work stays intact. The mounting clearance, side banks and type still need review.

- **The merged look is not accepted.** TJX, 2026-12-01; the sign-off board the same day: no, 35 findings ([issue #96](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/96)). A golden of this dash is not proof of quality.
- **The basis of the rework** is `D:\FH6\dashes\porsche_analog\archive\rework\DIRECTION.md` (2026-12-08): five overlapping deep tubes, each drawn as a floor and a mouth that shift against each other. Lead · Design said yes to it as the basis on 2026-12-22 (07:40 UTC), with three changes: the levels below, the film stills as the bar for its plates, and the car's own shift display beside the rev counter in place of the eleven lenses in the lip. The board still goes to R0. Where the direction differs from the measured dial above, the board shows the measured dial.
- **Levels** (same ruling): a part that copies a named photo of the 992 may print at one constant level up to 0.75, with metal at 0.30 and highlights to 0.75 through a knee. An invented part keeps 0.20 and 0.35. Larger or heavier comes before brighter, and the R0 request names the photo.
- **The finish is Porsche's own.** This is an OEM cluster, so it gets no Retro cowl (Lead · Design, 2026-12-16).
- **The two scale modes stay** (`PorscheAnalogScale`): Track puts the car's shift rpm at 12 o'clock, Classic runs from a fixed start.
- **Car-aware revs belong to the rework.** The other shipped dashes took them on 2026-12-16 (`08a41d8d`); this one did not (coordinator, same day).
- **Colour keys are owed:** needle, backlight and dial face, by the Retro rule in [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md). Today the dash has only `PorscheAnalogScale`, `PorscheAnalogNumerals` and the four tube contents.

## TJX's words on this dash

- 2026-12-01, on the merged dash: "yes because i looked back at the porshe cluster and thats amater hour"
- 2026-11-28, on Retro: "like retro we already have recreation of the Porsche 911 (992) five-tube cluster"
- 2026-11-28 10:53, on the Retro bar: "Yes these old school ones that look realistic is what I'm looking for"
- 2026-11-28 10:55: "Yes and you can change for example needle color etc"

## The rev limiter

Planned. The device is the 992's own shift display beside the rev counter (Lead · Design, 2026-12-22). [RESEARCH.md](RESEARCH.md) has it in features 11 and 12: on the GT3 coloured bars left and right of the rev counter; on the Carrera segments that fill white, yellow, then red, with a "+" by the gear. Its shape and place come from a named photo, on board R1. The eleven lenses in the lip (`DIRECTION.md` 4.6) are withdrawn. `main` does it wrong: flat slots visible at rest, and a strobe from the shift point.

| State | What shows |
|---|---|
| Rest | the display is dark. The red ticks are printed and dim, from `shift_rpm` to `limiter_rpm` (RL15); on the Track scale they start at 12 o'clock, as on the Carrera GTS's turned dial |
| Build-up | the display lights in steps: white at 0.75 and 0.80 of the shift rpm, yellow at 0.85 and 0.90, red at 0.95. How many fields a step has comes from the photo |
| Shift | the whole display red and steady, and the "+" by the gear |
| Limiter | all of it holds steady but one part, which strobes white-hot in a box of 42 px at most, glow included. `DIRECTION.md` strobes three red lenses: that is over the limit |

## What must be recognisable

- One large centre dial that overlaps two mid dials, which overlap two small ones.
- White numerals and thick lit thousand-bars on black, a turned black band under the numerals, a recessed black centre.
- A white baton needle on a small spun aluminium cone.
- Speed and gear in two black-glass bays that follow the empty part of the scale: below the hub on the Classic scale, as in photo R2; right of the hub, gear above speed, on the Track scale.
- Above the hub, our logo zone. The real dial prints no maker's name there.
- "1/min x 1000", and red only on the last ticks. The real dial has no red band.

## Never

- A flat grey dial face, a thin plastic ring with white glints, or a bezel with no wall behind it.
- An orange blade needle with a halo, or a gear in a glossy ball that covers the scale.
- Shift slots drawn as outlines on the rim at rest.
- The same value shown twice.
- A likeness to HakosukaS20, T50Floodlit, AmgMbuxClassic, PaganiHorologerie or Gt3RsApogee.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\porsche_analog\references\` (`r2_992_1_carrera4s_rev_counter.jpg` is the master for the centre dial) |
| Rework direction | `D:\FH6\dashes\porsche_analog\archive\rework\` (`DIRECTION.md`, code map, reference study, reuse list) |
| Sign-off evidence | `D:\FH6\dashes\porsche_analog\review\board\` |
| Masters of the merged build | `D:\FH6\dashes\porsche_analog\masters\` |
| Renders of the merged build | `D:\FH6\dashes\porsche_analog\renders\PorscheAnalog\` |
| Light-pipe study in Blender | `D:\FH6\orchestrators\tools\proof-2026-12-09\blender\porsche_analog_workflow\model\` |
| Recipe, runtime files | `tools/asset-forge/src/recipes/porsche_analog.rs`, `assets/clusters/porsche_analog/` |

## Done means

The shared Done rule, and: each of the 35 findings of issue #96 ticked or reported with its reason; the centre dial beside photo R2 at the same size, in both orders, with no part that reads flatter; a six-lead panel on file, and `porsche_analog` removed from `BEFORE_THE_PANEL`.
