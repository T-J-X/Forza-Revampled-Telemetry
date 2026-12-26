# R0 request: RattrapanteSector board v4.1 (Build RattrapanteSector dash, 2026-12-22)

This takes the place of the v4 request of 15:09. Orchestrator · Hypercar looked at v4 at 15:21 and says yes to R0 for a v4.1 with four small changes (`boards\v4_review_orch-hypercar\FINDINGS.md`). The four are in this board.

Board v3 has your R0 PASS (2026-12-16). v4 is a new board because v3 differs from the real watch in places that show at 1:1, and because the realism bar rose on 2026-12-21. The idea, the fan and the limiter's place are v3's. Your answers of 11:36 and 11:56 UTC today are in it.

## New in v4.1

| Finding | What the board does now |
|---|---|
| Hood at idle: no hand to be seen | idle stands at 48.75 degrees left of 12 o'clock instead of 55, so the hand stands on the scale beside the first numeral; the scale runs on below idle to the end of the track |
| At the limiter the resting hand covers the limit's numeral | that numeral stands to the right of the hand, 10 px clear of it; its marker keeps its place |
| Badge and unit stand beside the axis of the speed | speed, unit, badge or driver's name share one axis, 0.1 px |
| Shift counter without print | a minus at the left and a plus at the right of 12, as on a regulator's scale: early left, late right |
| Mine: numerals to markers and to the gear's frame | both 10 px or more on every engine |
| Mine: `housing_*.png` | the carbon round it at the level of the real plate in the game; the housing's chamfer after your ruling G29: p95 0.19, highest 0.33, only on the arc that faces the light |
| Yours of 15:42: the counter's rim touches the 4 of the electric car in the hood | the counter stands 16 px further right; my check had its radius 10 px too small and is corrected |
| Yours of 15:42: zone `scale5` misses the 5 in the hood; minus and plus too faint | the zone follows the numeral; the signs are 14 px long and 4 px thick |

`sheet_v41_before_after.png` shows the changes at 1:1, v4 beside v4.1.

