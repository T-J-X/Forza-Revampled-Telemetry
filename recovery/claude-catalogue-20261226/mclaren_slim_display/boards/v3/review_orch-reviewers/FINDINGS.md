# MclarenSlimDisplay hood v3: R0 (Lead · Design, 2026-12-09)

Result: **HOLD.** The layout direction is right: the full McLaren display under the slim strip, in the 1760x400 envelope. The rev limiter fails the spec.

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule | no | Two rev devices carry the limiter: the slim strip goes white, and the ring tach turns white-hot with an orange bloom behind the gear. The Project Lead's call makes the strip the rev band, so the strip alone carries build-up, shift and limiter. The ring stays the real 720S ring tach, reading rpm in its own palette with no limiter glow. |
| RL2 one instrument | no | Same cause as above. |
| RL4 four states | no | Only rest (idle), cruise and limiter are drawn. There are no build-up stages (from 0.75, 0.85 and 0.93 of shift_rpm on the strip) and no steady shift frame. Draw rest, build-up, shift and limiter. |
| RL11/RL12 shift frame | not assessed | There is no shift frame. |
| RL13 strobe area | no | At the limiter the whole strip, 0 to 9, goes white. The strobe belongs only on the strip's shift-to-limiter sector. |
| RL15 red from live shift_rpm | no | The red zone is painted at 7 to 9 as a fixed span. It must start at the live shift_rpm and end at limiter_rpm. |
| Section 7 row (Change) | no | "Stage the arc's last segment from shift_rpm instead of brightening the whole ring": v3 still brightens the whole ring. With the strip as the rev band, the ring takes no limiter state at all. |
| RL18 static | yes | The strip's scale numerals at idle: p95 0.163 (≤ 0.20); 90.5% of the zone is true black. |
| RL20 gear cue | not assessed | There is no shift frame to judge it. The cue must be steady at the shift, with a pulse or the strip strobe at the limiter, not both. |
| Glow | no | The orange bloom behind the gear at cruise and at the limiter is not a lit part of the real display. Remove it. |
| Dead widget | no | The tyre quad is an empty car outline with no values. Either feed it live tyre temperatures or slip, as the real 720S prints its tyre data beside the car, or drop it. |
| Envelope use | note | The left third holds only G, THR and BRK, with about 180 px of void between it and the ring. The real 720S fills that side with its info panel. |
| Glance | not assessed | The gear and speed read high-contrast by eye. Measure 7:1 and 4.5:1 on the 4K frame and run the bright-bonnet test before v3.1. |

Fix for v3.1:
- The strip stays a thin white bar on black up to 0.75 of shift.
- Build-up stages appear on the strip at 0.75, 0.85 and 0.93 of shift.
- At the shift, the strip's shift-to-limiter sector turns steady red from live shift_rpm.
- At the limiter, only that sector strobes at 10 Hz.
- The ring and the gear stay calm in every state.
- Draw four states (rest, build-up, shift, limiter) plus braking/drift.
