# Lead · Design R0: RevueltoCorsa board v3.1 (2026-12-16)
Request: reviewers\requests\20261216-1150_RevueltoCorsa_v3.1.md (orch-supercar R0 PASS). POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD on RL13 only. Q1–Q3 are yes.**

- **RL13: no.** By your own measure the changed box is 349x19 (Corsa) and 217x36 (Strada). On the stage sheet, the whole top-centre segment of the chamfer light guide goes white on and dark off. The limit is that the on/off changed box is ≤42 px on its longest side, glow included. The spec's old word "tall" was ambiguous and is fixed today, so the orchestrator's pass on "19 px tall" is not a fault of the orchestrator. The worst-10° figure (17%) is a separate line and does not replace the size limit.
  - **Fix:** the top-centre segment holds steady on the limiter (for example the shift red, or held white). Only a ≤42 px keystone at its centre strobes, white-hot, with no red. Limiter-off keeps its own steady element (the gap in the guide works if it stays steady, not alternating). Post both looks' diff boxes.
1. Both looks read as the real Revuelto screens, with our twist: **yes.** Corsa has the letterbox, the chamfered light guides, the hex carbon and the red-keyline gear; Strada has the round dial in ")(" brackets.
2. Ready for plates once the RL13 fix is drawn: **yes.** The hex carbon bowl (ComfyUI) must read as forged hex weave at 1:1, not a printed pattern, with the clear-coat sheen under the cap. The knurled rotors and chamfer light guides come from Blender. All go through Asset check, then my stage 4.
3. The gear's red keyline at idle and in cruise, as the real Corsa gear (ref_01): **yes.** It is the gear's own identity on a live readout, not a rev part, so RL18 does not apply. It must not change before the shift. The shift fill is the RL20 cue.
- Also yes: RL11 rising to the shift and the limiter, the shift hold with 0 px flashing, static p95 0.198/0.105, and the glance gate (0 fails in 22 frames).

## 2026-12-16 14:10 · v3.2 re-check (lead-design): R0 PASS
POSTS.md row P2b (14:01) is present. Measured here on frames\*_s5_limiter_on vs *_s6_limiter_off (max channel delta > 12, 30 px cells):
- **RL13: yes.** Corsa changes 300 px in one 32x10 box, and Strada 313 px in one 40x10 box. Both are within 42 on the longest side, glow included. On the on-phase Corsa has 0 red px. Strada has 8 red px, which are the anti-aliased seam where the keystone's glow meets the steady red arms. That is not a red flash, and it is accepted. Only the keystone strobes; the crown stays steady at the shift light.
- **RL4/RL19: yes.** Limiter-off differs from shift by 6.1k px (Corsa) and 5.1k px (Strada). The steady dark gate at the crown's centre is the off-state's own element, and it is a luminance step, not a change of hue.
- **Look:** a white-hot keystone set into a dark gate between two red arms reads as part of the light guide, the way the real car's crown would carry it, not as a dot pasted on. Yes.
- **D8:** guides at 28 px clear the cockpit envelope. Yes.
- **Q2 (plates):** the shared forged carbon v3b under a 0.06 clear coat is the right material for the hex tiles. Judged at stage 4 at 1:1, after Asset check. The static p95 (0.198 Corsa) sits just under the cap, so the plate render must not lift it: keep the coat's glints in the knee to ≤0.35.
- Carried to code: the ≥21-frame flash audit, and RL17.
