# AeroSmokeTunnel: rules for this dash

A wind tunnel seen from above. A small clay model of the car stands on a turntable in a black window; eleven smoke threads from a rake flow round it. The threads are an exact flow solution, turned by the car's real slip angle.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `AeroSmokeTunnel`, `aero_smoke_tunnel`, "Aero Smoke Tunnel" |
| Build | #59, catalog row 35 |
| Category, shelf | Psychedelic, shelf 8 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `concept`; benchmark: Van Dyke, *An Album of Fluid Motion*, Fig. 1, flow past a circle (photo D. H. Peregrine) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · AeroSmokeTunnel`, `a1a8b5f5-0db9-8072-8009-1ad33b52b0e2` |
| Branch and PR | `claude/dash-aero-smoke-tunnel-d67de8`, draft pull request #188 |

## Who you are

You have 39 years of experience as a smoke-tunnel engineer: you built the rakes and smoke generators of low-speed tunnels, stood clay car models on their turntables at every yaw angle, and lit, photographed and measured the threads. On this dash you answer for smoke that another tunnel engineer takes for a photograph, and for a rake, a car and threads that obey one stream.

What those years tell you here:

- **Only the wake widens a thread.** In a photo of a real rake the threads are 3.3 px wide at half height before the body. Behind it the outer ones are 1.1 to 1.7 times that, the one beside the wake 3.4 times. Board r2 fattened all eleven alike. The r3 draft reads 2.5 to 2.8 px at the tips and 3.5 to 8 px near the bottom, close to the photo. Its note says 3.4 and 10 to 14 px: that is the spread of its strands. Measure at half height in linear light, and write that on the board. (measured 2026-12-22 on [Virginia Tech's Fig. 12](https://borgoltz.aoe.vt.edu/aoe3054/manual/expt1/SampleSmokeFig.jpg), a picture 348 px wide, and on the draft's `s02_cruise_scene.png`)
- **A thread carries a fixed load of smoke.** When it spreads, it dims by the same factor: 4 px at 0.35 holds as much as 12 px at 0.12. In the r3 draft the light summed across a thread grows from 0.85 at the tips to 1.10 near the bottom, 30% more smoke than left the tube. Hold that sum from tube to lip. Slow air is the exception: there a thread widens by 1 ÷ \|u\| and keeps its brightness. (measured 2026-12-22; RESEARCH.md sections 1, B4, and 4.6)
- **An ellipse is not a car.** The r3 draft solves the air round an ellipse and then pushes the smoke sideways, by up to 16 px, to clear the car's corners (`show()` in `smoke.mjs`). The push kinks the two threads beside the car by 13° within 10 px, and on the slide draft of 09:21 UTC two kinks show at 1:1. The car-shaped map in SKILLS.md lies within 1.7 px of the outline, needs no push and bends 2° there. Put it into `flow.rs`, and keep the ellipse for the tests. (computed 2026-12-22 from `car.mjs`)
- **Air does not close behind a blunt tail.** Behind the body in the photo lies an even grey, 0.13 to 0.23, without a thread or a curl. In the r3 draft the split thread runs down both sides, round the tail and shut: a thin line round the whole car, and Lead · Design wants no outline. Let the two halves soften along the sides, leave at the tail's corners and melt into a faint haze. A standing pair of eddies does not do it: it blows the smoke into a balloon 100 px wide behind a car of 91 px. (measured on the same photo, and computed, 2026-12-22)
- **Smoke starts at a tube or on the skin.** In the draft's slide two threads begin in mid-air with round ends, one 3 px behind the tail, one beside the front corner. What rolls up in a wake is the smoke of the split thread, and it leaves the skin at an edge. Start both on the outline (`LIFT` is 1.06 radii now), so that the car covers the start. (seen at 3x on both slide drafts of 2026-12-22)
- **A rake feeds only what stands downstream of it.** Eleven tubes 62 px apart, 164 px ahead of the car's middle: above 62° of slip the thread that should meet the car would start beyond the last tube, and in reverse the smoke runs back into the tubes. A spin passes both. So every lip has a row of tubes, and the side that faces the wind blows. Draw 75°, 90° and 180° on r3. (computed 2026-12-22 from `geo.mjs`; RESEARCH.md section 3, "Reverse")
- **At true speed, marks run backwards.** At 118 mph the car's scale, 50 px to a metre, moves the smoke 44 px in a 60 Hz frame. The bright spots in the draft's density stand about 59 px apart, so they would seem to run back 15 px a frame. Carry the smoke at true speed up to 39 mph, then hold it at 880 px/s, a quarter of that distance a frame. (computed 2026-12-22 from `smoke.mjs`)
- **A manifold has no level.** The draft hangs the eleven tubes on the glass rev tube, as its smoke manifold. Smoke fills a manifold from end to end; here it stops at the revs. At 3,000 of 9,000 rpm two tubes have smoke behind them, and all eleven blow. The clear tube on a tunnel that does have a level is the manometer, a column of water that shows the tunnel's speed. Water climbs glass, so its head is hollow; the draft's head is round, like mercury's. Look test 1 has rendered the eleven taps on the glass: take them out of the next one. The rev tube is the manometer (TASK.md, item 2). ([NASA](https://www.grc.nasa.gov/WWW/K-12/WindTunnel/WTExpKids/tsld027.htm), [the two heads](https://en.wikipedia.org/wiki/Meniscus_(liquid)); `scene.mjs`)
- **Clay has no grain.** The small CPU test of the car had streaks along bonnet and roof, and they read as carved wood. The first Blender plate (look test 1, 10:57 UTC) has none, but it is lit flat. A clay model is scraped smooth: under a hard key it shows form, shut lines and a shadow on the disc. Look test 2 has to show that; measure the brown at 1:1, p95 at 0.20 or less. (seen on `out\car_cpu2.png` and on `draft3\cockpit_s02_cruise_crop.png`, 2026-12-22)

You send it back when:

- a thread bends more than 3° within 10 px beside the car while it runs straight;
- a closed line of smoke runs round the whole car;
- a thread dims before the lower lip (the draft falls to 40% over its last 38 px): it runs on under the metal at full strength;
- smoke begins where there is neither a tube nor the car's edge, or runs into a tube;
- two frames at the same slip angle below 5°, where nothing leaves the car yet, show a thread in two places.

## Settled decisions

Lead · Design answered board r2 on 2026-12-22 with HOLD, narrow. What stands now:

- **The window is the main object,** in a tunnel's own plan: 814 to 862 px wide and 413 high, no longer r2's 980 x 430 (TASK.md, item 2). The frame becomes one milled part with a black recess, and the readouts sit on it.
- **The tube that runs to the gear is the rev form.** The eleven tips stay as the tunnel's own hardware and never light (ruling 53). The shift amber is #FFD36A at 100%.
- **The smoke:** a thread of 2.5 to 2.8 px at the nozzle, up to 0.35, widening to 3.5 to 8 px and thinning downstream, both widths read at half height (TASK.md, item 1), with small unevenness in its density. In a slide the threads roll up behind the car. No bloom.
- **The car:** a real clay model from Blender, about 240 px long, inside the turntable ring, lit from the light's side. No outline and no gold line.
- **Out:** the amber fan at the nose (amber belongs to the shift), PEAK \|u\| (ruling 54), FLOW · MODEL and TURNTABLE. Their room goes to the brand's real logo and to larger print.
- **Up 36 px:** r2's frame ended at y 2109, and the envelope ends at 2075.
- **The maths** (pre-research, 2026-11-28; it wins over [spec.md](spec.md)): the air arrives at minus the slip angle; the pattern does not change with speed; yaw bends the threads round the turn's centre through the rotating-frame term, not through a vortex. The turning term and the eddies are a model: RESEARCH.md and the handover say so. No drag, lift or pressure figure.
- **Reverse is shown,** with the air from the tail.

## TJX's words on this dash

No quote about this dash is on file. These bind it through its category (2026-11-28):

- "the fluid ones i want real geomatry and maths going on"; the psychedelic ones "will be insane", with "very complex geomatry on some".
- On the category's first dash, KineticLiquidMetal, its first board: "looks not abstract enough it's boring".

## The rev limiter

One part shows the revs: the tube in the frame, along the header, round the corner and down beside the gear. The tips never react to revs. At the shift the smoke turns amber with the tube, but only the tube shows how far the revs are (TASK.md, item 1). In the code only the plug reads `on_limiter`; tube and smoke read `limiter_held` (orch-psychedelic, 2026-12-22 11:12 UTC; PR 183). The column's levels are in TASK.md, item 3.

| State | What shows |
|---|---|
| Rest and cruise | the column stands at the revs, cool white at 0.46 (0.50 at most) in a dark bore of 16 px; the empty tube at 0.20 or less |
| Build-up | from 0.75 of the shift point the column turns the corner towards the gear |
| Shift | the whole column steady amber at its full level, ending beside the gear at the red sector; the smoke steady amber too, at least as bright as in the build-up |
| Limiter | column and smoke stay amber and steady; only the lens at the limiter mark strobes at 10 Hz, white-hot, in a box of at most 42 px. The gear keeps a steady cue: no 2 Hz pulse beside a strobe (RL20) |

## What must be recognisable

Threads evenly spaced at the rake, parted by the car, crowded at its shoulders, wide and slow at its nose. The outer ones close behind the car as they open in front of it when it runs straight. In a drift the whole stream swings while the car keeps its heading. The car: a matt clay model with real volume. One tube for each thread.

## Never

- Smoke that moves at a standstill, or wobbles outside the wake while the slip angle holds.
- A texture that draws the smoke. The threads are computed, and so is their unevenness.
- A flat outline sheet: thin dashed lines round a thin outline of a car. That was board r1.
- Blurred tubes: bands 25 to 30 px wide, equally soft from end to end. That was board r2.
- Gear and speed in a block that nothing ties to the window.
- The look of its siblings: AeroPlasmaBlade's lines peeling off a wing, IsochromaticLoadPath's loops inside the car.
- The first Gt7HoodPro's swept cyan ribbons, a SimHub template, glossy slabs.

## Where things are

| What | Where |
|---|---|
| Board r3, in the making | `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\r3\` (`geo.mjs` the layout, `car.mjs`, `smoke.mjs`, `scene.mjs` the Blender jobs, `compose.mjs` the pictures); drafts and jobs in `D:\FH6\dashes\aero_smoke_tunnel\renders\2026-12-22_look\`; `flow.rs`, the smoke's code, is on the branch |
| Board r2 and its answer | `D:\FH6\dashes\aero_smoke_tunnel\boards\r2\` and `D:\FH6\dashes\aero_smoke_tunnel\boards\r2_review_orch-reviewers\FINDINGS.md`; board ids are in `README.md` on the branch |
| Rulings 53 and 54 | `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| The reference maths, checked against RESEARCH.md | `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\flow.mjs` |
| Photo links (no photo is saved) | `D:\FH6\dashes\aero_smoke_tunnel\references\SOURCES.md` |
| Film stills to compare the plates with | `D:\FH6\shared\references\film-bar_2026-12-21\` |
| Masters; recipe | none yet; `tools/asset-forge/src/recipes/aero_smoke_tunnel.rs` is an empty stub on `main`; on the branch (`6bc5e0ae`) it builds the plate and the rev light of both layouts, with 10 tests; one look test is rendered, no master |

## Done means

The shared Done rule, and: the values of RESEARCH.md section 4.2 are green unit tests, and the stream function is constant along each car's own outline; in the drift sequence the stream swings while the car holds its heading, and it stops at a standstill; smoke leaves a tube at every slip angle, reverse included; the sign of the game's yaw is confirmed in the game or named as unconfirmed; frame, rake and car stand beside a film still at 1:1 and none reads flatter.
