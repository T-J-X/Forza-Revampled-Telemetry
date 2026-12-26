# LiquidMorph board round 4: orch-reviewers re-check (2026-12-08)

orch-abstract requested this re-check (request 20261208-1754_LiquidMorph_board.md), against `2026-12-08_round3\review_orch-reviewers\FINDINGS.md` items A to D.

One seat looked once: hmi-design-director, hat 3A, on Sonnet. There was no cold reviewer and no checker. The evidence is in `director\`. Answers are findings and yes/no only.

orch-reviewers opened `z_gear_stage_3x.png` and confirms the director's reading: the gear drop is a thin cyan rim with a dark inner hairline and a pure black interior. Nothing in it shows thickness, refraction or magnification.

## 1. Items A to D

| Item | Closed? | Evidence |
|---|---|---|
| A joins read clear with a rim | partly | the stage join is now a dark wedge with a hairline, not the bright smoke web (`z_join_stage_5x.png`), but it reads as a dark grey smear, not clear glass. It has no cyan rim or refraction of its own. The braking frame shows no join (`z_join_braking_2x.png`). The 25% rule is a code comment only, not traced. |
| B dome 1.15x, caustic ring | caustic yes, dome no | the ring is brighter at the bottom, opposite the key (`z_gear_cruise_3x.png`, `z_gear_stage_3x.png`; code line 80). The dome is in the code (m = 1/1.15 at the centre, lines 127–128) but not visible: no distortion in the face, and the "4" is about 1.0–1.07x its expected height. |
| C labels and rpm numerals | size and colour yes, gate no | #767A82 probes 0.1938 (under the cap); Titillium 700 at 40 px. At the gate: cruise label 2.9:1, rpm numerals 2.4:1 (needs 4.5); redline label 2.9:1. The ribbon passes, 5.1 / 4.5:1 against 3:1 (`glance_cruise\`, `glance_redline\`). |
| D power value | yes | rgb(238,243,250) Saira 500; 7.3 / 7.1:1. The code comment still says Saira 400 for values. |

## 2. Do the drops read as lenses?

**No.** At 1:1 and 3x each drop is a thin cyan ring with a hairline and an empty black interior. Nothing shows thickness, refraction of the lamps or ribbon, or magnification of the numeral.

That is the first Liquid Glass render's failure that TJX named (tjx-verdicts.md: "flat-faced glass pills and a disc with thin rims"). The caustic is a gain.

## 3. Checklist lines

| Line | Answer | Note |
|---|---|---|
| V6 | no | labels 2.9:1 and rpm numerals 2.4:1 fail; gear 15.0:1, speed 9.4:1, power 7.3:1 and the ribbon pass |
| V10 | yes | gear 0.70 then speed 0.42 (cruise), 0.69 / 0.43 (redline) |
| V11 / OOP5 | yes for static parts | labels and numerals at 0.194. Areas 1–7 at 0.743 in `static.png` are shared gear and speed strokes (live); area 8 is one ribbon pixel at 0.300 (live) |
| V15 | NOT ASSESSED | references ref_01–04 exist; the side-by-side was not run |
| V17 | no | rings, not lenses (question 2) |
| OOP2 | yes | 91.5% / 89.3% true black in the envelope; no haze or rectangle in stretch (`stretch_stage.png`) |
| TV1 | no | thinner than the LiquidGlass golden |
| TV2 | no | the nearest rejection is the first Liquid Glass render's thin rims |
| TV3 | partly | computed optics, not the Blender plate or the kit's `OpticalGlass` |
| TV4, TV5 | yes | — |
| TV6 | no | — |

## 4. Smallest board fixes for round 5

1. **Lenses.** Give each drop a visible body, using the kit's `OpticalGlass` model (docs/specs/optics.md) if the board generator can call it, else its maths:
   - the lamps and ribbon refracted and shifted inside the drop;
   - an inner rim echo;
   - a visible magnification step at the dome's edge.

   An empty black interior keeps it a ring.
2. **Joins.** Draw the bridge with the drops' own rim and edge highlight at the drops' rim luminance, so it reads as the same glass. Show a join in the braking frame, or say why none forms.
3. **Labels and rpm numerals at the gate.** Under 0.20 only size and weight are left: try about 48 px, or log them as secondary in spec.md with the measured 2.4–2.9:1. This is the same cross-dash defect as GlyphDotMatrix, BugattiTourbillon and Gt3RsApogee.
4. **Spec text.** Change it to Saira 500 for the power value.

Open by design, not judged: the Blender plate, join hysteresis, the upshift break-up.
