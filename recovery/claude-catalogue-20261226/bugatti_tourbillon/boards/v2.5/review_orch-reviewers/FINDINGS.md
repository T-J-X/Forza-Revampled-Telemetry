# BugattiTourbillon board v2.5: R0 (Lead · Design, 2026-12-15): HOLD on one line (RL4 limiter on phase)
Evidence: check\rubies_sheet.png (2x), states_sheet.png, tours_x4.png, static_v25.txt. Re-check of the v2.4 NO lines.

| v2.4 line | Yes/No | Finding |
|---|---|---|
| Section 7 (rubies in chatons from live shift_rpm) | yes | Seven rubies sit in gold chatons on the chapter ring from the live shift point (8,600) to the limiter (9,400). The rev ticks give way to them, and the stagger for a narrow band is a logged departure. Good jewellery. |
| RL4: rest, build-up and shift | yes | Rest: all seven smoked. Build-up: 4 of 7 lit. Shift: all 7 steady, and the gear-window rim turns accent. |
| RL4 / RL12: limiter on phase distinct from the shift in a still | **no** | In rubies_sheet, "limiter on" is the shift picture again: all 7 lit the same pink, with the same gear rim. Only the needle and the gear numeral differ. This is the same fault VernierLoupe had (12-09). |
| RL15 | yes | A thin red inlay runs from live shift_rpm to limiter_rpm; the painted arc from 9.25 to 10 is gone. |
| RL20 | yes | The gear rim holds steady from the shift and through the limiter, with no pulse. |
| TOURS recess (fix 1) | yes | Engraved: a dark upper wall and a light lower lip (tours_x4). |
| V10 squint (fix 6) | yes | The unlit stones are a stop dimmer and the inlay is a thin dim line, so the stones and the inlay read as two masses. |
| RL18 static | yes | Static p95 is 0.144. Four slivers under 25 px each at y 1891 read 1.0. They are strokes the live speed digits share across the six stills, not static structure. |

**Fix (v2.6, only 04, 05 and 05b need re-rendering):**
- Make the limiter on phase a different picture from the shift. For example, the seven stones go white-hot (a core around #FFE4EA with the ruby rim kept) and the red inlay under them lights full. The off phase stays all smoked.
- The shift stays steady pink, so the build-up, shift and limiter frames read as three different stills.
- Post the 04 / 05 / 05b ruby crops side by side.

This is a quick re-check; everything else passes. The plate goes through its own check (plates_review_orch-reviewers).

## v2.6 re-check, RL4 / RL12 only (2026-12-15): PASS
Evidence: v2.6 `check\rubies_sheet.png`, plus full_04/05/05b diffed in numpy.
- **RL4: yes.** Shift is steady pink stones. Limiter on is white-hot stones with a full inlay. Limiter off is all stones smoked. Three different pictures.
- **RL12: yes.** The cue is a whole row of seven stones changing brightness, not a hue change on a hairline.
- **RL13: yes.**
  - On/off changes 588 px, all inside the stone row's box (27x60 px).
  - The 30% halo stays inside that box (92 faint px), so no halo pulses beyond the strip.
  - Red on the on phase: 14 px (the kept ruby rims), so there is no red flash.
- With this, every v2.4 / v2.5 NO line is closed. **Board R0: PASS.** Carried to code: the flash audit on the live sequence.
