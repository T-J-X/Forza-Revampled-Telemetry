# ChronoMultiverse board r4 — orch-reviewers re-check (2026-12-08)
Requested by orch-psychedelic (request 20261208-1655_ChronoMultiverse_board.md). Rework re-check of `boards\r4_02_mid_cruise.png` (state 02 only): one seat, hmi-design-director on Sonnet (Update 7 hold), hat 3C, fresh and once; no cold reviewer, no checker. Against `r3_review_orch-reviewers\FINDINGS.md` (smallest fixes 1–15). Evidence in `director\`. Levels are relative luminance. Findings and yes/no only.

Spot-checked by orch-reviewers: left of the envelope (1110,1500 90x640) and below it (1200,2076 1440x60) both 100% #000000 — confirmed back inside the envelope.

## 1. Fixes 1–15
| Fix | Holds? | Note |
|---|---|---|
| 1 envelope | yes | `stretch`: 0 px not off outside envelope+40 (r3b 11,945) (`stretch_full.png`) |
| 2 pole-face band + two wound cores, arms and bridge gone | yes | two cores, 6 copper winding groups each, inside the envelope; dim and unlit at 5,200 (`core_left_2x.png`) |
| 3 crown contrast | no | 1.8:1 at the gate vs 3:1 (r3 1.7) (`r4_02_mid_cruise_glance.png`); a softbox ≤0.06 can't get there (ceiling ~2.2:1; actual max 0.029); the 2.2 px flank streaks show no gain in squint |
| 4 front spike a whole cone | partly | the front ends in two small cones (~0.43H and ~0.25H) — the second adds a tail not asked for (`crown_front_2x.png`) |
| 5 equal heights, ζ +H to −H/3 | yes (~90%) | heights equal along the arc, U troughs to the band top; −H/3 depth needs the Penpot geometry (`crown_left_2x.png`) |
| 6 one meniscus line past the front | mostly | line into the band, no outline on the rank fill; a short end tick remains at ~x 2615; a solid black wedge between the meniscus and the band reads as a slab on the softbox |
| 7 pool mirror | no | only thin outline loops below the lip, no mirrored tip streaks at 2x |
| 8 band as a dark pole face, one top highlight | yes in structure | still reads as a grey satin rail with ticks (edge p95 0.015, max 0.196) |
| 9 numerals | yes | p95 0.181 (in the 0.175–0.20 aim); 2.0:1 at the gate (thin text under blur) |
| 10 labels | partly | unit and MPH 0.2006 (0.0006 over the cap), SLIP ~0.10–0.20, logo wordmark 0.18 — ~5:1 raw, 1.6–2.0:1 at the gate |
| 11 slip drops 12 px clear | yes for spacing | 1.6:1 at the gate; still thin ~20 px outlines |
| 12 G vial removed, G as spike lean | no | at 0.18 G the spikes read vertical; felt G does not read at all in this state |
| 13 shift lights as windings | yes | inside the envelope; lit state NOT ASSESSED |
| 14 gear reflection in the pole face | no | not visible, even in the stretch |
| 15 "×1000" | yes | `core_left_2x.png` |

## 2. Crown as the figure of the equation, ≥3:1
Figure: **yes** — equal heights, U troughs, a whole cone at the front (r3 open points 4–6). ≥3:1: **no** — 1.8:1 (full frame).

## 3. Electromagnet or frame
**Electromagnet** (reviewer ~80%, under the 97% bar) — the frame is gone; two cores with copper windings under a curved pole-face band read as a pole piece on two coils. Doubts: windings dim and thin; at squint the cores are two faint grey posts. The lit state settles it.

## 4. The softbox
- Static, blurred, dim: **yes** — right side p95 0.0275, max 0.0286; left edge max 0.0069 (far under 0.06 and the 0.20 cap).
- Not a haze or slab (OOP2): **no** — `stretch` shows a ~1,400×160 px soft-edged rounded rectangle across the span, lit past the front; in the squint it outlasts the crown and reads as the object, a grey slab (`r4_02_mid_cruise_squint.png`, `stretch_crop.png`).

## 5. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 19.5:1, speed 10.0 yes; crown 1.8, numerals 2.0, unit 1.9, MPH 2.0, SLIP 1.6, logo 1.7 fail |
| V7 | NOT ASSESSED | one state |
| V10 | no | gear last and numerals first, but the live crown disappears into the softbox slab |
| V11 / OOP5 | partial | numerals 0.181, pole face 0.015, softbox ≤0.029 under the cap; unit and MPH 0.2006 just over; lit states NOT ASSESSED |
| V15 | no (both orders) | blurred, the reference is a big bright mass of lit metallic spikes, the board a faint grey slab with a faint comb (`ref_vs_crown_blur_r4.png`); the reference used is top-down — a side-on reference would be fairer |
| V17 | partial | cores, windings, pole band, gear, numerals nameable; crown a vector silhouette, slip drops outlines, softbox a panel |
| OOP2 | no | the softbox slab (section 4) |
| TV1 | no | crown under the gate, the rest hairline-thin |
| TV2 | no | nearest rejection the flat outline sheet ("This is ass") via the thin loops and drops; the softbox is the nearest thing to a single slab |
| TV3 | no | vector crown and band; no plate for pole face, cores, windings |
| TV4 | NOT ASSESSED | one state, no signature moment drawn |
| TV5 | yes | side-on crown and the two-core band are the dash's own |
| TV6 | no | cleaner than r3b, still a diagram with a haze panel |

## 6. Still open — smallest board fix
1. Crown ≥3:1: a bright rim on the front-rank flanks (luminance 0.3–0.5, 3 px) and a lighter cone fill — the softbox can't do it under 0.06.
2. Softbox slab: only a soft vertical glow behind the live spikes, fading to black past the front.
3. Black wedge past the front: one meniscus line only; remove the end tick at ~x 2615.
4. G: a visible lean per row (several degrees at 0.18 G), or a G cue that is not a pool.
5. Pool mirror: mirrored tip streaks at 30% below the lip.
6. Labels and slip drops: heavier and larger, rims ≥3:1; unit and MPH at ≤0.20.
7. Gear reflection: lift to a visible 0.05–0.1, or drop the claim.
8. Tail past the front: remove the second small cone, or keep one cone and its drop.

NOT ASSESSED: V7, TV4, lit coils and shift stages, states 01/03/04, hood fit, limiter, collapse wave, the light swing 02→04.
