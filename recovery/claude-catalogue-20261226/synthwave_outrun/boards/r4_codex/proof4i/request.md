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

## Picture posts

D:\FH6\dashes\synthwave_outrun\POSTS.md

| UTC | Stage | PNG | Caption |
|---|---|---|---|
| 2026-12-22 22:31 | R4i contrast trial | D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\trials.png | Six of 41 geometric studies at 1:1. Printed contrast ratios refer to the lit part at full size. |
| 2026-12-22 22:36 | P2 R4i cruise | D:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_cruise_crop.png | Revised white ends and pearl badge at print level. Whole sun 5.5 compact, 3.9 cockpit, 3.5 hood at full size. |
| 2026-12-22 22:46 | P2 · R4i compact ground | D:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_pair.png | Revised cruise on the Alpine and Legacy at 73%. Full opaque inside and transparent outside. Screen study before the cabinet render. |
| 2026-12-22 22:49 | P2 · R4i compact warning | D:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\limiter_changes.png | R4g and revised warning, badge and edge reflections. 5.7 at 526 px wide. |
| 2026-12-22 22:59 | P2 · R4i Penpot | D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\gtr.png | GT-R at 526 px in four states. Penpot batch of 32 exported, warning becomes two white bands. |

## Penpot boards and their full size exports

D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export

- bonnet.png    0adfce6c-4e73-8036-8009-2341c2fe9186    (1 layers)
- cockpit_brake.png    0adfce6c-4e73-8036-8009-2341ad452951    (3 layers)
- cockpit_build.png    0adfce6c-4e73-8036-8009-234181e938d9    (3 layers)
- cockpit_cruise.png    0adfce6c-4e73-8036-8009-23416bb97eeb    (3 layers)
- cockpit_early.png    0adfce6c-4e73-8036-8009-2341967ef9d2    (3 layers)
- cockpit_idle.png    0adfce6c-4e73-8036-8009-23415435a3f6    (3 layers)
- cockpit_limiter.png    0adfce6c-4e73-8036-8009-2341233842c7    (3 layers)
- cockpit_limiter_off.png    0adfce6c-4e73-8036-8009-23413be2a22f    (3 layers)
- cockpit_shift.png    0adfce6c-4e73-8036-8009-23410d224df2    (3 layers)
- compact_brake.png    0adfce6c-4e73-8036-8009-2341bbf7581e    (3 layers)
- compact_build.png    0adfce6c-4e73-8036-8009-23418fde5fef    (3 layers)
- compact_cruise.png    0adfce6c-4e73-8036-8009-23417a3154b4    (3 layers)
- compact_early.png    0adfce6c-4e73-8036-8009-2341a5ee91fc    (3 layers)
- compact_idle.png    0adfce6c-4e73-8036-8009-234162391a72    (3 layers)
- compact_limiter.png    0adfce6c-4e73-8036-8009-2341339ee246    (3 layers)
- compact_limiter_off.png    0adfce6c-4e73-8036-8009-23414b1fae19    (3 layers)
- compact_shift.png    0adfce6c-4e73-8036-8009-23411b9c06c6    (3 layers)
- gtr.png    0adfce6c-4e73-8036-8009-2341e3ed1a17    (1 layers)
- gtr_cruise.png    0adfce6c-4e73-8036-8009-2341dc7fb412    (1 layers)
- hood_brake.png    0adfce6c-4e73-8036-8009-2341b452db02    (3 layers)
- hood_build.png    0adfce6c-4e73-8036-8009-2341890c03f0    (3 layers)
- hood_cruise.png    0adfce6c-4e73-8036-8009-23417251ea1c    (3 layers)
- hood_early.png    0adfce6c-4e73-8036-8009-23419d952bc9    (3 layers)
- hood_idle.png    0adfce6c-4e73-8036-8009-23415b714e3d    (3 layers)
- hood_limiter.png    0adfce6c-4e73-8036-8009-23412a5b0a6e    (3 layers)
- hood_limiter_off.png    0adfce6c-4e73-8036-8009-2341440c03cc    (3 layers)
- hood_shift.png    0adfce6c-4e73-8036-8009-234114588e85    (3 layers)
- hud.png    0adfce6c-4e73-8036-8009-2341d63e93a2    (1 layers)
- in_gtr.png    0adfce6c-4e73-8036-8009-2341c9b5fdd5    (1 layers)
- in_legacy.png    0adfce6c-4e73-8036-8009-2341cfae4662    (1 layers)
- walls.png    0adfce6c-4e73-8036-8009-2341e9a01446    (1 layers)
- warning.png    0adfce6c-4e73-8036-8009-2341efbf5127    (1 layers)

## Checks on the exported boards

### cockpit

~~~
C:\Users\Terry\AppData\Local\Programs\Python\Python312\python.exe -I D:\FH6\orchestrators\tools\preflight\check.py board --shift D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\cockpit_shift.png --on D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\cockpit_limiter.png --off D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\cockpit_limiter_off.png
     1 strobing parts, largest (38, 24) px; light: shift 40.3k, limiter on 38.9k, off 38.2k
yes board
~~~

### hood

~~~
C:\Users\Terry\AppData\Local\Programs\Python\Python312\python.exe -I D:\FH6\orchestrators\tools\preflight\check.py board --shift D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\hood_shift.png --on D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\hood_limiter.png --off D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\hood_limiter_off.png
     1 strobing parts, largest (38, 24) px; light: shift 26.0k, limiter on 25.4k, off 24.7k
yes board
~~~

### compact

~~~
C:\Users\Terry\AppData\Local\Programs\Python\Python312\python.exe -I D:\FH6\orchestrators\tools\preflight\check.py board --shift D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\compact_shift.png --on D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\compact_limiter.png --off D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4i\export\compact_limiter_off.png
     1 strobing parts, largest (38, 24) px; light: shift 40.8k, limiter on 39.0k, off 38.3k
yes board
~~~

### Penpot to source at 1:1

~~~
Named boards: 32
Names, UUIDs, counts and positions confirmed
cockpit_shift 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_shift 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_shift 1200 540 layers 3 max channel difference 0 channels > 3 0
cockpit_limiter 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_limiter 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_limiter 1200 540 layers 3 max channel difference 0 channels > 3 0
cockpit_limiter_off 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_limiter_off 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_limiter_off 1200 540 layers 3 max channel difference 0 channels > 3 0
cockpit_idle 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_idle 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_idle 1200 540 layers 3 max channel difference 0 channels > 3 0
cockpit_cruise 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_cruise 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_cruise 1200 540 layers 3 max channel difference 0 channels > 3 0
cockpit_build 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_build 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_build 1200 540 layers 3 max channel difference 0 channels > 3 0
cockpit_early 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_early 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_early 1200 540 layers 3 max channel difference 0 channels > 3 0
cockpit_brake 1440 560 layers 3 max channel difference 0 channels > 3 0
hood_brake 1760 400 layers 3 max channel difference 0 channels > 3 0
compact_brake 1200 540 layers 3 max channel difference 0 channels > 3 0
bonnet 1260 1230 layers 1 max channel difference 0 channels > 3 0
in_gtr 1280 720 layers 1 max channel difference 0 channels > 3 0
in_legacy 1450 816 layers 1 max channel difference 0 channels > 3 0
hud 1196 1008 layers 1 max channel difference 0 channels > 3 0
gtr_cruise 1280 720 layers 1 max channel difference 0 channels > 3 0
gtr 1100 580 layers 1 max channel difference 0 channels > 3 0
walls 1068 678 layers 1 max channel difference 0 channels > 3 0
warning 1730 879 layers 1 max channel difference 0 channels > 3 0
Differences over 3: []
~~~

## The shift and the limiter in linear light

### After the scan and slot masks

