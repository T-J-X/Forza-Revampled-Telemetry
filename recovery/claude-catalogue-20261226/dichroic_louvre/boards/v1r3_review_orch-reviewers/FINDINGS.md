# DichroicLouvre board v1r3: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). orch-reviewers spot-checked it on `v1r3_02_mid_cruise_env.png`. Findings and yes/no only.
Request: `requests\20261208-1730_DichroicLouvre_board.md`. Boards: `..\v1r3_*` (full 4K frames).

## Request questions

1. **Clear glass that bends or carries light:** **no.** Each slat is a hard-edged flat rectangle with a horizontal teal gradient and a hard two-band step along its lower edge (`v1r3_02_mid_cruise_env.png`, confirmed). It has no rim, no thickness, no refraction, no mirrored studio strip and no edge light. The family spec says "Nothing is painted to look like glass"; this is a painted bar.
2. **Interference colour from real optics:** **no.** One flat hue per state (teal, or orange at redline). RESEARCH §4.3's computed walk (reflected lime → lavender, transmitted violet → yellow, as a complementary pair) is not on the board.
3. **Glass carrying colour, not a bar meter:** **no.** Two stacks of horizontal bars fill from the bottom (confirmed). It reads as a bar meter.
4. **Skeleton its own (RESEARCH §9 item 9):** **no.** `spec.md` asks for 28 vertical fins on a 200° arch around the gear: edge-on as a 1 px rim, face-on as a lit pane, rolling back in a wave. The board has two 220 px side columns of about 14 horizontal bars. **The board departs from its own spec without saying so,** into the "stripe meter" sibling hazard that §9 item 9 itself names.

## V lines and the static cap

- **V6:**
  - gear 19.2–19.5:1 and speed 8.2–10.1:1: yes;
  - lit pods 5.5–7.3:1: yes;
  - slats as graphics: 3.1:1 in cruise; **2.2 at redline and 2.9 braking, no** (conservative; the zone includes dark slats).
- **V11 / #7C:** yes for the real static parts (wordmark 0.074, labels 0.04–0.09, tyre fins 0.04–0.05). The 0.927 areas are shared gear strokes (four-still artefact).
- **V17:** no. **V19:** no (nothing bends; the slat sheen sits in the same place in 02 and 04).
- **Other:**
  - the top slats carry a painted gradient sheen, which RESEARCH §9 item 5 forbids;
  - the tyre fins are flat rounded rectangles;
  - the pods are chunky ringed LEDs, not the 15-pod glass strip;
  - the PORSCHE wordmark sits beside the gear at the same height;
  - the dashed envelope guide is a board aid, so it does not count.
- **V4, V5, V7–V10, V12–V16, V20, V25, V26:** NOT ASSESSED.
- **TV1:** no. **TV2:** no (first Liquid Glass render: flat shapes with gradients). **TV3:** no. **TV4:** no (bars fill; no fin turning or wave). **TV5:** the spec's idea is its own, but the board does not carry it. **TV6:** no.

## Open before Blender

1. Redraw the board to the spec: vertical fins on the arch, each shown in three states (edge-on 1 px rim, mid-turn narrow face with the §4.3 computed hue, face-on backlit pane).
2. Rims and edge highlights from one studio, with light bent through a thick edge.
3. A complementary reflected/transmitted pair.
4. No painted sheen.
5. Slats at 3:1 in every state.
