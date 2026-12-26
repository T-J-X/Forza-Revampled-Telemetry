# Geodesic Well, board R2.2 (2026-12-22)

Built on R2.1 (R0 PASS). To redraw: `node sources/gen_r22.js OUT sources/porsche.svg`, then `visual-review render-svg`.
Frames: cockpit `R22_C_*`, hood `R22_H_*`, compact binnacle box `R22_K_*` (1200 x 540). Sheets: `P2_R22_cockpit.png`, `P2_R22_hood.png`, `P2_R22_compact.png`.

## What changed since R2.1, and why

1. **Shift and limiter colours.** The violet shift broke the rev-limiter spec twice: it was 30 degrees of hue from the blue (S5 asks for 60 in this family), and the shift rim read darker (0.200) than the limiter rim (0.417), where RL11 wants the shift brightest. The violet gear also read 5.6:1, under its 7:1.
   - The palette is now the tokens' own: `adasHud` primary `#3B82F6` through `primary_text` (`#539BFF`), accent `#38BDF8`, shift through `with_distinct_shift()`, which gives white.
   - Shift: the rim closes white-hot, the whole cup lights, and the gear gets a steady halo.
   - Limiter: the cup turns red and stays steady ("redshift"); only the jewel strobes, white. Before the limiter, red shows only as the printed red zone.
   - In code the dash keeps this palette for the Factory and Family colour modes, as AmgMbuxSuperscreen does, and follows Custom and Random. A brand's red as the resting colour would break RL18: 14 of the 37 brand palettes have a red primary, Porsche's among them.
2. **The road ahead is drawn.** The brief asks for the predicted path; R2.1 had left it out. It is a ribbon on the sheet, 1.5 s ahead, bent by yaw rate over speed, with 1.1 s of trail behind the ball.
3. **The tear is made of the sheet's own threads:** cut, frayed and glowing at the ends, no longer a drawn rope. It runs toward the driver, clear of the lap time.
4. **The rim is a machined channel** with two steel lips and a light pipe in it, and it lights the threads next to it.
5. **The sheet's scale grows smoothly with speed** (one cell = (v + 8) / 10 metres), so lines never pass faster than 10 a second and the cell never jumps a size.
6. **A compact layout** for the binnacle box: gear cap 168, speed cap 88, unit cap 50, no boost or lap, lattice cells half as big again.
7. **Hood:** the scene sits 16 px lower, so the gear no longer touches the envelope's top edge. In every layout the gear's halo fades out before the top edge.

## Measured on these frames (`visual-review`, `selfcheck/glance_final.txt`)

| Check, all states | Cockpit | Hood | Compact |
|---|---|---|---|
| Gear (7:1) | 19.3 to 20.7 | 19.1 to 20.3 | 19.2 to 20.7 |
| Speed (4.5:1) | 8.1 to 10.6 | 8.6 to 12.2 | 13.3 to 14.1 |
| Boost, lap (4.5:1) | 8.3 to 9.4 | 8.4 to 9.3 | not shown |
| LAP label, MPH (2.5:1) | 2.9 to 3.3 | 2.7 to 3.1 | 3.5 (MPH only) |
| Rim: cruise, build-up, shift, limiter (4.5:1) | 5.1, 4.9, 9.5, 9.5 | 4.7, 4.6, 5.7, 6.7 | 5.2, 5.0, 7.4, 7.6 |
| Rim's bright level: build-up, shift, limiter | .212, .497, .462 | .221, .498, .474 | .220, .439, .417 |
| Strobe's changed box at dE 12 (at most 42 px) | 37 x 25 | 33 x 21 | 38 x 28 |

- Static parts over nine states: nothing printed is over 0.20. The areas `static` lists are lap, boost and speed digits that happened to match.
- Flash audit on 30 cockpit limiter frames, 3 on and 3 off, on the previous drawing of the same jewel: only the jewel flashes, 756 px against a limit of 21,526.
- Without colour (`selfcheck/cvd_states.png`, previous drawing, same colours): build-up, shift and limiter differ by area and brightness, and the limiter by its strobe.

## The compact layout in two cockpits (added 07:43 UTC)

`P2_R22_compact_on_cars.png`: the layout redrawn (not shrunk) at each car's scale, at 1:1 over a real game frame: the GT-R at 0.438x, the tightest car, and the Subaru Legacy at 0.674x. The plate round it is a plain dark stand-in; the housing is Orchestrator · Scrim's.

| At the GT-R's size, five states | Contrast | Needs |
|---|---|---|
| Gear | 15.4 to 17.3 | 7 |
| Speed | 6.4 to 8.8 | 4.5 |
| MPH | 2.7 to 3.5 | 2.5 |

MPH was 2.2 to 2.3 there with its 42 px cap, so in the compact layout it is now 50 px at 0.49 (static p95 0.198, limit 0.20).

## Not done yet

- The Penpot import, a blind read.
