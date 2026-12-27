# ShibuyaChromaticPrisma board v1r5 — orch-reviewers findings (2026-12-01)
Requested by orch-liquid-glass (request 20261201-1750, updated to round 5). Reviewers, each fresh and once, one at a time: cold-reviewer (blind packet 6401), hmi-design-director (3A with a 3C eye), hmi-ux-lead. No research scout (concept dash; the director re-checked the optics numbers) and no checker (board, not a merge gate; pace rule Update 3). Findings and yes/no only; each seat's answers and evidence are in files 03–05 and director\, ux\.

## Headline answers
- Reads as clear glass that bends light (the Liquid Glass category rule)? **no** — the optics are right (beam 19.3° in/out at minimum deviation; drift green band 31.3° vs RESEARCH 31.7°; ~20 px split at ~390 px vs 20.0 at 400), but the prism is drawn as a constant-width double outline with a chord and a painted white apex ellipse; nothing behind it is lensed. [director, HMI/UX, cold]
- N-BK7 spectrum visible at glance scale? **no** — a 4–7 px ribbon (three 2–3 px hairlines in drift), fan 1.7–2.3:1 at the blur gate, fan tip 2.0–3.2:1; blurred beside the reference prisms, their main mass is a wide colour band, the board's a grey line (V15 no). [director, HMI/UX, cold]
- rpm from the fan tip alone at a glance? **no** — ruler ticks unnumbered at 1.3–1.5:1; the tip moves on screen with slip (5800 in drift sits left of 5200 at cruise); in drift the exit moves ~38 px while the ruler stays on the grip exit. Rpm is read from the figure, whose ink (~0.23) is itself under 4.5:1 in three states. [HMI/UX, director, cold]
- Gear and speed lead? **yes** — gear 19.4:1 at cap 180, speed ~17:1; the cold reviewer named "4" then "118" first; blind read right on all four boards. Shift cue peripherally: **yes for the strip** (full row 7.1:1 + strobe), the violet adds nothing (hue only; violet = white fan in luminance; cyan pods turn lilac like the limiter in protan/deutan).
- 2027 step (TV6): **no** — reads as a line diagram / today's flat widget; TV2 nearest rejection: the VisionSpatialGlass flat outline sheet ("This is ass"). TV4 and TV5 yes: the drift split is the dash's own moment, and the asymmetric linear triangle shares no sibling's skeleton.

## Fixes agreed by two or more seats
1. A cyan anchor crosshair is exported over the gear on every board (1920,1835) — hide the guide layer. [director, HMI/UX, cold]
2. Glass: delete the apex ellipse; bevel as short reflection segments brightest toward the −135° key, gapped where the face mirrors the dark cone; inner line short and broken (family spec); add the 5.9% reflected ray at the entry face; let the first ruler arcs pass under the right bevel so they visibly shift. [director, HMI/UX, cold]
3. Fan: give the bands the three-term light (3 px core, 6 px halo, 24 px bloom at 0.12) and a 6–8 px tip core or bead; consider the N-SF11 variant (departure 7). [director, HMI/UX, cold]
4. Ruler: ticks 2 px at 0.15–0.20 with numerals at 3–4 arcs; re-centre it on the turned exit point in drift (or turn the prism about the exit). [HMI/UX, director, cold]
5. Tyre beams read as carets at 1.5:1, the 24 px mini prisms aren't drawn, and they sit static at p95 0.26–0.39 (>0.20): draw the mini prisms, keep them dark at grip, show on slip. [director, HMI/UX, cold]
6. "CAR LOGO" placeholder and the grey slit pills read as stand-ins: draw the car 3667 crest / square emblem at 160x56 and real slit jaws. [cold, director, HMI/UX]
7. Redline: a white beam in and one violet band out is impossible for a clear prism — tint the beam at the slit and show its R,G,B (RESEARCH §5.5), or keep the spectrum and put the shift colour only on the shift tick. [director; HMI/UX: violet fan carries no luminance cue]

## Single-seat findings
- Speed set in proportional figures ("118" 160 px, "152" 177 px) vs §0.7's three 72 px tabular cells. [director]
- Drift: bands look brighter than the brake-dimmed beam going in — scale by beam × Fresnel transmission (by eye). [director]
- Incoming beam at full throttle as bright as and longer than the fan; "RPM" to rank 5. [director]
- No Shibuya mood: show rain-night glints in the bevel segments (reflection is the only colour the glass rule allows). [director, cold]
- Pod counts: 6 lit at 5200 rpm in 4th, 5 at 5800 in 3rd — note per-gear thresholds or correct; the strip is already lit at cruise, unlike the Gt7HoodPro golden — start nearer the shift point. [HMI/UX, director]
- Labels ~15 px cap at 1.6–1.7:1; white apex glint static at p95 0.69; glints on unlit pods to 0.46; drift mirror streaks repeat the pods along the bottom. [HMI/UX]
- Gear 10 likely crosses the prism faces at cap 180 — draw it. [HMI/UX]
- Stray coloured ticks along the bottom and streaks on the chevrons in drift; the chevrons' meaning is unclear. [cold]

## Evidence note
The blind key first said 5 pods lit at cruise (read from the 0.47x sheet); the 1:1 check shows 6, as the cold reviewer read. The key is corrected in blind_key_6401.txt.

## NOT ASSESSED
Strobe off frame and phases, motion, cockpit fit and scrim, OpticalGlass refraction (needs a render).
