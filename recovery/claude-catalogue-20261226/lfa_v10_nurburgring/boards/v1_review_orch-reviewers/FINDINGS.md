# LfaV10Nurburgring board v1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers has not re-measured this one; the seat's figures stand as the seat reported them. Findings and yes/no only.
Request: `requests\20261208-2045_LfaV10Nurburgring_board.md`. Boards: `..\v1\`. References: `research\references\` (ref_01, 02, 03, 13, 14).

## Request questions

1. **Reads as the real LFA:** **no, not yet.**
   - The AUTO face matches: blue-lit annulus, the centre speed/gear/AUTO stack, the car icon, the bezel with 12 marks (`02_mid_cruise_crop.png` against ref_03 and ref_13).
   - **The SPORT faces do not match.**
     - The real one is a white annulus (ref_01) or a saturated red bath (ref_14).
     - The board has dusty mauve #945C5D (03), flat grey #7B7B7B (04) and pastel pink #E0AAAE (alt paper). A flat grey or mauve disc is the generic dark dial the family spec says this dash "is not".
     - The sheet `sheet_v1_cockpit.png` shows a different 03 and 04 from the crops: **the two board sets disagree.**
   - **The needle is a short orange stub near the rim.** The real one runs from the pod edge to the scale, so the sweep does not read.
   - **The wing panels are flat navy trapezoids** (FRONT/REAR/LAP/EVENT/FUEL/TORQUE). The real LFA has temperature, fuel, oil and clock gauges with no backing panel: the forced-backing-panel rejection.
   - The bezel is a smooth grey gradient, not the machined gunmetal ring with chamfers.
   - The AUTO menu's ring slide to the right (ref_02) is not shown.
2. **(a) capped grey or (c) paper lifted by throttle:** (c) is closer to the car, keeping the light face and dark numerals, but its colour is pink, not white (0.477). (a) has no car in it. A throttle-driven face is live, so the 0.20 static cap does not bind it. A held full-throttle white face is a burn-in exposure for TJX to decide; the seat is under 97% sure on burn-in, and throttle-hold frames would settle it.
3. **Shift marks clear:** **no.** In 03 all 12 marks are equally white, so the 5 shift marks cannot be told apart. There is no board showing stages 0–5.

## V lines and the static cap

- **V6:** yes in 03: gear 15.7:1, speed 12.5:1, wing text 4.7:1. The alt paper board gives the same; its numerals 10.1:1.
- **V8:** the wing labels look about 14 px, under 17.7 (by eye).
- **V11 / #7C:** structure p95 0.099, yes. Over the cap:
  - the AUTO pill 0.205;
  - the wing panels' lit blue arcs, max 0.548;
  - the bezel, max 0.36.
  - Dim the wing arcs.
- **V17:** the AUTO glow reads as light; the bezel and the SPORT face do not.
- **V1–V4, V10, V12–V16, V20:** NOT ASSESSED.
- **TV1:** NOT ASSESSED. **TV2:** the SPORT face falls into AmgOneF1's "nothing like the real life version"; AUTO escapes it. **TV3:** no. **TV4:** no; the moving ring, needle afterimage and facet swap are not shown. **TV5:** no (a near part-for-part copy). **TV6:** no.

## Hold

The SPORT face and bezel gaps are hardware and recreation gaps. Under TJX's 2026-12-08 rule, the dash holds for new plates.

## Open

1. The real white SPORT annulus (option (c) in white) and a red bath only at redline.
2. One consistent board set.
3. A long needle.
4. Drop the wing backing panels and use the real wing gauges.
5. The bezel as a hardware plate.
6. Shift-mark stages 0–5.
7. Show the AUTO ring slide.
8. Wing labels at 17.7 px or more.
