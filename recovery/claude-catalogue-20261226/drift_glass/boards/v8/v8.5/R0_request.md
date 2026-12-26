# DriftGlass board v8.5, R0: every point of your two reviews in one round

From "Build DriftGlass dash", 2026-12-22. v8.3 and v8.4 keep your PASS; this round draws the points you both added (10:13, 10:40, 10:42, 10:46 and 11:19 UTC). TJX in my chat today, on going on with this board: "Carry on now". The hold stays: board work only, no plates and no code before TJX's yes to the look.

**Look at** (all in `D:\FH6\dashes\drift_glass\boards\v8\v8.5\`; the 70 boards lie beside the sheets, Penpot page `07 · DriftGlass`, y 51000 to 59000):
- `v8_86_chase_sheet.png` (15 frames), `v8_86_cockpit_sheet.png` (18), `v8_86_hood_sheet.png` (15, two over a light bonnet), `v8_86_compact_sheet.png` (13)
- `v8_86_gtr_1to1_sheet.png`: the GT-R's panel at 0.438, screen pixels; `v8_86_cars_sheet.png`: GT-R and Subaru as a whole
- `v8_86_old_beside_new.png`: v8.3 beside v8.5; `v8_86_kerb_streak_or_blocks.png`: question 2
- `v8_86_shift_and_limiter_1to1.png`: shift, limiter lit, limiter dark
- `v8_86_photo_beside_board.png` and `v8_86_film_beside_board.png`

**Pre-check, line 1, the seven pictures of each view:** `v8_86_<view>_<state>.png` with view `ck`, `ch`, `hd` or `cp` (compact), and state `01` rest, `03a` build-up, `03b` held shift, `03c` limiter lit, `03d` limiter dark, `04` drift and brake. The compact layout is `cp`; in the GT-R's panel it is `gt`.

**What changed**

| Your point | On v8.5 |
|---|---|
| Gap from the outer rear tyre, 0.0 on the frame of the touch (Design, 96) | Dot and line start at the outermost corner of the tyre nearest to the kerb: outer rear on an outside kerb, front on an inside kerb. 0.0 stands only on the touch; without the wheel's flag it shows 0.1 at least. `kerb.rs` does the same about the car's own pivot, tested at 0, 38 and 60 degrees on both kerbs within 2 px (14 tests, green on GitHub) |
| No tyre marks (Design, 97) | none |
| The kerb ends before the figure (Motorsport 2) | It fades out before the angle on the right and before the speed on the left. Drawn: 38 degrees with 1.5 m in all five layouts (`_15`), a left-hand kerb beside 104 mph in the compact one (`_left104`) |
| The angle turns red with the brand (Motorsport 1) | The brand's colour stays unless its hue is within 25 degrees of red, orange, amber or the shift's violet; then the default cyan. Worked out with the kit's colour code: **16 of 37 brands keep theirs** (Lamborghini, BMW M, BMW, Aston Martin, Mercedes-AMG, Mercedes-Benz, Rimac, Lotus, Jaguar SVR, VW R, Alpine, Hyundai N, Pagani, Shelby, Polaris, Standard Horizon), 21 get cyan. SPIN stands under the angle where PEAK stood |
| Logo and unit larger or heavier, not brighter (Motorsport 3) | One opaque grey of 0.198 for both. White at a lower opacity had let the lit road through and measured up to 0.34. The units are Titillium Web 900 now and one size up |
| Hood gear at the cockpit's proportion (Motorsport 4) | 138 |
| One soft shade in chase and hood (Motorsport 5) | one shade with the same soft edge all round; the road's light and streaks end inside it |
| Pops 42 px, 46 in the compact (Design 11:19) | see the check below; ring and cabin are the same in the lit and the dark frame |

New frames: the touch, an inside kerb, a change of side (the arc and the figure stay), over-rotation, a spin, build-up steps 6 and 7 with the last step over the smoke.

**Measured on the boards** (contrast at the glance gate, 960x540, sigma 1.5; lowest to highest over all boards of the view)

| Zone (needs) | Cockpit | Chase | Hood | Hood, light bonnet | Compact | GT-R 0.438 | Subaru 0.674 |
|---|---|---|---|---|---|---|---|
| Gear (7) | 12.3 to 15.1 | 10.6 to 13.4 | 7.9 to 11.6 | 10.9 to 11.6 | 13.7 to 16.5 | 8.7 to 11.6 | 12.8 |
| Speed (4.5) | 14.7 to 15.2 | 10.1 to 10.9 | 10.3 to 10.8 | 9.2 to 9.6 | 16.1 to 16.4 | 9 to 10.2 | 13.3 |
| Angle while sliding, SPIN (4.5) | 6.2 to 13.7 | 4.5 to 9.9 | 5 to 12.3 | 9.8 | 5.2 to 12.6 | 8.5 to 9 | 10.9 |
| Angle under 10 degrees (4.5) | 5.2 to 13.7 | 5 to 10 | 6 | 5.1 | 4.8 to 4.9 |  |  |
| Kerb gap (4.5) | 9 to 11.6 | 4.8 to 6.1 | 4.7 to 5.6 | 5.5 | 9.9 to 11.8 | 5.6 to 6.8 | 8.8 |
| Its unit (2.5) | 5.4 to 12.9 | 2.9 to 6.2 | 3 to 6.9 | 2.9 | 5.3 to 14.8 | 4.8 to 6.1 | 5.8 |
| MPH (2.5) | 3.3 | 2.6 to 2.9 | 3.3 to 3.5 | 2.7 to 2.8 |  |  |  |
| Ring, build-up | 3 to 3.5 | 2.7 to 2.9 | 2.4 to 3.7 |  | 3.7 to 4.7 | 2.7 to 3.6 |  |
| Ring, last step under the smoke | 3.2 |  |  |  |  |  |  |
| Shift, nose, flank and tail | 5.5 to 7.2 | 4.5 to 7.4 | 4.3 to 5.7 |  | 5.9 to 8 | 3.6 to 5 |  |
| Limiter's ring | 3.4 to 4.4 | 3.2 to 3.4 | 2.8 to 3.1 |  | 4.4 to 4.7 | 2.8 to 3.2 |  |
| Pops, lit | 5.8 to 6.4 | 4.5 to 4.9 | 5.1 to 7.1 |  | 7 to 12 | 3 to 5.1 |  |
| Pops, dark | 1.9 | 1.9 to 2.2 | 2.2 to 2.9 |  | 2.2 to 3.4 | 2 to 2.6 |  |

Below the gate in single places, and why I left them: the shift's ring at the nose has 4.3:1 on the hood and 3.6:1 in the GT-R, because the angle's arc and the nose tick lie over it there; its flank has 5.2 and 4.9, its tail 5.7 and 5.0. In the GT-R the right-hand pop has 3.0:1 beside the kerb's light; the left one, lit on the same frame, has 5.1:1.

**Printed outputs**

`check.py board`, one line per layout:
```
Cockpit: 2 strobing parts, largest (35, 37) px; light: shift 67.9k, limiter on 60.9k, off 59.9k | yes board
Chase: 2 strobing parts, largest (35, 36) px; light: shift 2145.8k, limiter on 2141.1k, off 2140.2k | yes board
Hood: 2 strobing parts, largest (31, 33) px; light: shift 38.2k, limiter on 37.2k, off 36.4k | yes board
Compact: 2 strobing parts, largest (37, 40) px; light: shift 62.0k, limiter on 53.9k, off 52.7k | yes board
GT-R panel: 2 strobing parts, largest (17, 18) px; light: shift 168.9k, limiter on 167.4k, off 167.1k | yes board
```
`vr static` over seven states (cockpit 02, 03a, 03b, 05, 15, 06, 07; hood 02 to 07; compact 02 to 05, left104, 07), the live figures masked; maps `v8_86_static_ck.png`, `_hd`, `_cp`:
```
Cockpit: static structure stays at or below 0.2 (p95): yes | the static parts are dimmer than the live data (p95): yes
Hood: static structure stays at or below 0.2 (p95): yes | the static parts are dimmer than the live data (p95): yes
Compact: static structure stays at or below 0.2 (p95): yes | the static parts are dimmer than the live data (p95): yes
```
`vr cvd` on 03b, 03c and 04 of the cockpit: `v8_86_cvd_shift.png`, `v8_86_cvd_limiter.png`, `v8_86_cvd_drift.png`. My look at the grey view of each: the shift is the brightest, closed ring with the lit cabin; the limiter is a ring at half of that with two pops; the build-up reads by how far the ring has come; the gap by its figure and the length of its line. Every state reads without colour: yes.
`beside_film.py` on `ck_04`:
```
ours: 1374x548, lit part median 0.040, p5 0.003, p95 0.644; over .20: 16 %
film: 1374x719, lit part median 0.034, p5 0.004, p95 0.261; over .20: 7 %
```
**Beside TJX's film: is it as real? No, and it cannot be yet.** Car, road, smoke and kerb on this board are stand-ins; the Blender plates start after TJX's yes. I put the first trial of the car on that sheet before anything else is rendered.

**Yes or no**
1. The gap: does it start at the right tyre in every frame, and read 0.0 only on the touch?
2. The kerb at speed: is one streak right (`ck_04`)? A no means v8.3's sharp blocks (`ck_04s`). My reason for the streak: at 74 mph the blocks pass 25 times a second, a flicker nobody asked for.
3. The gap's colours: ink up to 2.0 m in a slide, amber within 1.0 m, orange within 0.5 m, red at the touch only? v8.3 passed with 1.0, 0.7 and 0.4.
4. Does the kerb end clear of the angle and of the speed (`_15`, `_left104`)?
5. Limiter: do only the two pops change between lit and dark, and do they read?
6. Does the ring's last step read over the smoke (`ck_03a7`)?
7. Over-rotation red from 80 degrees with SPIN under it, and the word SPIN in the angle's place over 100 degrees?
8. Chase and hood: is it one soft shade without an edge?
9. Logo and units: readable now, and no brighter?
10. The angle's colour rule and its list of brands?
