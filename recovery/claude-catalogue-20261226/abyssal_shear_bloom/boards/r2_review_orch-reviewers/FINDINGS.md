# Lead · Design R0: AbyssalShearBloom board r2 (2026-12-16)
Request: reviewers\requests\20261216-0945_AbyssalShearBloom_board_r2_R0.md. POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD, one small fix (the photophore's halo pulses). Everything else is yes.**

1. Apart from the seven Psychedelic siblings and Gt7HoodPro at 240 px: **yes.** The tentacle-and-cell silhouette is unlike any dash in the catalog.
2. Wall light reads as scattering in water: **yes at 1:1, with a nit.** The grain, flashes and scatter falloff read as plankton light, and the vortex annuli in 04 are the best frame on the sheet. At thumbnail size the tentacle reads more like a lit outline tube, because the channel's interior is pure black. **Nit:** let a faint deep-blue in-medium scatter (well under 0.20 at rest) fill the channel behind the wall layers, so it reads as lit water and not a neon outline. The ComfyUI grain plate can carry it.
3. Rev limiter built into the form, with a single pole photophore as the strobe set: **built in, yes** (RL1, RL20: tentacle → membrane jets → collision into two steady eddies; the shape change is the limiter picture, RL12/RL19). **The strobe set: no as drawn.** Measured here, 03c against 03d: 7,514 px in a 99x115 box at a delta of more than 12; 75x93 at more than 30; 50x62 at more than 60; only the core is 19x28. The photophore's glow pulses with it, as on TreadSeismograph. 0 red, so that part is right.
   - **Fix:** the glow holds steady through on and off; only the ≤30 px photophore body (plus AA, ≤42 px) blinks. Redraw 03c/03d and post the diff box.
   - RL4: limiter-off differs from shift (80.1k px), yes.
4. Off-centre cell (gear at x +330) in the cockpit view: **yes.** The gear stays inside the 1200–2640 envelope and in the column gap, and the hero sits where the jets meet. Show it once on a cockpit backdrop in the fit render at code time.

## Departures
- D1 no gear lens, the gear in the zero-shear core: **yes.** The physics keeps the core dark, which is the right reason.
- D2 the lozenge row dropped: **yes** (RL1).
- D3 piecewise scale, top of the range magnified: **yes.** The printed numerals 7/8/9 make it honest. Keep the 7 at the mouth readable at 1:1 (≥2.5:1 static).
- D4 off-centre cell: yes (see Q4).
- D5 the four-paddle lagoon becomes four membrane ports: **yes.**
- Also yes: static numerals at #6F7D8C (0.20); the printed red zone dark until shift (RL18); PORSCHE as the logo zone following the brand.
- Plates after the re-check: ComfyUI plankton grain and the Blender membrane, glass wall and photophore, through Asset check, then my stage 4 (rims on a knee to ≤0.35).

## r2.1 re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, 03c against 03d: 584 px in a 25x31 box (21x29 at a delta above 60), 0 red. The glow is steady and only the body blinks.
- RL4: yes. Limiter-off differs from shift by 79.8k px.
- The channel-scatter nit is done (as reported), and the "7" is at ≥4.21:1, well over 2.5:1.
- Go to plates: ComfyUI grain, then the Blender membrane, wall and photophore, through Asset check, then my stage 4 (rims on a knee to ≤0.35). Carried: the ≥21-frame flash audit (2 Hz breath under reduced flash), RL17, and the off-centre cell shown on a cockpit backdrop in code.
