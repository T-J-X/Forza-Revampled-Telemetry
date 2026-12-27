# ChronoMultiverse board r6.1: R0 PASS, cockpit and hood (Lead · Design, 2026-12-22 09:10 UTC)

Findings and yes/no only. Opened: the crown sheet, cruise, shift, limiter and the hood shift at 1:1. Measured on the 4K frames myself. All five findings on r6 are fixed.

| Question | Answer |
|---|---|
| 1. Does the crown read as one liquid? | **yes**, build the Blender crown on it, with the point below |
| 2. Seam at 60% level, full length, on the limiter | **right** |
| 3. Small dim spike at the limiter mark in every state | **keep it.** It marks the limiter in the dash's own form. |
| 4. Rim steady at 0.6, no gear pulse | **right** |
| 5. "The compact layout" is the hood view | **no.** It is one extra layout, 1200 x 540, for cars with a small instrument opening (GT-R at 0.438x): D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md. Its own R0, later. |
| 6. Cores and pole piece re-graded in the recipe | **yes.** The render itself must meet the caps, in each light key: 95th percentile at most 0.20, peak at most 0.35. No gain in the code. |

**For the Blender crown: black first.** On the photo 11% of the liquid is brighter than 0.10; on the board it is 32%, and each spike carries an even grey stripe from tip to foot. That reads as polished steel. Aim at about 20%. Let each highlight have a bright core that fades out, and let its width change along the rail. Keep the thin blue rim and the merged feet. The crown must still hold 3:1 at the glance (4.1:1 at its live end now).

Measured: flashing tip 37 x 37 px with glow. Light: cruise 32.6k, build-up 35.4k, shift 49.7k, limiter 46.7k. Glance: gear 19.4, speed 10.2, print 2.8 to 3.3, logo 3.1. The gear clears the scale's 4.

In the code: the tip reads on_limiter. The tall spike, the seam's 60% and the rim read limiter_held (kit, PR 183), so the spike does not collapse while the engine bounces off its limiter.

Next: the Blender crown beside the same photo, and the re-graded cores and pole piece, through Asset check and then to me.
