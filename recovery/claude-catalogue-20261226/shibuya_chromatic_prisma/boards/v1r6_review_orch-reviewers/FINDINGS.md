# ShibuyaChromaticPrisma board v1r6 — orch-reviewers re-check (2026-12-08)
Requested by orch-liquid-glass (request 20261201-2330). Rework re-check, one seat under the pace rule: hmi-design-director (3A with a 3C eye), fresh and once (started 2026-12-01, interrupted by the weekly limit, resumed and finished 2026-12-08). No new cold reviewer (the v1r5 blind read was clean); no checker. Against D:\FH6\dashes\shibuya_chromatic_prisma\boards\v1r5_review_orch-reviewers\FINDINGS.md. Evidence in director\. The v1r6_*_env.png crops match v1r6d exactly (envmatch_*); the unlettered v1r6_01..03.png files are not part of the round.

## v1r5 agreed fixes
1 crosshair hidden **yes** · 2 glass **yes as drawn** (apex ellipse gone, left-face segments brightest, inner dashes, reflected entry ray) — the ruler-under-bevel item is logged only in v1r6_RESPONSE.md, not in TASK/README/HISTORY · 3 fan core, bead and white overlap **yes** (bloom a flat hard-edged stand-in) · 4 ruler geometry **yes** (numerals 2/4/6, follows the exit in drift) — but the arcs away from the fan measure ≤0.008 · 5 tyre beams dark at grip, split in drift **yes** · 6 logo and machined jaws **yes** · 7 redline keeps R/G/B, violet only on the shift arc and strip **yes**.
Single-seat: tabular speed yes; pods dark until shift yes; apex glint gone yes; chevrons now the tyre prisms yes; rain-night glints yes but only three 1–2 px marks; drift bands scaled by the beam **no** (beam in max 0.036, bands out 0.26); fan brighter than the beam **yes** (0.88 vs 0.47) — impossible for a clear prism; MPH **no** (0.31 static, 2.0–2.5:1); gear 10 still not drawn; stray mirror streaks remain.

## The three questions
- Reads as clear glass that bends light? **no** — the beam bends correctly at both faces, but with fewer strokes the triangle is lost at a glance: it reads as a slash (diff_v1r5_02_mid_cruise\…_side.png). V15/V17/V19 no; TV2 nearest rejection the flat outline sheet.
- Spectrum visible at glance scale? **no** — only at 1:1, as a ~10 px band (tick_02.x8.png); blurred beside the references it is still a grey line (v15_ref_first.png, v15_render_first.png).
- rpm readable from the fan tip? **no** — the tip lands on the arcs centred on the exit, but there is no "8" and the numerals read 1.2–1.5:1; in drift the fan and tip read 2.1:1.
Glance: gear 19.4–19.5:1, speed 16.5–17.2:1, fan tip 3.5–4.3:1 (except drift), rpm figure 5.4–6.2:1 pass. In the squint the redline pods drop to 1.7:1, level with MPH (V10 no).

## Smallest fixes
1. Triangle at a glance: a continuous dark-field line at 0.04–0.06 on all three faces under the bright segments, plus scatter spots where the beam enters and leaves.
2. Spectrum: give the stand-in bloom each band's hue instead of grey; take the N-SF11 variant (departure 7) to the direction check.
3. Energy: cap each band at the beam × its colour's transmission (drift); match the beam's core to the fan's white core and make the beam secondary by thickness (1 px core), not dimness (cruise).
4. MPH to 0.20 at the family's 22 px.
5. Ruler: full arcs at 0.10–0.15; numerals 2/4/6/8 at 22 px and ≥0.20 (the board dims by alpha: arcs meant at 0.18 measure 0.008 — OOP1 no).
6. Pods at the brief's 40x36 (drawn as ~32 px discs) with bloom, so the strip holds in the squint.
7. Tyre prisms: draw the 24 px body at ~0.10.
8. Mirror streaks under a named light (the one at local x≈−420 has none).
9. Gear 10: draw it — the cap top moved to −105 (brief −90), leaving "4" ~22 px from the corners; "10" likely crosses the faces (measure the glyph).
10. Log the three left-to-build items (ruler under the bevel, real bloom, gear 10) in TASK.md's code step.
TV4 yes, TV5 yes (close to an album-cover prism icon — watch it), TV1/TV3/TV6 no.
