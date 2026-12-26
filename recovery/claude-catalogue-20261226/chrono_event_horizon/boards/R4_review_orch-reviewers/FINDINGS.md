# ChronoEventHorizon board r4 — orch-reviewers re-check (2026-12-08)
Requested by orch-sci-fi. Rework re-check: one seat, hmi-design-director (hat 3C, with the glance, optics and TJX-verdict lines), fresh and once; no cold reviewer, no checker. Against `boards\R3_review_orch-reviewers\FINDINGS.md`. Evidence in `director\` (all coordinates 4K, renders `boards\r4_0*.png`). Findings and yes/no only.

Evidence spot-checked by orch-reviewers with `visual-review probe` on `r4_02_mid_cruise.png`: left arch (1590,1695 120x80) median #03302A, p95 0.262 — confirmed teal; near band (1719,1870 59x6) p95 0.214, max 0.231 — confirmed over the 0.20 static cap.

## The r3 noes, again
1. Blurred, reads as a lensed black hole, both orders? **yes** — near band across the shadow, arch above, one underside bowl (`director\v15_blur_ref_first.png`, `v15_blur_render_first.png`).
2. Tach readable as a scale? **no** — passed numerals 0.888 at 1:1 but 4.0:1 in the blur gate; unpassed 1.6–2.0:1 (`glance_02/03/05`). The 8 is now outside the rim (fixed).
3. Agreed fixes: **yes 2, 3, 4 (as specified); no 6.**
   - 2 yes: tick 0 never lit; static area 13 at 0.133.
   - 3 yes: idle N clears the photon ring by ~13 px (bottom corners) / ~17 px (top) (`idle_gear_ring_3x.png`).
   - 4 yes as specified (passed 0.95, unpassed 0.47, 8 outside the rim) — readability still no (item 2).
   - 6 no: inner annuli white-hot (0.888) and funnel shaded (`s04_funnel_brk_3x.png`), but the approaching side is still teal.
4. Lit edge at the sweep's ends: **yes** — a short cut with a bead tip (`s01_litedge_4x.png`).
5. ±65 stubs: **yes, gone**; only the keyline cuts the band.
6. Strip chord vs 720: **yes** on outer edges (749 px, x 1546–2295 on 03); pod centre to centre ~694 px. Under 97% which one `shiftRowSpanMinPx` means — a definition in the tokens doc would settle it.
7. Shift pods ≥7:1: **yes** (0.351, 8.0:1).
8. Live G value ≥4.5:1: **no** — 4.2 (01), 4.6 (02), 4.5 (03), 4.0 (04).
9. Braking cue on 04: **yes** — rim and trail turn yellow, `BRK` 5.1:1; thin rim alone 2.3:1 at glance.
10. §12 #5 matches the board: **yes** (beads on 01, 02, 06 follow the arc-length mapping).

## Requester's self-found items
- Lowest pods touching the 2 and 6: **reads as a collision** — the 2 and 6 ticks run into the pod corners; the 3, 4, 5 ticks enter the pods' lower edges (`s05_pod_num2_4x.png`, `s05_pod_num6_4x.png`, `s03_pods_4x.png`).
- Numeral pads read as blocks: **yes** — black keycap tiles on the lit band (`s02_numerals_pads_3x.png`).

## Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 10.2–20.6:1, speed 8.5–8.9:1 pass; numerals, MPH (1.6:1), G value fail |
| V7 | yes | idle / 86% / 95% / shift plainly different; strobe NOT ASSESSED (stills) |
| V10 | yes | labels fade first, gear last |
| V11 / OOP5 | no | static area 4 (near band) 0.214–0.221, over 0.20 (`oop_static.png`) |
| V15 | yes | item 1 |
| V17 | no | lit pods flat fills, no lens or LED cap; unlit pods grey tiles; underside a smooth gradient |
| OOP2 | yes | everything above y 1400 is #000000; corners off |
| TV1 | no | procedural filaments and flat tiles beside the RetroCyber and Gt7HoodPro goldens |
| TV2 | no | nearest rejected pattern "straight factory" (the family's accretion-disk plate unused); funnel no longer reads as "This is ass" |
| TV3 | no | hero disk procedural, not a rendered plate |
| TV4 | yes | disk lights as the tach, shadow grows 207→265 px, ring closes pink at shift |
| TV5 | yes | idea from RESEARCH §4 lensing; siblings not checked |
| TV6 | no | 2027 idea, flat FUI finish |

## Still open — smallest board fix
1. Near band 0.221 over the static cap: scale its intensity ×0.9.
2. Numerals under 4.5:1 at glance: larger and heavier (cap ~30 px, weight 600); unpassed ink can't rise much under the cap.
3. Pads read as tiles: a 3 px glyph-shaped keyline like the gear's, not a 38x40 pad.
4. Bead hidden at 86% behind the 7's pad (`s05_num7_edge_4x.png`): draw bead and edge above the pads.
5. Ticks run into pods: strip ~8 px outward, or shorten those ticks.
6. Shift is the dimmest stage (pink 0.351 vs cyan 0.69, yellow 0.76; darkest in the luminance-only view, `cvd_06`): lift shift lightness or cap stages 1–2 below it.
7. Underside band is a smooth gradient, brightest at bottom centre (`s02_underside_2x.png`): draw it with the disk's segments and Doppler law.
8. Approaching side still teal: lift the left annuli toward white by the g law.
9. Live G value: ink to 1.0.
10. Braking rim 2.3:1: thicken to 3 px.
11. Flat finish (TV1–TV3, TV6): build the accretion-disk plate; smoked-lens / lit-cap pods.
12. Scale spacing: numeral centres 0–1 ~63 px and 7–8 ~77 px vs 152–158 px elsewhere — director under 97% this is wrong along the outline; an `unwrap` along it would settle it.

NOT ASSESSED: motion, the 10 Hz strobe, cockpit fit over the scrim, gear "10" width.
