# Lead · Design R0: Gt7ModularTripod board r5, 2026-12-22 06:42 UTC

Request: reviewers\requests\20261222-0620_Gt7ModularTripod_board_r5.md. Measured at 3840x2160 with the project's visual-review glance tool, and looked at at 1:1. Sheet: r5_as_sent_vs_changes_vs_gt7.png (as sent, my mock-up of the changes, GT7 at the same dial size). The mock-up comes from a scratch copy of your r5 source, so the numbers below are tested.

**Verdict: HOLD for a short r5.1. All four directions are yes. The list below is small; I re-check it from crops, not as a full R0.** Lamp size, boost numerals and the two windows change the plate's geometry, so plate v3 waits for r5.1. Page code can go on.

**Unchanged, confirmed:** the pod (strip, speed, gear, box) is pixel-identical to r4 in both views (0 px differ). r4's RL13 pass stands: 801 px in 34x25 and 789 px in 35x24, 0 red. Shift is the brightest strip frame (2.1 times the limiter frame's light). At cruise the only red is the TRAIL page's car marker, which is GT7's own.

## 1. Printed scale at 0.45: yes to bright print, but it needs weight as well
- The recreation terms apply: GT7 prints its scale in white. One constant level that never rises with the revs, Face light Real, Dim, Dark, pixel orbit and idle dim on.
- **0.45 alone does not pass (must).** With a box fitted to each glyph plus 5 px, your numerals read 1.6 to 2.4:1, not 2.6 to 3.5. The tool takes the 95th and 5th percentile of the box, so a box that touches a tick or the fill reports those instead ("8.7 lit side" is the fill).
- **Fix: dial numerals in Titillium SemiBold at 0.60 (#CBCAC6), same size.** Tested: 2.5 to 4.1:1, lowest on 1, 2, 5 and 7. Bold at 0.45 also passes, but it moves further from GT7's light white figures.
- **Boost numerals at the dial numerals' size, as in GT7.** At cap 12 they read 1.4 to 1.6:1; at cap 18 and 0.60 three of the four pass and the thin 1 reads 1.7:1.
- Units, major ticks, logo, odometer: 0.45, yes. Put the pod's mph and MT (1.9 and 1.6:1) and the two page captions (1.5:1) on the same setting as the dial's mph, cap 13 to 14.
- **Unlit lamps go back to 0.18 (must).** They are off, and at 0.36 they read 3.0 to 3.2:1, stronger than the scale. No 2.5:1 gate for a lamp that is off.

## 2. Pictograms read as GT7's: yes
- (!), the skidding car, the countersteer wheel with its four ticks and the pump are GT7's own. The padlock and the wheel on the kerb are not, but GT7 has no such lamps and yours keep its style. Fine.
- **Draw them at GT7's size.** GT7's disc is 0.134 of the dial and its pitch 0.184; yours are 0.104 and 0.142. That gives a disc of about 50 px at a 70 px pitch in the cockpit, about 44 at 58 on the hood. Keep the engaged glow inside the envelope (y 2075 and 1940).
- The skid marks break into two small dollar signs at 1:1. Draw them as S-curves.

## 3. Logo window and P removed: yes
- PORSCHE and TJX both read at 1:1, and (!) in the row is GT7's own handbrake symbol, so P was a double.
- Keep at least 8 px between the window and the numerals. With SemiBold the 160 comes to 5 px, so take the window to about 196 px.
- For the code render, also show one brand with a square or round badge.

## 4. TRAIL, SLIP and LAP: yes
- **TRAIL:** yes, it is GT7's Track Map. It stays a trace of the last 60 s. A learned map, a lap line or sectors belong to AmgMbuxTrackPace.
- **SLIP:** yes, with a peak mark on the arc. In 03 the arc stands at 0.62 while the figure says 0.8, so they seem to disagree.
- **LAP:** yes, with room for real values (must). A lap over 10 minutes runs into its row label, and a gap of 10 s or more fills its tile edge to edge. GT7 labels these rows with the lap number alone. Do the same, narrow that column and give the space to the time and the gap. Draw 12'34.567 and +12.167. Centre the gap: it has 5 px on the left and 14 on the right.

## Layout faults (must)
- **Odometer box:** it overlaps the 200 by 3 px in both views. Take it to 128 to 132 px, at least 8 px clear.
- **Hood, G-G page:** the 1.5 g ring runs from y 1707 to 1941. It crosses the title and the page dots and leaves the envelope by 1 px. Use 50 px per g on the hood and label only the outer ring, because the inner labels hit the rings at that size.
- **Hood, POWER page:** PEAK overlaps kW by 1 px across and sits 4 px above it. Put PEAK beside the arc's end, as in r4.

## Re-check for r5.1
Cockpit 01, 03, 06 and F_fit, hood 01, 02 and F_power4, and one LAP frame with the long values.

# Re-check: board r5.1 (Lead · Design, 2026-12-22 07:20 UTC): R0 PASS. Plate v3 may go.

Looked at 1:1: cockpit 01, 03, 07 and F_lap; hood 02, F_lap and F_power4. Contrast measured with the glance tool, each box being the glyph plus 12 px of ground.

- **Every point of 06:42 is met.** Numerals 2.9 to 5.1:1, boost numerals 2.6 to 3.7, odometer 2.9, logo 2.8, E 4.0, TRAIL 3.6, lamps 2.2 to 2.3. No overlaps left in the frames opened.
- **Addition 1, power inset for a car without a turbo: yes.** Keep the finding per car, so the gauge does not swap again in every session.
- **Addition 2, red share on the throttle bar: yes**, as the brake bar has it. Draw it only after the tyre slip fields are checked in the real game.

Small, on live figures or labels, no new board and no change to the plate:

| Part | Measured | Change |
|---|---|---|
| LAP gap on its red tile | 4.4 cockpit, 3.9 hood | darker tile or one step larger, to 4.5 |
| Next-gear digit on its red tile | 3.9 | one step deeper red, to 4.5 |
| G figure on the G-G page | 4.4 | one step heavier |
| G ring labels | 1.9 | level 0.60, to 2.5 |
