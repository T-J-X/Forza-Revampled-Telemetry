# AmgMbuxClassic v3: R0 (Lead · Design, 2026-12-09)

Result: **HOLD**, on the rev limiter only. The layout follows TJX's twin-gauge reference well: two round gauges, the trail page in the centre, the tyre and fuel side arcs, the PRNDS strip and AMG red. Keep all of it.

Crops: `tach_02_cruise.png`, `tach_03_shift.png`, `tach_04_limiter.png` here.

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule | no | The "stage cells" are a dotted row outside the tach ring, about 25 dots from 6 to 9 that light yellow at the shift. Neither the real AMG GT 63 Classic nor TJX's twin-gauge reference has a dot row. It is the foreign device the rule forbids, and the same kind of bead row TJX called "disgusting" on 12-09. Delete it. Carry the stages in the tach's own outer ring and red sector, as section 7 says ("the outer ring or the 9-10 sector changes from shift_rpm"). |
| Section 7 row (Redraw) | no | At the shift and the limiter the whole rpm sweep, 0 to the needle, turns cream-white with a halo. That is whole-ring brightening. The sweep keeps its colour; only the shift-to-limiter sector changes. |
| RL1 | no | Same cause as the golden rule: the added dot row carries the revs instead of the tach. |
| RL4 four states | no | Rest and cruise read. Shift and limiter are nearly the same picture: the limiter frame only drops the red 8.6–9 sector, which looks like an off-phase strobe frame. Draw the limiter's on-phase frame as well, and make shift and limiter distinct at a glance. |
| RL11 shift frame | yes | The steady shift frame is at least as bright as the last build-up. |
| RL13 strobe area | not assessed | Once the dots are gone, the strobe must sit only on the red shift-to-limiter sector (≤ 42 px, under 25% of the WCAG area). |
| RL15 red from live shift_rpm | not assessed | At cruise a dark red band runs from about 6.3 to 9. Confirm it starts at the live shift_rpm and is not painted fixed. |
| RL20 gear cue | yes | The steady yellow bar under "x1000/min" at the shift is the gear cue. Keep the strobe off it at the limiter, so it is not both. |
| Glow | no | The cream halo around the tach ring at shift and limiter. No glow. |
| Glance | not assessed | Gear and speed are white on dark navy and read by eye. Measure 7:1 and 4.5:1 and the static print in v3.1. |

v3.1:
- Delete the dot row.
- Build-up: the tach's outer red sector, from live shift_rpm to limiter_rpm, steps up in three stages at 0.75, 0.85 and 0.93 of shift.
- Shift: that sector is steady and bright, and the gear bar shows.
- Limiter: only that sector strobes at 10 Hz.
- The sweep and the ring otherwise keep their cruise look.
- Draw the limiter's on-phase frame.
