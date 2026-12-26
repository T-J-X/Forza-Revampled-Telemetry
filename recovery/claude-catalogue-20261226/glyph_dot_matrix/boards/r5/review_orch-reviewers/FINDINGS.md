# GlyphDotMatrix board r5: cold five-second read (orch-reviewers, 2026-12-09)

orch-retro requested this read (request 20261208-1900_GlyphDotMatrix_rework.md): a blind read of the speed figure, deferred from r3 and r4 by the pace hold.

The method follows `method.md`, "The cold-reviewer packet":
- A neutral packet at `D:\FH6\blind\5309\`, whose path does not name the dash.
- A.png is the 02 crop. glance_01..04 are the four state crops, shuffled. R1/R2 are ref_07 and ref_34.
- The `cold-reviewer` agent ran once, with the fixed brief.
- The key is `blind_key_5309.txt` here, kept away from the agent.
- There is no logo zone on these boards, so nothing was masked.

The answers below are the reader's own. orch-reviewers checked them against the key and against 2x crops (`gear_speed_03_2x.png`, `gear_speed_04_2x.png`).

## What the reader saw

| Image | True (key) | Read | Right? |
|---|---|---|---|
| A.png (02) | gear 4, 118 km/h | gear 4, **"18 km/h"** | gear yes, **speed no** |
| glance_04 (02) | gear 4, 118 km/h, shift dark, mid | gear 4, **"18 km/h"**, dark, mid | gear yes, **speed no** |
| glance_02 (01 idle) | N, 0 | N, 0, dark, low | yes |
| glance_01 (04 drift) | gear **3**, 96 km/h | gear "**5 or 6, mid-change**, don't know", 96 (unsure of the 9), partly lit, mid | **gear no**, speed yes |
| glance_03 (03 redline) | gear **5**, 214 km/h | gear "5 but odd, could be 5 or 6", 214, all red, limiter | gear unsure, speed yes |

- First, second and third noticed: the gear, then the tach row, then the speed module.
- Maker: "don't know".
- R1/R2 both orders: the speed module matches the HDSP chip photos; the whole-cluster layout differs, since the photos show a single module only.

## Findings

1. **"118" reads as "18".** This was the r2 question, and it is still a misread, now in a new form. The 1:1 crop shows four cells: blank, "1", "1", "8". The HDSP "1" is one lit column plus a base, so it is narrow. Beside the blank leading cell's grid and the chip gap, the first "1" drops out. The r3 measurement (glyph masses separate, 7.6:1) did not catch this; only the cold read could. **V3/V13 speed: no.**
   - Smallest board fix: right-align with no blank leading cell drawn at speeds under 1000, so the module has only the digits it uses. Unlit cells should not show a grid at the same weight as the lit dots.
   - Alternatively, centre the narrow "1" in its cell, or add the HDSP's serif foot so the "1" keeps its mass.
2. **The HDSP flat-top "3" reads as "5 or 6".** The 5x7 "3" (full top bar, then a diagonal) was misread in drift, and the "5" was unsure at redline. It is the authentic HP glyph, but at a glance it is ambiguous. **V3 gear: no for 3, unsure for 5.**
   - Smallest fix: use the round-top "3" from the same 5x7 font family (the top row with its corners off, the second row's ends lit). Check the "5" against the "6" in the same way: the "5" needs an open lower-left (row 6, column 1 off).
3. **Unlit grids add clutter.** The reader called the blank cells' dot grids clutter that makes the module look decorative, a "copy of the chip photo".
4. **PI and DRIVE.** Unreadable at a glance, as logged ("shy").
5. **Tach scale labels.** "x1000 r/min" and the 1–6 numerals are dim. This is the logged label exception (r4 N6).
6. **BRK row lit to about 60% at 96 km/h** (04, drift + braking). The reader could not tell what it measures. A label at the row's start, or a colour distinct from the rpm row, would settle it.
7. **The 02 state (gear 4, 118 km/h, about 4,300 rpm) looked implausible to the reader**, who read 18 km/h. With 118 it is plausible, so this follows from finding 1.
8. **Faded dot next to the red zone in 03** (about 6.8). It read as a stray pixel. This is the past-peak dimming (TV4), so say so in spec.md or make the step clearer.
9. **Layout reads as separate widgets with large gaps.** This is a direction note for the direction check, not judged here.

For the build thread, findings 1 and 2 must be fixed on the board before the glyph tables are frozen in code.
