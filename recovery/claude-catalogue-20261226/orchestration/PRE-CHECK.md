# Pre-check: 14 questions before you ask for a review

Project Lead, 2026-12-22. Counted over a week: 31 of 67 boards passed at the first try, and 32 of 33 passed at the second. So nearly every "no" was one small fault the chat could have seen itself, and it cost a whole round.

- Answer the lines for your request: **BOARD** (R0), **PLATE** (Asset check, stage 4), **BUILD** (R1 to R12, panel).
- Put the printed output of each command into the request. **A request without it waits unread,** also at the orchestrator.
- A tool's "no" means: look at that place at 1:1. If you are sure it is right, say why in the request.

Lines 2, 3, 4 and half of 11 to 13 in one go, about 2 seconds, no lane:
```
python D:\FH6\orchestrators\tools\preflight\check.py board --before LAST_BEFORE_SHIFT.png --shift SHIFT.png --on LIMITER_ON.png --off LIMITER_OFF.png
python D:\FH6\orchestrators\tools\preflight\check.py plate KEY1.png KEY2.png
python D:\FH6\orchestrators\tools\preflight\check.py tile TILE.png
```
The rest with `%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe` (processor only, no lane), called `vr` below.

| # | For | Question | How |
|---|---|---|---|
| 1 | BOARD | Are all eight pictures there for each view: rest, build-up, the last frame before the shift, held shift, limiter lit, limiter dark, drift or braking, and the compact layout if you draw one? | list the files |
| 2 | BOARD, BUILD | Is every strobing piece at most 42 px on its longest side, glow included, and does nothing else change between lit and dark? | `check.py board`, or `vr diff LIT DARK --delta 12` |
| 3 | BOARD, BUILD | Is that piece white-hot when lit and dark when off, no red, no halo? | `check.py board` |
| 4 | BOARD, BUILD | Is the held shift the brightest picture, does it differ clearly from the last frame before it (at the glance at least 4,000 px change by 1.5:1), and can you tell it from the limiter without colour? | `check.py board`, then `vr cvd` |
| 5 | BOARD | Are the revs part of the dash's own form, with no extra row of lamps, dots or pods, unless the photo of the real thing has it? | `vr sheet PHOTO BOARD` |
| 6 | BOARD, BUILD | Does the blur test pass in every state: gear 7:1, live figures 4.5:1, print 2.5:1, and every pointer that is the only live reading 3:1 for speed and revs, 2:1 on a small gauge? **A hood view passes once over a light bonnet too, with the same limits** (gear 7, live figures 4.5, ring 3, print 2.5). | `vr glance FRAME --zone gear:X,Y,W,H:7 --zone speed:X,Y,W,H:4.5 --zone print:X,Y,W,H:2.5` |
| 7 | BOARD, BUILD | Is everything that never changes at p95 0.20 or less, or do you quote the brighter terms Lead · Design gave you? | `vr static STATE1 STATE2 ...` |
| 8 | BOARD, BUILD | Is TJX's own white pearl logo in the brand zone (until its file is there: the name TJX), at the size of a car's logo, readable at 1:1? No Porsche on anything new (TJX, 2026-12-22 21:52 UTC). | `vr crop --region ZONE` |
| 9 | BOARD | Is everything inside the envelope, no overlap, no gap under 10 px? | `vr render-svg BOARD.svg --guide`, then `vr tiles` |
| 10 | BOARD, PLATE, BUILD | **First: beside TJX's film render at the dash's own size, is it as real?** (`reviewers\film-bar\README.md`; the film decides light, exposure and depth.) Then: is a named photo of the real part beside ours at the same size, with diameters, ratios and colours measured on both? | `python -I D:\FH6\orchestrators\reviewers\film-bar\beside_film.py OURS SHEET.png`, then `vr sheet PHOTO@X,Y,W,H OURS@X,Y,W,H` |
| 11 | PLATE | On every light key: brightest 0.35 or less, p95 0.20 or less (print only: at most 0.75), rolled off and not cut off? | `check.py plate` |
| 12 | PLATE | Does every metal and glass part show a reflection that moves between two light keys? | `vr probe` on a patch of 100 x 80 px, `vr unwrap` for rings |
| 13 | PLATE | Does the ComfyUI master match its 1024 px base at 1:1, and do 2 x 2 tiles show no seam and no pattern? | `check.py tile`, `tools\asset-checks\a12\a12.py` |
| 14 | BUILD | Is the exe newer than your head, does every number name its log, does the flash test over the whole held shift and limiter say yes, and are HANDOVER, README and spec read once against the last board? | `vr flash SEQUENCE_DIR` |

**For the reviewers:** open the log behind a number before you say yes. Asset check and stage 4 look at the same photo sheet, because 3 of the 6 plates stage 4 sent back already had a PASS.
