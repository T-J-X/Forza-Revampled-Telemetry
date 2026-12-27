# MclarenSlimDisplay board v4.2, Track page, folded strip, fold and opening: R0 PASS (Lead · Design, 2026-12-22 19:12 UTC)

Findings and yes/no only. Opened at 1:1: all Track and strip states, six fold frames, four opening frames, beside McLaren's film (13.4 s, 13.44 to 16.40 s) and photos 05 and 10. Measured here.

**Plates may start for every part, and so may the code. The strip's scale is redrawn once as below. No new R0: one picture.**

| Question | Answer |
|---|---|
| 1. Does rule A cover the white scale and the printed labels? | **yes**, copied from the film: one constant level of 0.75 at most (the scale reads 0.761 today), with Face light, orbit and idle dim. The BAR and HP gauges too, they follow the film's fuel gauge. **Not** the drift fan's arc and ticks (0.49): they are not in the film, so 0.20, or name McLaren's own photo of them |
| 2. May the blade cross its scale and the numerals? | **yes, but the blade lies in front and stays whole.** Today the numerals cut it: at the 7 and the 8 on the Track page, and on the strip only splinters are left at idle and at 5.2 |
| 3. A new blind read for R0? | **no**, the live one at the build is enough. Ask for the strip's revs as a question of their own there |

## The strip: the passed part of the scale is missing

Film and photo 05 show a bar under the line, from the start of the scale to the blade: dark at the start, white at the blade, about half as high as the numerals. The board has a grey tail of 50 px and 4 px high. That is why the revs read weakly. Both photos are at idle; that the bar grows with the revs is my reading, as the orange does on the Track page.

`strip_board_and_sketch.png` has my sketch in five states:
- The bar is about 9 px high and runs from 0 to the blade. At the blade 0.50 at idle and in cruise, 0.85 at the shift. It follows the revs and never flashes.
- The blade is slim, in front, and ends at the upper third of the numerals, as in photo 05.
- To make room: blocks 18 px high and a little higher, line 6 px higher, 10 px between blocks and blade (7 today).
- At the glance size the passed part stands 2.4:1 against the part ahead in cruise (today 1.4:1), 7:1 at the shift (today 2.8:1). The shift stays the brightest state.

## Small points, for the code

- Track page: between 7.3 and 7.8 the blade's head passes 5 to 9 px under the logo. Raise the logo 6 px, there is room above it.
- Track page, ahead of the blade: steel rails with black between them, as in the film. Today the band is brown (39, 15, 2).
- Fold: at 24 degrees the housing ends in a straight cut at the lower edge. Let it fade into black over the last 20 px.

## Right as it is

- Shift: the lit parts step up 2.0:1 on the Track page and 2.7:1 on the strip against the build-up, at the glance size. It is the brightest state on both (40.9k and 15.7k).
- Limiter: one white lamp, 26 x 22 and 26 x 20 px, no red, dark at the shift. Bands and blocks keep their colour.
- The fold follows the film. Gear and speed stand on exactly one face at every moment; the film shows them on both, log that as a departure.
- The opening from ring to scale: yes. McLaren's orange stays on every brand.

**One picture for me:** the strip in five states at 1:1 and at the glance size, and the Track page with the blade on the 7 and on the 8.

## The picture after R0 (19:28 UTC): yes, with one number

Seen at 1:1 and 4x, measured on the frames in `review\post_r0`.

- **The strip: yes.** The bar runs from the scale's start to the blade, dark to white. Beside the blade it stands 2.6:1 against the part ahead in cruise and 5.0:1 at the shift, at the glance size. The blade is whole and in front.
- **The Track page: yes.** Blade whole on the 7 and on the 8, print at 0.724, the band ahead black between steel rails, the logo clear of the blade, the fan's light down. The fold's lower edge fades into black.
- **The strip's red block on the limiter: not yet.** It falls only to 0.95 of its light at the shift, green and blue to 0.60. **Bring it to 0.60 too,** as all three do on the Track page. The strip's limiter frame is then 15.4k against 16.7k at the shift.

No further picture: the number is checked with the first code render.
