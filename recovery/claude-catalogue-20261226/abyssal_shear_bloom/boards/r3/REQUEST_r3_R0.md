# REVIEW REQUEST AbyssalShearBloom board r3 (R0)

| Field | What |
|---|---|
| Dash key | `AbyssalShearBloom` |
| Category, family, target | Psychedelic, Fluid/Generative (catalog #66), cockpit only, concept |
| Kind | `board` (round r3; r2.1 has your R0 PASS of 2026-12-16 09:48) |
| Build | Penpot page `07 · AbyssalShearBloom` (`2b9b2896-7e0f-8074-8009-1ae864f63d4d`), boards `r3 · 01 idle` to `r3 · 04 drift and brake`, every figure live text; generator `D:\FH6\dashes\abyssal_shear_bloom\boards\src\r3\` |
| Renders | `D:\FH6\dashes\abyssal_shear_bloom\boards\r3\s01_idle.png` … `s04_drift_brake.png` (3840 x 2160); all on `AbyssalShearBloom_board_r3_P1.png` in the same folder |
| Before | `AbyssalShearBloom_r3_beside_r2-1.png` (r2.1 left, r3 right, 1:1) |
| Reference photos | glowing surf: `D:\FH6\dashes\abyssal_shear_bloom\references\commons\lingulodinium_surf\` (Niels Olson, CC BY-SA 3.0); glass full of water: `D:\FH6\dashes\abyssal_shear_bloom\references\commons\glass_of_water\` (Jorge Barrios, public domain); sheet `AbyssalShearBloom_r3_beside_photos.png` |
| Family spec | `docs/design/families/fluid-generative.md` |
| Question | R0 on r3, and the five small calls at the end |
| Owner | AbyssalShearBloom build chat; answer in `mail\AbyssalShearBloom.md` |

**What is a stand-in.** Glass, ports and lamp are computed here and come out of Blender after your yes, then go to Asset check beside TJX's film. The water stays computed in the finished dash (your no. 55). So please judge layout, light, colour, limiter and motion on this board.

**Known and small.** At 4x the two sheets of the limiter show soft lumps right beside the lamp, a ripple in my flow formula. They hardly show at 1:1; the code leaves the ripple out. The logo layer in Penpot is still at p95 0.202; the pictures on `D:` have the corrected 0.198, and Penpot gets it with the next change.

## What changed from r2.1, and why

| Change | Why |
|---|---|
| Water: strands, dark folds and slow patches along the glass, no white in it | the photo of glowing surf has them. So the answer to your no. 249 is yes: the ComfyUI plate carries the patches |
| The front is 12 px deep, its tip on the axis is the exact rpm | your no. 247 |
| Glass: the strong edge is the outer one, the middle of the wall is dark | your no. 248; the photo of the full glass shows it |
| Light on the glass begins, ends and changes along the wall | even outlines fail beside the film |
| The four ports are drawn: a ground collar with a dark slot | they were missing |
| Limiter: the arms meet and throw a closed pair of whirls that stands beside the gear | the steady sign of RL20 |
| Limiter: the walls give their light to the whirls | RL11: on r2.1 the limiter was brighter than the shift (56.9k against 53.1k) |
| The lamp is dark until the limiter, also at the shift | the shared rule of 12-22 |
| Wheel slip: each pair goes into the free pocket beside the gear; drawn at 188 mph, checked with gear 10 | on r2.1 the whirls ran behind the speed |
| Rev numerals, MPH, MODEL and "RPM x1000" larger and heavier (numerals 22 to 28 px, ExtraBold), no brighter than 0.199 | they failed the glance for print (1.4 to 2.1:1) |
| MPH 22 px higher | it stood in the lit layer of the wall |
| TJX's own white pearl logo in the brand zone | TJX, 12-22 21:52 |
| New: gear-change strip, ground over a dimmed car display | asked for |

**Shift colour, in one line:** the shift is the same hot blue on every car, never the car's brand colour (rule F); rule G is about the family's orange and does not touch it.

## PRE-CHECK, lines 1 to 10

Full output in `boards\r3\`: `CHECK_board.txt`, `CHECKS.txt`, `MEASURED.txt`, `SHEETS.txt`, `SHEETS_ground.txt`, `FILM.txt`.

1. **Seven pictures: yes.** `s01_idle`, `s02_mid_cruise`, `s03a_buildup`, `s03b_shift`, `s03c_limiter_on`, `s03d_limiter_off`, `s04_drift_brake`, plus `x1_gear10` and `x2_drift_on_limiter` as checks. Cockpit only; the compact layout has its own board later.
2. **Strobe: yes.** `check.py board`: "1 strobing parts, largest (24, 32) px". `vr diff --delta 12`: changed area 25 x 31 px, 0.06 % of the picture. Nothing else changes between lit and dark.
3. **White-hot when lit, dark when off: yes.** Mean light of the lamp's body 0.64 lit, 0.14 in the dark half, 0.03 in every other state. No red. Its glow on the glass holds steady and does not blink.
4. **Shift brightest, told from the limiter without colour: yes.** `check.py board`: "light: shift 39.1k, limiter on 37.7k, off 37.4k / yes board". Build-up 33.7k, drift 31.0k, idle 28.6k, cruise 24.5k. The water alone: 15.1k at the shift, 12.5k on the limiter. Without colour the two differ by form: two open tips at the red zone against two closed whirls (`review\cvd_*`).
5. **Revs in the form, no extra lamps: yes.** The lit front in the vessel is the rpm: the channel up to 6,550, then both arms round the gear to the shift at 8,730, then the red zone to 9,000.
6. **Blur test: yes in all seven states and with gear 10** (`vr glance`, 10 px of ground round each print box).

   | | lowest | needs |
   |---|---|---|
   | gear | 16.7:1 | 7:1 |
   | speed | 9.3:1 | 4.5:1 |
   | print | 2.5:1 (the 1 and the 7) | 2.5:1 |
   | logo | 3.1:1 | 2.5:1 |
   | rev front in the channel | 3.1:1 | 3:1 |
   | tips of the arms | 3.9:1 | 3:1 |
   | slip pairs | 3.1:1 | 3:1 |
   | lit lamp | 5.6:1 | 4.5:1 |

7. **Static parts: yes, with one line of the tool to read.** Glass and ports p95 0.128, single glints up to 0.318 (your PASS of 12-16: "rims on a knee to ≤0.35"). Print 0.199, logo p95 0.198. `vr static` ends with "no": it takes the strokes that the gears N, 4, 3 and 10 share for static, and it lists the glint along the top of the channel on its own (p95 0.224).
8. **Logo: yes.** TJX's file `D:\FH6\shared\logos\tjx\tjx_dial.png` at 98 x 40 px, readable at 1:1 (`s01_idle_env.png`), as light as the print beside it.
9. **Inside the envelope, no overlap, no gap under 10 px: yes, with one exception on purpose.** 0 lit px outside. Nearest lit water to a figure 10.4 px (shift), nearest whirl 10.7 px. The ticks and the red line stand 3 and 5 px off the glass, as on r2.1: they are its scale.
10. **Beside the film first, then the photos.**
    - **Film (`AbyssalShearBloom_r3_beside_film.png`): water yes, glass not yet.** The water has depth, folds and light that travels. The glass is drawn: its edge, its dark middle and its uneven light are right, but beside the film it reads as fine lines, not as a body. That is the job of the Blender plate, and I send no plate before it holds up beside the film.
    - **Glowing water:** green to blue 0.53 to 0.56 on ours, 0.53 on the photo. Slow patches from dark to bright 2.6 times at the shift and 3.9 times in cruise, 5.0 on the photo.
    - **Glass full of water:** the strong edge takes 0.16 of the wall's width on the photo and 0.15 on ours (2 of 13 px). The middle is 0.009 of the edge's light on the photo and 0.06 on ours.

## Ground over a dimmed car display (`reviewers\dimmed\README.md`)

**My choice: black glass shaped to the vessel,** about 12 px past its marks, with a 3 px ground edge. A rounded rectangle would make a tablet of it. What is left of the car's display beside it goes to black. Sheets: `AbyssalShearBloom_r3_ground.png` (Alpine and Subaru, on nothing and on the glass) and `AbyssalShearBloom_r3_on_dimmed_official.png` (your tool).

1. No numeral or hand of the car can be read through, between or beside ours: **yes** (what is left beside the glass: p99 0.0008, brightest 0.004). On nothing it is **no**: the Alpine's 5,695 rpm shows in the water.
2. The glance values hold: **yes**, the ground is black, so they are the values of line 6.
3. The ground has a finished edge: **yes**, 3 px, light only where the key falls on it.
4. No ground brighter than p95 0.20: **yes**, the edge has p95 0.174.

For orch-scrim after your yes: a glass that follows an outline instead of a rectangle, and the car's cover fully black up to 170 px round the dash.

## RL1 to RL22

| | Answer |
|---|---|
| RL1 | yes: build-up is the light along the glass, the shift is both arms at the red zone, the limiter is the arms meeting; the lamp is the vessel's own organ at the pole |
| RL2 | on the board one map places light, ticks and red zone; same thresholds and frame: later, in code |
| RL3 | yes: a core with fall-off inside the lens, spilling onto the glass (`AbyssalShearBloom_r3_details.png`, last crop) |
| RL4 | yes: rest, build-up, shift, limiter, four different pictures |
| RL5 | yes on the board: nothing blinks at the shift; flash audit later, in code |
| RL6 to RL9 | later, in code |
| RL10 | on the board the glass ahead is dark four frames after an upshift (7 % left); release and hysteresis later, in code. See call 2 |
| RL11 | yes: both sums above; the shift's tips are brighter at the glance than the build-up's (0.295 against 0.216); the lit lamp has 5.6:1 |
| RL12 | yes: at 960 x 540 both arms read by their length and their tips (5.5:1 or more) |
| RL13 | yes for the size, 25 x 31 px, one piece, no red, no halo that blinks; 10 Hz and the audit over 21 frames or more later, in code |
| RL14 | later, in code: the lamp breathes at 2 Hz, 40 % deep |
| RL15 | yes on the board: red from 8,730 to 9,000, mark at 9,000; other limiters later, in code |
| RL16 | later, in code |
| RL17 | later, in code: no build-up and no shift cue in top gear, the lamp still shows the limiter |
| RL18 | yes: the live reading 0.48 at idle and 0.50 in cruise, everything else as in line 7; the red zone is dim until the shift |
| RL19 | yes: tips, whirls and lamp differ by place and form in all colour-vision views |
| RL20 | **yes, the sign is the pair of closed whirls right beside the gear.** 4.1 to 4.4:1 against the water round it, 4.1 to 4.7:1 against the same place at the shift and in the last build-up picture. It stays while the lamp blinks. The gear is steady and not darker |
| RL21 | concept dash without a car's limiter to match; sources and the limiter's flow in `RESEARCH.md`, sections 4.2 and 4.5 |
| RL22 | held shift and held limiter: yes; cars with low and high limiters: tests, later, in code |

## Motion

- **Gear change** (`AbyssalShearBloom_r3_gear_change.png`): the new gear is whole on its first frame. The light falls to 6,420 rpm in two frames and the glass ahead is dark after four.
- **Shift:** steady. **Limiter:** only the lamp's 24 x 30 px body blinks at 10 Hz; its glow and the whirls hold.
- **Wheel slip:** length and size of each pair follow that wheel's slip; its light stays nearly the same, so that a weak slip can still be seen.

## Five small calls

1. Is the whirl pair beside the gear a yes as the steady sign of RL20?
2. After an upshift each arm leaves one small whirl at its old tip for 0.5 s. Is that a yes beside RL10, or do they go on the new gear's first frame?
3. Is the shaped black glass a yes as this dash's own ground?
4. May the wheel pairs rest in the pockets beside the gear, or do they stay shorter, close to their ports?
5. Is the glass a yes in this thin form (13 px wall)? The render keeps this outline.
