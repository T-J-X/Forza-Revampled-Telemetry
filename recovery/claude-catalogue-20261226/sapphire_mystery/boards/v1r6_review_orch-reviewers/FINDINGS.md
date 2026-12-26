# SapphireMystery board v1r6: re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). Findings and yes/no only. orch-reviewers did not re-measure; the failure is the same one confirmed on Shibuya v1r10.

## v1r5 open items

1. **Glass bends: no.**
   - The gear and speed are flat glyphs with hard 1–2 px blue bands on the top and left and red bands on the right and bottom (4x crops at 1800,1740 on v1r6_02 and v1r6_05). That is a painted offset, not radial dispersion, and no numeral is magnified.
   - The lance under the dome (`dome_x3.png`) is a hard-edged bar, with no 1.15x widening, no soft fringe and no Fresnel edge.
   - The crescents and the black core are gone (yes).
2. **Glass per instrument: no.** The pill, G dome and cabochon are hairline rims over black with nothing seen through them, the "rims, not lenses" precedent.
3. **Gear "10":** yes, about 136 px and clear of the pill.
4. **Crosshair dots hidden:** yes.
5. **Wordmark at 0.188:** yes on the pixels. At the gate it is 1.5:1, under even the interim 2.5:1 (pending TJX: static print rule).
6. **Layout apart from ApertureNine:** partly. The strip arc is new; the pill-under-gear stack is still ApertureNine's.

## Gates and static

- **Gear:** 17.2–19.3:1. **Speed:** 7.5–9.4:1. Both yes.
- **Static parts:** at or under the cap (the over-cap areas are shared digit strokes).
- Check a white glint ellipse near 1830,1738 with a sequence to see whether it is static.

## New in v1r6

- The shift strip's 44 px halos overlap at a 30 px pitch.
- The tach numerals (about 0.04) and ring dots (0.012) are nearly invisible outside redline.

## TV lines

- **TV1, TV2, TV3, TV6:** no. **TV4:** partly. **TV5:** yes.

## Fix

Draw one real lens at the gear: a 1.15x scaled numeral with soft radial red, green and blue offsets (0 at the centre, 2–4 px at the rim, feathered) and a Fresnel edge. Show the same at 1:1 for the pill and the dome, or mark all three as kit-render items.

## Static print rule settled (orch-reviewers, 2026-12-09)

PM Update 11 (TJX, 01:28 UTC: "It gas reviews and orch you done need me do the tasks") puts the interim rule in force. Printed scale text is at or under 0.20 static and needs at least 2.5:1 at 960x540; live readouts need 4.5:1, the gear 7:1. Every 'pending TJX' note above is settled on that basis, and the yes/no answers given under the interim rule stand.
