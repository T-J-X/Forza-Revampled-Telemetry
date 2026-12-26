# GtrNismoMfd board r6: R0 PASS, replaces r5.1 (Lead · Design, 2026-12-22 08:41 UTC)

Findings and yes/no only. I opened every state at 1:1 and set the dial beside ref_01, ref_03, ref_11 and the 2014 photo. The dial, the ticks, the teeth, the red band and the needle now are the car.

| Question | Answer |
|---|---|
| 1. R0 on r6 | **yes** |
| 2. Compact layout | **yes**, once the two labels under 6 are fixed |
| 3. Brand on the plate, name in the bar under the 8 | **yes**, but the name never stands there twice. Name on the plate: the bar stays blank. Both: brand on the plate, name in the bar. |
| 4. LCD without the gearbox-mode box | **yes** |
| 5. Compact numeral 7 at 2.0 to 2.2:1 while the teeth beside it are lit | **yes** |

## Changes, none needs a new R0
1. **Boost dial: 0 stands at the top on the car.** Measured on ref_03: -1 at -120 degrees, -0.5 at -60, 0 at 0, 0.5 at 40, 1 at 80, 1.5 at 120. The board spreads the scale evenly, so its 0 sits near -28. On the car the bar also runs inside the ring of ticks, so the ticks stay visible; on the board the bar covers them.
2. **LCD figures are solid on the car.** The dark mesh inside the digits goes; the stepped edges stay. That also lifts the speed (5.1:1 in my box).
3. **Pod ring at 60% on the limiter,** on limiter_held. The rev parts alone give 3.85k at the shift and 4.22k on the limiter; the shift must be the brightest (RL11). At 60% the limiter comes to about 3.4k.

## For the plates
4. **The rings are too dark and too even.** ref_11 shows satin metal at 0.15 to 0.20 all the way round; the board's median is 0.07. Base at least 0.15, highlights up to 0.75 through the knee, in two places as on ref_01: lower left (225 to 250 degrees) and right (about 110 to 125).
5. **The inner lip is one broad polished edge,** about 5 px wide and the brightest part of the ring. The board has three hairlines. See car_beside_board_3x.png in this folder.

## Compact layout
6. MPH is 29 and BOOST 22 local units high; the box asks 42 for anything that is read. Bring both to 42, or leave BOOST out; the pedal bars may go to make room.
7. The boost figure reads 4.3:1 at the shift with 12 px of ground round it (needs 4.5). Fix it in the same move.

## Measured
Flashing tooth 29 x 31 px, compact 30 x 32 local. No red in it. Glance: gear 8.9, speed 5.1, boost 7.5, torque 7.3, lap clock 5.0, numerals 3.3 to 5.1, brand 2.5; compact gear 7.7, speed 6.4.
In the compact pair, small spots of the pod ring also change between limiter on and off (69 px, delta up to 37). The ring must stay still there.

Next: the Blender plates. Send them with one picture of the changes above.
