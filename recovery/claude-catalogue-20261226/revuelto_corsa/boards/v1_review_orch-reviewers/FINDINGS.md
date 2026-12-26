# RevueltoCorsa board v1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `gear_arms_03.png` (1560,1660 520x300 of `03_redline_strobe.png`). Findings and yes/no only.
Request: `requests\20261208-2200_RevueltoCorsa_board.md`. Boards: `..\v1\` (full 4K frames). Side by side: `sheet_board_vs_real.png`.

## Request questions

1. **Inspired by the Revuelto Corsa screen, not a sibling:** **no** on the first part; siblings NOT ASSESSED.
   - It copies the reference's grammar: a shallow 0–10 arc with arc-hugging italic numerals, a red outlined slanted gear, a hexagon ground, a red frame line and the CORSA pill.
   - It misses the screen's light and depth. In ref_01 and ref_05 the hexagons are lit, in perspective and vignetted over carbon. The board's are a flat outline grid at about 0.013.
   - The CORSA and HYBRID half-dials and the cyan e-power arc are absent, and the corner strip gauges are a few blocks.
   - The red frame floats over the arc instead of forming ref_01's corner chamfers.
   - This is AmgOneF1's flat-on-black pattern.
2. **Y arms as the shift strip:** the idea suits the car (the Y dashboard, ref_05's white Y lines), but **the arms do not stay clear of the gear.**
   - In 03 the inner blocks run into the lower strokes of the "5" on both sides, and the V apex meets the speed tick above 152 (`gear_arms_03.png`, confirmed).
   - In 01 and 02 they run behind N and 4.
   - They are fat opaque white blocks, where the real Y lines are thin glowing lines.
   - Fix: end the inner blocks about 40 px outside the gear box, or move the apex below the speed and drop the tick.
3. **Gear outline:** the silhouette holds (7.4–14.0:1), but not the look. The real "P" is one thin red keyline on a dark fill (ref_01). The board's doubled red-white-red tube with a red halo reads as a neon sign, and the halo has no lit source. Fix: a real-weight outline, a dim filled core carrying the 7:1, no halo.

## V lines and the static cap

- **V6:**
  - gear, speed (12.5–13.5:1) and power (8.0–9.5:1): yes;
  - **the "9" scale numeral 1.9:1 except at redline, no** (a scale-label gap).
- **V8:** yes for gear and speed. The labels are about 12 px (not dynamic).
- **V10:** yes.
- **V11 / #7C:** yes (p95 0.175; the red arch reaches 0.187, close to the cap). One static tick under the V apex (1932,2002, max 0.888): dim it or remove it.
- **V12:** **no.** Green blocks light on the arms in 04 with no defined meaning for this car; the real screen uses red and white. State the colour map.
- **V17:** no.
- **Other:** the lit "9" merges with the arc's end tick at redline. In 03 the needle is at 8.7k, before the red hatch starts at about 9k, so the redline state is not clearly in the red.
- **V4, V5, V7, V9, V13–V16, V20–V24:** NOT ASSESSED.
- **TV1:** NOT ASSESSED. **TV2:** no (AmgOneF1). **TV3:** no. **TV4:** NOT ASSESSED (the arms lighting outside-in is the candidate). **TV5:** no (a part-for-part copy of ref_01; the Y-arm strip is the one own idea). **TV6:** no.

## Hold

The recreation gaps (light, depth, the missing half-dials and corner gauges) hold the dash for new plates under TJX's 2026-12-08 rule.

## Open

1. The arms clear of the gear and speed, drawn as thin lit lines.
2. The gear as a real keyline without the halo.
3. Lit perspective hexagons over carbon (plate).
4. The CORSA and HYBRID half-dials and the e-power arc.
5. Corner chamfers.
6. Braking colour map.
7. The "9" readable at rest.
8. Redline state inside the red zone.
