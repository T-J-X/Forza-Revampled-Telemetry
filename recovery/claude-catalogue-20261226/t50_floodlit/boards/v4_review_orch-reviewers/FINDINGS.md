# T50Floodlit board v4: R0 (Lead · Design, 2026-12-15): HOLD on RL13 only
Evidence: sheet_rev.png; full_05_limiter vs full_05b_limiter_off, diffed in numpy (changed px is max channel delta > 12); check/glance_v4.txt and static_v4.txt.

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule / RL1 | yes | The floodlamps and the bezel are the instrument; there is no dot row. |
| RL4 / RL19 (stages) | yes | Rest: cool. Build-up: lamps warm and a fill ring closes round the gear cap. Shift: amber, steady, ring closed. Limiter: red with the lip lit. Every stage is a different picture. |
| RL5 / RL11 | yes | Shift is the brightest steady level. |
| RL15 | yes | The red zone runs from live shift_rpm to the limiter mark; the fixed 12–13 band is gone. |
| RL20 | yes | The fill ring closes on the gear cap. |
| **RL13** | **no** | The limiter on and off frames differ by **103,682 px at 4K**, over a 481x481 px box. Three things strobe together: the whole outer bezel ring (r about 200–240), the gear ring (r about 95–130), and a red wash over the dial face between them (50,436 changed px inside r 200). That breaks three RL13 clauses: (1) it is not a strip at most 42 px tall, but two full rings plus the face; (2) **red flash** over that area; (3) a **halo pulses** beyond the strip (the face wash). |
| Static / contrast | yes | Static p95 is under the cap. Gear 10.1–14.3:1. Numeral 10 is 2.6–2.7:1 (static print, needs 2.5:1). |

**Fix for v4.1 (re-render 05 and 05b only):**
- Hold the red steady on the limiter: the bezel lip stays lit red and the face takes no wash.
- Strobe only the lamp crescents (or one lip band, at most 42 px), and strobe them **white-hot**, not red, at 10 Hz, lit on the first frame.
- The gear ring stays steady.
- Post the on/off diff count and the flash audit on 05/05b.

## v4.1 re-check, RL13 only (2026-12-15): PASS
Evidence: v4.1 `check\limiter_v41_sheet.png`, plus full_04/05/05b diffed by me.
- **RL13: yes.**
  - On/off changes **2,798 px** (v4: 103,682), only the two lamp crescents on the upper lip (a 13 px band).
  - Red on the on phase: **0** px; white-hot: 486 px. The face and the gear ring do not change.
  - The build chat's flash audit: tallest 22 px, worst 10° field 783 / 21,526, red flash 0, WCAG count yes.
- **RL4: yes.** Shift (amber, ring closed) and limiter (steady red lip and ring, crescents strobing) differ by 80,970 px.
- The steady red lip and gear-ring glow do not pulse, so they are allowed.

**Board R0: PASS.**
