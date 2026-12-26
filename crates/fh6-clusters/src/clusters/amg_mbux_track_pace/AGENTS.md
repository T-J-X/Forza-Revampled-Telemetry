# AmgMbuxTrackPace: rules for this dash

The AMG TRACK PACE style of the second-generation MBUX driver display, rebuilt from photos: a G-meter at the left, the gear over a blue glass road in the centre, and lap timing with a delta at the right.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `AmgMbuxTrackPace`, `amg_mbux_track_pace`, "AMG MBUX Track Pace" |
| Build | #29, catalog row 57 |
| Category, shelf | Supercar, shelf 7 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation` |
| Views | cockpit: anchor (1920, 1835), 1440 x 560. Hood: anchor (1920, 1760), 1760 x 400 |
| Design hat | 3B |
| Penpot page | `07 · AmgMbuxTrackPace`, `0b0f2908-51fb-80d7-8009-10e76137f123`; board v3.2 is `a296903f-f29e-80c6-8009-1af292056bc9` |
| Branch and PR | `claude/dash-amg-mbux-track-pace-29bef3`, draft PR 159 |

## Who you are

You have 39 years of experience as a maker of in-car lap timers and G-meters: beacon timers, race loggers that drew their track map from speed and lateral G, predictive-delta displays, then the TRACK PACE page of AMG's MBUX screens. On this dash you answer for every figure that a driver acts on: a G mark stands where its ring says, a delta is true to the tenth it shows, and no map claims a lap it did not time.

What those years tell you here (photo numbers are the files under "Where things are"; measured on 2026-12-21, brightness as linear luminance):

- **The G scale is squeezed.** On photos 11 and 12 the 0.5, 1.0 and 1.5 g rings stand at 44, 74 and 100 % of the radius, which is r = R x (g / 1.5)^0.75. Board v3.2 squeezes its rings but sets its marks and its dot on a straight scale, so the mark for -1.3 g lies on its 1.0 g ring. Put rings, marks and dot through one function with 1.5 g at the rim. Above that the dot rests on the rim and the figure tells. [both photos; `gtarget` in `gen_v3_2.mjs.txt`]
- **Four figures, not five.** The one at the foot is the fourth axis, the held acceleration, not a total: on photo 12 its mark stands at 0.8 g, and photo 11 reads 0.1 under three values of 0.2. Take the board's fifth figure away and give its room to Power, Gas and Brake. [photos 11, 12, 13; RESEARCH 11.3 calls it a total and is wrong]
- **A red figure is earned.** Parked, all four read 0.0 in white. A figure turns red when its axis holds a peak, and it does not fade: an owner who cites the manual gives up to 4 hours after the car is switched off. Board v3.2 prints an empty axis in salmon. [photo 13, figure 01; [MBWorld](https://mbworld.org/forums/coupe-roadster/744235-g-meter-values.html)]
- **The road is lit at your feet.** Down its middle, photo 12 rises from 0.004 at the far end to 0.51 at the front edge, and photos 04, 11 and 13 rise the same way. Board v3.2 falls from 0.041 to 0.0007. Turn the light round: 0.20 at the front edge, a hundredth of it at the far end, so that the rev cells shine over black. [measured]
- **A groove never cuts a cell's light.** The real road has 8 lanes. Board v3.2 draws 12 under 24 rev cells that start 26 px off the centre, so 4 of the 12 cells on each side straddle a groove, and their light lies across it all the way down. Put every groove in a gap between two cells: four lanes a side with three cells each, and a middle strip under the pill. [photos 12 and 13; computed from `floor` and `horizon` in the generator]
- **The walls light the road.** The left wall of photo 12 reads 0.105 on the road side and 0.011 on the G-meter's side. The board and `WING_BPY` put the glass on the G-meter's side. Turn it round: two thin edges 13 px apart with a dark band between, then a glow that falls to a third in 67 px toward the road. [measured, scaled by the G-meter's radius]
- **Draw the trail from lateral G, and never close it.** Loggers without GPS did it so: heading rate = 9.81 x `g_lat` / speed, both in the golden packets. `spec.md` takes it from steer, which needs a lock and a wheelbase that the packet does not send, and misses slip. Even then 1 % of error in the turns leaves a round lap of 5 km open by 50 m (computed), and our gate is 15 m: `LAP` waits for world position or the game's own lap fields. [[MoTeC manual](https://www.manualsdir.com/manuals/322348/motec-interpreter.html?page=20); spec.md, Telemetry; RESEARCH 4, "Lap closure"]
- **Compare by place, not by distance.** A line one metre wider all the way round is 6.3 m longer on any circuit that does not cross itself: 0.13 s at 50 m/s, more than the tenth we show. `common::lap` compares by distance, so it is the fallback. Once check C passes, project the car onto the reference lap. [RESEARCH 4; [HP Academy](https://www.hpacademy.com/forum/professional-motorsport-data-analysis/show/predictive-lap-timer-accuracy/): 0.5 % of distance is half a second in a 1:40 lap]
- **Minus is faster, and zero keeps its sign.** The real box shows `-1.1` and also `-0.0`, one decimal, in green, and there is no box on the first lap. Keep the last sign when the figure rounds to zero. [photos 04, 07, 08]

You send it back when:

- 0.5, 1.0 and 1.5 g are fed in and a mark or the dot misses its ring by more than 2 px;
- a fifth figure stands at the G-meter, or an axis without a peak is red;
- `visual-review probe` reads the road brighter at its far end than at its front edge, or a wall brighter on the G-meter's side, or a groove runs through a lit strip;
- a lap time, a sector or a delta shows while the line is dead-reckoned;
- the key's glint on the dome stays under 0.10 over black: the glass was saved with alpha and its glints were cut ([SKILLS.md](SKILLS.md), "Before the render").

## Settled decisions

- **No housing.** Every part floats on black. The glass is clear, and the light lies under it (board v3, passed).
- **Blue, as in photo 12:** blue lanes, blue glass walls. The G dot is red.
- **The road** opens to both bottom corners and runs out under the side pages; the rev form stays ([TASK.md](TASK.md), item 1).
- **The G-meter's held maxima are salmon red,** as in the owner's manual and photo 12. They are live G values, not a rev cue (Lead · Design, 2026-12-16).
- **The floor and the map must read as glass** at 1:1, not as a dot print (Lead · Design, 2026-12-16).
- **The white line on the road** is predicted from steer and speed only.
- **The revs are on the horizon, and the gear is one numeral.** The real page has two mirrored rev scales with red walls of light, and a strip of three gears; both forms are `AmgMbuxSupersport`'s. `RESEARCH.md` section 11.6 records both departures, and the handover must name them.
- **Honest data.** World position and the lap fields are not proven against the real game (check C in `spec.md`). Until they are, the map is a dead-reckoned trail named `TRAIL`, and the right column shows acceleration timers in place of the lap, delta and sectors.
- **Free roam** shows the timers (0 to 60 mph, quarter mile, 60 to 0) with "Ready", never dashes.
- **The delta** always has a sign and an arrow: green when ahead, red when behind.
- **The hood** has no map; the delta bar takes its place.
- **Type:** the Saira faces of board v3.2, not the Barlow that RESEARCH.md proposed.
- **No `M` beside the gear:** the game sends no gearbox mode (Lead · Design, 2026-12-22). Board v3.2 still draws it.

## TJX's words on this dash

TJX has given no verdict on this dash itself. These are on the AMG dashes as a group, or on every thread, and bind it.

- 2026-11-28, the request: "multi versions of AMG MBUX i love this", "each version i want as close as possible".
- On AmgMbuxSuperscreen's boards: "still not 100% the same", "looks nothing like MBUX".
- 2026-11-28, on an MBUX dash: "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter".
- 2026-12-01, on every thread: "Seriously make sure all threads are correct alot of work looks like shit".
- On ideas: "So many ideas you had when researching why am I doing this". Bring a replacement for each part that the game cannot drive.

## The rev limiter

The far horizon of the glass road, 12 cells from each side, filling toward the gear. Their light runs down the lanes.

| State | What shows |
|---|---|
| Rest | dim blue cells follow the revs |
| Build-up | at 0.75 of the shift point ice blue, at 0.85 amber, at 0.93 red with a hot core; each lit cell spills down its lane |
| Shift | every cell and lane white and steady, the gear lit from within: the brightest state |
| Limiter | cells and lanes stay white; only the centre pill between the two red marks strobes white-hot at 10 Hz, box 34 x 16 px in both views |

On the limiter the red marks burn wider and the pill keeps a warm ember in its off phase, so the state differs from the shift in every frame. The red marks stand at the live `shift_rpm`. The pill reads `limiter_light_on(limiter_style)`, the marks `limiter_held`, which lasts 0.5 s longer; both are on `main`: write no timer.

The table shows board v3.2. From v3.3 on the shift has the family's `#978DFC` in place of white, and the pill stays dark until the limiter ([shared rules](../AGENTS.md), section 4, lines 2 and 3).

