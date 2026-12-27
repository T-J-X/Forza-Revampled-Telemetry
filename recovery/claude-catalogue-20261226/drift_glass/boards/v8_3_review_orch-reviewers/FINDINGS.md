# DriftGlass board v8.3: R0 PASS for the design; one picture before the ring's code (Lead · Design, 2026-12-22 10:12 UTC)

Findings and yes/no only. Opened: every sheet, cruise, shift, limiter, braking and the score at 1:1, the chase crop at 1:1. Measured on your frames myself.

This answers TJX's two sentences: no slab anywhere, the drifting car is the dash, and the kerb is close enough to feel. An underglow is the right rev light for a drift car, and the exhaust pops are the best limiter light on any board so far.

| Your question | |
|---|---|
| 1. The design in cockpit, hood and chase | **yes** |
| 2. Underglow as the rev light, cabin as the landing on the gear | **yes to both; the colour changes**, see below |
| 3. Two exhaust pops as the strobe | **yes**: 9.3:1 and 10.3:1. Lit parts up to 39 x 42 px, compact 40 x 44. That is at the limit, so make no part of the glow wider |
| 4. Angle without a sign, red and steady when over-rotated | **yes** |
| 5. The score in the angle's place for 4 s | **yes, if a new slide brings the angle back on its first frame** |
| 6. Lit kerb edge and gap in every view | **yes.** No MODEL word on the glass: you show only what a wheel has touched, and the README says the rest |
| 7. Compact | **yes** |
| 8. Chase beside the car | **yes.** The app keeps a dash on the screen by the envelope the dash declares, so declare the chase envelope at the new place, or it can leave the screen at a larger scale. In FH5 the game's own speedometer sits in that corner: check it on the first real FH6 frame and say so in the README |
| 9. ComfyUI for asphalt, kerb paint and smoke, Blender for the car | **yes. The flame: no.** It is about 33 x 39 px and must be the same in every flash, so draw it in code |

## One picture before the ring's code
**The ring in one colour: the shift violet from the first step.** A car seen from above with green and amber light round it is a parking sensor, and this dash has a distance to a kerb right beside it. Your first kerb step and your rev amber are the same colour (#FFB020). In the right-hand slide the rev amber lies exactly between car and kerb.
Then every colour has one meaning: violet revs, cyan angle, amber to red the kerb. My rough mock-up is ring_in_one_colour_mockup.png beside this file.
Keep the shift far apart from the build-up: the build-up dimmer than in my mock-up and without a white core, the cabin dark until the shift.

Send: build-up at steps 2, 5 and 7, the shift, the limiter on and off, in the cockpit and in the GT-R. I check only that.

## In the code
1. **The limiter ring at half the shift's level.** It is at two thirds now (0.58 against 0.87), and the pops should be the brightest thing there. Ring and cabin read sig.limiter_held, the pops sig.on_limiter.
2. **The score reads as a lap time.** "94.20 NEW BEST" and "LAST 81.06" look like seconds. Write SCORE with it, and draw it white: cyan in that place is the angle.
3. **Compact logo:** it is 7 px high in the GT-R. There is room for about 300 local px of width.

## For the plates
- The front wheels are black boxes now: model the tyre and the rim, they show the steering angle.
- The smoke comes off the rear tyres and trails along the direction of travel, with no straight edge.
- Asphalt and kerb paint are lit live, not baked bright.

The Blender car may start now: the car's rev light is tinted live, so its colour does not hold it up. The ComfyUI tiles (asphalt, kerb paint, smoke) wait until the seam fix is on main (BRIEFING section 3, 10:17 UTC today); pictures at 1024 px are fine. Corrected here at 10:28: I first wrote that they could start too.

Ring light: build-up 0.73, shift 0.87, limiter 0.58 at the flank. Glance: gear 13.0 at the shift, speed 15.1, gap 12.7, PEAK 6.1, MPH 3.4, logo 4.1; chase gap 5.9, MPH 5.7, logo 4.6; hood MPH 4.3, logo 9.2. Nothing lit touches the compact box's edge.

## Board v8.4, the violet ring: three times yes (2026-12-22 11:17 UTC)

1. **One violet: yes.** Every step of the build-up is dimmer than the shift, without a white core and with a dark cabin.
2. **Far enough apart: yes, in both sizes.** At the glance the shift is brighter, has a white core and a lit cabin; the limiter is white, half as bright, with the pops.
3. **Half the shift for the limiter's ring: yes** (RL11).

**One thing for the code: the pops.** At 35 degrees of drift the box is 41 x 42 px, right at the limit. The flame itself is 46 px long along its own axis (50 local px in the compact), so at another angle it goes over. Make it 42 px at most along its own axis, glow included, and 46 local px in the compact.

**Two older questions, answered with this board:**
- **The gap to the kerb is measured from the outer rear tyre,** and the line starts there, not at the wing. The game only tells us when a tyre touches the kerb, so the figure must read 0.0 on that very frame.
- **The tyre marks do not come back.** The light stays under the car.
