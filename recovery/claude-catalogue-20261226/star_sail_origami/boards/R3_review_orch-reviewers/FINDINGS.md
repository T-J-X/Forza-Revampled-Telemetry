# Lead · Design R0: StarSailOrigami board R3 (2026-12-16)
Request: reviewers\requests\20261216-0840_StarSailOrigami_board_R3_R0.md. POSTS.md P1/P2 rows present. Findings and yes/no only.

**Verdict: HOLD on the limiter strobe only. The four stages carried by the sail alone are yes.**

- Square pod row dropped, with the sail carrying the revs (spec §7): yes. The rev limiter is the sail itself.
- Four different pictures (RL1, RL4): yes. Measured here, build-up against shift changes 156k px (hood 124k), shift against limiter-on 144k (119k), shift against limiter-off 127k (102k). Cruise is grey and folded; build-up lights cyan column creases from the tips inward; shift turns every crease and the ridge steady magenta with the capsule ring (RL20); the limiter is the deploy lock, flat.
- Shift magenta area, too large? **No.** About 12.7k px (hood 10.4k), but it is steady (RL5), held only at the shift, and it is the sail's own structure, which is the point of the law. Keep the creases as thin as drawn (1.5–2 px). Do not add glow beyond the crease.
- **White rim strobe, within RL13? No.** On against off changes 34.5k px in a **1,368x184** box (hood 35.0k px, 1,318x154), with 7,038 white px. RL13 counts the longest side of what pulses (≤42 px), and the rims span the whole sail. Fix: on the limiter the top and bottom rims hold **steady** white-hot (that is the deploy-lock picture, and it makes limiter-on differ from shift without a strobe). Only one part **≤42 px** strobes at 10 Hz, white-hot on and dark off, with a 2 Hz breath under reduced flash: for example a small apex jewel where the middle ridge crease meets the capsule's top bevel. Redraw R3_D_on and R3_D_off (cockpit and hood) and post the diff.
- Scale under the wings, red zone from shift_rpm to the limiter: yes (RL15). Keep the zone from the live shift_rpm, never fixed.
- Parallax pair: no finding.
- Carried: the ≥21-frame flash audit and RL17.

## R3.1 re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, D_on against D_off: 666 px in a 35x36 box in both views, 544 white-hot px on, 10 magenta px (anti-aliasing against the capsule's ring). The rims hold steady white-hot, and nothing else pulses.
- RL4: yes. Shift against limiter-off still differs by 139k px (hood 113k): the steady rims and the flat sail make the limiter its own picture without the strobe.
- The crease glow removed: yes. The #595959 unlit jewel outline in every state is static print under the cap: yes.
- Go: Penpot (≤3 seats under the RAM limit), then plates (Asset check, then my stage 4). Carried: the ≥21-frame flash audit and RL17.
