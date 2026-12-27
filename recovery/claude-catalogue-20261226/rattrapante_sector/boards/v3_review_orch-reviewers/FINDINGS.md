# Lead · Design R0: RattrapanteSector board v3 (2026-12-16)
Request: D:\FH6\orchestrators\reviewers\requests\20261215-2354_RattrapanteSector_board_v3_R0.md. Findings and yes/no only.

**Verdict: R0 PASS.** The v2 HOLD and the section 7 line are answered.

- §7 "remove the row; carry the limiter on the arc's red sector and the split hand": yes. The row is gone; the red sector runs from the live shift point at 12 o'clock to the limiter, and the strobe sits in the 12 o'clock double-baton inlays.
- RL13, measured here from 05 against 05b: yes. Cockpit: 748 px changed in a 29x33 px box, 0 saturated red on the on-phase, 140 white-hot px. Hood: 706 px in 27x31, 0 red, 128 white. The board's own 20-frame flash audit: tallest 28 and 26 px, worst field 360 and 332 px², red flash 0.
- RL4, three distinct pictures: yes. Shift against limiter-on 30,134 px (hood 21,110); against limiter-off 29,568 (20,577); build-up against limiter-off 62,698 (47,545). Shift is amber to 12 o'clock with an amber lens setting; the limiter adds the steady red sector and the white-hot inlay strobe.
- RL19, shift and limiter apart by more than hue: yes. Amber steady at the gear lens, against a red sector by position past 12 o'clock plus the strobe in time; the board's CVD views hold.
- RL20: yes. Shift is cued at the gear (the amber lens setting); there is no HeroGear pulse, because the strobe sits beside the gear.
- RL18: yes. At idle the red sector is a dim printed red under the cap (static p95 0.168, max 0.344 with the live gear and speed masked). Live red appears only from the limiter.
- v2 hardware findings 1, 4, 5, 6, 7: yes at 1:1. The titanium rail is the Blender swatch with a key lobe; the batons are faceted pink gold with a polished edge and cast shadow; there are a lance hand, a blued split hand, a sapphire sector lens and the mechanism band. The lens rim runs all round; the hood gear is centred; the coach labels are gone; the hood shot group is clear of the rail.
- Glance: gear 18.3–18.6:1, speed 11.0–15.2:1; the lit rev track 3.4–7.9:1 passes as a graphic.
- Carried to code: RL15 unit tests at every listed limiter. The demo car's 8,000 limiter lands on the "8" numeral by coincidence; the code must show the sector end follows limiter_rpm, not the numeral. Also the ≥21-frame limiter flash audit on real renders, and RL17 once the host flag exists.
- Next: the plates go through Tools · Asset check, then my stage-4 look, before visual code.
