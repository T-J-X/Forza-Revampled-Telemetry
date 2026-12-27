# Synthwave Outrun R4f | Design R0 | 22 December 2026

Please review the cockpit and hood together for R0. The compact study is here too, including 526 px in the GT-R opening. A separate compact implementation follows the merge. Please judge whether the sun now gives enough warning without relying on hue, and whether the 8 px face and bowed glass read as a tube. This request is for the board. The actual light on the plastic and the cast light from the glass will need the film comparison at plate review.

Folder D:\FH6\dashes\synthwave_outrun\boards\r4_codex. Penpot page 07 · SynthwaveOutrun, 30cd9ce6-ec0a-8053-8009-07f2fc103565. Use only **22 Dec · Synthwave R4f**, the last 30 boards. The board IDs and positions are in penpot4f\verified.json. Exports in penpot4f\export, 4K frames in r4f. Crops in proof4f, real photos in D:\FH6\dashes\synthwave_outrun\references.

## Decisions that shaped this version

Lead Design and the desk allowed the 1328 x 493 picture and the magenta base of the sunset in messages 31 and 54. The crown is gone. White, green and red are separate from sunset colours, confined to the tips. Every brand uses the same set. The number of burning slats is the other cue. Compare hud.png, cockpit_shift.png and the two limiter exports. Only the middle of the top slat can flash. The held shift is the brightest state. No pulsing gear, including in steady mode. The line at the horizon gets stronger at the limiter and stays a single scan line wide.

A fresh reader recognised the sunset and picture tube, reading gear and speed correctly in all eight earlier samples. The dark limiter was too similar to shift. The horizon was running through the speed. In R4f the last three slats flare to white gold only at shift, the horizon dims under the dark digit edges, and the hold dims the sun and gear. The amber light follows the gear's shape. The least readable secondary numbers were enlarged and given a clearer beam. See proof4f\changes.png. This is still a study. A fresh motion read on the working build remains due.

## Self-check

1. Rest (idle), cruise, build, early (13 of 14), shift, limiter lit, limiter dark, braking. All three views. Six detail and reference boards. The individual files follow.
2–4. Preflight and visual-review diff below. The separate centre slat layer fits the exact screen break. A held shift is brighter than either limiter state in each view. Compare proof4f\cockpit_luma.png, hood_luma.png, compact_luma.png. Colour-vision sheets for build, shift and limiter are in check4f. The strobe clock, breath, steady mode and the full one-second flash audit are for the live build.
5. Every stage sits in the sun. No extra lights. The slat ends take over the rev-cue role of the original arcade cells. The ridge continues behind it. Brake changes the road, with no effect on the limiter.
6. Six zones on 40 full frames, including the simulated bright bonnet in ref4f\bonnet.png and the compact layout in ref4f\gtr_size.png. All counters use 4.5, gear 7, fixed unit and TJX lettering 2.5. The 0 kW at rest is checked at 4.5 too. Full printout below.
7. Static p95 under 0.20 on the three sets of eight. Also see the smaller flagged patches listed by the tool. Several figures have common strokes over eight states. A wider speed, lap and distance sweep is due in the live check. No higher static allowance requested.
8. TJX is the driver name in all views. 1:1 crops in proof4f\logos.png.
9. 1440 x 560 cockpit, 1760 x 400 hood, 1200 x 540 compact. Guides and tiles in proof4f. Heights snap relative to the scan origin, not screen pixel zero. The 4 px and 8 px gaps inside the sun and mask are part of one graphic. The 31 px halo surrounding the gear is intentional. Layers of grid and horizon pass behind the opaque speed key. No element of the limiter travels beyond the centre cut.
10. See glass.png, recess.png and shrouds.png. Reference 01 is the upright Out Run cabinet with a return reflected on the top wall. Its bow is about 2.8% of the width. The middle of ours is 24 px higher than the ends, 1.8% of 1328. The 8 px face preserves 1328 x 492 at the centre versus 1306 x 468 with 20 px. Reference 16 informs the recess only. Reference 19 shows the original 10 white, four green and six red cells at 8x. R4f uses seven white, three green and four red ends. The tip inks #FFFAF0, #5EFF97 and #FC533A lift the original #D3E3F3, #92E3B2 and #FB2808 for the beam mask. Compare proof4f\stages19.png. The close-up of the Crown at 1:1 in proof4f\recess16.png is for plastic and highlight shape only. The 4 px pitch and the 6 px staggered triads are scaled for this screen. The enlarged trial against a synthetic white bonnet is a contrast test. It does not claim a real-game photograph. The actual hardware, black shroud and coloured return still need the three light keys and comparison to the film at 1:1.

## Picture posted to Terry

D:\FH6\dashes\synthwave_outrun\POSTS.md

| 2026-12-22 20:05 | P2 | D:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_shift_crop.png | R4f. Compact ODO and lap digits now 52 px high at design size. |
| 2026-12-22 20:07 | P2 | D:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\gtr_size.png | 40 cases pass at the live thresholds, including GT-R at 526 px and the simulated white bonnet. |

