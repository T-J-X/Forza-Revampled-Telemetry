# Gt3RsApogee board v4 — orch-reviewers re-check (2026-12-08)
Requested by orch-supercar (request 20261208-1815_Gt3RsApogee_board.md). Rework re-check of `v4\01_idle`, `02_mid_cruise`, `03_redline_strobe`, `04_drift_braking` (4K, 1x): one seat, hmi-design-director on Sonnet (Update 7 hold), hat 3B, fresh and once; no cold reviewer, no checker. Against `v3\review_orch-reviewers\FINDINGS.md` ("Still open" 1–9). README read on claude/orch-supercar-a5cb30 at 7a7e19af. Evidence in `director\`. Levels are relative luminance. Findings and yes/no only.

Spot-checked by orch-reviewers: tab at rest `probe` 2168,1772 16x22 on `01_idle.png` max 0.1833 — confirmed under the cap; pixel 1678,1838 on `04_drift_braking.png` 0.2244 — confirmed over it.

## 1. v3 "Still open" 1–9
| Item | Closed? | Note |
|---|---|---|
| 1 apogee tab | yes | at rest a ceramic block at the shift rpm (0.183); in 03 blue, glowing, beside the craft (max 0.947). Glance contrast of the tab not measured |
| 2 numeral band | yes as specified | face behind numerals now 0.0037 (v3 #242423); numerals 0.1874; raw 4.4:1 but the glance gate still 2.1 (01) / 2.2:1 (03), no better than v3's 2.3 because the numerals were dimmed to stay under the cap |
| 3 "SHIFT NOW" without "AT" at 03 | yes | |
| 4 "TO SHIFT +73 MPH" | yes | 02 and 04 |
| 5 02's 191 mph noted | yes | "BOARD NOTE (not on the dash)" below, outside the envelope (`02_bottom_note.png`); end of the sentence NOT ASSESSED |
| 6 greyscale anti-aliasing | yes | no coloured hues in text probes |
| 7 static labels at 0.19 | yes | numerals, ROLL RATE, TRANSFER, pitch scale 0.1874; tab 0.183 |
| 8 pole caps | yes | README logs #3A1717 as a dark non-alert red and the ball's physical marking; caps barely there (`ball_idle_3x.png`) |
| 9 research and ball | mostly | K7 "Unconfirmed … corrected 2026-12-08" yes; "YAW RATE · MODEL" yes; heading figures in 04 no longer collide yes; ball centre in 04 still reticle + needle cross + wavy symbol (busy) — partly; RESEARCH §2's "no image files yet" line NOT ASSESSED |

## 2. The three logged calls
- **(a) static numerals, tab and labels at 0.19: the cap holds; the rank argument only partly.** All ≤0.20 at p95, but `static` areas 9 and 15 reach 0.203–0.204 and one pixel 0.224 (1678,1838). v3 treated the numerals as rank 3, not 5; the board rescues idle by lighting the two numerals nearest the craft white (consistent with v2's answer and "every static surface ≤ 20%"), but the others are 2.1–2.2:1 at glance, so V6 fails for them. The conflict is partly self-made: 0.1874 over true black is 4.75:1; it misses only on the 0.0037 band (4.4:1). Fix: numeral band exactly #000000, or numerals at 0.20 (4.9:1 on the band) — keeps the cap; glance still blurs them.
- **(b) idle FDAI needle over the sky half at 2.7:1: acceptable.** Glance 2.8:1 vs 3.0 (needle ~7 px); sharp ~6:1 (0.547 vs sky ~0.045–0.06); at idle it encodes zero g, rank 4. Optional fix: sky half ~0.025, or needle ~10 px.
- **(c) speed cap ~81 px: holds.** Measured ~80 px (rows 1869–1948 on 04); 13.3–13.9:1 at glance, 9.3:1 at squint; the corrected reason (the R160 inner zone) holds; under the 96 px brief and the family's 100; gear still leads (~145 px by eye, under 97%).

## 3. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | no | numerals 2.1–2.2:1, idle needle 2.8:1, shift strip 1.1:1 at idle (dark by design; 5.3:1 at 03); gear 20.1–20.5, speed 13.3–13.9 pass |
| V7 | yes | gear and speed pass, no clipping |
| V10 | yes | in squint at 02 the plot block (0.087) fades before speed (0.499); v3's "SHIFT AT" block no longer outlasts |
| V11 / OOP5 | yes at p95 | static p95 0.187; trim the spots at 0.203–0.224 |
| OOP2 | yes | 96.4% of 01 off; nothing lit outside the envelope |
| V15 (key photo 01, both orders) | no | masses match (dial, yellow track, red sector, navy window, 1/min × 1000, "5" at 12); the car's brightest ring is its white bold numerals and bars on a thick lit bezel, the board's is the gear, with grey numerals and a thin flat ring (`v15_photo_board.png`, `v15_board_photo.png`) |
| V17 | no | flat vector bezel and ring; the Blender gap from v3 item 9 remains |
| TV1 | no | finish below the goldens and the key photo's bezel depth |
| TV2 | no | nearest rejection: the merged PorscheAnalog (flat faces, plastic-looking ring); layout distinct |
| TV3 | no | vector hero parts until the Blender plate |
| TV4 | yes | transfer-burn plot; tab turns blue with the craft |
| TV5 | yes | Apogee Track Face is the dash's own idea |
| TV6 | no as drawn | future idea, merely modern finish |

## 4. Still open — smallest board fix
1. Dial numerals at idle and cruise: numeral band #000000, or numerals at 0.20 (call (a)).
2. Static pixels over 0.20: cap areas 9 and 15 (0.204) and the 0.224 pixel at 1678,1838 (tab or tick edge) at 0.20.
3. Idle needle (optional): sky ~0.025, or needle ~10 px.
4. V15 / V17: give the numerals a lit ring or pair as on the car, and replace the ring and bezel with the Blender titanium plate the family spec requires.
5. Ball centre in 04: one centre mark (reticle or wavy symbol).

NOT ASSESSED: end of the 02 board note; RESEARCH §2's stale line; the tab's glance contrast; 02–04 needle contrasts; colour-vision views; motion (no sequence).
