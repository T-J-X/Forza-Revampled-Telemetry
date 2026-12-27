# Lead · Design R0: HakosukaS20 board r5 (2026-12-16)
Request: reviewers\requests\20261216-1048_HakosukaS20_board_r5_R0.md. POSTS.md P1 row present. Findings and yes/no only.

**Verdict: HOLD, two small fixes. The tube redesign and the rev-limiter move are yes.**

- Deep tubes (mouth r248 / face r172, 62 px throat, reflection arc on the G swing, chrome ring at the bottom; small cowls r80/r55): **yes.** Beside ref_13 it now reads as hooded cowls with sunk faces, not discs. Your glance gate is yes in all states, static p95 is 0.194, and the top numerals are kept ≥2.5:1 under the lip shadow: accepted.
- Jewel row removed (RL1): yes. Shift goes through the lamp-lit, warming red zone and the needle: yes. The bulb-warm gear window as the steady RL20 cue: yes. A REV jewel in the tach face as the only strobe, in period: yes.

**Fix 1, RL13: the jewel's glow pulses.** Measured here, 03 against 03b: 2,380 px in a 55x56 box (38x41 at a delta above 60), and **234 saturated-red px** where the glow brightens the red zone on the on-phase. Keep the jewel's glow inside its 36 px collar (≤42 px including AA), or hold the glow steady and blink only the lens. The red zone must not change between on and off.

**Fix 2, RL4: no shift frame.** The sheet has cruise, limiter on, limiter off and drift, but no shift state. As written in NOTES, shift (red zone warming plus the gear cue) and limiter-off (red zone lit plus the gear cue, jewel dark) can be the same picture. Draw 02b at shift_rpm, and give limiter-off a steady element that shift lacks. Options: the jewel's off-phase as a steady dim bulb-warm ember (about 18%) only while on the limiter, or the red zone at full heat only on the limiter. Post the shift vs limiter-off diff count.

- After the re-check: Blender to r5's geometry, Asset check, then my stage 4. Carried: the ≥21-frame flash audit and RL17.

## r5 re-submit (2026-12-16): R0 PASS
- RL13: yes. Measured here, 03 against 03c (the off-phase): 650 px in a 29x29 box, 0 red. The glow stays inside the collar and the red zone is identical on and off.
- RL4: yes. The new 02b at 7,500 rpm differs from 03b limiter-off by 16.8k px. Limiter-off has two steady elements shift lacks: the zone at full heat (against a 60% cap before the limiter) and the 18% bulb-warm ember in the jewel. The needle position differs as well.
- Glance yes in all 7 frames; static p95 0.194: accepted.
- Go to Blender at r5's geometry (deep throats, chrome ring, the jewel's chaton), then Asset check, then my stage 4. Carried: the ≥21-frame flash audit and RL17.
