# HakosukaS20 board R5 (2026-12-16), after Lead · Design's stage 4 BACK of the v3 parts

Generator: `gen_r5.js.txt` (scratch tool, not in the repo; Barlow Condensed via Google Fonts, Chrome headless at 3840x2160).

## Geometry (4K px)
| Part | R4 | R5 |
|---|---|---|
| Tach / speedo centres | (1620,1815) / (2220,1815) | (1612,1815) / (2228,1815) |
| Big cowl mouth / face | r226 / r210 | r248 / r172 (1.44x); lip 12, throat 62 px (r176..r236), chrome ring 3 px at the face |
| Small cowl centres | x 1307 / 2533, y 1729 / 1901 | x 1280 / 2560, y 1735 / 1895 |
| Small cowl mouth / face | r83 / r75 | r80 / r55 (1.45x); lip 4, throat ~19 px |
| Gear bay | 128x224 at (1856,1683) | 112x224 at (1864,1683), window 100x212, numeral 200 px |
| Odometer | 164x52 at (2138,1875) | 134x43 at centre-67, cy+49 on the speedo face |
| Print | numerals 48/44 px at r~186 | numerals 47/43 px at r150; ticks scaled 0.819 |
| Face shadow | 0.62 over the top 38% | 0.5 over the top 4.5% (the throat's lip only; keeps top numerals >= 2.5:1) |
| Jewel lamp row | 10 jewels r16 at y 1545 | removed (RL1) |

## Rev limiter (RL)
- Build-up: the tach's printed red zone (7500..10000) is lit by the dial lamps from 6500 rpm, warming with revs (glow opacity 0.18 + 0.32 w, w = (rpm-6500)/2500); the needle carries the stage.
- RL20 steady cue at the gear: from the shift point the gear window backlight goes bulb-warm (#1C140A) and the numeral #FFD59A with a soft warm halo; steady, no flash.
- The only strobe: one period jewel telltale, 36 px (r18 chrome collar, r14 lens), at 70 deg on r80 of the tach face, inside the red zone, labelled REV; bulb-warm white on (#FFFDF4 -> #E9A65A), never saturated red; the needle has passed it at the limiter.
- Limiter-off (OSD): the lit red zone and gear cue stay steady, the jewel stays dark (03b).

## Throat
Glossy black PVC wall, radial #020202 at the ring -> #151514 at the lip; one broad soft reflection arc (100 deg wide, centred at -40 deg + 28 deg x lateral G) plus a thin core; a faint counter-reflection opposite; chrome ring at the bottom of the throat with a 60 deg highlight on the same swing.

## Gates (visual-review glance, 960x540 sigma 1.5; static over 01..04)
Printed numerals t10/t40/t50/t80/s80/s120/s200: 2.5..3.1:1 (need 2.5); gear 10.6..14.4:1 (need 7); odometer 5.6..6.3:1 (need 4.5). Static p95 0.194 (cap 0.20), static dimmer than live: yes. Zones in `glance_zones.txt`; maps in `glance_*` and `static/`.
