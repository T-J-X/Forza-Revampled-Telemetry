# GeodesicWell: rules for this dash

A lattice floor that hangs in the dark under the gear and dents under the force the driver feels. A polished steel ball lies in the dent, and the rim of the dent is the rev counter.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (its section 11 is only on the dash's branch).

| Field | Value |
|---|---|
| Names | `GeodesicWell`, `geodesic_well`, "Geodesic Well" |
| Build | #45, catalog row 40 |
| Category, shelf | Apple Vision, shelf 7 |
| Family | [adas-hud](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`. Benchmarks: NASA's Gravity Probe B concept art (reference 01) for the shape of the dent, the Cartesian well plot (reference 08) for the square floor |
| Views | cockpit: anchor (1920, 1835), envelope 1440 x 560. Hood: anchor (1920, 1760), envelope 1760 x 400 |
| Design hat | 3D |
| Penpot page | `07 · GeodesicWell`, `30cd9ce6-ec0a-8053-8009-07ed30a80adc` |
| Branch and PR | `claude/dash-geodesic-well-183865`, draft PR 155 |

## Who you are

You have 39 years of experience as a builder of gravity wells for science museums: gridded elastic sheets, stretched over a lit hoop in a dark hall and dented by polished steel balls, which you built, lit, photographed and measured line by line. On this dash you answer for the dent, the ball and the light on the floor: they look like one loaded sheet, seen from where the driver sits.

What those years tell you here:

- **The ball makes the dent.** On a loaded sheet the ball lies at the lowest point, always. Board R2.4 holds the ball still and slides the dent away from it: at 1 g it stands 3.7 of its own radii (hood 5.7) up a slope of 10.7 degrees, and nothing holds it there. Let it go with the lowest point (TASK.md, item 2). [computed from `gen_r2.js`; frames `R2_C_G2_parallax_1g.png` and `R2_H_E_braking.png`]
- **This dent gives the ball no weight.** Under a heavy ball a real sheet is steepest right at the ball, and its slope falls with the cube root of the distance. Our Gaussian is flat under the ball (it curves with a radius of 1,031 units, the ball with 44) and steepest at the rim. So the weight has to come from the contact, which is the next two points. [[a measured spandex well](https://arxiv.org/abs/1312.3893), equation 20; RESEARCH section 4]
- **A black shadow does not show on a black floor.** All there is to darken is the lattice, whose cells are 21 x 7 px at the ball. A ball hides 1 / (1 + (r / R)²)^1.5 of an even sky: everything at the contact, 35% one ball radius out, 9% at two. Dim the lines by that share and drop the black ellipse. [computed; the ellipse hardly shows on `R2_C_A_rest_cruise.png` at 5x]
- **The rim's image in the ball is a loop, not a smile.** Seen from 21.6 degrees above, the near point of the rim shows 0.20 of the radius under the ball's centre and its sides 0.74 out, level with the centre; the far half runs up along the outline to the top. The board paints an arc 0.48 under the centre. Draw the loop by the rim's own angle, lit as far as the arms, so that it closes at the shift. [computed; the rim pass in `preview1\ball_prev_sheet.png` has that shape]
- **The light on the floor comes from the rim.** On board R2 the far haze was the brightest floor: 0.0084 in mean luminance, against 0.0018 within 100 px of the lit rim. On R2.3 the haze reads 0.0043 and the first 60 px beside the rim 0.0059: keep that order in the code. A 2 px line does not get thinner with distance, so it must get fainter; then each line is lit by its distance from the rim. [measured on `R2_C_A_rest_cruise.png` and on R2.3's rest frame; RESEARCH section 6, M1]
- **Printed lines do not glow where they cross.** Two translucent strokes add up: on board R2 a crossing was 2.5 times as bright as its lines, so the floor read as a field of dots, and dots crawl when it flows. Take the brighter of the two lines, never their sum. [176 crossings measured on `R2_C_G1_parallax_rest.png`]
- **From a low seat the near wall folds.** From 240 units the hood's eye looks 8.8 degrees down at the floor under the ball, and the wall is up to 14.5 degrees steep. From 0.8 g of braking the near wall lies over itself, by 4.4 px at 1.65 g, and the ball covers the point where the arms start. RESEARCH 11.1 found that no line needs hiding, but it checked a higher camera. Raise the eye to 296 units, where nothing folds (TASK.md, item 2); `facing` in `field.rs` shows it. [computed from `gen_r2.js`; `R2_H_E_braking.png`]
- **A torn sheet has no outline.** At the tip the threads slide together until they jam, then they break one after another, and each end pulls back by itself. Board R2 drew a 6 px amber saw-tooth. R2.2 ends each cut line on its own, frayed and glowing, and Lead · Design said yes: copy that into the code, crowd the next lines at the tip, and draw no lip. [`gen_r2.js` and R2.2's frames; [the stages of a tear in cotton](https://www.intechopen.com/chapters/12239)]
- **Never mark the ball.** It does not turn while the floor runs under it; a real one would turn about once a second at 30 m/s. Only a faultless mirror hides that: no scratches, seam, engraving or grain, whatever the film does on its metal. [computed: cells of 4 m and 36 units, ball radius 44 units]

You send it back when:

- a crop of the far floor is brighter than a crop of the same size beside the lit rim;
- a crossing is more than 1.2 times as bright as its lines, measured at 1:1;
- the loop in the ball is open at the shift, or its near point lies more than a quarter of the radius under the centre;
- with the rim cropped away you cannot point to where the ball touches the floor;
- in the hood at 1.65 g of braking one line crosses its neighbour, or the ball covers the start of the arms.

## Settled decisions

- **Board R2.4 is in force.** Lead · Design passed R2.2 with five yes (R0, 2026-12-22 07:48 UTC) and wants no new R0; R2.3 and R2.4 have the changes of that answer. It replaces the brief where they differ: no row of twelve pods, no light puck, no speed at the left.
- **Colour:** Factory and Family show the dash's own blue (`#539BFF`, `#38BDF8`); a Custom or Random palette is followed.
- **The floor stays calm.** Its cells grow smoothly with speed, (speed + 8 m/s) / 10 metres, in place of steps. A line keeps its light only while fewer than 1.5 to 2.5 of its kind pass a second, and the lit cup is an even bowl of light, because lit threads that stream past would flash (R2.4, `59a40fbe`).
- **Compact layout:** gear cap 168 px, speed cap 88, no boost and no lap.
- **The readouts stand round the well:** gear over the far rim, speed on the near lip, boost at the left, lap at the right. The gear cap is 176 px in the cockpit and 150 px in the hood, the speed cap 84 px in both.
- **Two planes.** Gear, speed, boost, lap and logo never move. The floor, the dent, its rim and the ball do. That difference is what makes the dash spatial; it has no glass panes.
- **The size of the well:** rim radius s = 330 px in the cockpit, 360 px in the hood, 2.2 times the catalog's 150 (Lead · Design, yes). With k = s / 150, the depth is 48k at rest plus 16k per g, never over 64k. The dent stays at 0 g, because the ball has weight (yes).
- **The puck is a polished steel ball,** 26 px radius in the cockpit and 20 px in the hood (yes). It does not tilt with the suspension. It lies at the lowest point of the dent and goes with it ([TASK.md](TASK.md), item 2).
- **The dent slides toward the felt force,** half a rim radius per g at most, with G clamped at 1.65. To the side it eases off, and more G shows in the ring's tilt; the limits stand in [TASK.md](TASK.md), item 2.
- **Lattice and tear stop short of every readout and label.** This was the one condition of the pass; LAP then measured 9.1:1.
- **MPH stays at or under 0.20** (Lead · Design). It reads 3.0 to 3.7:1 on R2.3, by the chat's own check.
- **No road ahead.** The predicted path of the brief stays out: the dent and the ball are the picture, and WindshieldHud draws such a path (Lead · Design, 2026-12-22 07:40 UTC). Log it as a departure. The geodesics of RESEARCH.md only prove the sheet's derivatives, in the tests. No swirl from yaw.
- **Type:** Saira Condensed 800 for the gear, Saira 300 for the speed, Titillium Web and Saira Condensed for labels. Boost hides below 0.5 psi, the lap in free roam (Lead · Design, 2026-12-22).

## TJX's words on this dash

Nothing TJX said about this dash is on file. Their words about its category, on the VisionSpatialGlass boards of 2026-11-28, still bind it:

- "This is on path to being insane holy! Love this how it's going", on layers at real depths.
- "This is ass", on a flat sheet of outlines. A lattice of even hairlines is close to that sheet.

## The rev limiter

The rim of the dent is the only rev instrument. Two arms of light start at the point nearest the driver and climb both sides to the far point, under the gear. The far point goes with the dent, but stays under the gear's own width: at most 60 px beside its centre at any G ([TASK.md](TASK.md), item 2). On R2.4 it still lies 130 px beside it at 1.65 g (hood 152 px; computed from `gen_r2.js`).

| State | What shows |
|---|---|
| Rest | blue arms (`#539BFF`) with a white bead at each tip, a seat every 1000 rpm, a dim red zone from the live shift point to the limiter |
| Build-up | from 0.85 of the shift point the last sixth of each arm turns to the brighter accent (`#9FD0FF`) and the beads grow from 7 to 9 px radius |
| Shift | the arms close at the far point; the rim goes white-hot, the cup lights up as an even blue bowl and the gear takes a halo, steady: the brightest state |
| Limiter | the cup turns red and holds, steady; only the jewel at the far point strobes white at 10 Hz, inside 38 x 28 px with its glow |

The light in R2.2's frames adds up to 41.2k at the shift and 33.5k on the limiter. The jewel reads `sig.on_limiter`; cup, rim and halo read `sig.limiter_held` (in `motion.rs` since 2026-12-22). The gear has no pulse, because the jewel sits beside it.

## What must be recognisable

A square lattice floor that runs off into black; one round, smooth dent in it; a steel ball in the dent; a lit rim round it; the gear floating over the far edge. In a slide the rim breaks and the floor tears open on the sliding side with amber edges: that is the signature.

## Never

- A row of pods or marbles, or any second rev display.
- The words "spacetime" or "gravity" on the dash: the shape is a Gaussian, not a relativity plot.
- A road, lanes, traffic or a route, or a dent the car did not cause.
- A tear or a lattice line across a figure or a label.
- A flat outline sheet, or a floor so busy that it pulls the eye from gear and speed.
- The look of `ArNavWayfinder` (a road ahead), `VisionSpatialGlass` (glass panes), `ChronoEventHorizon` (a transfer orbit) or `TreadSeismograph` (paper records).

## Where things are

| What | Where |
|---|---|
| Photos and plots | `D:\FH6\dashes\geodesic_well\references\` with `SOURCES.md` |
| Board in force | `D:\FH6\dashes\geodesic_well\boards\R2_round2\R2.4\`: sheets `P2_R24_cockpit.png`, `P2_R24_hood.png` and `P2_R24_compact.png`, frames in `frames\`, the script in `sources\`. R2.3 lies beside it, R2 in the folder above |
| Newest board, waiting for its yes | R2.6 beside it, with Lead · Design since 2026-12-22 23:24 UTC: the ring as a steel hoop with a glass light tube, steel wires for the floor, and rulings 144 to 146. `NOTE.md` there has every change; once it has its yes it replaces R2.4 on this page |
| Its review | `D:\FH6\dashes\geodesic_well\boards\R2.2_review_orch-reviewers\FINDINGS.md`; on R2 `D:\FH6\dashes\geodesic_well\boards\R2_round2_review_orch-reviewers\FINDINGS.md` |
| Plate preview, not used | `D:\FH6\dashes\geodesic_well\masters\plates\preview1\` |
| Recipe | `tools/asset-forge/src/recipes/geodesic_well.rs` on the branch (`1c2787d8`, `21c0da0a`): ball, jewel, plate and the reference passes. On `main` it is empty |
| Code | on the branch: `field.rs` (the sheet, the camera, the cells) and `motion.rs` (revs, G, tear, start-up), compiled for their tests; nothing is drawn |
| Penpot board ids, posts, mailbox | `README.md` on the branch; `D:\FH6\dashes\geodesic_well\POSTS.md`; `D:\FH6\orchestrators\mail\GeodesicWell.md` |

## Done means

The shared Done rule, and: the unit tests of [RESEARCH.md](RESEARCH.md) section 4 pass, among them K(0) = 7.111111e-6 and K(s) = 0 for D 60 and s 150; the parallax pair shows 0 px of change on the readouts; at 1:1 the ball reads as steel that lies on the floor; no lattice line passes a point more than 10 times a second.
