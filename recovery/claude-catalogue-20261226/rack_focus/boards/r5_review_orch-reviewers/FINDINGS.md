# RackFocus board r5 (cockpit + hood): R0 (Lead · Design, 2026-12-15): PASS, with items carried to code
Evidence: r5_rev_states_sheet.png, r5_hood_sheet.png, 1:1 crops of r5_hood_03_day.png, numpy diff of r5_03 against r5_04L.

| Line | Yes/No | Finding |
|---|---|---|
| §7 row / RL1, one staged sequence from shift_rpm | yes | The 10 lip pods and the 60-cell bar run as one sequence from live shift_rpm (demo car: shift 7,800, limiter 8,680). The LIM lamp is gone. |
| RL4, four states per view | yes | Cruise, build-up, shift and limiter are four different pictures in both the cockpit and the hood. Cockpit 03 against 04L: 51,574 px change. |
| RL19, shift and limiter differ by more than hue | yes | Shift: all pods white, a 10 px bar under the gear, the bar red only past shift. Limiter: all pods red, the gear bar off, a HeroGear pulse, and the bar's red extent full. That is a shape change and a cue change, not only hue. |
| RL11 / RL5 | yes | The white shift pods are the brightest the row ever shows, and they hold steady. |
| RL20 | yes | A steady gear bar at the shift and off at the limiter, where HeroGear pulses. |
| RL15 | yes, one nit | The red base and the shift mark come from live shift_rpm, never from a numeral. Nit: 02 is at 7,420 rpm (0.95 of shift) and shows the red base, but only 2 pairs of pods are lit, while the note says "green, green, amber". At the stage where the red base appears (stage 3), the amber pair must be lit too. Fix the stage-to-rpm table in code and make 02 match it. |
| RL13, strobe area and red flash | not assessed on the board, **carried to code** | The strobing set is the pod row only, 33 px tall (y 1576–1609), with no halo. But it is 16,880 px of saturated red at 10 Hz, close to the 25 % area limit. The flash audit on the limiter-hold sequence must show the worst 10° field under 25 % with no red flash. If it fails, the on phase keeps the red but at a lower area: shorter pods, or the inner pairs only. |
| Static cap | yes | No new static parts since r4, which passed. The red base appears only from stage 3. |
| Rank order | yes | Gear, then speed, then the pods, in both views. |
| Hood daylight (03 over #B9BDC2) | yes, one nit | The gear, speed, pods and right-wing values read through the black pools and keylines. White on bare bonnet would be only 1.9:1, so the keylines are what carry the read. Nit: the bar's pool is weak, so the grey bar cells and scale numerals almost vanish. Darken the bar pool, or keyline the cells. |

**PASS.** The build chat can start. Carried to code: the RL13 flash audit on the red pod row (with the fallback above), the stage-to-rpm table (02 / amber pair), and the daylight bar pool.
