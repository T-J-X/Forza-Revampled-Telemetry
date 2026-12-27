# GlyphDotMatrix board r1 — orch-reviewers findings (2026-12-01)
Requested by orch-retro (request 20261201-1740). Reviewers, each fresh and once: cold-reviewer (packet D:\FH6\blind\6601, neutral path), hmi-design-director (3C, also covering the HMI/UX glance lines under the pace rule). Concept dash: no research scout; no checker (board, not a merge gate). Findings and yes/no only; answers and evidence in 03–04 and director\.

## The requester's questions
1. Proposal A (yellow, red only on the shift dots) or B (all HP red)? **A yes, B no.** B fails the gear 7:1 (6.0) and speed 4.5:1 (3.6), breaks the family red rule, and in cvd the limiter cue is lost; A is backed by ref_26, the real yellow part. Keep B as an OSD colour option only. [director; cold saw A]
2. Rank at the blur gate: **order yes, rev bar no.** Gear leads (10.2–10.4:1; cold reviewer noticed it first), then speed (6.3–6.8:1) and lit super-dots; the dyno stays ≤30% (p95 0.053). But the rev bar head is 1.0–2.1:1 (needs 3:1) and the dyno graph 1.4:1. [director, cold]
3. Speed package as the main R2 fix: **yes.** Today it's flat vector; it needs white-hot die cores (ref_07), the driver die between character pairs, gold pads and bond wires, a glass lid over ceramic (ref_34, ref_20). The grey separator bars read as "1|1|8", and the cold reviewer misread 118 as "116, unsure 6 or 8" at cruise. [director, cold]
- Slashed 0 at 8 px pitch reads as 8 ("A800"). Unlit lens wells: visible (0.023 p95) but glossy spheres with a catchlight, not the TA07's flat grey diffused face (ref_28).

## Real hardware or stylised UI?
**Stylised UI today** (V15 no in both orders; TV2 nearest rejections "straight factory" and AmgOneF1's "nothing like the real life version"). Right: dot shapes (square dice / round lenses), unlit dots visible, 5x7 gear and speed glyphs in fixed cells. Missing: epoxy, ceramic, glass, dice, pads, wires — the references blur to solid bright blocks with driver-die slabs; the board to thin dot numerals on a flat plate. Dot pitch unconfirmed (fetch the HDSP-2000 datasheet drawing).

## Agreed by both seats
- Gear and speed housings are grey vector gradient frames that read as plastic bezels; no material can be named (V17 no). [director, cold]
- Rev bar flat, dull, no scale or redline; light its head column at full, body at 50%. [director, cold]
- Dyno graph doesn't read at a glance (1.4:1; caption 1.1:1; white operating point 0.57 brighter than the speed): power dots to ~0.12–0.15, point in the LED colour ≤0.30. [director, cold]
- PI and AWD ghosted (1.3, 1.2:1): AWD off the 5x7 grid, PI's slashed 0 reads as 8 — redraw on 5x7 cells, raise to 4.5:1 or log the exception. [director, cold]
- Board leftovers on the export: dashed guide, Saira title, "logo zone (CarLogo)" box. [director, cold]

## Single-seat findings
- km/h label static at 0.204 (>0.20) — lower to ≤0.18. [director]
- Gear bloom spills onto neighbouring lenses — keep the halo inside each lens. [director]
- SVG dims by alpha (947 elements at 0.3) — the build must use Color::intensity (OOP1). [director]
- Shift dots one red at every stage (no colour step); dot shapes differ between gear (round), speed (square) and bar (round) — the director notes the square/round split is right for the real parts; an unlabelled 9-dot column at far left; an unlabelled orange fourth bar row in drift; the right third (PI/AWD/logo) looks light and unfinished. [cold]

## Confirmed
Sizes pass (gear cap ~204 px, speed 112, PI ~54). Super-dots behave (dark, 2+2 outside-in, all). Zones match RESEARCH §11.6. Own skeleton, no sibling repeat (TV5). TV4 yes.

## NOT ASSESSED
Render-only lines (materials, motion, strobe), code lines, emblem sizing (placeholder), the empty-dyno state.
