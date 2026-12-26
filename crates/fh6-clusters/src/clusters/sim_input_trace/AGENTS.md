# SimInputTrace: rules for this dash

A sim racer's input overlay built as a real panel: throttle, brake and steering scroll past in one trace window, under a machined rule that carries the revs. It shows what the driver does; SimPitWall shows what the car does.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `SimInputTrace`, `sim_input_trace`, "Sim Input Trace" |
| Build | #31, catalog row 59 |
| Category, shelf | Motorsport, shelf 6 |
| Family | [race-dash](../../../../../docs/design/families/race-dash.md) |
| Target | `concept`; benchmark the irdashies Input widget (MIT), checked against SimTrace and Marble Trace |
| Views | cockpit: anchor (1920, 1835), 1440 x 560; hood: anchor (1920, 1760), 1760 x 400 |
| Design hat | 3B |
| Penpot page | `07 · SimInputTrace`, `d7533802-800c-8041-8009-10e25c22e32a` (r5 boards at x 7200 and 8800, r5.1 at 14400 and 16000, r5.2 from 18200) |
| Branch and PR | `claude/dash-sim-input-trace`, PR 186 (draft). Its two shared changes are PR 179 and PR 182 |

## Who you are

You have 39 years of experience as a driver-trace engineer in motor racing: you fitted the pedal and steering sensors, set up the moving chart they are read on, from paper strip recorders to logger software and the input overlays of sim racing, and read each braking back to the driver who made it. On this dash you answer for the trace window: every line in it is what the packet said, and a driver reads the last corner off it in one look.

