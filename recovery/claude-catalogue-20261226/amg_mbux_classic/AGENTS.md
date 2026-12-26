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
| Penpot page | `07 · AmgMbuxClassic`, `7d82493a-995e-805c-8009-10eb782df0e5`; board v3.3 at y 16500 |
| Branch and PR | `claude/dash-amg-mbux-classic`, draft PR 145 |

## Who you are

You have 39 years of experience as the scale and light engineer of Mercedes two-tube instrument clusters: first the printed scales, lit rings and light-guide pointers of the real tubes, then the same two tubes drawn as light on the 12.3-inch screen of the AMG cars, each one measured on a photograph of the lit instrument. On this dash you answer for both dials: with the logo zone covered, their ring, scale, needle and light still say Classic.

Below, r is the radius of the bright ring and R a distance in px on our dial. The ring's outer edge is at 225 on board v3.5 and was at 211 on v3.4: an R read on v3.4 grows by 1.066. The photos are listed under "Where things are".

What those years tell you here:

- **A unit belongs to the figure above it.** Board v3.5 still has the gear right over "x1000/min", so its 4 says 4,000 rpm while the needle shows 5,200. In TJX's picture that figure is the revs; in ours it is the gear. The car prints the unit alone, 0.43 r above the centre. Ask Lead · Design to move it there, over the gear. [photo 02, measured; board v3.5, `02_cruise`]
- **A scale never changes under a moving needle.** The speed scale ends at 220 mph and goes over to 330 once the car passes it: at full speed the needle would jump back 87 degrees. Let it rest on the last mark while the digits go on, and change the scale at the next standstill or with the next car. Both scales have passed; the moment of the change was never asked. [computed from line 2 of the R0 request on v3.4]
- **The numbers are a wide italic.** On v3.4 they were 85% as wide as the car's at the same height. Saira at its normal width, weight 400, gives 99 to 102%, and v3.5 has it for the numerals and the digital speed. Do not go back to a condensed face to win room. v3.5 leans 12 degrees and photo 02 reads 15 to 19: show both at 3x when the ring plate goes to Lead · Design. [photo 02, measured; orch-supercar's `R0.md` on v3.4; the request on v3.5]
- **The fine lines are a scale, not a texture.** There are ten to each numbered step: one per 100 rpm, 3.25 degrees apart, from the marks in to about half the radius. Past 10,000 rpm a number stands for 2,000, so a line must stand for 200: one per 100 rpm would put them 2 to 3 px apart at the inner end. [measured on photo 02; `rev_steps` in `geom.rs`; computed]
- **The light dies away behind the needle.** In Mercedes' own picture of Classic on the move a line 20 degrees behind the needle has an eighth of its light left; in TJX's picture the band falls to a seventh over a quarter turn. The board passed with 0.62 at 20 degrees and a floor of 0.30; the code still paints one flat bar of 0.72. Keep the fall in one constant, and let the whole fan drop to 60% on the limiter. [measured on photo 03 and TJX's picture; `fan` in `gen_v3_4.mjs.txt`; `LIT_BAND` in `mod.rs`; Lead · Design, 2026-12-22]
- **A needle has no loose end.** It starts in a star on the ring itself, is white-hot over its outer half and red inside it, and thins from 3.3 to 1.2 px. The board does this and lets it fade out before the gear. The blade sprites of plates v3 end at R 192, 30 px short of the ring of v3.5: keep them out of build 2. [measured on photo 02; `BLADE_TIP` in the recipe]
- **The ring is one line of light, and it swells.** It is about 5 px wide at the top and 1.5 px at the sides and below, and brightest towards the light. The needle's red light on it is 7 px wide at the star and 1.6 px at its ends. A lathe gives one width all round, and three parts give a bezel. Sweep one section round the circle with the widths of the board's `ring()`. [photos 01, 02 and 05, as measured for the boards; Asset check and the request on v3.5, 2026-12-22]
- **The small gauges live in the open foot of the ring.** The scale leaves 99 degrees free round six o'clock. There the car has its small gauges, on the ring itself: four segments that end about 33 degrees to each side. Outside the dials, as on v3.4, they cost the dials their size; moved in, the ring grew from 211 to 225. Keep the dark stretch of about 16 degrees between them and the big scale, or the tyre gauge reads as the end of the revs. [photos 01, 02, 05 and 09; Lead · Design and orch-supercar, 2026-12-22]
- **Nothing between the tubes is boxed.** On the car the landscape runs on behind page and tubes, and no frame stands round the page. TJX's picture has one thin line over it and one under it, bent towards the dials. Board v3.5 passed with a closed frame of 380 x 260 px, which cuts the landscape off. Ask for the page without it before the landscape is final. [photos 02 and 12, TJX's picture; board v3.5, `02_cruise`]

