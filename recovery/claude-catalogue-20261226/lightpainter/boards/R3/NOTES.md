# Lightpainter board R3 (2026-12-22)

One sentence: **the trail is now the road your lamps lit**, photographed the way the benchmark was (one car, 240 s, 15 mm, Stelvio Pass, `research/references/ref_01_benchmark_one_car_240.jpg`).

**State: R3.2, 2026-12-22 20:40 UTC.** R0 passed on R3 (07:58 UTC). R3.1 drew R0's three changes. R3.2 is the light round: the four corrections of `TASK.md` and Lead Design's rulings 142 and 143. Sheets: `R3_2_P2_sheet.png` (before and after), `R3_2_photo_beside.png` (the photo above, the board below), `R3_2_beside_film.png` (beside TJX's film render). The pictures of R3.1 are in `out_R31/`.

## R3.2: what changed in the light

| Rule | On the board, measured with the lamp lines off |
|---|---|
| A leg towards the lens is 2.6 to 3.4 times as bright as the leg away from it | cockpit 3.2 and 2.9, hood 3.1 and 2.6, compact 2.9 and 2.2 (its older leg is short and half braked) |
| The outside of a hairpin is brighter than its inside | 4.0 to 5.5 times. In a slide it is the other way round: the front lamps point into the bend |
| Braking adds light, it never darkens | the stop light is screened on: brighter than the same leg beside it, but for three short far stretches that are 2 to 11 % darker (cockpit 702 to 745 m, hood 477 to 498 m, hood slide 578 to 628 m); green to red .26 to .56, blue to green .27 to .41 |
| Brighter where the car was slow, one stop at most (143) | 11 m/s to 50 m/s = one stop; the throttle keeps its 0.75 stop on top; the newest 50 m stay the brightest (.73 to .77) |
| Tail lines in a slide: dim amber, a third of the head lamps' light at most (142) | measured on the pictures (`r3_tail.py`): the pair alone 0.28 to 0.32 of the head pair, on the lit road 0.58 to 0.67 (`TAIL = .42`); full red only while braking |
| The thread in the rail at rest is 0.20 or less (RL18) | 0.193 |
| The label SLIP 31° · ×6 is back while the car slides | on at 8°, off at 5°; it takes the caption's line, in the compact layout it stands under the road |

Colour is taken from the photo again, along the lit road by luminance .06 / .135 / .20 / .29 / .40 / .52 / .68 / .82: green to red .44 / .43 / .44 / .49 / .51 / .56 / .67 / .81, blue to red .10 / .09 / .12 / .16 / .18 / .22 / .29 / .43.

## Files (`out/`)

| File | What |
|---|---|
| `R3_P1_sheet.png` | the photo, live-camera frames, drift, the compact layout in the GT-R |
| `R3_sheet_cockpit.png`, `R3_sheet_hood.png` | seven states each, 1:1 |
| `R3_live_cockpit_sheet.png`, `R3_live_hood_sheet.png`, `R3_live_compact_sheet.png` | frames of a simulated 9 km drive through the live camera model (pass, B-road, highway) |
| `R3_compact_in_cars.png`, `R3_compact_gtr_*_1to1.png` | compact in the GT-R (0.438x) and the Subaru Legacy (0.674x) |
| `R3_vs_reference.png` | photo above, board below |
| `R3_<view>_<state>.png` (4K), `_env.png` (1:1 envelope) | cockpit 1440x560 at 1200,1515; hood 1760x400 at 1040,1540; compact 1200x540 |

Sources in `src/`: `r3_scene.py` path, speed, camera; `r3_road.py` the road and its light; `r3_board.py` layouts and states; `r3_live.py` the live camera; `r3_live_frames.py`, `r3_sheets.py`.

## What the picture is made of

1. **Road.** Asphalt that exists only where the lamps lit it. Colour is the photo's own response, sampled on its lit road (the numbers are in the R3.2 section above). Dim road is deep orange, bright road gold, only blown light is white. Lit pixels p50 0.24 (the photo 0.22), p90 0.59 (0.44), p99 0.93 (1.00).
2. **Light on it.** Five beam spots 4, 9, 16, 26 and 42 m ahead; on a bend the beam leaves the road on its outside (offset curvature x d² / 2), so the outer edge and its stones burn brighter, as in the photo.
3. **Lamp lines.** Two, 1.44 m apart, 0.66 m over the road. White towards the lens, ember going away.
4. **Data in it.** Throttle opens the exposure 0.75 stop. Braking adds red light to the lit road. Drift splits the lamps: white pair on the front axle, dim amber pair on the rear (red only while braking), amber hatch between (6 x L sin β, L 2.7 m, near 200 m). An upshift leaves one thin line across the road. Width = 0.28 s x speed, 4.4 to 13 m. Age dims it, 2,048 m to zero.
5. **Guard stones** every 10 m driven, 1.5 m gaps, 0.95 m high: a ruler for distance and the thing that shows elevation. A graphic, not map or sensor data.
6. **Pen head.** Each lamp has its own 18-ray star (nine blades). It is the rev cue in the stroke.
7. **Rail.** One machined black-titanium rule with light in a milled channel, `stops = log2(rpm / shift)`, −3 to the limiter. Cut-through chevrons at the end are the only strobe. The titanium here is a stand-in: the Blender plate to FG1 to FG12 comes after R0.

Caption: shutter time and length of the road on film, miles beside MPH (`1'12" · 1.3 MI`), kilometres beside KM/H.

## Live camera (`r3_live.py`, KeepLens)

The lens keeps pace with the car and looks back over the road just driven. The pen head is pinned at one place beside the gear, exactly. Mirrored like a door mirror, so a left bend bends left.

- Every 1/15 s, once 8 m are driven, it scores 24 angles (15 degrees apart) at 3 distances (1.0, 1.2 and 1.45 times the distance for the speed) by twelve points 8 to 250 m behind the place the car reaches in 1.4 s on its present bend. Score = run/130 (1 at most) + 0.8 x run/70 (1 at most) + 0.6 x share in the frame - 0.35 x turn/180 degrees - 0.25 x log2(distance factor) - 0.10 x distance from the best view (22 degrees off the road's line)/180 degrees.
- The wanted angle follows with 0.15 s, the yaw is critically damped with 1.2 s and never faster than 60 degrees a second, the distance eases in 0.8 s. Below 4 m/s it slows, and it stops with the car.
- The exposure ends softly at the frame, under the scale, before the figures, and where old road would pass right under the lens. While the compact layout shows the slip label, the road's lower edge rises above it.

## Checks (R3.2)

- Glance at 960x540, 134 zones, all yes: gear from 11.5, speed from 14.0, unit 2.5, scale from 2.6, caption from 2.5. Compact measured at the GT-R's size.
- Static p95 0.186 cockpit and hood, 0.189 compact.
- `check.py board`: yes for all three. One strobing part each, 32x24, 31x22 and 38x34 px. Light at the shift 60.4k, 49.2k, 46.9k against 47.0k, 37.8k, 38.4k on the limiter.
- Fonts: Saira Condensed 800 gear, Saira 640 speed, 860 scale, 700 unit, 600 caption.
- Beside TJX's film render: the road's light holds. The rail, the four corners and the stones do not, they are drawn stand-ins; the Blender plates replace them.

## Not done on the board

The titanium, asphalt and granite are stand-ins drawn by the board tool. Penpot import after R0. Motion is only simulated as stills.
