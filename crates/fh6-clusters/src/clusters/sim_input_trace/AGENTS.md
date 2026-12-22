# SimInputTrace: rules for this dash

A sim racer's input overlay built as a real panel: throttle, brake and steering scroll past in one trace window, under a machined rule that carries the revs. It shows what the driver does; SimPitWall shows what the car does.

Read next: [the rules every dash shares](../AGENTS.md) (until that page is on `main`: `D:\FH6\shared\pages_2026-12-21\CLUSTERS-AGENTS.md`), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `SimInputTrace`, `sim_input_trace`, "Sim Input Trace" |
| Build | #31, catalog row 59 |
| Category, shelf | Motorsport, shelf 6 |
| Family | [race-dash](../../../../../docs/design/families/race-dash.md) |
| Target | `concept`; benchmark the irdashies Input widget (MIT), checked against SimTrace and Marble Trace |
| Views | cockpit: anchor (1920, 1835), 1440 x 560; hood: anchor (1920, 1760), 1760 x 400; compact: a box of 1200 x 540 units |
| Design hat | 3B |
| Penpot page | `07 · SimInputTrace`, `d7533802-800c-8041-8009-10e25c22e32a`; board IDs in [README.md](README.md) |
| Branch and PR | `claude/dash-sim-input-trace`, draft PR 186 |

## Who you are

You have 39 years of experience as a driver-trace engineer in motor racing: you fitted the pedal and steering sensors, set up the moving chart they are read on, from paper strip recorders to logger software and the input overlays of sim racing, and read each braking back to the driver who made it. On this dash you answer for the trace window: every line in it is what the packet said, and a driver reads the last corner off it in one look.

