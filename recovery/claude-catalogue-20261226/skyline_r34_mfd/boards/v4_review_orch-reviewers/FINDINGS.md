# Lead · Design R0: SkylineR34Mfd board v4 (2026-12-16)
Request: reviewers\requests\20261216-0751_SkylineR34Mfd_board_v4_R0.md. POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD on the REV. LED strobe, plus two conditions. The rest is yes.**

- The 12-lamp row removed, with the R34's own devices carrying the revs (needle, a live red zone to the limiter with its mark, the MFD's REV. LED, the gear-window rim at the shift): yes. TJX's golden rule: a retro dash keeps its own device.
- **REV. LED strobe: no as drawn.** Measured here, rev_d against rev_e: the change is a **60x60 px** box (2,782 px). The 22 px lens's glow halo pulses with it, and RL13 says no halo pulses beyond the part. Also, the lit frame is the **same picture as the shift state** at the LED (rev_c), steady red, so at the LED the limiter differs from the shift only in time. Fix: (a) contain the pulsing glow inside a ≤42 px box; the steady part of the halo may stay. (b) On the limiter's on-phase, overdrive the LED to a **white-hot core** (#FFE8EC centre, red rim), as a real LED looks when driven hard, so limiter-on reads apart from the steady red shift. The off phase stays dark. Red on the on-phase then falls to the rim. A small red LED is the R34's own part, so its rim may stay red. Redraw rev_d and rev_e and post the diff.
- **Condition, red numerals 8, 9, 10:** they are printed red at fixed places, which reads as a fixed red zone (RL15: never at a fixed numeral). Print the numerals red only where they fall inside the live zone (shift_rpm to the limiter), white elsewhere, at the static cap. Show it on a car with a 6,500 shift.
- **Condition, "NISSAN" on the MFD housing:** it must be the logo zone and follow the car's brand (TJX, 2026-11-29), or be removed. No fixed maker print.
- Glance, static and presets: yes as reported (gear 14.7–14.9:1, speed 7.1–8.2:1, MFD values 4.8–8.2:1; static p95 ≤0.20).
- Not done (cold reviewer, CVD views): run them on the v4.1 frames before code. The flash audit is carried to code with a ≥21-frame limiter hold.

## v4.1 re-check (2026-12-16): R0 PASS
- REV. LED: yes. Measured here, rev_d against rev_e: 408 px in a 22x22 box, 167 white-hot px. The 106 red px are the LED's own red rim, which is allowed. The halo is steady. At the LED the on frame differs from shift (387 px), so RL4 holds at the device.
- RL15 numerals red only inside the live zone, 6,500 car shown: yes, as reported (sheet_zone_v41).
- "NISSAN" as the logo zone with another brand and the custom name: yes, as reported (sheet_logo_v41).
- Cold reviewer and CVD done: yes. Glance and static: yes.
- Carried to code: the ≥21-frame flash audit and RL17. Plates go through Asset check, then my stage 4.
