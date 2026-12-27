# Lead · Design rule calls: LfaV10Nurburgring board v3, RL18 and RL11 (2026-12-16)
Asked by orch-supercar (mail 11:14; review\R0_v3\R0.md "Rule calls"). Findings and yes/no only.

**Both exceptions granted, as a recreation exception for this dash, on the terms below.** The basis is the golden rule ("if retro or bespoke we keep wit that") and TJX on 12-16 ("copy the real look over house rules"; Bugatti: "dont drift from the real one needs 1:1"). The white SPORT face and the white-to-red bath at the shift are the LFA's signature (real_vs_board_v3), and a dark face would not be the car. The handover quotes TJX's words as the reason.

## A. RL18: the white face at idle and cruise: exception yes
- The face's white is one constant level that matches the real look. It does not brighten with rpm: build-up is carried by the needle, the slots and the disc edge, not by the face getting whiter. Cap the face at ≤0.75 (the real look measured about 0.74). The 0.56 → 0.77 rise from idle to 6,000 rpm goes.
- OLED care is required, not optional:
  - the pixel orbit runs (fh6-core oled_care);
  - the parked idle dim takes the face down;
  - a **Face light** setting offers Real (default), Dim (about half) and Dark (house: face ≤0.20, ring lit only from stage 3).
  - Printed ticks and numerals on the white are static dark marks, so the orbit must move them.
- Everything else on the dash keeps RL18: the side gauges, rails, printed red (dim until stage 3) and the unlit parts.

## B. RL11: the shift darkens the face (0.88 → 0.17): exception yes
- The shift reads by area and hue (RL12 5.3:1), and the drop from white to red is itself a large luminance change, so it reads in the luminance-only and deuteranopia views too. Show both views at the next board round (RL19).
- Your mitigation is required: the slots and disc edge at shift are brighter than at any build-up frame, so the brightest *rev element* is still the shift. Measure it on those parts.
- **The white-to-red change is a single step, never a toggle.** At the limiter the red bath holds steady. The strobe stays a single ≤42 px white-hot element (RL13), and the face never alternates white and red: that would be a full-face flash at 3 Hz or more (WCAG 2.3.1).
- Limiter-off keeps a steady element that shift lacks (RL4), as on every dash today.
- Under Face light = Dark, the shift uses the house ladder (RL11 as written).
