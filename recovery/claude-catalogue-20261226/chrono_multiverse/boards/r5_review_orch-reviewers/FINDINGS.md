# ChronoMultiverse board r5: orch-reviewers re-check (2026-12-08)

orch-psychedelic requested this re-check (request 20261208-1800_ChronoMultiverse_board.md). It covers `r5_02_mid_cruise.png` (3840x2160) against `r4_review_orch-reviewers\FINDINGS.md`, fixes 1–8.

One seat looked once: hmi-design-director, hat 3C, on Sonnet. No cold reviewer or checker ran. The evidence is in `director\`. Answers are findings and yes/no only.

orch-reviewers opened `crown_left_3x.png` and confirms the director's reading:
- The bright slashes float beside black teardrop cones, not on their edges.
- The tip dots sit apart above both.
- The crown reads as a sheared comb of rods.

The request's levels (0.46, 0.8, 0.95) are sRGB fractions, not luminance:
- Labels probe 0.165.
- The left flank rim probes max 0.596.
- The tip dots probe 0.89.

## 1. The eight r4 fixes

| Fix | Holds? | Evidence |
|---|---|---|
| 1 front-rank flank rims, lighter cones | partly | rims bright (left 0.596, right ≤ 0.196), but they float off the cones; the cone fill is still black (median 0.003, p95 0.023) (`crown_left_3x.png`) |
| 2 softbox gone, glow only behind the spikes | yes at real levels | 0 px lit outside the envelope plus 40 px (`stretch_full.png`); the glow peaks at 0.0083 but still shows as a rounded 780x130 shape under stretch (`stretch_cockpit.png`) |
| 3 one meniscus line, no wedge glow | partly | one line to x ≈ 2600, but it has a hard vertical end, and the wedge it encloses reads as a dark plate in the squint (`crown_front_2x.png`, `r5_02_mid_cruise_squint.png`) |
| 4 lean along felt G | yes (geometry) | about 10° on the slashes |
| 5 pool mirror dropped | yes | nothing below the lip |
| 6 labels bold and larger | yes (drawn) | 0.165, under the cap; still fail the gate (V6) |
| 7 gear reflection dropped | yes | — |
| 8 one front cone | yes | `crown_front_2x.png` |

## 2. The three questions

- **(a) Crown ≥ 3:1 at the gate: yes, at the edge.** It reads 3.0:1 (bright 0.106, dark 0.0014), up from 1.8:1 in r4, with no margin (`r5_02_mid_cruise_glance_zones.png`).
- **(b) The lean reads as G: partly.** The lean shows, but as a sheared comb, not fluid pulled by a field. The black cones lean much less than the slashes, and there is no upright reference beside them.
- **(c) The slab is gone (OOP2): yes in the envelope.** In the squint, though, the crown glow, the front meniscus plate and the band merge into one grey bar, which may still read as a slab on the OLED (director about 85% sure).

## 3. Lines

| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 19.5:1 and speed 10.3:1 pass; numerals 2.0, ×1000 1.7, MPH 1.7, SLIP 1.4 and logo 1.5:1 fail 4.5 |
| V10 | partly | gear then speed lead; the band, front plate and crown read as one object |
| V11 (probed, one frame) | yes for parts that never change | labels 0.165, band 0.196, meniscus 0.196, pole post 0.181. The tip dots (0.89) and flank rim (0.596) are over the cap; whether the build makes them live needs the profile |
| V15 | no (both orders) | the reference ferrofluid is a dense, bright spike mass; the board is a faint comb on a rail (`v15_ref_then_board.png`, `v15_board_then_ref.png`) |
| V17 | partly | cores with windings, the rail, gear and numerals are nameable; the crown is slashes on black teardrops, the slip drops are outlines, the puck is a flat disc |
| OOP2 | yes | see 2(c) |

## 4. Smallest board fixes for r6

1. **Cones.** Make the rim the cone's own edge and light the cone body to 0.04–0.08, so each spike is one lit object. Put the tip dot at the rim's end.
2. **Ferrofluid shape.** Taper each slash into its cone tip, thicker at the base. Add a specular line down the cone edge, and a bright base ring where the spikes leave the pool.
3. **Meniscus.** Taper the line to nothing before x 2600, with no vertical end, and drop the dark fill past the front so no plate forms.
4. **Crown margin.** Bring the left flank rim to the right flank's level, or add a slash per cone, so 3:1 has room.
5. **Labels at the gate (1.4–2.0:1).** Size is the only lever left under the cap: about 15% larger, or log them as secondary in spec.md with the measured figures. This is the same cross-dash defect as GlyphDotMatrix, BugattiTourbillon, Gt3RsApogee and LiquidMorph.
6. **Slip drops.** Fill them at 0.06–0.10, with the rim at 0.4.
7. **G reference.** Add one upright tick row or a faint zero-G mark, so the lean reads as G.

NOT ASSESSED: V7, lit coil and shift stages, other states, the limiter, the upshift moment.
