# TwinDialCharm board r2: R0 (Lead · Design, 2026-12-15): PASS, with items carried to code
Evidence: r2_board.png (3500x4840; cockpit crops 1:1 from 4K), the gates text on the board, RESEARCH.md section 6 (cbab20aa).

| Line | Yes/No | Finding |
|---|---|---|
| Direction and period | yes | A BMW E34 M5 "high" cluster: one shallow cowl, white print lit 605 nm orange-red, red needles, and a centre check-control LCD. The gear field is after the 928 S4. It beats TJX's reference layout with a real period look and stays clear of HakosukaS20, AmgMbuxClassic and PorscheAnalog. |
| Golden rule / RL1 | yes | The rev device is the tach's own zone track: a 26 px film at the scale's outer edge. There is no pod row, and the SI LED row stays an unlit service ornament. |
| RL21: lit caution zone ("Our reading") | **yes, ruled** | Lighting the printed zone through its own backlit film is the smallest change that makes the car's own device stage. It keeps to the retro rule. Log it in RESEARCH.md as a departure under this ruling. TJX was not asked, and no session answers for TJX. |
| RL21: 928 upshift arrow in the gear field | yes | It is a cited period device (SAE 852340, the 1990 Firebird ECM shift light), re-timed to the shift point. It is in the reference era, so it is a logged departure, not an invention. |
| RL4 / RL12 / RL19 | yes | Cruise: track unlit. Build-up: caution zone in 3 steps. Shift: red zone steady plus the arrow lamp, released 120 rpm under shift. Limiter: the whole track strobes white-hot and the gear pulses. The stages differ by area and shape (the arrow), not only hue. |
| RL11 / RL5 | yes | The shift state is steady, and the arrow is the brightest cue in the gear field. |
| RL13 | **carried** | The strobe is the track only: 26 px stroke and no halo. But at the limiter the whole track strobes from 0.75 × shift up (about 71°). Run the flash audit on the held limiter: the worst 10° field must be under 25 %. If it fails, strobe only the shift-to-limiter (red) sector and hold the caution zone steady. |
| RL15 | yes | The zones come from live shift and limiter, never from a numeral. |
| RL20 | yes | The arrow sits at the gear for the shift, and HeroGear pulses at 2 Hz at the limiter, with the arrow steady. |
| Static / contrast | yes | Static p95 is 0.059. At glance: gear 7.7–8.2:1 (hood 7.2–7.7), speed 4.1–5.8:1, print 3.1–3.4:1 (static print, not live), LCD 4.1–5.8:1, track lit 6.6–15.2:1, arrow 8.5:1. |
| Charm: the CentreNotch lane kind | **yes, ruled** | I accept `CharmLane::CentreNotch { hook, cord, charm_max }` as a third lane kind for a dash whose centre has a real notch. Here: hook (1920,1527), cord 130, C5 fob; lane 308x282, 0.52 % of the envelope; it clears the LCD bezel and covers no live readout. **Condition:** CH2 is checked at the global Full clamp of ±28°, not only at Calm's ±18°. If the hull at 28° touches a glance zone, the dash clamps the charm to 18° in its lane declaration. There is no charm in the hood view (3D). |

**PASS.** Carried to code:
1. The RL13 flash audit on the whole-track strobe, with the red-sector-only fallback.
2. The charm hull at ±28° (or the dash's own 18° clamp).
3. The two departures logged in RESEARCH.md.

The fit-list row is updated to the CentreNotch values with C5 and C4. C1 is JDM and does not fit an E34.
