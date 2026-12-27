# Bugatti Tourbillon: measured on the photos

Every radius, angle and outline of the dash comes from reference 02 (the sharpest straight view of the real cluster), read at 5x, about 2 px either way. References 04, 07, 09 and 11 checked what 02 hides or shows small. Where the dash differs on purpose, the reason is in `RESEARCH.md` section 11.

**From photo to dash:** ours = (photo px - (792, 345)) x 1.0244, so the centre dial's radius of 205 px becomes R = 210. Reference 11: centre dial at (2365, 1426), 2.671 photo px to one of ours. Angles run clockwise from 12 o'clock.

## The three dials
| Dial | Centre on 02 | Ours from the centre dial | Radius on 02 | Ours |
|---|---|---|---|---|
| Centre | (792, 345) | (0, 0) | 205 | 210 |
| Left | (454, 486) | (-350, 140) | glass 136, rim to 147 | 140 |
| Right | (1139, 478) | (350, 140) | glass 133 | 135 |

## Centre dial, as shares of R
| Part | Share |
|---|---|
| Black number ring, outer scale | 0.77 to 1.00; ticks 0.705 to 0.762 |
| Open gap that shows the movement | 0.575 to 0.699 |
| Raised steel rev ring | 0.488 to 0.575; its figures stand at 0.522 |
| Its polished inner bezel, with the red and the white line | 0.4525 to 0.488; the lines at 0.468 |
| Red line | from just past 9 to the 10 on the car, from the live shift point on ours |
| Hub | 0.066 |
| Arms of the cross | 0.107 wide, at 45, 135, 225 and 315 degrees, on as screwed tabs to 0.705; screws at 0.62 |
| Rubies | 12 o'clock 0.279 and 0.644, 3 o'clock 0.343, 6 o'clock 0.266, 9 o'clock 0.339 |
| Window | flat top at 0.52, sides out to (0.56, 0.67), lower edge concentric at 0.86 |
| Speed hand, rev hand | tips at 0.84 and 0.60 |

## Movement
| Part | On the car |
|---|---|
| Wheels at 12 and 6 | 30 teeth against the hub wheels' 32, so each runs at 32/30 of its hand, the other way round |
| Long arms | pivots (-160, -50) and (155, -50) from the centre; 1 degree for 6.3 of the hand; teeth 2.3 degrees apart |
| Openings in the cross, levers, racks, cocks | outlines traced point by point: the constants in `mod g` of `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`; ours lie within 4 px of 02 |

## Side dials
- Left: three small dials of radius 55 (57 ours) at (391, 453), (513, 450) and (457, 556) on 02; six screws; three openings; 1/250 cut into the carrier. Their four hands end 47.7 px from the pivot in our scale (47.2 to 48.8) and are 4.0 to 4.2 px wide.
- Right: number ring 0.78 to 1.00 of its radius, gap 0.66 to 0.78, steel ring 0.48 to 0.66, a dark blue-grey cross inside; power figures at 0.903, torque figures at 0.612; both scales from -135 to +135 degrees.

## Light on 02 (linear luminance)
| Part | The car | Ours |
|---|---|---|
| Rev ring | 0.03 to 0.85; darkest at 30, 120, 210 and 300 degrees, a second bright sweep at 142 to 160 | the same places; at most 0.09 under a figure, about 0.20 on the hand's path, 0.45 at the foot |
| Small dials | 0.04 to 0.05, their ring 0.02 to 0.03 with a bright foot behind the name | the same |
| Cross | 0.29 | about 0.10, so the white hands stand 4.5:1 off it |