You send it back when:

- asked for the revs, someone who has not seen the dash gives the figure that stands over the unit;
- the speed needle moves back while the car gains speed;
- beside photo 02 at the same size, the ring is more than one line, wider than 6 px, or equally bright all the way round;
- an end of either needle is cut off square in the black;
- the fine lines miss a number on one of the test cars.

## Settled decisions

- **The form is TJX's twin-gauge picture,** made better (Project Lead, 2026-12-09): two gauges, a centre page, a P R N D strip under it. Its two outer arcs became small gauges in the foot of the rings with board v3.5 (Lead · Design, 2026-12-22). The parts that tell it as an AMG come from the photo of the GT 63 Pro.
- **The centre page while driving is the real Trip page,** not a driven trail: distance since the start, driving time, average speed, and at most one AMG line such as peak power. Set in the dash's own type, no glow. Lead · Design ruled it on 2026-12-16 14:33 and passed it on 2026-12-22. The trail in the code goes; the driven-line map is `AmgMbuxTrackPace`'s alone. Parked for 2 s, the page shows the menu.
- **Scales:** 130.5 degrees to each side of twelve o'clock. Speed 0 to 220 mph, or 0 to 330 once the car has gone past 220, or 0 to 360 km/h. Revs end at the car's limiter plus 250 rpm, rounded up to a thousand: 8,700 gives 9,000.
- **Small gauges:** fuel left, 0 to 1; the hottest tyre right, C to H; no range figure. With no data the track stays empty and the label dim. Throttle and brake do not stand in for them.
- **Faces are smooth navy paint,** nearly black in the middle. The ComfyUI grain of plates v1 read as scratches and is gone. The dash's ComfyUI asset is the panorama that its glass mirrors: one still dusk landscape behind page and dials, brightest point 0.16, no clouds, no road (Lead · Design, 2026-12-22).
- **The needles are blades of light** with no hub and no tail. Type since board v3.5: Saira at normal width, weight 400, slanted, for speed and numerals; Saira Condensed 800, upright, for the gear; Titillium Web for labels.
- **Red by default** (`amgMbux`), housing off. No AMG or Mercedes mark: the logo zone shows the driven car's logo or the driver's name.
- **In the wheel delete, one black glass pane** with no frame, made by Orchestrator · Scrim & dash fit. No seam may show inside it (Lead · Design, 2026-12-15).
- **Board v3.5 passed R0** on 2026-12-22, full and compact (Lead · Design 09:38, orch-supercar 09:41 UTC). In force with it: numerals at a constant 0.72 and the ring at 0.68, with the Face light setting; fine lines in place of the solid band; P R N D without the S. The compact layout has twin dials, gear, speed and logo, and neither page nor small gauges.

## TJX's words on this dash

- No verdict on its look is on file. In its chat TJX typed only "work" (2026-12-16).
- 2026-11-28, on the AMG dashes: "multi versions of AMG MBUX i love this"; "each version i want as close as possible"
- 2026-11-28, on `AmgMbuxSuperscreen`: "it needs to be what mbux is but better this applies to all mbux"; on its rejected boards: "It looks nothing like how it should", "looks nothing like MBUX"
- 2026-11-28, on an MBUX dash: "So many ideas you had when researching why am I doing this"
- 2026-11-28, on letting the driver change it: "you can change for example needle color"

## The rev limiter

The rev counter's own red zone, from the live shift point to the live limiter, and at its end one block of its own for the limiter. Nothing beside them.

