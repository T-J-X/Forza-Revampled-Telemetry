# LiquidMorph board round 5: re-review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet), checked against the round-4 FINDINGS. Findings and yes/no only.
Request: `requests\20261209-0145_LiquidMorph_board.md`. Files: `..\` (R5), before `..\..\2026-12-08_round4\` (R4).

## Round-4 findings

| R4 finding | R5 | Evidence |
|---|---|---|
| A. Lens body (thin ring, empty black interior) | partly | Gains: a cyan caustic pool, an inner rim echo, and rev bars crossing the lower bevel (`z_gear_stage_3x.png`). But the lamps run on as straight cyan bands at the drop edge, not refracted, and read as a waterline. The dome lip is a 1 px dotted circle, a painted stroke |
| B. Inner rim echo | partly | present, faint |
| C. Dome magnification 1.15x | **no** | the "4" is about 335 px against 325 px in R4, about 1.03x. The bottom is still clipped by the lip circle. A board-only fix: a numeral 3 px smaller (`liquid_morph_v5.html`) |
| D. Joins read as glass | partly | stage: the pinch carries the rim. Braking: the bridge is still a grey haze with a white notch at the apex (`z_join_braking_3x.png`, about 200,420), which reads as an artefact |
| E. Braking join | yes | a neck from the gear to the speed drop (`lm5_sheet.png`); its width against g is not measurable from stills |
| F. Labels and rpm numerals at the gate | **no** | MPH 2.8:1; rpm numerals 2.4:1 at cruise (glance with ground) |
| G. Power value | yes | 6.7–6.8:1 |

## The static-cap question

- **The rule:** V11 caps static parts at 0.20 relative luminance (p95). V6 needs 4.5:1 for data labels after the 960x540 blur. Both are yes/no lines, and panel-context.md names the 0.20 cap as a hard bar.
- **Measured:** the labels sit at 0.194 (they obey V11) and blur to 0.093, which gives 2.8:1, so V6 is a no.
- **Routes that need no exception** (owner's choice, untested):
  1. more stroke mass, with bolder or larger glyphs;
  2. make the labels and numerals live, brightening while active. V11 binds only static parts; the redline state already suggests the numerals change.
- **Logging them as secondary at 2.4–2.9:1** needs TJX's own words. orch-reviewers grants no exception.

## V lines and the static cap

- **V6:**
  - **no**: labels and rpm numerals;
  - yes: gear 15.3:1, speed 8.4:1, power 6.7:1.
- **V8:** yes. **V10:** yes.
- **V11 / #7C:** yes. Labels 0.194. The 0.743 areas are shared live digit strokes, and one ribbon tick pixel sits at 0.30.
- **V17:** no. **V19:** no (the lamps are not refracted; the joins are not seam-free glass).
- **V20 and the rest:** NOT ASSESSED.
- **Lenses, not rims or smoked fills:** no. More depth than R4, but still a ring with a radial gradient and a waterline. The nearest rejection is the first Liquid Glass render's thin rims. Nothing is frosted or tinted, and the murky slab is avoided.
- **TV1:** no. **TV2:** no (thin rims). **TV3:** no (HTML canvas; the request names this limit). **TV4:** yes (the braking neck, rev bars under the lenses). **TV5:** yes. **TV6:** no.

## Open

1. Refract the lamps at the drop edges; replace the dotted lip with a real step.
2. 1.15x magnification without the clip (board-only fix: a numeral 3 px smaller).
3. The bridge as clear glass, without the notch.
4. Labels and numerals through V6 by stroke mass or by making them live.
5. The real lens needs the kit's `OpticalGlass` or the Blender plate, which a board cannot show.
