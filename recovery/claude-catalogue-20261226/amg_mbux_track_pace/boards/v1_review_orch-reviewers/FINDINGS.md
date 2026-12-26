# AmgMbuxTrackPace board v1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). orch-reviewers spot-checked it on `02_full.png` and `glance_02\`. Findings and yes/no only.
Request: `requests\*AmgMbuxTrackPace*`. Renders: `..\v1\`. References: `research\references\` 05, 06, 07–09, 11–13.

## The four questions

1. **Reads as TRACK PACE and never as Supersport:**
   - **Structure: yes.** The G-Force panel with its four maxima (against ref_12), the timing column and the green delta box (against ref_09) are all there. The tunnel, mirrored scales and fire walls are gone (`sheet_real_board_sibling.png`).
   - **Finish: no.** ref_11–13 are blue-lit glass with a radially hatched radar, glow and depth. The board draws flat strokes and flat dark panels on black (`02_full.png`), and the blue alt is the same. ref_12 has red G readouts where the board has white. This is close to TJX's AmgOneF1 rejection: zones drawn flat on black, not in the real screen's light.
2. **Gear, speed and delta read first: no.**
   - Gear 20.4:1, speed 6.8:1 and delta 7.8:1 all pass their gates (re-gated by orch-reviewers with ground).
   - Rank fails. In the squint view the bold white lap time "0:58.7" (blurred peak 0.52) and the grey ribbon wedge (0.365) both outrank the light-italic speed (0.292). So the column and the ribbon do not sit at rank 4.
   - Fix: bolder speed; lap time down to the G panel's weight; ribbon fill to 0.20 or less.
3. **Lap ribbon:** partly.
   - 01 is honest: an empty TRAIL box and `--:--.-`.
   - In 02 and 04 the ribbon curves ahead and reads as a driving aid. But its rims are red on one side and green on the other with no meaning (colour must mean state).
   - The real app draws a white line on a blue map with a yellow arrow (ref_05, ref_06), not a filled grey road.
   - The LAP loop changes shape in each state.
   - The ribbon's data source is not stated. The CATALOG lists yaw rate and world position as unverified, so the 97% rule applies: say what drives it (steer and local velocity).
4. **Hood delta bar without the map:** yes. It is centred, the green fill reads, and `−1.1 ▲` does not rely on colour. Hood issues:
   - the lap time (cap about 50) is as large as the speed;
   - the gear top sits about 5 px under the strip;
   - the idle bar `--.-` has no zero-centre label.

## Further findings

- **Gear against the strip:** in 02 the "4" starts about 3 px under the strip; in 03 the strip touches the "5". Move one of them 12 px or more.
- **Green cells at the strip ends in 04:** their meaning is not named. Name them or remove them.
- **The "-1.3" lateral G readout meets the left envelope edge, x 1200** (`02_full.png`, found by orch-reviewers). It is clipped or touching. Pull the G panel in.
- **The dotted BRAND frame under the ribbon** must not show in a final render.

## V lines and the static cap

- **V6:** yes in 02, 03 and 04. 01 and the hood were not run.
- **V8:** yes.
- **V10:** **no** (see question 2).
- **V11 / #7C:** p95 0.193, yes overall. But two small static parts are over the cap: the yellow "M" badge (2002,1552, 0.50) and the ribbon chevron (1908,1980, 0.52). Dim them or let them move. **Not fully.**
- **V12:** red in the G ring is allowed by the family spec for AMG MBUX. The ribbon's red and green rims and the strip's green ends are unexplained.
- **V17, V18:** no named material.
- **V4, V5, V7, V13–V16, V21–V26:** NOT ASSESSED (board).
- **TV1:** no. **TV2:** closest to AmgOneF1's flat-on-black rejection. **TV3:** no. **TV4:** partly (the delta box and ribbon). **TV5:** yes. **TV6:** no.

## Open before Blender

1. The real screen's blue-lit glass and radar finish (the Blender and ComfyUI step must carry it).
2. Rank: speed over the lap time and the ribbon.
3. The ribbon as a white line on the map, with its source named.
4. The gear's clearance from the strip.
5. The "-1.3" readout inside the envelope.
6. The "M" badge and chevron under the cap.
