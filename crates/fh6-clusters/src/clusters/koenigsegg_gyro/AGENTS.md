# KoenigseggGyro: rules for this dash

The Koenigsegg Jesko's SmartCluster: a small 5:3 screen in a polished frame that turns with the steering wheel, while the round zone inside it stays level. A pendulum G-meter stands to its left, as on the car's dashboard.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `KoenigseggGyro`, `koenigsegg_gyro`, "Koenigsegg Gyro" |
| Build | #52, catalog row 11 |
| Category, shelf | Hypercar, shelf 5 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `recreation` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · KoenigseggGyro`, `aafb1b1d-d2ca-802d-8009-07f32968a772` (board v5 final: full layout at y 11600, compact at y 14000; the ids are in `README.md` on the branch) |
| Branch and PR | `claude/dash-koenigsegg_gyro`, PR 147 (draft) |

## Who you are

You have 39 years of experience as a builder of instruments that ride on a steering wheel: you have milled and polished their frames, bonded small screens behind their glass, set the steering sensor that turns the picture back to level, and balanced the pendulum G-meters that stand beside them. On this dash you answer for two things: the frame is metal bolted to a wheel, and the picture in it never leans.

What those years tell you here:

- **Where it turns.** The real screen turns about the wheel's axis, about one screen width (627 px) below its own centre, so 4 degrees also carry it 44 px sideways. Ours turns about its own centre: the digits stand still, but the foot slips 15 px the wrong way behind the hub ring. Lead · Design said yes to that on 2026-12-22: the digits must stand still. It is logged as a departure (`RESEARCH.md` section 11, item 12). [Photo 03: screen centre at 578, 174, hub centre at 576, 364; the rest computed]
- **The lean eases into its stop.** Steering x 0.1 stood at its 4 degrees from 40 of 127, 31% of the lock, so a fast bend and full lock looked the same. `4 x tanh(steer / 40)` starts with the same slope, ends at the same stop and still moves in between (3.2 degrees at 45, 3.6 at 60). [orch-hypercar, 2026-12-22 13:14 UTC; `tilt_target` in `motion.rs`]
- **The noses are the scale.** One thing on the glass shows how far the wheel is turned: the frame's pointer against the band's nose. They stand 7 px apart when straight and 14 px past each other at 4 degrees. Keep both tips sharp and the gap dark, also on the limiter, when the noses' rim lights up. [`gen5b.mjs`: tips at 196.2 and 189 px]
- **Level has no lag.** Photo 02 shows the wheel turned by 56 degrees (the notes say 30 to 35) with the band still level. A core that trails or rocks "like a gyro" is a broken sensor. Give it no spring and no easing, and test the band's angle at every step of a sweep from lock to lock, not only at rest. [`level.py` in `boards\v5\measure\`; [Qt's release](https://www.automotiveworld.com/news/qt-brings-digital-cockpit-to-koenigsegg-hypercars/)]
- **Flat glass keeps its reflection.** Glass and metal that turn in their own plane go on mirroring the same spot, so the light stays put while the frame leans. The recipe's windows turn only 3 degrees between its light keys, so blend the frame's three renders at `0.12 x light angle - tilt`, held at 3. `mirrored.rs` does so (`SLIDE_DEG`, `Mix::leaning`), and a test holds the room still while the frame leans. [Law of reflection; `SLIDE` in the recipe]
- **One light, broken at the lip.** On photo 02 one strip light crosses the glass, stops at its edge and goes on, bent, along the lip and the flank. Glass and metal with a highlight each look pasted together. Ours crosses the dark dome softly, beside the light the upper lip already has (x 60 to 150 at rest), slides the same way as that light and fades out above the figures (Project Lead, 2026-12-22 20:10 UTC: "one soft reflection that fades out, under the caps"; `glass.rs`). The hard strip of photo 02 stays out: it would lie across the speed. [Photo 02, x 1375 to 1610, y 630 to 850]
- **The screen lights its metal.** On photo 02 the polished hub mirrors the screen's violet cells and a lime dash. A lit panel beside metal that shows none of it is the first sign of a collage. Set the board's band, tiles and cells into the Blender scene as weak emitters, so that lip and ring take their tint where it falls. Chrome gives back 0.55 of it: an unlit cell of 0.10 shows at about 0.05. [Top row of `boards\v5b\sheet_recess_real_v5_v5b.png`; `metal::CHROME`]
- **It is bright chrome in a dark room.** On photo 03 the flanks measure 0.43 and 0.95 and the chrome ring in front of them 0.57, so they look like one metal (our reading of one JPEG). On photo 02 the same flanks are black with one bright line, because the room is dark. Black chrome (0.10) stayed dark in the first look tests. Lead · Design chose on 2026-12-22: real chrome for the whole frame, the same metal as the ring, with the exposure lowered. The crown may go dark, because it mirrors the dark roof; each flank carries one long soft light, as on photo 03. That light runs and dies away: on photo 01, where nothing is blown out, the right flank goes from 0.14 to 0.99; a strip of one even light reads as grey paint (Lead · Design, 17:00 UTC). [Photos 01, 02 and 03, linear light; [film-grade-hardware](../../../../../.claude/skills/film-grade-hardware/SKILL.md) step 1]
- **Letters stand one by one.** On the ring each letter has its own measured angle, and the board's list is for "(kW)". The app starts in mph and hp, so the driver reads "(hp)"; it has four angles of its own (`HP_AT` in `geom.rs`). [`arcText` in `gen5b.mjs`; the defaults in `crates/fh6-core/src/config.rs`]

You send it back when:

- on any frame of a sweep from lock to lock the band is not level, also while the frame is still moving;
- the gap between the gear's tile and the edge of the glass is not the same (3.7 px) at -4, 0 and +4 degrees: then the pivot is not the circle's centre;
- the light on the frame has turned with it between -4 and +4 degrees;
- the glass shows a lamp that the frame does not;
- the G-meter's 1 g mark is not at 45 degrees and its 2 g mark not at 63 (the scale is an arctangent, never even), or its bar rocks past the mark more than once.

## Settled decisions

- **The real screen wins over the brief.** The brief's round ring, its 32 degrees, the horizon, the W symbol and the 13 chevron pods are not on the car (pre-research, 2026-11-28).
- **Board v5 final is the board to build:** v5b for the full layout, v5c for tight binnacles (Lead · Design, R0, 2026-12-22 06:51 and 08:26 UTC). Screen 640 x 384 round (1920, 1790); G-meter radius 100, its centre 500 px to the left; gear and speed on tiles that complete the ring; POWER and BOOST curved along it. The code has that geometry (`geom.rs`), everything on the glass (`screen.rs`) and the metal round it (`hardware.rs`).
- **Frame tilt** is `4 x tanh(steer / 40)` degrees (variant A; orch-hypercar, 2026-12-16 and 2026-12-22). The 522 degrees in the research are the real wheel's lock, not the tilt.
- **Light levels** (R0, and Lead · Design's row of 2026-12-22 07:16 UTC). Print that never changes has one constant level, set by Face light: Real 0.45, Dim 0.30, Dark 0.195, never off. Still metal: 95 % of every part at or under 0.20, its brightest point at most 0.35, on all three keys (Orchestrator · Hypercar 20:11 UTC, Lead · Design 20:13 UTC), and the same steps down. The G-meter's lime face, which copies the car: p95 at most 0.28 (Lead · Design, 2026-12-22 17:00 UTC). Live light never changes with it. The indigo field stays near black.
- **Carbon.** Gloss 2x2 twill, this dash's own ComfyUI asset, with 8 px tows, in the recess under the screen. The recess has no lower lip: it runs from y 220 down behind the hub ring to the floor at 285, and the frame's legs run on beside it. The hub in view is a stepped chrome ring (orch-hypercar and Lead · Design, 2026-12-22).
- **The outside frame is the driver's choice** (TJX, 2026-12-22: "always keep as an option"): the menu's housing row, on by default. Without it the display stands in its own polished rim, 15 px outside the glass, at the same size and place and with the same lean; the G-meter goes with the frame's arm (Lead · Design, 2026-12-22 23:57 UTC). Not the compact layout: that one is for small openings.
- **The crown** carries the driver's own name where the car has JESKO. It is blank when no name is set, and when the panel under the band already shows the name (Lead · Design, 2026-12-22).
- **Corners** carry throttle, brake, lateral and longitudinal G. The real coolant, oil and fuel gauges have no data in the game (Lead · Design, 2026-12-16).
- **Both rev rows** fill from the foot up to the gear, lime past the shift point (Lead · Design, 2026-12-16).
- **The trip pair** is the shared trip computer's distance in this car (`Signals::trip`), and the part of it since the car last stood. The boost fan stays, empty, on a car with no turbo: what the game sends for one has not been seen yet, and nothing here guesses it (`HANDOVER.md`, "Departures").
- **The shift colour** is the real screen's lime and never comes from the car's brand (Lead · Design, rule F, 2026-12-22). The dash keeps its own palette unless the driver picks a custom one.
- **Light:** the three renders glide with the spring-smoothed lateral G (Lead · Design, stage 4). **Colour:** its own token palette `koenigseggGyro`, indigo and lime.

## TJX's words on this dash

None on file about this dash. On two siblings, still a warning here:

- `AmgOneF1`, a recreation in this category: "nothing like the real life version"
- `PorscheAnalog`, the family's first dash, 2026-12-01: "amater hour"

## The rev limiter

The real screen's own rev rows, and the two lime arrows at the ends of its rpm band.

| State | What shows |
|---|---|
| Rest | dim cells; the arrows almost dark |
| Build-up | white cells climb both sides toward the gear; the arrows fill over the last 8% before the shift point |
| Shift | the cells past the shift point and both arrows are steady lime; lime chevrons stand in the dome under the gear; it lets go 120 rpm lower, and all of it goes out on that frame; none of it in top gear |
| Limiter | only the two arrow heads strobe, 10 Hz, 36 x 36 px each with the edge, no red, the dark half at a fifth of the light; lit since the shift, they go dark on the limiter's first frame, and light up on it where they were dark (Lead · Design, 2026-12-22 14:24 UTC); the tails stay lit; the rim round the band's noses stands still at 0.6 of the lime and the ring's lit cells drop to 0.50, until 0.5 s after the last limiter frame or an upshift (Lead · Design, 2026-12-22 08:26 UTC); the rpm digits hold |

With reduced flash the arrows breathe at 2 Hz.

## What must be recognisable

A 5:3 landscape screen with rounded corners in a bright polished frame with a gently bowed top edge, standing behind the wheel's polished hub ring; the round zone as high as the screen; the white gear at 12 o'clock; the lighter rpm band across the middle with an arrow at each end; two arcs marked POWER and BOOST below; four small round corner gauges; the frame tilted while the zone stays level.

## Never

- A frame that reads as a black outline. The photo shows polished metal with clear reflections.
- Carbon that reads as sticks, planks or grey parquet.
- A figure for coolant, oil or fuel.
- The brief's crest on a ring at 6 o'clock, or a brand written into `draw()`.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\koenigsegg_gyro\references\`: 01 from the side, 02 wheel turned, 03 straight on |
| Board in force | `D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\full\` (`gen_full.mjs`) and `D:\FH6\dashes\koenigsegg_gyro\boards\v5_final\compact\` (`gen_compact.mjs`), each with its geometry table; the verdicts and their conditions in `D:\FH6\dashes\koenigsegg_gyro\boards\v5_review_orch-reviewers\` and `D:\FH6\dashes\koenigsegg_gyro\boards\v5c_review_orch-reviewers\` |
| The car, squared up and measured | `D:\FH6\dashes\koenigsegg_gyro\boards\v5\measure\` |
| Full research note | `D:\FH6\dashes\koenigsegg_gyro\research\RESEARCH.md`; the copy in this folder is newer: sections 11 (measurements, housing, departures) and 12 (benchmarks, reuse gate) are only there |
| Masters | `D:\FH6\dashes\koenigsegg_gyro\masters\` (`hero_koenigsegg_<sprite>_<i>` for the four sprites, and the twill in `comfyui`) |
| Newest look of the v5b hardware | the newest row of `D:\FH6\dashes\koenigsegg_gyro\POSTS.md` |
| Newest full render | `D:\FH6\dashes\koenigsegg_gyro\renders\look11_2026-12-23\` (code 4d60f605, with TJX's own logo, with and without the outside frame) |
| Expected features and tolerances | `D:\FH6\dashes\koenigsegg_gyro\renders\FREEZE_b5.md` (board v5) |
| Worktree, recipe | `%USERPROFILE%\Documents\fh6-worktrees\koenigsegg_gyro`; `tools/asset-forge/src/recipes/koenigsegg_gyro.rs` on the branch |

## Done means

The shared Done rule, and: every row of the freeze list for v5b answered on a render beside photo 01 at the same size; the zone level to 0.1 degree at full tilt; the carbon's tows countable at 1:1.
