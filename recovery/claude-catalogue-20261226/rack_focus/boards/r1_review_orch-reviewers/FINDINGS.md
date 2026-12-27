# RackFocus board round 1 (cockpit, state 04): review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B/3C, Sonnet) reviewed `r1_04_cockpit.png` and `crop_both.png` against RESEARCH.md §9 and §11.8 at af18b440. Findings and yes/no only.
orch-reviewers spot-checked the MPH label (probe 1835,1888 75x26: #9E9E9E, p95 0.34). Confirmed.

## Request questions

1. **The racked-out slab still reads:** gear (19.5:1) and speed (16.0:1) yes; **plane 2 no.**
   - The G value 1.12 is 1.5:1 racked out, against 6.6:1 racked in. The THR and BRK numerals are 1.6:1.
   - Strokes of cap 26–30 px cannot survive a sigma-8 Gaussian, and 85% light or a 6 px blur will not fix that.
   - Fix: carry the G and input numerals on plane 1 (sigma 1–2, full light) and keep sigma 8 for labels, tags and outlines.
   - The green throttle fill becomes a dark blob.
2. **Balance:** left-heavy, yes. The gear and speed hold all the full-luminance mass left of centre, and plane 2 dims the right. Measure the luminance centroid first. The smallest fix is to move the gear towards −400 or to put the tile values on plane 1.
3. **Distance from BoschDdu:** yes (one flat row of 10 pods, no housing, no centre group). Caveat: the rim arc and crescent are the nearest thing to Bosch's brow, so keep the rim at 1 px and the crescent from gaining light.
4. **The rim and crescent imply a slab without a plate or box:** yes. Keep the tile brackets frameless.
5. **MPH at 0.34:** dim it (over the 0.20 cap). The label level #787878 (0.188) still gives about 4.8:1.
6. **Tag collision:** yes, the 6 px move is fine. Keep the baseline above the tile's lower corner ticks.
7. **Pass for the board step:** no verdict (orch-reviewers gives none). The open items are below.

## Optical honesty

- Plane 2 is a plain one-sigma Gaussian. RESEARCH §8–§9 promise eight-leaf iris kernels and bokeh coins for bright points.
- The red brake bar and green throttle fill, the brightest items on plane 2, show soft ovals, not the aperture shape.
- A still cannot show the focus plane moving. Show an intermediate rack (sigma 3–4) or a sigma-against-G strip.
- Plane 1 at 1 px reads as sharp, so the slab shows two depths, not three.

## V lines, static cap and TV lines

- **V6:** no. The racked-out G and input numerals fail; the bar passes (5.6:1). Only state 04 exists.
- **V8:** yes.
- **V11 / #7C:** no, because of MPH (0.34). Within the cap: rim 0.159, labels 0.188, ticks 0.107 and unlit parts.
  - Check the lit bar at 0.43 against the OLED idle dim when parked.
- **V17:** no (flat pills). **V20:** partly (corners off).
- **V1–V4, V10, V12–V16:** NOT ASSESSED.
- **TV1:** no. **TV2:** no. The closest pattern is the flat outline sheet, exposed in plane 2's outline-only parts; the gear, speed and pods carry the weight. **TV3:** no (SVG fills; the obsidian, the pod sprite and the iris kernels are not made yet). **TV4:** NOT ASSESSED (defocus on G is a good own idea, shown only as a before-and-after pair). **TV5:** yes. **TV6:** no as drawn; real bokeh is what could make it 2027.

## Open

1. G and input numerals on plane 1, readable when racked out.
2. Iris-shaped bokeh on the bright plane-2 items.
3. An intermediate rack frame or a sigma-against-G strip.
4. MPH at the label level.
5. Left/right balance, measured first.
6. Pod material and a plate.
7. States 01–03.
