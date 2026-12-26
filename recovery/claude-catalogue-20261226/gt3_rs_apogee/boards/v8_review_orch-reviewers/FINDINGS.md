# Gt3RsApogee board v8.1: R0 (Lead · Design, 2026-12-15): PASS, with two edits before Blender
Evidence: boards\v8\real_vs_board_v8_1.png, 01–06 at 4K, a 1:1 crop of 04 against 05 at the shift sector.

| Line | Yes/No | Finding |
|---|---|---|
| Recreation of the 992.1 GT3 RS cluster | yes | Black turned dial, white batons, the yellow tick track, the yellow needle, the two angled side screens (Track / Chrono). The space theme is gone. |
| Golden rule / RL1 (the car's own device) | yes | The yellow tick track is the limiter; the v6 pill row is gone. |
| K7, the two yellow light bars on the pillars | **no: drop them** | The real 992.1 cluster has no light pipes on its pillars (ref 01). They add a second rev device beside the dial, which the golden rule forbids, and at the shift they are the brightest lines in the frame. |
| RL4 / RL12 (shift and limiter distinct in a still) | yes, tighten | 05 adds a white-hot block over the shift→limit sector (about 30×50 px), so a still is distinct. Draw it as lit white-hot track ticks in the dial's tick language, not as a solid block. |
| RL15 (red) | yes | A dim fixed red band from the limiter up is the printed scale; bright red only shift→limit from stage 3. |
| RL20 | yes | The steady bar under the gear at shift and at the limiter. |
| Static cap (question b) | **no exemption** | Batons stay at or under the 0.20 cap at rest and turn white as the needle passes (live, not static). Idle p95 of the lit pixels is 0.097. |
| Dial print | nit | "GT3 RS" is plain text; the real dial carries the GT3RS script wordmark. Use the script in the Blender dial. |

**PASS.**
- Make v8.2 in the generator: K7 removed, and the limiter drawn as lit ticks. No new R0 is needed; post the 04/05 pair.
- Blender (turned dial, bezel, needle, hub, screen glass, pillar without light pipes) may start now.

## v8.2 (2026-12-15): PASS
- The K7 pillar pipes are gone, so the tick track is the one rev device.
- RL4 / RL12 / RL19 yes. The shift is the yellow arc turning white-hot near the shift point. The limiter turns the arc steady red and strobes a white strip at the needle; frame 05b (off phase) shows the red arc with no strip. The three stills differ by more than hue. Measured on a 1:1 crop of 04, 05 and 05b.
- RL13 yes. The strobing strip is 40 px, under 42, with no glow.
- Contrast yes: gear 12.8–13.4:1 and speed 6.2–7.1:1, the build chat's glance numbers.
- Static cap: idle lit p95 0.097. Batons at rest get **no** exemption (question b, answered again). They stay grey under 0.20 at rest and turn white live as the needle passes.
- Nit, carried to code: the white strip still reads as a solid block. Segmenting it along the tick pitch would match the dial's language; not a blocker.

## v8.3 (2026-12-15): PASS, strip nit closed
Checked on sector_v8_3.png, the 3x crop.
- At the limiter only the shift-to-limit sector changes: long white-hot ticks on the on phase, red ticks on the off phase. The build-up ticks stay yellow and hot.
- No filtered glow.
- The strip is now drawn in the dial's own tick language. The board is final; Blender can start, with the GT3RS script on the dial.
