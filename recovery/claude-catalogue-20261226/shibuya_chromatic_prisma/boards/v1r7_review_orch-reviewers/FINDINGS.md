# ShibuyaChromaticPrisma board v1r7 — orch-reviewers re-check (2026-12-08)
Requested by orch-liquid-glass (request 20261208-1200_ShibuyaChromaticPrisma_rework.md). Rework re-check of `boards\v1r7b_01..04.png` (4K frames; env crops start at frame 1160,1475): one seat, hmi-design-director on Sonnet (Update 7 hold), hat 3A with 3C, fresh and once; no cold reviewer, no checker. Against `v1r6_review_orch-reviewers\FINDINGS.md` and the answers in `v1r7_RESPONSE.md`. Evidence in `director\`. Findings and yes/no only.

Spot-checked by orch-reviewers: face line `probe` 1800,1942 200x10 on `v1r7b_02_mid_cruise.png` max 0.0030 (asked 0.04–0.06) — confirmed; sRGB code 0x38 ("0.22") = relative luminance 0.0395 — confirmed.

## The finding behind most noes: code values, not luminance
The levels in `v1r7_RESPONSE.md` (0.05, 0.12, 0.20, 0.22, 0.30) are sRGB code values; the review, V11/OOP5 and the 0.20 cap use relative luminance. "0.22" is #383838 = luminance 0.04, so each target lands about 5–10× too dim. Codes for the intended luminance (sRGB inverse, computed):

| Luminance | sRGB code |
|---|---|
| 0.20 | #7C |
| 0.15 | #6C |
| 0.10 | #59 |
| 0.05 | #3F |

## 1. The ten v1r6 smallest fixes
| Fix | Holds? | Note |
|---|---|---|
| 1 triangle at a glance | no | dark-field line now on all three faces (`prism_cruise_r7.x2.png`) but at 0.003 (asked 0.04–0.06); blurred, still a bright left-face slash and a ray (`glance_02_mid_cruise\`) |
| 2 bloom carries each band's hue | no | drift yes (R/G/B bloom, `drift_tip.x3.png`); cruise sleeve neutral (median #232927, chroma 0.009); at the glance the fan is a grey line (chroma 0.006) |
| 3 energy | yes | cruise beam core 0.927 vs fan core 0.959, beam secondary by thickness; drift bands 0.043 now below the beam (0.067) — r6 was the other way. Separate R/G/B 0.20/0.17/0.10 NOT ASSESSED (not separable by probe) |
| 4 MPH 22 px at 0.20 | no | 0.033 (#303030) vs 0.31 in r6: ~1.7:1 on black, 1.1:1 at the gate; 0.20 luminance is #7C |
| 5 ruler | no | arcs max 0.014 (asked 0.10–0.15); numerals "2", "8" max 0.072–0.078 (asked ≥0.20), 1.1:1 at the gate; ticks ~0.12; 8k violet arc present |
| 6 pods | yes | cores 34×30 px with violet bloom (`pods_03.x6.png`); squint 7.4:1 |
| 7 tyre prisms | yes as drawn / invisible | 26 px outlines, no fill, max 0.038 (`tyres_02.x4.png`) |
| 8 orphan mirror streak | NOT ASSESSED | no streak found at local x −420 in r6d or r7; the left-top-to-entry grey line is unchanged (`streak_compare.png`) |
| 9 gear "10" | measured, for the direction check | Saira Condensed ExtraBold at cap 180: "10" advance 209 px, ink 197 (request's 206 consistent); "4" ink 115.6 vs ~113 on the board; prism interior at cap top ~183 px (±3, by eye) — ink 197 > 183 even with zero clearance, so "10" crosses the faces (weight "800" taken as ExtraBold, under 97%) |
| 10 three items logged | yes | commit 85f7349a adds them to the dash's TASK.md (the copy on D: does not have it) |

## 2. At a glance
- Glass reads as glass: **no** — a slash and a ray; right face and base lost (`v15_ref_first.png` vs `glance_02_mid_cruise\`).
- Spectrum reads: **no** — a grey-white line (chroma 0.006).
- rpm from the tip: **no** — the tip is findable (5.4:1 cruise, 6.5:1 redline; lands between the 4 and 6 arcs at 5200, on the 8k arc at 8680) but the scale is not legible (numerals 1.1:1, arcs 0.014); drift tip 1.3:1; only the "5200 RPM" figure carries the reading.

## 3. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | yes | gear 19.5/18.6/19.1:1, speed 16.3–17.3; idle "N" 6.6:1 (zone may include the lit left face — under 97%) |
| V7 | no | pods 7.4 and the rpm figure (peak 0.73) pass; rpm figure 2.6–2.9:1 in its zone, moved onto the arcs, and in drift a violet arc strikes through its digits (`drift_tip.x3.png`); MPH 1.1:1 |
| V10 | yes | redline pod strip leads the squint (7.4:1) |
| V11 / OOP5 | no | collimator housing (1235,1859 86x50) p95 0.12, max 0.64 (`collimator.x6.png`); logo 0.079, RPM unit 0.17, MPH 0.033 under the cap |
| V15 | no (both orders) | reference: wide saturated violet→orange wedge with a soft bluish beam; board: a thin pale ribbon with a white core (`v15_ref_first.png`, `v15_render_first.png`) |
| V17 | no | prism is hairlines on black, no body; collimator reads as metal; real optics deferred to the build (TASK.md) |
| OOP2 | yes | 100% #000000 outside envelope+40 in all four states; corners off. The dashed teal envelope guide in the frames is a board guide, not a dash part |
| TV1 | NOT ASSESSED | goldens not opened; on its own evidence the glass axis is not met |
| TV2 | no | nearest rejection: VisionSpatialGlass flat outline sheet ("This is ass") — prism and tyre outlines at 0.003–0.04, no body |
| TV3 | no for the prism | vector hairlines; collimator reads as rendered metal |
| TV4 | yes | rpm-driven fan length, violet pod strip at redline, drift band split |
| TV5 | yes | own idea, close to an album-cover prism icon |
| TV6 | no | glass and spectrum too faint to read as a 2027 object |

## 4. Still open — smallest board fix
1. Set levels in relative luminance: MPH 0.20 (#7C), arcs 0.10–0.15 (#59–#6C), numerals 0.20 (#7C), face line 0.05 (#3F), tyre prism body 0.10 (#59).
2. Spectrum a thin grey line: a visible wedge, bands ~6–8 px each in cruise, saturated; colour the sleeve by band; take the N-SF11 variant (departure 7) to the direction check.
3. Drift "5800 RPM" across the 8k arc, struck through by violet: move it clear of the arcs, or end the arcs short of it.
4. Drift fan 0.043, tip 1.3:1: keep it physical, add a lit tip dot on the ruler at ≥0.20.
5. Collimator glints max 0.64 over the cap: cap highlight pixels at 0.20, or move them under a lit state.
6. Left face ~0.9 vs right face and base ~0.003 makes the slash: keep the left brightest, raise right and base to ≥0.04 (#38 or brighter).
7. Gear "10" does not fit at cap 180: cap ~120 (ink ~131) or a smaller two-digit variant — for the direction check.
8. Remove the dashed teal envelope guide from exported frames, or label it as a board guide.

NOT ASSESSED: TV1 against the goldens; the drift R/G/B band split; fix 8 (orphan streak); `v1r7_sheet.png`; the idle "N" gate zone.
