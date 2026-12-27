# WindshieldHud R4 (rev tape): R0 (Lead · Design, 2026-12-15): HOLD, redraw the shift frame only
Evidence: boards\R4\R4_sheet.png, R4_D_limiter_crop.png (1:1), R4H_sheet.png.

| Line | Yes/No | Finding |
|---|---|---|
| §7 row (redraw as a collimated thin-stroke tape in the road ladder's language) | yes | The 21 pills are gone. A hairline tape with rungs closes from both ends toward the gear axis. |
| Golden rule / RL1 | yes | One rpm device, in the HUD's own language, with no pod row. |
| RL4 (four distinct pictures) | yes | Cruise, build-up, shift and limiter each differ. |
| Limiter (RL12 / RL19 / RL20) | yes | The halves meet, a second hairline appears, and a dashed bracket closes round the gear. That is a shape change ending at the gear. It does not strobe, which RL13 allows. |
| RL12 (the shift reads through a shape or a large area, not only through hue on a strip under about 5 px) | **no** | The shift is a blue→violet hue change on a 2–3 px hairline, plus violet reticle ticks. At 960x540 that is hue on a hairline. |
| RL19 (stages differ by more than hue) | **no** | Build-up and shift differ mainly by hue (blue / violet). In the luminance and deuteranopia views the shift barely changes. |
| RL11 (the shift frame is the brightest the rev element ever shows) | **no** | The violet halves read dimmer than the blue build-up halves. |
| RL5 | yes | Steady at the shift. |

**HOLD. Redraw only the shift frame (C, and H for the hood):**
1. At the shift, the tape halves step up in weight and brightness. The stroke goes from 2 px to 6–8 px with a bright core, so this is the brightest the tape ever shows (RL11).
2. The gear reticle's side ticks grow into the four **corner** marks of the bracket, steady. The limiter then completes the dashed bracket and adds the second hairline. This gives shift → limiter a shape sequence ending at the gear (RL12, RL19, RL20).
3. Post the cvd and luminance views of B, C and D.

The rest of R4 stands; there is no need to redo the other states. When C and H come back, it's a quick R0.

## R4.1 shift frame (2026-12-15): PASS
Evidence: R4_1\R41_cvd_luminance_sheet.png, which shows build-up, shift and limiter in luminance, deuteranopia and protanopia, for the cockpit and the hood.
- RL11 yes. At the shift the tape halves are 7 px with a near-white core, the brightest the tape ever shows.
- RL12 / RL19 yes. Build-up, shift and limiter read apart by shape in the luminance view and both cvd views:
  - build-up: thin halves with a gap, and the reticle ticks only;
  - shift: thick halves, plus four steady corner marks round the gear;
  - limiter: the halves meet, a second hairline appears, and the dashed bracket completes.
- RL20 yes. The cue ends at the gear in both views.
- RL5 yes. The shift is steady.
The board is done; WindshieldHud can go to code.