~~~
cockpit linear Rec.709, full resolution. One sun box from y=-radius to -5. No horizon or cap.
cruise       sun  2365.6 with horizon  2632.9 crest 0.4951  gear peak 0.9395  total 30040.7
early        sun  4001.2 with horizon  4268.4 crest 0.4951  gear peak 0.9395  total 34735.3
shift        sun  7769.2 with horizon  8474.8 crest 0.9411  gear peak 0.9918  total 40287.2
limiter_off  sun  4629.6 with horizon  7220.0 crest 0.5330  gear peak 0.9918  total 38157.3
limiter      sun  4629.6 with horizon  7220.0 crest 0.5330  gear peak 0.9918  total 38888.2
shift/build-up 1.942 including horizon 1.985 gear change shift to hold 0 px, cap 1901,1599,38,24 760 px
glass intersections 51 unique including all 33 rays
hood linear Rec.709, full resolution. One sun box from y=-radius to -5. No horizon or cap.
cruise       sun  1282.3 with horizon  1474.1 crest 0.4951  gear peak 0.9395  total 20422.0
early        sun  1848.8 with horizon  2040.6 crest 0.4951  gear peak 0.9395  total 22700.6
shift        sun  3463.3 with horizon  3956.2 crest 0.9411  gear peak 0.9918  total 26022.0
limiter_off  sun  2092.2 with horizon  3880.8 crest 0.5330  gear peak 0.9918  total 24666.2
limiter      sun  2092.2 with horizon  3880.8 crest 0.5330  gear peak 0.9918  total 25397.2
shift/build-up 1.873 including horizon 1.939 gear change shift to hold 0 px, cap 1901,1580,38,24 760 px
glass intersections 47 unique including all 33 rays
compact linear Rec.709, full resolution. One sun box from y=-radius to -5. No horizon or cap.
cruise       sun  2855.6 with horizon  3123.9 crest 0.4951  gear peak 0.9395  total 31259.1
early        sun  4491.1 with horizon  4759.4 crest 0.4951  gear peak 0.9395  total 34369.9
shift        sun  9356.3 with horizon 10063.7 crest 0.9411  gear peak 0.9918  total 40761.6
limiter_off  sun  5602.5 with horizon  8192.9 crest 0.5330  gear peak 0.9918  total 38291.7
limiter      sun  5602.5 with horizon  8192.9 crest 0.5330  gear peak 0.9918  total 39022.7
shift/build-up 2.083 including horizon 2.114 gear change shift to hold 0 px, cap 1901,1583,38,24 760 px
glass intersections 51 unique including all 33 rays
cockpit idle peak 0.19416 sum 345.83 over cap 0
cockpit cruise peak 0.49509 sum 2365.64 over cap 0
cockpit early peak 0.49509 sum 4001.17 over cap 0
cockpit shift peak 0.94112 sum 7769.19 over cap 0
hood idle peak 0.19416 sum 165.65 over cap 0
hood cruise peak 0.49509 sum 1282.28 over cap 0
hood early peak 0.49509 sum 1848.76 over cap 0
hood shift peak 0.94112 sum 3463.26 over cap 0
compact idle peak 0.19416 sum 424.74 over cap 0
compact cruise peak 0.49509 sum 2855.58 over cap 0
compact early peak 0.49509 sum 4491.13 over cap 0
compact shift peak 0.94112 sum 9356.35 over cap 0
~~~

### Glance minima and heights

