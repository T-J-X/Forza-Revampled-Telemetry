# Measured off the photos for board v5 (2026-12-22)

Method: `visual-review crop` at 3x and 5x and `unwrap`; numbers are photo px divided by the pod's outer radius.
ref_08 (driver's view, 2755 px wide): pod centre (1372, 733), pod outer radius 211. Our pod radius is 264, so x 1.25.

| Part | Photo px | Ours (x 1.25) |
|---|---|---|
| Pod outer radius | 211 | 264 |
| Lip inner edge / wall outer radius | 181 | 226 |
| Face radius (foot of the wall) | 165 | 206 |
| Rail, outer / inner printed ring | 164 / 157 | 205 / 196 |
| Raised thousand block, inner to outer radius, width | 152 to 172, 7.3 | 190 to 215, 9 |
| Numeral centre radius / cap height | 134 to 136 / 14 | 168 to 170 / 17.5 (we use 25: glance, departure) |
| Hub radius | 15 | 19 (we use 80 with the gear on it: departure) |
| Oil lens above centre / radius | 50 / 6 | 63 / 7.5 (ours sits outside the gear cap) |
| Badge centre, size | 107 right, 36 x 50 | 134, 45 x 62 |
| Brow crest above centre, at the pod | 185 | 231 (ours was 33: the biggest silhouette gap) |
| Vent opening above centre, top / bottom | 123 / 53 | 154 / 66 |
| Satin bar | 48 to 28 above | 60 to 35 above |
| Screen top | 28 above | 35 above |
| Vane positions from the centre | 255, 336, 420 | 319, 420, 525 |
| Strut, from the pod to the foot | (147, 167) to (217, 257) | (184, 209) to (271, 321), width about 30 |

Scale pattern (ref_08): two thin printed rings; rungs every 100 rpm from 0 to 2 and from 11 to 13.3 only; between, one tick at each half thousand that crosses the inner ring inwards. The thousand marks are raised bars, standing from the wall across the rail.
Lip (ref_08): fine teeth on the outer edge, seen on the top arc only, and one small flat at 12 o'clock.
Wall at night (ref_01, 5x): the brightest large area of the dial, pale at the lip, saturated at the face, wide on the right and at the foot; two hair-thin bright lines at the glass edge.

Streaks (ref_01 unrolled, 0 deg = 3 o'clock, clockwise): 12 clear streaks at the rim at about 25, 56, 88, 115, 140, 192, 217, 225, 244, 275, 310, 350 deg. From rim to hub each one bends by 3 to 15 deg, never 90.
Reading: the face is turned (circular grain), not radially brushed. A lamp on the rim then lights one straight streak towards itself and one opposite, bent slightly by the eye standing off the axis. So about 6 lamps in opposite pairs explain 12 streaks. This is our reading; no source gives the number (RESEARCH R3).
This corrects PLAN.md, which said radial brushing and about 7 lamps.

## The light on the dial's face (ref_01, measured 2026-12-22 with look/refscan.mjs and look/refstreak.mjs)

- Streaks at r 128 (degrees clockwise from 12: peak luminance / full width at half height): 3: .13 / 3.5, 42: .13 / 3, 56: .02, 81: .23 (read at the rim, the emblem covers it further in), 117: .34 / 3.5, 149: .16 / 3, 167: .08 / 2, 178: .11 / 2.5, 207: .07 / 3, 233: .04 / 2.5, 279: .07 / 2, 303: .11 / 2.5, 312: .04, 330: .21 / 3.
- Along a streak the brightness hardly changes (117 degrees: .32 at r 95, .34 at r 140, .24 at r 198) and the width grows with the radius (4.6 to 11 px): one angle, about 3 degrees. So the light acts as if it came from far away, not from a lamp at the rim.
- The face between the streaks: .005 to .012 (median of the whole face .015), colour about (0, .014, .050). Streak colour about (0, .40, .70).
- The wall is an even glow all round, deep blue at the face and paler toward the lip, with one long soft sheen; two hair lines of light at the glass edge with black between them. No hot spots.

## Read again on 2026-12-22 at 4x and 6x

| Part | Photo | Ours |
|---|---|---|
| Needle, ref_08 | parallel blade, ends at photo r 143 | 5.0 to 5.9 px wide, ends at r 179; the blocks start at r 190 |
| Raised land behind the rail, ref_01 | 11,500 to 12,500 rpm, chamfered ends, the wall's own metal | on the board's proposal: from the live shift point to the limiter, red |
| The 4, ref_01 | open at the top | drawn as its own shape, in the box of Michroma's 4 |
| Streaks, ref_01 | straight, each through the dial's centre | the 3 to 15 degree bend noted above was the photo's perspective |
| Left switch caps, ref_08 | centres at photo x 217, 86, 131 and y 207, 339, 517, radius 46 | times 1.25 |
| Switch carrier, ref_09 | bright bead-blasted aluminium, rounded like a wave | satin aluminium behind a black plate; the plate must stay the smaller part |
