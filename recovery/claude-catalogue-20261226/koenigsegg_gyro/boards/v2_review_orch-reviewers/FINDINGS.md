# KoenigseggGyro board v2: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet) reviewed the variant A boards `v2\01`–`04`, the crops and envelope_check.txt. Findings and yes/no only. **No pick between variants A and B; fix 13 is TJX's call.**
orch-reviewers spot-checked the strip y 2090–2150 of `01_idle.png`: 3.4% lit, #827E9D, max 0.25. That confirms a caption line outside the envelope.

## Re-measured

- **Static:** p95 0.047 (matches). The areas over the cap are the gear-glyph overlap and single-pixel spots. Four stills only, so a sequence would settle it.
- **Gear:** 15.4–18.0:1. **Speed:** 6.6–10.8:1. **Rpm:** 7.2–7.6:1. All match.
- **Envelope:** A 04 at y 1529–2062 and B at 25° at y 1521–2048, both inside (from envelope_check.txt; not re-run).
- **Variant B contrast:** NOT ASSESSED. No glance data exists, and B is smaller and turned.

## Request questions

- **(a) Fuel icons:** the fuel level (top right) and fuel pressure (bottom right) use the same pump pictogram, told apart only by a tiny "bar" label. At glance they are the same icon. Whether the fourth gauge is fuel pressure needs a photo of the real display.
- **(b) Corner icons in A at 4°:** the pump and oil can clear the edge by about 15–20 px. The bottom-right "bar" label is within about 8 px of the lower screen edge (not sure; check it at 1:1).
- **(c) G-meter at 1370,1800:** reads as a separate gauge lens. It sits about 170 px from the bezel with no mount or relation to it, and its face is flat olive vector.

## The 16 fixes

- **Held:** 1, 2, 3, 4, 5, 6, 8, 9, 16.
- **Partly:**
  - 7: the bezel highlights move in 04A, but the screen reflection wedge keeps a fixed angle.
  - 10: no 64 px logo zone seen.
  - 11: "087 km 041" puts one unit between two numbers.
  - 12: the G-meter is added, but 12c (rim stripe and hub ring) is not done.
- **Open:** 13 (TJX's call).
- **NOT ASSESSED:** 14 and 15.

## V and TV lines

- **V6:** yes. **V8:** yes. **V11:** yes, with the four-still caveat.
- **V17:** **no.** The bezel is a dark slab with a hairline rim and a dark post; no material can be named. This is PorscheAnalog's "plastic bezel".
- **V20:** **no.** A caption line is drawn at about y 2116, outside the envelope (confirmed). Keep it only in a `_guide` render.
- **V4, V13:** NOT ASSESSED.
- **TV1:** NOT ASSESSED. **TV2:** no (nearest is PorscheAnalog: plastic bezel, flat faces; speed shown once, so not that fault). **TV3:** no. **TV4:** partly (the frame turning against a level core is a real signature, drawn only). **TV5:** yes (RESEARCH not opened). **TV6:** no.

## Other findings

- The gear sits on a lighter boxed rectangle on the screen (`crop_03`, x 700–800, y 135–245), a patch rather than a notch.
- The shift cue in 02 and 04 is not shown (reported), and 12c is not done.

## Variants (findings only)

- **A** clamps to 4°, so the turning-frame signature barely shows. It stays fully legible.
- **B** turns 25°: the turn is clear, but the gear and speed are tilted and smaller, and their legibility is unmeasured.

## Hold

Reported but not fixed (shift cue, 12c), plus a flat-vector bezel, post, screen and G-meter: a hold for new plates under TJX's 2026-12-08 rule.

## Open

1. A bezel material plate.
2. Distinct fuel pictograms, and a source for fuel pressure.
3. The "bar" margin.
4. The G-meter's relation to the housing.
5. The gear patch.
6. The caption out of the export.
7. B's legibility, measured.
8. 12c and the shift cue.
