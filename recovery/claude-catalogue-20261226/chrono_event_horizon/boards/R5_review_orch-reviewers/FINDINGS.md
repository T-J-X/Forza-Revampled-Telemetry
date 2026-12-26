# ChronoEventHorizon board r5 — orch-reviewers re-check (2026-12-08)
Requested by orch-sci-fi (request 20261208-1830_ChronoEventHorizon_board.md). Rework re-check of `boards\r5_01..06*.png` (4K): one seat, hmi-design-director on Sonnet (Update 7 hold), hat 3C, fresh and once; no cold reviewer, no checker. Against `R4_review_orch-reviewers\FINDINGS.md` (smallest fixes 1–12). Fix 11's disk plate is build-thread asset work; only the board's pod gradients are judged. Evidence in `director\`; glance zones placed by the reviewer from 1:1 crops (numeral contrasts ± a few tenths). Findings and yes/no only.

Spot-checked by orch-reviewers on `r5_02_mid_cruise.png`: near band (1719,1870 59x6) p95 0.178, max 0.195 — confirmed under the cap; left arch (1590,1695 120x80) median #0B342E (0.0186), p95 0.315 — confirmed still teal (r4 #03302A).

## 1. The 12 fixes
| # | Holds? | Note |
|---|---|---|
| 1 near band ×0.9 | yes | p95 0.178, max 0.195 (r4 0.214 / 0.231); `static` areas 13–17 max 0.183 — thin margin |
| 2 numerals 600, cap ~30, ink 1.0 / 0.5 | no | cap ~28–30 px holds; passed numerals at the gate n2 3.4, n3 4.0 (02), n3 4.0 (04), n5 4.2 (05), n3 4.2:1 (06) where bright filaments sit behind them; 4.8–5.8 on 03 and n4 throughout; unpassed 2.2–2.8:1 (`g01_idle` … `g06_strip_95pct`) |
| 3 glyph-shaped keyline | partly | passed 6 and 3 yes; unpassed 5 on 04 still a rectangular black block (~2049–2085 x 1627–1660, `s04_bead5_4x.png`) |
| 4 edge and bead above numerals | yes | `s04_bead5_4x.png`, `s05_num7_3x.png` |
| 5 strip 8 px out, ticks 8 px | yes | 6 tick ends ~13 px short of the pod corner; 5 tick on 04 gap ~4 px |
| 6 shift brightest | yes | pink cap median 0.53, p95 0.57 vs cyan 0.41, yellow 0.43 (lit-cap gradient lifts the 0.44 base); all pods distinct in luminance-only (`cvd06`) |
| 7 underside segments, Doppler | yes for segments and Doppler; no for toward white | four arcs of segments (`s02_under_2x.png`); left p95 0.094 vs right 0.016 (~6×); max 0.15, still teal |
| 8 approaching side toward white | no | left arch median 0.0186 (#0B342E, hue 182) vs r4 0.0136; p95 0.262 → 0.315, max 1.0 — some white filaments, body still teal (`s02_left_2x.png`) |
| 9 live G ink 1.0 | yes | 4.7 / 6.4 / 5.3 / 4.5 / 5.4 / 5.2:1 (04 exactly at the gate) |
| 10 braking rim 3 px | yes thickness; no 3:1 | 3 px (`s04_g_4x.png` vs `r4_04_g_4x.png`); 2.8:1 at the gate (r4 2.1); `BRK` 5.3:1 |
| 11 pod gradients | yes | lit pods radial lit cap with a specular centre; unlit pods smoked lens with a hairline rim |
| 12 scale spacing | yes 1–7; no 7–8 | centres 151–155 px for 1–7; 7→8 only ~82 px (7 at 2317,1820, 8 at 2365,1887, ±5 px by eye; `s01_right_2x.png`); ticks cluttered at the 1 and the 8 end (`s01_left_2x.png`) |

## 2. Glance lines again
- Numerals ≥4.5:1: **no** — passed numerals 3.4–5.8:1, fail on 02, 04, 05, 06 over bright filaments; unpassed 2.2–2.8:1 by design for the static cap.
- Live G ≥4.5:1 in all states: **yes** (4.5–6.4:1; no margin on 04).
- Near band ≤0.20 where static: **yes** (max 0.195; structure ≤0.183, label 0.147). `static` areas 1–9 at 1.0 are shared gear/speed strokes across six stills, not static parts.
- Approaching side toward white: **no** (fix 8).
- Also: gear 16.1–20.7:1 every state (idle N 9.0 top / 7.7 lower half over the band, `g01b`); speed 8.6–9.0; `MPH` and the logo wordmark 1.4:1 (static labels at 0.147) (`g02b`).

## 3. The requester's find (bead on the "5" at 62%, board 04)
**Confirmed** — bead (~2082,1633) and stem land on the 5 because the 62% tip falls on its arc position (`s04_bead5_4x.png`). Smallest fix: numerals ~16 px radially outward past the bead tip, or end the lit-edge stem 14 px before the numeral box (~90%, not verified on a render).

## 4. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | gear and speed pass; numerals fail in several states; MPH 1.4:1; G passes |
| V7 | yes | idle, 86%, 95%, shift plainly different; strobe NOT ASSESSED |
| V10 | yes | labels, ticks, unpassed numerals fade first, gear last (spot-checked on 02) |
| V11 / OOP5 | yes | section 2; sequence NOT ASSESSED |
| V15 | yes, weaker than r4 | at 0.32x / 14 px blur the arch and the dark shadow with a bright core read as a black hole; near band and underside bowl mostly vanish (`v15_blur.png`); compared against itself only — the both-orders reference check NOT ASSESSED |
| V17 | no | pods now read as LED caps and smoked lenses; disk still thin procedural filaments; funnel and underside flat gradients |
| OOP2 | yes | y 0–1400 100% off; nothing outside envelope+40; corners off (`stretch03.png`) |
| TV1 | no | procedural filaments beside the goldens (goldens not opened) |
| TV2 | no | nearest rejection "straight factory"; pod gradients reduce it, hero disk still procedural |
| TV3 | no | disk plate pending (asset work) |
| TV4 | yes | disk lights as the tach, bead tracks arc length, shadow grows, ring closes pink at shift |
| TV5 | yes | lensed black hole is the dash's own |
| TV6 | no | 2027 idea held back by the flat FUI finish |

## 5. Still open — smallest board fix
1. Passed numerals fail over bright filaments (02, 04, 05, 06): knock the filaments out ~6 px beyond each numeral's keyline (or under 0.05 behind it).
2. Unpassed 5 on 04 a rectangular block: glyph-shaped keyline for unpassed numerals too.
3. The 8 ~82 px from the 7: space it at the same ~152 px chord, or draw it outside the rim at 100% on its own radius.
4. Left arch still teal: raise the toward-white lift on the left half so the body median reaches ≥0.10.
5. Bead on the 5 at 62%: section 3.
6. Braking rim 2.8:1: +15% intensity or 4 px.
7. `MPH` 1.4:1: lift the unit toward 0.18.

NOT ASSESSED: motion, strobe, the sequence for the static check, V15 against a reference image, cockpit fit over the scrim, gear "10" width.
