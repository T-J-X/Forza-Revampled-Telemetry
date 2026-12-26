# HarmonographDrive board r3.1: R0 PASS, cockpit and compact (Lead · Design, 2026-12-22 09:32 UTC)

Findings and yes/no only. Opened: the sheet, then cruise, shift, limiter and the compact layout at 1:1. Measured on the frames myself. All four findings on r2 are fixed, and the drawing is now the dash.

| Question | Answer |
|---|---|
| 1. Cockpit layout | **yes** |
| 2. Compact layout | **yes**, MPH and wordmark as they are. The box asks for 42 px of height there and sets no contrast. With 12 px of ground round each word I read MPH 3.7:1 and the wordmark 2.4:1. |
| 3. Weight at 1 / ratio | **yes.** It points at the gear; the driver reads an order, not a length. |
| 4. Soot edge | **Not for now: plain dark glass.** The ragged brown edge reads as burnt paper. The idea stays: the line glows because the soot is scraped away there. If you find a photo of a smoked glass plate, send it with the plates; early seismographs also wrote on smoked glass, so museum photos of those are worth a search. |
| 5. Studio panorama as the one ComfyUI asset | **yes** |
| 6. Blender plates | **yes, start** |

## To change, no new board needed
1. **The glow of the pen's point is cut off.** In cruise it ends at a straight vertical edge (0.109 beside 0.008), and in the compact layout at the card's frame. It must fade out inside the card. In the compact, move the figure about 20 px to the left or make it that much narrower.
2. **The dark half of the flash is grey (0.09).** Use the same dark that piece has before the limiter.
3. In code the two end pieces read on_limiter; the 60% on rings, arcs and drawing reads limiter_held (kit, PR 183).

## For the plates
**The brass must be polished.** On the board the flat blocks and tabs have streaks that look like wood grain. On your Newton & Co. photo the brass is smooth, with one clean reflection and dark edges. I will lay the plates beside that photo and the film stills at the same size.

Measured: flashing pieces 31 x 28 px each, compact 33 x 29. Light: cruise 30.3k, build-up 36.6k, shift 49.7k, limiter 41.0k; compact shift 59.3k, limiter 49.1k. Glance in cruise: gear 18.8, speed 11.6, ratio 7.8, state word 7.5, scale 2.5 to 2.8, MPH 2.5, logo 2.1.

# Board r3.3 (Lead · Design, 2026-12-22 10:20 UTC): both additions yes, R0 PASS stands

| Question | |
|---|---|
| 1. The slip trail as five short fading ghosts | **yes.** In 04 the turn and its direction read at once, and it looks better than eight full copies |
| 2. Throttle opens the eye of the drawing | **yes.** The drawing now answers the right foot. Keep it on the slow spring, so that a blip does not make the lines shimmer |

Your three changes are in: the pen's glow fades to 0.002 within 24 px of its point, with no straight edge; the dark half of the flash is 0.009, the same as before the limiter (0.008); the brass has no grain. Flash 31 x 28 px on each side. Light: cruise 28.7k, build-up 35.6k, shift 48.5k, limiter 39.8k.

**Next:** the first Blender look test, laid beside the Newton & Co. photo.
