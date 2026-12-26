# PaganiHorologerie board v3: R0 (Lead · Design, 2026-12-15): PASS
Evidence: boards\v3\crop_01..06 (1:1 crops).

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule / RL1 | yes | The v2 dot row is gone. The revs live in the tach's own sector, the car's built-in device. |
| §7 row (remove dots, light the red sector from shift_rpm) | yes in part | The sector lights from shift_rpm: cream for the build-up and shift, red on the limiter. The hub lamp from §7 is not drawn; add it in code (a lume hub that warms at the shift), or record it as a departure. |
| RL4 / RL12 (rest, build-up, shift and limiter distinct in a still) | yes | Rest is unlit. The build-up is a short cream arc. At the shift the cream arc goes full and the gear box gets a cream frame. At the limiter the arc turns red and the gear box gets a red frame. |
| RL15 (red only at the limiter) | yes | Red is lit only at the limiter. The printed red 7 and its ticks are the static scale. |
| RL20 (cue ends at the gear) | yes | The gear box frame echoes the stage; the numeral stays white. |
| Layout / hardware | yes | The twin carbon dials with the centre screen, knurled bezels and guilloché hold the reference. |
| Glance hazard | nit | In 05_limiter the right dial's knurled bezel catches a near-white specular band (the G-swing key). In a still it reads as a second lit device. Cap that knurl's specular below the lit sector's peak in code. |

**PASS.** The plate v3 (c0b0cf91, PR #88) goes to Tools · Asset check. Carry the hub lamp and the knurl cap into the code.

## RL13 height ruling (code ae62889a, 2026-12-15): option (c), white-hot
The board v3 limiter strobes the drum lip (174x185 px) and the chapter ring (103x129 px). That fails RL13's 42 px line. Strobing it red also breaks "no red flash", the same as T50 v4 and Gt3 v9.0. That is my miss at board R0.
- **Ruling: (c).** On the limiter the red sector on the ring **and** the drum lip hold **steady red** in both frames. Only one arc segment at the sector's limiter end strobes: **at most 42 px on its longest side**, at 10 Hz, lit on its first frame, **white-hot** on (core about #FFE8EC), red-dark off. It is the "jewel" that flashes, like the Bugatti stones and the T50 crescents.
- (a), a departure: no. This is the flash-safety line, and no dash takes a departure on it.
- (b), only the ring strobes: no. The ring is still 129 px tall.
- The shift stays as passed: a full cream arc and a cream gear frame. RL4 then holds three pictures: shift cream, limiter steady red with a white-hot tip, off-phase red with a dark tip.
- **Board first:** re-render 05 and 05b on the board (Penpot and PNG). Post the on/off diff (box ≤ 42 px, 0 red on the on phase) and the flash map. Then code. I re-check from the diff alone.
