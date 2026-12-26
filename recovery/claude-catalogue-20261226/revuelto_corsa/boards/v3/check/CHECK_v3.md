# RevueltoCorsa board v3: CHECK (2026-12-16)

Generator `..\gen_v3.mjs` (v3.0 kept as `..\gen_v3_0.mjs`), zones `..\zones.mjs`, scripts `..\check.sh`, `..\flash.sh`. Renders `..\frames\<look>_<state>.png`, 4K, headless Chrome, 22 frames: two looks (Corsa, Strada) × 4 states (01 idle, 02 cruise, 03 limiter strobe-on, 04 drift braking) + 7 stage frames (s0 rest 6,400, s1 7,000, s2 7,900, s3 8,650, s4 shift 9,250, s5 limiter on 9,480, s6 limiter off). The car: cut 9,500 (`limiter_rpm` = EngineMaxRpm), shift 0.97 × 9,500 = 9,215, stages 0.75 / 0.85 / 0.93 × shift = 6,911 / 7,833 / 8,570, limiter latch in at 0.985 × 9,500 = 9,358, out at 0.975 = 9,263. Measured with `visual-review` (CPU): `glance_all.txt` (every zone × frame), `glance_min.txt` (lowest per zone), `static_*.txt`, `diff_*`, `flash_*`.

## v2 re-check findings (orch-reviewers, 2026-12-09)

| Finding | Fixed | Evidence |
|---|---|---|
| Gear core a pale lit slab, not ref_01's dark core with a red keyline | yes | dark glass core (#1A0C0E→#070405) with one red light-guide keyline (body #FF3B36, hot core #FFD2CA), no halo; it floods hot red only at the shift (the RL20 steady cue). `..\board_v3_corsa.png`; gear glance 8.0:1 lowest |
| Carbon-hex flat, not lit perspective cells | yes (board) | raised hexagon tiles on a black web over twill, a bowl in perspective: tiles grow and foreshorten toward the rim, each lit from above (graded face, lit upper rim, dark lower lip), fading to black under the gear and speed (ref_01, ref_05). The final plate is ComfyUI/Blender (next stage) |
| Static tick under the V apex still lit | n/a | withdrawn by orch-reviewers' own correction (it was glyph overlap of the speed digits); v3 has no V and no tick there. The only static flags over 0.20 are live readouts overlapping across states (speed 1932,2005; power digits; the tyre bar's first segment) |
| Half-dials small and clipped, tiny labels | yes | rotors r 96 (Corsa) / 78 (Strada), knurled ring, red pointer, labels 27–30 px Titillium Black |
| e-power arc a plain 3 px line | yes | cyan light guide (5 px + glow) on a dim track, live by power share |
| Strada look open | yes | drawn: round dial (ref_02 numeral spacing), ")(" brackets, G ring and power ring gauges, CITTÀ/STRADA/SPORT rotor; 4 states + stages. `..\board_v3_strada.png` |

## Gates

