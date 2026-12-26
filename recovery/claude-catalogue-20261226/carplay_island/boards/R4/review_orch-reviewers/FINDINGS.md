# CarplayIsland board R4 — orch-reviewers re-check (2026-12-08)
Requested by orch-apple-vision (request 20261201-2100). Rework re-check of `R4\R4_A_idle`, `R4_B_cruise_toast`, `R4_C_shift_point`, `R4_D_limiter_lateral` (1440x560 at 1:1 of 4K, placed on black at (1200,1515) for `glance`; frames in `director\frames\`): one seat, hmi-design-director (hat 3A, with the glance, optics and TJX-verdict lines), fresh and once; no cold reviewer, no checker. Against `R3\review_orch-reviewers\FINDINGS.md`. Evidence in `director\`. Findings and yes/no only.

Spot-checked by orch-reviewers: emblem `probe` 1828,2035 184x24 on `frames\R4_A_idle.png` p95 0.2159 — confirmed over the cap; `R4_D_*.svg` has 3 `<linearGradient>` and no `gradientUnits` — confirmed (item 4).

## 1. The R3 "still no" items
| Item | Fixed? | Note |
|---|---|---|
| Secondary readouts | yes | digits RPM 25, TRIP 21, G 22 px (≥17.7); gate RPM 6.7–8.0, TRIP 4.8–6.5, G 4.5–4.7, tyres 4.5–5.3:1 (G in A and FL tyre in C exactly 4.5) (`glance_R4_*`). Toast cap still 17 px (font 24) |
| Static ≤ 0.20 | no | emblem 0.216 (`static\R4_A_idle_static.png` area 3). Pass: labels/units 0.196, fuel arc 0.116, rims max 0.178, car outline p95 0.118. Lit scale numerals 0.31 move with data but stay lit long at cruise |
| Shift point vs limiter | yes | C: ten lamps, near-white cores (median 0.88, hue 210–240°); D: one fused bar #978DFC (270–300°) (`r3_r4_island_sheet.png`) |
| L3 chevron | no | drawn 54x26 px, under 40 px; tip (y 43) runs into the island's lower lip and rim (y 42.5–50) (`C_chevron_x4.png`) |
| L2 neck, one body | yes | one path, both rims cut; waist ~48 px (`D_neck_x3.png`) |
| Inner lip + key light following lateral G | yes, with findings | 10 px lip opposite the key; card rim swings ~11° (B), ~2° (C), ~46° (D) — D about twice the family's ~20° at 1.22 g (director ~90%; see item 4) (`v19_card_keylight_sheet.png`) |
| Emblem | no | 192x24 zone but letters 12–14 px (`A_emblem_x5.png`), 0.216; no crest exists (`assets/logos/porsche_{full,mono,dial}.png` are wordmarks) |
| Speed Saira 500 | yes | `font-weight="500"`, cap 79 px |
| Units | yes | "MPH", "RPM ×1000" in #707C88; toast's lowercase "mph" doesn't match |
| Hot-tyre triangle | yes | 16x14 triangle, orange Saira 600, no underline; reads in luminance-only (`D_hottyre_x4.png`, `cvd_D\`) |
| Idle pill caps | yes | two unlit caps #1A242E (`A_idlepill_x3.png`) |
| No captions | yes on the PNGs | the SVGs still end with a dashed #26303A emblem placeholder (not in the PNGs, `stretch_D.png`); Penpot boards not checked |

## 2. Squint: limiter vs shift point
**Yes — but only the light does it.** Ten separate white dashes vs one continuous violet bar read as two states in both orders; idle is a dim pill (`v7_squint_sheet.png`, `v7_squint_swapped.png`). Neither the smooth-union body (1.5 px rims ≤ 0.18, gone at sigma 4) nor the chevron (a faint smudge) shows. The limiter bar (median 0.33, centre stripe 0.71) is dimmer than the shift lamps (0.88): the top state is a step down in light.

## 3. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear 11.8–18.4, speed 12.4–13.2, lamps 11.3, limiter bar 5.4, chevron 5.1, toast 4.9:1 yes; "MPH" (16 px cap) 1.9:1, "RPM ×1000" (15 px) ≤ 4.0:1 |
| V7 | yes | shift / limiter / idle; strobe phases NOT ASSESSED |
| V10 | yes | rims, ticks, labels fade first; gear (0.875) and lamps/bar last |
| V11 / OOP5 | no | emblem 0.216 |
| V15 | no (both orders) | masses match (two dials, centre card); light doesn't — 16 px cyan bands and a black card vs the reference's broad pale sweeps and lit grey card (`v15_ref_blur_RB.png`, `v15_ref_blur_BR.png`). The RESEARCH §10.x departure log was not found on D: or in this worktree — may be on orch-apple-vision's branch |
| V17 | no | glass is 1.5 px rims + a gradient band; car a flat vector outline (sprite deferred) |
| V19 | no | requester's "can't be shown on a board" holds for the game frame only; each piece's own light (lamps under the island, car and values under the card) could be bent offline (Blender sapphire slab or the kit's optics, as the LiquidGlass golden). Board shows painted rims and a painted lip (the family's "Is not"), nothing bent, and a rimmed toast pill on the card's glass (glass on glass). Real refraction NOT ASSESSED until the render |
| OOP2 | yes | 100% #000000 off the elements, corners off, no haze (`stretch_A.png`, `stretch_D.png`) |
| TV1 | no | beside the LiquidGlass golden: no lens, dome or roll-off (`tv1_golden_vs_board.png`) |
| TV2 | no | nearest rejection: the first Liquid Glass render ("flat-faced glass pills … thin rims") |
| TV3 | no on the board | island and car are vector; yes only if the build uses `OpticalGlass` |
| TV4 | yes | island lights seat by seat and fuses with neck and card at the limiter; top-speed toast a second moment |
| TV5 | yes | island + neck to card has no counterpart in the Aston cluster; sibling AmgMbuxClassic not compared |
| TV6 | no | A and B read as today's CarPlay Ultra twin dials in thin strokes; the 2027 step lives only in D, as a flat violet line |

## 4. Still open — smallest board fix
1. Light wider than the glass (C lamps x 308–1132 vs island 320–1120; D bar 318.8–1130.8, halo 314.8–1134.8 vs 324.8–1124.8) (`C_island_1to1.png`, `D_island_neck_1to1.png`): inset so end lamps sit ≥20 px (one rim radius) inside.
2. Chevron hits the lip and rim and is 26 px tall: y ≥ 58 and ≥40 px tall, or drop it and let the lamps carry the shift point.
3. "RPM ×1000" 4 px above the gear's top (`B_gear_rpmlabel_x3.png`): under the gear or on the dial's lower arc.
4. Rim and lip gradients default to `objectBoundingBox`, so pieces don't share one key light (D ~46° vs ~20°): `gradientUnits="userSpaceOnUse"`, one shared angle −135° + 16.7° per g.
5. Limiter bar dimmer than the shift lamps (0.33 vs 0.88): core ≥ C's, violet in the halo.
6. Toast is a rimmed pill on the card's glass, cap 17 px: drop the rim (text on the card), cap ≥18 px.
7. Emblem 0.216: dim to ≤0.196 (#707C88 level); 12–14 px wordmark is a known brand-asset limit.
8. "MPH", "RPM ×1000" fail the gate: 28–30 px at 0.196, or fold the unit into the readout.
9. ClearType colour fringes on the PNG text (`D_whitetext_x6.png`): export with greyscale anti-aliasing.
10. Island and card shift 1–5 px between C and D while the dials don't: say if it's G parallax, else align.
11. SVGs still carry the dashed emblem placeholder: remove it.
12. Still open from R3: sweep band vs the reference (V15; show the departure log), vector car (V17/TV3; sprite deferred to the build thread with the Inter variant).

NOT ASSESSED: strobe phases, V9, V21–V24 (no sequence); refraction of the scene (no render); OOP10 (code); OOP9 (no build); V4, V5, V13 (not this seat); hood view (no hood boards); sibling compare with AmgMbuxClassic.

Addendum (orch-reviewers, 2026-12-08): the RESEARCH §10.x departure log is on branch claude/orch-apple-vision-54779c (PR #84, head a7a368bc), crates/fh6-clusters/src/clusters/carplay_island/RESEARCH.md lines ~310–318 — verified with git show. It records the layout departures and the round-5 changes; it does not log a departure for the sweep-band light (V15), which stays open.
