# F35HelmetHmd board R2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3D, Sonnet). Findings and yes/no only.
orch-reviewers probed the top edge of the speed box on `r2_02` (1384,1603 292x6): **p95 0.749**. The bright static box is confirmed.

- **Q1, reads as the F-35 HMD page:** partly. All the elements are present. NOT ASSESSED against the references.
- **Q2, gear and shift rank 1:** yes. The gear is 15.5:1.
- **Q3, line weight and hue:** keeping #66FF4D at 4 px is a judgement; 2 px was not rendered.
- **HMD read and siblings:** not demonstrated. These are flat green strokes with no collimation cue, close to WindshieldHud's language. The boxed numerals are its one distinct move.
- **Gates:** speed 10.1:1 and rpm 8.0:1: yes. **G readout 2.9:1 and lap clock 3.1:1: no** (live readouts at about 0.45, against 4.5:1).
- **Static: no.**
  - The speed and rpm boxes, the gear brackets and the corners are at **0.749**.
  - MPH, SH and the lap labels are at 0.453; G and MAX at 0.240.
  - Dim the boxes and brackets to 0.20 or below, and keep only the numerals bright.
- **Envelope:** yes in both views.
  - SHIFT overlaps the +5 rung (about 1830–2000, 1795–1850 on `r2_03`).
  - On the hood, `G 0.4` collides with `MPH` (new; crop coordinates in `r2_hood_02_envelope_1x.png`).
- **Daylight:** NOT ASSESSED (no stand-in, no keylines).
- **Painted optics:** none.
- **TV lines:** TV1, TV3, TV4 and TV6 are no. TV2 is thin (close to the flat outline sheet). TV5 is partly.
## r3 re-gate (orch-reviewers' own, 2026-12-09)

- **Static: yes.** The boxes, brackets and labels are no longer flagged. Every remaining over-cap area at 0.749 is digit-shaped (the gear 1928,1645, lap 2394–2555,2025, G 1412,1885, speed and rpm): live strokes shared across the four states.
- **G readout 4.6:1 and lap clock 5.3:1** on `r3_03` (same zones as r2): **yes**, though G has little margin.
- **Not re-checked:** the SHIFT position and the hood G/MPH collision (the submitter says both are fixed). The green hue waits on TJX.
