# GlyphDotMatrix board r4: orch-reviewers re-check (2026-12-08)

This re-checks the rework that orch-retro requested (20261208-1900_GlyphDotMatrix_rework.md) against `r3\review_orch-reviewers\FINDINGS.md`. Under the pace hold (Update 7) there was one seat: hmi-design-director, hat 3C, on Sonnet, looking once. There was no cold reviewer and no checker. The evidence is in `director\`. spec.md was read at d1ae4024 (PR #92). Answers are findings and yes/no only.

Spot-checks by orch-reviewers:
- `static` over the four frames gives p95 0.162, the same as the director's figure.
- The crown `probe` 1585,1625 60x40 on `02_mid_cruise.png` gives max 0.1950 (r3: 0.2566), the same as the director's figure.

## 1. R3 items N1–N12 and point 6

| Item | Closed? | Evidence |
|---|---|---|
| N1 red keeps its body | yes | red p95 0.294; red band 4.2:1 at the glance (r3: 1.5:1) (`revred03_x2.png`, `glance_redband03\`) |
| N2 column 0 | yes | 0.162 at idle; live body otherwise; not in the static areas |
| N3 red from `shift_rpm`, scale per car | yes in spec.md | generator still hard-codes 7000/8000, which is fine for a still |
| N4 crown and top dots | yes | crown 0.195, top dots 0.181; the operating point is live (0.257) |
| N5 super-dots 30 px | yes | shift lights 9.8 / 9.7:1; 0.467 / 0.458 against the speed's 0.408 / 0.373 |
| N6 labels | **partly** | larger, but at the glance: scale "4" 1.7:1, km/h 2.1, BRK 1.9, BST 1.6 (all < 4.5). Static max 0.192–0.196, so the cap holds. Larger type did not pass (`glance_02_mid_cruise\`) |
| N7 PI top on 1600 | yes (within 3 px) | ink top about y 1602–1603 (`annot_pi02.png`) |
| N8 dyno panel dropped | yes | probe median 0.0000; no rectangle in stretch (`stretch_01.png`, `stretch_03.png`) |
| N9 gear lens centred | yes | 34 px top and bottom, 28 px each side (`gear02_x2.png`) |
| N10 one label weight | yes (generator) | every `txt` is 600; the rendered font was not checked |
| N11 brake fills left to right | yes | `brake04_x2.png` |
| N12 no alpha halos at build | yes in spec.md | the generator still uses alpha halos (lines 43, 54), which is fine for a still |
| Point 6 lid sheen | yes as drawn | top band median 0.019, max 0.053; reads as a lighter band at 1:1 (`lid_top_x3.png`); still a gradient, not glass |

## 2. Checklist lines

| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 10.7–11.1, speed 6.0–7.0, shift 9.7–9.8:1 pass; labels 1.6–2.1:1 and dyno 2.3:1 (needs 3:1) fail; PI/DRIVE 1.7:1 is logged shy |
| V7 | yes for the stages drawn | strobe off phase and the red-pair stage NOT ASSESSED |
| V10 | yes | gear 0.56 > shift 0.47 > speed 0.41 (03); rev bar and brake row stay below the speed in 04. Was no in r3 |
| V11 | yes | static p95 0.162 |
| OOP5 | yes | every static part ≤ 0.196; the 0.96 "gear" area is shared strokes of the four pictures. Was no in r3 |
| V15 | yes (both orders) | refs ref_07, ref_34 (`v15_sheet_board_refs.png`, `v15_sheet_blur.png`); lid flat where the refs show glass |
| V17 | no | materials unchanged; the round-4 spec line logs them for the build thread |
| OOP2 | yes | 100% off outside the envelope in 01 and 03 |
| TV1, TV2, TV3, TV6 | no | flat vector; no Blender or ComfyUI plate; the 2027 half is not on the board |
| TV4, TV5 | yes | — |

## 3. What the board, not the assets, still has to fix

1. **Labels below 4.5:1** (scale numerals, km/h, BRK, BST at 1.6–2.1:1). A static label can't pass at 0.20 by size alone, as this round showed. Smallest fix: log a label exception with the measured figures in spec.md, as PI/DRIVE have. The alternative is to fold km/h into the speed readout and make BRK and BST part of their bars, then re-run `glance` with the same zones. This is the cross-dash defect "labels under the 0.20 cap".
2. **Dyno 2.3:1 against 3:1.** The curve is learned, so it is live and may go up to the spec's 0.30. Raise the dot intensity from 0.55 to about 0.75 and re-measure. Whether that reaches 3:1 is unmeasured.
3. **spec.md:**
   - The Phase 6 "Procedural only" line contradicts the round-4 build-thread materials line. Edit it to point at the round-4 line.
   - Name TV1 and TV2 in the build-thread list; only V17, TV3 and TV6 are named.

Nothing else on the board blocks the build thread.

## Not assessed

- The five-second blind read of "118": cold reviewer deferred under the hold. Measured only: speed 7.0:1, three separate glyph masses.
- Strobe off phase and intermediate shift stages.
- Glance over the cockpit composite.
- Motion, flash and the gear-change raster.
