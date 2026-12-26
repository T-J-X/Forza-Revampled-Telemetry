# Lead · Design R0: AmgMbuxTrackPace board v3.1 (2026-12-16)
Request: reviewers\requests\20261216-1200_AmgMbuxTrackPace_v3.1.md (orch-supercar R0 PASS). POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD on RL13 only. Q1–Q3 are yes.**

- **RL13: no.** The request says "strobe 25 px", but that is the height. Measured here, st5 against st6: the whole row of 24 horizon cells goes from white to dark (zoom_st5_vs_st6_2x.png). The changed box is **458x32** in the cockpit (12,581 px, 46 red px) and **510x32** on the hood. The limit is that the on/off changed box is ≤42 px on its longest side; the spec's word "tall" was ambiguous and was fixed today.
  - **Fix:** the cell row holds steady white on the limiter. Only the centre pill on the horizon between the two red marks (≤42 px) strobes, white-hot.
  - Limiter-off needs a steady element that shift lacks, only on the limiter: for example the pill holding an ~18% ember, or the two red marks lit brighter. A dark pill alone is just the off-phase.
  - Post both views' diff boxes.
1. It reads as the real MBUX Track Pace, with our twist (glass wings, domed radar, glass lane floor): **yes.**
2. The 1:1 look is at the bar for plates once the RL13 fix is drawn: **yes.**
   - Blender: wing rims and the radar dome.
   - ComfyUI: the floor's halftone glass and the map glass. Both must read as glass at 1:1, not a printed dot screen.
   - All go through Asset check, then my stage 4.
3. Salmon-red G maxima as recreation (ref_12): **yes.** They are live G data, not a rev part, and they match the reference.
- Also yes: RL11 (0.304 / 0.320 / 0.369, then a shift at 0.749), stage 3 at 7.6:1, static p95 0.196/0.199, the glance gate with 0 fails, and free roam showing only the Ready timers and TRAIL.

## v3.2 re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, st5 against st6: 523 px in **34x16** in the cockpit and the same on the hood, with 0 red. Only the centre pill strobes; the 24 cells hold steady white.
- RL4: yes. Limiter-off differs from shift by 14.4k px (cockpit) and 10.0k px (hood): the red marks burn brighter and wider.
- The 10 Hz rate is fine because the strobe field is 2.4% (≤42 px). The ≥21-frame flash audit is carried to code.
- My v3.1 Q1–Q3 yes stand. Go to plates, then Asset check, then my stage 4.
