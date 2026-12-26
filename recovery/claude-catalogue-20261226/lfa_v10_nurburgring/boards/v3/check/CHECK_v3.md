# LfaV10Nurburgring board v3: CHECK table (2026-12-16)

Generator `..\gen_v3.mjs` (board tooling on D:). Renders `..\<state>.png`, 3840x2160, drawn on the CPU with `visual-review render-svg` and the repo's OFL fonts (Lexend). Cockpit `[3]` only (the dash has no hood view). Ring Ø480 at the anchor (1920, 1835).

Review car (preview-export `states.rs`): limiter 8,700, idle 900. Signals stand-ins: shift_rpm 8,439 (OSD default 97 %), stages at 0.75 / 0.85 / 0.93 of shift_rpm = 6,329 / 7,173 / 7,848, on_limiter latch in at 0.985 × limiter = 8,570, release 120 rpm below each threshold. Scale end E = ceil(1.1 × 8.7) × 1,000 = 10,000. SPORT top T = 8,000 (learned peak-power 8,200; RESEARCH §4.1), knee 4,000.

States: 01 idle, 02 mid cruise, 03 limiter (strobe on), 03b limiter (strobe off), 04 drift braking (stage 1 + Rev Peak ghost), 05 AUTO face, 06 OSD open (ring slid right 110 px); stage frames s0 rest 6,000, s1 6,600, s2 7,400, s3 8,000, s4 shift 8,460, s5 / s5b limiter on / off.

## v1 findings (orch-reviewers FINDINGS.md, 2026-12-09) and v2

| # | Finding | v3 | Evidence |
|---|---|---|---|
| 1 | SPORT face mauve / grey / pink, not the real white annulus or red bath | fixed: white paper annulus (cool white, light lifted by rpm: lum 0.56 at idle to 0.88 before the shift, a soft light trail behind the needle); the shift state is the real red bath (ref 14), numerals and ticks invert to white | `02_mid_cruise.png`, `s4_shift_8460.png`, `..\real_vs_board_v3.png` |
| 2 | Two board sets disagree | fixed: one generator, one set; every sheet is cut from the same 4K renders | `gen_v3.mjs` |
| 3 | Needle a short stub near the rim | fixed: a tapered line from inside the disc edge (r 130) to the face edge (r 212), blue with a light core; it never crosses the speed digits (v2 did) | `02_mid_cruise.png` |
| 4 | Wing panels: flat navy trapezoids with backing panels | fixed: no backing panel; the real four bar arcs (rail + live fill, scale ticks and numerals outside), the mid readouts in the gap (LAP left, clock right) | `02_mid_cruise.png` |
| 5 | Bezel a smooth grey gradient | fixed on the board: a machined satin-titanium ring with an outer chamfer lit from the top, an inner chamfer lit from below, two-lobe anisotropic satin, machining rings and 12 through-slots; the hardware plate (Blender) replaces it at stage 3 | `..\P1_stages_v3.png` |
| 6 | Shift marks cannot be told apart; no stage board | fixed: the build-up lights the ring's slots in pairs closing on 12 o'clock (10+2, then 11+1, then 12) and runs a rev-indicator band along the face's outer edge from the stage-1 rpm to the needle (green, amber, red: ref 15's outer band); shift = steady red bath + the 5 top slots white-hot + the disc edge red round the gear; limiter = all 12 slots strobe | `..\P1_stages_v3.png` |
| 7 | AUTO ring slide not shown | fixed: 06, ring and wings slide right 110 px (0.23 × Ø480, RESEARCH R3) | `06_osd_ring_slide.png` |
| 8 | Wing labels about 14 px | fixed: 30 px scale numerals, 25 px titles (Lexend 800) | glance below |
| v2 | v2 (never filed): backing-panel wings kept, needle across "152", opaque full-time red, "R 4 N" row in gear | all replaced | v2 vs v3 in `..\P1_board_v3_cockpit.png` |

## Measured (visual-review, CPU)

