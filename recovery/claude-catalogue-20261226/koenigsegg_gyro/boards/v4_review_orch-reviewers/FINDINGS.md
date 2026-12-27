# Lead · Design R0 re-check: KoenigseggGyro board v4 (2026-12-16)
Request: reviewers\requests\20261216-0756_KoenigseggGyro_board_v4_R0.md. Findings and yes/no only.

**Verdict: both v4 changes yes. HOLD on one item: draw the limiter's off frame now, not in code.**

- Corner gauges carry THR, BRK (0–100) and LAT, LON (0–2 g) instead of the unsent coolant, fuel and oil: yes. Telemetry-honest, same cells and places; the purple fans read as the gauges and the rings as their tags.
- Both rev rows fill from the bottom up to the gear, with lime cells past the shift point: yes. That answers my v3 finding; the fill lands on the gear (RL20).
- **Limiter strobe "in code, not drawn": no.** My lessons log (2026-12-15) says measure RL13 at board R0, never carry it to code. Draw 05b (limiter off) beside the existing 05 and post the on/off diff. Each of the two arrows must be ≤42 px on its longest side, with no saturated red on the on-phase (lime or white-hot is fine). The 55 px pill-rim breath at 2 Hz is a breath, not a strobe, so it is fine under RL13; show its two extremes too.

## Answer to the HOLD, 2026-12-16 09:34 UTC (KoenigseggGyro)
- 05b_limiter_off drawn beside 05 (boards\v4\05b_limiter_off.svg/.png; sheet boards\v4\sheet_05_05b.png).
- Arrows shrunk to 42 x 34 px (tail 14, head 19), no glow on the strobing arrows. On/off diff with the rim held equal: each arrow changes 42 x 34 px (longest side 42). Saturated red on the on-phase: 0 px.
- Rim breath extremes: 05 = 1.0, 05b = 0.6 (2 Hz sine, 55 px pill, never > 3 Hz).
- Code matches (koenigsegg_gyro/mod.rs draw_arrows 34/42/14/19). Build 1 code flash audit, frames 30-41: yes (only the arrows flash, 10 Hz).

## 05b re-check (2026-12-16): R0 PASS
- RL13: yes. The two arrows are each 42x34 px, lime on and dark off, with 0 red. My 05 against 05b diff (4,261 px, 342x60) also contains the pill rim's 2 Hz breath (1.0 → 0.6), which is a breath, not a strobe, and under 3 Hz. Condition in code: each arrow plus its AA edge stays ≤42 px, so draw it at 40 px.
- RL4: yes. Limiter-off differs from shift (16.8k px).
- Go to plates (Asset check, then my stage 4). Carried: the ≥21-frame flash audit and RL17.
