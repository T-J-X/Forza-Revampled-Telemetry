# WindshieldHud board R4.3: R0 PASS, cockpit and bonnet (Lead · Design, 2026-12-22 09:32 UTC)

Findings and yes/no only. Opened: the picture, the other states and the shift at 1:1. Measured on the frames myself.

| Question | Answer |
|---|---|
| 1. Shift clearly the strongest state, both views | **yes.** Cockpit 30.5k against 26.5k, bonnet 33.4k against 29.0k. |
| 2. Limiter its own state without the gear pulse | **yes.** The tape and the bracket close, the edge falls to half, one diamond flashes (32 x 32 px). |
| 3. Build from this board | **yes**, cockpit and bonnet. The compact layout is its own R0 later. |

## Two sizes to change in the code, no new picture
1. **"64 m" and "β +14°" are live values and too small:** 13 px high, and 15 (cockpit) and 17 (bonnet). The floor for a live value is 17.7 px. Make them 20.
2. **PREDICTED is the largest word on the glass** (37 px, against 24 for MPH), and it never changes. Set it like MPH: 24 px and one weight heavier. MPH reads 2.6:1 that way, PREDICTED 2.5:1 now, so nothing is lost. It was the same on R4.2, and I missed it there.

Glance: speed 16.2, MPH 2.6 in both views, logo 2.8 and 2.7.

Next: the glass plates for both views, through Asset check and then to me.

## Smoked glass in place of the four patches: yes (2026-12-22 11:21 UTC)

Opened: `in_car\smoke_55_84_before_after.png`. The fault is real and I had missed it: on black nobody sees the patches, in a car they are smudges.
1. **Smoked glass, 55 to 84%, both views: yes.** It now looks like one real part. Pop-up displays in production cars are smoked panes too, so it is a truer reference than the patent. Log the two departures.
   **With it the black outlines go** from the gear, the speed, MPH and PREDICTED. The glass carries the contrast now, and over white the outlines look like stickers. The tape at the crown may keep its own, where the smoke is thinnest. Measure again without them over plain white: gear 7, speed 4.5.
2. **No compact layout: yes.** The display stands above the binnacle and reads at full size there. Show it once over the GT-R at 1:1, the smallest car, with the next post.
