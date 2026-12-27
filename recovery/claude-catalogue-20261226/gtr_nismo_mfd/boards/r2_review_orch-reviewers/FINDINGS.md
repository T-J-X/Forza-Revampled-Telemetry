# GtrNismoMfd board R2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `02_full.png`, `tabs_3x.png` and `glance_02\`. Findings and yes/no only.
Request: `requests\20261201-1725_GtrNismoMfd_board.md` (Round 2). Renders: `..\r2\`. References: ref_01, ref_03, ref_05, ref_11, ref_13.

## R2 changes

| Change | Lands? | Evidence |
|---|---|---|
| PEDALS cell (ACC/BRK) replaces POWER; 04 shows braking | yes | BRK is red-filled in 04. The real MFM shows a BRAKE % arc (ref_03, ref_05), so this is an adaptation. The PEDALS label is 3.2:1 (no) |
| LCD speed cap 70, quadrant edge lowered | yes | speed 5.1:1 (re-gated by orch-reviewers) |
| Standard carbon-face option | yes | matches ref_01 closely. The carbon weave shows only at zoom (rejection pattern (b), SKILL.md §5) |
| Title, guide and logo box removed | yes | |
| **New defect: MFM tab row reads 1 2 3 4 5 5** | **no** | `tabs_3x.png` (confirmed). The sixth tab duplicates "5"; ref_03 has 1–4 then A–G |

## Questions

- **Q1, reads as the real R35 cluster and MFM:** partly. Tach, tooth outline, LCD quadrant, pods, orange needles and chrome rims match ref_01 and ref_11. Gaps:
  - the 220 mph speedometer dial is missing; the MFM card sits in its place, though the real MFM is a console screen (ref_13);
  - the MFM card is a flat widget, not ref_03's brushed bezel, recessed LCD and finely ticked boost arc;
  - the gear glyph is a plain 7-segment, where ref_01 has a 14-segment style;
  - the red band is an airbrushed torus, not ref_11's flat printed ring.
- **Q2, default red or carbon (evidence only; the choice is TJX's):**
  - red is the NISMO car's own (ref_11) but reads heavy;
  - carbon (ref_01) reads cleaner;
  - DESIGN_BAR §3 wants the period default plus OSD keys, so both ship as choices.
- **Q3, the 12-lamp row:** it is not on the car (ref_01, ref_11, ref_13 have in-dial lamps only) and reads as a SimHub strip. The car's own shift cue would be the tooth outline or the 7–8 red teeth lighting. Keep or drop is TJX's choice.
- **Q4, gear pod right of the tach:** it matches the car, about 0.51 of the tach diameter against about 0.44 on the car.

## V lines and the static cap

- **V6:**
  - gear **no**: 4.8:1 against 7:1, white on the mid-blue lens, dark p5 0.128 (confirmed). Fix: a darker lens behind the digit, or a brighter digit with a dark outline;
  - speed yes (5.0–5.2:1);
  - boost yes (7.0–7.6:1);
  - LCD ODO **no** (2.8–4.1:1);
  - PEDALS label **no** (3.2:1).
- **V8:** ODO and PEDALS labels are about 10–12 px cap, under 17.7 px. That is by eye; a ruler crop would settle it.
- **V11 / #7C:** **no.** `static` p95 0.703. Chrome rims, white dial numerals and the pod rims are static and bright (tach 0.733, MFM 0.608, pods about 0.69). They must drop to 0.20 or less with live data on top, as on the Gt7HoodPro plate (static p95 about 0.04).
- **Layout:** left-weighted; the right quarter of the envelope is empty.
- **V10, V12, V20:** NOT ASSESSED.
- **TV1:** no. **TV2:** the MFM card hits "flat modern widgets". **TV3:** no. **TV4:** no signature moment. **TV5:** partly (close to part-for-part; near the W214-copy rejection). **TV6:** no.

## Open before Blender

1. The duplicate "5" tab.
2. Gear contrast on the blue lens.
3. Static chrome and numerals to 0.20 or less.
4. ODO and PEDALS contrast and size.
5. The MFM card as a real recessed LCD.
6. The 12-lamp row and the default face (TJX).
