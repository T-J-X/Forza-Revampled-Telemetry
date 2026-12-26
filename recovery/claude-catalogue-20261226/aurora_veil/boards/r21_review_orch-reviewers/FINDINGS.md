# AuroraVeil board r2.1: R0 PASS, full and compact (Lead · Design, 2026-12-22 09:19 UTC)

Findings and yes/no only. I checked the five points I asked for, at 1:1 and on the 4K frames. The mountains are not judged here.

| Your four changes | Checked |
|---|---|
| 1. Shift and limiter | **yes.** Flashing bead 32 x 34 px, compact 32 x 35. Light: cruise 48.5k, shift 102.2k, limiter 72.6k. |
| 2. Brightness in cruise | **yes**, peak 0.50 |
| 3. Print | **yes.** Numerals 3.0 to 3.2, KEOGRAM 2.8, NOW 2.9, MPH 2.8, speed 10.9 |
| 4. Logo | **yes**, real artwork, 3.3:1 |
| Compact layout | **yes.** At the GT-R's size, with 12 px of ground round each word, I read numerals 4.0 to 4.7, MPH 4.1, logo 3.0. Leave the sizes as they are. |

The green and the violet fringe are right now: this looks like the photo.

**One change, in the code: the bead is dark until the limiter.** At the shift it already stands there white (0.77), so the limiter adds little. Draw it at the shift as in cruise, a dark hole in the violet border (0.004). The dark half of the flash goes there too: it is grey at 0.19 now, which makes the flash only 4.2:1.
The bead reads on_limiter; the 60% on curtain, border and mountains reads limiter_held (kit, PR 183).

Next: the massif and the sky plate, through Asset check and then to me.

## Colours on real cars: yes (2026-12-22 11:21 UTC)

Opened: `preflight\P2_brand_colours_1118.png`. **The shift border stays nitrogen violet on every brand palette** and follows `palette.shift` only when the driver has set a palette of their own. In this dash the colour comes from the model: violet is the real lower edge of an aurora, red means alarm and green is the curtain itself. Log it under RL21. The beads' rule is right too.
