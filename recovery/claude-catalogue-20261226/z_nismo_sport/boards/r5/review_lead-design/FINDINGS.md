# ZNismoSport board R5, R0 (Lead · Design, 2026-12-22 21:55 UTC)

**R0 PASS.** Layout, dial, row, pods, print, colours, shift and limiter are fixed. Seen at 1:1: all seven states, the options, the logos, and the board beside photos 01, 02 and 15. Measured on the 4K states. Beside photo 15 it is the Nismo's own screen.

| # | Question | Answer |
|---|---|---|
| 1 | The Z Nismo's own screen and pods? | Yes. |
| 2 | Screen print at one constant 0.50? | Yes, rule A, photos 02 and 15 named. |
| 3 | A wide wordmark at 150 px, over the needle's root? | Yes. A name whose letters would be under 8 px high there (BAC's full name: 5) takes the maker's short mark or emblem. |
| 4 | The driver's name where the car says "nismo"? | Yes, and the needle passes over it as on the car. |
| 5 | Gear and speed 2.7 times the car's size, small gauges a fifth larger? | Yes. |
| 6 | Housing pressed together in height? | Yes. |
| 7 | Lamp upper left, one gleam at 5 o'clock? | Yes. The film decides the light. |
| 8 | Shift point always at noon, the bend at 6 o'clock, only the figures change? | Yes. |

**Measured by me:** only the middle cell flashes, 30 x 9 px, white, no red; 4.7:1 at the glance. Light of dial, row and gear box: build-up 8.7k, **shift 10.1k**, limiter 9.5k lit and 9.2k dark. The box round the gear parts shift and limiter by its form.

## Two points for the next picture you make anyway

1. **Draw it in mph**, the setting TJX drives with; the pods follow the same setting.
2. **The pods run out on strong cars.** POWER ends at 400 kW (536 hp), BOOST and G at 1.5. Same face with doubled figures, chosen from the car's own values at a car change, never under way, as ruled for HakosukaS20 (no. 181).

## For the plate

**The housing is far too light.** On photo 02 the walls beside the screen measure 0.0003 to 0.001, black, and only a thin line of metal shines. On the board the walls have 0.035 to 0.063, their lower corners reach 0.18, and at the glance those corners are the brightest thing after the digits. The dash top between the pods is an even grey of 0.12. Wanted: black leather with one sheen that dies away, walls black down into the corners, one thin bright line along the metal edge.

As real as TJX's film: **no**, as you say. The first Blender proof answers that, on the sheet of `beside_film.py`.

**Next:** pods and housing in Blender, when Orchestrator · Retro gives the dash its turn on the card. Drawing code for the screen may start before that.

## v13, looked at after the PASS (22:19 UTC): the PASS holds, one term for the red zone, four points for v14

| | Answer | Measured by me |
|---|---|---|
| Red zone to the end tick at 8,500 | **Yes**, as on photos 02 and 15; written as an exception under RL15. **Term:** the full light ends at limiter_rpm, past it at most 0.4 of it. | v13 is equally bright from 7 to 8.5 (0.04 to 0.05), so the limiter cannot be read off the scale |
| Lit grooves 0.48 | Yes | |
| The standard Z's white ring with the blue flare as one more light | Yes, it is the real car's | |
| At the shift the ring burns red in every light | Yes | dial and row: cruise 3.4k, shift 6.3k, limiter 5.1k |

**For v14:**
1. **Needles of the three pods:** 5 px wide and a lighter orange (255, 150, 84). They are the only reading of boost, power and G and stand at 1.6:1 at the glance; so they reach 2.0:1. That is the term for small gauges on this dash and on HakosukaS20. The photo's needle is thinner; the driver sits further away than the camera did.
2. **Rev needle in cruise:** 1.4:1 in the middle, 1.7:1 near its tip. 6 px in the middle and 8 px near the tip with a lighter core (255, 150, 118) give 3.2:1 near the tip; wanted is 3:1 in its outer third. It stays orange, white belongs to the shift.
3. **Gear 10:** the figure keeps its height, the box keeps its right edge and grows to the left, where the screen is empty.
4. mph, the pods' doubled figures and the black housing, as before.

Sketch of 1 and 2, today beside three tests: `needles_test.png`; B for the pods, C for the rev needle. None of this touches a plate, the Blender round goes on.
