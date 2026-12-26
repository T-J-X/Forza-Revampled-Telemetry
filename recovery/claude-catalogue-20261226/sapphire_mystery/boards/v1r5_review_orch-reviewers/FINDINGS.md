# SapphireMystery board v1r5: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). orch-reviewers spot-checked it on `02_full.png`. Findings and yes/no only.
Request: `requests\20261208-1730_SapphireMystery_board.md`. Renders: `..\v1r5_*`; before: `v1r4_*`.

## Question: clear glass that bends or carries light? **No**

- The gear lens is a black disc with a thin grey arc at top-left, a short bright dash and a faint bottom-right arc. Its interior is pure black (`02_full.png`, confirmed).
- The "4" is flat #F4F7FC: not magnified (the family spec asks about 1.15x), and its edge is not bent.
- Nothing is drawn under the glass for it to bend. The tach dots, needle and numerals sit outside the lens.
- The rim crescent reads as a painted fresnel or sheen band, which the glass rule forbids. This is the "rims, not lenses" precedent (ShibuyaChromaticPrisma, LiquidMorph).
- Fix on the board: draw the light path. Show the "4" magnified and the nearest ring dots bent at the rim; drop the painted crescent.
- Only the gear is under glass. The speed and the rest float on black, which breaks "one piece of glass per instrument".

**Skeleton its own:** partly.
- The idea (a hand floating over a dot ring, a hidden mechanism) is distinct.
- The layout is close to ApertureNine v1r4: a centred gear disc, speed below or beside it, a pill strip across the top and the wordmark. orch-reviewers will check ApertureNine against it in the current ApertureNine review.

## The flagged gear "10"

NOT ASSESSED: no v1r5 frame shows a two-digit gear. By arithmetic, 190 px is wider than the 136 px undistorted zone by 54 px, so real glass would distort or clip it. Fix: add a gear-10 frame, or cap the two-digit pair to 136 px (about 70% of the single-digit cap; RESEARCH.md line 165).

## v1r5 changes

| Change | Lands? | Evidence |
|---|---|---|
| Brand wordmark | yes | "CAR LOGO" became "PORSCHE" |
| Labels at 20% or less | yes | numerals max 0.04, wordmark 0.074 |
| Crosshairs hidden | **no** | the G-cross dots are unchanged: 1.54% lit, and four tick dots plainly visible (`02_full.png`, left, confirmed) |

## V lines and the static cap

- **V6:**
  - gear 18.4–19.3:1, yes;
  - speed 7.3–9.2:1, yes;
  - **the PORSCHE wordmark 1.2:1 after blur (about 2.5:1 sharp), no.** It is dimmed below the family's 20% label, which still leaves about 4.8:1. Raise it to about 0.18–0.20;
  - the tach numerals sit at about 1.8:1 when they are not lit.
- **V8:** yes.
- **V11 / #7C:** yes for the real static parts (wordmark 0.074, numerals 0.04, dots 0.012). The "no" the tool prints comes from shared digit strokes across four stills, an artefact.
- **V17:** no. **V19 (glass bends what is behind it):** no.
- **V4, V12, V13, V20:** NOT ASSESSED.
- **TV1:** no. **TV2:** no (the empty-glass "rims, not lenses" precedent). **TV3:** no. **TV4:** no (only a static violet ring at redline). **TV5:** yes for the idea, with layout overlap with ApertureNine. **TV6:** no.

## Open before Blender

1. Show the glass bending: the magnified "4", bent dots and no painted crescent.
2. Glass for each instrument.
3. Gear "10" frame or two-digit cap.
4. Hide the crosshair dots.
5. Wordmark to the family's 20% label level.
6. Layout distinct from ApertureNine.
