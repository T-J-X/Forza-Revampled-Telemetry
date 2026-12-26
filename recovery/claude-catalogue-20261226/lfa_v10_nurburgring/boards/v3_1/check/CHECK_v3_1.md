# LfaV10Nurburgring board v3.1: the R0 fixes (2026-12-16)

The generator is `..\gen_v3_1.mjs`: board v3 with only the three R0 fixes (`review\R0_v3\R0.md`). The face, the slots, the wings and the departures D1 to D7 are unchanged from `boards\v3\check\CHECK_v3.md`. The renders are the same 14 states at 3840x2160.

| R0 item | Fix | Evidence |
|---|---|---|
| 1. The band at the shift read as a grey gap in the bath (lum 0.17, #79736D) | The rev-indicator band ends at the shift. From stage 4 there is no band, and the red bath is whole, as in ref 14. The shift reads by the bath, the five white-hot top slots and the red disc edge round the gear. | `r0fix\R0fix_sheet.png` (middle), `s4_shift_8460.png` |
| 2. The Rev Peak ghost was red at stage 1 and lay across the "8" | It is now a short tapered pointer on the outer band track only (r 196 to 215), in needle blue at 60 % opacity, so it is dimmer than the needle and never red. It stays clear of the numerals. | `r0fix\R0fix_sheet.png` (right), `04_drift_braking.png` |
| 3. Static print sat at exactly 2.5 | Static print is bigger and bolder. The SPORT numerals went from 47/700 to 52/800 and the AUTO numerals from 46/700 to 50/800. The wing scale labels went from 30 to 34, the wing titles from 25 to 28, and the "LAP" word from 27 to 31. The colours are unchanged (static ≤ 0.20). | `glance_all.txt` |

## Measured (visual-review, CPU)
- **Glance:** 13 states × 16 zones = 208 reads, 0 fails. Each static-print minimum, computed exactly from the tool's bright and dark values (bright + 0.05) / (dark + 0.05):

  | Zone | Contrast |
  |---|---|
  | w130 | 2.657 |
  | num_9oc | 2.672 |
  | wFUEL | 2.674 |
  | lapword | 2.711 |
  | wFRONT | 2.748 |
  | wF | 2.756 |
  | mode | 2.810 |
  | num_top | 2.840 |
  | unit | 2.9 |
  | wTORQUE | 2.8 |
  | wE | 3.0 |

  Live minimums: gear 13.0, speed 8.0, lap timer 5.3, lap number 5.9, clock 6.0.
- **Static:** p95 0.197 over 13 pictures. The areas over the cap are unchanged from v3: the wing fill-bar roots at 0.749 and the shared strokes of live digits. The roots are carried to code (R0: fade the root).
- **Flash:** a 24-frame limiter hold at 10.0 Hz, 3 on / 3 off. The worst field holds 264 of 21,526 px² (yes) and the tallest part is 16 px (yes). The red change is 209 px, on the slots only. Same as v3.

## Still with Lead · Design (unchanged; the face is kept as R0 asked)
- **A.** RL18 against the real white face (0.56 at idle, 0.74 in cruise).
- **B.** RL11 and S5 against the drop from white to the red bath at the shift.
