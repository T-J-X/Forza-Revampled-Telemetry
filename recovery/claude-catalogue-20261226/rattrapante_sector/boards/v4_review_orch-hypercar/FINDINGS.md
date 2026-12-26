# RattrapanteSector board v4: the orchestrator's check (2026-12-22, 15:20 UTC)

Request: `D:\FH6\orchestrators\reviewers\requests\20261222-1509_RattrapanteSector_board_v4_R0.md`. Pictures of every point: `findings.png` beside this file. Findings and yes or no only.

**Answer: yes to R0 for a v4.1 with the four board points below.** v4 as it stands: no, because of point 1. Lead · Design looks at v4.1; the orchestrator does not need to see it again. Nothing else on the board is redrawn.

## On the board, for v4.1

1. **The hood has no hand at idle.** The hand's tip stands at y 1938 and the envelope ends at 1940, so 3 px of it are in the picture; the 1 is cut off too. Below about 1,500 rpm there is next to nothing to read. It was the same on v3 and nobody saw it. The dash's own page says that the rest state shows the main hand. Fix: start the hood's scale at -49 degrees instead of -55 (about 105 px of hand, and the 1 comes back). The rail stays as it is.
2. **On a limiter that is a round thousand the numeral shows as two lumps beside the hand** (7 % of the 8 is left; on the electric car the hand splits the 16). Fix: a numeral whose marker stands within 3 degrees of the limiter goes to the right of it, past the end of the scale, 10 px clear of the resting hand: about 2.6 degrees for one figure, 3.2 for two.
3. **The badge and the driver's name stand beside the axis of speed and unit:** 43 and 46 px to the right in the cockpit, 19 and 22 in the hood. It looks like a slip. In the cockpit the arm's plate allows a left edge from 1061 (crop) on, and speed and unit can go 13 px to the right and still keep 10 px to the track. A name or a small badge then stands exactly on the axis, a wide one as near to it as the arm allows.
4. **The shift counter needs its print.** The cold reader could not read it, and on photo 06 every sub-dial has print. Smallest fix: a minus and a plus, left and right of the centre line in the upper part of the dial, in the scale's paint. There is room: the dots reach 24 px above and below the middle, the dial 59, so a sign centred 40 px above the middle keeps 11 px to them.

## For the plate, before the final render

5. **The two pins** (ruling 273: as at the left edge of the wheel on photo 03). Photo: pin 0.43 of its sink, centres 1.3 sinks apart, the top of the pin flat and bright. Ours: 0.66, 2.6 sinks apart, and the pin reads as a ball. Fix: sink about 30 px (half the ring's width), pin 13 px with a low, bright top, centres 40 px apart.
6. **The ruby's setting.** On photo 03 a polished gold bowl lies between the rim and the stone, lit on one side (0.66 to 0.87) and dark on the other. Ours has a black ring there (0.001 to 0.07). Fix: the bowl in gold, up to 0.75, and the stone at 0.50 of the setting instead of 0.58.
7. **The carbon.** On the RM 50-03 the bands are broad, flat and soft-edged, in two dark greys. Ours are thin and sharp with a carved look, so it reads as wood or slate. Fix in the ComfyUI texture: bands of 10 to 20 px at our size, tone only, no relief. That is what Lead · Design asked for on 2026-12-22, 11:36.

## For the list of departures

8. **The gold hand is broad at the other end.** On photo 06 it widens evenly up to 81 % of the way from the tip to the hub; ours is widest at 11 %, 90 px from the tip. My advice: keep it. The real broad place would lie under the movement, and here the lume stands beside the scale, where the driver looks. But it belongs on the list, and the word is Lead · Design's, because it is the largest moving part.

## The six questions

| # | Answer |
|---|---|
| 1 R0 for v4 | yes for v4.1 with points 1 to 4 |
| 2 Recreation terms | yes. In the log the medians of steel, titanium and gold are 0.27 or less and no highlight is over 0.65; the hand's 0.39 comes from its lume (0.52), its gold alone is at 0.26 |
| 3 Flash in the lume | yes. Photo 06 has the block of lume at the marker's outer end |
| 4 A little smaller, for air | yes |
| 5 The hand rests on the limiter | my advice is yes; it is Lead · Design's rule, so the word is theirs. A real needle is damped and cannot follow 240 rpm eight times a second. Terms: only while `limiter_held` is on and the throttle is down; it leaves on the frame of a lift or an upshift; the figures go on following |
| 6 The counter without print | no, see point 4 |

## Measured here, and right

- Limiter, lit against dark: one box of 30 x 10 px in the cockpit and 26 x 10 in the hood, no red pixel, no other change.
- Shift is the brightest state over the whole picture: 44.6k against 44.0k on the limiter, hood 29.6k against 28.9k. **On the track alone the limiter gives 5 to 8 % more light than the shift.** So the amber frame round the gear carries this rule: do not make it narrower or darker in the plate or the code.
- Shift and limiter are told apart in the grey-only view by place and length.
- Teeth: photo 03 has 1.9 degrees a tooth, ours 2. They look coarse only because so little of a large wheel shows.
- At rest on the limiter the hand stays 48 px or more clear of the speed.

## For the gate, nothing to do now

- One picture of gear 10 in both views (`DGM14`): it is not drawn on the board.