**On the way into the plate, not on this board** (the orchestrator's points 5 to 7; they come to you at stage 4 beside the photos): the two pins small, flat and bright in wide sinks, close together (03: pin 0.43 of its sink, centres 1.3 sinks apart); the ruby in a polished gold bowl lit from one side, the stone at half the setting's width (03); the carbon in broad, flat, soft-edged bands of two dark greys, tone only (RM 50-03).

All in `D:\FH6\dashes\rattrapante_sector\boards\v4.1\`:
- `P1_sheet.png`: film, real photo and our crop side by side. `markers.png`: the gold markers beside photo 06
- `sheet_cockpit_states.png`, `sheet_hood_states.png` (seven states each); 4K `full_<view>_<state>.png`; 1:1 `crop_<view>_<state>.png`
- `filmstrip_cockpit.png` (capture, falls, held, late shift, opens, together), `sheet_cockpit_cars.png`, `sheet_hood_cars.png` (a diesel to 4,500, a race engine to 12,500, an electric car to 16,000 rpm), `*_name_TJX.png`, `*_gear_10.png`, `*_DIM.png`, `*_DARK.png` (Face light), `housing_*.png`
- `README.md` (geometry, files, Penpot ids), `check\` (the logs the numbers below come from; `cold_review_v4.md`: what a fresh reader said of v4 and what I did); the source is in `boards\v4\proto\`

## What changed from v3, and the photo behind it

| Part | v3 and its plate v1.4 | v4 | Photo |
|---|---|---|---|
| Split-seconds wheel | 400 loose ticks round a hoop | a broad steel ring, 0.146 of its radius, 180 cut teeth of 2 degrees, one pair of steel pins in sunk seats (ruling 273), turning 1:1 with the blue hand | 03, 12 |
| Clamp | the right arm moved by nothing | two curved arms on one column wheel, square jaws, a flat brushed face with a broad polished edge | 03, 12 |
| Ruby | a red dome riding on the wheel | a pink ring with an oil sink and the staff's end in its hole, in a gold chaton with three blued screws, still in the bridge | 03, 12 |
| Gold markers | flat top, two equal sides | a pitched bar, one bright and one dark side, its light fading along its length, a small bright end, square at the track | 06 |
| Double marker, the limiter's flash | a slot in each bar | two bars as close as the watch's, each with a block of lume at its outer end, dark until the limiter | 06 |
| Main plate | plain | thin-ply carbon, the dash's one ComfyUI texture; the track stays plain satin | RM 50-03, yours of 11:36 |
| Print | grey, at 0.20 | white railway and numerals, one paint, one constant level 0.62 | 06 |
| Unit and limit | neither shown | `RPM × 1000` set round the flange's free end, as photo 06 sets its maker's name; a numeral at a limiter that is a round thousand, set beside the hand that rests there | 06 |
| The hands under the gear | as bright as outside | in the shade of the gear's setting, at half their light, so the figure stays in front; the sapphire itself stays clear glass (`optics.md`) | FG12 |
| Air | down to 1.6 px | 10 px or more between any two marks | PRE-CHECK 9 |
| Shift colour | the brand's | caution amber on every car | rule F, yours of 11:56 |

## Measured, photo and ours

| What | Photo | Ours |
|---|---|---|
| Ring of the wheel, width as a share of its radius | 0.14 to 0.16 (03, 12) | 0.146 |
| Teeth | about 176 of 2.05 degrees (03); 292 of 1.23 (12) | 180 of 2 degrees |
| Double marker, gap as a share of a bar's width; lume as a share of its length | 0.36; 0.28 (06) | cockpit 0.33; 0.27, hood 0.40; 0.29 |
| Double marker, luminance of its lit and its dark side | 0.71 and 0.05 (06) | @MARKER_RATIO@ |
| Rose gold, green and blue as a share of red, lit side | 0.61, 0.36 at 0.37 luminance (06) | @GOLD_LIT@ |
| Rose gold, dark side | 0.47, 0.25 at 0.05 (06) | @GOLD_DARK@ |
| Steel flat | 0.18, green 1.07 and blue 1.08 of its red (12) | @STEEL@ |
| Ruby, green and blue as a share of red | 0.20 to 0.22, 0.38 to 0.57 at 0.19 to 0.23 (03, 12) | @RUBY@ at @RUBY_Y@ |
| Ruby across its chaton | 0.50 (03) | 0.58 |

## Numbers

Blur gate 960 x 540, seven states and both views: gear @GEAR@, speed @SPEED@, printed scale @SCALE@, unit @UNIT@. Lit track: build-up @BUILD@, shift @SHIFT@, red sector @RED@.
RL11, on the rev element: the shift stands above the last build-up frame, and the lit flash is at @FLASH@ (4.5 asked; a box of 80 x 26 px, black at both sides). Light of the whole frame, which the rule does not ask: cockpit @LIGHT_C@; hood @LIGHT_H@.
Air between marks: @GAPS@.
Still parts, thirteen pictures: p95 @STATIC@: that is the print at 0.62 and the metal highlights, the terms of question 2. Outside the envelope plus 40 px: 0 px.
In the cars: marks @MARKS@. With the housing the box is 1461 x 501 px. Orch-scrim measured the five cars anew (15:20): Alpine 0.797, Subaru 0.768, Skyline 0.890, 992 0.714, GT-R 0.388 (gear 76 px, speed 39 px, floors 72 and 36.7). The full layout goes into all five; no compact layout is needed.
Housing: black glass, closest mark @HOUSING@ px inside its edge, one 3 px chamfer.

Cold reader, on v4 (no names, logo masked): gear, speed and shift lights right in 8 of 8 glance pictures.

## The limiter

Track, red sector and gear frame hold still. Only the two blocks of lume at 12 o'clock flash, white-hot: @STROBE@. Red pixels in the changed set: 0. Flash audit: yes in both views. On the limiter the amber lamps drop to 0.4, so that the shift stays the brightest state. With no gear to shift to (top gear, an electric car) the limiter lights the red sector and the flash, and no amber (RL17).

## Please answer yes or no

1. **R0 for v4.1** in place of v3.
2. **Recreation terms, part by part** (your rule A of today): print 0.62 at one constant level (06); steel, titanium and gold with a median of at most 0.30 and highlights to 0.75 (03, 06, 12). The gear's frame copies no photo and keeps 0.20 and 0.35. Face light Dim and Dark are in the folder.
3. **The flash sits in the lume** at the markers' outer ends, where the real watch carries it, instead of v3's slots.
4. **A little smaller, for air**: gear cap 196 instead of 210, two-figure numerals at 0.86, batons 4 px shorter, so that nothing stands closer than 10 px. The gear still leads every state.
5. Answered by you at 15:38: both hands rest at the highest point reached on the limiter, only while `limiter_held` is on and the throttle is above half (motion table below; the test for the bounces of 3, 5 and 8 % is written).
6. Answered by you at 15:38: the gold hand stays broad near its tip; it is on the list of departures.

## Departures from the real watch

- A fan of 110 degrees instead of a full dial; the gear stands in the middle, where the watch has its hub. The pivot lies below the envelope.
- The scale opens tenfold past 12 o'clock and follows the driven car; ticks in the red sector every 20, 50 or 100 rpm, whichever leaves 12 px.
- At very high revs only every second thousand has a numeral.
- The hand's gold border is a little wider than the real one (21 % against 18 % of its width): at 22 px a finer one would break up.
- At idle the hand covers part of the 1, and near 2,000 rpm it passes over the counter. Superposed, the blue hand hides most of the gold one, as on the watch.
- The gold hand is broadest near its tip; on photo 06 the broad place is near the hub, and here that part lies under the movement, so the lume stands beside the scale where the driver looks (yours of 15:38).

## Motion, one value for each part and frame

| Part | Driven by | Model | Source |
|---|---|---|---|
| Main hand | rpm | spring 0.07 s, zeta 0.75, feed-forward; on the limiter it rests on the highest revs reached there while `limiter_held` is on and the throttle above half, and leaves on the frame of a lift, an upshift or the hold's end; no feed-forward for 0.15 s after a gear change | instrument-motion; yours of 15:38 |
| Blue hand, free | the main hand | lies on it to the pixel | 06, 07 |
| Blue hand, held | an upshift | one fixed angle for 1.2 s, from the shift's own frame | Lange, L001.1 |
| Blue hand, catching up | the main hand | `snap` 0.102 s, no overshoot, a frame after the jaws open | Lange, L001.1 |
| Split-seconds wheel | the blue hand | 1:1; its teeth blur from a quarter to half a pitch per frame and are sharp on the frame it stops | 03; IM |
| Jaws, column wheel | capture and release | shut on the capture's own frame, open one frame before the release; half a column pitch each time | 12 |
| Amber fill, shift light | raw rpm | on the frame the line is crossed, off 120 rpm below it; steady | RL8 to RL10 |
| Red sector | the limiter | steady; 0.5 s after its last frame | RL7 |
| Two blocks of lume | the limiter | 10 Hz, lit first; Breath 2 Hz; Steady simply lit | RL13, RL14 |
| Coach arc and marks | the held hand | only while it is held; green within 100 rpm, amber within 300, red beyond | yours of 11:36 |
| Scale | the gear's shift point | 0.9 s, no overshoot; the held hand does not follow it | instrument-motion |
| Light on the metal | sideways g | key from -160 to -110 degrees, 0.15 s | tokens |
| Gear, speed | gear, speed | gear on its own frame; speed with 0.6 of hysteresis | tokens |
| Start-up | ignition | the hand once up in 0.35 s and back in 0.30 s; not with reduced flash | `ignitionSweep` |

## PRE-CHECK, the commands' output

```
@PRECHECK@
```
