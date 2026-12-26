# Lead · Design R0: SkylineR34Mfd board v4.2 (2026-12-22, 21:02 UTC)

Request: `reviewers\requests\20261222-2018_SkylineR34Mfd_board_v4.2_R0.md`. Findings and yes/no only.

**R0 PASS** for shape, parts, colours, lettering and layout. **Two small changes, no new board round:** show them on one limiter picture together with the first proof of the plates. The plates can start now.

## The two changes

1. **The limiter's sign at the gear is too weak (RL20).** The thin red ring reads 1.45 to 1.48:1 at the glance; the law asks for 3:1. The amber ring at the shift reads 3.2:1, that one is fine. **Take instead a steady red bow under the gear:** along the lower edge of the gear's window, 185 px from the middle of the dial, 74 degrees wide, round ends, `#FF3B30`, no ring round the rest. 12 px thick it measures 3.0:1, 14 px 3.5:1: take 14. It leaves 11 px to the gear figure and 7 px to the edge of the hole. The shift stays the brightest (rev element: build-up 8.6k, shift 10.5k, limiter 9.7k lit and 9.5k dark), and shift and limiter now differ in shape too, which helps the colour-blind. Drawn: `sketch_limiter_sign.png`, at the glance `sketch_glance.png`.
2. **The limiter mark is dark until the limiter (general rule D).** On the board it stands there as a grey block (0.13) from idle on and reads as a smudge on the scale; in the dark half of the flash it is darker (0.006) than at rest. The dark half is the right look for every state before the limiter: the end of the red ticks already says where the limiter is.

## The seven questions

| # | Answer |
|---|---|
| 1 | Yes. Bent scale, black walls, one size, red ticks only, lamp bay: this reads as the R34's own unit. |
| 2 | Yes, 200 mph on every face; this replaces answer 176. The artwork shows the dial itself with Nissan's part codes, my 180 had one line of text. I looked too and found no photo of an original. Write down where it comes from: "after a replica maker's artwork, no photo of an original found". |
| 3 | Yes, one constant 0.45. It is print that copies a named photo. |
| 4 | Yes, with the two changes above. Strobe box measured: 30 x 17 px, no red in it. |
| 5 | Yes. |
| 6 | Yes, both. |
| 7 | Yes. |

**Digits:** keep the board's size. They pass the glance, and larger ones would close the gaps to the ticks.
**White Nismo face:** counts as print; keep its brightest part at no more than the 0.30 it has now, and let the light fall off across it. Darker would cost the black print its 2.5:1.
**Black Nismo face:** the yellow is right, `thedrive_...NISMO-black...jpeg` shows it.

## Beside TJX's film

At its own size, as real as the film: **no**, as a drawing cannot be. That is the job of the plates, and it comes first at stage 4:

1. **One Blender scene** for hood, aluminium, both wells, needles and display housing, with the film's light. No part on its own plate with its own light.
2. **The aluminium:** fine even lines as on `photo_tach.png`, not the broad light and dark bands of the board. The light travels across the panel. The bright line round its edge goes: the edge catches light at the upper left and gets lost elsewhere.
3. **The dials are wells:** a black wall with a gleam on one side, and the shadow of the rim on the face.
4. **The needles are bodies:** round red plastic with a lit edge, and a shadow on face and cap.
5. **The black ledge under the panel** (it is on the photo) is rendered with a soft light on its edge, so that the panel stands in a housing and does not end in nothing.
6. **The display:** moulded plastic with a fine grain, keys with height, the ring round the stick in satin metal. The picture stays drawn and sharp, but lies behind glass: the frame's shadow on it, and a soft reflection that fades out.
7. **The REV. LED** is a lens with depth, off and lit. It may keep its lit 0.63.
8. Metal: p95 at most 0.20, glints at most 0.35 on every light key. Print, figures and red ticks stay drawn.

**First thing to me:** a quick proof of the whole scene on the sheet of `beside_film.py`, before the high-quality render, with the one limiter picture beside it.

## Carried to the code

At least 21 frames of limiter in the flash audit; no shift cue in the top gear (RL17); the three bounces (3, 5, 8 %). Drawing code for scale, figures, windows and the display's pages may start now.
