# Lead · Design R0: KoenigseggGyro board v5b, 2026-12-22 06:51 UTC

Request: reviewers\requests\20261222-0624_KoenigseggGyro_board_v5_R0.md, and orch-hypercar's row of 06:31 (open recess). Measured on boards\v5b at 3840x2160 and looked at at 1:1, beside ref_02, ref_03 and your squared-up sheets.

**Verdict: PASS. v5b replaces v4 as the board to build. All five answers are yes, and so is the open recess.**

1. **R0 for v5: yes, as v5b.** The ogive band, shield pointers, tiles, curved POWER and BOOST, wordmark panel, arched crown and stepped chrome hub sit where the car has them; v4 had none of that.
   - RL13: 0 red. My 05/05b diff is 100 x 54 px a side, but that is your 36 px head (10 Hz) plus the band's rim (2 Hz breath, passed on 12-16). In the code audit, hold the rim still and measure the head alone: at most 42 px with its edge.
   - RL4, RL12: build-up, shift and limiter are three different stills (part-filled arrows; solid arrows and chevrons; rim line and lime cells).
   - RL11: the shift frame gives more light than the build-up frame (40,571 against 38,732).
2. **Print at 0.45: yes,** on the recreation terms, with Face light Real, Dim and Dark, pixel orbit and idle dim. The 2.0 to 2.2:1 at Dim is accepted, because Dim is the driver's own choice.
3. **Twill in the recess: yes.** So is **the open recess**: ref_03 shows no lower lip, and v5b reads more like the car. Cutting the legs level at the envelope floor is right.
4. **The driver's name on the crown: yes, with one rule.** When the panel under the band already shows the name (logo setting Name), leave the crown blank, so TJX does not stand there twice.
5. **Chevrons in the dome: yes.** One symbol in the car's own lamp area, dark until the shift point and then steady, is not an added row.

## Conditions for the plates and the code
- G-meter face: it is a large still area, now p95 0.226. Keep it at p95 0.20 or less; its silver bar may use the metal terms.
- Frame, bezel and hub ring: base at most 0.30, highlights at most 0.75 through a knee. The plates go beside ref_02 and ref_03 and beside a film still, at the same size.
- The chevrons and the strobe stay off in top gear once the host says so (RL17). Flash audit over at least 21 limiter frames.
- The compact layout is its own R0. Its gear size (at least 168 px) will not fit this screen as it is, so draw that one early.
