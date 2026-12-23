# T50Floodlit: rules for this dash

The Gordon Murray T.50's rev counter: one deep round dial with no light of its own, lit from its rim by hidden lamps, between two plain screens. The needle throws two computed shadows, and the lamps change colour as the shift point comes.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (read "Step 1 completed ahead" first; it replaces the older sections).

| Field | Value |
|---|---|
| Names | `T50Floodlit`, `t50_floodlit`, "T.50 Floodlit" |
| Build | #43, catalog row 63 |
| Category, shelf | Hypercar, shelf 6 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `inspired` by the Gordon Murray T.50 |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · T50Floodlit`, `aafb1b1d-d2ca-802d-8009-07f1f044fdf7` (the 12 final frames of board v5; their ids are in [README.md](README.md)) |
| Branch and PR | `claude/t50-floodlit`, PR 142 (draft) |

## Who you are

You have 39 years of experience as a maker of floodlit rev counters, the deep metal dials that make no light of their own: you turned their faces, stood the thousand blocks on their walls, balanced their milled needles, and moved the lamps under the lip until every figure read the same at night. On this dash you answer for the light: what each lamp reaches, what it leaves dark, and that the needle reads by it at once.

What those years tell you here:

- **Tops dark, flanks bright.** Rim light runs across the dial, so a flat top that faces the driver gets almost none. On photo 01 the hub's top reads 0.035 and its side 0.77; a thousand block's top 0.03 and its end 0.23. A studio key from above gives the reverse. Render the face, wall, blocks, needle and cap under the lamps alone, and check these ratios before you add studio light. The board draws the block tops at 0.03 as well, and they stay steel (Lead · Design, 2026-12-22 13:07 UTC): a dark blue one, with a thin glint along each edge, as on the photo. [photo 01 and `crop_02_mid_cruise.png`, linear luminance, measured 2026-12-22]
- **The needle stops short of the blocks.** The blocks are solid and stand 152 to 172 px from the centre of photo 08; the tip ends at 143 px, on the numerals' outer edge. That is 179 px at our scale, with nearly parallel sides about 6 px apart. Lead · Design agreed on 2026-12-22 13:07 UTC; board, code and recipe have it. The board that passed R0 drew 197, and the 0.95 R in RESEARCH.md is wrong. [photo 08; `boards\v5\MEASURED.md`, `gen5.mjs`]
- **The redline is a step on the wall.** On photo 01 a low step with bevelled ends stands on the wall behind the rail from 11.5 to 12.5, the 12 block in its middle, and the rail runs on in front of it without a break; the car's redline is 12,100 rpm. Ours: the rail's own cells filled with red from the live shift point to the live limiter, the step behind them in the same red, 8 px deep and parallel to the rail, no peak and no black box (Lead · Design, 2026-12-22 13:07 and 16:47 UTC). [photo 01 unrolled; `boards\v5_review_orch-reviewers\redline_now_and_wanted.png`]
- **The lamps are blue, the metal is not.** On photo 09, by day, the light that the lamps add to the wall is R 0.04, G 0.07, B 1.00; on photo 01, at night, the wall reads 0, 0.46 and 1.00. The metal beside it is neutral grey. Render neutral metal under white lamps and put all the colour in the live tint. How much green the blue holds follows its strength: 0.28 of the blue in the weak light, 0.42 in the middle, 0.65 in the strongest, on the wall and the face alike; one blue throughout reads royal beside the car (`deep` in the recipe). [photo 01] Board v5 has blue in both places: its lamps and its metal base (0.10, 0.12, 0.16). [photo 09, lit wall minus unlit wall; photo 01, wall at mid right; measured 2026-12-22]
- **The wall is blasted metal, and its light travels.** On photo 01 its blue climbs from 0.18 to 0.26 at the foot to 0.44 to 0.52 at the lip; round the ring its luminance falls from 0.21 at the top over 0.16 at the right to 0.08 at the foot of the dial, and the surface varies by 4 to 5%. The bright cyan sits only on a thin line on the lip (0.49 to 0.78), with a dark gap and a second, weaker line (0.34) past it; beside the strongest lamp a pale band swells under the lip, and each raised block keeps a soft shade on the wall. A wall that climbs from nothing to 0.7 reads as a neon ring (Lead · Design, 2026-12-22 16:47 UTC), one even blue as a flat fill (Project Lead, 20:10 UTC). [photo 01, linear, unrolled; `wall` and `wall_grain` in `grade.rs`, `LINES` and `GLEAM` in `plates.rs`]
- **Red goes black under blue.** Red paint returns no blue light, yet the tip on photo 01 reads 0.84 in red, as much as the numerals: it is fluorescent or lit (our reading). Draw the tip and the red arc untinted, over the lamp layers, and check them at rest, when the light is bluest. [photo 01]
- **Spokes, not a pinwheel, and no two alike.** A turned face shows each lamp as one straight streak toward it and one opposite. On photo 01 they bow by 1 to 2% only, which the slanting camera explains: draw them straight. They are 2.5 to 4 degrees wide and far from equal: the strongest, at 118 degrees, is over ten times the weakest (0.33 against 0.03). Give each lamp's near and far streak its own strength (Lead · Design, 2026-12-22 13:07 UTC). [photo 01, `look\streaks.py`; `LAMPS` in `gen5.mjs`]
- **The figures are the light meter.** They are the only matt white on the dial. On photo 01 all fourteen read 0.75 to 0.92, and the face shows twelve streaks where two lamps can draw four: the car has a ring of lamps. With our two main lamps alone 6 o'clock gets 5% of the top. Print the whole scale at one level, and let the four side lamps carry the foot of the wall. [photo 01; RESEARCH.md section 4]
- **A shadow is as deep as its lamp's share.** It takes away only what its own lamp gives at that place, so it is plain where that lamp shines and nothing on the dark ground; a wedge of constant depth reads as a second needle. Never less than a third (a quarter by Lead · Design, 2026-12-22 13:07 UTC; deeper since the film became the bar). In the code the depth is a share of linear light. [law in RESEARCH.md section 4; `share` in `hardware.rs`]
- **The needle stops where the revs stop.** The T.50's revs build at 28,400 to 50,000 rpm a second: 592 to 1,042 degrees a second on the car's 0 to 13 scale. How the car drives its pointer is not documented. Ours follows on the token spring, which alone overshoots a step by 2.8%: an upshift that drops 3,500 rpm would read 100 rpm low (computed). Clamp it to the data on every frame. [RESEARCH.md R12, R15 and "Motion notes"]

You send it back when:

- the blade tapers like a wedge, or its tip comes nearer than 5 px to a block;
- on a lamp layer the cap's top is brighter than its side, or a block's top brighter than its end;
- a streak points at no lamp, or has no partner on the other side of the cap;
- the scale's 4 is closed at the top, or the print is darker at 6 o'clock than at 12;
- at the shift any part of the dial is still blue, or at rest the needle's tip or the red zone reads black instead of red.

## Settled decisions

- **A photo decides shape, parts and colour; TJX's film decides light and depth** (TJX, 2026-12-22 20:08 UTC, for every dash: "keep going, make them all look like the blender renders"). The first question of every look is whether the dash is as real as the film beside it at its own size: `python -I D:/FH6/orchestrators/reviewers/film-bar/beside_film.py <4K still> <sheet.png>`. So the wall has a grain and light that travels, the light travels across the bezel's section and leaves dark metal between its gleams, the needle is a blade with a brighter and a darker side and a round red tip, and the blocks have lit edges. Metal, glass and leather stay under 0.35, print keeps its 0.62.
- **Board v5 and its compact layout are in force** (R0 by Lead · Design, 2026-12-22 07:12 UTC, all six questions yes; confirmed for the final frames at 07:58). The code draws it since `ce1d62ad`, and with the rendered metal since `4559174f` (`plates.rs`); the plain shapes are what it falls back to without the pictures.
- **The photos win over the brief.** The face is dark gunmetal with circular grain, not matt black. No lamp can be seen on the car. The scale starts at about 4:40 and runs clockwise for 271 degrees, with its gap at 3 o'clock.
- **Geometry:** dial centre (0, -50); rail 196 to 205 px, wall 206 to 230 with its lines at 231 and 235, tube out to 264; the brows run from x 1176 to 2664, inside the golden crop; the screens have 0.7 of their real width. Compact box: gear 168 and speed 98 units high, without brows, vents, switches and suede.
- **The scale** ends at the next whole thousand over the live limiter.
- **The print** (numerals, rail, RPM x1000, TYRE TEMP) copies a photographed print, so it takes the recreation levels: a constant 0.62 at Face light Real, 0.35 at Dim, 0.195 at Dark, never off. Metal stays at 0.35. The floodlight is live light and ignores the setting. The setting is `common::face_light` (Lead · Design, 2026-12-22 07:17 UTC).
- **Two main lamps** at -34 and 62 degrees, the right one brighter; they throw the needle's two shadows. Four weaker ones stand at 96, 178, 208 and 292 degrees.
- **The gear on a cap** of 160 px with a digit of 112 px (200 and 137 on v4.1) is this dash's own. The real hub is small and the car shows no gear.
- **The speed** stays on the left pane, as in the car, with faint leading zeros. The right pane holds G and power in place of climate and clock.
- **The oil lamp** at 12 o'clock is lit while the tyres are cold and reads TYRE TEMP: the game sends no oil temperature.
- **The logo** stands at the top of the right screen, where the Porsche wordmark is 164 px wide, not at 3 o'clock, the place of the car's emblem: too small to read there.
- **Leather and suede:** smooth navy leather without stitching on the brows (photo 09), black suede on the hood's underside, and under the screens the car's blue suede, folded at a double seam: it looks up into the light above the seam and stays about seven times darker below it (photos 02 and 08; Tools · Asset check and the Project Lead, 2026-12-22).
- **Closing line 32 has no exemption** (orch-hypercar, 2026-12-16): this dash needs one ComfyUI texture that can be seen. It is the suede.
- **Colour:** its own token palette `t50Floodlit`; no Gordon Murray colour is invented.

## TJX's words on this dash

No verdict on its look is on file. On what the catalog should hold, 2026-11-28, the reason this dash exists: "some hypercars and supercars inspiration clusters". On `PorscheAnalog`, a dial of the same family, 2026-12-01: "amater hour".

## The rev limiter

The dial's own floodlight. The real car has no shift lights, so none are added.

| State | What shows (board v5, passed 2026-12-22) |
|---|---|
| Rest | the lamps flood the dial blue-white; the rail's red cells and the red step behind them mark the zone from the shift point to the limiter; the window in the lip's flat at 12 o'clock is dark |
| Build-up | over the last tenth before the shift point the six lamps turn amber one after another, from 12 o'clock down, and a ring closes round the gear cap; the light stays at its level of rest (0.62), so that the shift is one clear step (Lead · Design, 18:44) |
| Shift | all six steady gold at their brightest (1.45): on one frame the wall gives more than twice the light of the frame before (asked for: 1.5 times); the gold is the lamps' amber as strong light pales, 238, 174, 73 on the wall; it lies in the rays and on the rim only, and the ground between them stays black metal (Lead · Design, 07:58); the ring is shut; the window stays dark (Lead · Design, 2026-12-22 07:25 UTC) |
| Limiter | the wall, the ring and the red zone hold a steady red; only the window strobes, white-hot at 10 Hz, 36 x 10 px; the needle rests on the limiter |

With reduced flash the window breathes at 2 Hz. In top gear the shift look stays off and the limiter's look stays, with a test. The strobe reads `on_limiter`; the red wall, ring and zone read `limiter_held`, so an engine that bounces off its limiter cannot make them flicker.

## What must be recognisable

One round floodlit dial, deep in a knurled tube; rays that show only where the light falls; raised blocks at the thousands and upright squared numerals with an open 4; a long thin needle with a red tip; the single orange lamp over the hub; two plain screens, white on black, mirrored under thick dark leather brows with a slatted vent below each; three knurled switches outside each screen. It must not be taken for `PorscheAnalog` or `BugattiTourbillon`: one dial, no jewels, no gears.

## Never

- A face lit evenly, or lit where no lamp reaches.
- A figure, rung or ring that glows from behind: the car floods a metal face because its maker did not want plastic dials [lit through the material](https://www.thedrive.com/news/37919/gma-t-50-how-gordon-murray-built-a-2173-pound-supercar-that-sits-three).
- A row of shift dots on the crown: tried on board v2, removed in v3.
- Animated or coloured panes. Only their values move.
- Hardware that reads as a black cut-out. The photo's housing is dark, but it runs from dark to light.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\t50_floodlit\references\` (01 the dial at night, 08 the driver's view by day, 09 the left brow and switches, 02 and 06 the hood); the crops measured here are in `references\crops\` |
| Board in force | `D:\FH6\dashes\t50_floodlit\boards\v5\`: `p42\` (the final board: every state at 4K and as a crop, with its checks), the materials in `look\materials_v4.png`, `MEASURED.md` (it corrects `PLAN.md`), `gen5.mjs`; its R0 in `D:\FH6\dashes\t50_floodlit\boards\v5_review_orch-reviewers\FINDINGS.md` |
| The five photo questions, answered 2026-12-22 13:07 UTC | `D:\FH6\dashes\t50_floodlit\boards\v5\q2\`, made by `gen5q.mjs` |
| Masters | `D:\FH6\dashes\t50_floodlit\masters\`: `hero_t50_housing`, `_face`, `_wall`, `_cap`, `_cap_compact`, `_cap_day` (the cap in the housing's light), `_block`, `_strobe`, `_tell_tale`, `_needle` (only `beauty_0`), and the suede in `comfyui\`. `hero_t50_plate_cockpit` and `hero_t50_gear_cap` are the old plate |
| Newest render | `D:\FH6\dashes\t50_floodlit\renders\2026-12-22_gate\T50Floodlit\` |
| Plate v4 beside the car, its numbers and states | `D:\FH6\dashes\t50_floodlit\look\stage4\`; the picks and why in `look\DECISIONS4.md` |
| Review tables, second opinions | `HANDOVER.md` on the branch |
| Recipe | `tools/asset-forge/src/recipes/t50_floodlit.rs` on the branch |

## Done means

The shared Done rule, and: the shadow and scale tests pass; a cold reader names the car or its rev counter; the face, lamps and panes can be named as materials at full frame.
