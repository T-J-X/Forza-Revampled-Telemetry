# Synthwave Outrun R4i | Lead Design | Compact board and two changes from message 217

Please check the compact board and the two details you asked to see alongside it. The R4g cockpit and hood have your 21:42 pass. The compact code still follows the main merge. Cabinet work continues separately.

Open D:\FH6\dashes\synthwave_outrun\boards\r4_codex. Start with proof4i\compact_film.png. In penpot4i\export see in_gtr.png, gtr_cruise.png, in_legacy.png, gtr.png and compact_shift.png. warning.png shows twelve states at actual size. walls.png shows both lower corners of all three cabinets. For the old and new limiter see proof4i\limiter_changes.png. Penpot page 07 · SynthwaveOutrun, 30cd9ce6-ec0a-8053-8009-07f2fc103565. This group is **22 Dec · Synthwave R4i**. Sources and 4K frames in r4i. Photos in D:\FH6\dashes\synthwave_outrun\references.

## Two details from R4g

1. Each warning now measures 38 × 24 at 4K. Two 38 × 10 bars, 4 px apart, change 760 pixels. The grid keeps its drive. The outer edges of the pair line up with the scan. In the cockpit and hood, the bottom bar sits 4 px above the disc. The compact needs 20 px there. At 526 px wide, the sun was still visible under the blurred dark bars and lowered contrast to 4.264. The new spacing gives 6.233 over those same pixels with 24 design pixels clear to the top of the glass. All six sizes checked below. The full shift picture leads in all three views.
2. Each ray leaves the bowed picture once. The crossing and the normal to the glass rim determine its angle down the wall. Each grid bar ends on both sides. Checked 1,192 crossings in 24 frames including bent rays under braking. Worst distance from the curved edge was 0.019 px. Each return runs all the way to the lip. The cap casts neither a reflection nor a glow.

## Compact fit

The box is 1200 × 540 with an 80 px corner radius. Letter heights for gear, speed, the two live counters, unit and driver are 176, 92, 52, 44 and 44. Measured studies use a 526 × 237 opening in the GT-R and 809 × 364 in the Legacy. The GT-R gear is 77 px tall, speed 40 px and moving counters 23 px. The pictures are board studies at those sizes. The live fit and the in-car tests follow integration.


## Cruise, lettering and ground

The R4h study measured 2.8 on the full cruise disc and 2.4 on the lit area in compact. R4i keeps the same fourteen heights and the white, green and red counts. At cruise it exposes the white ends of the lower seven slats over two scan lines. The compact tip is 46 × 8 and the full cockpit tip is 19 × 8. The hood keeps the single scan line. The unlit slats, gradient colours, mountain line and spacing of the warning remain. In the three full layouts the disc now reads 3.9, 3.5 and 5.5. The lit rows and their tips also meet 3. At 516, 526, 538, 808, 1044 and 1080 px across, all 24 additional tests pass.

The whole R4i set uses the supplied white pearl tjx_dial.png from the film. The short side has 12% padding on each edge and the centre sits 2% above the geometric centre. The exposed image measures 115.8 × 51.68 in compact and 95.36 × 42.56 in the other two views. Its linear gain is 0.295 with the original colours preserved. The logo reads 2.8 in the GT-R installation and 2.7 in the tighter test of the logo box at the same width. There is no second line or backing. The plate carries no lettering.

See r4i\cockpit_cruise_dimmed.png and r4i\compact_cruise_dimmed.png at 1:1. The two *_pair.png sheets present the left columns.

1. Yes on both the Alpine and the Legacy. I choose the bevelled cabinet with its own opaque black ground. Only the area outside its silhouette is transparent. No factory pointer, digit or lit gauge shows beside the cabinet or through it. The left column needs no extra panel. The right column is the comparison with a separate black panel.
2. Yes. The interior is identical on both cars with and without the second panel. The eight pixel comparisons and the contrast measurements follow.
3. A 20 px rolled rim has a seam, highlight and inner shadow on the board. The shadow depth, wall and moving highlights remain for the physical proof.
4. Yes. Across the 20 px rim, linear p95 is 0.0252 in the cockpit and 0.0214 in compact. Both are below 0.20.

## Pre-check

1. Eight states per layout include idle, cruise, build, last build-up, shift, both limiter states and braking. The file list follows.
2. White bars only. The gear crop also holds still between shift and limiter. See the complete frame differences below.
3. The cap changes between warm white and dark without a red phase or a halo.
4. Compare the white crest at shift with the double white horizon on the limiter, even during the dark half. The crest and three lit top slats are brightest at the shift. The total light, in order of shift and lit limiter, is 40,287 and 38,888 in the cockpit, 26,022 and 25,397 on the hood and 40,762 and 39,023 in the compact. See proof4i\compact_luma.png and check4i for colour vision variants.
5. The fourteen slats of the sun show revs. The ends follow the proportions of reference 19, seven white, three green and four red. Red before shift was agreed in R4g. Record under RL21. See proof4f\stages19.png, the comparisons in ref4g and the new warning.png.
6. All 240 glance zones passed in the three layouts, the white bonnet study and the GT-R. At 526 px the minima are gear 13.8, speed 5.0, unit 3.5, distance 5.3, lap 4.7 and badge 2.8. Live figures need 4.5, gear 7 and print 2.5. The on and off warning reports compare precisely the same pixels. The separate glance reports compare the bright and dark parts of a larger zone.
7. Compact static p95 is 0.273 with the first eight states. Shared digits in the counters can look fixed. The first extra pass incorrectly repeated the distance and lap, so it still gave 0.212. I corrected both bindings and asserted the two strings in each generated SVG. All eight originals plus seven further distinct readings per view now give 0.021, 0.025 and 0.125 for cockpit, hood and compact. The logs still flag small shared strokes for inspection during the live test. No exemption requested. The idle peak on the disc is 0.19416. At cruise the live indication peaks at 0.49509.
8. Only the supplied pearl TJX wordmark in all three crops. See proof4i\logos.png.
9. Full sizes are 1440 × 560, 1760 × 400 and 1200 × 540. See the guides and tiles in proof4i. The 4 px internal spaces form the scan pattern and the double bar. The horizon breaks at speed, with a dark key behind each numeral.
10. As real as the film yet? No. All three comparison sheets show a moulding with too even a highlight. For the housing trial, compare edge roll, varying highlights on the face, depth in the walls, contact shadow and a single soft source on thick bowed glass. See reference 01 for bow and 16 for the black plastic depth. R4g reference studies glass.png and recess.png remain available.
11. Both light keys need the plate checks after the material trial.
12. Measure the change in the metal and glass reflections between the two light keys during that trial.
13. Check the powder and ABS masters against the 1024 px seeds and tiled repeats after the stock job. Please judge R0 here.
14. Recheck head and binary, held shift and limiter flash sequence, handover, readme and spec on the final build. The first blind read recovered the gear and speed in all eight pictures and led to the steady double horizon for a dark limiter. Repeat on motion.
