# SkylineR34Mfd board v4 (2026-12-16)

Drawn offline: `node gen4.mjs` writes `svg\*.svg` (3840x2160, cockpit anchor 1920,1835), and `visual-review render-svg svg\*.svg --out png` turns them into `png\*.png`. The Penpot page `07 · SkylineR34Mfd` gets the reviewed final after R0 (BRIEFING Update 8).

## Files
- States: `png\01_idle.png`, `02_mid_cruise.png`, `03_redline_strobe.png` (limiter, strobe on), `04_drift_braking.png` (key light swung). Sheet: `png\sheet_states.png`.
- Rev stages (RL4): `png\rev_a_rest_6600.png`, `rev_b_buildup_7400.png`, `rev_c_shift_8000.png`, `rev_d_limiter_on.png`, `rev_e_limiter_off.png`. Sheet: `png\sheet_rev.png`.
- Retro OSD presets: `png\preset_StockDay.png`, `preset_NismoBlack.png`, `preset_NismoWhite.png` (StockNight is the default, every state). Sheet: `png\sheet_presets.png`.
- MFD pages: bars (default), `png\page_history.png`, `png\page_g.png`. Sheet: `png\sheet_pages.png`.
- Before and after: `png\sheet_v3_v4.png`. Annotated: `png\board_v4_annotated.png`.
- Checks: `check\static\`, `check\glance_*\`.

## Layout (local px round the anchor)
| Zone | Part | Where | Holds |
|---|---|---|---|
| Z5 | MFD housing (charcoal, hood lip) | x -720..-250, y -196..156 | screen 334x196 (bar page default; history and G pages by OSD key), REV. LED, PUSH ENTER/RESET, joystick, DISP/RETURN/MENU/MODE, the logo zone on its lower bezel |
| Z3 | Tachometer | centre (20,-40), ring R 240, face R 226 | stock night face, 0-10 at 270 deg, red zone from the live shift rpm to the limiter with a limiter mark, needle, hub; gear window in the oil-pressure slot |
| Z2 | Gear window | 46..204 below the hub, 164 wide at the top | gear, cap 136 (a two-digit gear at 0.74) |
| Z4 | Speedometer | centre (478,-40), ring R 200, face R 186 | 0-320 km/h (numerals every 40, no printed 0, as the real face), needle, hub; the odometer LCD window carries the speed digits (cap 44) |
| - | Binnacle panel | x -238..700, y -302..222 | satin aluminium with an arch over each dial; dials in deep wells |

## Answers
orch-retro 2026-12-01 (`FINDINGS_orch-retro_2026-12-01.md`):
1. Analogue speedometer back, with its odometer LCD window (8.10, 16.4); the window shows the speed digits (the odometer itself is not sent). The flat digital box and the mini speedometer are gone (F9).
2. One satin aluminium binnacle with an arch per dial (C1, C5) holds both dials. The MFD is its real charcoal housing, not a dark box (8.9). Static p95 <= 0.20, so the panel reads as satin aluminium at night; the plate (Blender) carries the brushing and the key-light lobe.
3. Tach print cool-white #ACB1B7 held at 0.197 (the cap), weight 700; glance 3.1:1 at cruise, 6.9:1 idle.
4. Gear window narrowed (164 at the top, 140 at the bottom) and shortened; 0 and 10 sit clear of it (numeral radius 163, major ticks 28 long).
5. The 12-lamp row is removed (REV-LIMITER-SPEC section 4: a retro dash keeps its own device). The only lamp is the MFD housing's REV. LED (M9, 8.9): unlit it is a smoked red lens with a dim catch.
6. One logo zone (the MFD housing's lower bezel); the MFD shows its pages in every running state.

Rev indication (REV-LIMITER-SPEC section 4, the golden rule): the R34's own device. Rest: needle only, red zone printed dark (<= 0.05). Build-up (from stage 1 x shift rpm): the red zone's backlight rises. Shift (shift rpm): red zone full, REV. LED steady, the gear window's inner rim steady amber (RL20, a steady cue at the gear). Limiter: the REV. LED strobes at 10 Hz (a 22 px lens, RL13), everything else steady; the off phase differs from every earlier stage (sign-off F35). The red zone runs from the live shift rpm to the limiter with a white limiter mark (RL15).

Design sign-off board (issue #105) items the board can show:
- F2 gear cap 136 in a 150 px LCD, centred.
- F3/F4 live values 21 px or more (MFD values, G 20, speed 44); captions 14.
- F5 bar fills at 75 % intensity (cruise glance: tach 3.1:1 against MFD 4.6:1).
- F6 the G ring is grey and turns warning only past 1 g; the history red line is dashed and dim.
- F7 the logo zone is off every needle path (on the MFD housing).
- F8 THROTTLE is an integer %; the caption cell is 118 wide; the pictograms are dropped from the bar page (a departure, logged: no room at this screen width).
- F9 the mini speedometer is gone; the speedometer is the real one.
- F11 the needle blade has a thin dark edge over the red zone.
- F12 numeral radius 163 keeps 10 clear of the window.
- F13 the speed digits have the ghost of unlit 8s.
- F17 the history page is drawn with 30 s of data, a crossing shaded and a peak.
- F18 the red-zone triangle is a shape.
- F19 F-TORQUE prints 0, 4, 10, 20, 40 of the real 12 (a reduction, logged); MODEL shows only on all-wheel drive (code).
- F22 one housing for the dials; the MFD is a separate period housing.
- F24/F31 the REV. LED: a radial hot core lit, a smoked red lens unlit.
- F25 a Fresnel lens arc on each dial (<= 0.11 alpha white over black), moving with the key light.
- F26 the chrome chamfer catches the key light (upper left), dark on the far side.
- F35 the limiter off phase differs from the shift stage (REV. LED off, rim and band on).

Departures (to RESEARCH.md section 6): the odometer window shows speed; the bar page shows 3 rows without pictograms; F-TORQUE shows 5 of 12 labels; the gear window in the oil-pressure slot (kept from v2); the amber gear-rim companion to the REV. LED at shift.

## v4.1 (2026-12-16, Lead · Design R0 HOLD, `boards\v4_review_orch-reviewers\FINDINGS.md`)
- REV. LED strobe: the halo is steady in the shift and limiter states; on the limiter only the 22 px lens changes, white-hot (#FFE8EC core, red rim) on, dark off. `check\diff_led_on_off`: changed area 23x23 px. Limiter on differs from the steady red shift (`png\sheet_led_v41.png`).
- Red print (ticks and numerals) only inside the live zone, shift rpm to the limiter; past the limiter it is white again. The scale ends a thousand past the limiter's thousand. Shown on a car with a 6,500 shift and a 7,000 limiter (`png\rev_f_car6500_rest.png`, `rev_g_car6500_shift.png`, `png\sheet_zone_v41.png`). Red numerals at 0.15, so they keep their place in the luminance-only view.
- The logo zone on the MFD housing is `fh6_kit::logo::draw`: the live car's brand, or the driver's custom name (`png\logo_porsche.png`, `logo_custom_name.png`, `png\sheet_logo_v41.png`). The board stands each brand in as its wordmark.
- Cold reviewer (one run, logo masked, `D:\FH6\blind-pk7`, key `check\blind_key.txt`): every gear and speed right in the 8 glances; shift and limiter told from rest by the REV. lamp and the orange gear rim; maker "don't know"; the MFD housing's layout the same as the real photo. Its fixes taken: speedometer numerals 23 px on radius 116, clear of the ticks; the ghost 8 removed (it showed as a stray digit); the panel's machined-edge arc removed (it read as a doubled ring); the inverted caption cell held to 0.32. Not taken, with reasons: grey tach numerals (the static cap, F16); 9 and 10 white (RL15, the live zone); no INJECTOR/temperature rows and no icons (not sent by the game / no room, logged); the flat panel (the Blender plate gives it its bevel and depth).
- CVD (`check\cvd_rev_*`): build-up, shift and limiter read by brightness, position and the gear rim's shape in every view.
