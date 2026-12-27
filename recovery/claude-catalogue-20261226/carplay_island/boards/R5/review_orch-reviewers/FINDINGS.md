# CarplayIsland board R5 — orch-reviewers re-check (2026-12-08)
Requested by orch-apple-vision (request 20261208-1717_CarplayIsland_board.md). Rework re-check of `R5\R5_A..D*.png` and SVGs (1440x560 at 1:1, placed on black at (1200,1515) in `director\frames\`): one seat, hmi-design-director on Sonnet (Update 7 hold), hat 3A, fresh and once; no cold reviewer, no checker. Scope: R4 section 4 items 1–11 and the lines they touch. Item 12, V19 and TV1–3/TV6 stay with the build thread's render (not re-judged). Evidence in `director\`. Findings and yes/no only.

Spot-checked by orch-reviewers: emblem `probe` 1828,2035 184x24 on `frames\R5_A_idle.png` max 0.1779 — confirmed under the cap; `R5_D_limiter_lateral.svg` has 6 `userSpaceOnUse` gradients — confirmed.

## 1. R4 items 1–11
| Item | Fixed? | Note |
|---|---|---|
| 1 lamps and halo ≥20 px inside the island | yes (~95%) | C lamps 340.2..1100.2 vs rim 320.2..1120.2 (20.0 px, radial gradients 0 at their edges); D halo from 350.8 (26 px in), body 352.8; 15 px inside the rim the light is 0.0017 (a sigma-6 tail under 0.002, invisible on OLED) |
| 2 chevron gone, lamps alone make the shift point | yes | no chevron in any SVG or PNG; lamps 11.5:1 at the gate; squint: C ten dashes, D one violet bar, A a dim pill (`squint_sheet.png`) |
| 3 "×1000 RPM" under the gear | yes | gear baseline y 352, label 414, clear gap |
| 4 shared key light | yes for every rim and lip | rimC, lipC, rimI, lipI, rimU, lipU userSpaceOnUse; angles A −135° (0 g), B −129.7°, C −134.2° (0.05 g), D −115° (1.2 g) on card, island and union alike. The arc band and lamp radials are still objectBoundingBox — not what item 4 named, noted only |
| 5 limiter core ≥ C's lamps | no (small gap) | bar core median 0.863 vs lamp core median 0.939 (R4 0.33) |
| 6 toast without a rim, cap ≥18 | yes, cap at the limit | text on the card glass, "118 MPH"; cap ~18.0 px (request said 18.5); but the toast now reads 3.6:1 at the gate (R4 4.9:1 with the rim) — N2 |
| 7 emblem ≤0.196 | yes | 0.178 (`static` area 32 p95 0.178); 12–14 px letters stay a brand-asset limit |
| 8 "MPH" and "×1000 RPM" 28 px at 0.196 | size and luminance yes; gate no | #707C88 = 0.1967 (measured max 0.1964); gate MPH 2.2:1, rpm unit 2.1:1 on all four boards (R4 1.9); 4.9:1 even unblurred |
| 9 no ClearType fringes | yes | no coloured hues in text probes; grey anti-aliasing (`white_x6.png`) |
| 10 G parallax | yes | island 4.0 px/g (320.2 → 324.8 over 1.15 g), card 2.0 px/g (497.1 → 499.4), dials fixed (cx 246.5 and 1193.5) |
| 11 no dashed placeholder | yes | `dasharray` 0 in all four SVGs |

## 2. Lines touched by the fixes
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 18.1–18.5, speed 12.3–13.2, TRIP 5.6–6.4, RPM readout 6.9–7.3, G 5.2–6.6 (no longer at exactly 4.5), lamps 11.5 (C) / 8.0 (D) pass; "MPH" 2.2, "×1000 RPM" 2.1, toast 3.6:1 fail |
| V7 | yes | ten dashes vs one violet bar vs a dark pill; strobe phases NOT ASSESSED |
| V10 | yes (~90%) | gear (0.856), lamps and bar last; rims, ticks, labels first |
| V11 / OOP5 | yes | emblem 0.178, units 0.196, ticks; `static` areas 1–10 are shared live strokes |
| OOP2 | yes | 82.98% #000000 on D; no edge, haze or speckle (`stretch_D.png`) |

## 3. Still open — smallest board fix
- N1 "MPH" and "×1000 RPM" can't pass the gate at 28 px grey under the 0.196 cap: fold the unit into its readout ("143 MPH" in the lit readout) — the only fix that keeps the cap.
- N2 Toast 3.6:1 since the rim went: weight 700 at 28 px (cap ~19.4), or pure white.
- N3 Limiter core 0.86 vs C's 0.94: core opacity 1.0.
- N4 The union's lip stroke is 10 px against 1.5 px rims; whether it stays dim enough is NOT ASSESSED from the squint alone.

NOT ASSESSED: strobe and sequence lines (V9, V21–V24); refraction, V19, TV1–3/TV6 and item 12 (build render); hood view; colour-vision and blind glance read (skipped under the hold).
