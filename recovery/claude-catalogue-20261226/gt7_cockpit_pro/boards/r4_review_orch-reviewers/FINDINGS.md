# Gt7CockpitPro board r4 — orch-reviewers re-check (2026-12-08)
Requested by orch-motorsport (request 20261208-1800_Gt7CockpitPro_board.md). Rework re-check of `r4_02_mid_cruise`, `r4_03_redline`, `r4_04_braking` (1440x560, placed on black at (1200,1515) as `director\f_*.png`): one seat, hmi-design-director on Sonnet (Update 7 hold), hat 3B, fresh and once; no cold reviewer, no checker; reference photos not re-opened under the hold (GT7 parity judged from r3's findings and the family spec). Against `r3_review_orch-reviewers\FINDINGS.md`. Evidence in `director\`. Findings and yes/no only.

Spot-checked by orch-reviewers: `probe` 1300,1530 1240x140 on `f_r4_02_mid_cruise.png` — 9.4% lit, max 0.4168 (the white head) — confirmed the arch is now lit at cruise (r3 p95 0.0081).

Note: the request's levels are sRGB code values ("35%" = #555658 = luminance 0.093; "60%" throttle = 0.295; "70%" head = 0.417) — the same cross-dash slip as ShibuyaChromaticPrisma v1r7, harmless here because the r3 asks were also in ink.

## 1. r3 findings
| Item | Closed? | Note |
|---|---|---|
| (1) lit run at cruise and braking | yes | cruise arch p95 0.093, 12% lit; 7.8:1 cruise, 5.5:1 braking at the gate; head 0.417; cruise head ~62% along, braking ~85% not red; redline whole run red at full light (median #E75755, p95 0.295), all at once as GT7. 93%-of-shift trigger and "full arch = shift rpm" NOT ASSESSED (no rpm on a board) |
| (2) unverified fields, G puck, SLIDE, power, timer | yes, one caveat | tyre chip, fuel, odometer, torque, LOCK/SPIN, lap line gone; G puck with values (0.06 / 0.35 / 1.08 g); SLIDE amber when sliding; power p95 ~0.64; power cap ~24–26 px (≥26 under 97%); timer varies by state — but braking shows a finished "100-0 mph 3.12 s" at 74 mph still braking |
| (3) tile (as drawn) | yes | white "6" on darker red enamel (~0.10, ~6.6:1 computed) with black keyline, reads apart from the gear, ~30 px more gap (`crop_tile.png`); top-right corner nearly touches the pod chamfer (~1088,177 board coords) |
| (4) pod corners, slots, mph, throttle, braking tint | yes, two touches | arch ends ~30 px above slots at y 240; corners cut back; throttle 0.295 between body 0.093 and head 0.417; braking tint #240608 (0.0052), digits 15.8:1 gear / 9.4:1 speed. "p" of "mph" touches the pod's bottom keyline (`crop_mph.png`). Horizon NOT ASSESSED (not done) |
| lower row | closed | r3's 2.2–3.1:1 figures now 0.43–0.64 on black at 1:1; outlines ≤0.026. The zone reads 1.7 / 2.1:1 at the gate — sparse text averaged over black, not a legibility fault |

## 2. Told apart from Gt7HoodPro and Gt7ModularTripod
**Yes** — Tripod is two big dials + a pod with a flat strip + a G-G circle; Hood Pro a diamond strip over a glass squircle pod; Cockpit Pro one tick arch over a chamfered keyline pod (speed left, gear right), G puck, SLIDE lamp. Masses differ at thumbnail, squint and silhouette. Shared: the suggested-gear tile and red-for-limit (family grammar).

## 3. Checklist lines
| Line | Answer | Note |
|---|---|---|
| V6 | yes | gear 17.8:1, speed 11.2, arch 7.8 at cruise (`glance_cruise\`) |
| V7 | yes | gear, speed, arch; redline tile 8.7:1; lower-row exception above |
| V10 | yes | gear, speed, arch first reads; cruise rpm position now readable (fixes r3's cold-reviewer failure); braking with caution (G puck on BRK) |
| V11 / OOP5 | no | static BRK/THR labels and the TJX logo 0.245 (`static\`, areas 3, 4); rings, keyline, slots ≤0.026, divider 0.093 |
| V17 | NOT ASSESSED | flat board fills, no Blender step yet |
| OOP2 | yes | corners and surround exactly 0 |
| TV1 | no | no golden-level hardware (Gt7HoodPro's dim Blender plate is the bar) |
| TV2 | yes | avoids the rejected list; outlines quiet, values filled |
| TV3 | no | flat vector, no hero part |
| TV4 | no | lit run + red change only; the family's crest / "apex lock" at the shift rpm not shown |
| TV5 | yes | cockpit arch with split pod; still a GT7 reading |
| TV6 | no | clean modern, close to a SimHub template (the family's "Is not"); keyline near invisible (0.026 / 0.005) |

## 4. Still open — smallest board fix
1. G puck touches the BRK label at 1.08 g (`crop_gpuck.png`): clamp the puck inside its ring, or lift BRK 10 px.
2. "p" of "mph" crosses the pod's bottom keyline: raise the unit 4–6 px.
3. Static BRK/THR and TJX at 0.245: dim to luminance ≤0.15–0.20 (code ≈ #6C–#7C); the logo zone may be masked on purpose.
4. Braking timer shows a finished "100-0 mph 3.12 s" at 74 mph: show it running (blank or live count), or a finished stage.
5. Braking tint is a dark red slab behind the numerals (14%, 0.005; digits hold): optionally drop it and let the BRK bar carry braking.
6. Tile tip near the pod chamfer: tile 6–8 px left, or cut the corner a little more.
7. For the record: throttle fill 0.295 is bright for a live bar but below the head; nothing to change.
8. TV4: a crest marker at the shift rpm on the arch on the next board.

NOT ASSESSED: horizon; 93% trigger and shift-rpm scale; V17 and finish; motion; idle, warning-stage and strobe-off states; power cap height to the pixel; GT7 reference photos (not re-opened under the hold).

**Correction (orch-reviewers, 2026-12-08, during the r5 re-check):** the arch's 7.8:1 cruise and 5.5:1 braking figures above (fix 1, V6) can't be reproduced. The full-arch zone 1300,1530 1240x140 on this round's `director\f_r4_02_mid_cruise.png` gives 1.7:1. The arch body (0.093) is under 3:1 at the gate in r4 as well as r5. See `r5_review_orch-reviewers\FINDINGS.md` item 5.
