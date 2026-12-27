# BugattiTourbillon board v2.5 (Build BugattiTourbillon dash, 2026-12-15)

Fix round on Lead · Design's R0 under REV-LIMITER-SPEC (`..\v2.4\review_orch-reviewers\FINDINGS.md`, last section). Generator `gen25.mjs` (fonts arg: repo `assets/fonts`), rendered with headless Edge at 3840x2160. Review crops in `check\`.

| R0 line | v2.5 |
|---|---|
| Section 7: rubies are bare spheres at a fixed 7–9 | Seven rubies set in gold chatons (light-following gradient, dark seat, drop shadow) on the chapter ring, the first at live shift_rpm and the last at limiter_rpm. v2.5b (orch-hypercar, 12-15): one row on the chapter ring's outer edge at 0.68R, the stones and chatons sized to the live band (stone r = min(4.4, 0.32 x pitch), chaton r = min(7, 0.48 x pitch)), so a narrow band gives a fine jewelled arc, never a stack of beads; the two-row pavé is dropped. The board car is shift 8,600 and limiter 9,400, so the band visibly follows live values. |
| RL4 four states | 01_rest (all smoked), 03_build_up (7,350 rpm = 0.85 of shift: 4 of 7; steps 2 / 4 / 6 at 0.75 / 0.85 / 0.93), 04_shift (all 7 steady), 05_limiter + 05b_limiter_off (all 7 strobe, on and off phase). 02_mid_cruise and 06_drift_braking kept. |
| RL15 red from live shift_rpm | The red sector is a thin engraved inlay (3 px, 55%) at 0.695R from live shift_rpm to limiter_rpm; numerals and ticks at or above shift_rpm are red. The painted 9.25–10 arc and its blur wash are gone. |
| RL20 gear cue | The gear window rim turns accent (3.5 px) steady from the shift and through the limiter; it never pulses while the rubies strobe. |
| TOURS recess (fix 1) | Engraved: dark upper wall (−1.2 px), light lower lip (+1.2 px), floor `#3E4247` (about 0.20 luminance). |
| V10 squint (fix 6) | Unlit stones are one stop dimmer (`#3A1A22`/`#1A080E`), and the red sector is a thin dim line under the lit stones, so squint shows the stones and the sector as two masses. Needs the reviewers' squint check. |
| Plate (2026-12-08 hold) | Plates rendered on `origin/claude/orch-hypercar-aefcbe` (84e64a27 etc.). |

Not done: the Penpot page `07 · BugattiTourbillon` is not updated by this thread. At 13:23 UTC penpot-2 was down (and penpot-1…10 reported ECONNREFUSED); orch-hypercar took penpot-3 for "BugattiTourbillon board v2.5 import", so it owns that import.