~~~
cockpit 147 heights on 4 px lines relative to 1795 lamp 1901,1599,38,24
cockpit glance minima over 8 states {"gear":17.3,"speed":8,"unit":4.8,"odo":5.4,"lap":5.2,"driver":3.4}
hood 166 heights on 4 px lines relative to 1724 lamp 1901,1580,38,24
hood glance minima over 8 states {"gear":16.6,"speed":7.5,"unit":5.4,"odo":5.2,"lap":5,"driver":3.4}
compact 132 heights on 4 px lines relative to 1795 lamp 1901,1583,38,24
compact glance minima over 8 states {"gear":17.1,"speed":7.5,"unit":4.1,"odo":7.4,"lap":8.2,"driver":3.7}
gtr glance minima over 8 states {"gear":13.8,"speed":5,"unit":3.5,"odo":5.3,"lap":4.7,"driver":2.8}
bonnet glance minima over 8 states {"gear":16.6,"speed":7.5,"unit":5.4,"odo":5.2,"lap":5,"driver":3.4}
cockpit fonts: 101 files, 47 families (0.11 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\
hood fonts: 101 files, 47 families (0.09 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\
compact fonts: 101 files, 47 families (0.12 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\
~~~

## The warning and reflections

### Cap against surrounding area

~~~
cockpit 4g
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_4g\cockpit_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_4g\cockpit_limiter_squint.png
zone lamp at 1881,1595 78x48 (glance 470,398 20x13): bright 0.403, dark 0.0011, contrast 8.8:1, needs 4.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_4g\cockpit_limiter_glance_zones.png

cockpit 4i
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_4i\cockpit_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_4i\cockpit_limiter_squint.png
zone lamp at 1881,1587 78x48 (glance 470,396 20x13): bright 0.647, dark 0.0015, contrast 13.5:1, needs 4.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_4i\cockpit_limiter_glance_zones.png

hood 4g
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_4g\hood_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_4g\hood_limiter_squint.png
zone lamp at 1881,1578 78x48 (glance 470,394 20x13): bright 0.247, dark 0.0026, contrast 5.6:1, needs 4.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_4g\hood_limiter_glance_zones.png

hood 4i
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_4i\hood_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_4i\hood_limiter_squint.png
zone lamp at 1881,1568 78x48 (glance 470,392 20x12): bright 0.658, dark 0.0047, contrast 12.9:1, needs 4.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_4i\hood_limiter_glance_zones.png

compact 4i
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_4i\compact_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_4i\compact_limiter_squint.png
zone lamp at 1881,1571 78x48 (glance 470,392 20x13): bright 0.631, dark 0.0020, contrast 13.0:1, needs 4.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_4i\compact_limiter_glance_zones.png

gtr 4i
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\gtr_4i\gtr_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\gtr_4i\gtr_limiter_squint.png
zone lamp at 1894,1689 52x36 (glance 473,422 14x10): bright 0.274, dark 0.0060, contrast 5.7:1, needs 4.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\gtr_4i\gtr_limiter_glance_zones.png
~~~

### Cap on and off in the same pixels

~~~
4g cockpit warning on/off after the 960 x 540 blur, same pixels. Box mean 4.905 centre 5.557 peak 7.111. Lit/dark luminance 0.4240/0.0466.
4g hood warning on/off after the 960 x 540 blur, same pixels. Box mean 3.398 centre 3.259 peak 3.761. Lit/dark luminance 0.2600/0.0412.
4g compact warning on/off after the 960 x 540 blur, same pixels. Box mean 4.903 centre 5.557 peak 7.111. Lit/dark luminance 0.4238/0.0466.
4g gtr warning on/off after the 960 x 540 blur, same pixels. Box mean 2.266 centre 2.518 peak 2.422. Lit/dark luminance 0.2141/0.0666.
4i cockpit warning on/off after the 960 x 540 blur, same pixels. Box mean 8.738 centre 13.024 peak 13.661. Lit/dark luminance 0.5425/0.0178.
4i hood warning on/off after the 960 x 540 blur, same pixels. Box mean 9.708 centre 13.721 peak 14.000. Lit/dark luminance 0.5451/0.0113.
4i compact warning on/off after the 960 x 540 blur, same pixels. Box mean 11.180 centre 13.884 peak 13.884. Lit/dark luminance 0.5263/0.0016.
4i gtr warning on/off after the 960 x 540 blur, same pixels. Box mean 6.233 centre 6.852 peak 7.438. Lit/dark luminance 0.3050/0.0069.
~~~

### Reflection geometry

~~~
cockpit  408 wall contacts over 8 frames, one per boundary crossing. Worst measured gap 0.014 px. Every reflection reaches the lip.
compact  408 wall contacts over 8 frames, one per boundary crossing. Worst measured gap 0.019 px. Every reflection reaches the lip.
hood  376 wall contacts over 8 frames, one per boundary crossing. Worst measured gap 0.017 px. Every reflection reaches the lip.
~~~

### Five spacings

~~~
Scale 0.43833   gap  4 px   warning on/off   box 4.264   centre 4.290   clears glass by 40 px
Scale 0.43833   gap 12 px   warning on/off   box 5.498   centre 5.961   clears glass by 32 px
Scale 0.43833   gap 16 px   warning on/off   box 5.442   centre 7.066   clears glass by 28 px
Scale 0.43833   gap 20 px   warning on/off   box 6.233   centre 6.852   clears glass by 24 px
Scale 0.43833   gap 24 px   warning on/off   box 5.905   centre 6.996   clears glass by 20 px
~~~

### Six sizes

~~~
Scale 0.43000   gap 20 px   warning on/off   box 5.840   centre 7.341   clears glass by 24 px
Scale 0.43833   gap 20 px   warning on/off   box 6.233   centre 6.852   clears glass by 24 px
Scale 0.44800   gap 20 px   warning on/off   box 6.163   centre 7.511   clears glass by 24 px
Scale 0.67400   gap 20 px   warning on/off   box 9.381   centre 11.752   clears glass by 24 px
Scale 0.87000   gap 20 px   warning on/off   box 10.524   centre 12.950   clears glass by 24 px
Scale 0.90000   gap 20 px   warning on/off   box 10.972   centre 13.194   clears glass by 24 px
~~~

### Vehicle fit

~~~
gtr cruise   526 x 237   at 378,272   caps 77.15 40.33 22.79 19.29 19.29   warning 16.66 px wide
gtr shift   526 x 237   at 378,272   caps 77.15 40.33 22.79 19.29 19.29   warning 16.66 px wide
gtr limiter   526 x 237   at 378,272   caps 77.15 40.33 22.79 19.29 19.29   warning 16.66 px wide
legacy cruise   809 x 364   at 320,286   caps 118.62 62.01 35.05 29.66 29.66   warning 25.61 px wide
legacy shift   809 x 364   at 320,286   caps 118.62 62.01 35.05 29.66 29.66   warning 25.61 px wide
legacy limiter   809 x 364   at 320,286   caps 118.62 62.01 35.05 29.66 29.66   warning 25.61 px wide
~~~

### Before and after

~~~
wrote D:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\limiter_changes.png (1228x1184, 2 picture(s) in 1 column(s))
  R4g   /   earlier limiter: 1200x540 drawn at 1.00x
  R4i   /   two bands and one reflection per line: 1200x540 drawn at 1.00x
note: 1228x1184 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
~~~

## Over the two dimmed cars, with the new pearl badge

### Coverage, contrast and light on the ground

~~~
cockpit closed case 805714 pixels, inner holes 0 housing outside 20 px 77714 p95 0.025182 peak 0.063714
cockpit Alpine cabinet enclosed pixels changed by the original car 0
cockpit Alpine extra black enclosed pixels changed by the original car 0
cockpit Subaru cabinet enclosed pixels changed by the original car 0
cockpit Subaru extra black enclosed pixels changed by the original car 0
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_cruise_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0035, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.429, dark 0.0033, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0122, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.258, dark 0.0056, contrast 5.5:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.269, dark 0.0044, contrast 5.8:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_cruise_glance_zones.png

C:\Users\Terry\Documents\Dash_Tools\bin\visual-review.exe glance C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_cruise.png --straight --zone sun:1746,1689,348,114:3 --out C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_cruise.png has transparency, read as straight alpha
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance\cockpit_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance\cockpit_cruise_squint.png
zone sun at 1746,1689 348x114 (glance 436,422 88x29): bright 0.174, dark 0.0176, contrast 3.3:1, needs 3.0:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance\cockpit_cruise_glance_zones.png
 
compact closed case 642438 pixels, inner holes 0 housing outside 20 px 62543 p95 0.021431 peak 0.063714
compact Alpine cabinet enclosed pixels changed by the original car 0
compact Alpine extra black enclosed pixels changed by the original car 0
compact Subaru cabinet enclosed pixels changed by the original car 0
compact Subaru extra black enclosed pixels changed by the original car 0
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_cruise_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.884, dark 0.0037, contrast 17.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.385, dark 0.0031, contrast 8.1:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0107, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.394, dark 0.0085, contrast 7.5:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.461, dark 0.0091, contrast 8.6:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_cruise_glance_zones.png

C:\Users\Terry\Documents\Dash_Tools\bin\visual-review.exe glance C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_cruise.png --straight --zone sun:1746,1689,348,114:3 --out C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_cruise.png has transparency, read as straight alpha
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance\compact_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance\compact_cruise_squint.png
zone sun at 1746,1689 348x114 (glance 436,422 88x29): bright 0.240, dark 0.0174, contrast 4.2:1, needs 3.0:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\glance\compact_cruise_glance_zones.png
~~~

### Complete disc, lit slats and scale tips

~~~
note: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\cockpit_cruise_glance.png
squint view (blur sigma 4): D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\cockpit_cruise_squint.png
zone disc at 1752,1627 336x168 (glance 438,406 84x43): bright 0.154, dark 0.0014, contrast 3.9:1, needs 3.0:1: yes
zone lit at 1746,1689 348x114 (glance 436,422 88x29): bright 0.174, dark 0.0176, contrast 3.3:1, needs 3.0:1: yes
zone tips at 1745,1689 64x114 (glance 436,422 17x29): bright 0.204, dark 0.0028, contrast 4.8:1, needs 3.0:1: yes
zones drawn on the glance view: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\cockpit_cruise_glance_zones.png
note: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\hood_cruise_glance.png
squint view (blur sigma 4): D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\hood_cruise_squint.png
zone disc at 1804,1608 232x116 (glance 451,402 58x29): bright 0.135, dark 0.0014, contrast 3.5:1, needs 3.0:1: yes
zone lit at 1798,1646 244x86 (glance 449,411 62x22): bright 0.140, dark 0.0108, contrast 3.1:1, needs 3.0:1: yes
zone tips at 1797,1646 64x86 (glance 449,411 17x22): bright 0.154, dark 0.0041, contrast 3.7:1, needs 3.0:1: yes
zones drawn on the glance view: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\hood_cruise_glance_zones.png
note: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\compact_cruise_glance.png
squint view (blur sigma 4): D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\compact_cruise_squint.png
zone disc at 1752,1627 336x168 (glance 438,406 84x43): bright 0.235, dark 0.0014, contrast 5.5:1, needs 3.0:1: yes
zone lit at 1746,1689 348x114 (glance 436,422 88x29): bright 0.240, dark 0.0174, contrast 4.2:1, needs 3.0:1: yes
zone tips at 1745,1689 64x114 (glance 436,422 17x29): bright 0.242, dark 0.0026, contrast 5.5:1, needs 3.0:1: yes
zones drawn on the glance view: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\contrast4h\glance\compact_cruise_glance_zones.png
~~~

### Compact disc, lit slats, tips and the pearl badge at six actual opening widths

~~~
0.43 zone disc at 1848,1723 144x72 (glance 462,430 36x19): bright 0.159, dark 0.0015, contrast 4.0:1, needs 3.0:1: yes
0.43 zone lit at 1845,1749 150x49 (glance 461,437 38x13): bright 0.174, dark 0.0183, contrast 3.2:1, needs 3.0:1: yes
0.43 zone tips at 1845,1749 28x49 (glance 461,437 8x13): bright 0.183, dark 0.0178, contrast 3.4:1, needs 3.0:1: yes
0.43 zone badge at 1700,1712 65x29 (glance 425,428 17x8): bright 0.097, dark 0.0026, contrast 2.8:1, needs 2.5:1: yes
0.43833 zone disc at 1846,1721 147x74 (glance 461,430 38x19): bright 0.163, dark 0.0015, contrast 4.1:1, needs 3.0:1: yes
0.43833 zone lit at 1844,1749 153x50 (glance 461,437 39x13): bright 0.174, dark 0.0185, contrast 3.2:1, needs 3.0:1: yes
0.43833 zone tips at 1843,1749 28x50 (glance 460,437 8x13): bright 0.180, dark 0.0096, contrast 3.8:1, needs 3.0:1: yes
0.43833 zone badge at 1696,1711 66x30 (glance 424,427 17x9): bright 0.096, dark 0.0027, contrast 2.7:1, needs 2.5:1: yes
0.448 zone disc at 1845,1720 151x75 (glance 461,430 38x19): bright 0.165, dark 0.0015, contrast 4.1:1, needs 3.0:1: yes
0.448 zone lit at 1842,1748 156x51 (glance 460,437 40x13): bright 0.178, dark 0.0195, contrast 3.2:1, needs 3.0:1: yes
0.448 zone tips at 1842,1748 29x51 (glance 460,437 8x13): bright 0.187, dark 0.0153, contrast 3.6:1, needs 3.0:1: yes
0.448 zone badge at 1691,1709 67x30 (glance 422,427 18x8): bright 0.100, dark 0.0028, contrast 2.8:1, needs 2.5:1: yes
0.674 zone disc at 1807,1682 226x113 (glance 451,420 58x29): bright 0.197, dark 0.0014, contrast 4.8:1, needs 3.0:1: yes
0.674 zone lit at 1803,1724 235x77 (glance 450,431 60x20): bright 0.205, dark 0.0181, contrast 3.7:1, needs 3.0:1: yes
0.674 zone tips at 1802,1724 43x77 (glance 450,431 12x20): bright 0.213, dark 0.0065, contrast 4.6:1, needs 3.0:1: yes
0.674 zone badge at 1575,1666 101x46 (glance 393,416 26x12): bright 0.118, dark 0.0014, contrast 3.2:1, needs 2.5:1: yes
0.87 zone disc at 1774,1649 292x146 (glance 443,412 74x37): bright 0.221, dark 0.0014, contrast 5.2:1, needs 3.0:1: yes
0.87 zone lit at 1769,1703 303x99 (glance 442,425 76x26): bright 0.226, dark 0.0155, contrast 4.2:1, needs 3.0:1: yes
0.87 zone tips at 1768,1703 56x99 (glance 442,425 14x26): bright 0.231, dark 0.0029, contrast 5.3:1, needs 3.0:1: yes
0.87 zone badge at 1475,1628 131x59 (glance 368,407 34x15): bright 0.133, dark 0.0013, contrast 3.5:1, needs 2.5:1: yes
0.9 zone disc at 1769,1644 302x151 (glance 442,411 76x38): bright 0.215, dark 0.0014, contrast 5.1:1, needs 3.0:1: yes
0.9 zone lit at 1763,1700 313x103 (glance 440,425 79x26): bright 0.219, dark 0.0171, contrast 4.0:1, needs 3.0:1: yes
0.9 zone tips at 1763,1700 58x103 (glance 440,425 16x26): bright 0.225, dark 0.0030, contrast 5.1:1, needs 3.0:1: yes
0.9 zone badge at 1459,1622 135x61 (glance 364,405 35x16): bright 0.137, dark 0.0013, contrast 3.6:1, needs 2.5:1: yes
~~~

### Lettering and instruments at 526 px

~~~
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_cruise_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.714, dark 0.0053, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.258, dark 0.0053, contrast 5.5:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.206, dark 0.0140, contrast 3.9:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.291, dark 0.0138, contrast 5.3:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.327, dark 0.0240, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_cruise_glance_zones.png
~~~

### Actual screen and wordmark crops

~~~
wrote C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\logos.png (780x182, 3 picture(s) in 3 column(s))
  Cockpit: 244x124 drawn at 1.00x
  Hood: 201x97 drawn at 1.00x
  Compact: 221x118 drawn at 1.00x
~~~

### Different counter pairs, verified in every source drawing

~~~
compact_sample0 3 of 14 slats, 101 heights checked. 
verified in svg sample0 1734.1 2'01&quot;29
compact_sample1 5 of 14 slats, 101 heights checked. 
verified in svg sample1 5610.9 0'32&quot;75
compact_sample2 7 of 14 slats, 101 heights checked. 
verified in svg sample2 9452.3 0'51&quot;04
compact_sample3 9 of 14 slats, 101 heights checked. 
verified in svg sample3 2897.6 1'34&quot;17
compact_sample4 12 of 14 slats, 101 heights checked. 
verified in svg sample4 4178.5 2'28&quot;50
compact_sample5 8 of 14 slats, 101 heights checked. 
verified in svg sample5 7323.0 3'08&quot;96
compact_sample6 11 of 14 slats, 101 heights checked. 
verified in svg sample6 6086.7 1'09&quot;48
compact 0 relative luminance: static p95 0.125, max 0.992; live p95 0.952, max 0.992
hood_sample0 3 of 14 slats, 135 heights checked. 
verified in svg sample0 1734.1 2'01&quot;29
hood_sample1 5 of 14 slats, 135 heights checked. 
verified in svg sample1 5610.9 0'32&quot;75
hood_sample2 7 of 14 slats, 135 heights checked. 
verified in svg sample2 9452.3 0'51&quot;04
hood_sample3 9 of 14 slats, 135 heights checked. 
verified in svg sample3 2897.6 1'34&quot;17
hood_sample4 12 of 14 slats, 135 heights checked. 
verified in svg sample4 4178.5 2'28&quot;50
hood_sample5 8 of 14 slats, 135 heights checked. 
verified in svg sample5 7323.0 3'08&quot;96
hood_sample6 11 of 14 slats, 135 heights checked. 
verified in svg sample6 6086.7 1'09&quot;48
hood 0 relative luminance: static p95 0.025, max 0.992; live p95 0.910, max 0.992
cockpit_sample0 3 of 14 slats, 116 heights checked. 
verified in svg sample0 1734.1 2'01&quot;29
cockpit_sample1 5 of 14 slats, 116 heights checked. 
verified in svg sample1 5610.9 0'32&quot;75
cockpit_sample2 7 of 14 slats, 116 heights checked. 
verified in svg sample2 9452.3 0'51&quot;04
cockpit_sample3 9 of 14 slats, 116 heights checked. 
verified in svg sample3 2897.6 1'34&quot;17
cockpit_sample4 12 of 14 slats, 116 heights checked. 
verified in svg sample4 4178.5 2'28&quot;50
cockpit_sample5 8 of 14 slats, 116 heights checked. 
verified in svg sample5 7323.0 3'08&quot;96
cockpit_sample6 11 of 14 slats, 116 heights checked. 
verified in svg sample6 6086.7 1'09&quot;48
cockpit 0 relative luminance: static p95 0.021, max 0.992; live p95 0.957, max 0.992
~~~

## Visual checks

### cockpit

~~~
cockpit_film.txt
ours: 1440x560, lit part median 0.008, p5 0.002, p95 0.520; over .20: 11 %
film: 1440x754, lit part median 0.034, p5 0.004, p95 0.262; over .20: 7 %
sheet: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_film.png
cockpit_flash.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter_off.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
diff C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter.png vs C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter_off.png (1440x560 from 1200,1515)
mean dE 0.09, max dE 86.3; 858 px (0.11%) over dE 12
within dE 12 on at most 0.50% of pixels (the golden tolerance at the defaults): yes
changed area: 1900,1598 39x25; largest change dE 86.3 at 1901,1599
  cell 1830,1578 90x63: 7.8% over
  cell 1920,1578 90x63: 7.4% over
50% blend of A and B (an overlay for alignment): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_blend.png
heat map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_heat.png
crop pair 1 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_pair1.png
crop pair 2 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_pair2.png
side by side: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_side.png
cockpit_static.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
static over 8 pictures (cockpit_idle.png .. cockpit_brake.png), region 1200,1515 1440x560 (4K)
note: with only 8 pictures, different readouts that share strokes look static; add the sequence folder (mockups/<Name>/sequence) so every readout sweeps
static lit pixels (the same in every picture): 311182; live lit pixels: 237458
relative luminance: static p95 0.081, max 0.992; live p95 0.939, max 0.992
  static area 1: 858 px within 1881,1896 39x32, p95 0.985, max 0.992  <- over the 0.2 cap
  static area 2: 780 px within 1895,1803 34x50, p95 0.990, max 0.992  <- over the 0.2 cap
  static area 3: 97 px within 2470,1785 9x21, p95 0.446, max 0.456  <- over the 0.2 cap
  static area 4: 40 px within 2448,1824 25x3, p95 0.374, max 0.377  <- over the 0.2 cap
  static area 5: 7 px within 1958,1815 3x5, p95 0.984, max 0.984  <- over the 0.2 cap
  static area 6: 5 px within 2467,1962 6x11, p95 0.598, max 0.598  <- over the 0.2 cap
  static area 7: 304908 px within 1200,1515 1440x560, p95 0.062, max 0.992
  static area 8: 2609 px within 1981,1963 310x18, p95 0.003, max 0.005
  static area 9: 1364 px within 2000,1855 458x18, p95 0.003, max 0.004
  static area 10: 491 px within 2006,1827 266x18, p95 0.004, max 0.005
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_static.png
note: 1440x964 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
cockpit_static.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
static over 15 pictures (cockpit_idle.png .. cockpit_sample6.png), region 1200,1515 1440x560 (4K)
static lit pixels (the same in every picture): 301958; live lit pixels: 247411
relative luminance: static p95 0.021, max 0.992; live p95 0.957, max 0.992
  static area 1: 698 px within 1928,1894 30x42, p95 0.990, max 0.992  <- over the 0.2 cap
  static area 2: 628 px within 1895,1823 33x30, p95 0.990, max 0.992  <- over the 0.2 cap
  static area 3: 343 px within 2499,1784 24x23, p95 0.447, max 0.463  <- over the 0.2 cap
  static area 4: 45 px within 1918,1979 8x12, p95 0.981, max 0.990  <- over the 0.2 cap
  static area 5: 7 px within 1958,1815 3x5, p95 0.984, max 0.984  <- over the 0.2 cap
  static area 6: 4 px within 2469,1826 4x1, p95 0.374, max 0.374  <- over the 0.2 cap
  static area 7: 293494 px within 1200,1515 1440x560, p95 0.019, max 0.612
  static area 8: 2609 px within 1981,1963 310x18, p95 0.003, max 0.005
  static area 9: 2223 px within 1538,1963 304x18, p95 0.003, max 0.407
  static area 10: 1296 px within 2000,1855 386x18, p95 0.003, max 0.004
  static area 11: 491 px within 2006,1827 266x18, p95 0.004, max 0.005
  static area 12: 58 px within 2396,1863 62x10, p95 0.003, max 0.004
  static area 13: 41 px within 1500,1964 7x17, p95 0.003, max 0.004
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_static.png
note: 1440x1065 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
cockpit_guide.txt
fonts: 101 files, 47 families (0.11 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_shift.svg -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_guide.png (3840x2160, board 3840x2160 at 1.000x, 4.23 s)
guide -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_guide_guide.png
note: 3840x2160 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
cockpit_tiles.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
tiles of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_shift.png (3840x2160): region 1200,1515 1440x560, 2 tile(s) at 1x
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_tiles\cockpit_shift_tile_r0c0.png = source 1200,1515 720x560 (720x560)
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_tiles\cockpit_shift_tile_r0c1.png = source 1920,1515 720x560 (720x560)
cockpit_logo.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
wrote C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\cockpit_logo.png = source 1304,1551 244x124 at 1x (244x124)
cockpit_build_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_build.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_build.png, region 1200,1515 1440x560 (1440x560)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_build_cvd\cockpit_build_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_build_cvd\cockpit_build_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_build_cvd\cockpit_build_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_build_cvd\cockpit_build_luminance.png
sheet (1560x542): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_build_cvd\cockpit_build_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cockpit_shift_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_shift.png, region 1200,1515 1440x560 (1440x560)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_shift_cvd\cockpit_shift_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_shift_cvd\cockpit_shift_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_shift_cvd\cockpit_shift_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_shift_cvd\cockpit_shift_luminance.png
sheet (1560x542): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_shift_cvd\cockpit_shift_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cockpit_limiter_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter.png, region 1200,1515 1440x560 (1440x560)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_limiter_cvd\cockpit_limiter_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_limiter_cvd\cockpit_limiter_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_limiter_cvd\cockpit_limiter_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_limiter_cvd\cockpit_limiter_luminance.png
sheet (1560x542): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\cockpit_limiter_cvd\cockpit_limiter_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
~~~

### hood

~~~
hood_film.txt
ours: 1760x400, lit part median 0.009, p5 0.002, p95 0.399; over .20: 8 %
film: 1760x921, lit part median 0.034, p5 0.004, p95 0.266; over .20: 7 %
sheet: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_film.png
hood_flash.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter_off.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
diff C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter.png vs C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter_off.png (1760x400 from 1040,1540)
mean dE 0.10, max dE 86.3; 858 px (0.12%) over dE 12
within dE 12 on at most 0.50% of pixels (the golden tolerance at the defaults): yes
changed area: 1900,1579 39x25; largest change dE 86.3 at 1901,1580
  cell 1810,1585 110x45: 6.5% over
  cell 1920,1585 110x45: 6.1% over
  cell 1810,1540 110x45: 2.4% over
  cell 1920,1540 110x45: 2.3% over
50% blend of A and B (an overlay for alignment): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_flash\hood_limiter_vs_hood_limiter_off_blend.png
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
heat map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_flash\hood_limiter_vs_hood_limiter_off_heat.png
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
heat overview (1536x349): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_flash\hood_limiter_vs_hood_limiter_off_heat_overview.png
crop pair 1 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_flash\hood_limiter_vs_hood_limiter_off_pair1.png
crop pair 2 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_flash\hood_limiter_vs_hood_limiter_off_pair2.png
crop pair 3 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_flash\hood_limiter_vs_hood_limiter_off_pair3.png
side by side: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_flash\hood_limiter_vs_hood_limiter_off_side.png
hood_static.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
static over 8 pictures (hood_idle.png .. hood_brake.png), region 1040,1540 1760x400 (4K)
note: with only 8 pictures, different readouts that share strokes look static; add the sequence folder (mockups/<Name>/sequence) so every readout sweeps
static lit pixels (the same in every picture): 282037; live lit pixels: 200297
relative luminance: static p95 0.042, max 0.992; live p95 0.862, max 0.992
  static area 1: 1778 px within 1918,1795 35x88, p95 0.990, max 0.992  <- over the 0.2 cap
  static area 2: 347 px within 1895,1796 25x21, p95 0.990, max 0.992  <- over the 0.2 cap
  static area 3: 325 px within 1904,1732 24x35, p95 0.985, max 0.992  <- over the 0.2 cap
  static area 4: 134 px within 2498,1869 122x13, p95 0.379, max 0.592  <- over the 0.2 cap
  static area 5: 67 px within 2485,1715 7x18, p95 0.440, max 0.448  <- over the 0.2 cap
  static area 6: 27 px within 2467,1749 20x2, p95 0.376, max 0.377  <- over the 0.2 cap
  static area 7: 3 px within 2595,1851 1x3, p95 0.632, max 0.632  <- over the 0.2 cap
  static area 8: 2 px within 1945,1743 1x2, p95 0.985, max 0.985  <- over the 0.2 cap
  static area 9: 1 px within 2577,1850 1x1, p95 0.420, max 0.420  <- over the 0.2 cap
  static area 10: 275067 px within 1040,1540 1760x400, p95 0.040, max 0.616
  static area 11: 3457 px within 1951,1864 537x18, p95 0.003, max 0.005
  static area 12: 784 px within 1976,1756 343x18, p95 0.005, max 0.005
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_static.png
note: 1760x976 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
hood_static.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
static over 15 pictures (hood_idle.png .. hood_sample6.png), region 1040,1540 1760x400 (4K)
static lit pixels (the same in every picture): 276137; live lit pixels: 206847
relative luminance: static p95 0.025, max 0.992; live p95 0.910, max 0.992
  static area 1: 277 px within 1925,1795 20x26, p95 0.990, max 0.992  <- over the 0.2 cap
  static area 2: 259 px within 1904,1748 21x19, p95 0.985, max 0.992  <- over the 0.2 cap
  static area 3: 239 px within 2509,1715 21x19, p95 0.448, max 0.457  <- over the 0.2 cap
  static area 4: 86 px within 1318,1874 69x8, p95 0.504, max 0.529  <- over the 0.2 cap
  static area 5: 16 px within 1919,1850 5x7, p95 0.981, max 0.990  <- over the 0.2 cap
  static area 6: 3 px within 2484,1750 3x1, p95 0.373, max 0.373  <- over the 0.2 cap
  static area 7: 2 px within 1945,1743 1x2, p95 0.985, max 0.985  <- over the 0.2 cap
  static area 8: 1 px within 2577,1850 1x1, p95 0.420, max 0.420  <- over the 0.2 cap
  static area 9: 267827 px within 1040,1540 1760x400, p95 0.025, max 0.608
  static area 10: 3457 px within 1951,1864 537x18, p95 0.003, max 0.005
  static area 11: 3032 px within 1396,1864 473x18, p95 0.003, max 0.005
  static area 12: 784 px within 1976,1756 343x18, p95 0.005, max 0.005
  static area 13: 60 px within 2498,1880 46x2, p95 0.003, max 0.004
  static area 14: 43 px within 2556,1872 64x10, p95 0.003, max 0.003
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_static.png
note: 1760x1058 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
hood_guide.txt
fonts: 101 files, 47 families (0.09 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_shift.svg -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_guide.png (3840x2160, board 3840x2160 at 1.000x, 3.49 s)
guide -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_guide_guide.png
note: 3840x2160 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
hood_tiles.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
tiles of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_shift.png (3840x2160): region 1040,1540 1760x400, 2 tile(s) at 1x
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_tiles\hood_shift_tile_r0c0.png = source 1040,1540 880x400 (880x400)
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_tiles\hood_shift_tile_r0c1.png = source 1920,1540 880x400 (880x400)
hood_logo.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
wrote C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\hood_logo.png = source 1140,1580 201x97 at 1x (201x97)
hood_build_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_build.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_build.png, region 1040,1540 1760x400 (1760x400)
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels (the single views; the sheet is smaller)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_build_cvd\hood_build_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_build_cvd\hood_build_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_build_cvd\hood_build_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_build_cvd\hood_build_luminance.png
sheet (1560x380): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_build_cvd\hood_build_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
hood_shift_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_shift.png, region 1040,1540 1760x400 (1760x400)
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels (the single views; the sheet is smaller)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_shift_cvd\hood_shift_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_shift_cvd\hood_shift_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_shift_cvd\hood_shift_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_shift_cvd\hood_shift_luminance.png
sheet (1560x380): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_shift_cvd\hood_shift_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
hood_limiter_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter.png, region 1040,1540 1760x400 (1760x400)
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels (the single views; the sheet is smaller)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_limiter_cvd\hood_limiter_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_limiter_cvd\hood_limiter_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_limiter_cvd\hood_limiter_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_limiter_cvd\hood_limiter_luminance.png
sheet (1560x380): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\hood_limiter_cvd\hood_limiter_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
~~~

### compact

~~~
compact_film.txt
ours: 1200x540, lit part median 0.009, p5 0.002, p95 0.582; over .20: 15 %
film: 1200x628, lit part median 0.034, p5 0.004, p95 0.259; over .20: 7 %
sheet: D:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_film.png
compact_flash.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter_off.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
diff C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter.png vs C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter_off.png (1200x540 from 1320,1525)
mean dE 0.11, max dE 86.3; 858 px (0.13%) over dE 12
within dE 12 on at most 0.50% of pixels (the golden tolerance at the defaults): yes
changed area: 1900,1582 39x25; largest change dE 86.3 at 1901,1583
  cell 1845,1585 75x60: 8.4% over
  cell 1920,1585 75x60: 8.0% over
  cell 1845,1525 75x60: 1.3% over
  cell 1920,1525 75x60: 1.3% over
50% blend of A and B (an overlay for alignment): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_flash\compact_limiter_vs_compact_limiter_off_blend.png
heat map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_flash\compact_limiter_vs_compact_limiter_off_heat.png
crop pair 1 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_flash\compact_limiter_vs_compact_limiter_off_pair1.png
crop pair 2 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_flash\compact_limiter_vs_compact_limiter_off_pair2.png
crop pair 3 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_flash\compact_limiter_vs_compact_limiter_off_pair3.png
side by side: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_flash\compact_limiter_vs_compact_limiter_off_side.png
compact_static.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
static over 8 pictures (compact_idle.png .. compact_brake.png), region 1320,1525 1200x540 (4K)
note: with only 8 pictures, different readouts that share strokes look static; add the sequence folder (mockups/<Name>/sequence) so every readout sweeps
static lit pixels (the same in every picture): 251666; live lit pixels: 205589
relative luminance: static p95 0.273, max 0.992; live p95 0.938, max 0.992
  static area 1: 247728 px within 1320,1525 1200x540, p95 0.231, max 0.992  <- over the 0.2 cap
  static area 2: 1235 px within 2345,1787 39x62, p95 0.449, max 0.472  <- over the 0.2 cap
  static area 3: 606 px within 1887,1883 33x27, p95 0.990, max 0.992  <- over the 0.2 cap
  static area 4: 558 px within 1899,1803 29x43, p95 0.985, max 0.992  <- over the 0.2 cap
  static area 5: 73 px within 2335,1788 7x19, p95 0.438, max 0.447  <- over the 0.2 cap
  static area 6: 25 px within 2316,1823 20x2, p95 0.380, max 0.380  <- over the 0.2 cap
  static area 7: 13 px within 2338,1936 9x17, p95 0.844, max 0.850  <- over the 0.2 cap
  static area 8: 8 px within 1729,1947 2x6, p95 0.759, max 0.759  <- over the 0.2 cap
  static area 9: 4 px within 1952,1815 2x4, p95 0.990, max 0.990  <- over the 0.2 cap
  static area 10: 2 px within 2312,1935 1x2, p95 0.917, max 0.917  <- over the 0.2 cap
  static area 11: 915 px within 1973,1935 111x18, p95 0.003, max 0.005
  static area 12: 435 px within 1993,1827 165x18, p95 0.004, max 0.005
  static area 13: 27 px within 2323,1963 10x5, p95 0.003, max 0.003
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): no
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_static.png
note: 1200x960 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
compact_static.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
static over 15 pictures (compact_idle.png .. compact_sample6.png), region 1320,1525 1200x540 (4K)
static lit pixels (the same in every picture): 240789; live lit pixels: 217691
relative luminance: static p95 0.125, max 0.992; live p95 0.952, max 0.992
  static area 1: 587 px within 1740,1935 114x18, p95 0.297, max 0.314  <- over the 0.2 cap
  static area 2: 480 px within 1927,1882 25x34, p95 0.985, max 0.992  <- over the 0.2 cap
  static area 3: 448 px within 1899,1821 28x25, p95 0.987, max 0.992  <- over the 0.2 cap
  static area 4: 267 px within 2360,1787 22x21, p95 0.449, max 0.463  <- over the 0.2 cap
  static area 5: 175 px within 2345,1823 19x25, p95 0.454, max 0.472  <- over the 0.2 cap
  static area 6: 30 px within 1918,1953 7x10, p95 0.981, max 0.990  <- over the 0.2 cap
  static area 7: 10 px within 1653,1939 11x19, p95 0.735, max 0.735  <- over the 0.2 cap
  static area 8: 4 px within 1952,1815 2x4, p95 0.990, max 0.990  <- over the 0.2 cap
  static area 9: 2 px within 2312,1935 1x2, p95 0.917, max 0.917  <- over the 0.2 cap
  static area 10: 1 px within 2334,1824 1x1, p95 0.375, max 0.375  <- over the 0.2 cap
  static area 11: 1 px within 1558,1955 1x1, p95 0.699, max 0.699  <- over the 0.2 cap
  static area 12: 237340 px within 1320,1525 1200x540, p95 0.062, max 0.850
  static area 13: 915 px within 1973,1935 111x18, p95 0.003, max 0.005
  static area 14: 435 px within 1993,1827 165x18, p95 0.004, max 0.005
  static area 15: 50 px within 1686,1935 9x18, p95 0.003, max 0.003
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_static.png
note: 1200x1016 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
compact_guide.txt
fonts: 101 files, 47 families (0.12 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_shift.svg -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_guide.png (3840x2160, board 3840x2160 at 1.000x, 2.96 s)
guide -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_guide_guide.png
note: 3840x2160 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
compact_tiles.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
tiles of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_shift.png (3840x2160): region 1320,1525 1200x540, 1 tile(s) at 1x
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_tiles\compact_shift_tile_r0c0.png = source 1320,1525 1200x540 (1200x540)
compact_logo.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
wrote C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4i\compact_logo.png = source 1406,1587 221x118 at 1x (221x118)
compact_build_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_build.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_build.png, region 1320,1525 1200x540 (1200x540)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_build_cvd\compact_build_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_build_cvd\compact_build_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_build_cvd\compact_build_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_build_cvd\compact_build_luminance.png
sheet (1560x604): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_build_cvd\compact_build_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
compact_shift_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_shift.png, region 1320,1525 1200x540 (1200x540)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_shift_cvd\compact_shift_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_shift_cvd\compact_shift_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_shift_cvd\compact_shift_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_shift_cvd\compact_shift_luminance.png
sheet (1560x604): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_shift_cvd\compact_shift_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
compact_limiter_cvd.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter.png, region 1320,1525 1200x540 (1200x540)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_limiter_cvd\compact_limiter_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_limiter_cvd\compact_limiter_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_limiter_cvd\compact_limiter_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_limiter_cvd\compact_limiter_luminance.png
sheet (1560x604): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\compact_limiter_cvd\compact_limiter_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
~~~

## All 240 contrast checks, including the bonnet and 526 px opening

~~~
cockpit_idle
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_idle_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.890, dark 0.0043, contrast 17.3:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.379, dark 0.0033, contrast 8.0:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0123, contrast 4.8:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.265, dark 0.0057, contrast 5.6:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.261, dark 0.0034, contrast 5.8:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_idle_glance_zones.png

cockpit_cruise
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_cruise_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0035, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.429, dark 0.0033, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0122, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.258, dark 0.0056, contrast 5.5:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.269, dark 0.0044, contrast 5.8:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_cruise_glance_zones.png

cockpit_build
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_build.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_build_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0037, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.464, dark 0.0035, contrast 9.6:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0123, contrast 4.8:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.251, dark 0.0055, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.253, dark 0.0043, contrast 5.5:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_build_glance_zones.png

cockpit_early
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_early.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_early_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0037, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.446, dark 0.0035, contrast 9.2:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0122, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.265, dark 0.0057, contrast 5.6:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.233, dark 0.0039, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_early_glance_zones.png

cockpit_shift
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_shift_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.937, dark 0.0037, contrast 18.3:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.450, dark 0.0035, contrast 9.3:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0122, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.265, dark 0.0057, contrast 5.6:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.235, dark 0.0041, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_shift_glance_zones.png

cockpit_limiter
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_limiter_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.937, dark 0.0037, contrast 18.3:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.450, dark 0.0035, contrast 9.3:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0122, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.265, dark 0.0057, contrast 5.6:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.235, dark 0.0041, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_limiter_glance_zones.png

cockpit_limiter_off
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_limiter_off.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_limiter_off_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.937, dark 0.0037, contrast 18.3:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.450, dark 0.0035, contrast 9.3:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0122, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.265, dark 0.0057, contrast 5.6:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.235, dark 0.0041, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_limiter_off_glance_zones.png

cockpit_brake
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\cockpit_brake.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_brake_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.888, dark 0.0033, contrast 17.6:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.378, dark 0.0034, contrast 8.0:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.254, dark 0.0090, contrast 5.1:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.263, dark 0.0041, contrast 5.7:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.239, dark 0.0042, contrast 5.3:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\cockpit_brake_glance_zones.png

hood_idle
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_idle_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.878, dark 0.0042, contrast 17.1:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.348, dark 0.0027, contrast 7.5:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0073, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0083, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.271, dark 0.0061, contrast 5.7:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_idle_glance_zones.png

hood_cruise
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_cruise_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.847, dark 0.0038, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.382, dark 0.0028, contrast 8.1:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.4:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.259, dark 0.0083, contrast 5.3:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.278, dark 0.0077, contrast 5.6:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_cruise_glance_zones.png

hood_build
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_build.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_build_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.853, dark 0.0041, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.434, dark 0.0029, contrast 9.1:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0072, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.255, dark 0.0081, contrast 5.2:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.263, dark 0.0077, contrast 5.4:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_build_glance_zones.png

hood_early
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_early.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_early_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.853, dark 0.0041, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.415, dark 0.0028, contrast 8.8:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0068, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.238, dark 0.0071, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_early_glance_zones.png

hood_shift
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_shift_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.900, dark 0.0041, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.241, dark 0.0073, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_shift_glance_zones.png

hood_limiter
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_limiter_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.900, dark 0.0041, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.241, dark 0.0073, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_limiter_glance_zones.png

hood_limiter_off
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_limiter_off.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_limiter_off_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.900, dark 0.0041, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.241, dark 0.0073, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_limiter_off_glance_zones.png

hood_brake
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\hood_brake.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_brake_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.847, dark 0.0035, contrast 16.7:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.347, dark 0.0028, contrast 7.5:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0062, contrast 5.6:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.264, dark 0.0067, contrast 5.5:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.246, dark 0.0064, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\hood_brake_glance_zones.png

compact_idle
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_idle.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_idle_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.889, dark 0.0047, contrast 17.1:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.353, dark 0.0033, contrast 7.5:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0103, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.398, dark 0.0087, contrast 7.6:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.434, dark 0.0038, contrast 9.0:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_idle_glance_zones.png

compact_cruise
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_cruise.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_cruise_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.884, dark 0.0037, contrast 17.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.385, dark 0.0031, contrast 8.1:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0107, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.394, dark 0.0085, contrast 7.5:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.461, dark 0.0091, contrast 8.6:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_cruise_glance_zones.png

compact_build
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_build.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_build_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.883, dark 0.0040, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.441, dark 0.0032, contrast 9.2:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0098, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.386, dark 0.0083, contrast 7.4:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.456, dark 0.0094, contrast 8.5:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_build_glance_zones.png

compact_early
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_early.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_early_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.883, dark 0.0041, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.425, dark 0.0031, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0095, contrast 4.2:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.402, dark 0.0086, contrast 7.7:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.423, dark 0.0069, contrast 8.3:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_early_glance_zones.png

compact_shift
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_shift.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_shift_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.931, dark 0.0041, contrast 18.1:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.425, dark 0.0031, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0097, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.402, dark 0.0086, contrast 7.7:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0082, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_shift_glance_zones.png

compact_limiter
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_limiter_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.931, dark 0.0041, contrast 18.1:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.425, dark 0.0031, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0097, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.402, dark 0.0086, contrast 7.7:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0082, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_limiter_glance_zones.png

compact_limiter_off
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_limiter_off.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_limiter_off_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.931, dark 0.0041, contrast 18.1:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.425, dark 0.0031, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0097, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.402, dark 0.0086, contrast 7.7:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0082, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_limiter_off_glance_zones.png

compact_brake
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4i\compact_brake.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_brake_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.881, dark 0.0034, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.352, dark 0.0031, contrast 7.5:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0088, contrast 4.2:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.397, dark 0.0068, contrast 7.8:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0084, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4i\glance\compact_brake_glance_zones.png

gtr_idle
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_idle_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.810, dark 0.0056, contrast 15.4:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.234, dark 0.0046, contrast 5.2:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.174, dark 0.0124, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.299, dark 0.0145, contrast 5.4:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.300, dark 0.0048, contrast 6.3:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_idle_glance_zones.png

gtr_cruise
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_cruise_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.714, dark 0.0053, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.258, dark 0.0053, contrast 5.5:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.206, dark 0.0140, contrast 3.9:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.291, dark 0.0138, contrast 5.3:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.327, dark 0.0240, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_cruise_glance_zones.png

gtr_build
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_build_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.716, dark 0.0053, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.294, dark 0.0069, contrast 6.0:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.209, dark 0.0142, contrast 4.0:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.286, dark 0.0129, contrast 5.3:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.305, dark 0.0242, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_build_glance_zones.png

gtr_early
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_early_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.716, dark 0.0053, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.277, dark 0.0061, contrast 5.8:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.182, dark 0.0143, contrast 3.6:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.300, dark 0.0131, contrast 5.5:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.262, dark 0.0127, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_early_glance_zones.png

gtr_shift
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_shift_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.756, dark 0.0053, contrast 14.5:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.278, dark 0.0059, contrast 5.8:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.180, dark 0.0142, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.300, dark 0.0132, contrast 5.5:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.272, dark 0.0171, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_shift_glance_zones.png

gtr_limiter
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_limiter_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.756, dark 0.0053, contrast 14.5:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.277, dark 0.0057, contrast 5.8:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.180, dark 0.0142, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.300, dark 0.0132, contrast 5.5:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.272, dark 0.0171, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_limiter_glance_zones.png

gtr_limiter_off
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_limiter_off_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.756, dark 0.0053, contrast 14.5:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.277, dark 0.0057, contrast 5.8:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.180, dark 0.0142, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.300, dark 0.0132, contrast 5.5:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.272, dark 0.0171, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_limiter_off_glance_zones.png

gtr_brake
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_brake_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.708, dark 0.0046, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.232, dark 0.0054, contrast 5.0:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.183, dark 0.0126, contrast 3.7:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.299, dark 0.0125, contrast 5.5:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.284, dark 0.0205, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.094, dark 0.0015, contrast 2.8:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\glance\gtr_brake_glance_zones.png

hood_idle
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_idle_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_idle_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.878, dark 0.0042, contrast 17.1:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.348, dark 0.0027, contrast 7.5:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0073, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0083, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.271, dark 0.0061, contrast 5.7:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_idle_white_glance_zones.png

hood_cruise
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_cruise_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_cruise_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.847, dark 0.0038, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.382, dark 0.0028, contrast 8.1:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.4:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.259, dark 0.0083, contrast 5.3:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.278, dark 0.0077, contrast 5.6:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_cruise_white_glance_zones.png

hood_build
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_build_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_build_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.853, dark 0.0041, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.434, dark 0.0029, contrast 9.1:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0072, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.255, dark 0.0081, contrast 5.2:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.263, dark 0.0077, contrast 5.4:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_build_white_glance_zones.png

hood_early
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_early_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_early_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.853, dark 0.0041, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.415, dark 0.0028, contrast 8.8:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0068, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.238, dark 0.0071, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_early_white_glance_zones.png

hood_shift
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_shift_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_shift_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.900, dark 0.0041, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.241, dark 0.0073, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_shift_white_glance_zones.png

hood_limiter
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_limiter_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_limiter_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.900, dark 0.0041, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.241, dark 0.0073, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_limiter_white_glance_zones.png

hood_limiter_off
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_limiter_off_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_limiter_off_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.900, dark 0.0041, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0076, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.268, dark 0.0084, contrast 5.4:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.241, dark 0.0073, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_limiter_off_white_glance_zones.png

hood_brake
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_brake_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_brake_white_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.847, dark 0.0035, contrast 16.7:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.347, dark 0.0028, contrast 7.5:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0062, contrast 5.6:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.264, dark 0.0067, contrast 5.5:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.246, dark 0.0064, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4i\bright\hood_brake_white_glance_zones.png
~~~

## Seven additional readings per view, verified in the vector source and included in the static test

~~~
cockpit_sample0.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_sample0.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample0_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample0_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.888, dark 0.0032, contrast 17.6:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.327, dark 0.0032, contrast 7.0:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0119, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.207, dark 0.0045, contrast 4.7:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.253, dark 0.0042, contrast 5.5:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample0_glance_zones.png
cockpit_sample1.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_sample1.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample1_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample1_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0037, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.423, dark 0.0033, contrast 8.8:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0122, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.246, dark 0.0053, contrast 5.3:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.245, dark 0.0042, contrast 5.4:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample1_glance_zones.png
cockpit_sample2.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_sample2.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample2_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample2_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.888, dark 0.0037, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.438, dark 0.0035, contrast 9.1:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0123, contrast 4.8:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.232, dark 0.0056, contrast 5.0:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.258, dark 0.0042, contrast 5.6:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample2_glance_zones.png
cockpit_sample3.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_sample3.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample3_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample3_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0035, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.436, dark 0.0036, contrast 9.0:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0121, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.241, dark 0.0054, contrast 5.2:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.230, dark 0.0039, contrast 5.1:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample3_glance_zones.png
cockpit_sample4.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_sample4.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample4_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample4_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0038, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.444, dark 0.0035, contrast 9.2:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0118, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.226, dark 0.0051, contrast 5.0:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.255, dark 0.0044, contrast 5.6:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample4_glance_zones.png
cockpit_sample5.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_sample5.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample5_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample5_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.887, dark 0.0032, contrast 17.6:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.459, dark 0.0036, contrast 9.5:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0123, contrast 4.8:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.223, dark 0.0054, contrast 4.9:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.279, dark 0.0044, contrast 6.0:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample5_glance_zones.png
cockpit_sample6.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\cockpit_sample6.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample6_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample6_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0038, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.451, dark 0.0034, contrast 9.3:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.255, dark 0.0121, contrast 4.9:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.258, dark 0.0056, contrast 5.5:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.268, dark 0.0041, contrast 5.8:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.128, dark 0.0010, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\cockpit_sample6_glance_zones.png
compact_sample0.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_sample0.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample0_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample0_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.877, dark 0.0034, contrast 17.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.298, dark 0.0031, contrast 6.5:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0110, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.353, dark 0.0055, contrast 7.2:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.445, dark 0.0097, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample0_glance_zones.png
compact_sample1.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_sample1.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample1_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample1_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.882, dark 0.0041, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.386, dark 0.0030, contrast 8.2:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0109, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.392, dark 0.0072, contrast 7.7:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.453, dark 0.0091, contrast 8.4:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample1_glance_zones.png
compact_sample2.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_sample2.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample2_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample2_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.881, dark 0.0040, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.403, dark 0.0031, contrast 8.5:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0101, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.386, dark 0.0081, contrast 7.5:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.454, dark 0.0086, contrast 8.5:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample2_glance_zones.png
compact_sample3.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_sample3.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample3_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample3_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.884, dark 0.0037, contrast 17.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.405, dark 0.0032, contrast 8.5:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0102, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.394, dark 0.0077, contrast 7.6:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.430, dark 0.0074, contrast 8.3:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample3_glance_zones.png
compact_sample4.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_sample4.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample4_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample4_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.885, dark 0.0039, contrast 17.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.428, dark 0.0031, contrast 9.0:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0098, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.381, dark 0.0065, contrast 7.6:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.461, dark 0.0093, contrast 8.6:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample4_glance_zones.png
compact_sample5.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_sample5.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample5_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample5_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.876, dark 0.0036, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.434, dark 0.0032, contrast 9.0:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0098, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.371, dark 0.0077, contrast 7.2:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.472, dark 0.0092, contrast 8.8:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample5_glance_zones.png
compact_sample6.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\compact_sample6.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample6_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample6_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.885, dark 0.0041, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.431, dark 0.0031, contrast 9.0:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.200, dark 0.0097, contrast 4.1:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.396, dark 0.0084, contrast 7.6:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.468, dark 0.0086, contrast 8.8:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.142, dark 0.0013, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\compact_sample6_glance_zones.png
hood_sample0.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_sample0.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample0_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample0_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.822, dark 0.0036, contrast 16.2:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.287, dark 0.0025, contrast 6.4:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0069, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.214, dark 0.0074, contrast 4.5:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.260, dark 0.0076, contrast 5.3:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample0_glance_zones.png
hood_sample1.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_sample1.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample1_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample1_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.849, dark 0.0041, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.379, dark 0.0026, contrast 8.1:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0078, contrast 5.4:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.250, dark 0.0078, contrast 5.1:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.254, dark 0.0076, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample1_glance_zones.png
hood_sample2.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_sample2.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample2_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample2_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.847, dark 0.0041, contrast 16.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.396, dark 0.0028, contrast 8.4:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0072, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.238, dark 0.0081, contrast 4.9:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.265, dark 0.0076, contrast 5.4:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample2_glance_zones.png
hood_sample3.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_sample3.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample3_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample3_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.847, dark 0.0038, contrast 16.6:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.401, dark 0.0028, contrast 8.5:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0079, contrast 5.4:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.245, dark 0.0081, contrast 5.0:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.236, dark 0.0073, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample3_glance_zones.png
hood_sample4.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_sample4.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample4_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample4_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.858, dark 0.0041, contrast 16.7:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.414, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0065, contrast 5.6:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.230, dark 0.0078, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.261, dark 0.0077, contrast 5.3:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample4_glance_zones.png
hood_sample5.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_sample5.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample5_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample5_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.835, dark 0.0036, contrast 16.5:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.426, dark 0.0028, contrast 9.0:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0071, contrast 5.5:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.232, dark 0.0081, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.287, dark 0.0077, contrast 5.8:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample5_glance_zones.png
hood_sample6.txt
note: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\hood_sample6.png has transparency, read as premultiplied alpha (pass --straight for a design-tool export)
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample6_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample6_squint.png
zone gear at 1810,1732 220x160 (glance 452,433 56x40): bright 0.859, dark 0.0041, contrast 16.7:1, needs 7.0:1: yes
zone speed at 2246,1668 324x112 (glance 561,417 82x28): bright 0.416, dark 0.0028, contrast 8.8:1, needs 4.5:1: yes
zone unit at 2454,1776 108x40 (glance 613,444 28x10): bright 0.267, dark 0.0079, contrast 5.4:1, needs 2.5:1: yes
zone odo at 1176,1832 340x60 (glance 294,458 85x15): bright 0.259, dark 0.0083, contrast 5.3:1, needs 4.5:1: yes
zone lap at 2356,1832 308x60 (glance 589,458 77x15): bright 0.278, dark 0.0076, contrast 5.6:1, needs 4.5:1: yes
zone driver at 1176,1592 150x56 (glance 294,398 38x14): bright 0.127, dark 0.0011, contrast 3.4:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\sweep4iB\glance\hood_sample6_glance_zones.png
~~~

## Still label sources and light · 22 December, addendum to 332

The reference is ref_15, the 377 × 263 stage 1 capture in this dash's references folder. The italic orange km/h next to the speed was sampled at approximately #fbba59. The game unit selects MPH or km/h in this cluster. LAP is a label on that capture. ODO deliberately replaces SCORE with real drive distance. None is a literal trace of a car's printed face. Reference 16 is a recess and a white field, with no evidence for these three printed levels. See RESEARCH.md on the HUD colours and the suggested uses of the counters.

These are the original sRGB inks and relative luminances in linear light before the mask, glass or resampling. They belong to fixed letters. Distance digits, lap figures, power and speed keep their live drive.

| Fixed type | Cockpit and hood | Compact |
|---|---|---|
| MPH or km/h | #ffc478, 0.62096 | #c8904f, 0.32790 |
| ODO | #cba36d, 0.39995 | #b88f5d, 0.30626 |
| LAP | #b8b6c2, 0.47541 | #9f9eaa, 0.34727 |

R4k repeats the approved fits. All 40 images match the component evidence and all 240 zones passed. See proof4j/verification.md, check4k and ref4k. If these labels stay at the general cap, test their weight and advance at 0.195 before wiring them. Keep the approved digital readouts unchanged.
