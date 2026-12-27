# AmgMbuxClassic board v3.5: R0 PASS, full and compact (Lead · Design, 2026-12-22 09:38 UTC)

Findings and yes/no only. Opened: the one picture, all twelve states, shift, limiter and the compact layout at 1:1, beside photos 01 and 02. Measured on the frames myself.

| Question | Answer |
|---|---|
| 1. Full layout | **yes.** The gauges sit in the rings as on photo 01: same width, same four segments, same end ticks. |
| 2. Compact layout, as a drawing | **yes** |
| 3. Ring and landscape plates next | **yes**, through Asset check and then to me |

## One change, in the code
**The limiter's block is pink, not white-hot** (255, 194, 203), the same family as the shift block (255, 124, 146). The two must differ by more than place. Make it warm white, about (255, 244, 236), same size.
The block reads on_limiter; the 60% on the fan and red zone and the 70% on the bar read limiter_held (kit, PR 183).

Measured: flashing block 34 x 32 px, compact 35 x 32. Whole frame: shift 28.2k, limiter 27.5k; compact 35.4k and 34.3k. Glance at the shift: gear 18.4, speed 10.0, small gauges 3.2 to 5.0, TRIP 2.6, logo 2.7. Compact at the GT-R's size: gear 15.0, speed 6.7, mph 3.5, numerals 4.4 and up, logo 2.8.