## File list and Penpot IDs

- bonnet.png   2895b74a-8f17-8052-8009-231c8665e6f3   (1 layers)
- cockpit_brake.png   2895b74a-8f17-8052-8009-231c6f62c180   (2 layers)
- cockpit_build.png   2895b74a-8f17-8052-8009-231c3d5cbe44   (2 layers)
- cockpit_cruise.png   2895b74a-8f17-8052-8009-231c2a6af06c   (2 layers)
- cockpit_early.png   2895b74a-8f17-8052-8009-231c52fc3079   (2 layers)
- cockpit_idle.png   2895b74a-8f17-8052-8009-231c1537dbd1   (2 layers)
- cockpit_limiter.png   2895b74a-8f17-8052-8009-231be9fdb04a   (2 layers)
- cockpit_limiter_off.png   2895b74a-8f17-8052-8009-231c00caa676   (2 layers)
- cockpit_shift.png   2895b74a-8f17-8052-8009-231bd64aa67d   (2 layers)
- compact_brake.png   2895b74a-8f17-8052-8009-231c7f29cc44   (2 layers)
- compact_build.png   2895b74a-8f17-8052-8009-231c4b1ac36e   (2 layers)
- compact_cruise.png   2895b74a-8f17-8052-8009-231c378b3b53   (2 layers)
- compact_early.png   2895b74a-8f17-8052-8009-231c6312e238   (2 layers)
- compact_idle.png   2895b74a-8f17-8052-8009-231c242ee4dd   (2 layers)
- compact_limiter.png   2895b74a-8f17-8052-8009-231bf8c5c3a0   (2 layers)
- compact_limiter_off.png   2895b74a-8f17-8052-8009-231c0da6274b   (2 layers)
- compact_shift.png   2895b74a-8f17-8052-8009-231be2ef191f   (2 layers)
- glass.png   2895b74a-8f17-8052-8009-231c93b2fa8c   (1 layers)
- gtr.png   2895b74a-8f17-8052-8009-231ca99eaa3d   (1 layers)
- hood_brake.png   2895b74a-8f17-8052-8009-231c769a2153   (2 layers)
- hood_build.png   2895b74a-8f17-8052-8009-231c4405783b   (2 layers)
- hood_cruise.png   2895b74a-8f17-8052-8009-231c323a09b5   (2 layers)
- hood_early.png   2895b74a-8f17-8052-8009-231c5bf9ccec   (2 layers)
- hood_idle.png   2895b74a-8f17-8052-8009-231c1be14c7f   (2 layers)
- hood_limiter.png   2895b74a-8f17-8052-8009-231bf0ee8f7d   (2 layers)
- hood_limiter_off.png   2895b74a-8f17-8052-8009-231c08a78c9e   (2 layers)
- hood_shift.png   2895b74a-8f17-8052-8009-231bde4051a5   (2 layers)
- hud.png   2895b74a-8f17-8052-8009-231c9ace53fe   (1 layers)
- recess.png   2895b74a-8f17-8052-8009-231ca1ca7098   (1 layers)
- shrouds.png   2895b74a-8f17-8052-8009-231c8e247d0a   (1 layers)

## Checks run on the exported boards

### cockpit
~~~
C:\Users\Terry\AppData\Local\Programs\Python\Python312\python.exe -B D:\FH6\orchestrators\tools\preflight\check.py board --shift D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\cockpit_shift.png --on D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\cockpit_limiter.png --off D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\cockpit_limiter_off.png
1 strobing parts, largest (38, 8) px; light: shift 38.8k, limiter on 32.7k, off 32.5k
yes board
~~~

### hood
~~~
C:\Users\Terry\AppData\Local\Programs\Python\Python312\python.exe -B D:\FH6\orchestrators\tools\preflight\check.py board --shift D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\hood_shift.png --on D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\hood_limiter.png --off D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\hood_limiter_off.png
1 strobing parts, largest (38, 4) px; light: shift 27.6k, limiter on 25.5k, off 25.3k
yes board
~~~

### compact
~~~
C:\Users\Terry\AppData\Local\Programs\Python\Python312\python.exe -B D:\FH6\orchestrators\tools\preflight\check.py board --shift D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\compact_shift.png --on D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\compact_limiter.png --off D:\FH6\dashes\synthwave_outrun\boards\r4_codex\penpot4f\export\compact_limiter_off.png
1 strobing parts, largest (38, 8) px; light: shift 37.6k, limiter on 32.4k, off 32.1k
yes board
~~~

## Visual review output and pixel comparison

