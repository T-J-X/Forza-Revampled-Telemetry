# LfaV10Nurburgring board v3.3: B3 (RL13 as tightened on 2026-12-16 at 11:27)

The generator is `..\gen_v3_3.mjs`: board v3.2 with only the limiter changed. Everything else in v3.2 stands (Lead · Design: A1-A3, B1, B2, B4 and "bath never toggles" are met).

**Change.** At the limiter, the red-sector arc on the outer band track (shift_rpm to the scale end) is steady white-hot in both phases. Only a keystone strobes: 7° of that arc, centred at 9,500 rpm between the 9 and the 10. It is white-hot in the on phase and a dark notch (#2A0806, never red) in the off phase, and it has no glow of its own. The bath, the 12 steady slots, the disc edge and the gear halo are identical in both phases.

| Check | Result | Evidence |
|---|---|---|
| The on/off change box is at most 42 px on its longest side, glow included | yes. Every pixel that changes by more than 2 levels on any channel sits in **29x29** px at 4K (2052,1674 to 2080,1702), 406 px in all. This holds for Real s5/s5b, Dark s5/s5b and the review pair 03/03b. | `diff_boxes.txt`, `diff_*\*_heat.png`, `P2c_diff_heat.png` |
| Flash audit, 24-frame hold, Real and Dark | 10.0 Hz, 3 on / 3 off. General flash: 371 px within 28x28. **Red flash: 0 px.** The worst 10° field holds 371 of 21,526 px² (1.7 %), and the tallest part is 21 px. | `flash_limiter.txt`, `flash_dark_limiter.txt` |
| The bath is identical on and off | yes: no pixel outside the keystone box changes. | `diff_boxes.txt` |
| The on phase is at least 4.5:1 (RL11) | yes. Keystone zone at glance: bright 0.783 against dark 0.119 = **4.9:1**. In the off phase it is 0.574 against 0.052; the arc's steady ends stay lit. | `glance_limiter.txt` |
| Limiter off keeps its own steady element (B4) | yes: the 12 slots are lit steady, and the white arc is steady with the dark notch. | `P2c_keystone_on_off.png` |
| Glance on the six limiter frames | 102 reads, 0 fails | `glance_limiter.txt` |
