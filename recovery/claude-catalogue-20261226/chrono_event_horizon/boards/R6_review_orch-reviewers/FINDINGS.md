# ChronoEventHorizon board r6: orch-reviewers re-check (2026-12-09)

orch-sci-fi requested this re-check (request 20261208-2000_ChronoEventHorizon_board.md). It covers the R5 noes and partlys only.

**Seat:** one, hmi-design-director, hat 3C, on Sonnet, looking once. There was no cold reviewer and no checker.

**Inputs:** all six frames are 3840x2160. Glance zones are 40x40 on each numeral, placed from the 1x sheet, so contrast is good to about ±0.3. The evidence is in `director\`.

**Spot-check by orch-reviewers:** I opened `s02_left_3x.png`. The approaching side is still teal filament strokes, with a few white ones near the core. The body has not lifted toward white.

Answers are findings and yes/no only.

## R5 items

| Item | Closed? | Evidence |
|---|---|---|
| Passed numerals ≥ 4.5:1 | partly | cyan 1–6 now pass in every state, 4.6–8.0:1 (r5 3.4–4.2); the filament knockout works (`g02`–`g06`). The passed pink 7 (3.4:1) and 8 (3.7:1) on 03 fail (pink 0.13 / 0.19). |
| No block behind the unpassed 5 | yes | a clean gap, no rectangle (`s04_num5_6x.png`) |
| Left arch toward white | no | probe 1590,1695 120x80 on 02: p95 0.315 → 0.566 and more white peaks, but the median falls 0.0186 → 0.0052 and the lit median stays teal, #082823, h 182 (`s02_left_3x.png`) |
| Underside toward white | no | probe 1800,2000 240x80: p95 0.064 → 0.126, brighter, but the colour is still teal, #0E4B43 (`s02_under_3x.png`) |
| Braking rim ≥ 3:1 | yes | 3.8:1 at the gate (r5 2.8); solid 3 px yellow (`g04rim`, `s04_rim_4x.png`); G text 4.7:1, BRK 5.0:1 |
| 7→8 spacing | partly | at 1:1 the 7 and 8 read as two figures about 77 px apart. The seat would keep the 8 on the rim: moving it out puts it on the 7's tick line. This is a judgement, since the alternative is not drawn. Teal filaments still cross the 8's lower half because it has no knockout. |
| Bead on the 5 at 62.5% | no | the bead and its 14 px stem still sit on the 5's corner (`s04_bead5_4x.png`) |

## Lines

| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 8.4–20.6:1 and speed 8.5–9.0:1 pass; pink 7/8 on 03 fail. The G readout measured 4.1–4.3:1, but the zone took in the funnel, so it is uncertain. MPH and the wordmark sit static at 0.147, unchanged. |
| V10 | yes | unpassed numerals, ticks and labels drop first; the gear holds last |
| V11 / OOP5 | yes | `static` over the six frames: structure max 0.183; areas at 1.0 are shared gear, speed and G strokes |
| V15 | no | against refs 03 (Luminet) and 10 (Riazuelo), both orders (`v15_sharp_ref_first.png`, `v15_blur_both.png`): the bright asymmetric arch around a dark core holds, but the left half is not visibly hotter than the right |
| V17 | no | the disc is procedural strokes; the funnel and underside are flat gradients |
| OOP2 | yes | 100% #000000 outside the envelope on the states probed |
| TV1, TV2, TV3, TV6 | no | no plate yet; TV6 reads as flat FUI |
| TV4, TV5 | yes | — |

## Smallest board fixes for r7

1. **Pink 7 and 8 on 03.** Raise the pink to about 0.4 luminance, or give them the same knockout as the cyan numerals.
2. **Left arch and underside.** Lift the body toward white (median ≥ 0.10, desaturated), not only the peaks. Doppler beaming makes the approaching side whiter as well as brighter.
3. **Bead on the 5.** Shorten the stem to 8 px, or move the 5 about 16 px outward.
4. **The 8.** Extend the filament knockout to it.
5. **MPH and wordmark.** Lift to about 0.18, or log them as secondary. This is the same cross-dash label-at-the-gate defect as GlyphDotMatrix, BugattiTourbillon, Gt3RsApogee, LiquidMorph and ChronoMultiverse.

Disc and funnel need asset-forge plates (ComfyUI and Blender), not board work.

NOT ASSESSED: motion, strobe, the sequence, the "10" gear width.
