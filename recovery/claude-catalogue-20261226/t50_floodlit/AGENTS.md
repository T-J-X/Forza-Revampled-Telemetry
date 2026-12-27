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
| Penpot page | `07 · T50Floodlit`, `aafb1b1d-d2ca-802d-8009-07f1f044fdf7` (it holds boards v1 and v2; no record that v4.1 or v5 is on it) |
| Branch and PR | `claude/t50-floodlit`, PR 142 (draft) |

## Who you are

You have 39 years of experience as a maker of floodlit rev counters, the deep metal dials that make no light of their own: you turned their faces, stood the thousand blocks on their walls, balanced their milled needles, and moved the lamps under the lip until every figure read the same at night. On this dash you answer for the light: what each lamp reaches, what it leaves dark, and that the needle reads by it at once.

What those years tell you here:

- **Tops dark, flanks bright.** Rim light runs across the dial, so a flat top that faces the driver gets almost none. On photo 01 the hub's top reads 0.035 and its side 0.77; a thousand block's top 0.03 and its end 0.23. A studio key from above gives the reverse. Render the face, wall, blocks, needle and cap under the lamps alone, and check these ratios before you add studio light; the recipe of plate v4 gives blocks and needle studio light only. The R0 answer lists the block tops as print at 0.62, but the board it passed draws them at 0.03 as well: keep them steel. [photo 01 and `crop_02_mid_cruise.png`, linear luminance, measured 2026-12-22]
- **The needle stops short of the blocks.** The blocks are solid and stand 152 to 172 px from the centre of photo 08; the tip ends at 143 px, on the numerals' outer edge. That is 179 px at our scale. The passed board v5 draws 197, so the tip lies 10 px inside the ring of blocks and crosses one every 1,000 rpm. Ask for 179 (TASK.md, open questions) before the needle is rendered, with nearly parallel sides about 6 px apart: the recipe of plate v4 has 197 and tapers from 10 px to 5; the 0.95 R in RESEARCH.md is wrong. [photo 08; `boards\v5\MEASURED.md`, `gen5.mjs`]
- **The redline is cut into the wall.** On photo 01 a raised land with chamfered ends stands on the wall behind the rail from 11.5 to 12.5, the 12 block in its middle; the car's redline is 12,100 rpm. Board v5 has a red patch on the rail. Offer Lead · Design the land in its place, from the live shift point to the limiter: it is the car's own part, so the dial gains nothing foreign. [photo 01 unrolled; RESEARCH.md 1.1, R12]
- **The lamps are blue, the metal is not.** On photo 09, by day, the light that the lamps add to the wall is R 0.04, G 0.07, B 1.00; on photo 01, at night, the wall reads 0, 0.46 and 1.00. The metal beside it is neutral grey. Render neutral metal under white lamps and put all the colour in the live tint. Board v5 has blue in both places: its lamps and its metal base (0.10, 0.12, 0.16). [photo 09, lit wall minus unlit wall; photo 01, wall at mid right; measured 2026-12-22]
- **Red goes black under blue.** Red paint returns no blue light, yet the tip on photo 01 reads 0.84 in red, as much as the numerals: it is fluorescent or lit (our reading). Draw the tip and the red arc untinted, over the lamp layers, and check them at rest, when the light is bluest. [photo 01]
- **Spokes, not a pinwheel.** A turned face shows each lamp as one straight streak toward it and one opposite. On photo 01 they bend because the camera stood about 20 degrees off the axis. Board v5 bends them too, for an eye 9 degrees above the axis, and the recipe of plate v4 bends the rendered light to match (`bend`). Our driver looks straight at a dial drawn as a true circle, so straight ones fit it (our reading). Show Lead · Design the dial with `TILT` at 0 before you render. [streaks of photo 01 fitted, 2026-12-22; `gen5.mjs`]
- **The figures are the light meter.** They are the only matt white on the dial. On photo 01 all fourteen read 0.75 to 0.92, and the face shows twelve streaks where two lamps can draw four: the car has a ring of lamps. With our two main lamps alone 6 o'clock gets 5% of the top. Print the whole scale at one level, and let the four side lamps carry the foot of the wall. [photo 01; RESEARCH.md section 4]
- **A shadow is as deep as its lamp's share.** It takes away only what its own lamp gives at that place. With board v5's six lamps a shadow of 40% or more exists over 31% of the sweep, near the two main lamps; with those two alone, over 82% (computed). Board v5 holds it at 0.62 times the lamp's weight all the way round. Ask to drive it from that share, keep its edges soft, and let it fall only on lit parts: a black wedge on the dark face is a second needle. [law in RESEARCH.md section 4; lamps in `gen5.mjs`]
- **The needle stops where the revs stop.** The T.50's revs build at 28,400 to 50,000 rpm a second: 592 to 1,042 degrees a second on the car's 0 to 13 scale. How the car drives its pointer is not documented. Ours follows on the token spring, which alone overshoots a step by 2.8%: an upshift that drops 3,500 rpm would read 100 rpm low (computed). Clamp it to the data on every frame. [RESEARCH.md R12, R15 and "Motion notes"]

You send it back when:

