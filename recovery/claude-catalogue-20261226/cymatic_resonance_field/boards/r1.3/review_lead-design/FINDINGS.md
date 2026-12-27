# CymaticResonanceField, board r1.3 (R0): Lead · Design, 2026-12-22 23:08 UTC

**R0: PASS for layout, light, colour, limiter and motion, cockpit and hood.** The plate, lip and nut are stand-ins and are not judged here: they come beside TJX's film after Asset check. No new board; the changes below go into the code and the next picture.

| Checked on your exports | Result |
|---|---|
| RL11, light of the whole picture | shift 28.8 thousand, build-up 26.3, limiter 26.4: the shift leads |
| RL13, flash box | 29 x 18 px cockpit, 29 x 15 px hood, only the white marker |
| RL20, sign at the gear | marker 8.1:1, ring under the gear 3.1:1 with the marker dark, shift 4.2:1 |
| Glance | gear 19.4, speed 11.4, MPH 2.8, numerals 3.1 to 3.5 (cruise): yes. Sand bars left and right 2.0, limiter's sand 1.8 to 1.9: **no** |
| Rule G | Porsche and McLaren in pale blue: yes. Ring on the limiter 34.8 degrees: yes. Sand on the limiter 31.7 at the glance: at the very edge, and it looks salmon |

## Your five calls

1. **Dark face: yes.** The lip round the plate carries the light instead: brightest at the upper left, at least five times its lower right.
2. **Throw of 34 px: yes.** No grain rises over the ring's upper edge towards the gear; keep it that way at every rev figure.
3. **Neither: make the sand lighter, 1.9 times, and leave its width to the physics.** The figure tells the revs, so it is a live reading and RL18 lets it go to 0.50; the 0.20 is for parts that never change. The side bars then read at 3.0:1, back and front at 5.1:1, the limiter's rings at 2.9:1. It is also nearer to the real plate, where the sand is the brightest thing. Sketch at 1:1: `sand_lighter_1to1.png`.
4. **Hood's closer layout: yes.**
5. **Pane of black glass: yes, as the dash's own ground.** One change: each of its four edges has one even light along its whole length today (0.088 above, 0.053 left, 0.036 below, 0.025 right). Let each edge run from light to dark, at least two to one, brightest at the upper left corner. The car's own dials above the pane are the cover's job, not yours.

## With the code

1. **The ring lights the sand.** In the shift the bars lie beside a bright orange ring and stay plain grey. Let the outer third of each bar take the ring's colour, fading towards the middle. The same in cruise with the blue.
2. **The limiter's sand 6 to 8 degrees towards yellow**, to about 40 degrees, so that sand and ring are the same orange.
3. **TJX's logo is the file** `D:\FH6\shared\logos\tjx\tjx_dial.png`, not set letters: three times as light as a car's logo in that zone, 0.75 at most.
4. **A figure holds until the revs are 3 % past its border.** At a steady speed near a border the sand must not hop to and fro.
5. **The hood once over a light bonnet**, with gear, speed and MPH at their limits there.
