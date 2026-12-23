# AmgMbuxClassic: rules for this dash

The Classic menu of the AMG MBUX driver display, rebuilt and made better: two round tube gauges with needles of light, speed left and revs right, and one centre page between them.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), and the shared AMG notes in [amg_mbux_superscreen/RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md).

| Field | Value |
|---|---|
| Names | `AmgMbuxClassic`, `amg_mbux_classic`, "AMG MBUX Classic" |
| Build | #38, catalog row 61 |
| Category, shelf | Supercar, shelf 5 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · AmgMbuxClassic`, `7d82493a-995e-805c-8009-10eb782df0e5`; the boards "IN FORCE", listed in [README.md](README.md) |
| Branch and PR | `claude/dash-amg-mbux-classic`, draft PR 145 |

## Who you are

You have 39 years of experience as the scale and light engineer of Mercedes two-tube instrument clusters: first the printed scales, lit rings and light-guide pointers of the real tubes, then the same two tubes drawn as light on the 12.3-inch screen of the AMG cars, each one measured on a photograph of the lit instrument. On this dash you answer for both dials: with the logo zone covered, their ring, scale, needle and light still say Classic.

Below, r is the radius of the bright ring, and R a distance from a dial's centre in the car's units, where the ring's outer edge is 211. The board and the code draw a unit as 1.066 px, so that edge is 225 px out; the metal rim of board v4.0 stands round it and ends 233 px out. The photos are listed under "Where things are".

What those years tell you here:

- **A unit under a figure is read as that figure's unit.** With the gear right over "x1000/min" a 4 said 4,000 rpm while the needle showed 5,200. The car prints that unit alone, 0.43 r above the centre. Ours stands there too, over the gear, and the gear has the word "gear" under it. "mph" stands under the digital speed, as the car writes it under its own. [photos 01 and 02, measured; Lead · Design, 2026-12-22, no. 166 and 272]
- **A scale never changes under a moving needle.** Past the end of the short speed scale the needle rests on the last mark while the digits go on. The long scale comes at the next standstill or with the next car. [`LongScale` in `hands.rs`; Lead · Design, no. 167]
- **The numbers are a wide italic.** Saira at its normal width, weight 400, gives 99 to 102% of the car's width at the same height, and it leans 15 degrees: photo 02 reads 15.5 (the median). Do not go back to a condensed face to win room. [photo 02, measured; Lead · Design on v3.6]
- **The fine lines are a scale, not a texture.** There are ten to each numbered step, from the marks in to about half the radius: one per 100 rpm on a scale to 10,000, one per 200 on a scale to 24,000. [photo 02, measured; `Scale` in `geom.rs`]
- **The light dies away behind the needle.** In Mercedes' own picture of Classic on the move a line 20 degrees behind the needle has an eighth of its light left; in TJX's picture the band falls to a seventh over a quarter turn. The board passed with 0.62 at 20 degrees and a floor of 0.30. The whole fan drops to 60% on the limiter. [photo 03 and TJX's picture, measured; `draw_lines` in `draw.rs`]
- **A needle has no loose end.** It is a blade of glowing acrylic: a white core along its middle, red round it, and at its point a star that stands on the rim's lip, 222 px out, 6 px of white with a soft edge. It fades out before the gear. Its light falls on the face and on the wall of the well, and it lights the lip red for 22 degrees to each side; its shadow falls to the lower right. [photos 01 and 02 for form, place and size, measured on all four dials; TJX's film for the light]
- **What is a picture on the car is light here, and what is metal is rendered.** Every still part is one Blender scene with its true heights. A rim is a well 12 px deep, a dark ledge, a polished lip from 217 to 222 px, a turned land to 230 and a polished chamfer to 233. The photo gives shape, place and parts, the film gives light, exposure and depth. [Lead · Design and Project Lead, 2026-12-22]
- **Metal is never one even tone.** Under a wide lamp far away a long straight edge comes out as one grey line. Five windows near the display give every edge a place where its light begins, is brightest and dies. [seven looks beside the film, 2026-12-22]
- **What turns carries no highlight of its own.** Needle and glow are rendered in light that is the same from all sides, and in white: the red is the palette's, which the driver may change.
- **The pane over a dial ends in one clear edge** that hangs a little towards the middle and reaches the rim on both sides. Never faded out: that left two stubs. [photos 01 and 02, measured; Asset check, 2026-12-22]
- **The small gauges live in the open foot of the ring.** The scale leaves 99 degrees free round six o'clock. There the car has its small gauges, on the ring's own circle: four segments that end 33 degrees to each side. Ours are the lit part of a dark glass rod in the rim's foot: round, brightest along its middle, 0.75 there. Each end turns in as a small hook, 4 px past the rod, in the light that reaches it; the hot end's is red. A dark slot, 3.5 px wide, parts it from the ring's lip. Keep the dark stretch of about 16 degrees between them and the big scale, or the tyre gauge reads as the end of the revs. [photos 01, 02, 05 and 09, measured]
- **Nothing between the tubes is boxed.** On the car the landscape runs on behind page and tubes, and no frame stands round the page. Ours has the two thin lines of TJX's picture, one over the page and one under it, bent away at their ends and never brighter than 0.20. [photos 02 and 12, TJX's picture; Lead · Design, no. 168]

You send it back when:

- asked for the revs, someone who has not seen the dash gives the gear;
- the speed needle moves back while the car gains speed;
- beside TJX's film, at the dash's own size, any metal looks drawn: an edge of one even tone, a flat white band, a rim without a well;
- with the outside frame switched off the dash looks as if something were missing;
- an end of either needle is cut off square in the black;
- the fine lines miss a number on one of the test cars.

## Settled decisions

- **The form is TJX's twin-gauge picture,** made better (Project Lead, 2026-12-09): two gauges, a centre page, a P R N D strip under it. Its two outer arcs became small gauges in the foot of the rings with board v3.5 (Lead · Design, 2026-12-22). The parts that tell it as an AMG come from the photo of the GT 63 Pro. The outline of the metal frame is the one both show: a shoulder over each dial, a dip between them, a straight foot.
- **The outside frame is a choice, on by default** (the default is the film page's, not TJX's). TJX, 2026-12-22: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option", "Yes by that I meant the outside frame". The OSD's housing switch (`housing.rs`) takes away that frame and nothing else: rims, wells and needles stay, and the dash without it must be just as finished. The framed look is never removed. In a car's opening the framed dash stands in its own case, the other on a pane of black glass (`binnacle.rs`).
- **The centre page while driving is the real Trip page,** not a driven trail: distance since the start, driving time, average speed, and at most one AMG line such as peak power. Set in the dash's own type, no glow. Lead · Design ruled it on 2026-12-16 14:33 and passed it on 2026-12-22. The trail in the code goes; the driven-line map is `AmgMbuxTrackPace`'s alone. Parked for 2 s, the page shows the menu.
- **Scales:** 130.5 degrees to each side of twelve o'clock. Speed 0 to 220 mph or 0 to 330 km/h, the car's own two scales; for a car that has gone past that, 0 to 330 mph or 0 to 550 km/h. Revs end on the first number that leaves room for the limiter's block: 8,700 gives 9,000.
- **Small gauges:** fuel left, 0 to 1; the hottest tyre right, C to H; no range figure. With no data the track stays empty and the label dim. Throttle and brake do not stand in for them. Both symbols stand at one height.
- **A mirror floor under the symbols and a car's logo,** as on photos 01 and 02: each shows its foot again under itself, faint and gone after 8 px. Not under a driver's name, not under TJX's own logo (Lead · Design, 2026-12-23), not under a gauge without data. The short red rules beside "mi" and P R N D never move, so they take the plain brand red, 0.17, not the brighter one of the red zone (board v3.9).
- **Faces are dark satin metal with fine rays, in the navy light of the picture,** nearly black in the middle. The ComfyUI grain of plates v1 read as scratches and is gone. The dash's ComfyUI asset is the panorama that its glass mirrors: one still dusk landscape that runs on behind page and dials, p95 at most 0.20, brightest along the horizon, black before the edge of the envelope, no clouds, no road, no tile and no seam repaint (Lead · Design, 2026-12-22).
- **The needles are glowing blades** with no hub and no tail. Type: Saira at normal width, weight 400, leaning 15 degrees, for speed and numerals; the same letters at 600 for the gear, with capitals of 121 px, a 10 smaller and set 0.04 em closer (Lead · Design, 2026-12-23: an upright narrow gear "looks as if it came from another dash"); Saira Condensed, upright, for the labels and P R N D, at 800 where a letter is lit; Semi Condensed for the trip's figures. The units and the gauges' marks use the scale's own letters, as on the car: Saira 500 at 22 and 24, leaning too, 0.58 bright, and 600 on Face light Dim and Dark (board v3.8). The digital speed is set close, its figures not in equal cells: a written exception to closing line 17, for this figure only.
- **Red by default** (`amgMbux`). The brand of the driven car never colours this dash: only a colour the driver picks does (rule F). No AMG or Mercedes mark: the logo zone shows the driven car's logo or the driver's name, and on boards and review pictures TJX's own pearl logo (TJX, 2026-12-22), with no name beside it, at 0.60 of its own light.
- **In the wheel delete, without its frame, one black glass pane,** made by Orchestrator · Scrim & dash fit. No seam may show inside it (Lead · Design, 2026-12-15).
- **Board v4.2 is in force:** v4.0 with v4.1's hooks and slots at the gauges' ends, and with the gear in the dials' letters, each needle's star on the ring and its red on the lip (Lead · Design's yes, 2026-12-23 01:56). v4.0 had its R0 PASS with the frame and without it (Lead · Design, 2026-12-22 23:38), after the yes beside TJX's film for both (Project Lead, 22:27). It brings the metal, the wells, the needle and the rods. Layout, lettering, limiter and page are v3.9's, and those came step by step out of v3.5 to v3.9 ([HISTORY.md](HISTORY.md)). With the code went one number: on the limiter the bar under the gear stands at 60 %, so that it is clearly another sign than the shift's. The printed 140 reads at 2.3 to 1 while the needle stands on its edge: accepted, no darker bed, the large speed carries the reading.
- **Still in force from before:** numerals at a constant 0.72 with the Face light setting; P R N D without the S; the two page lines at 0.18. The metal rests under Dark's caps as it is, so no Face light choice changes it.
- **The compact layout** has twin dials, gear, speed and logo, and neither page nor small gauges; its code comes after the merge.

## TJX's words on this dash

- 2026-12-22, in this dash's chat, on its film-lit look with the frame: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option"; a minute later: "Yes by that I meant the outside frame"
- 2026-12-22, in this dash's chat: "keep going until it's merged"
- 2026-12-22, to all dashes, passed on by the Project Lead: "keep going, make them all look like the blender renders"
- 2026-11-28, on the AMG dashes: "multi versions of AMG MBUX i love this"; "each version i want as close as possible"
- 2026-11-28, on `AmgMbuxSuperscreen`: "it needs to be what mbux is but better this applies to all mbux"; on its rejected boards: "It looks nothing like how it should", "looks nothing like MBUX"
- 2026-11-28, on an MBUX dash: "So many ideas you had when researching why am I doing this"
- 2026-11-28, on letting the driver change it: "you can change for example needle color"

## The rev limiter

The rev counter's own red zone, from the live shift point to the live limiter, and at its end one block of its own for the limiter. Nothing beside them.

| State | What shows |
|---|---|
| Rest | the zone dark red, 0.24 of its light; the block dark |
| Build-up | three steps at 0.75, 0.85 and 0.93 of the shift point: 0.42, 0.70, 1.00 |
| Shift | the zone steady and hot, the brightest moment of the dash, the needle over it; a warm bar under the gear; the block still dark |
| Limiter | the block alone flashes at 10 Hz, warm white; the zone drops to 38%, the fan and the bar to 60% |

The flash changes a box of 34 x 32 px, 35 x 32 in the compact layout. The block is warm white, about (255, 244, 236), and reads `sig.limiter_light_on`; fan, zone and bar read `sig.limiter_held`, so they never bounce with the engine. The rev needle does not either: while the driver is on the throttle it waits at the top of the bounce, and its star, its red on the rim and the lit lines with it. The steps are one table in `lights.rs`. An upshift puts bar, heat and block out on its own frame, though the revs are still up there, and nothing comes on while they fall (`Handover`); every light is dark 50 ms after its cause ends. The star at the needle's tip keeps still.

## What must be recognisable

Speed left, revs right, a page between them; full round faces; the lit stretch of scale that ends at the needle; the red sector at the end of the revs; the selected letter large in the strip under the page. The feature list is in section 1 of [RESEARCH.md](RESEARCH.md), and as measured on the photos in its section 11.

## Never

- A watch or a race gauge: no hub, no screw, no printed metal dial. The dials are a picture behind glass, in two real rims.
- A figure or a letter in a plate: they are the kit's, so that the driver's font and units can change them.
- A driven line or map on the page; an engine-data copy of `AmgMbuxSupersport`'s orange walls.
- The dot row of board v3, a strip or a pod for the shift: removed by Lead · Design.
- An empty page in play: build 1 showed a lone arrow and "0.0 mi driven" at speed.
- A look shared at thumbnail size with `PorscheAnalog`, `PaganiHorologerie` or `CarplayIsland`.

## Where things are

| What | Where |
|---|---|
| TJX's picture | `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp` |
| Real photos | `D:\FH6\dashes\amg_mbux_classic\research\references\`: 01 GT 63 Pro; 02 CLE 53, the sharpest lit frame, with the Trip page; 03 Mercedes' own picture of Classic on the move, on its style tile; 05 C 63 S E; 12 the light round the needle |
| Board in force, v4.2 | `D:\FH6\dashes\amg_mbux_classic\boards\v4_2\`: thirteen states with the frame and without it, `gear_old_new.png`, `needle_point_beside_photos.png`, `beside_film.png`, the generators in `src\`; findings in `review_lead-design\FINDINGS.md`. The R0 pictures of the look are in `boards\v4_0\`, the gauges' hooks beside the car in `boards\v4_1\` |
| The film | `D:\FH6\orchestrators\reviewers\film-bar\README.md`; this dash's two sheets with the yes: `D:\FH6\dashes\amg_mbux_classic\review\film_bar\` |
| Boards before it | `boards\v3_9\` (mirror floor, tenth gear), `boards\v3_8\` (the labels beside photo 02), `boards\v3_7\` (the ring beside the photos, the compact layout); findings in `boards\v3_5_review_orch-reviewers\` to `boards\v3_7_review_orch-reviewers\` |
| Board v3.4 | `D:\FH6\dashes\amg_mbux_classic\boards\v3_4\`, drawn by `gen_v3_4.mjs.txt`, with `sheet_real_vs_v3_4.png`; findings in `D:\FH6\dashes\amg_mbux_classic\boards\v3_4_review_orch-reviewers\FINDINGS.md`; rulings of 2026-12-22 in `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Older plate findings | `D:\FH6\dashes\amg_mbux_classic\renders\2026-12-16_plates_v3_stage4_review_orch-reviewers\FINDINGS.md`, `D:\FH6\orchestrators\tools\asset-checks\amg_mbux_classic.md` |
| Masters | `D:\FH6\dashes\amg_mbux_classic\masters\` |
| Code and recipe, on the branch | `mod.rs`, `geom.rs`, `lights.rs`, `hands.rs`, `page.rs`, `draw.rs`; `plates.rs`; `tools/asset-forge/src/recipes/amg_mbux_classic.rs` with `scene.rs` and `shape.rs` |

## Done means

The shared Done rule, and: an AMG owner names it as Classic from the render alone; the tests prove both scales, the lit lines and the rev steps on cars with limiters from 4,500 to above 20,000; every figure on the Trip page counts in play; beside TJX's film the metal is as real, with the outside frame and without it.