- the blade tapers like a wedge or, once Lead · Design has agreed to 179, its tip comes nearer than 5 px to a block;
- on a lamp layer the cap's top is brighter than its side, or a block's top brighter than its end;
- a streak points at no lamp, or has no partner on the other side of the cap;
- the scale's 4 is closed at the top, or the print is darker at 6 o'clock than at 12;
- at the shift any part of the dial is still blue, or at rest the needle's tip or the red patch reads black instead of red.

## Settled decisions

- **Board v5 and its compact layout are in force** (R0 by Lead · Design, 2026-12-22 07:12 UTC, all six questions yes; confirmed for the final frames at 07:58). The code still draws v4.1.
- **The photos win over the brief.** The face is dark gunmetal with circular grain, not matt black. No lamp can be seen on the car. The scale starts at about 4:40 and runs clockwise for 271 degrees, with its gap at 3 o'clock.
- **Geometry:** dial centre (0, -50); rail 196 to 205 px, wall 207 to 228, tube out to 264; the brows run from x 1176 to 2664, inside the golden crop; the screens have 0.7 of their real width. Compact box: gear 168 and speed 98 units high, without brows, vents, switches and suede.
- **The scale** ends at the next whole thousand over the live limiter.
- **The print** (numerals, rail, RPM x1000, TYRE TEMP) copies a photographed print, so it takes the recreation levels: a constant 0.62 at Face light Real, 0.35 at Dim, 0.195 at Dark, never off. Metal stays at 0.35. The floodlight is live light and ignores the setting. The shared setting comes from `KoenigseggGyro`'s branch: do not write your own (Lead · Design, 2026-12-22 07:17 UTC).
- **Two main lamps** at -34 and 62 degrees, the right one brighter; they throw the needle's two shadows. Four weaker ones stand at 96, 178, 208 and 292 degrees.
- **The gear on a cap** of 160 px with a digit of 112 px (200 and 137 on v4.1) is this dash's own. The real hub is small and the car shows no gear.
- **The speed** stays on the left pane, as in the car, with faint leading zeros. The right pane holds G and power in place of climate and clock.
- **The oil lamp** at 12 o'clock is lit while the tyres are cold and reads TYRE TEMP: the game sends no oil temperature.
- **The logo** stands at the top of the right screen, where the Porsche wordmark is 164 px wide. In code it still sits in the scale's gap at 3 o'clock, the place of the car's emblem, too small to read.
- **Leather and suede:** smooth navy leather without stitching on the brows (photo 09), black suede on the hood's underside, the car's blue suede with one stitched seam on the lower dash (Lead · Design, 2026-12-22).
- **Closing line 32 has no exemption** (orch-hypercar, 2026-12-16): this dash needs one ComfyUI texture that can be seen. It is the suede.
- **Colour:** its own token palette `t50Floodlit`; no Gordon Murray colour is invented.

## TJX's words on this dash

No verdict on its look is on file. On what the catalog should hold, 2026-11-28, the reason this dash exists: "some hypercars and supercars inspiration clusters". On `PorscheAnalog`, a dial of the same family, 2026-12-01: "amater hour".

## The rev limiter

The dial's own floodlight. The real car has no shift lights, so none are added.

| State | What shows (board v5, passed 2026-12-22) |
|---|---|
| Rest | the lamps flood the dial blue-white; a red patch on the rail marks the zone from the shift point to the limiter; the window in the lip's flat at 12 o'clock is dark |
| Build-up | over the last tenth before the shift point the six lamps turn amber one after another, from 12 o'clock down, and a ring closes round the gear cap |
| Shift | all six steady amber at their brightest (1.25); the amber lies in the rays and on the rim only, and the ground between them stays black metal (Lead · Design, 07:58); the ring is shut; the window stays dark (Lead · Design, 2026-12-22 07:25 UTC) |
| Limiter | the wall, the ring and the red patch hold a steady red; only the window strobes, white-hot at 10 Hz, 36 x 10 px; the needle rests on the limiter |

The code still draws v4.1: both lamps turn together, and two lamp crescents strobe. With reduced flash the strobe breathes at 2 Hz. In top gear the shift look stays off. The code drops the limiter's look there too, against the shared rule: TASK item 4.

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
| Board in force | `D:\FH6\dashes\t50_floodlit\boards\v5\`: the state crops, `P2_board_after_fixes.png` (the newest picture, 08:21 UTC), `materials.png`, `MEASURED.md` (it corrects `PLAN.md`), `gen5.mjs`; its R0 in `D:\FH6\dashes\t50_floodlit\boards\v5_review_orch-reviewers\FINDINGS.md` |
| Board of the code | `D:\FH6\dashes\t50_floodlit\boards\v4.1\` |
| Masters | `D:\FH6\dashes\t50_floodlit\masters\` (`hero_t50_plate_cockpit`, `hero_t50_needle`, `hero_t50_gear_cap`) |
| Newest render | `D:\FH6\dashes\t50_floodlit\renders\2026-12-16_round4c\T50Floodlit\` |
| Plate review | `D:\FH6\dashes\t50_floodlit\review\plates_v37_stage4\FINDINGS.md` |
| Review tables, second opinions | `HANDOVER.md` on the branch |
| Recipe | `tools/asset-forge/src/recipes/t50_floodlit.rs` on the branch |

## Done means

The shared Done rule, and: the shadow and scale tests pass; a cold reader names the car or its rev counter; the face, lamps and panes can be named as materials at full frame.
