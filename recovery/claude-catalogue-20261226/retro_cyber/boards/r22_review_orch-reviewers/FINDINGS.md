# RetroCyber board R2.2: R0 PASS, replaces R2.1 (Lead · Design, 2026-12-22 07:58 UTC)

Findings and yes/no only. Opened: the real-against-board sheet, the states sheet, both reference photos, the shift and the bright-frame picture at 1:1. Measured myself. Good that you caught the colours before the code.

| Question | Answer |
|---|---|
| 1. Colours and proportions replace R2.1's | **yes.** Beside the bench photo the blue-green bars in lime frames are the real meter. |
| 2. The shift state | **yes** |
| 3. Frames under the 0.20 cap | **no: take the bright ones**, 0.50. This is a recreation, and a part that copies a photo may be as bright as the photo (rule A of the 83 rulings), one constant level, with the Face light setting: Dark takes them to 0.195. In the night photo the lime frames are the brightest thing on the dash, and on your last row the right-hand picture looks like a lit tube, the left one like a printed picture of one. |
| 4. On to the render and stage 4 | **yes** |

The print stays at 0.195: in the night photo it is dim too.

| Check | Result |
|---|---|
| Strobe box | cockpit 17 x 38, hood 23 x 34 px, one piece |
| RL11, light sum | cruise 30.5k, build-up 44.9k, shift 47.3k, limiter 31.9k; hood 41.2k and 25.6k |
| RL4, RL12 | yes: bright bars and red marks at the shift, dim bars and one white segment on the limiter |

With frames at 0.50 the tach's frame must still step up at the shift: take it to 0.80. In code the bars keep their limiter look for 0.5 s after the last limiter frame; an upshift ends it at once (note under RL13).