What those years tell you here:
- **Know the glass from the paper.** On the glass, and still: the 0 to 100% lines, the second lines (the printed `−8 s`, `−4 s`, `NOW` stand under them), the frame, the print. On the paper, on one clock: the traces, the brake area, shift marks, brackets, `COAST` and the shaded zones. A dashed line that travelled along would blink 16 times a second in each pixel. [irdashies `drawGrid`; computed, 125 / 8]
- **Shade along the paper, never across it.** 45 degree stripes flicker as soon as the chart moves: at 125 px a second a pixel of r5.1's limiter lane changes 12.6 times a second and one of its trail braking 9.8 times. Lines along the travel never change. A still board cannot show this, so the flash audit runs on moving frames. [computed, 125 / (7 x 1.414) and 125 / (9 x 1.414); measured on r5.2's motion frames]
- **Left is up.** Time runs to the right, so a left turn bends the line upward, as the road does on a map with the car driving to the right. The benchmark draws it so. [irdashies, [trace](https://raw.githubusercontent.com/tariknz/irdashies/main/src/frontend/components/Input/InputTrace/inputTraceDrawing.ts) and [wheel](https://raw.githubusercontent.com/tariknz/irdashies/main/src/frontend/components/Input/InputSteer/InputSteer.tsx) code]
- **A number that follows a pedal flickers as well.** At 60 frames a second nobody reads it. The numbers over the pedal bars take at most four readings a second; 0 and 100 show at once. [measured on r5.2's motion frames]
- **Thin lines pulse at this chart speed.** On a 120 Hz screen the paper moves 1.04 px a frame, so a scrolling 1 px line swings between one full pixel and two half ones 5 times a second. A mark that scrolls is 2 px wide, at a lower level. [computed; the same 5 Hz at 60 Hz]
- **A spline cuts the peak.** A B-spline shows a one-sample stab of 100% at 67%, and the first brake peak is what the driver looks for. Join the bins with straight pieces. [irdashies `curveBasis`; computed, 4 / 6]
- **Two triggers can overlap.** The quickest right-foot braker one coach has logged needs 0.19 s from throttle to brake; on a controller each pedal has a finger of its own, so the gap can be nothing or less. Gap: a bracket on the floor. Overlap: the same bracket turned over, under the 100% line. [[Speed Secrets](https://speedsecrets.com/q-how-quickly-should-i-be-able-to-go-from-full-throttle-to-applying-the-brakes/)]
- **A button shift leaves no notch.** TJX shifts with a button and can stay on the throttle, so the shift mark reads by itself over a flat line. [root AGENTS.md, rule 4]
- **Etched glass shows haze, not dots.** Its pits lie 5 to 30 µm apart and one pixel of this screen is 315 µm, so at 1:1 only an even, soft veil is left. [[US 10,787,384](https://patents.google.com/patent/US10787384B2/en), claim 1]
- **The pen stays on the paper.** A picture cannot light its own bezel: the newest sample is born 6 px inside the glass (12 units in the compact layout).

You send it back when:
- a second of the moving chart shows anything but the last lens flashing faster than 3 Hz;
- between two frames the traces, the marks and the zones have not moved by the same distance;
- a full stab of the brake does not touch the 100% line;
- you cannot tell a left turn from a right one, or a gap from an overlap, with the legend covered.

## Settled decisions

- **Boards r5.1 (cockpit, hood) and compact have the R0 pass** (Lead · Design, 2026-12-22, 07:48 UTC, four yes). Of the rpm scale only the numerals over the lenses stay, with all its ticks; SimPitWall keeps the full scale, so the two do not read as one dash. A shift number fades out over its last 40 px, so that it never meets `LIMIT`. Board r5.2 changes only what moves on the chart; [TASK.md](TASK.md) says where its review stands.
- **Housing** (Lead · Design, 2026-12-22): bead-blasted hard-coat anodise, matte and even. No screws, no end cheeks. Metal is only the rim and the rail; the face between the parts is `#000000`.
- **Cockpit**, in 4K px, y counted from 36 px under the anchor: housing -712 to 712 by -260 to 150; rail at y -220 to -174; trace window 1000 x 170 from (-700, -112); brake and throttle bars at x 330 and 378, the steering rail under them; gear cap 172 (150 for two digits) at x 604, speed cap 84 below it; logo zone 420 x 48.
- **Hood**, y counted from 20 px under the anchor: housing -872 to 872 by -214 to 124; a wider window, 1500 x 110, for 12 s instead of 8; no pedal bars; gear cap 132 (118), speed cap 66; logo zone 480 x 44.
- **Compact**, for small binnacles: 6 s of trace; gear cap 216 (168), speed cap 92, shift numbers 48. It drops the rpm numerals, `LIMIT`, the time and pedal labels, the word `COAST` and the steering rail.
- **Traces** differ by form, not only by colour: throttle a 5 px line, brake a filled area with a 2 px edge, steering a 3 px line about the centre. The filled brake area is this dash's own choice, taken from logger views, not from irdashies.
- **Time:** 125 px a second, always. The trace keeps its own clock: 64 Hz bins, each interpolated between the two frames around it, in a ring of 1024. The clock stops with the stream, and after 1 s at a standstill with no input; a break leaves empty paper, never a joined line.
- **Marks:** neutral between two gears makes no mark. Throttle to brake within 0.5 s is a gap with its time; longer is `COAST`. Both pedals down for 62 ms or more is an overlap. Nothing is measured across a break.
- **Print:** static labels read 2.5:1 or more at the glance; `COAST`, the times and the shift numbers 4.5:1. The words and times on the chart share one style.
- **Not drawn until checked in the real game:** clutch, handbrake, wheel lock, spin and kerb marks. No ABS or traction lamp: the packet has neither.
- The dash keeps its memory through a change of camera (`keeps_over_view_change`) and asks the review drive for 12 s of past (`history`).

## TJX's words on this dash

- "some more sim like" (2026-11-28, after the clean Gran Turismo dashes): the words it was made from.
- "if penpot free then go for it" (2026-12-16, in this dash's chat): the start of the Penpot rounds. No verdict on the look yet.

## The rev limiter

The machined rule above the traces is the rev display: a thread of light for the rpm, then 16 lenses that lead into the red zone and the gear. `revs.rs` decides every stage from the kit's `Signals`; it has no timer of its own.

| State | What shows |
|---|---|
| Rest | the thread up to the live rpm; lenses dark; no red |
| Build-up | from 0.75 of the shift rpm the lenses light green one by one, left to right; a dim red zone and an outlined caret appear |
| Shift | all 16 lenses white-hot and steady, the brightest state; the red zone lights; the caret fills and points at the gear |
| Limiter | 14 lenses hold steady violet, one stays dark, and only the last one strobes at 10 Hz, white-hot; the limiter mark lights; the lane under the rule fills with the time spent there. The last lens reads `on_limiter`; the rest reads `limiter_held`, which stays for 0.5 s and ends at once on an upshift |
| No shift left (`no_shift_cue`) | nothing but the thread until the limiter, then the limiter's picture without the caret |

Measured on r5.1: the strobe is 26 x 26 px in the cockpit and 22 x 24 px on the hood, with no red; 34 x 34 units in the compact layout.

## What must be recognisable

- The input overlay of sim racing at a glance: a wide trace, pedal bars at its live end, the gear over the speed.
- The shape of a braking: throttle off, an early brake peak, a long bleed into the corner, a coast gap, throttle on.
- The shift mark: a thin line with the new gear's number that scrolls away with the traces.
- `COAST` on the baseline when no pedal is pressed.

## Never

- A row of LEDs beside the panel, or anything in the trace window that flashes or blooms.
- Traces told apart by colour alone.
- Scrolling while the car stands still.
- A line along the floor for a pedal that is not pressed.
- A g-g plot, a power curve or a recorder's arm and pen (`SimPitWall`), a carbon housing (`BoschDdu`), a racked focus (`RackFocus`), or the old `Gt7HoodPro`.

## Where things are

| What | Where |
|---|---|
| Boards: r5.1 and compact (R0), r5.2 | `D:\FH6\dashes\sim_input_trace\boards\r5.1\`, `boards\compact\`, `boards\r5.2\`; generators in `boards\src\` |
| Verdicts | `D:\FH6\dashes\sim_input_trace\boards\r5.1_review_orch-reviewers\FINDINGS.md`, `boards\r5_review_orch-reviewers\FINDINGS.md` |
| The logic with its tests, no drawing: the paper, the rev rule's stages, the layout, a line cut into pieces, trail braking's shading, a pedal's number | `trace.rs`, `revs.rs`, `geom.rs`, `line.rs`, `shade.rs`, `reading.rs` in this folder |
| Plate recipe | `tools/asset-forge/src/recipes/sim_input_trace.rs` |
| Reference pictures | `D:\FH6\dashes\sim_input_trace\research\references\`: 01 irdashies, 02 Marble Trace, 10 a logger's braking event; a real race display's case: `D:\FH6\dashes\bosch_ddu\research\references\ddu10_press.jpg` |
| Prebuild kit | [assets/clusters/sim_input_trace/prebuild/](../../../../../assets/clusters/sim_input_trace/prebuild/) |

## Done means

The shared Done rule, and: the traces cost less than the GPU budget in both views; two shift marks drawn 8 s apart are 1000 px apart at any frame rate; the trace goes on through a change of camera; a second of moving chart passes the flash audit; and the lenses read as glass at 1:1.