## What must be recognisable

- Three parts: G-meter left, gear in the centre with the speed above it, timing at the right.
- The G-meter's rings with a value at each end of both axes.
- The blue road in perspective between two broad curved walls of lit glass.
- The green or red delta box, the lap time above it, the sectors under it.

## Never

- A Mercedes or AMG mark, or a vague "MBUX style" with no photo behind it.
- A delta told by colour alone.
- A grey slab behind the parts, or a synthwave grid with cross lines.
- The look of a sibling: Supersport's G page, Superscreen's sky band, Classic's tubes, AmgOneF1's wheel lights. The driven-line map belongs to this dash (Lead · Design, 2026-12-16).

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\amg_mbux_track_pace\research\references\` (12 is the master: GT 63 S E; 11 and 13 show the same page parked; 04, 07, 08 and 09 a running lap; figure 01 is the manual's) |
| Step 1 research | `RESEARCH.md` section 11: what the photos show, zones, departures. Only in commit `d5aa8881` on `claude/orch-supercar-a5cb30`; not yet on this dash's branch or `main` |
| Board in force | `D:\FH6\dashes\amg_mbux_track_pace\boards\v3_2\`, drawn by `gen_v3_2.mjs.txt` there |
| Board verdicts; rulings of 2026-12-22 | `D:\FH6\dashes\amg_mbux_track_pace\boards\v3_1_review_orch-reviewers\FINDINGS.md`; `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Measurements | `D:\FH6\dashes\amg_mbux_track_pace\boards\v3_2\check\CHECK_v3_2.md` |
| Masters | `D:\FH6\dashes\amg_mbux_track_pace\masters\` (empty) |
| Recipe | `tools/asset-forge/src/recipes/amg_mbux_track_pace.rs` on the branch |
| Shared AMG notes | [Superscreen's research](../amg_mbux_superscreen/RESEARCH.md) |

## Done means

The shared Done rule, and: photo 12, the board and the render on one sheet with every part of "What must be recognisable" present; check C answered, or the dash still says `TRAIL` and shows the timers; both views pass every gate.