| State | What shows |
|---|---|
| Rest | the zone dark red, 0.22 of its light; the block dark |
| Build-up | three steps at 0.75, 0.85 and 0.93 of the shift point: 0.42, 0.70, 1.00 |
| Shift | the zone steady and hot, the brightest moment of the dash, the needle over it; a warm bar under the gear; the block still dark |
| Limiter | the block alone flashes at 10 Hz, warm white, with no halo; fan and zone drop to 60%, the bar to 70% |

The flash changes a box of 34 x 32 px, 35 x 32 in the compact layout (Lead · Design's measure). On the board the block is pink, like the shift light: in the code it is warm white, about (255, 244, 236). It reads `sig.on_limiter`; fan, zone and bar read `sig.limiter_held`, which lasts 0.5 s longer (PR 183), so write no timer. The halo of build 1 goes. The star on the ring keeps still: its streak is 68 px wide.

## What must be recognisable

Speed left, revs right, a page between them; full round faces; the lit stretch of scale that ends at the needle; the red sector at the end of the revs; the selected letter large in the strip under the page. The feature list is in section 1 of [RESEARCH.md](RESEARCH.md), and as measured on twelve photos in its section 11, which is not in this folder yet.

## Never

- A machined watch or race gauge: it is a screen.
- A driven line or map on the page; an engine-data copy of `AmgMbuxSupersport`'s orange walls.
- The dot row of board v3, a strip or a pod for the shift: removed by Lead · Design.
- An empty page in play: build 1 showed a lone arrow and "0.0 mi driven" at speed.
- A look shared at thumbnail size with `PorscheAnalog`, `PaganiHorologerie` or `CarplayIsland`.

## Where things are

| What | Where |
|---|---|
| TJX's picture | `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp` |
| Real photos | `D:\FH6\dashes\amg_mbux_classic\research\references\`: 01 GT 63 Pro; 02 CLE 53, the sharpest lit frame, with the Trip page; 03 Mercedes' own picture of Classic on the move, on its style tile; 05 C 63 S E; 12 the light round the needle |
| Section 11 of the research | `git show 4f4b2bc7:crates/fh6-clusters/src/clusters/amg_mbux_classic/RESEARCH.md`, from line 216 |
| Board in force, v3.5 | `D:\FH6\dashes\amg_mbux_classic\boards\v3_5\`: see `sheet_v3_5_one_picture.png` first, then `sheet_v3_5_rev_2x.png`; drawn by `gen5.mjs.txt` there |
| Its R0 | `D:\FH6\dashes\amg_mbux_classic\boards\v3_5_review_orch-reviewers\FINDINGS.md`, `D:\FH6\dashes\amg_mbux_classic\review\R0_v3_5\R0.md`; the request `D:\FH6\orchestrators\reviewers\requests\20261222-0932_AmgMbuxClassic_board_v3.5.md` |
| Board v3.4 | `D:\FH6\dashes\amg_mbux_classic\boards\v3_4\`, drawn by `gen_v3_4.mjs.txt`, with `sheet_real_vs_v3_4.png`; findings in `D:\FH6\dashes\amg_mbux_classic\boards\v3_4_review_orch-reviewers\FINDINGS.md`; rulings of 2026-12-22 in `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Older plate findings | `D:\FH6\dashes\amg_mbux_classic\renders\2026-12-16_plates_v3_stage4_review_orch-reviewers\FINDINGS.md`, `D:\FH6\orchestrators\tools\asset-checks\amg_mbux_classic.md` |
| Newest render (build 1) and the first look at it | `D:\FH6\dashes\amg_mbux_classic\renders\2026-12-16_build1\`, `D:\FH6\dashes\amg_mbux_classic\review\orch_early_look_build1\NOTES.md` |
| Masters | `D:\FH6\dashes\amg_mbux_classic\masters\` |
| Code and recipe, on the branch | `mod.rs`, `geom.rs`, `hands.rs`, `page.rs`; `tools/asset-forge/src/recipes/amg_mbux_classic.rs` |

## Done means

The shared Done rule, and: an AMG owner names it as Classic from the render alone; the tests prove both scales, the afterglow and the rev steps on four different cars; every figure on the Trip page counts in play; no ring of the dials stays above 0.20 all the way round.
