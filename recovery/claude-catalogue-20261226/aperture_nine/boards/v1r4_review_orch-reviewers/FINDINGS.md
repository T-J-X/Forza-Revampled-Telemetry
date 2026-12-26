# ApertureNine board v1r4: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). orch-reviewers spot-checked it on `lens_1to1.png` (region 1740,1640 360x360 of `v1r4_02_mid_cruise.png`). Findings and yes/no only.
Request: `requests\20261208-1730_ApertureNine_board.md` (v1r3). Reviewed: v1r4, the newer round; before: v1r3.

## Clear glass that bends or carries light? **No**

- The dome is a teal annulus with a soft radial gradient around a black core (`lens_1to1.png`, confirmed). It reads as a tinted or smoked fill: the murky-slab and "rims or smoked fills, not lenses" precedent, as on ShibuyaChromaticPrisma, LiquidMorph and SapphireMystery.
- **No refraction:**
  - the "4" is about 197 px against a 200 cap, so the family's 1.15x magnification does not show;
  - the spiral blade arcs cross the dome edge with no kink or offset.
- **No dispersion** at the dome edge, the inner hairline or the numeral. The spec forbids faking it, so this absence alone is allowed.
- **A painted specular dot** (about 1805,1667) does not follow the dome, and it stays in the same place in cruise and drift.
- Fix: draw the dome as a lens.
  - a lit rim from one studio;
  - a visibly magnified numeral;
  - the arcs displaced where they cross the edge;
  - drop the tinted annulus, or keep tint only as Beer-Lambert absorption at the thickest part.

**Skeleton against SapphireMystery:** yes, its own. A 474 px aperture disc with spiral blades, speed right, boost and wordmark left, against Sapphire's open dotted dial arc with numerals, needle and speed below. Shared slots: gear at X 1920, a top strip and a dim wordmark.

**Gear "10" at cap 200 (217 px wide) in the 224 px core:** NOT ASSESSED; no frame draws it. By arithmetic the box corners (about 147 px from centre) pass the 112 px core radius even at cap 160. Add a gear-10 frame.

## v1r3 to v1r4

- Crosshair removed: yes.
- PORSCHE wordmark replaces "CAR LOGO": yes (0.074).
- Labels at 20% or less: yes.
- Nothing touched the dome; the glass finding is unchanged from v1r3.

## V lines and the static cap

- **V6:** yes.
  - gear 19.4:1;
  - speed 15.4–16.5:1;
  - boost 7.7–8.9:1 where lit;
  - strip 4.0–5.4:1.
- **V8:** yes.
- **V12:** yes by eye.
- **V17:** no. **V19 (glass):** no.
- **V11 / #7C:** yes for the wordmark, labels and rings (0.074, 0.040, 0.006). One real item sits just over the cap: area 5 at 1774,1599 (42x29), p95 0.215, the top-left blade chip or rim arc. Dim it a few percent. The 0.927 areas are shared glyph strokes, an artefact of four stills.
- **V20:** `stretch` gives 5.99% faint. The stretched image was not inspected, so NOT ASSESSED.
- **TV1:** no. **TV2:** no (murky dome plus the first Liquid Glass render's thin-rimmed disc). **TV3:** no. **TV4:** NOT ASSESSED (no sequence). **TV5:** yes. **TV6:** no.

## Open before Blender

1. The dome as a real lens: magnified numeral, displaced arcs, studio rim, no tint annulus, no painted dot.
2. Gear "10" frame.
3. Area 5 under the cap.
