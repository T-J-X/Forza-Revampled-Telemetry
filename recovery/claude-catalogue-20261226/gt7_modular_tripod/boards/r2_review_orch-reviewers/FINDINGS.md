# Gt7ModularTripod board r2: first review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet). Findings and yes/no only. The board is `r2_02_mid_cruise.png` (1440x560), pasted at 1200,1515; it has one state only.
orch-reviewers probed the left dial numeral itself (board 205,174 41x19, 4K 1405,1689): **#A3A5A8, p95 0.417**. Over the 0.20 cap, confirmed.

- **Q1, reads as GT7's Normal View meter:** yes for layout, part for part. It is a layout copy, not hardware.
- **Q2, honest substitutions:** yes; all are stated. Two areas are dead space in this frame:
  - the empty left bracket bar (about 1625–1670, 1765–1910);
  - the ghost "TJX" text (about 1385–1470, 1765–1790).
- **Q3, apart from Gt7HoodPro and Gt7CockpitPro:** NOT ASSESSED. The shared GT7 grammar makes overlap a real risk. TJX's liking attaches to Gt7HoodPro's Blender plate, which this board lacks.
- **Gates:** gear 13.5:1, speed 6.6:1, dial numerals 10.0–10.3:1. All yes. Redline and limiter are NOT ASSESSED (one state).
- **Static: no.**
  - The dial numerals are at 0.417 and 0.245, and the tick strip at 0.644 (1896,1712).
  - The white fill arcs (0.83) are live, but cannot be separated from static in one frame. Send the 4 states or a sequence.
- **Envelope:** cockpit yes (it fills it exactly). Hood: NOT ASSESSED (not delivered).
- **Material:** a flat #111112 pod, thin vector rings and outline telltales. Nothing reads as a material.
- **TV lines:** TV1, TV2, TV3, TV5 and TV6 are no. A part-for-part layout copy, flatter than its reference, is close to AmgOneF1's "nothing like the real life version". TV4 is NOT ASSESSED.
- **Hold:** the hardware gap is reported and there is no plate, so the 2026-12-08 hold for plates applies. The fix: dim Blender plates for the pod, rims and bezels, as Gt7HoodPro had.