# ChronoMultiverse board r3 (r3b) — orch-reviewers re-check (2026-12-08)
Requested by orch-psychedelic (request 20261201-1945). Rework re-check of `boards\r3b_02_mid_cruise.png` (state 02 only; `r3_02_*` ignored as superseded): one seat, hmi-design-director (hat 3C, with the glance, optics and TJX-verdict lines), fresh and once; no cold reviewer, no checker. Against `boards\r2_review_orch-reviewers\FINDINGS.md`. Evidence in `director\` (4K coordinates). Findings and yes/no only.

Evidence spot-checked by orch-reviewers with `visual-review probe`: left of the envelope (1110,1500 90x640) 11.6% lit, copper #332A22 — confirmed outside; below it (1200,2076 1440x60) 8.3% lit, max 0.927 — confirmed outside.

## New, and the first thing to fix: the board leaves the cockpit envelope
r2 had 0 px outside envelope+40; r3b has 11,945 lit px there. Coils and yoke run x 1120–2719 (envelope 1200..2640); the bridge rail is at y 2122–2124 and the speed digits reach y 2119 (bottom 2075). (`annot_overview.png` boxes 2–4, `stretch_full.png`)

## 1. Agreed fixes 1–8
| Fix | Holds? | Note |
|---|---|---|
| 1 crown | no | one continuous profile, sharp tips, tip highlights and dots yes; pool mirror not drawn; troughs float 6–8 px above the scale band (`crop_crown_left_4x.png`, `crop_front_8x.png`) |
| 2 front at 5,200 | yes (position) | front x ≈ 2029.5 → ≈ 5,205 rpm (±13); last spike 22 px vs neighbour 51 (0.43 of the neighbour, 0.28 of full crown height); drawn as half a cone with a vertical wall; lead spike no longer blue (`annot_front.png`) |
| 3 coils | yes for one state | 6 groups per arm; unlit windings dim copper (L 0.29, C 0.022, p95 0.034), no static orange; lit state NOT ASSESSED |
| 4 unit and numerals | yes | unit at the left end, ~14 px clear of the windings; numerals L 0.83 (lum 0.59) — still 3.5:1 at glance (V6) |
| 5 gear | yes | top no longer clipped (y ≈ 1737); stem ends on the pole face inside its ellipse; fringe moved to the build (`crop_gear_pole_2x.png`) |
| 6 speed in the bridge | no | fill gone; rim is a flat grey 1 px line (#2A2C2E, lum 0.025, same at x 1300/2000/2500), not an env-band rim; digits and bridge 44–49 px below the envelope |
| 7 slip footprint | yes (footprint, label) | track 72 < wheelbase 88, heading mark, "SLIP"; spike steps 1→7 NOT ASSESSED (one state); rear drops below y 2075 (`crop_slip_3x.png`) |
| 8 no hairline past the front | no | r2's line gone, but two new hairlines (y ≈ 1632/1636) run from x 2030 to ~2620 with a closing vertical (`sheet_front_r2_r3b.png`, `crop_redline_end_3x.png`) |

## 2. U-yoke: electromagnet or frame?
**Reads as a frame round the dash** — at glance a 1,596 × 424 px rectangle of uniform 1 px grey lines around gear, speed and slip; only the copper windings say magnet (`annot_overview.png`, `glance\r3b_02_mid_cruise_squint.png`). Physics (director 95%, under the 97% bar — check RESEARCH §4/§9 rig geometry): poles ~1,450 px apart give a field along the pool surface, not normal to it, which keeps a flat surface flat; ref 4 has the magnet under the fluid.

## 3. Is the crown the figure of the equation?
**No, though close on shape** (one profile, two ranks, sharp tips, broad U troughs). Not yet: troughs sit at the flat-pool level, so the figure stands wholly above the mean surface (ζ dips to −1.5A between peaks); heights not uniform (~59 px left, ~78 near 4,000, then 51 and 22 at the front — a uniform field gives equal heights then the one onset jump); front spike half a cone; a 6–8 px black gap above the band, so it does not rise from the pool.

## 4. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 19.5:1, speed 11.5:1 yes; crown 1.7:1 (r2 4.6:1 — regression), numerals 3.5, unit 1.7, MPH 1.9, G label 1.9, SLIP 1.6, G vial 2.2, slip drops 1.4, redline arc 1.7 |
| V7 | NOT ASSESSED | one state; unlit coils 1.2:1 leave room for a lit stage |
| V10 | no | static scale band and numerals outlast the live crown (p95 0.016) in the squint |
| V11 / OOP5 | NOT ASSESSED | one state; risks over 0.20: numerals 0.59, MPH 0.295, unit 0.245, band edge max 0.25. Fixed since r2: pole face p95 0.036 (was 0.927) |
| V15 | no | blurred refs: black mass of cones with dot highlights over pool and mirror; board: one row of short dashes over a grey rail (`ref_vs_crown_blur.png`) |
| V17 | no | pole face and copper nameable; yoke, arms, bridge, vial, drops are 1 px outlines |
| OOP2 | no | corners off yes; 11,945 px outside envelope+40; scale band a 1,400 px grey gradient track (#191D21→#20252B), no banding |
| TV1 | no | thin outlines, hero crown at 1.7:1 |
| TV2 | no | nearest rejected pattern: the flat outline sheet ("This is ass") |
| TV3 | no | crown a vector line drawing; no plate for yoke, coils or pole |
| TV4 | NOT ASSESSED | collapse wave, limiter fusion, fringe migration not drawn |
| TV5 | yes | side-on Rosensweig crown still its own idea |
| TV6 | no | reads as a line-art diagram in a rectangular frame |

## 5. Still open — smallest board fix
1. Envelope: coils inside x 1200..2640, speed baseline at y ≤ 2070, drop the bottom rail.
2. Yoke: make the arc band the pole face with windings on short vertical cores under its ends; drop the outer verticals and bottom rail (also fixes 1).
3. Crown at 1.7:1: a 2–3 px env-band streak (lum 0.3–0.5) on each front-rank flank, as ref 5, to reach ≥3:1.
4. Front spike: a whole cone at its lattice position at the jump height.
5. Equal heights up to the front; troughs ~⅓ spike height below the flat pool line.
6. One meniscus line merged into the band past the front; no closed end.
7. Pool mirror: mirrored tip highlights below the pool line at ~30%.
8. Scale band reads as a satin rail (family spec: not "a satin aluminium pipe"): black pool with a meniscus highlight only.
9. Static parts over 0.20 (numerals, MPH, unit): heavier weight at ≤0.20, or dim numerals away from the front.
10. Labels 1.6–1.9:1: heavier or larger to 4.5:1.
11. Slip drops 1.4:1 and touching the rail (read as pendant lamps): ≥12 px off the rail, rim ≥3:1.
12. G vial (tilt correct, 10.3° vs atan 0.18 = 10.2°): lower half black fluid with a lit meniscus and glass rim highlight, not an outline pill (`crop_vial_3x.png`).
13. Shift lights: catalog puts a top strip at y −292; here columns ~760 px (~18°) off the gear — confirm on the lit state, inside the envelope.
14. Faint inverted gear reflection (≤0.1) in the polished pole face.
15. "x1000" → "×1000".

NOT ASSESSED: V7, V11/OOP5, TV4, lit coils, slip steps 1→7, gear fringe and its migration, limiter fusion, collapse wave, hood fit, states 01/03/04, the light swing 02→04.
