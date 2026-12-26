# AeroSmokeTunnel board round 1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet) reviewed `r1_02_mid_cruise.png`, state 02 only. Findings and yes/no only.
orch-reviewers spot-checked two probes:
- Crown ribbon (1480,1555 740x40): p95 0.970, median #F3F6F9, so it is near-white.
- Streamline zone (1900,1700 260x200): p95 0.10. Both confirmed.

## Request questions

1. **The moving dashes stay quiet beside ranks 1–3:** the streamlines do (p95 0.05–0.10).
   - **The crown ribbon does not.** It is lit near-white (p95 0.97), where the request says 0.65.
   - It is the widest bright mass on the board and pulls the eye before the gear and speed.
   - The streamline and car ink reach a max of 0.211 in a mixed probe; confirm the ink at 1:1.
2. **The left column reads as the control frame:** **no, it reads as a detached block.**
   - The only link to the window is a 1 px rule at 0.016, beside the window rather than framing it.
   - The "4" and "118" align to nothing in the window.
   - Fix: carry the frame around gear and speed, or let the column float clearly.
3. **Ribbon legible without more numerals:** the head reads (11.9:1).
   - The numerals 2, 4 and 6 (about 17 px, max 0.165) do not.
   - The red sector is a 2 px line, almost invisible.
   - The numerals collide with the top bracket row.

## V and TV lines

- **V6:**
  - gear 19.4:1, speed 16.2:1 and ribbon head 11.9:1: yes;
  - **the streamlines as a graphic 1.5:1 against 3:1: no.** The flow field, the dash's signature object, vanishes at glance.
- **V8:** gear and speed yes; small labels NOT ASSESSED.
- **V10:** NOT ASSESSED; by the numbers the ribbon outranks the speed.
- **V11:** brackets, diamonds, rule, tag, track and wordmark yes; the car outline is about at the cap.
- **V12:** the red is right in meaning; **the brand tint shows no hue.**
- **V17:** no. **V20:** yes.
- **TV1:** no. **TV2:** no ("flat outline sheet": 2 px dashed contours and a 1.2 px car). **TV3:** no (no volumetric smoke or plate). **TV4:** NOT ASSESSED (state 04 not drawn). **TV5:** yes (potential-flow smoke around the ego car is its own idea). **TV6:** no.

## Other findings

- The smoke does not read as lit smoke in a tunnel. Fix:
  - soft 6–10 px ribbons with Gaussian falloff;
  - a faint light sheet (under 0.05);
  - denser smoke at the leading edge;
  - a Blender or ComfyUI volumetric plate, with the analytic contours driving the live layer.
- The car needs a named material.
- The window-edge dissolve is rough, and the brackets look pasted over it.
- The 11 diamond shift lights are unlit; the redline state is not drawn.
- Only state 02 exists.

## Open

1. The ribbon at its stated 0.65.
2. Streamlines as lit smoke at 3:1 or more.
3. A frame that joins gear and speed to the window.
4. Rev numerals and the red sector readable.
5. A visible brand tint.
6. States 01, 03 and 04.
7. A plate.
