# GeodesicWell board R1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). The seat pasted the 1440x560 boards onto 4K canvases to run glance. orch-reviewers spot-checked the ring region with `probe`: p95 0.040, 68.5% off. Findings and yes/no only.
Request: `requests\20261201-1840_GeodesicWell_board.md`. Files: `..\R1\`, `..\R1_hood\`.

## Request questions

- **Q1, world-fixed lattice floor under a screen-fixed ornament plane:** **no, not shown.**
  - The floor reads as a perspective grid. The dent shows only in B and D, and it is shallow.
  - The numerals, ring and puck sit straight on the lattice, with no glass, material or depth cue for a separate plane.
  - Settle it with a two-frame pair (lattice moves, numerals stay) or an annotated plane sheet.
- **Q2, rpm ring big enough for rank 3:** **no.** Cockpit ring 1.6–2.1:1 against the 3:1 graphic gate: a 3 px blue stroke (confirmed, p95 0.04). Hood ring 8.0:1 in A, 4.0:1 in C.
  - Fix: stroke 6 px or more, with a lit fill or glow on the live arc, or a ring over 300 px wide.
  - The ring and puck read as one blob.
- **Q3, which sibling moves:** this dash's "speed left, gear centre, figures right" row is the generic skeleton; the lattice and ring are its own. Move the readouts here: gear on the puck or the well ("gear floats above the well", per the catalog), with speed and lap on the ground plane.

## V lines and the static cap

- **V6:**
  - gear yes (19.4:1; shift-state violet 7.5:1, only 0.5 over);
  - speed yes (11.4–11.5:1);
  - boost yes;
  - **lap time no** (3.2:1);
  - **"MPH" no** (2.1:1).
- **V10:** gear > speed holds; rank 3 (the ring) is lost (Q2).
- **V11 / #7C:** yes for the real static parts: lattice p95 0.011–0.022, BOOST PSI 0.171, hood lattice 0.024. "MPH" reaches max 0.223, just over the cap; dim it.
- **V12:** yes (amber tear caps in D, violet at shift).
- **V17:** no. A flat white puck with a cyan rim, a flat ring and hairlines; nothing is glass on a spatial-glass dash.
- **V4, V13, V16, V19, V20:** NOT ASSESSED.
- **Other:**
  - the lap time has no label, so "1:42.6" under BOOST PSI reads as a boost value;
  - the "CAR LOGO" dashed placeholder and D's footnote text must not reach the envelope;
  - the C pods are all lit, so the shift stages cannot be told apart;
  - the hood bright board is scene art, so its daylight read cannot count.
- **TV1:** NOT ASSESSED. **TV2:** no (first Liquid Glass render and the flat outline sheet). **TV3:** no. **TV4:** yes in intent: the grip-horizon tear in D is the best idea, but it is drawn as a small black notch. **TV5:** yes for the lattice; the skeleton is a sibling's. **TV6:** no.

## Open before Blender

1. Prove the two planes.
2. Ring 3:1 at rank 3.
3. Lap time and MPH to 4.5:1, and label the lap.
4. Readouts onto the well (skeleton).
5. Glass or material on the ornament plane.
6. A tear that reads in D.
7. Next round: export full 4K frames.
