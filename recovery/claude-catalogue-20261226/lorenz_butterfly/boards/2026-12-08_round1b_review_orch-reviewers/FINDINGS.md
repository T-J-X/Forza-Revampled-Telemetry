# LorenzButterfly board round 1b: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3C, Sonnet) reviewed the `lz_*_4k.png` frames, the crops and `lz_sheet.png`. Findings and yes/no only. orch-reviewers did not re-measure.

## Request questions

1. **Apart from VisionPetals, FaradayMandala and HyperbolicTiles:** yes by layout (a parabola with two eyes, a fixed numeral column, a ten-lamp V and a wing pair). The sibling renders were not opened; `sheet --blur` would settle it.
2. **ρ 10 and ρ 20 read as more than "two still lights":** **no.** At ρ 10 a blob of about 30 px sits in a 1500 px frame (`lz_crop_cruise.png`). Fix: give the catch spiral visible extent (a minimum trail of about 150 px), or show a wing outline that fills.
3. **The G2 release wings as a shift cue, alongside the lamps:** partly. Cyan and violet do not clash with the orange lamps. The 6 px cyan outer loop across the pad edge is the strongest competitor to the gear. Quiet in motion: NOT ASSESSED.

## V lines and static

- **V6:** yes (cockpit gear 18.4:1 and speed 7.9:1; hood 16.2:1 and 6.4:1).
- **V8:** gear yes; **hood numerals about 16 px cap, no** (under 17.7).
- **V11 / #7C: no.** The numeral column (x 1240..1257, y 1825..2035) and the gear pad rim measure 0.215, over the 0.20 cap; #7C8088 measures 0.215. Fix: about #787C84 (0.19 or less).
- The figure peaks at 0.287 against the gear's 0.89, about 32%: borderline against the request's own figure ≤ 30% of the gear.
- **V4, V5, V7, V12, V20:** NOT ASSESSED.

## Physics and material

- The wings are a fixed-width stroke with a light glow, the ordinary Lorenz plot. Fix: intensity by age or speed along the trajectory (a hot head and a fading tail), with the glow adding where loops cross.
- The lamps are flat discs with a highlight dot: no lens, cap or cavity.
- The board is pure vector, with no Blender, ComfyUI or optics.

## TV lines

- **TV1:** NOT ASSESSED (flatter than the goldens).
- **TV2:** yes. The figure is computed, not swept Gt7HoodPro wings, and it is lit, not a flat sheet.
- **TV3:** no.
- **TV4:** yes (ρ from rpm, the turn from lateral G, the shift catch).
- **TV5:** yes.
- **TV6:** no. It reads as an elegant scientific plot, and only the limiter frame comes close.

## Open

1. Visible extent at ρ 10 and 20.
2. Static numerals and rim at or under 0.19.
3. Hood numerals at 17.7 px cap or more.
4. Light-like intensity along the trajectory.
5. A lamp material.
6. A plate.