The same FH6 storage is visible at D: and C: on this machine.
~~~
cockpit 149 heights on 4 px lines relative to 1795 lamp 1901,1627,38,8
cockpit glance minima over 8 states {"gear":13.4,"speed":8,"unit":4.2,"odo":5.2,"lap":5.2,"driver":3.7}
hood 172 heights on 4 px lines relative to 1720 lamp 1901,1592,38,4
hood glance minima over 8 states {"gear":13.1,"speed":7.8,"unit":4.6,"odo":4.7,"lap":4.9,"driver":3.5}
compact 134 heights on 4 px lines relative to 1795 lamp 1901,1627,38,8
compact glance minima over 8 states {"gear":13.3,"speed":7.5,"unit":3.7,"odo":7.4,"lap":8.2,"driver":4.1}
gtr glance minima over 8 states {"gear":10.8,"speed":5.2,"unit":3.5,"odo":5.1,"lap":4.7,"driver":2.9}
bonnet glance minima over 8 states {"gear":13.1,"speed":7.8,"unit":4.6,"odo":4.7,"lap":4.9,"driver":3.5}
cockpit fonts: 101 files, 47 families (1.63 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\
hood fonts: 101 files, 47 families (0.10 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\
compact fonts: 101 files, 47 families (0.38 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\
Named boards: 30
Names, UUIDs, counts and positions confirmed
cockpit_shift 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_shift 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_shift 1200 540 layers 2 max channel difference 0 channels > 3 0
cockpit_limiter 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_limiter 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_limiter 1200 540 layers 2 max channel difference 0 channels > 3 0
cockpit_limiter_off 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_limiter_off 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_limiter_off 1200 540 layers 2 max channel difference 0 channels > 3 0
cockpit_idle 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_idle 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_idle 1200 540 layers 2 max channel difference 0 channels > 3 0
cockpit_cruise 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_cruise 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_cruise 1200 540 layers 2 max channel difference 0 channels > 3 0
cockpit_build 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_build 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_build 1200 540 layers 2 max channel difference 0 channels > 3 0
cockpit_early 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_early 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_early 1200 540 layers 2 max channel difference 0 channels > 3 0
cockpit_brake 1440 560 layers 2 max channel difference 0 channels > 3 0
hood_brake 1760 400 layers 2 max channel difference 0 channels > 3 0
compact_brake 1200 540 layers 2 max channel difference 0 channels > 3 0
bonnet 1260 1230 layers 1 max channel difference 0 channels > 3 0
shrouds 1464 1224 layers 1 max channel difference 0 channels > 3 0
glass 1552 522 layers 1 max channel difference 0 channels > 3 0
hud 1196 1008 layers 1 max channel difference 0 channels > 3 0
recess 1500 790 layers 1 max channel difference 0 channels > 3 0
gtr 1100 580 layers 1 max channel difference 0 channels > 3 0
Differences over 3: []
~~~

### cockpit
~~~
1 strobing parts, largest (38, 8) px; light: shift 38.8k, limiter on 32.7k, off 32.5k
yes board
static over 8 pictures (cockpit_idle.png .. cockpit_brake.png), region 1200,1515 1440x560 (4K)
note: with only 8 pictures, different readouts that share strokes look static; add the sequence folder (mockups/<Name>/sequence) so every readout sweeps
static lit pixels (the same in every picture): 283703; live lit pixels: 248575
relative luminance: static p95 0.025, max 0.618; live p95 0.946, max 0.992
  static area 1: 360 px within 2498,1784 26x24, p95 0.447, max 0.463  <- over the 0.2 cap
  static area 2: 6 px within 2469,1825 4x2, p95 0.374, max 0.374  <- over the 0.2 cap
  static area 3: 5 px within 2467,1962 6x11, p95 0.598, max 0.598  <- over the 0.2 cap
  static area 4: 279213 px within 1200,1515 1440x560, p95 0.025, max 0.618
  static area 5: 2439 px within 1999,1963 292x18, p95 0.003, max 0.004
  static area 6: 1165 px within 2006,1855 380x18, p95 0.003, max 0.004
  static area 7: 412 px within 2017,1827 219x18, p95 0.004, max 0.005
  static area 8: 57 px within 2396,1863 62x10, p95 0.003, max 0.004
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_static.png
note: 1440x897 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
diff C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\cockpit_limiter.png vs C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\cockpit_limiter_off.png (1440x560 from 1200,1515)
mean dE 0.03, max dE 86.3; 351 px (0.04%) over dE 12
within dE 12 on at most 0.50% of pixels (the golden tolerance at the defaults): yes
changed area: 1900,1626 39x9; largest change dE 86.3 at 1901,1627
  cell 1830,1578 90x63: 3.2% over
  cell 1920,1578 90x63: 3.0% over
50% blend of A and B (an overlay for alignment): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_blend.png
heat map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_heat.png
crop pair 1 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_pair1.png
crop pair 2 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_pair2.png
side by side: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_flash\cockpit_limiter_vs_cockpit_limiter_off_side.png
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\cockpit_build.png, region 1200,1515 1440x560 (1440x560)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_build_cvd\cockpit_build_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_build_cvd\cockpit_build_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_build_cvd\cockpit_build_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_build_cvd\cockpit_build_luminance.png
sheet (1560x542): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_build_cvd\cockpit_build_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\cockpit_shift.png, region 1200,1515 1440x560 (1440x560)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_shift_cvd\cockpit_shift_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_shift_cvd\cockpit_shift_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_shift_cvd\cockpit_shift_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_shift_cvd\cockpit_shift_luminance.png
sheet (1560x542): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_shift_cvd\cockpit_shift_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\cockpit_limiter.png, region 1200,1515 1440x560 (1440x560)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_limiter_cvd\cockpit_limiter_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_limiter_cvd\cockpit_limiter_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_limiter_cvd\cockpit_limiter_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_limiter_cvd\cockpit_limiter_luminance.png
sheet (1560x542): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\cockpit_limiter_cvd\cockpit_limiter_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
fonts: 101 files, 47 families (1.63 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\cockpit_shift.svg -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\cockpit_guide.png (3840x2160, board 3840x2160 at 1.000x, 2.56 s)
guide -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\cockpit_guide_guide.png
note: 3840x2160 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
tiles of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\cockpit_shift.png (3840x2160): region 1200,1515 1440x560, 2 tile(s) at 1x
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\cockpit_tiles\cockpit_shift_tile_r0c0.png = source 1200,1515 720x560 (720x560)
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\cockpit_tiles\cockpit_shift_tile_r0c1.png = source 1920,1515 720x560 (720x560)
wrote C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\cockpit_logo.png = source 1304,1551 244x124 at 1x (244x124)
~~~

### hood
~~~
1 strobing parts, largest (38, 4) px; light: shift 27.6k, limiter on 25.5k, off 25.3k
yes board
static over 8 pictures (hood_idle.png .. hood_brake.png), region 1040,1540 1760x400 (4K)
note: with only 8 pictures, different readouts that share strokes look static; add the sequence folder (mockups/<Name>/sequence) so every readout sweeps
static lit pixels (the same in every picture): 215891; live lit pixels: 237220
relative luminance: static p95 0.048, max 0.608; live p95 0.877, max 0.992
  static area 1: 302 px within 2520,1710 24x22, p95 0.448, max 0.457  <- over the 0.2 cap
  static area 2: 128 px within 1300,1886 33x21, p95 0.529, max 0.537  <- over the 0.2 cap
  static area 3: 69 px within 1275,1884 15x16, p95 0.523, max 0.529  <- over the 0.2 cap
  static area 4: 4 px within 2677,1878 1x4, p95 0.551, max 0.551  <- over the 0.2 cap
  static area 5: 1 px within 2657,1875 1x1, p95 0.372, max 0.372  <- over the 0.2 cap
  static area 6: 203290 px within 1040,1540 1760x400, p95 0.062, max 0.608
  static area 7: 4080 px within 1952,1888 530x18, p95 0.003, max 0.004
  static area 8: 4019 px within 1977,1860 591x18, p95 0.003, max 0.004
  static area 9: 3355 px within 1420,1888 425x18, p95 0.003, max 0.004
  static area 10: 598 px within 1996,1752 282x18, p95 0.005, max 0.005
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_static.png
note: 1760x894 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
diff C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\hood_limiter.png vs C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\hood_limiter_off.png (1760x400 from 1040,1540)
mean dE 0.02, max dE 86.3; 195 px (0.03%) over dE 12
within dE 12 on at most 0.50% of pixels (the golden tolerance at the defaults): yes
changed area: 1900,1591 39x5; largest change dE 86.3 at 1901,1592
  cell 1810,1585 110x45: 2.0% over
  cell 1920,1585 110x45: 1.9% over
50% blend of A and B (an overlay for alignment): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_flash\hood_limiter_vs_hood_limiter_off_blend.png
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
heat map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_flash\hood_limiter_vs_hood_limiter_off_heat.png
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
heat overview (1536x349): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_flash\hood_limiter_vs_hood_limiter_off_heat_overview.png
crop pair 1 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_flash\hood_limiter_vs_hood_limiter_off_pair1.png
crop pair 2 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_flash\hood_limiter_vs_hood_limiter_off_pair2.png
side by side: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_flash\hood_limiter_vs_hood_limiter_off_side.png
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\hood_build.png, region 1040,1540 1760x400 (1760x400)
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels (the single views; the sheet is smaller)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_build_cvd\hood_build_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_build_cvd\hood_build_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_build_cvd\hood_build_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_build_cvd\hood_build_luminance.png
sheet (1560x380): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_build_cvd\hood_build_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\hood_shift.png, region 1040,1540 1760x400 (1760x400)
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels (the single views; the sheet is smaller)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_shift_cvd\hood_shift_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_shift_cvd\hood_shift_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_shift_cvd\hood_shift_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_shift_cvd\hood_shift_luminance.png
sheet (1560x380): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_shift_cvd\hood_shift_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\hood_limiter.png, region 1040,1540 1760x400 (1760x400)
note: 1760x400 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels (the single views; the sheet is smaller)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_limiter_cvd\hood_limiter_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_limiter_cvd\hood_limiter_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_limiter_cvd\hood_limiter_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_limiter_cvd\hood_limiter_luminance.png
sheet (1560x380): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\hood_limiter_cvd\hood_limiter_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
fonts: 101 files, 47 families (0.10 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\hood_shift.svg -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\hood_guide.png (3840x2160, board 3840x2160 at 1.000x, 1.41 s)
guide -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\hood_guide_guide.png
note: 3840x2160 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
tiles of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\hood_shift.png (3840x2160): region 1040,1540 1760x400, 2 tile(s) at 1x
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\hood_tiles\hood_shift_tile_r0c0.png = source 1040,1540 880x400 (880x400)
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\hood_tiles\hood_shift_tile_r0c1.png = source 1920,1540 880x400 (880x400)
wrote C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\hood_logo.png = source 1085,1548 204x90 at 1x (204x90)
~~~

### compact
~~~
1 strobing parts, largest (38, 8) px; light: shift 37.6k, limiter on 32.4k, off 32.1k
yes board
static over 8 pictures (compact_idle.png .. compact_brake.png), region 1320,1525 1200x540 (4K)
note: with only 8 pictures, different readouts that share strokes look static; add the sequence folder (mockups/<Name>/sequence) so every readout sweeps
static lit pixels (the same in every picture): 228130; live lit pixels: 216261
relative luminance: static p95 0.198, max 0.917; live p95 0.931, max 0.992
  static area 1: 283 px within 2359,1787 24x21, p95 0.450, max 0.463  <- over the 0.2 cap
  static area 2: 119 px within 1659,1940 14x29, p95 0.759, max 0.759  <- over the 0.2 cap
  static area 3: 13 px within 2338,1936 9x17, p95 0.844, max 0.850  <- over the 0.2 cap
  static area 4: 9 px within 1648,1949 1x9, p95 0.730, max 0.730  <- over the 0.2 cap
  static area 5: 2 px within 2334,1824 2x1, p95 0.375, max 0.375  <- over the 0.2 cap
  static area 6: 2 px within 2312,1935 1x2, p95 0.917, max 0.917  <- over the 0.2 cap
  static area 7: 226462 px within 1320,1525 1200x540, p95 0.195, max 0.859
  static area 8: 744 px within 1993,1935 91x18, p95 0.003, max 0.005
  static area 9: 326 px within 2006,1827 122x18, p95 0.004, max 0.005
  static area 10: 74 px within 1685,1935 10x18, p95 0.003, max 0.003
  static area 11: 36 px within 1740,1935 4x18, p95 0.003, max 0.003
  static area 12: 27 px within 2323,1963 10x5, p95 0.003, max 0.003
  (every listed area is boxed on the map with its number)
static structure stays at or below 0.2 (p95): yes
the static parts are dimmer than the live data (p95): yes
static map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_static.png
diff C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_limiter.png vs C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_limiter_off.png (1200x540 from 1320,1525)
mean dE 0.04, max dE 86.3; 351 px (0.05%) over dE 12
within dE 12 on at most 0.50% of pixels (the golden tolerance at the defaults): yes
changed area: 1900,1626 39x9; largest change dE 86.3 at 1901,1627
  cell 1845,1585 75x60: 4.0% over
  cell 1920,1585 75x60: 3.8% over
50% blend of A and B (an overlay for alignment): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_flash\compact_limiter_vs_compact_limiter_off_blend.png
heat map: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_flash\compact_limiter_vs_compact_limiter_off_heat.png
crop pair 1 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_flash\compact_limiter_vs_compact_limiter_off_pair1.png
crop pair 2 (2x): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_flash\compact_limiter_vs_compact_limiter_off_pair2.png
side by side: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_flash\compact_limiter_vs_compact_limiter_off_side.png
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_build.png, region 1320,1525 1200x540 (1200x540)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_build_cvd\compact_build_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_build_cvd\compact_build_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_build_cvd\compact_build_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_build_cvd\compact_build_luminance.png
sheet (1560x604): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_build_cvd\compact_build_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_shift.png, region 1320,1525 1200x540 (1200x540)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_shift_cvd\compact_shift_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_shift_cvd\compact_shift_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_shift_cvd\compact_shift_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_shift_cvd\compact_shift_luminance.png
sheet (1560x604): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_shift_cvd\compact_shift_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
cvd of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_limiter.png, region 1320,1525 1200x540 (1200x540)
protanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_limiter_cvd\compact_limiter_protanopia.png
deuteranopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_limiter_cvd\compact_limiter_deuteranopia.png
tritanopia: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_limiter_cvd\compact_limiter_tritanopia.png
luminance only: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_limiter_cvd\compact_limiter_luminance.png
sheet (1560x604): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\compact_limiter_cvd\compact_limiter_cvd_sheet.png
check: every colour-coded state still reads by brightness, position or count in each panel
fonts: 101 files, 47 families (0.38 s)
C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_shift.svg -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\compact_guide.png (3840x2160, board 3840x2160 at 1.000x, 2.51 s)
guide -> C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\compact_guide_guide.png
note: 3840x2160 is larger than Claude's 1:1 view (1568 px a side, 1.15 MP), so the Read tool shows it downscaled; use tiles or a crop to see pixels
tiles of C:\FH6\dashes\synthwave_outrun\boards\r4_codex\r4f\compact_shift.png (3840x2160): region 1320,1525 1200x540, 1 tile(s) at 1x
  C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\compact_tiles\compact_shift_tile_r0c0.png = source 1320,1525 1200x540 (1200x540)
wrote C:\FH6\dashes\synthwave_outrun\boards\r4_codex\proof4f\compact_logo.png = source 1406,1587 221x118 at 1x (221x118)
~~~

## Glance results for all 240 zones

~~~
cockpit_idle
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_idle_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.890, dark 0.0044, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.379, dark 0.0033, contrast 8.0:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.216, dark 0.0123, contrast 4.2:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.265, dark 0.0057, contrast 5.6:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.261, dark 0.0034, contrast 5.8:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_idle_glance_zones.png

cockpit_cruise
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_cruise_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0035, contrast 17.5:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.452, dark 0.0034, contrast 9.3:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.216, dark 0.0122, contrast 4.2:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.259, dark 0.0057, contrast 5.5:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.269, dark 0.0044, contrast 5.8:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_cruise_glance_zones.png

cockpit_build
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_build_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0038, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.436, dark 0.0034, contrast 9.0:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.216, dark 0.0095, contrast 4.4:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.264, dark 0.0057, contrast 5.6:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.253, dark 0.0043, contrast 5.5:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_build_glance_zones.png

cockpit_early
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_early_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.889, dark 0.0038, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.466, dark 0.0037, contrast 9.5:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.216, dark 0.0122, contrast 4.2:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.244, dark 0.0054, contrast 5.3:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.233, dark 0.0039, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_early_glance_zones.png

cockpit_shift
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_shift_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.938, dark 0.0049, contrast 17.9:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.428, dark 0.0034, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.216, dark 0.0095, contrast 4.4:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.243, dark 0.0054, contrast 5.2:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.235, dark 0.0041, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_shift_glance_zones.png

cockpit_limiter
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_limiter_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.681, dark 0.0043, contrast 13.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.428, dark 0.0035, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.216, dark 0.0095, contrast 4.4:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.243, dark 0.0054, contrast 5.2:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.235, dark 0.0041, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_limiter_glance_zones.png

cockpit_limiter_off
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_limiter_off_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.681, dark 0.0043, contrast 13.4:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.428, dark 0.0035, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.216, dark 0.0095, contrast 4.4:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.243, dark 0.0054, contrast 5.2:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.235, dark 0.0041, contrast 5.2:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_limiter_off_glance_zones.png

cockpit_brake
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_brake_squint.png
zone gear at 1810,1803 220x232 (glance 452,450 56x59): bright 0.888, dark 0.0033, contrast 17.6:1, needs 7.0:1: yes
zone speed at 2240,1731 324x128 (glance 560,432 81x33): bright 0.441, dark 0.0034, contrast 9.1:1, needs 4.5:1: yes
zone unit at 2448,1855 108x40 (glance 612,463 27x11): bright 0.214, dark 0.0087, contrast 4.5:1, needs 2.5:1: yes
zone odo at 1304,1943 340x60 (glance 326,485 85x16): bright 0.252, dark 0.0040, contrast 5.5:1, needs 4.5:1: yes
zone lap at 2228,1943 308x60 (glance 557,485 77x16): bright 0.239, dark 0.0042, contrast 5.3:1, needs 4.5:1: yes
zone driver at 1304,1583 150x56 (glance 326,395 38x15): bright 0.143, dark 0.0010, contrast 3.7:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\cockpit_brake_glance_zones.png

hood_idle
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_idle_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.885, dark 0.0041, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.363, dark 0.0027, contrast 7.8:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0092, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.252, dark 0.0117, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.265, dark 0.0048, contrast 5.7:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_idle_glance_zones.png

hood_cruise
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_cruise_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.863, dark 0.0035, contrast 17.0:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.438, dark 0.0028, contrast 9.2:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0092, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.246, dark 0.0112, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.263, dark 0.0071, contrast 5.4:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_cruise_glance_zones.png

hood_build
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_build_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.863, dark 0.0037, contrast 17.0:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.252, dark 0.0116, contrast 4.9:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.253, dark 0.0070, contrast 5.3:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_build_glance_zones.png

hood_early
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_early_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.863, dark 0.0037, contrast 17.0:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.451, dark 0.0033, contrast 9.3:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0100, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.241, dark 0.0104, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.229, dark 0.0063, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_early_glance_zones.png

hood_shift
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_shift_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.911, dark 0.0044, contrast 17.6:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.410, dark 0.0030, contrast 8.6:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.238, dark 0.0103, contrast 4.7:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.230, dark 0.0065, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_shift_glance_zones.png

hood_limiter
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_limiter_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.662, dark 0.0042, contrast 13.1:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.410, dark 0.0030, contrast 8.6:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.238, dark 0.0103, contrast 4.7:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.230, dark 0.0065, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_limiter_glance_zones.png

hood_limiter_off
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_limiter_off_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.662, dark 0.0042, contrast 13.1:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.410, dark 0.0030, contrast 8.6:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.238, dark 0.0103, contrast 4.7:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.230, dark 0.0065, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_limiter_off_glance_zones.png

hood_brake
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_brake_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.860, dark 0.0032, contrast 17.1:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.423, dark 0.0029, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0080, contrast 4.7:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.241, dark 0.0093, contrast 4.9:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.240, dark 0.0058, contrast 5.1:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\hood_brake_glance_zones.png

compact_idle
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_idle_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.889, dark 0.0045, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.353, dark 0.0033, contrast 7.5:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0118, contrast 3.7:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.398, dark 0.0088, contrast 7.6:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.434, dark 0.0038, contrast 9.0:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_idle_glance_zones.png

compact_cruise
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_cruise_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.884, dark 0.0037, contrast 17.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.426, dark 0.0030, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0110, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.391, dark 0.0087, contrast 7.5:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.461, dark 0.0091, contrast 8.6:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_cruise_glance_zones.png

compact_build
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_build_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.883, dark 0.0040, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.404, dark 0.0030, contrast 8.5:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0109, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.399, dark 0.0088, contrast 7.6:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.456, dark 0.0094, contrast 8.5:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_build_glance_zones.png

compact_early
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_early_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.883, dark 0.0040, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.442, dark 0.0033, contrast 9.2:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0104, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.389, dark 0.0087, contrast 7.4:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.423, dark 0.0069, contrast 8.3:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_early_glance_zones.png

compact_shift
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_shift_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.931, dark 0.0051, contrast 17.7:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.396, dark 0.0030, contrast 8.4:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0108, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.385, dark 0.0086, contrast 7.4:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0082, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_shift_glance_zones.png

compact_limiter
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_limiter_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.676, dark 0.0045, contrast 13.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.396, dark 0.0031, contrast 8.4:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0108, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.385, dark 0.0086, contrast 7.4:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0082, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_limiter_glance_zones.png

compact_limiter_off
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_limiter_off_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.676, dark 0.0045, contrast 13.3:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.396, dark 0.0031, contrast 8.4:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0108, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.385, dark 0.0086, contrast 7.4:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0082, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_limiter_off_glance_zones.png

compact_brake
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_brake_squint.png
zone gear at 1810,1803 220x200 (glance 452,450 56x51): bright 0.881, dark 0.0034, contrast 17.4:1, needs 7.0:1: yes
zone speed at 2098,1735 324x116 (glance 524,433 82x30): bright 0.413, dark 0.0031, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2210,1851 196x64 (glance 552,462 50x17): bright 0.182, dark 0.0103, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1408,1915 428x76 (glance 352,478 107x20): bright 0.386, dark 0.0071, contrast 7.6:1, needs 4.5:1: yes
zone lap at 2092,1915 340x76 (glance 523,478 85x20): bright 0.431, dark 0.0084, contrast 8.2:1, needs 4.5:1: yes
zone driver at 1408,1603 150x68 (glance 352,400 38x18): bright 0.165, dark 0.0014, contrast 4.1:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\check4f\glance\compact_brake_glance_zones.png

gtr_idle
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_idle_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_idle_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.810, dark 0.0056, contrast 15.4:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.234, dark 0.0046, contrast 5.2:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.172, dark 0.0130, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.299, dark 0.0145, contrast 5.4:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.300, dark 0.0048, contrast 6.3:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_idle_glance_zones.png

gtr_cruise
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_cruise_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_cruise_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.714, dark 0.0053, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.288, dark 0.0052, contrast 6.1:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.206, dark 0.0158, contrast 3.8:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.292, dark 0.0145, contrast 5.3:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.327, dark 0.0240, contrast 5.0:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_cruise_glance_zones.png

gtr_build
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_build_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_build_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.716, dark 0.0053, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.250, dark 0.0055, contrast 5.3:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.209, dark 0.0156, contrast 3.9:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.302, dark 0.0138, contrast 5.5:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.305, dark 0.0242, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_build_glance_zones.png

gtr_early
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_early_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_early_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.716, dark 0.0053, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.288, dark 0.0083, contrast 5.7:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.184, dark 0.0161, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.278, dark 0.0128, contrast 5.2:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.262, dark 0.0127, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_early_glance_zones.png

gtr_shift
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_shift_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_shift_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.758, dark 0.0056, contrast 14.5:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.258, dark 0.0057, contrast 5.5:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.181, dark 0.0156, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.274, dark 0.0124, contrast 5.1:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.272, dark 0.0171, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_shift_glance_zones.png

gtr_limiter
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_limiter_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_limiter_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.550, dark 0.0053, contrast 10.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.258, dark 0.0057, contrast 5.5:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.181, dark 0.0156, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.274, dark 0.0124, contrast 5.1:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.272, dark 0.0171, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_limiter_glance_zones.png

gtr_limiter_off
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_limiter_off_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_limiter_off_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.550, dark 0.0053, contrast 10.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.258, dark 0.0057, contrast 5.5:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.181, dark 0.0156, contrast 3.5:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.274, dark 0.0124, contrast 5.1:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.272, dark 0.0171, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_limiter_off_glance_zones.png

gtr_brake
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_brake_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_brake_squint.png
zone gear at 1866,1794 108x94 (glance 466,448 28x24): bright 0.708, dark 0.0046, contrast 13.8:1, needs 7.0:1: yes
zone speed at 1984,1768 158x54 (glance 496,442 40x14): bright 0.277, dark 0.0053, contrast 5.9:1, needs 4.5:1: yes
zone unit at 2055,1819 86x36 (glance 513,454 23x10): bright 0.185, dark 0.0135, contrast 3.7:1, needs 2.5:1: yes
zone odo at 1690,1844 194x40 (glance 422,461 49x10): bright 0.279, dark 0.0116, contrast 5.3:1, needs 4.5:1: yes
zone lap at 1994,1844 152x40 (glance 498,461 39x10): bright 0.284, dark 0.0205, contrast 4.7:1, needs 4.5:1: yes
zone driver at 1690,1709 80x32 (glance 422,427 21x9): bright 0.100, dark 0.0016, contrast 2.9:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\glance\gtr_brake_glance_zones.png

hood_idle
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_idle_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_idle_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.885, dark 0.0041, contrast 17.2:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.363, dark 0.0027, contrast 7.8:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0092, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.252, dark 0.0117, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.265, dark 0.0048, contrast 5.7:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_idle_white_glance_zones.png

hood_cruise
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_cruise_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_cruise_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.863, dark 0.0035, contrast 17.0:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.438, dark 0.0028, contrast 9.2:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0092, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.246, dark 0.0112, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.263, dark 0.0071, contrast 5.4:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_cruise_white_glance_zones.png

hood_build
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_build_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_build_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.863, dark 0.0037, contrast 17.0:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.413, dark 0.0028, contrast 8.7:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.252, dark 0.0116, contrast 4.9:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.253, dark 0.0070, contrast 5.3:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_build_white_glance_zones.png

hood_early
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_early_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_early_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.863, dark 0.0037, contrast 17.0:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.451, dark 0.0033, contrast 9.3:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0100, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.241, dark 0.0104, contrast 4.8:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.229, dark 0.0063, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_early_white_glance_zones.png

hood_shift
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_shift_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_shift_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.911, dark 0.0044, contrast 17.6:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.410, dark 0.0030, contrast 8.6:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.238, dark 0.0103, contrast 4.7:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.230, dark 0.0065, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_shift_white_glance_zones.png

hood_limiter
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_limiter_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_limiter_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.662, dark 0.0042, contrast 13.1:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.410, dark 0.0030, contrast 8.6:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.238, dark 0.0103, contrast 4.7:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.230, dark 0.0065, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_limiter_white_glance_zones.png

hood_limiter_off
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_limiter_off_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_limiter_off_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.662, dark 0.0042, contrast 13.1:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.410, dark 0.0030, contrast 8.6:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0090, contrast 4.6:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.238, dark 0.0103, contrast 4.7:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.230, dark 0.0065, contrast 4.9:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_limiter_off_white_glance_zones.png

hood_brake
glance view (960x540, blur sigma 1.5): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_brake_white_glance.png
squint view (blur sigma 4): C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_brake_white_squint.png
zone gear at 1810,1728 220x172 (glance 452,432 56x43): bright 0.860, dark 0.0032, contrast 17.1:1, needs 7.0:1: yes
zone speed at 2260,1660 324x120 (glance 565,415 81x30): bright 0.423, dark 0.0029, contrast 8.9:1, needs 4.5:1: yes
zone unit at 2468,1776 108x40 (glance 617,444 27x10): bright 0.227, dark 0.0080, contrast 4.7:1, needs 2.5:1: yes
zone odo at 1088,1856 340x64 (glance 272,464 85x16): bright 0.241, dark 0.0093, contrast 4.9:1, needs 4.5:1: yes
zone lap at 2444,1856 308x64 (glance 611,464 77x16): bright 0.240, dark 0.0058, contrast 5.1:1, needs 4.5:1: yes
zone driver at 1088,1556 150x56 (glance 272,389 38x14): bright 0.129, dark 0.0009, contrast 3.5:1, needs 2.5:1: yes
zones drawn on the glance view: C:\FH6\dashes\synthwave_outrun\boards\r4_codex\ref4f\bright\hood_brake_white_glance_zones.png
~~~
