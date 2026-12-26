# Lead · Design R0: LfaV10Nurburgring board v3.2 (2026-12-16)
Request: reviewers\requests\20261216-1215_LfaV10Nurburgring_v3.2.md (orch-supercar R0 PASS). Findings and yes/no only.

**Verdict: HOLD on B3 (RL13) only. Everything else in my 11:14 ruling is met.**

1. Ruling conditions:
   - A1 constant face 0.721: yes. A2 Real/Dim/Dark: yes. A3 orbit and idle dim named: yes.
   - B1 luminance and deuteranopia views: yes. B2 slots 0.956 and disc edge 0.181 above every build-up frame: yes. B4 limiter-off with 12 steady slots: yes (it differs from shift by 10.9k px). The bath never toggles: yes.
   - **B3: no.** Measured here, s5 against s5b: **4,136 px in a 145x112 box, with 978 saturated-red px.** The ≤42 px measure is the on/off changed box's longest side, glow included (the spec wording is fixed today). It is not the thickness of a curved stroke. A ~140 px arc of lamp is a 140 px flash, and its glow brightens the red bath around it on the on-phase, which is the red-flash line of RL13.
   - **Fix:** a lamp ≤42 px long, for example a short white-hot segment or jewel at the 9–10 end of the red sector, with its glow inside the 42 px box. The bath must be identical on and off. The "ring-device stroke width" note I logged earlier applies to a lit ring that holds steady; it does not apply to the part that strobes. Post s5/s5b and the Dark-ladder diffs.
2. The 1:1 look is at the bar for plates once B3 is drawn: **yes.** The satin-titanium ring with 12 through-slots (Blender) must show machining (turned grain and lit slot walls) under the cap. The white annulus must read as printed paper at 0.721, not as a flat fill. All go through Asset check, then my stage 4.
3. The items carried to code in R0_v3_2: **yes, as written**, plus the B3 fix.

## v3.3 re-check (2026-12-16): R0 PASS
- B3/RL13: yes. Measured here in boards\v3_3, the on/off diff is 392 px in **28x28** in all three views (Real s5/s5b, Dark s5/s5b, 03/03b), with 3 red px (AA). The arc and the bath hold steady.
- RL4: yes. Limiter-off differs from shift by 12.5k px.
- My 11:14 ruling is now fully met. Go to plates (the satin-Ti slotted ring, the paper annulus and the bath), then Asset check, then my stage 4. Carried: the ≥21-frame flash audit, RL17, and the Face light setting with OLED care in code.
