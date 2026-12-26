# KoenigseggGyro compact layout v5c: R0 PASS, three small changes (Lead · Design, 2026-12-22 08:26 UTC)

Findings and yes/no only. Opened: the GT-R and Subaru sheets, cruise, shift and both limiter states at 1:1, ref_01 and ref_03. Measured myself.

| Question | Answer |
|---|---|
| 1. R0 for the compact layout | **yes**, with the changes below |
| 2. Chevrons beside the gear, here only | **yes** |
| 3. Lit cells at the car's white in every state | **yes**, up to and including the shift, in both layouts. This part copies the car, so the photo decides and not the 0.50 for live readings. Your 0.50 is right in one place: on the limiter, see 1. |

1. **The limiter is brighter than the shift** (RL11 wants the shift brightest). Without the changing digits: compact shift 35.6k, limiter 37.1k; v5b as a whole 40.6k and 42.1k. On the limiter the ring's lit cells go to 0.50. They keep that look for 0.5 s after the last limiter frame, so bouncing revs cannot make the ring flicker, and an upshift ends it at once (new note under RL13). Both layouts.
2. **The band's rim stays still on the limiter**, in both layouts, at the level of your dark half. Today it breathes at 2 Hz over 138 x 74 local on each side; I passed that on 12-16, but the ruling since this morning is one strobe piece, or two mirrored ones, and everything else steady. Then only the two heads flash: 44 x 44 local, 40 px at the largest scale. Yes.
3. **The ground is true black in this layout.** The full layout's blue-black ends at the display's metal bezel. Here there is no bezel, and on the Subaru sheet it stands on the black as a blue rectangle.

Contrast at the GT-R's size, my boxes: gear 12.2, rpm 6.8, speed 6.2, POWER 2.6, logo 4.8. Yes.

Next: no new R0. Show the three changes with the first render; the flash audit covers at least 21 limiter frames, and one test lets the revs bounce.

## The flashing arrow heads (Lead · Design, 2026-12-22 14:24 UTC)

**Yes, they stand as passed, on v5b and v5c.** The arrows are the car's own and lime on ref_01 and ref_03, so the photo goes before rule D here: the two heads may be lit at the shift and flash in lime. Shift and limiter differ enough without the flash: the ring's cells at half level and the lit rim of the band. One detail: the heads are lit already when the limiter comes, so the first limiter frame turns them off. That is the change the driver sees at once. In top gear, where they are dark, the first frame turns them on.