| Item | Done | Evidence |
|---|---|---|
| Glance gear ≥ 7:1 (all 22 frames) | yes | Corsa 8.0 (02), Strada 10.3 (03) |
| Live text ≥ 4.5:1 | yes | Corsa speed 12.4, power 7.1, G 5.4, gear neighbours 6.1 / 5.5; Strada speed 8.7, power 5.9, G 4.9, neighbours 5.0 / 4.6 |
| Static print ≥ 2.5:1 | yes | Corsa numerals 2.5–3.2, mph 3.3, POWER 3.2, THR 3.3, tyre 2.9, rotor labels 3.0 / 3.2; Strada numerals 2.6–3.0, mph 3.2, RPM 2.7, POWER 3.3, rotor 2.9. Print colour #797B80 (L 0.198) and #F21C24 (L 0.198), Titillium Web Black, black knockout |
| 0 zones under their minimum over 22 frames | yes | `glance_all.txt`: 0 "no" |
| Static p95 ≤ 0.20 | yes | Corsa 0.198, Strada 0.107 (`static_*.txt`); flagged areas are live readouts held over 4 stills (speed digits, power digits, the tyre bar's first lit segment) |
| Flash: worst 10° field ≤ 25 % | yes | Corsa 3,567 px² of 21,526 (17 %), Strada 2,539 (12 %), 10 Hz, 3 on / 3 off, lit on its first frame |
| Strobe ≤ 42 px tall | yes | changed box on/off: Corsa 349×19, Strada 217×36; flash tallest 12 / 15 px |
| No red flash over the area (RL13) | yes | strobe is white-hot / dark: 82 / 75 px of red edge only |
| Shift held 12 frames: nothing flashes (RL5) | yes | `flash_*_shift.txt`: 0 px |

## Rev limiter (REV-LIMITER-SPEC §4)

| Line | Answer | How |
|---|---|---|
| Golden rule / RL1 | yes | No row of dots or pods. The rev device is the real Corsa frame: its lit chamfers (ref_01) and the keyline over the arc are the two arms of the Y; in Strada the real ")(" frame lines (ref_02). The audit's "red dashes beside the gear" are gone |
| RL4 four states | yes | rest: guides dim (chamfers dim red ≤ 0.20). Build-up: s1 chamfers white, s2 arms burn in along the keyline (white), s3 all red and to |u| 0.30. Shift: the crown over the gear closes red, the gear floods hot (steady). Limiter: only the crown strobes. `..\stages_v3_corsa.png`, `..\stages_v3_strada.png` |
| RL5 shift steady | yes | 12-frame shift hold: 0 px flashing |
| RL11 / S5 shift brightest | yes | shift lifts the red guides to a hot core (#FFC9C0) and floods the gear (#FF9A8E→#F2443A); build-up white is a mid white (#C9CACF) |
| RL12 shift reads by a large area | yes | gear outline → filled (shape change) + the crown closing |
| RL13 strobe | yes | 10 Hz on the crown only, ≤ 42 px, ≤ 25 % field, not red, no halo pulse |
| RL15 red zone from shift_rpm to limiter_rpm | yes | hatch from 9,215 to 9,500, limiter mark at 9,500 (not the "10"); scale end ceil(9,500/1000) = 10 |
| RL18 static cap | yes | dim guides, rails, hatch and printed red ≤ 0.20 at rest; live red only from stage 3 |
| RL19 colour redundancy | yes (by design; cvd run at stage 4) | stages by position (chamfers → arms → crown), shift by shape (gear fill), limiter by time (strobe) and luminance (white-hot vs red) |
| RL20 gear takes part | yes | the crown closes directly over the gear and the gear floods at the shift; on the limiter the strobe sits at the crown over the gear, so no HeroGear pulse is drawn |
| RL2, RL6–RL10, RL14, RL16, RL17, RL22 | NOT ASSESSED | code and sequence stage (unit tests, reduced-flash render, other cars) |

## Motion notes (for the code)
- Stages switch on the crossing frame, 0 ms attack; release at threshold − 120 rpm (revStages.hysteresisRpm).
- Limiter: Signals `on_limiter` latch; 10 Hz 50 % duty, first frame lit; reduced_flash → 2 Hz breath at 40 % depth on the crown.
- Upshift: the crown opens on the release frame, the arms retreat outward stage by stage as rpm falls, the gear flood empties to the keyline; the gear numeral and its neighbours roll one step (180 ms spring).
- Greeting: tiles fade in from the rim inward (400 ms), the arms draw tip → crown once (300 ms) and empty, then the gear keyline strokes on. Nothing flashes.

## v3.1: R0 fixes (orch-supercar R0 HOLD, 2026-12-16 11:24)

Generator `gen_v3.mjs` (v3.0 kept as `gen_v3_r0.mjs`); all 22 frames re-rendered; sheets by `sheets.sh`.

1. **RL11 / S5, the shift is the brightest the rev element shows.** Build-up white made dimmer (body #8A8C93, core #B2B4BA, halo 0.30). There is a new shift light ('shift': red body, core #FFE8E2 at half the guide width, halo 0.55); the arms, chamfers and crown use it from 9,215 rpm. Relative luminance (`visual-review probe`, table in `check/rl11_s2_s4.txt`):

| look · zone (4K) | s1 | s2 | s3 | **s4 shift** | limiter on |
|---|---|---|---|---|---|
| Corsa chamfer L 1308,1632 36x28 | 0.457 / 0.457 | 0.457 / 0.457 | 0.668 / 0.668 | **0.845 / 0.845** | 0.845 / 0.845 |
| Corsa arm L 1510,1530 70x50 | off | 0.311 / 0.457 | 0.302 / 0.668 | **0.635 / 0.845** | 0.635 / 0.845 |
| Corsa crown 1880,1490 80x40 | off | off | off | **0.845 / 0.845** | 0.917 / 1.000 |
| Strada top R 2196,1586 32x24 | 0.435 / 0.457 | 0.435 / 0.457 | 0.614 / 0.668 | **0.845 / 0.845** | 0.845 / 0.845 |
| Strada crown 1880,1500 80x40 | off* | off | off | **0.845 / 0.845** | 0.930 / 1.000 |

   Each cell is p95 / max. The build-up peak (s2 max 0.457) is **0.54 of the shift's bright level (0.845)**, under the 0.8 cap. The order is monotonic: build-up < stage 3 < shift < limiter on. The R0's 0.731 / 1.0 at 1300,1600 was the tyre bar (#D6D8DC, L 0.686) inside that zone, not the chamfer. *Strada crown s1 max 1.0 is the live tach needle, which points straight up at 7,000 rpm. It is not the rev element.
2. **Corsa tyre bars on their own track.** Moved from 24 to 44 px off the chamfer. The gap between the chamfer halo and the bar is now about 30 px (≥12). The hot colour is amber #FFA82E and never red. The 110 print is grey, and the 100 °C tick is dim amber.
3. **Strada gear neighbours dropped.** The gear stands alone in the dial, as on the real Strada screen. Corsa keeps its neighbours outside the arc.

**Re-checks (v3.1):**
- Glance: 0 "no" over 22 frames (the Strada neighbour zones were removed with the neighbours). File: `check/glance_all.txt`.
- Static p95: Corsa 0.198, Strada 0.105.
- Strobe diff box: Corsa 349x19, Strada 217x36.
- Flash, Corsa: worst 10° field 3,568 / 21,526 (17%), tallest 12 px, 10 Hz 3 on / 3 off, red flash 76 edge px.
- Flash, Strada: worst field 2,534 (12%), tallest 15 px, red flash 71 px.
- Shift hold: 0 px flashing in both looks.
- WCAG >3 flashes in 1 s: NOT ASSESSED (42 frames).

## v3.2: Lead · Design hold on RL13 (2026-12-16 11:27)

**RL13 fix.**
- On the limiter, the crown holds the shift light steady (the brightest steady state, RL11).
- A steady dark gate (12 px a side) sits at the crown's centre.
- Only a white-hot keystone strobes in that gate, at 10 Hz, 3 on / 3 off. It is 22 px of guide, 9 px wide, with a 2 px blurred glow. Its pixels go dark ↔ white, so there is no red transition.
- At limiter off the gate stays dark and steady, and the red arms stay lit.
- Same in both looks.

**D8 applied to the board.** The Corsa guides (chamfer tops, arms, crown and the frame top) moved from 40 to 28 px outside the arc, so the crown sits inside the envelope (y ≥ 1515).

| Check | Corsa | Strada | Limit |
|---|---|---|---|
| on/off changed box (s5 vs s6, `visual-review diff`, glow included) | **33x11** at 1903,1516 | **39x11** at 1900,1515 | ≤42 px longest side |
| worst 10° field | 292 / 21,526 px² (1.4%) | 288 (1.3%) | <25% |
| red flash | 0 px | 0 px | none |
| tallest flashing | 10 px | 10 px | — |
| shift hold, 12 frames | 0 px flashing | 0 px | 0 |
| glance (22 frames) | 0 no | 0 no | — |
| static p95 | 0.198 | 0.113 | ≤0.20 |

Diffs: `check/diff_corsa_limiter_on_off/`, `check/diff_strada_limiter_on_off/`. The 4x crop sheet is `rl13_keystone_v3_2.png`.

**Q2 (plates):** the hex tiles are now forged carbon under a clear coat. They reuse the shared scrim tile v3b (layout and per-flake fibre direction), which has passed the asset check. The recipe change is in `revuelto_corsa.rs`.
