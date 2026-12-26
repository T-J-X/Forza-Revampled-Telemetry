# KaleidoscopeMirror board round 1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet) reviewed `km_01`–`km_08`, `km_sheet.png` and the crops. Findings and yes/no only. orch-reviewers did not re-measure.

## Request questions

1. **Skeleton apart from VisionPetals and FaradayMandala:** NOT ASSESSED; the siblings were not opened. Risk: at thumbnail size a ring of coloured cells around a dark core (`km_04`, `km_07`) is close to a petal ring. Settle it with `sheet --blur` beside them.
2. **Too empty at gears 1 and 2:** yes, too empty (about 85% sure). `km_01` is black, with two small clusters, and a 180° wedge leaves no star of seams.
3. **Cut glass, or wait for the bevel bake:** it does not read as cut glass. The chips are flat translucent polygons with a hairline edge. The board should already show the mirror, and it does not.
4. **Speed at cap 50:** passes (7.4:1 in the seat's run; 4.5–5.7:1 reported at the limiter), with little margin. Raise the weight or grow the core.

## The mirrors

- The figure is rotated copies of one wedge, dimmed by R^bounces, with no mirror seam, no first-surface reflection and no falloff to the seams.
- Dark pinches show where wedges meet (`crop_07`).
- Fix: draw real seams with a thin specular line and fading reflections, and the tapering view of a real tube.
- The family's "dark mercury, one softbox line" is absent.

## V lines and static

- **V6:** yes (gear 18.0:1, speed 7.4:1). **V8:** yes.
- **V10:** partly. At the limiter the arc and lamps outweigh the gear, which is right for a shift cue.
- **V11:** NOT ASSESSED. The flags are live arc and digit overlap across 3 stills. The ring (0.034) and the chips (0.070) are under the cap. Re-run over a sequence.
- **V12: no.** Magenta and ochre chips sit close to the shift orange, and orange marks appear inside the chips in `km_07` and `km_08`.
- **V17–V19:** no (the knurled ring is a vector stand-in; the chips are flat).
- **V22:** NOT ASSESSED. The lamps strobe, so audit the sequence under WCAG 2.3.1.
- Gear upright and unmirrored in every frame: yes.
- A notch shows in the "6" counter and a cut in the "0" (`crop_04`, `crop_08`). Check the face at 1:1.

## TV lines

- **TV1:** no. **TV2:** no (not clear of the flat outline sheet in material). **TV3:** no. **TV4:** partly (described, stills only). **TV5:** yes (a dihedral kaleidoscope driven by gear, after C. G. Bush). **TV6:** no.

## Open

1. Real mirror seams and reflections.
2. Content at gears 1 and 2.
3. The chip palette kept clear of shift orange.
4. Cut glass shown.
5. The glyph notches.
6. The flash audit on the sequence.
7. Plates.
