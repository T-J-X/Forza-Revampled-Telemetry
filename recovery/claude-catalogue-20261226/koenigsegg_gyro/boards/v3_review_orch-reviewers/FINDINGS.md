# KoenigseggGyro board v3: R0 (Lead · Design, 2026-12-15): PASS
Evidence: boards\v3\crop_01..06; envelope_check.txt (every state INSIDE).

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule / RL1 | yes | No foreign pods. The revs are the screen's own segmented arc plus its lime shift arrows (the car's device). |
| §7 row (give the revs a graphic: lime lines fill outward, arrows at shift_rpm) | yes | The segments fill white with the rpm, the last ones turn lime, and the arrows light at the shift. |
| RL4 / RL12 | yes, thin | Shift and limiter differ in a still only by the lime frame on the rpm pill. In code, the limiter must strobe that pill frame and the arrows (reduced flash as a breath), while the shift holds them steady. The difference has to show in the RL re-run as a pair of stills. |
| RL15 / RL20 | yes | No red. The fill runs up both sides to the gear at the top centre. |
| OLED | check in code | The indigo screen field is a large static area. Measure it at or under the 0.20 static cap (p95), and keep it near-black rather than lit blue on the C1. |

**PASS.** The plate may queue on the 3070 after Pagani.
