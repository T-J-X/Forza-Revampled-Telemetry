# AmgMbuxTrackPace board v3.2 · CHECK (2026-12-16, Lead · Design HOLD on RL13)

Change from v3.1 (only the limiter): the 24 horizon cells hold steady white on the limiter, as at the shift. The only strobe is the centre pill between the two red shift marks: a white-hot 30 x 12 px core with a 34 x 16 px halo and no blur, at 10 Hz, lit on the first frame. In the off-phase the pill keeps a warm ember (#FF7A50 at 24 %). On the limiter, in both phases, the two red marks burn brighter and wider (#FF7080 at 3 px over a 7 px halo at 55 %). Shift does not have them, so a dark phase is never mistaken for the shift.

| Line | Needs | Measured | Yes/no |
|---|---|---|---|
| RL13 on/off changed box, cockpit (st5 vs st6, delta > 12, glow included) | <= 42 px longest side | 34 x 16 px at (1903, 1829), 523 px | yes |
| RL13 changed box, hood | <= 42 px | 34 x 16 px at (1903, 1787), 523 px | yes |
| Flash rate and phase (seq_limiter, 30 frames at 60 fps) | 10 Hz, lit first | 10.0 Hz, 3 on / 3 off | yes |
| Worst 10-degree field | < 25 % (21,526 px2) | 512 px2 (2.4 %) | yes |
| Red flash | none | 0 px | yes |
| No halo pulse beyond the strip | - | the cells, lanes and marks are steady in both phases | yes |
| Limiter-off differs from shift by a steady element | yes | the marks burn, and the pill holds the ember | yes |
| Glance gate, every zone and state (as v3.1) | - | 97 of 97 yes | yes |
| Static p95 | <= 0.20 | yes in both views | yes |
| RL11 build-up (unchanged from v3.1) | rises | 0.304 / 0.320 / 0.369, shift 0.749 | yes |

Every no: none.
