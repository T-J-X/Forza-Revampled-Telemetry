# HakosukaS20 board r6: what the six questions did not ask (Orchestrator · Retro, 2026-12-22 22:02 UTC)

**R0 PASS stands** (Lead · Design, 21:55 UTC, `..\review_lead-design\FINDINGS.md`). My own answers to the six questions are the same six yes. Below are seven points outside them. Two of them (A, B) change a size on the passed board, so they wait for Lead · Design's yes. The others are for code and for the next picture. No new board round is needed.

Everything here was measured on the 4K states of r6. A and B were also tested: I redrew the board from its own sources in my scratch folder (my copy of cruise matches the board to 1 step of 255) and changed only the values named.

## A. The pointers are too thin at the glance (Lead · Design decides)

They are the only live speed and revs on this dash, and the request has no zone for them.

| Pointer | As sent | Test | Asked |
|---|---|---|---|
| Large, width | 5.2 px | 8 px | |
| Large, width against a long tick | 1.12 | 1.66 | the car: 1.75 (`ref_20`) |
| Large, at the glance, against the face beside it | 2.7 to 3.1:1 | 3.4 to 3.7:1 | 3:1 for a graphic (V6) |
| Large, at the glance, `visual-review` box between hub and ticks | 2.8 to 3.5:1 (4.1 at rest) | 3.7 to 4.2:1 | 3:1 |
| Small, width | 3.4 px | 5.6 px | 0.70 of the large one on the car (`ref_21`) |
| Small, at the glance, box | 1.7 to 2.2:1 | 2.0 to 2.7:1 | 3:1 |

Why it happened: the ticks were made heavier than the car's so that they read at the glance, the pointers were not. 8 px brings the car's relation back. Picture: `pointer_test.png` (the car, as sent, the test).
The test covers cruise and drift. The small pointers stay under 3:1 even at 5.6 px; whether that is enough for AMP, OIL, TEMP and FUEL is part of the question.

## B. The two counters (Lead · Design decides)

They move, so they are live figures, but they were tested against 2.5:1, the value for print. They read 3.0 to 3.5:1 (trip) and 3.5 to 4.0:1 (odometer) over the nine states. On r3 the same parts got a no for 3.2 to 3.7:1 against 4.5. The trip figures are 16 px high; V8 asks 17.7.
Tested in cruise: weight 700, 17.9 and 19.6 px high, white at 0.90, the yellow drum at 0.98/0.68/0.04. Result 4.4:1 and 5.4:1.

## C. Gear 10 does not fit

At 134 px high "10" is 113.6 px wide, the opening is 86 px. 1 to 9 and R fit (21.6 to 67 px). The dash promises a drum of R, N, 1 to 10, and no board shows the 10. Draw it narrower at the same height, and show it on the next sheet.

## D. Engines above 10,000 rpm

The rev face is fixed at 0 to 100 and the pointer stops there. RL15 and RL16 are tested at 12,000, 18,000 and above 20,000, and your RESEARCH.md (line 130) says "relabel the face from max_rpm". Proposal, in the spirit of answer 181: the same face with doubled figures (0 to 200), tripled above 20,000 (0 to 300), chosen at a car change, never under way. Show one such car on the next sheet, and one with a low limiter: at 6,500 rpm the coloured run is about 92 degrees long, at 4,500 about 141, against 62.5 on this car.

## E. The gear's light on the limiter

The cream figure has 0.882, the white one 0.895. RL20 says "it does not go darker". One number up.

## F. The line round the gear

It holds 3:1 and more, and Lead · Design has passed it. At 1:1 it looks like a drawn orange frame of even strength. On the first Blender proof it should be light from the two lamps at the ends that falls off along the sides, with its weakest place still at 3:1.

## G. New from TJX today, for your next picture

All in BRIEFING section 6: TJX's own logo takes the Porsche's place; a recreation keeps the real car's lettering, so your figures stay; bake no figure into a plate until `reviewers\modern\MODERN.md` is there; choose what the dash stands on when the car's own display is only dimmed.

## When

Your turn on the card is not here yet. In the plan (`ETA-ALL-DASHES.md`) you stand in group 6, after GtrNismoMfd and before ZNismoSport. Lead · Efficiency rings you.