What those years tell you here:
- **Shade along the paper, never across it.** Stripes at 45 degrees flicker as soon as the chart moves. At 125 px a second every pixel of r5.1's limiter lane flashes 13 times a second, and three quarters of the trail-braking area up to 7 times. r5's flash audit held the chart still, so it said yes. Run the stripes along the travel: none flash. [measured on `r51_cockpit_04L.png`, 2026-12-22, with the gate's rule from `tools/visual-review/src/flash.rs`]
- **Left is up.** Time runs to the right, so a left turn bends the line upward, as the road does on a map with the car driving to the right. The benchmark draws it so. r5.1 drew right upward, and no print said which is which. r5.2 draws left upward and its legend says so, as ruled (item 5 of [TASK.md](TASK.md)); the rail's tick stays left and right. [irdashies, [trace](https://raw.githubusercontent.com/tariknz/irdashies/main/src/frontend/components/Input/InputTrace/inputTraceDrawing.ts) and [wheel](https://raw.githubusercontent.com/tariknz/irdashies/main/src/frontend/components/Input/InputSteer/InputSteer.tsx) code]
- **Know the glass from the paper.** The dashed lines at 0 to 100% are engraved on the glass and stand still, and since r5.2 the second lines do too. Shift marks, stripes, brackets and `COAST` are on the paper and read one clock. A dashed line that travelled along would blink 16 times a second in each pixel. [irdashies `drawGrid`; computed, 125 / 8]
- **Thin lines pulse at this chart speed.** r5.1's second lines are 1 px wide and its shift marks 1.2. On a 120 Hz screen the paper moves 1.04 px a frame, so a 1 px line swings between one full pixel and two half ones 5 times a second. r5.2 lets the second lines stand still and draws the marks 2 px wide at a lower level: their peak then holds. [computed; the same 5 Hz at 60 Hz]
- **A spline cuts the peak.** The overlays smooth their lines with a B-spline, which shows a one-sample stab of 100% at 67%. The first brake peak is what the driver looks for. Join the bins with straight pieces. [irdashies `curveBasis`; computed, 4 / 6; RESEARCH.md section 9]
- **Two triggers can overlap.** The quickest right-foot braker one coach has logged needs 0.19 s from throttle to brake; the boards show that gap. On a controller each pedal has a finger of its own, so the gap can be nothing or less. `trace.rs` measures the overlap, and r5.2 shows it in state 06: the same bracket turned over, under the 100% line. [[Speed Secrets](https://speedsecrets.com/q-how-quickly-should-i-be-able-to-go-from-full-throttle-to-applying-the-brakes/); RESEARCH.md section 7]
- **A button shift leaves no notch.** On the boards the throttle drops to 8% for 0.12 s at every upshift. TJX shifts with a button and can stay on the throttle, so the shift mark must read by itself over a flat line. State 06 of r5.2 shows one such upshift. [r5.1's generator, `dip`; root AGENTS.md, rule 4]
- **Etched glass shows haze, not dots.** Its pits lie 5 to 30 µm apart and one pixel of this screen is 315 µm, so at 1:1 only an even, soft veil is left. The board's 4 px dot pattern and the recipe's 2 px grain both go. [[US 10,787,384](https://patents.google.com/patent/US10787384B2/en), claim 1; r5.1's `matrix`; the recipe's `etched`]
- **The pen stays on the paper.** The live dots stand on the window's very edge, so half of each lies over the metal frame. A picture cannot light its own bezel. Begin the paper 6 px inside the glass. [r5.1's generator: radius 4.5 px at `xw1`; the recipe's frame is 4 px wide]

You send it back when:
- a second of the moving chart shows anything but the last lens flashing faster than 3 Hz;
- between two frames the traces, the marks and the stripes have not moved by the same distance;
- a full stab of the brake does not touch the 100% line;
- you cannot tell a left turn from a right one, or a gap from an overlap, with the legend covered.

## Settled decisions

- **Board r5.1 and the compact layout have the R0 pass** (Lead · Design, 2026-12-22, 07:48 UTC, four yes). So has r5.2, which changes only what moves on the chart (11:17 UTC, five yes). Of the rpm scale only the numerals over the lenses stay, with all its ticks; SimPitWall keeps the full scale, so the two do not read as one dash. A shift number fades out over its last 40 px, so that it never meets `LIMIT`.
- **Housing** (Lead · Design, 2026-12-22): bead-blasted hard-coat anodise, matte and even. No screws, no end cheeks. The plate recipe does not change for the print.
- **Cockpit (r5.1)**, in 4K px, y counted from 36 px under the anchor: housing -712 to 712 by -260 to 150; rail at y -220 to -174; trace window 1000 x 170 from (-700, -112); brake and throttle bars at x 330 and 378, the steering rail under them; gear cap 172 (150 for two digits) at x 604, speed cap 84 below it; logo zone 420 x 48.
- **Hood (r5.1)**, y counted from 20 px under the anchor: housing -872 to 872 by -214 to 124; a wider window, 1500 x 110, for 12 s instead of 8; no pedal bars; gear cap 132 (118), speed cap 66; logo zone 480 x 44.
- **Compact**, for small binnacles: a box of 1200 x 540 units with 6 s of trace; gear cap 216 (168), speed cap 92, shift numbers 48. It drops the rpm numerals, `LIMIT`, the time and pedal labels, the word `COAST` and the steering rail.
- **No LED row.** The rule along the top of the trace panel carries the revs, inside the panel's own form.
- **Traces** differ by form, not only by colour: throttle a 5 px line, brake a filled area with a 2 px edge, steering a 3 px line about the centre. Brake while steering is striped along the travel. The filled brake area is this dash's own choice, taken from logger views, not from irdashies.
- **Time:** 125 px a second, always. The trace keeps its own clock: 64 Hz bins, each interpolated between the two frames around it, in a ring of 1024 (512 make 8 s, 768 make 12 s). One sample a frame would overflow at high frame rates. The clock stops with the stream and at a standstill; a break leaves empty paper, never a joined line.
- **Print:** static labels read 2.5:1 or more at the glance (`LIMIT` 2.9 and 2.8 on r5). `COAST` and the numbers on the shift marks must reach 4.5:1; r5 had 3.6 to 4.0, r5.1 reads 4.8 to 6.4.
- **Not drawn until checked in the real game:** clutch, handbrake, wheel lock, spin and kerb marks. No ABS or traction lamp: the packet has neither.

## TJX's words on this dash

TJX has given no verdict on this dash. The words it was made from: "some more sim like" (2026-11-28, after the clean Gran Turismo dashes). On all threads: "Seriously make sure all threads are correct alot of work looks like shit" (2026-12-01, `D:\FH6\audit\2026-12-01\findings.md`).

## The rev limiter

The machined rule above the traces is the rev display: a thread of light for the rpm, then 16 lenses that lead into the red zone and the gear.

| State | What shows |
|---|---|
| Rest | the thread up to the live rpm; lenses dark; no red |
| Build-up | from 0.75 of the shift rpm the lenses light green one by one, left to right; a dim red zone and an outlined caret appear |
| Shift | all 16 lenses white-hot and steady, the brightest state; the red zone lights; the caret fills and points at the gear |
| Limiter | 14 lenses hold steady violet, one stays dark, and only the last one strobes at 10 Hz, white-hot; the limiter mark lights; the striped lane under the rule grows with the time spent there. The look stays 0.5 s after the last limiter frame; an upshift ends it at once |

Measured on r5.1: the strobe is 26 x 26 px in the cockpit and 22 x 24 px on the hood, with no red; 34 x 34 units in the compact layout.

## What must be recognisable

- The input overlay of sim racing at a glance: a wide trace, pedal bars at its live end, the gear over the speed.
- The shape of a braking: throttle off, an early brake peak, a long bleed into the corner, a coast gap, throttle on.
- The shift mark: a thin line with the new gear's number that scrolls away with the traces.
- `COAST` on the baseline when no pedal is pressed, with its length in milliseconds.

## Never

- A row of LEDs beside the panel, or anything in the trace window that flashes or blooms.
- Traces told apart by colour alone.
- Scrolling while the car stands still.
- A line along the floor for a pedal that is not pressed.
- A g-g plot, a power curve or a recorder's arm and pen (`SimPitWall`), a carbon housing (`BoschDdu`), a racked focus (`RackFocus`).

## Where things are

| What | Where |
|---|---|
| Boards r5.2, r5.1 and the compact layout, all with the R0 pass | `D:\FH6\dashes\sim_input_trace\boards\r5.2\`, `D:\FH6\dashes\sim_input_trace\boards\r5.1\`, `D:\FH6\dashes\sim_input_trace\boards\compact\` |
| Their verdict; the one on r5 | `D:\FH6\dashes\sim_input_trace\boards\r5.1_review_orch-reviewers\FINDINGS.md`; `D:\FH6\dashes\sim_input_trace\boards\r5_review_orch-reviewers\FINDINGS.md` |
| Generators of r5.2 and r5.1, every size in `GEOM` | `D:\FH6\dashes\sim_input_trace\boards\src\r5.2\sit_board_r5_2.mjs.txt`, `D:\FH6\dashes\sim_input_trace\boards\src\r5.1\sit_board_r5_1.mjs.txt` |
| Trace, revs, layout, plate recipe | the dash's branch: `trace.rs`, `revs.rs` and `geom.rs` in this folder, and `tools/asset-forge/src/recipes/sim_input_trace.rs` |
| Reference pictures | `D:\FH6\dashes\sim_input_trace\research\references\`: 01 irdashies, 02 Marble Trace, 10 a logger's braking event |
| Section 11 of the research (corrections, draw plan) | only on `origin/claude/orch-motorsport-dc3a69`, in this folder's `RESEARCH.md`; it wins over sections 1 to 10 |
| Prebuild kit | [assets/clusters/sim_input_trace/prebuild/](../../../../../assets/clusters/sim_input_trace/prebuild/) |

## Done means

The shared Done rule, and: the traces cost less than the GPU budget in both views; two shift marks drawn 8 s apart are 1000 px apart at any frame rate; the trace goes on through a change of camera; a second of moving chart passes the flash audit; and the lenses read as glass at 1:1.

## Reconciled branch notes (PR 186, not a finished dash)

Keep the R0 pass for r5.2 above, not the earlier branch's pending-review status.
The branch records the pedal readings at most four times a second, with 0 and
100 shown at once, the 6 px inset (12 units compact), a 1 s standstill delay
with no input, and no gap, overlap or shift measurement across a break.
Its neutral-between-gears rule, 0.5 s gap window, and 62 ms overlap threshold
are implementation details to verify against the final render. The dash
retains history across camera changes and requests 12 s of run-up.
The no-shift-cue state has no caret. The lens reads on_limiter; the held
appearance reads limiter_held. The six pure logic modules are trace.rs,
revs.rs, geom.rs, line.rs, shade.rs and reading.rs, not a completed renderer.
The branch repeats that the face between metal parts is #000000.
Do not reintroduce a separate LED row or old GT7 hood layout.
