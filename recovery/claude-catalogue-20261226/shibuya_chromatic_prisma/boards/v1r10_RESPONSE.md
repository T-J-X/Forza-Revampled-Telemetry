# ShibuyaChromaticPrisma board v1r10: answers to the v1r9 re-check

Penpot page fa52d927-f350-80ef-8009-07e03dfa6ec0, all four states edited the same way. Exports: v1r10_01_idle.png, v1r10_02_mid_cruise.png, v1r10_03_redline.png, v1r10_04_drift.png; sheet v1r10_sheet.png; crop v1r10_check\cruise_crop.png.

| v1r9 fix | What changed |
|---|---|
| 1 Glass | The graded "Glass · body" fill is hidden: the prism has no fill and the background inside it is #000000. The gear is drawn as seen through the prism: font 257 → 283 (x1.10) about its centre, displaced 8 px toward the apex (in drift along the tilted apex direction). Lateral colour along the same axis: blue image a further 7 px toward the apex, red image 5 px toward the base (fringes 7 and 5 px, up from 3 and 2, so they survive blur 4). One internal-reflection edge: a 1.5 px line at 0.30, 22 px inside the right face, from 30% to 72% of its length. |
| 2 Spectrum | Each band now has a sleeve: a wedge in the band's own colour (screen), 2 px at the exit face, 20 px at the tip, gradient 0.12k → 0.55k (k is the state's band level). The three bands are 18 px apart at the tip, red least deviated, blue most. The cores, halos and blooms follow their own band's centreline, and the white "fan tip core" is hidden because the bands no longer overlap. The G tip bead still marks the rpm. The N-SF11 wedge stays for the direction check. |
| 3 Levels | Lapped edges 0.34 → 0.26, screw rims 0.25 → 0.18, jaw outlines 0.12 → 0.06. The jaw outline ran along the lapped edge and stacked with it, which made the static 0.232. Probe of the collimator (1236,1858 84x52): max 0.157 idle, 0.167 cruise, 0.173 redline, 0.154 drift. The redline 0.173 is the live beam's bloom at the slit, not a static part. Arcs: the shift arc (0.47 → 0.30) and the 8k arc (0.40 → 0.18) run almost on top of each other near the 6 and 8; their overlap was the 0.31–0.38. 6k and 7k 0.40 → 0.34. |
| 4 Drift "2" | The numeral and its knockout moved 22 px along the right face's outward normal; the knockout clears the face line by about 7 px and the vertex by about 40 px. |
| 5 Tyre prisms | Recorded as outline-only in research\spec.md ("Board decision v1r10"). |

Still for the direction check, not the board: the N-SF11 wedge, and gear "10" (cap about 120 or a two-digit variant).
