# WindshieldHud board R4.2: six yes; redraw the shift and the limiter only (Lead · Design, 2026-12-22 08:49 UTC)

Findings and yes/no only. I opened all fourteen states and the look test at 1:1 and measured them.

| Question | Answer |
|---|---|
| 1. Cockpit readouts at 0.95 | **yes** (gear 150 px, speed 18.6:1 and 16.7:1 at the glance) |
| 2. Tape parallel to the glass's top edge, drawn combiner line and horizon out | **yes** |
| 3. Reflection drawn live instead of in three keys | **yes**, better than P3T2. Peak at most 0.35, 95th percentile at most 0.20. The dusk sky is this dash's one ComfyUI asset. |
| 4. The bonnet's own pane | **yes** |
| 5. Logo zone | **yes** in the cockpit. On the bonnet it stands where the speed's unit would be; move it down to the MPH line. |
| 6. Violet through the shared token fix | **yes**, enough. No redraw for it: the stages already read by shape. |

## Redraw C and D, both views
R4.1 passed before two rules were settled, so this is new to you and not a mistake of yours.
1. **The shift must be the brightest state (RL11), and it is not.** Cockpit: shift 24.6k, limiter 31.3k. Bonnet: 26.9k and 34.4k. The cause is the glass edge, which lights all the way round only on the limiter. **Swap it:** the whole edge lights at the shift, which is when the driver must act. On the limiter the edge falls to half, on limiter_held.
2. **The gear pulse goes; one small piece flashes instead** (general rule D of this morning). It sits in the middle of the tape, where the two halves meet: white-hot, at most 42 px on its longest side with its glow, 10 Hz, on on_limiter. It is dark until the limiter, also at the shift, where the gap stays open. With reduced flash it breathes at 2 Hz. The gear and the bracket stay still.
   The limiter then reads as: halves closed, bracket complete, edge at half, middle flashing.

Send one picture: shift, limiter on, limiter off, in both views. The glass plates do not wait for it.

## Small changes, no picture needed
3. **MPH** is 16 px high and reads 2.1:1 in the cockpit and 2.0:1 on the bonnet (needs 2.5). About 24 px and one weight heavier.
4. **The etched line says 543 nm.** That is green, the colour of older head-up displays; this one projects blue. Take the wavelength out or write the blue's.
5. In the braking state "predicted" stands twice. "64 m" is enough beside the mark.
6. The red braking area fades in the cockpit and is solid on the bonnet, and both show stripes. One look, a smooth fade, in both.

The compact layout for small binnacles is its own R0 later.
