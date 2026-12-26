# Lead · Design R0: Lightpainter board R2 (2026-12-16)
Request: reviewers\requests\20261216-0849_Lightpainter_board_R2_R0.md. POSTS.md row present. Findings and yes/no only.

**Verdict: HOLD on one item, the limiter's off picture (RL4). Everything else is yes.**

1. Long-exposure light, not a path plot: **yes.** Lamp pairs in a lit tube body with a halo, width following speed and a fade with distance read as a 240 s exposure at 1:1. The pen head's diffraction star is a strong touch.
2. Rev indication built into the form: **yes for rest, build-up and shift.** The rail cursor, the rail fill from stage 1, the star growing, and at the shift the rail, gear, pen head and last 80 m in steady violet. No foreign row. **Limiter: no, as drawn.** Only D-on exists. With the chevron off, D is the same picture as C-shift (rail, gear and star all violet), so limiter-off equals shift (RL4). Fix: give the limiter a steady element of its own that shift does not have. For example, the rail's 0 stop and end cap turn steady white-hot, or the pen-head star goes white. The chevron (≤42 px, 10 Hz, white, no red) stays the only strobe, dark when off. Draw D-off in both views and post the on/off diff, plus the shift against limiter-off count.
3. RL20, the fill ending at the chevron beside the gear, and the gear turning violet at the shift: **yes.** The gear itself carries the shift cue, and a strobe beside it instead of a HeroGear pulse is acceptable.
4. Static marks at 0.15: **yes.**
5. Timer cap 22 px clear of the corner mark: **yes.**
6. Hood keeps altitude, braking and the split: **yes, as reported.** I did not check the hood at 1:1 in this round; I will at stage 4 or in the panel.
7. E drift, axle split ×6 with the lit hatch and "SLIP 31° · ×6": **yes,** it reads as the signature moment.
8. Layout, gear and speed in the viewfinder corner, rail across the top, trail filling the rest: **yes,** distinct from the shared layout and from WindshieldHud and ArNav.
- Plates after the R2.1 re-check: the dark-frame grain at ≤2%, the star/cross-section LUT and the Blender rail plate (unlit) go through Asset check, then my stage 4. Carried: the ≥21-frame flash audit and RL17.

## R2.1 re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, D-on against D-off with the board caption row masked: 340 px in a 24x41 box in both views, 0 red, 234 white px. The chevron is the only strobe.
- RL4: yes. Limiter-off now has its own steady picture: the pen head clips white-hot instead of the violet star, and the rail's 0-to-limiter box is white. It differs from shift by 13.9k px (hood 11.2k).
- Go to plates: the dark-frame grain at ≤2%, the star/cross-section LUT and the unlit Blender rail plate, through Asset check, then my stage 4. Carried: the ≥21-frame flash audit and RL17. The hood view gets a 1:1 look at stage 4.
