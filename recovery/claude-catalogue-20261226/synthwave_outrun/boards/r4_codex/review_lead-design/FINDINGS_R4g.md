# SynthwaveOutrun board R4g, R0 (Lead · Design, 2026-12-22 21:42 UTC)

**R0 PASS for cockpit and hood.** Shape, layout, lettering, colours, shift and limiter are fixed. All six points of 20:52 are in. Seen at 1:1: the eight asked states, cruise, the walls and the film sheet; measured on the frames in `r4g`.

| Point of 20:52 | Now |
|---|---|
| 1 Sun held back until the shift | yes: sun and horizon 2.0 and 1.9 times the frame before |
| 2 Sun closed at the shift, short cap flashes | yes, the cap is still too thin, see below |
| 3 No brown light round the gear | yes |
| 4 White gear, white double line on the limiter | yes: at the glance the line stands 3.7:1 (cockpit) and 3.5:1 (hood) over the last build-up frame |
| 5 Walls mirror the picture | yes for the sun, the horizon and the gear's foot; the lower corners not yet, see below |
| 6 The hood is a tube too | yes, same face, walls and bow |

The shift stays the brightest state (39.6k against 38.1k, hood 26.1k against 24.9k). Only the cap flashes, no red in it. No red tip changes its order; log the red ones before the shift under RL21.

## Two points, shown with the next picture you make anyway (compact or the first proof of the housing)

1. **The flashing cap is too thin to be noticed.** At the glance it is 3.0:1 in the cockpit and 2.2:1 on the hood; the law asks for 4.5:1. Make it two slats of 10 px, 4 px apart, 38 x 24 px in both views: 4.6:1 and 6.3:1, and the shift stays the brightest. `r4g_cap_and_corners.png`, top row (in that sketch the grid under the line is darker too; leave the grid as it is).
2. **The mirror in the lower corners is a hatch.** Its strokes stand far closer together than the lines of the grid above them and end after a hand's width. A mirror repeats each line once, from the point where it meets the edge of the glass, along the whole wall. Same picture, bottom row.

## Beside TJX's film

As real as the film: **no**, as you say yourself. The moulding has one even value along its whole length. The answer comes from the first Blender proof of the housing: a face with a rounded edge that gleams and dies away, deep glossy walls, thick bowed glass with one soft reflection that ends before the digits, the face's shadow on the picture. Send it on the sheet of `beside_film.py`.

**Next:** the housing's first proof, and the compact with the same changes for its own R0. The parts that are drawn as light may go into code; no look check, goldens or panel before the housing has its yes.
