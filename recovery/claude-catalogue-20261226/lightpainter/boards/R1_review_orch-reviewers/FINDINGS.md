# Lightpainter board R1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). orch-reviewers spot-checked the whole board with `probe`: 90.9% off, p95 0.012. Findings and yes/no only.
Request: `requests\20261201-1815_Lightpainter_board.md`. Files: `..\R1\`, `..\R1_hood\`. Glance not run: the boards are not 4K frames.

## Request questions

- **World-fixed long exposure:** **no.**
  - The painting is a line about 3 px wide in a box of about 380x170 px, with a bead on top (`R1_C_shift_point.png` 520,350,400,180). It has no accumulated glow, volume or streak body, so it reads as a path plot, not a light-painted photograph.
  - The cockpit envelope is about 80–90% black, so the signature part is too small to carry the idea.
- **Width = speed:** not visible. The width is the same at 96, 118 and 131 mph.
- **Altitude curtain:** faint hairlines at about 0.01 luminance that vanish at glance scale.
- **Rank 4 under the couplet:** yes by position, but so dim it barely registers.
- **Shutter strip and exposure meter as the rev display:** partly. The meter works (ticks, cursor, red over-range). The blades are flat dark parallelograms, not lit blades.
- **Apart from WindshieldHud's chase ribbon:** NOT ASSESSED. In a still it looks like a chase ribbon; the world anchor only shows in motion.

## V lines and the static cap

- **V6:** NOT ASSESSED (no 4K frame).
- **V8:** the timer "1'53'' · 2.0 km" cap is about 17 px, under 17.7: **no** (about 90% sure; a ruler crop would settle it).
- **V10:** yes in order; the lowest rank is nearly absent.
- **V11 / #7C:** **no.** Static p95 is 0.287 on cockpit and hood.
  - the meter's major ticks reach 0.927;
  - the labels −3/−2/−1, MPH and the timer sit at 0.287.
  - Fix: about 0.18 or less, then re-run on a sequence.
- **V12:** yes (red only for braking and over-range, violet at shift).
- **V17:** no.
- **V19:** not applicable (no glass panes for this family).
- **Other:**
  - "km" overlaps the lower-right corner bracket;
  - the cursor covers the top of the "0" label at shift;
  - the hood trail is a thin squiggle about 50 px tall, with altitude and braking colour lost;
  - self-overlap blow-out needs the kit's Max blend (still open);
  - the parallax in D is a caption only;
  - the axle-split and drift moments are not drawn.
- **TV1:** NOT ASSESSED. **TV2:** closest to the flat outline sheet ("ass"). **TV3:** no. **TV4:** partly (the shift moment). **TV5:** yes (long exposure, R01 Stelvio). **TV6:** no.

## Open before Blender

1. The trail as lit long-exposure light: body, glow and scale, with width following speed.
2. Static ticks and labels to 0.20 or less.
3. The timer at 17.7 px or more, clear of the bracket.
4. Lit shutter blades.
5. A hood layout that keeps altitude and braking.
6. Draw the axle split and drift.
7. Next round: export full 4K frames.