| Line | Need | Result | Evidence |
|---|---|---|---|
| Glance gear | ≥ 7:1 | yes: min 13.0:1 over 13 states | `glance_all.txt` |
| Live text (speed, lap timer, lap number, clock) | ≥ 4.5:1 | yes: speed 8.0, lap timer 5.3, lap 5.6, clock 6.0 | `glance_all.txt` |
| Static print (MPH, SPORT, face numerals, wing numerals and titles, E/F, LAP) | ≥ 2.5:1 | yes: MPH 2.9, SPORT 2.8, face top numeral 2.5, 9 o'clock numeral 2.5, 130 °C 2.6, FRONT 2.7, FUEL 2.5, F 2.5, E 2.7, TORQUE 2.7, LAP 2.5 | `glance_all.txt` |
| Static p95 | ≤ 0.20 | yes: 0.197 over 12 pictures | `static.txt`, `static.png` |
| Static areas over the cap (named) | each named | live readouts only: the three wing fill-bar roots (live gauges, never empty in the review states), the clock's "12:" (live clock), the gear "4" strokes shared by six frames, the lap "2", the lap timer's shared "0:01:" strokes (a few px) | `static.txt` |
| Flash, worst 10° field | ≤ 25 % | yes: 264 of 21,526 px² | `flash.txt`, `flash_limiter.png` (24-frame hold, 3 on / 3 off) |
| Strobe height | ≤ 42 px | yes: tallest 16 px (one slot) | `flash.txt` |
| Strobe rate | 10 Hz, lit first frame | yes: 10.0 Hz, frame 0 lit | `flash.txt` |
| Red flash | none over the area | 209 px of red-to-white change on the slots only (they are red-orange in the off phase) | `flash.txt` |
| CVD | every stage by more than hue | yes: count of slots (2, 4, 5, 5 white, 12), band length, bath area | `cvd\` |
| RL11 shift brightest | shift ≥ last build-up | yes: slot zone 0.262 at shift vs 0.169 at stage 3; bath zone 5.3:1 | glance zones `bath`, `slots` |

## Rev-limiter law (REV-LIMITER-SPEC §4) on the board

| Line | Board answer |
|---|---|
| Golden rule | the device is the real meter's own: the face's red bath (ref 14), the outer-edge rev-indicator band (ref 15 / manual p. 70 green and amber ring) and the ring's 12 through-slots (R4). Nothing is added beside the dial |
| RL1 | the face (band, bath) and the ring (slots) carry every stage |
| RL4 | four different pictures: rest (white face, no band, slots dim), build-up (band + slot pairs, green / amber / red), shift (red bath, steady), limiter (12 slots strobe) |
| RL5 | shift steady: nothing strobes in s4 |
| RL12 | the shift reads at 960x540 by area: the whole annulus turns red (bath 5.3:1) |
| RL13 | strobe only on the 12 slots, 10 Hz, 16 px tall, worst field 1.2 % |
| RL14 | reduced flash: the slots breathe at 2 Hz at 40 % depth (motion note; render at stage 6) |
| RL15 | red zone print from the live shift_rpm (8,439) to E, the limiter mark at limiter_rpm (8,700); no fixed numeral |
| RL18 | at idle and cruise the red-zone print is dim (#B2281E, lum ≤ 0.10) and the slots print at 0.20; live red only from stage 3 |
| RL19 | stages by slot count and band length, shift by area, limiter by time |
| RL20 | the band and the slots close on 12 o'clock above the gear; at the shift the disc edge round the gear turns steady red; on the limiter the HeroGear 2 Hz pulse is drawn (red halo on the gear), no strobe beside the gear |
| S5 | the shift lifts toward ink: white-hot slots and band, white numerals on the bath |

## Departures from the real meter (to RESEARCH.md §9 when the branch writes it)

- D1. Red zone print from the live shift_rpm to the scale end E (the real car's red sector is 9,000 to 10,000, its limiter to E); the limiter mark moves from the scale end to limiter_rpm (RL15).
- D2. The white face's light follows the revs (lum 0.56 at idle, 0.88 at the last build-up) with a soft light trail behind the needle (our twist; a live face, so the static cap does not bind it). Burn-in of a held bright annulus is TJX's call (v1 review Q2): a "face light" setting can cap it.
- D3. The red bath is steady and full (ref 14), not the risk line's 30 % ramp: it is one transition per shift with the 120 rpm release, never a flash; the strobe stays on the slots.
- D4. Static print (MPH, SPORT, AUTO pill, wing scales, ring marks) sits at lum ≤ 0.20 (static cap), where the real car prints white; the ring is dark satin titanium, not the real bright silver, until the Blender plate (stage 3) proves a brighter finish within the cap.
- D5. Wings: coolant → front tyre temperature, oil temperature → rear tyre temperature, oil pressure → torque, outside temperature → lap number, clock = local time (RESEARCH §5 option A each). Fuel scale reads E / F (the real "1/1" failed the glance at 2.1:1).
- D6. The needle never crosses the speed digits (it starts at r 130, inside the disc edge); the real one runs to r 0.17 R.
- D7. Tyre-temperature figure on the car icon right of the gear (RESEARCH §5 Tire Pressure replacement).

## Open for R0

1. D2: a bright white annulus held for hours (burn-in) — TJX's call, or Lead · Design's per BRIEFING Update 11.
2. Shared code (RESEARCH §11.7): a `needle_dial.rs` request is still open with the coordinator; v3 needs only a tapered line needle with a ghost, which `common::needle_dial` can grow.
