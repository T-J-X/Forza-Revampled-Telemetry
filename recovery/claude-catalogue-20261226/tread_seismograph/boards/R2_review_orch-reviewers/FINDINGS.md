# Lead · Design R0: TreadSeismograph board R2 (2026-12-16)
Request: reviewers\requests\20261216-0908_TreadSeismograph_board_R2_R0.md. POSTS.md P1 row present. Findings and yes/no only. Crops: zoom_drum_lens.png.

**Verdict: HOLD on one small item, the stop lens's glow (RL13). The structure and the four rev pictures are yes. The paper and steel look is owed by the plates.**

- A seismograph record behind the car, not a wireframe: **yes in structure, not yet in material.** The strips are filled bands with a scratched trace, carried by four pen carriages on two beams at two depths, with drums at the contact patches. It no longer reads as outlines. At 1:1, though, the drum is a flat grey capsule, and the 3% soot grain on #121214 paper is invisible on the OLED. The look the question asks for comes from the plates, and at stage 4 I will check for:
  - paper: a visible cut edge with a slight lift and shadow, the 10 m notches, and a soot ground with grain perceptible at 1:1 (static p95 ≤0.20);
  - drums: turned steel ends with a knurl or flange and one key highlight under the knee (≤0.35);
  - pens: a carriage, a pen arm and a tip that reads at 1:1.
- Four rev pictures from the stylus: **yes.**
  - rest: a cold head and a pale trace;
  - build-up: the heated tip and a stage-coloured trace;
  - shift: the head locked violet on the notch, the zone lit, and a steady violet keyline at the gear (RL20);
  - limiter: the trace flat against the stop and the stop lens strobing.
  Shift against limiter-off differs by 54.8k px (hood 40.2k). It is built into the form: the scale is 0..limiter_rpm with a steel end-stop (RL15), and the pod row is gone.
- **Stop-lens strobe: no, small.** Measured here, D against D2: 1,223 px in a **27x52** box (hood 1,021 px, 27x44), with 0 red and 268 white px. The lens is 12x40, but its glow pulses with it, pushing the longest side past 42 px. Fix: hold the glow steady (or remove it) and strobe only the 12x40 lens body. Redraw D and D2 in both views and post the diff. No other change is needed for R0.
- The board rulings (camera D1, paper scale D2, lanes, deflection clip, reverse, baseline): yes as stated.
- Static (apex 0.058, print 0.181, notch 0.11, sheen 0.117): yes.
- "PORSCHE" top right: yes, as the logo zone following the car's brand.

## R2.1 re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, D against D2: 272 px in an 8x34 box (hood 208 px, 8x26), 0 red, 268 white px. The glow is gone and only the lens strobes.
- RL4: yes. Shift against limiter-off is unchanged at 54.8k px (hood 40.2k).
- Go to plates. Stage 4 checks the paper, drum and pen material at 1:1, as listed above. Carried: the ≥21-frame flash audit and RL17.
