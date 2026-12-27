# LfaV10Nurburgring board v3.2: Lead · Design's ruling items (2026-12-16)

The generator is `..\gen_v3_2.mjs`: board v3.1 (R0 fixes 1 to 3, all yes) plus only the ruling items in `review\R0_v3_1\R0.md` (A1 to A3, B1 to B4). There are 23 states at 3840x2160: the 14 Real states, Dim cruise and Dim shift, and the 7-state Dark ladder. The probes come from a scratch luminance script over the ring zones around the anchor (1920, 1835); its numbers are in `probe.json`. Glance, static, flash and cvd come from visual-review on the CPU.

## Why the exception (quoted, for the handover)
- **The golden rule (TJX, 2026-12-09):** "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better."
- **TJX, 2026-12-16:** "copy the real look over house rules".
- Lead · Design granted the recreation exception to RL18 and RL11 on the terms below (`boards\v3_rule_calls_orch-reviewers\FINDINGS.md`).

## A. The white face (RL18 exception)

| Item | Yes/no | Evidence |
|---|---|---|
| A1. One constant level at or below 0.75, with no rpm lift and no light trail | yes: the face median is 0.721 in every Real state from idle to stage 3 (01, 02, s0, s1, s2, s3, 03b, 04). The trail and the lift are gone; build-up is carried by the band, the slots and the needle. | `probe.json` (face_median) |
| A2. A Face light setting: Real (default), Dim (about half) and Dark (house) | yes: Real 0.721, Dim 0.360 (dim_02, dim_s4) and Dark 0.012. In Dark the printed numerals and ticks turn to the static print colour (#787B80, at most 0.197), and the ring slots stay dark until stage 3, so stages 1 and 2 show the band only. The full Dark ladder is drawn: rest, s1, s2, s3, shift, limiter on and limiter off. | `P2b_board_v3_2_ladder.png`, `dark_*.png` |
| A3. OLED care | The code supplies it; the board does not draw it. **Pixel orbit:** `fh6_core::oled_care`, applied by fh6-app, moves the whole layout, including the printed dark ticks and numerals on the white face. **Parked idle dim:** the same module turns the dash's light down when parked (mock-udp scenario `parked`). Face light is a per-dash setting (Real, Dim or Dark), carried to code with this dash's OSD row. | n/a |

## B. The shift drops the white face to the bath (RL11 exception)

| Item | Yes/no | Evidence |
|---|---|---|
| B1. Luminance-only and deuteranopia views of rest, stage 3, shift and limiter (RL19) | yes. In luminance-only, the shift is a large drop from white (0.72) to grey (0.16) over the whole face. Limiter on adds a white arc (the lamp). Limiter off shows a dark arc, with all 12 slots lit against 5 at the shift. In deuteranopia the bath turns olive and the same differences hold. visual-review cvd: "every colour-coded state still reads by brightness, position or count" (5 frames). | `P2b_B1_lum_deut.png`, `cvd\*` |
| B2. At the shift, the slots and the disc edge are brighter than in any build-up frame | yes. **Top slots, p99:** 0.320, 0.658 and 0.512 at stages 1 to 3, against **0.956** at the shift. **Disc edge** (r 140 to 145.5), p95: 0.027 at stages 1 to 3, against **0.181** at the shift (red, steady). In Dark: top slots 0.197 at stages 1 and 2 (unlit) and 0.512 at stage 3, against 0.956 at the shift. | `probe.json` |
| B3. The limiter strobe is ONE white-hot element no taller than 42 px, and the bath holds steady | yes. The lamp is one arc on the face's outer band track over the real red sector, shift_rpm to the scale end (r 199 to 215): white-hot in the on phase, a dark lamp (#2A0806, never red) in the off phase. The bath, the slots and the disc edge are steady. Flash audit, 24-frame hold, Real and Dark: 10.0 Hz, 3 on / 3 off. Everything that flashes sits in one box, 137x106 at 4K (1967, 1627); before, it was 474x474 round the ring. The worst 10° field holds 2,718 of 21,526 px² (12.6 %, yes), and the tallest part is 29 px (yes). The red-threshold change is 473 px, at the lamp's edge over the bath. On-phase glance contrast of the lamp zone: 7.65:1. | `flash_limiter.txt`, `flash_dark_limiter.txt`, `check\lamp_crop.png` |
| B4. Limiter off has its own steady element | yes. All 12 slots are lit white-hot and steady in both phases (the shift lights only the 5 top slots). The dark lamp housing and the gear's red halo (RL20) are also steady. The limiter-off picture is therefore distinct from the shift picture. | `s5b_limiter_off.png` and `s4_shift_8460.png` |
| White to red happens once and never toggles | yes. The face changes from white to the red bath once, at the shift, and holds through the limiter. Only the lamp changes between the on and off phases. | flash map |
| Under Face light Dark, the shift uses the house ladder (RL11 as written) | yes. In Dark the brightest build-up rev element is 0.512 (stage 3 slots, glance-equivalent); at the shift it is 0.956 (slots) and the bath is 0.16 over the whole face. | `probe.json` |

## Gates (the full set, 23 states)
- **Glance:** 22 states (all but the OSD placeholder), 16 zones each, plus the lamp zone on the limiter-on frames: 355 reads, 0 fails.
  - Static print minimums (exact, from bright/dark): num_top 2.601 (a Dark state), w130 2.657, num_9oc 2.672, wFUEL 2.674, lapword 2.711.
  - Live minimums: gear 13.04, speed 8.14, lap timer 5.35, lap number 5.98, clock 6.01.
- **Static, Real set** (13 pictures): p95 0.197. The areas over the cap are the same as in v3.1: the wing fill-bar roots at 0.749 (carried to code: fade the root) and the shared strokes of live digits.
  - The Dark-only static run (`static_dark.txt`) also flags the wing bars, the gear and the speed. They look static only because the 7 ladder frames share one set of wing values and one gear. The Dark face itself is 0.012, and its print is at most 0.197.

## Carried to code (unchanged)
- Fade the wing fill-bar roots.
- The AUTO needle goes white, or is logged as D8.
- The Face light setting in the OSD.
- The `needle_dial.rs` request.
