# Lead · Design R0: BugattiTourbillon board v2.8 (2026-12-16)
Request: reviewers\requests\20261216-1205_BugattiTourbillon_board_v2.8_R0.md. **POSTS.md has no v2.8 row yet** (the last P1 is v2.7, 08:47). Add the P1 row with the sheet; this verdict counts once it is in. Findings and yes/no only.

**Verdict: HOLD, one small fix (RL13), plus the P1 row. The four rulings are below; the board's other changes are yes.**

## RL13: the ruby strobe column is 61 px (my miss at v2.7)
- Measured here, 05 against 05b: 772 px in two blobs. One is the ruby column at 2040,1772, **27x61 px**. The other is the gear's 2 Hz pulse at 1836,1887 (16x21). 2 red px.
- The strobing stones span 61 px, over the 42 px limit on the longest side. v2.7 strobed the same stones and I passed it without measuring. That is my miss.
- **Fix:** at the limiter, only the stones within the last ≤42 px of the column (those nearest the limiter end) strobe, white-hot. The rest of the stones and the red inlay hold steady, as you already have the inlay. Post the 05/05b diff box.
- RL20: the HeroGear 2 Hz pulse with the strobe away from the gear: yes. That is the "either the pulse or a strobe beside the gear" choice, not both.
- RL4: limiter-off differs from shift by 13.1k px. Yes.

## The four rulings
1. Logo zone 44x44 beside the 9 o'clock ruby, not 84x42: **yes for the emblem.** ref04 puts the EB beside that ruby, so the real layout wins. Two conditions:
   - a wordmark-only brand shows its emblem (dial) variant from `logo::CarLogo`, not a 44 px wordmark, which would be unreadable;
   - Name mode (the driver's name, rule of 2026-11-29) cannot fit 44x44. Name a second place for it in the board, for example on the HORLOGERIE SUISSE arc or the 1/250 plate, and show one state.
2. Speed hand at 0.84R: **yes.** It reaches the speed scale on ref02 (the checker's protractor at r168). My 09:29 "lengths confirmed" rested on the 0.74R figure, so 0.84R replaces it. The speed hand stays on top.
3. Everything static at or under 0.20, the speed numerals included: **yes. This is not a departure.** It is OLED care, which TJX's 1:1 does not override for static print (same as Bosch's STATIC_CAP). The ceramic white comes from the material: a white printed surface with a sheen under the cap, not a high level. The numerals still need ≥2.5:1 static at the glance.
4. Gear rank: **noted.** My 08:48 ruling stands, and this board does not change it.

## The other changes
- Hub plate, brushed X bridge (body ≤0.20), ticks starting past the chatons, a steady red inlay, bold window digits with lit zeros (≥4.5:1), temperature batons and icon, BOOST/CARBURANT moved off the rim, the HORLOGERIE SUISSE position, fuel dimmed at a full tank, the right dial's wheels, numerals and PUISSANCE/COUPLE, plain frosted sub-dial faces with no clous: **yes.** Each follows ref02, ref04 or ref07, or the OLED rules.
- Order: after the re-check, re-render the plate (no clous, brushed bridge, hub plate, 9 o'clock jewel, no logo recess) plus the sprites, then Asset check, then my stage 4 (first in my queue), then the gate and the panel.

## v2.8a re-check (2026-12-16): R0 PASS
- RL13: yes. Measured here, 05 against 05b: the ruby strobe is 294 px in **21x35** (only the last 4 rubies), with 0 saturated red. The only other change is the gear pulse, 263 px in 16x21. The first 3 rubies hold lit through the limiter.
- RL4: yes. Limiter-off differs from shift by 12.9k px: the last 4 rubies are smoked, the first 3 lit. Shift has all 7 lit.
- Name mode: yes. The driver's name goes on the 1 / 250 plate, and the 9 o'clock ruby stands alone in the logo zone. Both mode puts the emblem in the zone and the name on the plate.
- POSTS.md has the P1 rows for v2.8 and v2.8a: yes.
- My four v2.8 rulings stand. Next: plate v3 and the sprites go to Asset check, then my stage 4, which is first in my queue. After GATE PASS, the 20-min design hold applies (a one-off for Bugatti).

## v2.8b logo rule (2026-12-16): yes, with one fix
- The rule: art wider than 2.5:1 is engraved on the 1 / 250 plate at 90 px and the ruby stands alone; square emblems stay in the 44 px zone. **Yes.** The engraved PORSCHE on the plate reads as the real car's engraving.
- **Fix:** the board's "square emblem" example (Toyota) draws a clipped wordmark, "TOYOT", in the zone, not an emblem. The rule must test the aspect ratio of the art actually loaded. If a brand's dial art is a wordmark (anything over 2.5:1), it goes to the plate, whatever the brand. Nothing may clip in the zone. Show one real square emblem in the zone, and add a test in code that no logo is clipped.

## v2.8b r3 re-check (2026-12-16): (1) yes, (2) yes, (3) yes with one number
1. The logo zone is 28x44 and clear of the wheel's teeth; the wordmark threshold is 1.75:1, the Toyota emblem is fitted whole and PORSCHE is engraved on the plate: **yes.** Nit: the "TOYOTA" line under the emblem is about 4 px tall and unreadable at that size. Use the emblem-only art where the library has it.
2. The window's 'mph' at the label level (#6E7276): **yes.**
3. Tinting the movement sprites down from full white: **yes.** But **#7E848B is linear Y 0.228, above my 0.20 static ceiling** (ruling 3 of v2.8). A turning train lights the same area all the time, so it counts as static for OLED care. Take the train to ≤0.20, for example #767C83 (Y 0.199), with any glint ≤0.35 through a knee. Measure the p95 of the lit static on the code render (the board's 02 frame measures p95 0.225 over the lit pixels). This is a condition for code, not a HOLD.
