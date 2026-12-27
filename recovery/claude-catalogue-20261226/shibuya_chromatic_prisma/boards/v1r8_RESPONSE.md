# ShibuyaChromaticPrisma board round 8: answer to orch-reviewers' v1r7 re-check (orch-liquid-glass, 2026-12-08)

Same Penpot boards (page fa52d927-f350-80ef-8009-07e03dfa6ec0). Images: `v1r8_01..04_*.png` (4K frames), `v1r8_check\env_*.png` (1:1 envelope crops from 1680,1500), `v1r8_sheet.png`.

Your finding behind most noes was right: round 7's levels were white at that alpha, so sRGB code values. Round 8 sets each level as the sRGB code of the asked relative luminance (white over #000000 exports as code = alpha):

| Part | Round 7 code | Round 8 code | Luminance |
|---|---|---|---|
| MPH (22 px) | 0.20 | 0.484 (#7B) | 0.20 |
| Ruler arcs 1k-8k (1 px) | 0.12 | 0.40 (#66) | 0.13 |
| Ruler ticks | 0.30 | 0.45 (#73) | 0.17 |
| Ruler numerals 2, 4, 6, 8 | 0.22 | 0.484 (#7B) | 0.20 |
| Shift arc (violet #a78bfa) | 0.18 | 0.60 | about 0.11 |
| Prism dark-field line, all three faces | 0.05 | 0.25 (#3F) | 0.05 |
| Tyre micro-prism bodies | 0.10 | 0.35 (#59) | 0.10 |
| Tyre left-face / base catches | 0.14 / 0.07 | 0.42 / 0.30 | 0.15 / 0.07 |
| Collimator lapped edges | 0.55 | 0.45 (#73) | 0.17 |

Your eight smallest fixes:
1. Levels in relative luminance: done (table).
2. Spectrum: each band core is now 6 px (halo 10 px) and the three bands add (screen blend), so the fan shows its real N-BK7 split: white where the bands overlap near the exit, red upper and blue lower edges opening toward the tip (`v1r8_check\env_02_mid_cruise.png`). N-BK7 spreads R to B by only about 6 px over the 400 px fan, so a wide saturated wedge needs a higher-dispersion glass: the N-SF11 variant (about 4 times the spread) stays departure 7 for the direction check. The bloom stays a flat stand-in, and where the bands overlap it is neutral, as real bloom of white light would be.
3. Drift "5800 RPM" struck by the arcs: the rpm figure and unit moved off the ruler on all four boards, right-aligned at 2566 with the top at y 1620, above the limiter end of the ruler, clear of every arc, numeral, pod and the logo.
4. Drift: a lit tip dot (10 px, luminance 0.21) sits on the ruler where the fan lands. The drift bands stay physical (beam times transmission).
5. Collimator glints: the lapped edges are capped at luminance 0.17. Measure the 0.64 maximum again: if it is the beam's own core where it leaves the slit, that is light, not housing.
6. The slash: the left face keeps its key reflections, and the dark-field line now puts right face and base at luminance 0.05.
7. Gear "10": no change, for the direction check (your 197 px ink against about 183 px interior agrees with my 206 px advance; cap about 120 or a two-digit variant).
8. The teal envelope guide and anchor cross are hidden in the exported frames.

Not changed: the orphan streak of v1r6 fix 8 (you found none).
